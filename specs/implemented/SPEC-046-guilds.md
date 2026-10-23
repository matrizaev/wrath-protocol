# SPEC-046: Guild messages

Status: implemented and archived.

**Delivery:** 28 codec-bearing opcode slots / 31 directional codecs and one reviewed catalog-only/nonblocking slot. Public codecs live in `world::messages::guild`; no runtime, application model, generated source, reference-code dependency, or policy validation was added.

Prerequisite: [SPEC-045](SPEC-045-channels-and-voice-control.md). The active work queue advances to SPEC-048 after SPEC-047 completion; this record preserves SPEC-046 contract and delivery evidence.

## Scope and dispositions

| Opcode | Message | Direction | Status |
| --- | --- | --- | --- |
| `0x0054` | `CMSG_GUILD_QUERY` | C→S | implemented |
| `0x0055` | `SMSG_GUILD_QUERY_RESPONSE` | S→C | implemented |
| `0x0081` | `CMSG_GUILD_CREATE` | C→S | reviewed catalog-only / nonblocking; no body claim |
| `0x0082` | `CMSG_GUILD_INVITE` | C→S | implemented |
| `0x0083` | `SMSG_GUILD_INVITE` | S→C | implemented |
| `0x0084` | `CMSG_GUILD_ACCEPT` | C→S | implemented; empty body |
| `0x0085` | `CMSG_GUILD_DECLINE` | C→S | implemented; empty body |
| `0x0086` | `SMSG_GUILD_DECLINE` | S→C | implemented |
| `0x0087` | `CMSG_GUILD_INFO` | C→S | implemented; empty body |
| `0x0088` | `SMSG_GUILD_INFO` | S→C | implemented |
| `0x0089` | `CMSG_GUILD_ROSTER` | C→S | implemented; empty body |
| `0x008A` | `SMSG_GUILD_ROSTER` | S→C | implemented |
| `0x008B` | `CMSG_GUILD_PROMOTE` | C→S | implemented |
| `0x008D` | `CMSG_GUILD_LEAVE` | C→S | implemented; empty body |
| `0x008E` | `CMSG_GUILD_REMOVE` | C→S | implemented |
| `0x008F` | `CMSG_GUILD_DISBAND` | C→S | implemented; empty body |
| `0x0090` | `CMSG_GUILD_LEADER` | C→S | implemented |
| `0x0091` | `CMSG_GUILD_MOTD` | C→S | implemented |
| `0x0092` | `SMSG_GUILD_EVENT` | S→C | implemented |
| `0x0093` | `SMSG_GUILD_COMMAND_RESULT` | S→C | implemented |
| `0x01F1` | `MSG_SAVE_GUILD_EMBLEM` | C→S, S→C | implemented; distinct request/response bodies |
| `0x0231` | `CMSG_GUILD_RANK` | C→S | implemented |
| `0x0232` | `CMSG_GUILD_ADD_RANK` | C→S | implemented |
| `0x0233` | `CMSG_GUILD_DEL_RANK` | C→S | implemented; empty body |
| `0x0234` | `CMSG_GUILD_SET_PUBLIC_NOTE` | C→S | implemented |
| `0x0235` | `CMSG_GUILD_SET_OFFICER_NOTE` | C→S | implemented |
| `0x02FC` | `CMSG_GUILD_INFO_TEXT` | C→S | implemented |
| `0x03FD` | `MSG_GUILD_PERMISSIONS` | C→S, S→C | implemented; empty request / fixed response |
| `0x03FF` | `MSG_GUILD_EVENT_LOG_QUERY` | C→S, S→C | implemented; empty request / counted response |

`0x008C CMSG_GUILD_DEMOTE` belongs to SPEC-044. Guild-bank opcodes belong to SPEC-047. Socket/session orchestration, application conversions, persistence, and gameplay policy remain caller-owned.

The final `0x0081` disposition is bounded to unmodified build 12340. The two pinned reference sources contain a CString candidate; native client review finds no sender, receiver registration, or body contract. AzerothCore's registered handler only logs the request as a possible cheat. Keep catalog metadata visible and `CodecStatus::Unimplemented`; do not add guessed empty, CString, or opaque codec. Exact source-positive leads and native numeric-hit adjudication are in the [evidence dossier](../../docs/evidence/spec-046-review.md#0x0081-cmsg_guild_create-disposition).

