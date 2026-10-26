# SPEC-060 refer-a-friend and level-grant evidence

Build-12340 world **body** research fixtures for refer-a-friend expiry,
level-grant messages, and the result-selected referral failure. Every byte
literal is synthetic and independently specified; none is a capture or
oracle-encoder output. Five admitted SPEC-060 codecs are implemented and
exercised by `tests/spec_060.rs`; these fixtures record their independent byte
expectations and source evidence.

## Reviewed native and source contract

Native image: original build-12340 client SHA-256
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`;
reused identity-verified `.upstream/native-12340/client-12340.pe` and cached
`client-12340.text.disassembly.txt`. The cached disassembly is evidence only
after instruction review; no new extraction was made.

Pinned comparison revisions:

- wowdecomp `b1c71b8bd108823bca952f16c6f83a7ad33b9648`
- AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`
- wow_messages fork `c649e09477528a36472f8c05baff60c0fc7db4d6`

| Message | Reviewed native trace and selected body | Source comparison / adjudication |
| --- | --- | --- |
| `SMSG_REFER_A_FRIEND_EXPIRED` (`0x001E`, S→C) | Native `CGGameUI::InitializeGame` (`0x0052B550`, registration at `0x0052B727`) routes to `CGGameUI::MessageHandler` (`0x00526530`). Case at `0x00526550–0x00526553` reaches `0x005265FB`; it calls `CDataStore` full-GUID reader `0x0047B400` at `0x00526602`. That helper checks eight bytes and advances by eight (`0x0047B406–0x0047B432`); handler then updates refer-a-friend flags. Contract: one full little-endian `u64` GUID, exactly eight body bytes in this API. | wowdecomp `WoW/Source/Ui/GameUI.cpp:6428–6440` corroborates active receive/action. AzerothCore has only opcode metadata (`STATUS_NEVER`); wow_messages has no matching Wrath body. Native active receiver establishes the admitted body; no sender/capture or native EOF claim. |
| `CMSG_GRANT_LEVEL` (`0x040D`, C→S) | Native `Script_GrantLevel` (`0x00523160`) writes opcode at `0x005231B6–0x005231C3`, serializes target through packed-GUID writer `0x0076DD00` at `0x005231D1`, then sends at `0x005231DA`. `SmartGUID::Put` at `0x0076DC80–0x0076DCEA` emits mask and selected octets. Contract: one packed GUID. | wowdecomp `GameUI_Scripts.cpp:5756–5775`, AzerothCore `ReferAFriendHandler.cpp:23–27`, and Wrath wow_messages declaration/codec agree. Older-build `0x040C` grant alias does not apply. |
| `SMSG_PROPOSE_LEVEL_GRANT` (`0x041F`, S→C) | Native registration at `0x0052B70A` routes through handler switch/table at `0x00526B48`, `0x00526C55–0x00526C6C`; table index `0x0C` selects `0x00526DD9`, which calls packed-GUID reader `0x0076DC20` then proposal action `0x00513FD0`. | wowdecomp `GameUI.cpp:6737–6742`, AzerothCore `ReferAFriendHandler.cpp:61–63`, and Wrath wow_messages declaration/codec agree. Native reader establishes S→C packed GUID. |
| `CMSG_ACCEPT_LEVEL_GRANT` (`0x0420`, C→S) | Native `CGGameUI::AcceptLevelGrant` (`0x00521B00`) writes opcode at `0x00521B49–0x00521B56`, pending grantor through `0x0076DD00` at `0x00521B70`, then sends at `0x00521B79`. | wowdecomp `GameUI.cpp:5899–5912`, AzerothCore `ReferAFriendHandler.cpp:66–73`, and Wrath wow_messages declaration/codec agree on one packed GUID. |
| `SMSG_REFER_A_FRIEND_FAILURE` (`0x0421`, S→C) | Native registration at `0x0052B71A`; switch/table maps this opcode to case `0x00526E02`. `0x0047B3C0` reads four bytes (`0x0047B3C6–0x0047B3E6`); `0x00526E17` compares the complete word with 9; only equality reaches `GetString` at `0x0047B480` with capacity `0x30` (`0x00526E21–0x00526E29`). Contract: little-endian `u32`, name only for result 9, raw C-string bytes. Native `GetString` receives a 48-byte destination, but its capacity behavior does not establish a wire-length maximum; this codec scans only within the supplied body. | wowdecomp `GameUI.cpp:6744–6755`, AzerothCore `ReferAFriendHandler.cpp:23–64`, and the Wrath wowm corroborate u32/result-9 conditional layout. AzerothCore's unbounded writer and wow_messages' UTF-8 `String`/260-byte body bound do not establish native validity bounds. Native capacity exhaustion changes the destination/cursor; it does not prove a 47-byte wire maximum or explicit rejection. The generated decoder narrows `u32` via `as u8` before result validation; the frozen SPEC-060 contract requires full-width validation and preservation of unsupported selectors. Native forwards non-9 values to UI, so supported-code rejection for values outside 0–13 comes from the explicit SPEC-060 contract, not a claim of native rejection. |

