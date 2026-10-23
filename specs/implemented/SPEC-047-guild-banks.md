# SPEC-047: Guild-bank messages

Status: implemented; all 15 direction-specific codecs, fixtures, and required local gates complete.

Prerequisites: [SPEC-046](SPEC-046-guilds.md). Numeric implementation order applies. This delivery record archives the accepted wire contract and evidence after implementation, tests, docs, and required checks.

## Goal and ownership

Implement standalone wire types/codecs for every build-12340 direction of the 12 owned opcode slots below. No sockets, sessions, server runtime, persistence, application adapters, authorization, text policy, or gameplay rules. No production reference-code dependency or ongoing generator.

| Opcode | Message | Direction |
|---|---|---|
| `0x03E6` | `CMSG_GUILD_BANKER_ACTIVATE` | C→S |
| `0x03E7` | `CMSG_GUILD_BANK_QUERY_TAB` | C→S |
| `0x03E8` | `SMSG_GUILD_BANK_LIST` | S→C |
| `0x03E9` | `CMSG_GUILD_BANK_SWAP_ITEMS` | C→S |
| `0x03EA` | `CMSG_GUILD_BANK_BUY_TAB` | C→S |
| `0x03EB` | `CMSG_GUILD_BANK_UPDATE_TAB` | C→S |
| `0x03EC` | `CMSG_GUILD_BANK_DEPOSIT_MONEY` | C→S |
| `0x03ED` | `CMSG_GUILD_BANK_WITHDRAW_MONEY` | C→S |
| `0x03EE` | `MSG_GUILD_BANK_LOG_QUERY` | C→S and S→C |
| `0x03FE` | `MSG_GUILD_BANK_MONEY_WITHDRAWN` | C→S and S→C |
| `0x040A` | `MSG_QUERY_GUILD_BANK_TEXT` | C→S and S→C |
| `0x040B` | `CMSG_SET_GUILD_BANK_TEXT` | C→S |

All 15 direction-specific message shapes have reviewed native client send/handler evidence; none is catalog-only. For each direction, implement both complete-body encode and decode paths. Catalog direction status and opcode names stay in canonical opcode modules.

## Accepted build-12340 wire contracts

Scalars are little-endian. GUIDs are full 8-byte little-endian values using the shared `Guid` codec; they are not packed GUIDs. C strings are raw bytes, not UTF-8. For the S→C `0x03E8` list and `0x040A` text response, native `GetString` destination capacities are `0x40`, `0x100`, and `0x2000`, including space for NUL; maximum content lengths are capacity minus one. A missing NUL within capacity leaves native cursor beyond the datastore, so subsequent fields cannot be read. Decoders return `MissingTerminator` instead of constructing partial messages or attempting unreachable fields. Fallible S→C message constructors reject content beyond these maximum lengths (63, 255, and 8,191 bytes); encoders and length methods retain defensive checks so they cannot emit strings that exceed native client buffers. Other strings remain bounded by their enclosing body and terminator. Native source proves fields and conditional reads/writes, not transport packet boundaries or EOF behavior. Complete-body APIs still reject truncation and trailing bytes as shared codec policy.

### Simple bodies

| Opcode/direction | Body |
|---|---|
| `0x03E6` C→S | GUID, canonical u8 bool full-update flag. |
| `0x03E7` C→S | GUID, u8 tab, canonical u8 bool full-update flag. |
| `0x03EA` C→S | GUID, u8 tab. |
| `0x03EB` C→S | GUID, u8 tab, CString name, CString icon. |
| `0x03EC`, `0x03ED` C→S | GUID, u32 amount. |
| `0x03EE` C→S | u8 tab. |
| `0x03FE` C→S | Empty body. |
| `0x03FE` S→C | u32 remaining-withdrawal amount. |
| `0x040A` C→S | u8 tab. |
| `0x040A` S→C | u8 tab, native-bounded CString text (`GetString` capacity `0x2000`, including the NUL byte). |
| `0x040B` C→S | u8 tab, CString text. |

No money maximum, tab range, authorization, text sanitation, or application text-size policy is a codec validity rule. The native client receive-buffer bounds for S→C `0x03E8` and `0x040A` are enforced by decoders, fallible constructors, and defensive encode/length checks; C→S text fields have no such bound in this evidence. The two CMSG boolean fields are byte booleans; their client sender emits 0 or 1 and invalid encodings are rejected by decoders.

### `0x03E8` S→C bank list

`u64 balance, u8 tab_id, u32 withdrawals_remaining, u8 full_update_selector`.

When `full_update_selector != 0 && tab_id == 0`, append `u8 tab_count`, then `tab_count` pairs of `(CString name, CString icon)`. Next, always append `u8 slot_update_count`, then that many slot records:

- `u8 slot, u32 item_id`.
- If `item_id != 0`: `u32 flags, u32 random_property_id`; if random-property ID is nonzero, `u32 random_property_seed`; then `u32 item_count, u32 enchant_id, u8 charges, u8 socket_count`, followed by `socket_count` records of `u8 socket_index, u32 gem_id`.

Preserve full-update selector raw byte; native checks zero/nonzero. No second content-result byte exists in native 12340 handling. All counts are u8; honor their full representable range and check count feasibility against remaining bytes before allocation/iteration. Tab name/icon reads use native `GetString` destination capacities `0x40`/`0x100`, including NUL, so maximum content is 63/255 bytes. If no NUL appears within capacity, native advances its datastore cursor past the input; the decoder returns `MissingTerminator` and does not parse later fields. The fallible S→C constructor rejects content beyond the same 63/255-byte maxima with `GuildError::OutOfRange`; encoder and length methods retain defensive checks.

