# SPEC-036 — Loot and rolls

Status: **implemented and archived**. Canonical scope covers all 23 catalog rows: 22 admitted opcode slots produce 23 directional body codecs (`MSG_RANDOM_ROLL` has both directions); `SMSG_DYNAMIC_DROP_ROLL_RESULT` (`0x0469`) has a reviewed catalog-only, nonblocking disposition and no codec. Local implementation gates and evidence limits are recorded below.

## Scope and ownership

Build 12340 messages for loot opening/release, items and money, loot-roll results, master-loot assignment, random rolls, and opt-out. Wire codecs only; no loot eligibility, ownership, item mutation, winner selection, application authorization, or server policy.

The owning facade is `src/world/messages/loot/mod.rs`; message values and codecs are separate from framing and transport. Public message types are listed in the facade. Shared `Reader`, `Writer`, `Guid`, `PackedGuid`, and `WireCString` primitives are reused. No dependency or generator was added.

Direction is from the client’s perspective. Fixed-width words are little-endian. Raw flags, method/selector values, slots, counts, votes, result bytes, and uninterpreted fields remain raw wire values unless a branch selector or byte representation itself requires validation.

## Admitted wire contracts

| Opcode | Message | Direction | Body contract |
| --- | --- | --- | --- |
| `0x0108` | `CMSG_AUTOSTORE_LOOT_ITEM` | C→S | `slot:u8` (1 byte) |
| `0x0109` | `CMSG_STORE_LOOT_IN_SLOT` | C→S | Three raw octets (3 bytes); native-only layout |
| `0x015D` | `CMSG_LOOT` | C→S | Full `Guid<u64>` (8 bytes) |
| `0x015E` | `CMSG_LOOT_MONEY` | C→S | Empty body |
| `0x015F` | `CMSG_LOOT_RELEASE` | C→S | Full `Guid<u64>` (8 bytes) |
| `0x0160` | `SMSG_LOOT_RESPONSE` | S→C | Full GUID + method byte. Method `0` branch: one error byte and end (10 bytes total). Other method values: `gold:u32`, `count:u8`, then `count` 22-byte item records; body length `14 + 22*count`. |
| `0x0161` | `SMSG_LOOT_RELEASE_RESPONSE` | S→C | Full GUID + raw status byte (9 bytes) |
| `0x0162` | `SMSG_LOOT_REMOVED` | S→C | Raw slot byte (1 byte) |
| `0x0163` | `SMSG_LOOT_MONEY_NOTIFY` | S→C | `amount:u32` + raw byte (5 bytes) |
| `0x0164` | `SMSG_LOOT_ITEM_NOTIFY` | S→C | Full GUID + two raw bytes + raw `u32` + NUL-terminated raw string; native-only layout |
| `0x0165` | `SMSG_LOOT_CLEAR_MONEY` | S→C | Empty body |
| `0x01FB` | `MSG_RANDOM_ROLL` | C→S | `minimum:u32`, `maximum:u32` (8 bytes) |
| `0x01FB` | `MSG_RANDOM_ROLL` | S→C | `minimum:u32`, `maximum:u32`, `result:u32`, full GUID (20 bytes) |
| `0x029E` | `SMSG_LOOT_ALL_PASSED` | S→C | Full GUID + four raw `u32` words (24 bytes) |
| `0x029F` | `SMSG_LOOT_ROLL_WON` | S→C | Full GUID + four raw `u32` words + full GUID + two raw bytes (34 bytes) |
| `0x02A0` | `CMSG_LOOT_ROLL` | C→S | Full GUID + raw `u32` slot + raw vote byte (13 bytes) |
| `0x02A1` | `SMSG_LOOT_START_ROLL` | S→C | Full GUID + seven `u32` words + raw flags byte (37 bytes) |
| `0x02A2` | `SMSG_LOOT_ROLL` | S→C | Full GUID + raw `u32` + full GUID + three `u32` words + three raw bytes (35 bytes) |
| `0x02A3` | `CMSG_LOOT_MASTER_GIVE` | C→S | Full GUID + raw slot byte + full GUID (17 bytes) |
| `0x02A4` | `SMSG_LOOT_MASTER_LIST` | S→C | `count:u8`, then `count` full GUIDs; body length `1 + 8*count` |
| `0x03F9` | `SMSG_LOOT_LIST` | S→C | Full GUID + two packed GUIDs; body length 10–26 bytes |
| `0x0409` | `CMSG_OPT_OUT_OF_LOOT` | C→S | Raw `u32` (4 bytes) |
| `0x04FD` | `SMSG_LOOT_SLOT_CHANGED` | S→C | Full GUID + raw byte + five raw `u32` words (29 bytes); native-only layout |

A `SMSG_LOOT_RESPONSE` item record is `slot:u8`, `item_id:u32`, `count:u32`, `display_id:u32`, `suffix:u32`, `property_id:u32`, and `slot_type:u8` (22 bytes). The public response type makes error and success bodies distinct; error responses contain no success tail. All other response method values are retained as raw values and use the success-shaped tail, without gameplay validation.

