# SPEC-050: reputation regressions

Status: **reviewed contracts; local codec tests not implemented**.
Target: build 12340; world payloads without framing. Independent synthetic
little-endian values from the [defect ledger](../../../specs/KNOWN-ORACLE-BUGS.md).
Large IDs exercise widths; they do not assert native content membership.

| ID | File | Opcode / direction | Bytes | Expected fields |
| --- | --- | --- | --- | --- |
| REP-VISIBLE-32 | [visible-32.hex](visible-32.hex) | 0123 S→C | 4 | reputation-list index 257 |
| REP-WATCH-NONE | [watch-none.hex](watch-none.hex) | 0318 C→S | 4 | raw watched index FFFFFFFF, semantic none |
| REP-ATWAR-RAW | [atwar-raw.hex](atwar-raw.hex) | 0125 C→S | 5 | list index 257, raw request toggle 02 (nonzero true) |
| REP-ATWAR-SERVER-RAW | [atwar-server-raw.hex](atwar-server-raw.hex) | 0313 S→C | 5 | list index 257, raw state bits 02; native handler tests bit 02 |
| REP-INACTIVE-RAW | [inactive-raw.hex](inactive-raw.hex) | 0317 C→S | 5 | list index 257, raw toggle FF (true) |
| REP-STANDING-32 | [standing-32.hex](standing-32.hex) | 0124 S→C | 17 | bonus bits 0, rank-change byte 1, count 1, list index 257, standing bits FFFFF448 (-3000) |
| REP-FORCED-32 | [forced-32.hex](forced-32.hex) | 02A5 S→C | 12 | count 1, base Faction.dbc ID 00012345, rank word 4 |
| REP-INIT-ZERO | [initialize-count-zero.hex](initialize-count-zero.hex) | 0122 S→C | 4 | count 0, no records; native reader skips record loop |
| REP-INIT-ONE | [initialize-count-one.hex](initialize-count-one.hex) | 0122 S→C | 9 | count 1, flag 40, standing bits 12345678 |
| REP-INIT-128-ZEROS | [initialize-count-128-zero-records.hex](initialize-count-128-zero-records.hex) | 0122 S→C | 644 | count 128, 128 zero-valued five-byte records; synthetic standard-count size fixture, not AC capture |

Required: assert public namespaces and all raw words/scalars, independently
construct values for exact write/length comparison, every strict prefix and
trailing rejection. At-war/inactive must retain noncanonical true octets, not
round-trip them as 01. Forced reaction IDs are **not** reputation-list indices.
Additional index/scalar boundaries, unequal records and masks still need their
own fixtures. Native initialization reader evidence below establishes the
count-driven five-byte record loop and no fixed 128-record wire cap; count 128
is AzerothCore's standard emitted table size, not a native validity rule. These
fixtures are structural expectations, not captures.

## Two-source provenance

- wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`:
  `wow_message_parser/wowm/world/faction/` and corresponding Wrath codecs,
  `read_inner`, `write_into_vec`, `size`; faulty closed two-byte Faction fields,
  six-byte standing records and flag interpretation. No attached fixtures for
  the five visible/standing/watched/inactive/at-war declarations.
- AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`:
  `src/server/game/Reputation/ReputationMgr.cpp:165–262`,
  `ReputationMgr::{SendForceReactions,SendVisible,SendState,SendInitialReputations}`;
  `ReputationMgr.h:39–49`, `RepListID = uint32`;
  `src/server/game/Handlers/CharacterHandler.cpp:1292–1301,1338–1353`,
  at-war/watched/inactive readers use u32 indices and u8 scalar toggles.
- Adopt exercised writer/reader widths and keep distinct namespaces. Scalar
  truth is an observation; retain underlying byte. No faction gameplay policy.

## Native count and server-at-war evidence

Original client binary `/tmp/wrath-protocol-research/native-fetch/archive-wow-0.exe`,
SHA-256 `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`,
Binana profile `3.3.5a-windows-386`: `CGReputationInfo__OnInitializeFactions`
at `0x005D2E30–0x005D2EA3` is registered for opcode `0x0122` by
`CGReputationInfo__InitializeGame` at `0x005D2EB0–0x005D2F86`. Handler reads a
u32 count, then loops count times reading one u8 and one u32 per record. No
fixed 128-count parser check appears; 128 is AzerothCore's standard output
count. Higher faction indexes may lack client-side DBC application, which is
not a wire count rule. Native parser evidence does not establish strict
trailing-byte rejection or validate arbitrary incomplete/huge declared counts;
codec must prove count feasibility against remaining bytes before looping.

The same registered reputation handler table maps `0x0313` to
`CGReputationInfo__OnSetFactionAtWar` (`0x005D0850–0x005D08CE`). It calls the
native u32 reader at `0x0047B3C0`, then u8 reader at `0x0047B340`; the loaded
byte is tested with mask `0x02` and used to set/clear only that state bit.
The native handler establishes S→C applicability and the five-byte minimum
shape, not trailing-byte policy. The tracked synthetic literal
`REP-ATWAR-SERVER-RAW` is independent from the native disassembly and distinguishes
this bit-mask field from `CMSG_SET_FACTION_ATWAR`'s nonzero boolean semantics.
The pinned wow_messages checkout has no declaration/codec; pinned AzerothCore
has only opcode registration (`STATUS_NEVER`) and no operational writer. No
two-source agreement is claimed.


[Owning plan](../../../.codex/spec-050-implementation-plan.md).