For `0x040C CMSG_SET_GRANTABLE_LEVELS` and `0x040E CMSG_REFER_A_FRIEND`, retain
the C→S candidate labels only in source/coverage documentation and the SPEC-010
metadata fixture. Neither has a runtime opcode record, direction metadata, codec,
message type, or packet fixture. The cached 597-call direct-handler-registration map
(`.upstream/native-12340/native-message-handler-map.tsv`) has no row for either
opcode. The bounded native direct-literal census reviewed every material hit:

- `0x040C` hits: `0x0043856E`, `0x004389D8`, `0x00510C63`, `0x00510D03`,
  `0x00535493`, `0x00535923`, `0x00564473`, `0x00567203`, `0x005886D3`,
  `0x005F0043`, `0x007E7D86`, `0x007E7E16`, `0x007E7EE6`, `0x00832F02`,
  `0x00833B79`, `0x00833B83`, `0x00982250`, `0x009AD486`, and `0x008C6BA3`.
  All are stack-size/arithmetic or unrelated object/data uses except
  `0x00982250`, an argument in `CSplineParticleEmitter::Clone`, and
  `0x008C6BA3`, a `memset` size passed to fill helper `0x0040BB80` from
  `0x008C6B90–0x008C6BC5`.
- `0x040E` hits: `0x0040AD88` in `LoadingScreenEnableShip` and `0x00741A09` in
  `DynamicFlagsChangeHandler`; both are source-line arguments to
  `ClntObjMgrObjectPtr` (`0x004D4DB0`), not packet identifiers. Reconstructed
  source locations are `LoadingScreen.cpp:1252–1262` and
  `Object/ObjectClient/Unit_C.cpp:770–777`.

The review inspected pinned wowdecomp paths in `WoW/Source/Ui/GameUI.cpp`,
`GameUI_Scripts.cpp`, `LoadingScreen.cpp`, `WoW/Source/Object/ObjectClient/Unit_C.cpp`,
and `WoW/Source/Net/ClientServices.cpp`; no message-specific sender, receiver,
reader, or writer was established. AzerothCore's pinned
`src/server/game/Handlers/ReferAFriendHandler.cpp` has no path for either
message; its `src/server/game/Server/Protocol/Opcodes.cpp:1167–1169` entries
are `STATUS_NEVER` / `Handle_NULL` metadata. Pinned wow_messages has no Wrath
body for either; its older `CMSG_GRANT_LEVEL` alias at `0x040C` is a different
message. This supports reviewed catalog-only / nonblocking dispositions for
unmodified build 12340. The bounded direct-code and source-path review does not
prove universal nonexistence, rule out runtime-generated routes, assert no
custom-build traffic, or establish empty bodies. Reassess these rows under the
shared final catalog-only review once all planned codec implementation is
complete.

Static code review does not establish native packet EOF behavior. The shared
complete-body contract requires trailing-byte rejection as local API policy.
All five admitted codecs reject suffix bytes; this is local API behavior, not a
native EOF claim. No live client execution or packet capture is claimed.

## Independent expected bodies

The fixture IDs below freeze expected bytes and fields exercised by public
read/write/length/prefix/trailing tests. Packed selected-zero input is tested
with its canonical re-encoding explicitly distinguished.

