# SPEC-056 provisional client-settings and account-data fixtures

Synthetic independent body literals for eight SPEC-070 and ten SPEC-071
provisional codecs. Files omit frames/opcodes except where stated; none are
packet captures. Public tests are in [`tests/spec_056.rs`](../../spec_056.rs).
Native-first findings are in
[`docs/evidence/spec-070-native-review.md`](../../../docs/evidence/spec-070-native-review.md)
and [`docs/evidence/spec-071-client-settings-review.md`](../../../docs/evidence/spec-071-client-settings-review.md).

| Fixture ID | File | Bytes | Message / direction | Expected fields or error |
| --- | --- | ---: | --- | --- |
| `TUT-32` | `tutorial-flags-eight-words.hex` | 32 | `SMSG_TUTORIAL_FLAGS`, S→C, `0x00FD` | Eight unequal raw u32 words. |
| `SELECT-FULL-GUID` | `selection-full-guid.hex` | 8 | `CMSG_SET_SELECTION`, C→S, `0x013D` | Full GUID `0x8877665544332211`. |
| `ACCOUNT-TIMES-ZERO-MASK` | `times-zero-mask.hex` | 9 | `SMSG_ACCOUNT_DATA_TIMES`, S→C, `0x0209` | Raw time, unknown octet `0x7F`, zero mask and no timestamps. |
| `ACCOUNT-TIMES-ONE` | `times-one.hex` | 13 | `SMSG_ACCOUNT_DATA_TIMES`, S→C, `0x0209` | Low bit 0 selects one timestamp. |
| `ACCOUNT-TIMES-MIXED-89` | `times-mixed-89.hex` | 21 | `SMSG_ACCOUNT_DATA_TIMES`, S→C, `0x0209` | Mask `0x89` selects three timestamp words in bit order. |
| `ACCOUNT-TIMES-HIGH-MASK-ONE-TIMESTAMP` | `times-high-mask-one-timestamp.hex` | 13 | `SMSG_ACCOUNT_DATA_TIMES`, S→C, `0x0209` | Mask `0x80000001` preserves upper bit but selects only low-bit-0 timestamp; `ORACLE-056-ACCOUNT-DATA-MASK`. |
| `ACCOUNT-TIMES-ALL-EIGHT` | `times-all-eight.hex` | 41 | `SMSG_ACCOUNT_DATA_TIMES`, S→C, `0x0209` | All native cache bits select eight timestamps; maximum body. |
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

All files are independent static literals; action-bar records are raw packed
u32 words, not generated ActionButton field splits. Tests decode public values;
ordinary messages encode exact bodies, while compressed updates use prepared
outputs (`prepare_body(level)`) with checked exact lengths. Tests exercise fixed-body strict prefixes,
classify valid zero-size opaque-remainder prefixes, preserve mask high bits, and
check malformed/truncated zlib, caller output-limit exhaustion,
declared-versus-actual size and trailing compressed bytes. Action-bar tests check
all strict prefixes, selector branches, array layout, unknown raw selector and
trailing bytes. Arbitrary-input tests cover all eighteen selected decoders; they
do not constitute fuzz assurance.

## Evidence and decisions

- Target is unmodified WoW 3.3.5a client build 12340, SHA-256
  `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.
- Pinned wow_messages revision is
  `c649e09477528a36472f8c05baff60c0fc7db4d6`; pinned AzerothCore revision is
  `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
- Native `SMSG_TUTORIAL_FLAGS` receiver is `0x00530920..0x005309B5` and accepts
  remaining bytes; AzerothCore `WorldSession::SendTutorialsData` writes eight
  u32s, matching wow_messages `u32[8]`. Codec uses that fixed server-output form.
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

Full SPEC-056 remains incomplete; nonselected settings, captures, fuzz
assurance and complete build-12340 compatibility remain open.
