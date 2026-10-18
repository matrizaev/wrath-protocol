# SPEC-034: item-use prefix and trajectory order

Status: **item-use research cases do not implement CMSG_USE_ITEM or complete cast-target/flag coverage**. Build 12340, opcode 00AB C→S, `CMSG_USE_ITEM`, world body only. Ten other inventory bodies are implemented provisionally under SPEC-070 and tested in `tests/spec_034.rs`.
All bytes hand-constructed; no oracle encoder or capture.

## Frozen fields for these cases

| Offset | Field |
| --- | --- |
| 0 | bag FF (retain raw sentinel) |
| 1 | slot 18 |
| 2 | cast count 05; no separate spell-index octet |
| 3..7 | spell ID 11223344, LE |
| 7..15 | full item GUID 0807060504030201, LE |
| 15..19 | glyph index AABBCCDD, LE; no gameplay membership test |
| 19 | cast flags 00 or 02 |
| 20..24 | SpellCastTargets u32 mask 0; no selected target fields |

Bit 02 selects trajectory **after targets**: F32Bits elevation, F32Bits speed,
u8 movement-present. A zero present byte ends the body. A nonzero byte selects
u32 LE embedded movement opcode, packed mover GUID, then MovementInfo. Full
unknown cast bits, target-mask branches and embedded opcode admission need their
own reviewed tables before the complete spec handoff; these cases do not settle
those questions or authorize a general arbitrary-opcode nested decoder.

| ID | File | Bytes | Additional expected fields / result |
| --- | --- | --- | --- |
| ITEM-USE-BASE | [use-base.hex](use-base.hex) | 24 | flags 00, no trajectory |
| ITEM-USE-TRAJECTORY | [use-trajectory.hex](use-trajectory.hex) | 33 | flags 02, elevation bits 3F800000 (1), speed bits 40000000 (2), movement-present 0 |
| ITEM-USE-MOVEMENT | [use-movement.hex](use-movement.hex) | 68 | flags 02, same trajectory, present 1, embedded MSG_MOVE_STOP 000000B7, mover 0, movement flags/extra flags 0, timestamp 11223344, XYZO (1,2,3,4), fall-time bits 01020304 |
| ITEM-USE-TRAILING | [use-trailing.hex](use-trailing.hex) | 25 | base plus 00; trailing-byte error at offset 24, not reference's minimum-size success |

For positive rows, independently assert every public field, literal write and
exact size. Every strict prefix fails with truncation for these selected layouts;
appended data fails complete-boundary validation. Selected trajectory presence
must agree with flags at construction. Embedded base MovementInfo adds 30 bytes
and does not itself include a mover GUID. SPEC-018 must close its remaining
semantic-order research before dependent implementation; this sample has no
jump/pitch/transport branches.

## Source comparison

- wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`:
  `wow_message_parser/wowm/world/item/cmsg_use_item.wowm:36–63`;
  `wow_world_messages/src/world/wrath/cmsg_use_item.rs`,
  `read_inner:49–132`, `write_into_vec:564–634`, `size` and source tests.
  Wrong Wrath prefix retains TBC spell-index byte; trajectory precedes targets;
  minimum size becomes 25 instead of 24. Attached item-use fixture is version
  1.12, not native 12340 evidence. ClientCastFlags is wrongly an exclusive enum
  despite native bit predicate; do not copy that model.
- AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`:
  `src/server/game/Handlers/SpellHandler.cpp`,
  `WorldSession::HandleUseItemOpcode:58–195` reads bag, slot, cast count, spell,
  full item GUID, glyph, flags; calls `targets.Read`, then `HandleClientCastFlags`.
  `HandleClientCastFlags:35–56` tests bit 02, reads trajectory/presence, then
  u32 opcode and `HandleMovementOpcodes`.
  `src/server/game/Spells/Spell.cpp:126–177`, `SpellCastTargets::Read`: zero
  mask consumes four bytes and selects no target tail.
- Supplemental WowPacketParser
  `bdb1f22f134a7b324b689aa0462677d7b5125dea`:
  `WowPacketParser/Parsing/Parsers/ItemHandler.cs:91–121`, `HandleUseItem2`,
  applicable from build 9183, corroborates prefix and targets-before-trajectory.
  Numeric 12340 mapping is 00AB. No native capture is supplied here.

## SPEC-070 provisional inventory bodies