| File (each listed once) | Fixture ID stem | Bytes | Expected observation |
| --- | --- | ---: | --- |
| `expiry-full-guid.hex` | `S060-001E-SC-FULL-GUID` | 8 | Full GUID `0xFEDCBA9876543210`. |
| `expiry-full-guid-zero.hex` | `S060-001E-SC-FULL-GUID-ZERO` | 8 | Full zero GUID. |
| `expiry-full-guid-max.hex` | `S060-001E-SC-FULL-GUID-MAX` | 8 | Full `u64::MAX` GUID. |
| `grant-level-packed-guid.hex` | `S060-040D-CS-PACKED-GUID` | 9 | Packed GUID `0xFEDCBA9876543210`. |
| `grant-level-zero.hex` | `S060-040D-CS-PACKED-GUID-ZERO` | 1 | Zero packed GUID. |
| `grant-level-max.hex` | `S060-040D-CS-PACKED-GUID-MAX` | 9 | Packed `u64::MAX` GUID. |
| `propose-level-packed-guid.hex` | `S060-041F-SC-PACKED-GUID` | 4 | Packed GUID `0x80FF000000000001`. |
| `propose-level-zero.hex` | `S060-041F-SC-PACKED-GUID-ZERO` | 1 | Zero packed GUID. |
| `propose-level-max.hex` | `S060-041F-SC-PACKED-GUID-MAX` | 9 | Packed `u64::MAX` GUID. |
| `propose-level-selected-zeros.hex` | `S060-041F-SC-PACKED-GUID-SELECTED-ZEROS` | 9 | Selected zero octets decode to zero; canonical write is `00`. |
| `accept-level-packed-guid.hex` | `S060-0420-CS-PACKED-GUID` | 4 | Packed GUID `0x0001230000450000`. |
| `accept-level-zero.hex` | `S060-0420-CS-PACKED-GUID-ZERO` | 1 | Zero packed GUID. |
| `accept-level-max.hex` | `S060-0420-CS-PACKED-GUID-MAX` | 9 | Packed `u64::MAX` GUID. |
| `result-00.hex` | `S060-0421-SC-RESULT-00` | 4 | `None`, no name. |
| `result-01.hex` | `S060-0421-SC-RESULT-01` | 4 | `NotReferredBy`, no name. |
| `result-02.hex` | `S060-0421-SC-RESULT-02` | 4 | `TargetTooHigh`, no name. |
| `result-03.hex` | `S060-0421-SC-RESULT-03` | 4 | `InsufficientGrantableLevels`, no name. |
| `result-04.hex` | `S060-0421-SC-RESULT-04` | 4 | `TooFar`, no name. |
| `result-05.hex` | `S060-0421-SC-RESULT-05` | 4 | `DifferentFaction`, no name. |
| `result-06.hex` | `S060-0421-SC-RESULT-06` | 4 | `NotNow`, no name. |
| `result-07.hex` | `S060-0421-SC-RESULT-07` | 4 | `GrantLevelMax`, no name. |
| `no-target.hex` | `S060-0421-SC-RESULT-08` | 4 | `NoTarget`, no name. |
| `not-in-group.hex` | `S060-0421-SC-RESULT-09-NAME-ADA` | 8 | `NotInGroup`, raw name bytes `41 64 61`. |
| `result-0A.hex` | `S060-0421-SC-RESULT-0A` | 4 | `SummonLevelMax`, no name. |
| `result-0B.hex` | `S060-0421-SC-RESULT-0B` | 4 | `SummonCooldown`, no name. |
| `result-0C.hex` | `S060-0421-SC-RESULT-0C` | 4 | `InsufficientExpansionLevel`, no name. |
| `result-0D.hex` | `S060-0421-SC-RESULT-0D` | 4 | `SummonOffline`, no name. |
| `not-in-group-empty-name.hex` | `S060-0421-SC-RESULT-09-NAME-EMPTY` | 5 | Empty raw name is valid. |
| `not-in-group-nonutf8.hex` | `S060-0421-SC-NAME-NONUTF8` | 7 | Raw name bytes `80 FE`, no UTF-8 conversion. |
| `not-in-group-name-47-content.hex` | `S060-0421-SC-NAME-47-CONTENT-DESTINATION-FIT` | 52 | 47 content bytes plus NUL fit the native destination; accepted, not a wire maximum. |
| `not-in-group-name-48-content-over-destination-capacity.hex` | `S060-0421-SC-NAME-48-CONTENT-OVER-DESTINATION-CAPACITY` | 53 | 48 content bytes plus NUL exceed native destination capacity; accepted by the local body-bounded codec. No native acceptance/preservation claim. |

## Malformed and unsupported cases

| File (each listed once) | Fixture ID | Bytes | Expected observation |
| --- | --- | ---: | --- |
| `not-in-group-name-missing-nul.hex` | `S060-0421-SC-NAME-MISSING-NUL-READ` | 52 | No NUL in supplied body; `PrimitiveError::Read(ReadError::MissingTerminator { offset: 4 })`. |
| `not-in-group-trailing.hex` | `S060-0421-SC-NAME-TRAILING-TRAIL` | 9 | Reject suffix after result-9 name. |
| `unsupported-0e.hex` | `S060-0421-SC-UNSUPPORTED-0E-UNKNOWN` | 4 | `UnsupportedFailureCode { value: 14 }`. |
| `high-result.hex` | `S060-0421-SC-UNSUPPORTED-0109-UNKNOWN` | 8 | `UnsupportedFailureCode { value: 0x109 }`, not result 9. |
| `unsupported-u32-max.hex` | `S060-0421-SC-UNSUPPORTED-U32-MAX-UNKNOWN` | 4 | `UnsupportedFailureCode { value: u32::MAX }`. |

`tests/spec_060.rs` exercises 31 accepted and five malformed independent body
fixtures across ten focused tests, including all five decoder arbitrary-input
properties, structured GUID round trips, constructor invariants, opcode
width/direction checks, every accepted fixture prefix, and suffix rejection.
The 48-content-byte name is accepted for both decode and separately constructed
encode; missing terminators remain malformed. Local `cargo test --test spec_060
--test spec_010 --test architecture --test target`, nightly format check,
warning-denied all-target Clippy, all-feature tests, and `make check` pass.
Hosted CI was not run. Fuzz infrastructure and a smoke command are unavailable;
property tests are not fuzz assurance.
