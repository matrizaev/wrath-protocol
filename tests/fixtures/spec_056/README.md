# SPEC-056 client-settings and account-data fixtures

Synthetic independent body literals for nineteen SPEC-056 codecs: eight rows
first delivered under SPEC-070, ten under SPEC-071, and `0x04AB` closed by
SPEC-056. Files omit frames/opcodes except where stated; none are
packet captures. Public tests are in [`tests/spec_056.rs`](../../spec_056.rs).
Native-first findings are in
[`docs/evidence/spec-070-native-review.md`](../../../docs/evidence/spec-070-native-review.md)
and [`docs/evidence/spec-071-client-settings-review.md`](../../../docs/evidence/spec-071-client-settings-review.md). Final per-row four-source closure is in the
[`SPEC-056 review`](../../../docs/evidence/spec-056-review.md).

| Fixture ID | File | Bytes | Message / direction | Expected fields or error |
| --- | --- | ---: | --- | --- |
| `TUT-32` | `tutorial-flags-eight-words.hex` | 32 | `SMSG_TUTORIAL_FLAGS`, S→C, `0x00FD` | Conventional source-emitted eight-u32 output; not native input-length bound. |
| `S056-00FD-SC-TUTORIAL-EMPTY` | `tutorial-flags-empty.hex` | 0 | `SMSG_TUTORIAL_FLAGS`, S→C, `0x00FD` | Native remainder reader accepts empty bitmap. |
| `S056-00FD-SC-TUTORIAL-ONE-BYTE` | `tutorial-flags-one-byte.hex` | 1 | `SMSG_TUTORIAL_FLAGS`, S→C, `0x00FD` | Unaligned single-octet bitmap. |
| `S056-00FD-SC-TUTORIAL-33-BYTES` | `tutorial-flags-33-bytes.hex` | 33 | `SMSG_TUTORIAL_FLAGS`, S→C, `0x00FD` | Unaligned remainder beyond conventional 32-byte source output. |
| `SELECT-FULL-GUID` | `selection-full-guid.hex` | 8 | `CMSG_SET_SELECTION`, C→S, `0x013D` | Full GUID `0x8877665544332211`. |
| `ACCOUNT-TIMES-ZERO-MASK` | `times-zero-mask.hex` | 9 | `SMSG_ACCOUNT_DATA_TIMES`, S→C, `0x0209` | Raw time, unknown octet `0x7F`, zero mask and no timestamps. |
| `ACCOUNT-TIMES-ONE` | `times-one.hex` | 13 | `SMSG_ACCOUNT_DATA_TIMES`, S→C, `0x0209` | Low bit 0 selects one timestamp. |
| `ACCOUNT-TIMES-MIXED-89` | `times-mixed-89.hex` | 21 | `SMSG_ACCOUNT_DATA_TIMES`, S→C, `0x0209` | Mask `0x89` selects three timestamp words in bit order. |
| `ACCOUNT-TIMES-HIGH-MASK-ONE-TIMESTAMP` | `times-high-mask-one-timestamp.hex` | 13 | `SMSG_ACCOUNT_DATA_TIMES`, S→C, `0x0209` | Mask `0x80000001` preserves upper bit and bit 0 selects one timestamp; `ORACLE-056-ACCOUNT-DATA-MASK`. |
| `ACCOUNT-TIMES-ALL-EIGHT` | `times-all-eight.hex` | 41 | `SMSG_ACCOUNT_DATA_TIMES`, S→C, `0x0209` | All native cache bits select eight timestamps; maximum body. |
| `S056-0209-SC-MASK-BIT-1` | `times-mask-bit-1.hex` | 13 | `SMSG_ACCOUNT_DATA_TIMES`, S→C, `0x0209` | Singleton mask bit 1 selects exactly one timestamp. |
| `S056-0209-SC-MASK-BIT-2` | `times-mask-bit-2.hex` | 13 | `SMSG_ACCOUNT_DATA_TIMES`, S→C, `0x0209` | Singleton mask bit 2 selects exactly one timestamp. |
| `S056-0209-SC-MASK-BIT-3` | `times-mask-bit-3.hex` | 13 | `SMSG_ACCOUNT_DATA_TIMES`, S→C, `0x0209` | Singleton mask bit 3 selects exactly one timestamp. |
| `S056-0209-SC-MASK-BIT-4` | `times-mask-bit-4.hex` | 13 | `SMSG_ACCOUNT_DATA_TIMES`, S→C, `0x0209` | Singleton mask bit 4 selects exactly one timestamp. |
| `S056-0209-SC-MASK-BIT-5` | `times-mask-bit-5.hex` | 13 | `SMSG_ACCOUNT_DATA_TIMES`, S→C, `0x0209` | Singleton mask bit 5 selects exactly one timestamp. |
| `S056-0209-SC-MASK-BIT-6` | `times-mask-bit-6.hex` | 13 | `SMSG_ACCOUNT_DATA_TIMES`, S→C, `0x0209` | Singleton mask bit 6 selects exactly one timestamp. |
| `S056-0209-SC-MASK-BIT-7` | `times-mask-bit-7.hex` | 13 | `SMSG_ACCOUNT_DATA_TIMES`, S→C, `0x0209` | Singleton mask bit 7 selects exactly one timestamp. |
| `REQUEST-TYPE-RAW` | `request-type-raw.hex` | 4 | `CMSG_REQUEST_ACCOUNT_DATA`, C→S, `0x020A` | Raw type `0xDEADBEEF`, no application enum restriction. |
| `UPLOAD-ZERO-EMPTY` | `upload-zero-empty.hex` | 12 | `CMSG_UPDATE_ACCOUNT_DATA`, C→S, `0x020B` | Zero decompressed size and empty compressed remainder. |
| `UPLOAD-ZERO-OPAQUE-TAIL` | `upload-zero-opaque-tail.hex` | 16 | `CMSG_UPDATE_ACCOUNT_DATA`, C→S, `0x020B` | Zero-size branch retains opaque remainder `DE AD BE EF`; native skips inflation. |
| `UPLOAD-ABC` | `upload-abc.hex` | 26 | `CMSG_UPDATE_ACCOUNT_DATA`, C→S, `0x020B` | Type 6, raw update-time word, declared size 3, zlib expansion `abc`. Stored-block stream is independently hand-specified. |
| `UPLOAD-ZLIB-TRUNCATED` | `upload-zlib-truncated.hex` | 20 | `CMSG_UPDATE_ACCOUNT_DATA`, C→S, `0x020B` | Incomplete zlib stream error. |
| `UPLOAD-ZLIB-TRAILING` | `upload-zlib-trailing.hex` | 27 | `CMSG_UPDATE_ACCOUNT_DATA`, C→S, `0x020B` | One trailing byte after complete zlib stream. |
| `UPLOAD-DECLARED-TOO-SMALL` | `upload-declared-too-small.hex` | 26 | `CMSG_UPDATE_ACCOUNT_DATA`, C→S, `0x020B` | Declares 2 bytes; stream expands to 3. |
| `UPLOAD-DECLARED-TOO-LARGE` | `upload-declared-too-large.hex` | 26 | `CMSG_UPDATE_ACCOUNT_DATA`, C→S, `0x020B` | Declares 4 bytes; stream expands to 3. |
| `UPDATE-RESPONSE-ABC` | `update-response-abc.hex` | 34 | `SMSG_UPDATE_ACCOUNT_DATA`, S→C, `0x020C` | Full owner GUID, type/time/size, same independent `abc` zlib stream. |
| `UPDATE-RESPONSE-ZERO-OPAQUE-TAIL` | `update-response-zero-opaque-tail.hex` | 23 | `SMSG_UPDATE_ACCOUNT_DATA`, S→C, `0x020C` | Zero-size branch retains raw remainder `00 FF 7E`; native skips inflation. |
| `UPDATE-COMPLETE-RAW` | `update-complete-raw.hex` | 8 | `SMSG_UPDATE_ACCOUNT_DATA_COMPLETE`, S→C, `0x0463` | Two unequal raw u32 words. |
| `S056-04AB-SC-VERSION-ZERO` | `clientcache-version-zero.hex` | 4 | `SMSG_CLIENTCACHE_VERSION`, S→C, `0x04AB` | Zero raw version word. |
| `S056-04AB-SC-VERSION-MIXED` | `clientcache-version-mixed.hex` | 4 | `SMSG_CLIENTCACHE_VERSION`, S→C, `0x04AB` | Unequal bytes establish little-endian `0x12345678`. |
| `S056-04AB-SC-VERSION-MAX` | `clientcache-version-max.hex` | 4 | `SMSG_CLIENTCACHE_VERSION`, S→C, `0x04AB` | Maximum raw u32 version word. |
| `READY-EMPTY` | `ready-empty.hex` | 0 | `CMSG_READY_FOR_ACCOUNT_DATA_TIMES`, C→S, `0x04FF` | Empty body; any octet is trailing data. |
| `S056-015A-REPOP-ZERO` | `repop-request-zero.hex` | 1 | `CMSG_REPOP_REQUEST`, C→S, `0x015A` | Raw request byte zero. |
| `S056-015A-REPOP-ONE` | `repop-request-one.hex` | 1 | `CMSG_REPOP_REQUEST`, C→S, `0x015A` | Native sender's normalized true byte. |
| `S056-015A-REPOP-RAW` | `repop-request-raw.hex` | 1 | `CMSG_REPOP_REQUEST`, C→S, `0x015A` | Decoder preserves unknown raw byte `0xA5`. |
| `S056-013E-DELETE-GUID-ZERO` | `equipment-set-guid-zero.hex` | 1 | `CMSG_DELETEEQUIPMENT_SET`, C→S, `0x013E` | Zero GUID mask. |
| `S056-013E-DELETE-GUID-MIXED` | `equipment-set-guid-mixed.hex` | 3 | `CMSG_DELETEEQUIPMENT_SET`, C→S, `0x013E` | GUID `0x1201`, mask `0x03`, selected little-endian octets. |
| `S056-01E0-SHEATH-ZERO` | `sheath-state-zero.hex` | 4 | `CMSG_SET_SHEATHED`, C→S, `0x01E0` | Raw zero u32 state. |
| `S056-01E0-SHEATH-RAW` | `sheath-state-raw.hex` | 4 | `CMSG_SET_SHEATHED`, C→S, `0x01E0` | Raw u32 state `0x01020304`. |
| `S056-0128-ACTION-BUTTON-PACKED` | `set-action-button-packed.hex` | 5 | `CMSG_SET_ACTION_BUTTON`, C→S, `0x0128` | Button `0x2A`, packed word bytes `34 12 56 78`; preserves all raw bytes. |
| `S056-0129-ACTION-BUTTONS-CLEAR` | `action-buttons-clear.hex` | 1 | `SMSG_ACTION_BUTTONS`, S→C, `0x0129` | Raw behavior `2`; native conditional layout has no array. |
| `S056-0129-ACTION-BUTTONS-UNKNOWN` | `action-buttons-unknown-selector.hex` | 1 | `SMSG_ACTION_BUTTONS`, S→C, `0x0129` | Raw selector `0xFE`; native handler returns before record reads. No native EOF policy claim. |
| `S056-0129-ACTION-BUTTONS-INITIAL-144` | `action-buttons-initial-144.hex` | 577 | `SMSG_ACTION_BUTTONS`, S→C, `0x0129` | Behavior `0`; independent 144-word fixture with distinct first/last values. |
| `S056-0129-ACTION-BUTTONS-SET-144` | `action-buttons-set-144.hex` | 577 | `SMSG_ACTION_BUTTONS`, S→C, `0x0129` | Behavior `1`; 144 raw u32 words, with distinct first/last values. |
| `S056-02BF-ACTIONBAR-TOGGLES-ZERO` | `actionbar-toggles-zero.hex` | 1 | `CMSG_SET_ACTIONBAR_TOGGLES`, C→S, `0x02BF` | Raw toggle octet zero. |
| `S056-02BF-ACTIONBAR-TOGGLES-RAW` | `actionbar-toggles-raw.hex` | 1 | `CMSG_SET_ACTIONBAR_TOGGLES`, C→S, `0x02BF` | Raw toggle octet `0xA5`; no application bit validation. |
| `S056-00FE-TUTORIAL-FLAG-ZERO` | `tutorial-flag-zero.hex` | 4 | `CMSG_TUTORIAL_FLAG`, C→S, `0x00FE` | Raw tutorial u32 zero. |
| `S056-00FE-TUTORIAL-FLAG-RAW` | `tutorial-flag-raw.hex` | 4 | `CMSG_TUTORIAL_FLAG`, C→S, `0x00FE` | Raw tutorial u32 `0x12345678`. |
| `S056-00FE-TUTORIAL-FLAG-MAX` | `tutorial-flag-max.hex` | 4 | `CMSG_TUTORIAL_FLAG`, C→S, `0x00FE` | Maximum raw u32 value. |
| `S056-00FF-TUTORIAL-CLEAR-EMPTY` | `tutorial-clear-empty.hex` | 0 | `CMSG_TUTORIAL_CLEAR`, C→S, `0x00FF` | Native empty sender body. |
| `S056-0100-TUTORIAL-RESET-EMPTY` | `tutorial-reset-empty.hex` | 0 | `CMSG_TUTORIAL_RESET`, C→S, `0x0100` | Native empty sender body. |
| `S056-01F4-ZONE-ZERO` | `zone-update-zero.hex` | 4 | `CMSG_ZONEUPDATE`, C→S, `0x01F4` | Raw u32 zero. |
| `S056-01F4-ZONE-RAW` | `zone-update-raw.hex` | 4 | `CMSG_ZONEUPDATE`, C→S, `0x01F4` | Raw u32 `0x12345678`; exact little-endian bytes. |
| `S056-01F4-ZONE-MAX` | `zone-update-max.hex` | 4 | `CMSG_ZONEUPDATE`, C→S, `0x01F4` | Maximum raw u32; no area-catalog validation. |

