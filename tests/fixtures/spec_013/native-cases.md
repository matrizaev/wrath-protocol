# SPEC-013 source review and fixture derivation

## Pinned sources

- `wow_messages`: matrizaev fork revision
  `c649e09477528a36472f8c05baff60c0fc7db4d6`.
- AzerothCore: revision `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
- Native client: `/tmp/wrath-protocol-research/native-fetch/archive-wow-0.exe`,
  SHA-256
  `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`, build
  12340; addresses below are PE virtual addresses.

These references establish envelope boundaries, not every ordinary child-body
codec. The implementation preserves inner object-update and movement payload
bytes at this layer; SPEC-026 implements the typed object-update body, while movement specs own movement children.
No opaque forwarding is counted as complete child-message coverage.

## `SMSG_COMPRESSED_UPDATE_OBJECT` (`0x01F6`, S→C)

- `wow_messages` declaration:
  `wow_message_parser/wowm/world/gameobject/smsg_update_compressed_object.wowm:12–18`;
  generated codec `wow_world_messages/src/world/wrath/smsg_compressed_update_object.rs:24–64`.
  It reads a leading decompressed u32, inflates zlib, then decodes the inflated
  object-update layout. Its attached sample is not used as expected bytes here.
- AzerothCore `WorldSocket.cpp::EncryptableAndCompressiblePacket::CompressIfNeeded`
  (`WorldSocket.cpp:99`) writes `size()` as a u32, compresses the existing
  `SMSG_UPDATE_OBJECT` body with zlib, then selects `SMSG_COMPRESSED_UPDATE_OBJECT`.
  `UpdateData::BuildPacket` (`UpdateData.cpp:48–69`) writes the ordinary update
  block count and update blocks. Its out-of-range branch writes update type 4,
  a u32 GUID count, and each packed GUID. `UpdateData.h:22–30` defines type 4.
  Matching gtker inner-body layout is
  `wow_message_parser/wowm/world/gameobject/smsg_update_object_3_3_5.wowm:172–199`:
  one u32-counted `Object` list, with type 4 selecting a u32 GUID count and
  packed-GUID array. The literal out-of-range bodies follow that branch; this
  structured A9 body validation is provided by SPEC-026 after decompression.
- Native `ObjectCompressedUpdateHandler` at `0x4D74D0` reads output length,
  inflates the remaining bytes, and calls `ObjectUpdateHandler` at `0x4D73A0`.
  Client code does not visibly compare consumed compressed input to its full
  length; this codec rejects trailing bytes under the shared exact-boundary
  contract and does not claim native rejection of that case.
- The gtker and AzerothCore out-of-range branches agree on fixture field order.
  This spec does not validate that inner body beyond preserving bytes after exact
  inflation. The envelope contract is the four-byte inflated length followed by
  one zlib stream; callers may pass inflated bytes to the implemented SPEC-026 body decoder.

Fixtures `P013-CU-EMPTY`, `P013-CU-ONE`, and `P013-CU-TWO` each use independent
inflated bodies. Empty is update block count zero. One and two contain one
out-of-range update block (type 4) with respectively one GUID (`0xAABB`, packed
`03 BB AA`) and two GUIDs (`0xAABB`, `0x0102030405060708`, packed
`03 BB AA` and `FF 08 07 06 05 04 03 02 01`). They exercise empty, one-object,
and multiple-object output lengths at the envelope layer; typed A9 validation is tested separately under SPEC-026.

## `SMSG_MULTIPLE_MOVES` (`0x051E`, S→C)

- `wow_messages` declaration:
  `wow_message_parser/wowm/world/movement/smsg/smsg_multiple_moves.wowm:1–25`;
  generated reader/writer `wow_world_messages/src/world/wrath/smsg_multiple_moves.rs`.
  Its candidate declares a u32 self-size and mini records. Generated helpers
  agree on an outer region size excluding the prefix but its reader's size
  accounting is not adopted as proof of nested bounds.
- AzerothCore `Player::SendInitialPacketsBeforeAddToMap`
  (`Player.cpp:11773–11900`) constructs `SMSG_MULTIPLE_MOVES`: leading u32
  placeholder, then each one-byte child length, u16 opcode, packed GUID, and
  u32 movement counter. It sets the u32 to total packet bytes minus four.
  `ByteBuffer::appendPackGUID` (`ByteBuffer.h:503–521`) emits a presence mask
  followed by each nonzero GUID byte in little-endian byte order.
- Native unit initialization registers `0x051E` to wrapper `0x716AF0`; shared
  handler `0x7169A0` reads the u32 and uses bytes remaining after the word as
  the mini-record region. Each child length excludes its prefix and bounds the
  child opcode plus body before normal opcode dispatch (`0x716A32–0x716A78`).
- Record fixture `P013-MM-GUID-BOUNDARIES` uses opcodes `0x00E8` and `0x00F2`,
  packed GUID lengths 2 (`01 34`) and 9 (`FF 08 07 06 05 04 03 02 01`), and
  asymmetric counters `0x01020304` / `0xA1B2C3D4`. Child lengths are 8 and 15;
  full records consume 9 and 16 bytes including their prefixes; outer region is
  25 bytes. Fixture `P013-MM-EMPTY` independently checks zero-length region.

## `SMSG_COMPRESSED_MOVES` (`0x02FB`, S→C)

- `wow_messages` declaration shares
  `wow_message_parser/wowm/world/movement/smsg/smsg_multiple_moves.wowm:27–33`;
  generated codec is `wow_world_messages/src/world/wrath/smsg_compressed_moves.rs`.
  That reader inflates then reads an additional inner u32; its mini-opcode enum
  contains only four values and is explicitly marked incomplete.
- Native unit initialization registers `0x02FB` to wrapper `0x716AD0`; shared
  handler `0x7169A0` treats the leading u32 as inflated output length and starts
  mini-record parsing at the first inflated byte. There is no second u32.
  This native finding is ORACLE-013 and overrides the generated reader.
- AzerothCore's `Player::SendInitialPacketsBeforeAddToMap` has no compressed
  movement writer; its direct multiple-movement writer and `WorldSocket.cpp`
  provide complementary child and zlib conventions, not an independent
  compressed-movement envelope implementation. The native trace resolves the
  absent writer path.
- `P013-CM-GUID-BOUNDARIES` contains the same two records as
  `P013-MM-GUID-BOUNDARIES`; inflated length is exactly 25 record bytes, starting
  with first child length `08`, not another u32. The test compares decoded
  records from both envelope forms. `P013-CM-EMPTY` proves valid zero-byte output.

## Independent zlib bytes and errors

Valid compressed literals use standard zlib framing and level-zero stored DEFLATE
blocks independently constructed with Python `zlib.compressobj(0, DEFLATED,
MAX_WBITS)`. Adler-32 trailers are included in literal files. The production
encoder's `None` level is compared against these fixed bytes; fixtures are not
computed at test time. Other levels are checked semantically by inflate/length.

- `P013-CU-TRUNCATED`: checksum/trailer cut; expected `IncompleteStream`.
- `P013-CU-BAD-CHECKSUM`: final Adler-32 byte changed; expected decompression error.
- `P013-CU-TRAILING` and `P013-CU-CONCATENATED`: valid first stream plus extra
  byte / second stream; expected `TrailingInput`.
- `P013-CU-SHORT-DECLARATION` and `P013-CU-LONG-DECLARATION`: same valid four-byte
  output with declared sizes 3 / 5; expected exact actual-length mismatch.
- `P013-CM-SHORT-DECLARATION`: valid 25-byte movement record stream declares 24.
- `P013-MM-REGION-SHORT`, `P013-MM-RECORD-SHORT`, and
  `P013-MM-CHILD-TRUNCATED`: respectively outer region mismatch, child length
  below opcode width, and child length crossing its enclosing region.

Tests use independent literal read/write checks, exact size assertions, every
strict prefix of representative valid bodies, a named ORACLE-013 regression,
output-limit expansion, and arbitrary-input properties. No fixture is captured
from a live client/server; no fuzz assurance is claimed because fuzz
infrastructure is not available.