## Wire contract

All integers are little-endian unless stated. `CString` fields are owned raw bytes and include one wire NUL; they are not decoded as UTF-8. Listed maxima are content bytes excluding that NUL, based on native buffer capacity or explicit sender checks. Numeric selectors, flags, GUIDs, counts not explicitly capped by native storage, and calendar/float bit patterns remain raw.

| Message/direction | Body layout and conditions |
| --- | --- |
| `0x0054` C→S | guild id `u32` |
| `0x0055` S→C | guild id `u32`; guild name CString ≤95; ten rank-name CStrings ≤63 each; five emblem `u32`s; trailing rank-count `u32` |
| `0x0082` C→S | target-name CString ≤48 |
| `0x0083` S→C | inviter CString ≤47; guild-name CString ≤95 |
| `0x0084`, `0x0085`, `0x0087`, `0x0089`, `0x008D`, `0x008F`, `0x0233` C→S | empty body; each is an active opcode-only native send |
| `0x0086` S→C | player-name CString ≤47 |
| `0x0088` S→C | guild-name CString ≤95; packed calendar raw `u32`; member count `u32`; account count `u32` |
| `0x008A` S→C | member count `u32`; MOTD CString ≤515; guild-info CString ≤2,003; rank count `u32` (native fixed capacity 10); each rank is rights `u32`, money/day `u32`, then six `(tab rights u32, slots/day u32)` pairs (56 bytes/rank); then declared member-count records. Member record: full GUID `u64`, raw status `u8`, name CString ≤47, rank `u32`, level/class/gender `u8` each, area `u32`, offline-time raw `f32` bits iff status is zero, public-note CString ≤127, officer-note CString ≤127. Every nonzero status uses the online layout and is retained. |
| `0x008B`, `0x008E`, `0x0090` C→S | target-name CString ≤48 |
| `0x0091` C→S | MOTD CString ≤515. Native UI sender scrubs to at most 128 Unicode code points, but that UI transformation is not a raw-byte codec rule. |
| `0x0092` S→C | raw event selector `u8`; description count `u8` (0..=3); that many CStrings ≤1,023 each; full GUID `u64` iff selector is 3, 4, 12, or 13. Unknown selectors remain raw and use no GUID tail. |
| `0x0093` S→C | raw command `u32`; name CString ≤95; raw result `u32` |
| `0x01F1` C→S | full NPC GUID `u64`; five raw emblem `u32`s |
| `0x01F1` S→C | raw result `u32` |
| `0x0231` C→S | raw rank id `u32`; rights `u32`; rank name CString ≤63; money/day `u32`; six `(tab rights u32, slots/day u32)` pairs |
| `0x0232` C→S | rank-name CString ≤63 |
| `0x0234`, `0x0235` C→S | target-name CString ≤47; public/officer note CString ≤127 |
| `0x02FC` C→S | guild-info CString ≤2,003. Native UI sender scrubs to at most 500 Unicode code points; codec retains byte-level wire representation. |
| `0x03FD` C→S | empty body |
| `0x03FD` S→C | rank `u32`; rights `u32`; money/day `u32`; purchased-tab count `u8`; six `(tab rights u32, slots/day u32)` pairs; fixed 61 bytes |
| `0x03FF` C→S | empty body |
| `0x03FF` S→C | event count `u8`; each record: raw type `u8`, primary full GUID `u64`; second full GUID `u64` unless type is 2 or 6; rank `u8` iff type is 3 or 4; age/time `u32`. Unknown types use second-GUID/no-rank layout and remain raw. Count is all u8-representable values 0..=255. |

Native `SMSG_GUILD_EVENT` stores at most three descriptions. Native roster stores ten rank records. Native event-log UI caps its stored and parsed entries at 100 but wire count remains `u8`; the codec decodes/encodes every declared record through 255. This is not an application limit. The count-driven roster/event-log parsers check minimum-size feasibility against remaining bytes before allocation/iteration; the named `u32::MAX` roster-count regression verifies the exact minimum-region truncation (or checked multiplication overflow on narrower targets), not an allocation failure. Nested CStrings remain within their enclosing body. Constructors make conditional tails explicit and reject inconsistent GUID/offline-time/rank presence.

