# SPEC-050: reputation regressions

Status: **reviewed contracts; local codec tests not implemented**.
Target: build 12340; world payloads without framing. Independent synthetic
little-endian values from the [defect ledger](../../../specs/KNOWN-ORACLE-BUGS.md).
Large IDs exercise widths; they do not assert native content membership.

| ID | File | Opcode / direction | Bytes | Expected fields |
| --- | --- | --- | --- | --- |
| REP-VISIBLE-32 | [visible-32.hex](visible-32.hex) | 0123 S→C | 4 | reputation-list index 257 |
| REP-WATCH-NONE | [watch-none.hex](watch-none.hex) | 0318 C→S | 4 | raw watched index FFFFFFFF, semantic none |
| REP-ATWAR-RAW | [atwar-raw.hex](atwar-raw.hex) | 0125 C→S | 5 | list index 257, raw toggle 02 (true) |
| REP-INACTIVE-RAW | [inactive-raw.hex](inactive-raw.hex) | 0317 C→S | 5 | list index 257, raw toggle FF (true) |
| REP-STANDING-32 | [standing-32.hex](standing-32.hex) | 0124 S→C | 17 | bonus bits 0, rank-change byte 1, count 1, list index 257, standing bits FFFFF448 (-3000) |
| REP-FORCED-32 | [forced-32.hex](forced-32.hex) | 02A5 S→C | 12 | count 1, base Faction.dbc ID 00012345, rank word 4 |

Required: assert public namespaces and all raw words/scalars, independently
construct values for exact write/length comparison, every strict prefix and
trailing rejection. At-war/inactive must retain noncanonical true octets, not
round-trip them as 01. Forced reaction IDs are **not** reputation-list indices.
Additional index/scalar boundaries, unequal records, masks and initialization
counts still need their own fixtures. Initialization native count restriction
remains unresolved; these six cases do not close SPEC-050.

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

[Owning plan](../../../.codex/spec-050-implementation-plan.md).
