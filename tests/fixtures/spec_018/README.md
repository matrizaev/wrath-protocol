# SPEC-018: shared movement-info evidence

Target: build 12340 shared `MovementInfo` record only. No opcode, outer mover
GUID, world header, or update-block speed tail. Both 46-byte files below are
synthetic; neither is a capture. Their byte order is identical in structure:
their middle jump values differ. Filenames preserve competing sine/cosine
interpretations, not competing native layouts.

| ID | File | Bytes | Raw jump words / interpretation candidate |
| --- | --- | ---: | --- |
| MI-JUMP-AC-WPP | [unresolved/jump-ac-wpp-order.hex](unresolved/jump-ac-wpp-order.hex) | 46 | z=5, slot A=.25, slot B=.75, XY=6; AC/WPP name A sine, B cosine |
| MI-JUMP-GTKER | [unresolved/jump-gtker-order.hex](unresolved/jump-gtker-order.hex) | 46 | z=5, slot A=.75, slot B=.25, XY=6; wow_messages names A cosine, B sine for same semantic values |

Common prefix: movement flags u32 `0x00001000` (FALLING), extra flags u16 `0x0000`,
timestamp `11223344`, position/orientation `(1,2,3,4)`, and fall-time raw word
`01020304`. No transport, pitch or spline-elevation bytes. Base length is 30;
fall time occupies offsets 26–29. Jump tail is 16 bytes at offsets 30, 34, 38,
and 42: z, slot A, slot B, XY. Neither file is malformed. The wire contract is
physical slot A then B; their semantic sine/cosine labels remain unresolved.

## Native client evidence

Original client SHA-256:
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`;
Binana profile `3.3.5a-windows-386`; radare2 5.5.0.

- `CGUnit_C__OnMoveEvent` at `0x00740D30–0x007410A9` calls common reader
  `0x004F4D40` at `0x00740D4B` with the CDataStore and movement-info record.
  This establishes S→C parse applicability.
- Client outgoing builder `0x0071F0C0` calls `0x0071EF80`, which writes the
  mover packed GUID then calls `0x007164B0`; `0x007164B0` writes shared body
  through `0x004F4ED0`. The builder then submits CDataStore through
  `ClientServices__Send` (`0x006B0B50`), establishing C→S use. The outer mover
  GUID is not part of this shared record.
- Native writer `0x004F4ED0` writes primary flags u32, extra flags u16,
  timestamp u32, then four base f32 words. Its ON_TRANSPORT, interpolation,
  pitch, fall-time, FALLING and spline predicates and widths match the reader
  below; it writes fall time as u32 and jump slots `+0x40,+0x44,+0x48,+0x4C`
  in that physical order. `CMovement_C__GetMoveStatus` (`0x006E90E0`) and
  helper `0x00987140` source local slot A/B from native state offsets
  `+0x70/+0x74` (Binana profile labels them `direction2d`), without trig names.
- Reader `0x004F4D40` first reads primary flags u32 through getter
  `0x0047B3C0`, extra flags u16 through `0x0047B380`, timestamp u32, then four
  f32 position/orientation words through `0x0047B440`.
- Primary `ON_TRANSPORT` bit `0x00000200` selects packed GUID helper
  `0x0076DC20`, then four f32 transport coordinates, u32 transport time, and
  u8 seat. The packed-GUID helper reads a mask byte followed by one byte for
  each set mask bit: encoded size is 1–9 bytes. Only inside this branch, extra
  `INTERPOLATED_MOVEMENT` bit `0x0400` selects a second u32 transport time.
  Interpolation without ON_TRANSPORT selects no transport bytes.
- One f32 pitch word is selected when primary flags intersect
  `0x02200000` (SWIMMING `0x00200000` or FLYING `0x02000000`) or extra flags
  intersect `0x0020` (ALWAYS_ALLOW_PITCHING). This is one OR predicate, not
  three adjacent words.
- Reader always consumes fall time using u32 getter `0x0047B3C0`. Primary
  FALLING bit `0x00001000` selects four f32 reads into physical offsets
  `+0x40,+0x44,+0x48,+0x4C` of its local record. Primary SPLINE_ELEVATION bit
  `0x04000000` selects one f32 at `+0x50`.
- Base record size is 30 bytes. Exact size formula:
  `30 + transport + pitch + falling + spline`, where `pitch` is 0/4,
  `falling` is 0/16, `spline` is 0/4, and `transport` is 0 unless ON_TRANSPORT,
  otherwise `packed_guid_bytes + 21 + (interpolated ? 4 : 0)`. Transport's 21
  fixed bytes are four f32s, u32 time, and u8 seat. Maximum is 88 bytes.
- Native `CMovementShared__UpdateFallState` (`0x00988990`) copies fall word
  `+0x3C` as an integer to internal `FallTime`; it does not convert wire word
  to f32. It copies source slots `+0x44` and `+0x48` in that order into internal
  direction-related fields, but names neither as sine nor cosine. Together with
  outgoing `GetMoveStatus`, this proves order-preserving use, not trigonometric
  labels.
- The reader uses bounds-checked scalar getters, but does not branch on their
  return state as a typed message error and does not check exact EOF. Its call
  context may parse additional bytes. This is not evidence that truncated or
  trailing data is valid. Local nested codecs return consumed length; complete
  enclosing codecs apply the shared exact-boundary contract.

## Two-source comparison

- wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`:
  `wow_message_parser/wowm/world/movement/common_movement_3_3_5.wowm`, generated
  Wrath `movement_info.rs` (`read:138–260`, `write_into_vec:51–135`,
  `size:264–270` and presence helpers), and manual
  `wow_world_messages/src/manual/wrath/movement_info.rs`. The source represents
  masks as u48 but generated I/O writes low u32 then high u16. It matches the
  conditional widths and order for transport, pitch, falling and spline. It
  declares fall time f32 and writes jump slots cosine then sine. Its generated
  `MovementInfo_MovementFlags::size` counts 10 bytes for pitch though I/O writes
  4; generated `clear_*` helpers use `reverse_bits()` instead of complement.
- AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`:
  `src/server/game/Server/WorldSession.cpp`, `ReadMovementInfo:1078–1114` and
  `WriteMovementInfo:1192–1230`; `src/server/game/Entities/Object/Object.h:288–339`.
  It reads/writes flags u32 then flags2 u16; ON_TRANSPORT gates packed GUID,
  four-position, time and seat; flags2 interpolation adds time2 inside that
  branch; pitch predicate is SWIMMING-or-FLYING-or-extra-ALWAYS; fall time is
  u32; FALLING is z/sin/cos/XY; SPLINE_ELEVATION adds one f32. AC struct stores
  seat as int8, but wire I/O is one byte; native uses u8 getter and wowm says
  u8, so protocol representation is raw u8. AC anti-cheat flag removals happen
  after parsing and are not codec validation.
- Pinned `wow_world_messages` contains no MovementInfo runtime-codec test
  module or packet-byte fixture. The only parser test references are generic
  code-generation/Wireshark outputs, not tests of this runtime codec; no
  independent upstream runtime-test claim is available.
- Supplemental WowPacketParser revision
  `bdb1f22f134a7b324b689aa0462677d7b5125dea`,
  `WowPacketParser/Parsing/Parsers/MovementHandler.cs:45–127`, also names jump
  slots sine then cosine. It corroborates AC naming but is not original-client
  evidence. Do not use majority vote against wow_messages as native proof.

## Frozen decisions and remaining uncertainty

- Fall time is an always-present u32 wire word; expose losslessly, not as f32.
  AC and native agree; wow_messages f32 declaration is an oracle defect.
- Expose all wire f32 words as `F32Bits`; apply no finite/range policy.
- Keep physical middle jump slots A/B as ordered raw f32 words. Native does not
  establish sine/cosine names; semantic labels remain explicitly unresolved.
- Treat transport seat as raw u8, including high-bit values; AC's int8 member is
  an in-memory choice, not a signed wire contract.
- Preserve both masks and unknown bits. Do not apply AC anti-cheat filtering.
- No native exact-EOF rule is established for this nested reader. Local complete
  message codecs still reject trailing bytes under the repository contract.

Owning spec: [SPEC-018](../../../specs/SPEC-018-movement-info.md) ·
Owning plan: [implementation plan](../../../.codex/spec-018-implementation-plan.md).