`SMSG_LOOT_START_ROLL` contains seven words after the GUID. The word sequence includes `item_count`; the 37-byte layout follows native reads and AzerothCore writes and intentionally overrides wow_messages’ six-word/33-byte declaration. The native client’s 18-item display clamp does not bound the wire count in `SMSG_LOOT_RESPONSE`.

The string in `SMSG_LOOT_ITEM_NOTIFY` is raw non-UTF-8 data terminated by NUL. Native copies into a 64-byte local buffer, but that buffer size is not a wire-validity limit. Packed GUID values preserve represented GUID data; the packed encoding is read with the shared checked primitive.

## Non-codec disposition

`0x0469` (`SMSG_DYNAMIC_DROP_ROLL_RESULT`, S→C) remains in the opcode catalog but has no body codec. Reviewed native dispatch and sender/receiver correlation found no applicable path. Its two native literal hits are unrelated (`Script_GetRaidRosterInfo` and `LoadAddOnEnableState`); pinned AzerothCore marks it `STATUS_NEVER`, and pinned wow_messages has no declaration. This is a bounded catalog-only/nonblocking decision, not a claim that no other implementation or historical protocol ever used the opcode.

Three admitted layouts are supported from native paths despite missing operational AzerothCore handlers/writers and wow_messages bodies: `0x0109`, `0x0164`, and `0x04FD`. Their source limits and exact native paths are documented in the dossier.

## Validation, errors, and failure behavior

Complete-body decoders reject truncation, malformed terminated strings, impossible count/remaining-byte combinations, allocation failure, and trailing bytes with typed errors. Count feasibility is checked against remaining bytes before allocation or iteration. Length calculations use checked arithmetic; encode paths validate size before output construction. Empty bodies accept only zero input. No application-level caps are added where the native representation does not establish one.

Decoded raw fields remain wire-valid values, not proof of application eligibility or authorization. Normal returned errors do not silently consume caller-owned input or mutate persistent codec state; these body codecs are stateless. Allocation failure is reported distinctly where the shared helpers support it. Dependency panic guarantees are not relevant to this codec scope.

## Evidence and decisions

Mandatory pinned references:

- wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`
- AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`
- Native 3.3.5a build-12340 image SHA-256 `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`

Reviewed native paths control over contradictory source declarations. Native `CGPlayer_C__OnLootResponse` establishes the error-only body, and `LootRoll__Start` establishes seven start-roll words. AzerothCore’s operational `Group::SendLootStartRoll` writer independently includes `item_count`. Native send/read paths establish the admitted native-only bodies. Full path ranges, dispatcher and helper review, per-message AzerothCore/wow_messages comparison, limitations, and the `0x0469` false-positive analysis are in the [native/source review dossier](../../tests/fixtures/spec_036/native-review.md). Reviewed corrections are recorded as [`ORACLE-036-LOOT-ERROR`](../KNOWN-ORACLE-BUGS.md#oracle-036-loot-error-error-response-has-no-success-tail) and [`ORACLE-036-LOOT-START-ROLL-COUNT`](../KNOWN-ORACLE-BUGS.md#oracle-036-loot-start-roll-count-native-body-includes-item_count).

Reusable extracts were generated from the existing pinned PE/disassembly by `.upstream/native-12340/cache-spec-036-evidence.py`; exact hashes and address ranges are in `.upstream/native-12340/spec-036/manifest.json`. No new client disassembly or execution was performed. The cache README, root manifest, and checksums index the retained research artifacts. Generated static disassembly is evidence only after the documented control-flow review; it does not establish captures, packet boundaries, EOF policy, or client/server interoperability.

## Independent tests and fixtures

`tests/fixtures/spec_036/README.md` indexes 25 independent exact-byte message-body fixtures; `tests/fixtures/spec_036/native-review.md` holds the evidence record. `tests/spec_036.rs` exercises all admitted directions through the public codecs and catalog status, including exact bytes, lengths, branches, truncation, malformed values, trailing bytes, count boundaries, raw unknown values, and arbitrary input/property checks. Named regressions cover the error-only response and 37-byte start-roll body. Fixture identifiers and intended fields are independent of codec output; round trips supplement these literals.

**Local gates:** passed on the final worktree: `cargo +nightly fmt --all --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-features` (including doctests and architecture tests), `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features`, and `make check`. Focused `cargo test --test spec_036` also passes (16 tests). No fuzz target/smoke infrastructure is available in this worktree; arbitrary-input/property tests do not constitute fuzz assurance. No captures, client execution, hosted CI, or interoperability assurance are claimed.

## Status index

Coverage rows and opcode links are in [`COVERAGE.md`](../COVERAGE.md); SPEC-038 and SPEC-039 have since completed, and SPEC-040 is next numeric owner. See the [fixture index](../../tests/fixtures/README.md) and [project oracle policy](../../docs/oracles.md).