All 54 files are independent static literals; account-data timestamp fixtures include singleton cases for mask bits 0–7. Tutorial body lengths follow native remainder semantics, with 32 bytes recorded as conventional source output. Action-bar records are raw packed u32 words, not generated ActionButton field splits. Tests decode public values;
ordinary messages encode exact bodies, while compressed updates use prepared
outputs (`prepare_body(level)`) with checked exact lengths. Tests exercise fixed-body strict prefixes,
classify valid zero-size opaque-remainder prefixes, preserve mask high bits, and
check malformed/truncated zlib, caller output-limit exhaustion,
declared-versus-actual size and trailing compressed bytes. Action-bar tests check
all strict prefixes, independent behavior-0 and behavior-1 arrays, selector
branches, unknown raw selector and trailing bytes. Arbitrary-input tests cover all nineteen selected decoders; they
do not constitute fuzz assurance.

## Evidence and decisions

- Target is unmodified WoW 3.3.5a client build 12340, SHA-256
  `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.
- Pinned wow_messages revision is
  `c649e09477528a36472f8c05baff60c0fc7db4d6`; pinned AzerothCore revision is
  `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
- Native `SMSG_TUTORIAL_FLAGS` receiver is `0x00530920..0x005309B5` and accepts
  all remaining bytes; AzerothCore `WorldSession::SendTutorialsData` writes
  eight u32s, matching wow_messages `u32[8]`. That 32-byte body is conventional
  source output, not codec or native validity bound; codec preserves remainder.