These literals are independent synthetic message bodies, not captures. Exact
reader/writer evidence is in the [native dossier](../../../docs/evidence/spec-070-native-review.md)
and owner plan. All public tests use complete body APIs, compare fields and
literal writes, reject every strict prefix and trailing bytes, and preserve raw
values. `CMSG_USE_ITEM` remains outside the SPEC-070 codec slice.

| Fixture ID | File | Direction / body | Bytes |
| --- | --- | --- | ---: |
| `S034-010A-CS-AUTOEQUIP-RAW` | `autoequip-item.hex` | C→S, two u8 | 2 |
| `S034-010B-CS-AUTOSTORE-BAG-RAW` | `autostore-bag-item.hex` | C→S, three u8 | 3 |
| `S034-010C-CS-SWAP-RAW` | `swap-item.hex` | C→S, four ordered u8 | 4 |
| `S034-010D-CS-SWAP-INVENTORY-RAW` | `swap-inventory-item.hex` | C→S, destination then source u8 | 2 |
| `S034-010E-CS-SPLIT-U32` | `split-item-u32-count.hex` | C→S, four u8 + raw u32 amount | 8 |
| `S034-010F-CS-AUTOEQUIP-FULL-GUID` | `autoequip-item-slot-full-guid.hex` | C→S, full GUID + u8 | 9 |
| `S034-0111-CS-DESTROY-SIX-OCTETS` | `destroy-item-six-octets.hex` | C→S, six raw u8 | 6 |
| `S034-0112-SC-INVENTORY-SUCCESS` | `inventory-failure-success.hex` | S→C, result zero | 1 |
| `S034-0112-SC-INVENTORY-UNKNOWN-RESULT` | `inventory-failure-unknown-result.hex` | S→C, unknown nonzero raw result + base fields | 18 |
| `S034-0112-SC-INVENTORY-REQUIRED-LEVEL` | `inventory-failure-required-level.hex` | S→C, result 1 + u32 | 22 |
| `S034-0112-SC-INVENTORY-PURCHASE-LEVEL` | `inventory-failure-purchase-level.hex` | S→C, result 87 + u32 | 22 |
| `S034-0112-SC-INVENTORY-BIND-CONFIRM` | `inventory-failure-bind-confirm.hex` | S→C, result 81 + full GUID/u32/full GUID | 38 |
| `S034-0112-SC-INVENTORY-LIMIT-COUNT` | `inventory-failure-limit-count.hex` | S→C, result 84 + u32 | 22 |
| `S034-0112-SC-INVENTORY-LIMIT-SOCKETED` | `inventory-failure-limit-socketed.hex` | S→C, result 85 + u32 | 22 |
| `S034-0112-SC-INVENTORY-LIMIT-EQUIPPED` | `inventory-failure-limit-equipped.hex` | S→C, result 89 + u32 | 22 |
| `S034-0166-SC-ITEM-PUSH-RAW-ENUMS` | `item-push-result-raw-enums.hex` | S→C, fixed fields/raw u32 catalog values | 45 |
| `S034-01A5-SC-BUY-FAILED-RAW-RESULT` | `buy-failed-raw-result.hex` | S→C, full GUID/u32/u8 | 13 |

The item-action layouts follow native senders and AzerothCore `ItemPackets.cpp`
readers. `CMSG_SPLIT_ITEM` amount remains u32 despite native-side 1..255 checks.
`CMSG_DESTROYITEM` remains six octets even though native emits its final four
bytes through one u32 write. `SMSG_ITEM_PUSH_RESULT` preserves enum-like u32s,
slot sentinels and GUID bits. `SMSG_BUY_FAILED` is exactly 13 bytes; emulator
param extensions are not part of the native reader body.

For `SMSG_INVENTORY_CHANGE_FAILURE`, native reads one-byte success or a
nonzero-result base of two full GUIDs plus raw subclass byte. Results 1/87 add a
required-level u32; result 81 adds full GUID/u32/full GUID; results 84/85/89 add
one category u32. Other and unknown nonzero results have only the base tail.
This native contract overrides the incomplete wow_messages result-1-only
conditional; see `ORACLE-034-INVENTORY-CHANGE-FAILURE`.

AzerothCore `Player::SendBuyError` may write an extra u32 when its `param` is
nonzero; native `OnBuyFailed` reads no such word and reviewed callsites use zero.
The provisional codec rejects that extension as trailing bytes.

[Owning plan](../../../.codex/spec-034-implementation-plan.md).
