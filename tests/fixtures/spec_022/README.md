# SPEC-022: unresolved world-teleport request size

**Conflicting evidence, not accepted/rejected native fixtures.** Build 12340
target, opcode 0008 C→S, `CMSG_WORLD_TELEPORT`, body only. Hand-constructed
asymmetric test values: timestamp 11223344, map 1, XYZO (1,2,3,4).

| ID | File | Bytes | Source layout |
| --- | --- | --- | --- |
| WORLD-TELEPORT-AC | [unresolved/world-teleport-ac.hex](unresolved/world-teleport-ac.hex) | 24 | u32 time, u32 map, four f32 coordinates |
| WORLD-TELEPORT-GTKER | [unresolved/world-teleport-reference.hex](unresolved/world-teleport-reference.hex) | 32 | same fields, with eight zero unknown octets between map and coordinates |

These are source-specific consequences, not a ruling that eight octets are
nonexistent or that the shorter reader is correct. On the 32-byte fixture AC
would read coordinates (0,0,1,2), leaving the final eight octets; on the 24-byte
fixture gtker's exact-size check rejects it. That is an observable disagreement,
not proof of native validity for either shape.

## Source comparison

- wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`:
  `wow_message_parser/wowm/world/movement/cmsg/cmsg_world_teleport_3_3_5.wowm`;
  `wow_world_messages/src/world/wrath/cmsg_world_teleport.rs`,
  `read_inner`, `write_into_vec`, constant size 32, RAW0/RAW1 tests.
  Definition explicitly says the 3.3.5 client includes padding. Second attached
  fixture documents client command `worldport 469 452 6454 2536 180`, with 32-byte
  body. Its source comment is supporting evidence, not a supplied verified
  build-12340 capture. Do not dismiss it because AC has a handler.
- AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`:
  `src/server/game/Handlers/MiscHandler.cpp:1051–1078`,
  `WorldSession::HandleWorldTeleportOpcode`, sequentially reads only 24 bytes.
  No corresponding sender proves what the native client command emits. Permission
  and map checks are gameplay policy; they cannot resolve this layout conflict.
- Supplemental WowPacketParser build-12340 opcode table maps 0008 to this
  client opcode, but no matching generic parser was found in the inspected
  `Parsing/Parsers` checkout. A catalog mapping does not prove either body.

Closure needs original build-12340 client command/capture/disassembly or
independently traceable native evidence. Keep both candidates. Separate 00C5
server teleport direction is not this 0008 request-length problem.

[Owning plan](../../../.codex/spec-022-implementation-plan.md).