### `0x03E9` C→S bank swap

GUID, then u8 source selector:

- Source `1` (bank): destination tab u8, destination slot u8, destination item ID u32, source tab u8, source slot u8, source item ID u32, raw `unknown2` u8, amount u32.
- Source `0` (inventory): bank tab u8, bank slot u8, item ID u32, then u8 mode.
  - Mode `0` (manual): player bag u8, bag slot u8, bank-to-character-transfer bool u8, split amount u32.
  - Mode `1` (automatic): auto-count u32, raw u8 field, raw u32 field.

Unknown source/mode values are malformed because native has no branch for them. Preserve `unknown2` raw: native's reviewed bank-to-bank sender emits zero, but field semantics remain unresolved. Do not append, consume, or silently accept `unknown5` remainder: no build-12340 sender emits one. Retain all IDs, selectors, amounts, and distinct slots exactly.

### `0x03EE` S→C guild-bank log result

`u8 tab, u8 entry_count`, followed by entries. Each entry is `u8 raw_event_type, GUID`, then:

- Event types `4, 5, 6, 8, 9`: u32 money.
- Every other event type: u32 item ID, u32 item count; event types `3` and `7` additionally have u8 other-tab.

Every entry ends with u32 age. Preserve unknown raw event type and parse it using native item-form fallback. There is no unix-time prefix. Count is u8; check minimum wire feasibility before allocating or iterating.

## Protocol boundary and failure behavior

Use protocol-specific public types and existing guild errors/shared checked `Reader` and `Writer`. Private fields and validating constructors establish conditional-field invariants. Check all count widths, nested minimum sizes, string terminators, checked output lengths, and capacity before committing writes. On decoder error, do not expose a partially built message. Codec limits are wire-derived only; application limits belong to callers.

## Evidence, oracle findings, fixtures

Exact native traces, pinned revision IDs, source reconciliation, exhaustive immediate-hit dispositions, and limitations are in [native-review.md](../../tests/fixtures/spec_047/native-review.md). Independent expected bytes and fixture IDs/lengths are in [fixture README](../../tests/fixtures/spec_047/README.md). Fixtures are hand-constructed synthetic bodies, not captures and not generated by reference/local codecs.

Key adjudications:

- Native `0x03E8` omits wow_messages' `content_result`; slot count is always present. Native and AzerothCore both gate tab metadata on nonzero full-update **and** tab ID zero.
- Native `0x03EE` S→C has no wow_messages `unix_time` prefix. Entry tails are conditional by event type; unknown types follow native item form, not AzerothCore's default money writer.
- Native list item fields are flags, random-property ID/conditional seed, count, enchant, charges, and sockets; do not use 2.4.3 or generic 3.3.0 layouts.
- Swap `unknown5` remainder is not emitted in build 12340. Bank-to-bank u32 is retained as raw item ID value; the following `unknown2` byte remains uninterpreted despite the reviewed sender emitting zero.
- AzerothCore policy limits and generated wow_messages size caps are not native wire validity rules.

Pinned references: `wow_messages` `c649e09477528a36472f8c05baff60c0fc7db4d6`; AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`; wowdecomp `b1c71b8bd108823bca952f16c6f83a7ad33b9648`. No source checkout modifications.

## Acceptance and completion

- Independent exact-byte read/write tests cover all 15 directions and branches; no round-trip-only evidence. Thirty-two synthetic body fixtures are indexed in the dossier: 28 ordinary canonical cases, two maximum-valid-capacity string cases, and two missing-terminator overflow cases. Zero tab/slot counts and zero log entries have exact-byte read/write/length tests. The S→C log matrix has separate exact-byte fixtures for all money selectors (4, 5, 6, 8, 9) and move-item selectors (3, 7), plus ordinary item and unknown-type fallback. Regressions include populated items with zero random-property ID/absent seed and nonzero raw swap `unknown2`.
- All 20 focused unit tests pass; five public fixture integration tests also pass. Separately constructed exact-byte writes and encoded-length agreement cover all 28 ordinary canonical fixtures and both maximum-valid-capacity string fixtures. Maximum-plus-one constructor regressions reject 64/256/8,192-byte strings for native capacities 0x40/0x100/0x2000; encode and length operations retain defensive checks. Over-capacity input strings without NUL are rejected with `MissingTerminator`, before parsing unreachable fields. Arbitrary-input properties re-encode every successful decode and verify the canonical result remains valid and semantically equal. Tests cover every fixture prefix/trailing byte, invalid booleans/selectors, count feasibility/maxima, nested conditionals, unknown log types, exact NUL-inclusive capacity, and over-capacity rejection.
- All ordinary message `encoded_body_len` APIs return `Result<usize, GuildError>` per the implementation contract, including fixed-size layouts. Size/output agreement, public docs, failure atomicity, pre-allocation feasibility, and native-derived bounds were reviewed; no arbitrary application caps were added.
- Opcode catalog, coverage, plan, bootstrap, and inbound links are updated. Nightly format check, Clippy, all-feature tests, warning-denied rustdoc, and `make check` pass. No hosted CI, live-client captures, or fuzz infrastructure is claimed.
