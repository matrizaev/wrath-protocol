# SPEC-022: world-teleport request evidence

Target: build 12340, opcode `0x0008`, C→S, world body only. Literal bytes are
synthetic, not captures. Native client writer resolves former 24/32-byte
ambiguity; AzerothCore receiver still consumes a divergent 24-byte shape.

| ID | File | Bytes | Expected fields / status |
| --- | --- | ---: | --- |
| WORLD-TELEPORT-NATIVE-WRITER | [world-teleport-native-writer.hex](world-teleport-native-writer.hex) | 32 | time `0x11223344`, map 1, unknown u64 0, XYZO `(1,2,3,4)`; exact native writer sequence and wow_messages layout agree |
| WORLD-TELEPORT-AC-READER-CANDIDATE | [unresolved/world-teleport-ac.hex](unresolved/world-teleport-ac.hex) | 24 | AC's read shape: time, map, four f32s; **not** native-client wire evidence or accepted packet fixture |

The native writer's 32-byte layout is: u32 milliseconds, u32 map, eight
zero-valued octets (two u32 writes), then four f32 position/orientation values.
Treat the eight octets as raw `u64` per wow_messages declaration; native code
establishes bytes, not meaning. The reviewed fixture keeps deliberately
asymmetric values and derives no expected bytes from an oracle encoder.

## Two-source comparison

- wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`:
  `wow_message_parser/wowm/world/movement/cmsg/cmsg_world_teleport_3_3_5.wowm:1–54`,
  `wow_world_messages/src/world/wrath/cmsg_world_teleport.rs`, `read_inner`,
  `write_into_vec`, size and two attached cases. Declares u32 time, u32 map,
  u64 unknown and four f32s; source comment names `worldport` command and
  eight bytes padding.
- AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`:
  `src/server/game/Handlers/MiscHandler.cpp:1051–1078`,
  `WorldSession::HandleWorldTeleportOpcode`. Reads u32 time, u32 map and four
  floats consecutively: 24 bytes. On the native 32-byte request this treats
  the two padding dwords as X/Y and the real X/Y as Z/orientation, then leaves
  eight bytes. This is server implementation divergence, not native wire
  ambiguity; gameplay authorization checks are out of scope.
- Original client `/tmp/wrath-protocol-research/native-fetch/archive-wow-0.exe`,
  SHA-256 `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`,
  Binana `3.3.5a-windows-386`: `client/func.sym::CCommand_WorldTeleport`
  `0x00407210–0x00407511`. Its `worldport` command obtains milliseconds from
  `OsGetAsyncTimeMs` (`0x0086AE20`), map and four coordinates, then serializes
  time, map, two zero u32 words, and four f32s before `NetClient::Send` via
  `0x00406F40` → `0x00632B50`. Native opcode catalog names `CMSG_WORLD_TELEPORT`
  as `0x0008`; named worldport command and network send align with that request,
  though writer call site has no explicit numeric opcode operand. This confirms
  the command emits 32 body bytes, not a capture or AC acceptance.

`WORLD-TELEPORT-NATIVE-WRITER` is a reviewed synthetic expected-byte fixture.
The 24-byte AC reader candidate remains unresolved only as a server
interoperability discrepancy; do not use it as client encoding or codec output.
Separate `0x00C5` movement-teleport direction remains unresolved.

[Owning plan](../../../.codex/spec-022-implementation-plan.md).