## Evidence and reference adjudication

Mandatory comparison covered native build-12340 disassembly, pinned wowdecomp, matching AzerothCore, and pinned wow_messages. Exact source functions, addresses, revisions, numeric-hit classification, and trace limitations are recorded in the [SPEC-046 evidence dossier](../../docs/evidence/spec-046-review.md). Native client PE identity: SHA-256 `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`; reusable disassembly and extraction scripts are in `.upstream/native-12340/`.

Four wow_messages mismatches are overridden by native plus corroborating AzerothCore evidence:

1. Query response candidate omits trailing rank-count `u32`; native `GuildStats_C::Unpack` and AC writer include it.
2. 3.3.5 roster candidate inserts extra `u32 unknown` after member GUID; native and AC place status `u8` next.
3. Guild-event candidate omits the GUID tail for selectors 3/4/12/13; native and AC include it.
4. `GuildLogEvent` candidate uses selectors 0/1 for rank and 3/4 for the second GUID. Native and AC use 3/4 for rank and 2/6 to omit the second GUID; `S046-SC-03FF-EVENT-LOG-BRANCHES` independently exercises both contracts' contrasting branches. The codec follows the native layout. Exact native instructions and source paths are in the [evidence dossier](../../docs/evidence/spec-046-review.md#four-source-comparison-and-adjudication) and [ORACLE-046](../KNOWN-ORACLE-BUGS.md#oracle-046-guild-event-log-selector-branches).

AzerothCore gameplay restrictions and its configurable event-log retention are not promoted to native wire-validity rules. Native handler code does not establish whole-frame EOF/trailing-byte policy; strict suffix rejection applies to this crate's complete-body API only.

## Architecture and public API

Hand-maintained public types/codecs are under `src/world/messages/guild/`; the family is re-exported by `world::messages::guild`. Client-originated message types expose `OPCODE: u32`; server-originated types expose `OPCODE: u16`. Different-layout directions sharing `0x01F1`, `0x03FD`, and `0x03FF` use distinct `Cmsg`/`Smsg` names (`CmsgSaveGuildEmblem`/`SmsgSaveGuildEmblem`, `CmsgGuildPermissions`/`SmsgGuildPermissions`, and `CmsgGuildEventLogQuery`/`SmsgGuildEventLogQuery`). They reuse shared `Reader`, `Writer`, `Guid`, `F32Bits`, `PackedCalendarTime`, and `WireCString`; `wire.rs` contains only thin guild-specific bounded-string/count/size composition around shared primitives. No dependencies or code generator were added. Errors are typed `GuildError`s. Independent flat `GuildBankRights`, `GuildRankPermissions`, `GuildInfoRecord`, and `GuildPermissions` expose documented public fields and use struct literals; conditional/string-bounded message records retain validated APIs. Failures occur before returning partially constructed messages/output; decoders do not read beyond their input, and writers return their errors without stateful crypto side effects.

## Fixtures and tests

Twenty-four valid synthetic independent literal files and one malformed `u32::MAX` roster-member-count fixture are indexed in [`tests/fixtures/spec_046/README.md`](../../tests/fixtures/spec_046/README.md). Twelve public tests in `tests/spec_046.rs` exercise all 31 codec directions. `independently_constructed_messages_match_write_fixtures` checks separately constructed values against independent literal bytes and lengths in every direction, including every event GUID selector and event-log record branch. Read tests cover every strict fixture prefix, trailing-byte rejection, roster online/offline branches, raw permission masks, decoder acceptance at native string maxima and rejection above them, native string/rank/event bounds, malformed counts, maximum ten roster ranks, maximum 255 event-log records, opcode direction/status, and arbitrary-input decode/re-encode properties.

No capture or native client execution is claimed. Fuzz infrastructure remains unavailable; property tests are not fuzz assurance. Hosted CI has not run.

## Local completion checks

All required local gates passed:

- `cargo +nightly fmt --all --check`
- `cargo clippy --all-targets --all-features -- -D warnings`
- `cargo test --all-features` (includes architecture tests and doctests)
- `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features`
- `make check`
- Focused `cargo test --test architecture`

Cargo.toml declares no crate feature matrix. Fuzz infrastructure, hosted CI, packet captures, and native-client execution remain unavailable or unclaimed; property tests are not fuzz assurance.
