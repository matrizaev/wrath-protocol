# SPEC-062 console/developer body fixtures

Five independent synthetic body literals for the two native-admitted S→C codecs. Build target: unmodified WoW 3.3.5a build 12340. These bytes are hand-constructed from reviewed native field widths/order, not captures or output from an oracle encoder. Bodies exclude opcode and frame headers; native reads establish the body fields, not packet EOF behavior.

## Evidence pins and trace

- Original client PE32/i386 SHA-256: `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.
- wowdecomp: `b1c71b8bd108823bca952f16c6f83a7ad33b9648`.
- AzerothCore: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
- wow_messages: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
- Native `CGPlayer_C::PlayerInitializeMessageHandlers` registers `0x001B` at `0x006E8A00–0x006E8A09` and `0x0023` at `0x006E8A0E–0x006E8A17` to `OnPlayerEvent` (`0x006E2E90`). The receiver dispatch at `0x006E2EBD–0x006E2ECA` selects `0x001B` at `0x006E2F1C`, which calls `CDataStore::Get(uint32_t&)` (`0x0047B3C0`) twice at `0x006E2F22` and `0x006E2F2D`: two ordered little-endian words. The `0x0023` branch at `0x006E2ED0` calls `0x00401140`; original instructions `0x00401145–0x0040115F` read and return one `u8` through `CDataStore::Get(uint8_t&)` (`0x0047B340`). `0x006E2EDB` branches on zero/nonzero for UI action. The helper implementations are corroborated by wowdecomp `Engine/Source/Base/CDataStore.cpp:288–317`.
- wowdecomp `WoW/Source/Object/ObjectClient/Player_C.cpp:4418–4515,9005–9031` reconstructs both native reads and the nonzero toggle action. AzerothCore only has opcode registrations at `Opcodes.h:57,65` / `Opcodes.cpp:158,166`, with no matching body writer. Pinned wow_messages has no body declaration or codec for either S→C message. Native instructions control. These source gaps do not narrow wire representation.
- Native and reconstructed handlers establish exact field reads, not server emission, captures, or native frame boundaries/EOF policy. Local complete-body decoders reject suffixes under the shared API contract.

## Accepted literal inventory

| File | Base fixture ID | Direction/opcode; exact body length | Expected public fields and derived boundary cases |
| --- | --- | --- | --- |
| `force-action-show-asymmetric.hex` | `S062-001B-SC-RAW-WORDS-ASYMMETRIC` | S→C `0x001B`; 8 bytes | `first = 0x11223344`, `second = 0xA1B2C3D4`; all strict prefixes truncate, one appended `EE` is trailing data. |
| `force-action-show-zero-max.hex` | `S062-001B-SC-RAW-WORDS-ZERO-MAX` | S→C `0x001B`; 8 bytes | `first = 0`, `second = u32::MAX`; all strict prefixes truncate, one appended `EE` is trailing data. |
| `godmode-disabled.hex` | `S062-0023-SC-RAW-OCTET-ZERO` | S→C `0x0023`; 1 byte | Raw `enabled = 0`; empty prefix truncates, one appended `EE` is trailing data. |
| `godmode-noncanonical.hex` | `S062-0023-SC-RAW-OCTET-NONCANONICAL` | S→C `0x0023`; 1 byte | Raw `enabled = 0xFE`; empty prefix truncates, one appended `EE` is trailing data. |
| `godmode-max.hex` | `S062-0023-SC-RAW-OCTET-MAX` | S→C `0x0023`; 1 byte | Raw `enabled = u8::MAX`; empty prefix truncates, one appended `EE` is trailing data. |

The two-word body prefixes of lengths 0–3 report `Truncated { offset: 0, needed: 4, remaining: prefix_len }`; lengths 4–7 report `Truncated { offset: 4, needed: 4, remaining: prefix_len - 4 }`. Their appended-byte case reports `TrailingBytes { offset: 8, remaining: 1 }`. Each one-byte body's empty prefix reports `Truncated { offset: 0, needed: 1, remaining: 0 }`; its appended-byte case reports `TrailingBytes { offset: 1, remaining: 1 }`. Separate public values are constructed for write assertions. There are no invalid scalar values, count boundaries, or conditional layouts.

The existing server-frame APIs also have two synthetic integration expectations, not additional body fixtures or server-capture claims: `S062-001B-SC-RAW-WORDS-ASYMMETRIC-FRAME` is `00 0a 1b 00 44 33 22 11 d4 c3 b2 a1` (header/body/wire lengths 4/8/12); `S062-0023-SC-RAW-OCTET-NONCANONICAL-FRAME` is `00 03 23 00 fe` (4/1/5). Full operation IDs, each boundary expectation, and native/source locators are in [native-cases.md](native-cases.md).

Sixteen of the 17 other assigned slots have bounded `ReviewedCatalogOnly` dispositions from SPEC-068; `0x0002 CMSG_DBLOOKUP` remains a `LayoutCandidate`. Context review of native `WowConnection__Send` (`0x004675F0`) confirms immediate hits at `0x0046761C`/`0x00467635` assign local return/status value 2, not a packet opcode. This still does not establish whether the lower-priority wowm CString applies to build 12340 or establish a body contract. See the [catalog review](../../../docs/evidence/spec-068-catalog-review.md#remaining-layout-candidate-0x0002-cmsg_dblookup). All 17 remain codec-free, with direction metadata retained and no body or universal-absence claim. Full-coverage closure remains open. Fuzz infrastructure/smoke run, native captures, native EOF assurance, and hosted CI are not claimed.
