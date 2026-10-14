# SPEC-011 world-frame fixtures

All bytes target unmodified build 12340. These are independently constructed
format vectors, not native captures. Each file is selected explicitly by public
integration tests; malformed and nonminimal cases are not presented as observed
native traffic.

| Fixture ID | File | Direction/opcode | Bytes | Expected contract |
| --- | --- | --- | ---: | --- |
| `CLIENT-CHAR-ENUM` | `client-char-enum.hex` | C→S `0x00000037` | 6 | Empty body; u16 BE size 4, u32 LE opcode |
| `CLIENT-HIGH-OPCODE` | `client-high-opcode.hex` | C→S `0x00010000` | 6 | Empty body; raw upper opcode bits preserved |
| `SERVER-LOGOUT-COMPLETE` | `server-logout-complete.hex` | S→C `0x004D` | 4 | Empty body; small u16 BE size 2, u16 LE opcode |
| `SERVER-EXTENDED-8000` | `server-extended-8000.hex` | S→C `0x1234` | 5 | Extended size `0x8000`; marker removed before size interpretation |
| `SERVER-EXTENDED-NONMINIMAL` | `server-extended-nonminimal.hex` | S→C `0x004D` | 5 | Synthetic `SMSG_LOGOUT_COMPLETE` frame with marked extended size2; native `DoMessageReads` accepts this nonminimal framing form |
| `SERVER-EXTENDED-BODY` | `server-extended-body.hex` | S→C raw `0x1234` | 8 | Independent marked extended frame with declared message size5 and three-byte body; all strict prefixes and trailing-frame behavior tested |
| `CLIENT-MAX-HEADER` | `client-max-header.hex` | C→S `0xFFFFFFFF` | 6 | Header prefix for maximum u16 size and raw u32 opcode |
| `SERVER-SMALL-MAX-HEADER` | `server-small-max-header.hex` | S→C `0x1234` | 4 | Complete maximum-small-size header prefix |
| `SERVER-EXTENDED-MAX-HEADER` | `server-extended-max-header.hex` | S→C `0xFFFF` | 5 | Complete maximum 23-bit size header prefix |
| `CLIENT-SIZE-UNDERFLOW` | `client-size-underflow.hex` | C→S raw | 2 | Declared size 3 rejected before reading opcode |
| `SERVER-SIZE-UNDERFLOW` | `server-size-underflow.hex` | S→C raw | 2 | Small declared size 1 rejected |
| `SERVER-EXTENDED-SIZE-UNDERFLOW` | `server-extended-size-underflow.hex` | S→C raw | 5 | Marked declared size 1 rejected |

## Evidence review

Pins inspected: wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`; AzerothCore
`015976f5298ad374c4e6f8a8d22665946cb4ec32`.

- AzerothCore `src/server/game/Server/Protocol/ServerPktHeader.h`,
  `ServerPktHeader::ServerPktHeader`, `getHeaderLength`, and `isLargePacket`
  establish server-to-client writer layout: size includes the two-byte opcode,
  `> 0x7FFF` selects a five-byte header, marker occupies first size octet's
  high bit, remaining size bytes are big-endian, opcode is little-endian.
  `WorldSocket::Update` calls it with `payload size + 2`. Its writer is
  canonical; this source does not inspect inbound server headers.
- AzerothCore `src/server/game/Server/WorldSocket.h::ClientPktHeader`,
  `WorldSocket.cpp::ReadHeaderHandler`, and
  `src/common/Utilities/ByteConverter.h::{EndianConvert,EndianConvertReverse}`
  establish six-byte client header field widths/order and size underflow at 4. AC's `<10240` packet cap and handler
  opcode admission are server policy, excluded from raw framing validity.
- wow_messages `wow_world_messages/src/util/functions/shared.rs::{ClientHeader,
  ServerHeader}` agrees on endian/width declarations and marker-based extended
  selection, but `ServerHeader::from_large_array` retains the marker bit as size
  data. `helper/wrath/expected.rs::expect_server_message` selects that parser
  after reading the marker. `util/trait_helpers/wrath.rs::wrath_get_unencrypted_server`
  writes a five-byte extended header. Message-specific backpatch writers in
  `SMSG_COMPRESSED_UPDATE_OBJECT::write_unencrypted_server` and
  `SMSG_COMPRESSED_MOVES::write_unencrypted_server` start with a four-byte
  placeholder and overwrite bytes rather than growing it to five; those outputs
  are not expected fixtures. `traits/wrath.rs::ServerMessage::write_unencrypted_server`
  uses the generic helper path. The public `docs/migration.md` records the decoder workaround;
  implementation corrects marker handling and derives bytes from selected
  contract.
- AC only writes canonical large headers. wow_messages does not establish
  client/native acceptance of nonminimal extended headers, and its parser has
  marker handling defect. Inspected `wow_world_messages/src/util/functions/wrath/tests.rs`
  covers movement packing, not frame headers; no matching exact-byte header test
  was found in the inspected helper/dispatch paths. Native acceptance is instead
  established by identity-verified build-12340 `WoW.exe` disassembly:
  `WowConnection::DoMessageReads` at `00467BA0`, especially `00467DA9..00467DD5`,
  selects extended form by marker, masks it, decodes size, and has no minimal-size
  rejection. Full provenance and reproduced commands are in
  [`docs/evidence/login-native-12340.md`](../../../docs/evidence/login-native-12340.md).
  The fixture itself remains synthetic, not a native capture.

The named independent zero-body fixtures, `SERVER-EXTENDED-8000`, and
`SERVER-EXTENDED-BODY` are specified in SPEC-011. Extended-body fixture tests
cover every strict prefix, exact metadata, prefix consumption, and exact-decoder
trailing rejection. The extended vectors follow the documented 23-bit marker
layout; they do not copy the defective large writer. Boundary tests separately
cover server size `0x7FFF`, `0x8000`, and `0x7FFFFF`, client maximum, header
splits, incomplete bodies, concatenation, high client opcode bits, and malformed
underflow. Maximum/small-boundary fixture files are header prefixes used as
independent expected slices; tests do not treat them as complete frames.
