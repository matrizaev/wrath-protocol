# SPEC-034: item-use prefix and trajectory order

Status: **reviewed cases, not complete cast-target/flag coverage**. No local
codec tests. Build 12340, opcode 00AB C→S, `CMSG_USE_ITEM`, world body only.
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

[Owning plan](../../../.codex/spec-034-implementation-plan.md).