- Native selection senders write full u64 GUID; AzerothCore
  `HandleSetSelectionOpcode` reads `ObjectGuid`; wow_messages declares full Guid.
- Native `ServerAccountDataTimes` and AzerothCore writer select timestamps only
  for mask bits 0–7. wow_messages `CacheMask::read` loops all 32 bits; raw upper
  bits are preserved without selecting extra words. See
  [`ORACLE-056-ACCOUNT-DATA-MASK`](../../../specs/KNOWN-ORACLE-BUGS.md#oracle-056-account-data-mask-native-timestamp-count-uses-low-eight-mask-bits).
- Native `AreaListSendZoneUpdate` (`0x0078EE30..0x0078EEA2`) writes opcode
  `0x01F4` plus one raw u32 zone ID and sends for nonzero IDs. AzerothCore reads
  one raw u32; pinned wowm declares `Area`, but attached tests are tagged 1.12
  only and generated Wrath code narrows values through an enum. Codec preserves
  raw u32; server receive/EOF limits are in the
  [SPEC-071 client-settings review](../../../docs/evidence/spec-071-client-settings-review.md).
- Native account update sender/receivers, AzerothCore handlers/writer and
  wow_messages declarations agree on u32 type/time/declared-size fields and
  compressed remainder. Native upload time word comes from account-times seed
  plus client increment; retain raw u32. Native zero-size branch skips zlib;
  zero-size remainder is retained as opaque bytes.
- Cache timestamp lists are bounded by low-eight-bit popcount and checked
  against remaining bytes before allocation. Compression uses shared bounded
  zlib helpers; caller output limit is not a protocol-validity cap.

All nineteen SPEC-056 rows have native-first four-source body contracts and
public codecs. Packet captures, native EOF policy, fuzz assurance and hosted-CI
execution are not claimed.
