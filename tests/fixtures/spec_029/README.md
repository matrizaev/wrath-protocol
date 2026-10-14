# SPEC-029: unresolved resurrection-request tails

**Conflicting source evidence only. No native acceptance/rejection decision.**
Build 12340 target, opcode 015B S→C, `SMSG_RESURRECT_REQUEST`, world body only.
Synthetic caster GUID 0, empty player-resurrector name, advertised name size 1
including its NUL. All bytes are hand-transcribed consequences of source paths.

| ID | File | Bytes | Source behavior |
| --- | --- | --- | --- |
| RESURRECT-GTKER | [unresolved/request-reference.hex](unresolved/request-reference.hex) | 14 | full GUID, u32 name size 1, NUL name, one Bool called player |
| RESURRECT-AC | [unresolved/request-ac.hex](unresolved/request-ac.hex) | 15 | std::string emits NUL, explicit uint8(0), then player-case uint8(0) |
| RESURRECT-AC-NO-TIMER | [unresolved/request-ac-no-timer.hex](unresolved/request-ac-no-timer.hex) | 19 | AC body above plus uint32(0) selected by SPELL_ATTR3_NO_RES_TIMER |

A ByteBuffer reservation hint is not actual wire size. AC's string append
already writes NUL; ignoring that helper would miss one octet. Its normal
player-case output happens to fit the supplemental parser's two booleans after
the name, but AC comments label different meanings. The optional extra u32
is not selected by a field in this packet and is not present in the pre-4.x
supplemental parser. Do not infer a universally optional arbitrary tail or copy
later-client spell-ID fields into Wrath.

## Source comparison

- wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`:
  `wow_message_parser/wowm/world/resurrect/smsg_resurrect_request.wowm`;
  `wow_world_messages/src/world/shared/smsg_resurrect_request_vanilla_tbc_wrath.rs`,
  `read_inner`, `write_into_vec`, `size`: sized CString plus one boolean;
  no attached message tests. Shared version tag alone does not settle Wrath tail.
- AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`:
  `src/server/game/Spells/Spell.cpp:5232–5253`, `Spell::SendResurrectRequest`;
  `src/server/shared/Packets/ByteBuffer.h:212–226`,
  `operator<<(std::string_view)` and string delegation append NUL.
  Follow both default and NO_RES_TIMER branches, not constructor capacity.
- Supplemental WowPacketParser
  `bdb1f22f134a7b324b689aa0462677d7b5125dea`:
  `WowPacketParser/Parsing/Parsers/MiscellaneousHandler.cs:263–274`,
  `HandleResurrectRequest`: guid, name length, CString, sickness Bool, timer Bool;
  spell-ID u32 only from build 13623, not 12340. No native capture supplied.

Needed closure: native 12340 receive layout/semantics for player and creature
names, timer/sickness octets and NO_RES_TIMER behavior. These files expose the
conflict; neither one-source regression nor parser majority resolves it.

[Owning plan](../../../.codex/spec-029-implementation-plan.md).
