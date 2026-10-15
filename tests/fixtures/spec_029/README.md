# SPEC-029: Resurrection-request evidence

Build 12340 target, opcode `0x015B` S→C, world body only. Synthetic literals,
not packet captures.

Native client disassembly confirms a minimum consumed shape of GUID `u64`, name
region length `u32`, that many name-region bytes, then two `u8` values. The
15-byte fixture below demonstrates the empty-name minimum. Native evidence does
not establish trailing-byte rejection, trailing-octet semantics, or the optional
AzerothCore `NO_RES_TIMER` tail. Do not treat this evidence as a complete strict
message contract.

| ID | File | Bytes | Evidence scope |
| --- | --- | ---: | --- |
| RESURRECT-NATIVE-READ-SHAPE | [request-native-normal-15.hex](request-native-normal-15.hex) | 15 | zero GUID, name length 1, one name byte, two trailing octets; native minimum reader shape, not strict end-of-message policy |

## Unresolved source candidates

Synthetic caster GUID 0, empty player-resurrector name, advertised name size 1
including its NUL. These bytes are source-derived candidates; disputed meanings
are not accepted codec expectations.

| ID | File | Bytes | Source behavior |
| --- | --- | ---: | --- |
| RESURRECT-GTKER | [unresolved/request-reference.hex](unresolved/request-reference.hex) | 14 | full GUID, u32 name size 1, NUL name, one Bool called player |
| RESURRECT-AC | [unresolved/request-ac.hex](unresolved/request-ac.hex) | 15 | std::string emits NUL, explicit uint8(0), then player-case uint8(0) |
| RESURRECT-AC-NO-TIMER | [unresolved/request-ac-no-timer.hex](unresolved/request-ac-no-timer.hex) | 19 | AC body above plus uint32(0) selected by SPELL_ATTR3_NO_RES_TIMER |

A ByteBuffer reservation hint is not actual wire size. AC's string append
already writes NUL; ignoring that helper misses one octet. Its normal player-case
output fits the native reader's two post-name octets, but AC comments give those
bytes a different construction history. The extra u32 is selected by an AC spell
attribute, not a field in this packet, and is not present in the pre-4.x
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
  `operator<<(std::string_view)` and string delegation append NUL. Normal player
  output is 15 bytes for this fixture; `NO_RES_TIMER` adds four more.
- Native client `/tmp/wrath-protocol-research/native-fetch/archive-wow-0.exe`,
  SHA-256 `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`,
  Binana profile `3.3.5a-windows-386`,
  `player/func.sym::OnResurrectRequest` at `0x006DBD00`: observed calls read GUID,
  u32 name-region size, sized in-situ bytes, then two u8 fields. This supports the
  15-byte minimum shape over gtker's 14-byte declaration. It does not settle
  field semantics, extra-byte handling, or the AC-only 4-byte branch.
- Supplemental WowPacketParser
  `bdb1f22f134a7b324b689aa0462677d7b5125dea`:
  `WowPacketParser/Parsing/Parsers/MiscellaneousHandler.cs:263–274`,
  `HandleResurrectRequest`: guid, name length, CString, sickness Bool, timer Bool;
  spell-ID u32 only from build 13623, not 12340. Parser naming is not native
  semantic evidence.

Remaining closure: trailing-octet meanings, whether extra bytes are accepted or
ignored, and whether/how `NO_RES_TIMER` output is consumed by the native client.

[Owning plan](../../../.codex/spec-029-implementation-plan.md).
