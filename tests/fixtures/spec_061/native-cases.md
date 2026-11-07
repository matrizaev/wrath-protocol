# SPEC-061 native field and fixture review

Build 12340, original client SHA-256
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.
Pinned corroboration revisions: wowdecomp
`b1c71b8bd108823bca952f16c6f83a7ad33b9648`, AzerothCore
`015976f5298ad374c4e6f8a8d22665946cb4ec32`, wow_messages
`c649e09477528a36472f8c05baff60c0fc7db4d6`. Native static control-flow and
field findings were frozen in the read-only [SPEC-061](../../../specs/SPEC-061-dance-and-minigame-catalog.md)
and [approved implementation plan](../../../.codex/spec-061-implementation-plan.md).
Literal bytes below were independently composed from the traced widths/order;
no fixture is a capture or oracle encoder output. Native EOF behavior is not
established. Full source priority/discrepancy treatment is in the plan §2–4.

## Native path groups

- **Minigame setup/state:** `CGMinigameInfo::InitializeGame`
  `0x005C5720–0x005C5745`, handlers `Packet_SMSG_MINIGAME_SETUP`
  `0x005C5690–0x005C5718` and `Packet_SMSG_MINIGAME_STATE`
  `0x005C54D0–0x005C54FC`; `CreateMinigame` `0x00847C20–0x00847C9B`,
  `CMinigame_C::UpdateSetup` `0x00847CA0–0x00847CF3`, and
  `CMinigameTicTacToe_C::UpdateState` `0x00847D00–0x00847D33`. wowdecomp
  `CGMinigameInfo.cpp:13–16,27–33,47–60`, `Minigame_c.cpp:30–61`; pinned AC
  has only never/null metadata, wow_messages no body. Selector 1 is the only
  evidenced successful game type. Setup literal board bytes are explicitly
  `00..3F`, two unknown u64s are asymmetric, and state 2 alone adds final `FE`.
- **Client minigame move:** `CMinigame_C::MakeMove`
  `0x00847DC0–0x00847E69`: full u64 GUID, u8 type, u32 parameter, send call.
  wowdecomp `Minigame_c.cpp:84–95`; AC never/null and no wowm body. Parameter
  literal retains signed raw bits `89ABCDEF`, not game-rule validation.
- **Dance notification/play:** registered handlers and senders are traced in
  SPEC-061 §4: `Packet_SMSG_NOTIFY_DANCE` `0x00576730–0x00576A89`,
  `CGDanceStudio::PlayDance` `0x00576100–0x005761C2`, and
  `Packet_SMSG_PLAY_DANCE` `0x00575AB0–0x00575B6F`. wowdecomp
  `DanceStudio.cpp:25–108,214–244,312–337`; AC never/null; no matching wowm
  body. Notification bit 3 selects error; non-UTF8 name and unknown flag bits
  ensure raw preservation. Play update values use asymmetrical signed/raw words.
- **Dance stop/sync:** native `CGPlayer_C::Dance`
  `0x006DE870–0x006DE914`, active `Packet_SMSG_STOP_DANCE`
  `0x00575850–0x00575891`, and `CGPlayer_C::DanceMoveComplete`
  `0x006E17C0–0x006E1880`. wowdecomp `Player_C.cpp:13274–13308,13324–13332`;
  AC never/null and no matching wowm body. Stop sender writes zero; raw `E7`
  is deliberately only a codec preservation boundary. Sync sender writes no
  body field and is an active message-specific send path.
- **Dance query/cache:** native `DBCache::GetRecord<DanceCache>`
  `0x006806D0–0x00680767`, `SendSingleQuery` `0x00668A20–0x00668AC9`,
  DanceCache query registration/configuration `0x009CB920–0x009CB940`,
  `ReceiveDance` `0x00635AB0–0x00635B38`, `DanceCache::Unpack`
  `0x0098D300–0x0098D38E`, `ReceiveInvalidateDance`
  `0x006354F0–0x00635516`, and SmartGUID reader/writer
  `0x0076DC20` / `0x0076DC80`. wowdecomp `DanceStudio.cpp:266–307`,
  `DBCacheInstances.cpp:70,372–382`, `DBCache.h`, `DanceCache.cpp:56–70`,
  `WGUID.cpp:6–21`; AC never/server except learned-moves sender;
  no matching wowm bodies. Query key fixture is signed -2. Response fixtures
  cover denied marker, zero/one moves, raw name, high GUID bytes, and selected
  zero packed-GUID octet canonicalization. The 128-content-byte plus following
  NUL case is required by native `CDataStore::GetString` behavior
  `0x0047B480–0x0047B55D` called at `0x0098D328–0x0098D338`; as tracked in
  ORACLE-049, helper skips a following byte after filling the 128-byte
  destination without validating it. Do not infer a broader name limit.
- **Learned move mask:** active native `Packet_SMSG_LEARNED_DANCE_MOVES`
  `0x005758A0–0x005758B6` reads u64. AC `CharacterHandler.cpp:886,1187`
  writes two zero u32 values (same eight bytes). wowdecomp
  `DanceStudio.cpp:110–114`; no matching wowm body. Raw fixture ensures mask
  bits remain lossless.

AzerothCore does not establish layouts for these messages except the
`SMSG_LEARNED_DANCE_MOVES` zero bytes. Pinned wow_messages has no matching
Wrath body declarations. Catalog registrations and STATUS_NEVER alone were not
used to claim native absence. The other ten assigned rows received bounded
`ReviewedCatalogOnly` dispositions in SPEC-068; they remain codec-free and make
no universal-absence, traffic, or body-layout claim. See the
[SPEC-068 catalog review](../../../docs/evidence/spec-068-catalog-review.md#additional-spec-061-catalog-only-dispositions).

## Fixture-by-fixture IDs and expectations

The filename column lists every `.hex` file in this directory exactly once.
Stable operation IDs, exact body length, direction, opcode, expected fields,
branch, and derivation are recorded per row; `PREFIX` means all strict prefixes,
`TRAIL` means an appended `A5` except empty sync's one-byte case.

| File | Fixture operation IDs | Exact body | Native trace and independent derivation |
| --- | --- | --- | --- |
| `minigame-setup-state-01.hex` | `S061-02F6-SC-STATE-01-READ; S061-02F6-SC-STATE-01-WRITE; S061-02F6-SC-STATE-01-LENGTH; S061-02F6-SC-STATE-01-PREFIX; S061-02F6-SC-STATE-01-TRAIL` | S→C `0x02F6`, 90 bytes; state 1, type 1, GUID `8877665544332211`, u64s `1122334455667788` / `99AABBCCDDEEFF00`, board 00..3F, no tail. | Setup path group; fixed field widths sum to 90. |
| `minigame-setup-state-02.hex` | `S061-02F6-SC-STATE-02-READ; S061-02F6-SC-STATE-02-WRITE; S061-02F6-SC-STATE-02-LENGTH; S061-02F6-SC-STATE-02-PREFIX; S061-02F6-SC-STATE-02-TRAIL` | S→C `0x02F6`, 91 bytes; same body, state 2 plus FE. | `UpdateSetup` state comparison selects final u8; independent extra byte yields 91. |
| `minigame-state-update.hex` | `S061-02F7-SC-STATE-UPDATE-READ; S061-02F7-SC-STATE-UPDATE-WRITE; S061-02F7-SC-STATE-UPDATE-LENGTH; S061-02F7-SC-STATE-UPDATE-PREFIX; S061-02F7-SC-STATE-UPDATE-TRAIL` | S→C `0x02F7`, 10 bytes; nine bytes 10..18 then A5. | TicTacToe state reader's nine u8 loop and final u8. |
| `minigame-move-raw.hex` | `S061-02F8-CS-MOVE-RAW-READ; S061-02F8-CS-MOVE-RAW-WRITE; S061-02F8-CS-MOVE-RAW-LENGTH; S061-02F8-CS-MOVE-RAW-PREFIX; S061-02F8-CS-MOVE-RAW-TRAIL` | C→S `0x02F8`, 13 bytes; full GUID, E3, signed -1985229329. | MakeMove full GUID/u8/u32 order; hand-composed asymmetric words. |
| `notify-dance-error.hex` | `S061-044A-SC-ERROR-READ; S061-044A-SC-ERROR-WRITE; S061-044A-SC-ERROR-LENGTH; S061-044A-SC-ERROR-PREFIX; S061-044A-SC-ERROR-TRAIL` | S→C `0x044A`, 8 bytes; flags 88 selects error word 2. | Bit-3 branch and two raw u32 words. |
| `notify-dance-nonutf8.hex` | `S061-044A-SC-DANCE-NONUTF8-READ; S061-044A-SC-DANCE-NONUTF8-WRITE; S061-044A-SC-DANCE-NONUTF8-LENGTH; S061-044A-SC-DANCE-NONUTF8-PREFIX; S061-044A-SC-DANCE-NONUTF8-TRAIL` | S→C `0x044A`, 14 bytes; flags 80000001, id 11223344, name 80+NUL, unknown AABBCCDD. | Normal branch order flags/id/CString/u32; raw non-UTF8 and preserved high flag. |
| `play-dance-request.hex` | `S061-044B-CS-PLAY-READ; S061-044B-CS-PLAY-WRITE; S061-044B-CS-PLAY-LENGTH; S061-044B-CS-PLAY-PREFIX; S061-044B-CS-PLAY-TRAIL` | C→S `0x044B`, 8 bytes; words 11223344 and AABBCCDD. | PlayDance's two Put-u32 calls, exact 8 bytes. |
| `play-dance-update.hex` | `S061-044C-SC-PLAY-READ; S061-044C-SC-PLAY-WRITE; S061-044C-SC-PLAY-LENGTH; S061-044C-SC-PLAY-PREFIX; S061-044C-SC-PLAY-TRAIL` | S→C `0x044C`, 24 bytes; full GUID, dance id -2, start 10203040, seed 55667788, version 99AABBCC. | Active reader: u64 then four u32 slots; signed id preserves bits. |
| `stop-dance-zero.hex` | `S061-044E-CS-STOP-ZERO-READ; S061-044E-CS-STOP-ZERO-WRITE; S061-044E-CS-STOP-ZERO-LENGTH; S061-044E-CS-STOP-ZERO-PREFIX; S061-044E-CS-STOP-ZERO-TRAIL` | C→S `0x044E`, 1 byte, zero. | Native Dance sender's single literal-zero Put-u8. |
| `stop-dance-update.hex` | `S061-044F-SC-STOP-READ; S061-044F-SC-STOP-WRITE; S061-044F-SC-STOP-LENGTH; S061-044F-SC-STOP-PREFIX; S061-044F-SC-STOP-TRAIL` | S→C `0x044F`, 8 bytes; full GUID `0123456789ABCDEF`. | Active stop-dance handler reads one full u64. |
| `dance-sync-empty.hex` | `S061-0450-CS-EMPTY-READ; S061-0450-CS-EMPTY-WRITE; S061-0450-CS-EMPTY-LENGTH; S061-0450-CS-EMPTY-TRAIL` | C→S `0x0450`, 0 bytes. | Active sender writes opcode and calls send without body fields; no prefix exists. |
| `dance-query-request.hex` | `S061-0451-CS-QUERY-READ; S061-0451-CS-QUERY-WRITE; S061-0451-CS-QUERY-LENGTH; S061-0451-CS-QUERY-PREFIX; S061-0451-CS-QUERY-TRAIL` | C→S `0x0451`, 4 bytes; signed key -2. | Cache SendSingleQuery writes configured opcode and signed key as one u32; requester disabled. |
| `dance-query-denied.hex` | `S061-0452-SC-DENIED-READ; S061-0452-SC-DENIED-WRITE; S061-0452-SC-DENIED-LENGTH; S061-0452-SC-DENIED-PREFIX; S061-0452-SC-DENIED-TRAIL` | S→C `0x0452`, 4 bytes; marked raw ID 8000002A, decoded denied key 42. | Native Unpack tests high bit before any record fields and passes low 31 bits to deny action. |
| `dance-query-record-zero-moves.hex` | `S061-0452-SC-RECORD-ZERO-MOVES-READ; S061-0452-SC-RECORD-ZERO-MOVES-WRITE; S061-0452-SC-RECORD-ZERO-MOVES-LENGTH; S061-0452-SC-RECORD-ZERO-MOVES-PREFIX; S061-0452-SC-RECORD-ZERO-MOVES-TRAIL` | S→C `0x0452`, 23 bytes; ID, packed GUID, D+NUL, count 0, version. | Native record field sequence; zero count still followed by version. |
| `dance-query-response-name-127.hex` | `S061-0452-SC-RECORD-NAME-127-CONTENT-READ; S061-0452-SC-RECORD-NAME-127-CONTENT-WRITE; S061-0452-SC-RECORD-NAME-127-CONTENT-LENGTH; S061-0452-SC-RECORD-NAME-127-CONTENT-PREFIX; S061-0452-SC-RECORD-NAME-127-CONTENT-TRAIL` | S→C `0x0452`, 149 bytes; 127 A bytes+NUL, count 0, version. | Ordinary GetString path fits 127 content plus terminator in capacity 128. |
| `dance-query-record-one-move.hex` | `S061-0452-SC-RECORD-ONE-MOVE-READ; S061-0452-SC-RECORD-ONE-MOVE-WRITE; S061-0452-SC-RECORD-ONE-MOVE-LENGTH; S061-0452-SC-RECORD-ONE-MOVE-PREFIX; S061-0452-SC-RECORD-ONE-MOVE-TRAIL` | S→C `0x0452`, 27 bytes; one record (-16657, 7D, A6), version. | Native counted four-byte DANCEMOVE loop and trailing version. |
| `dance-query-selected-zero-guid.hex` | `S061-0452-SC-SELECTED-ZERO-GUID-READ` | S→C `0x0452`, 15 bytes; ID 7, selected zero GUID octet, empty name, count 0, version. | SmartGUID reader accepts selected zero byte; input is noncanonical but structurally readable. |
| `dance-query-selected-zero-guid-canonical.hex` | `S061-0452-SC-SELECTED-ZERO-GUID-CANONICAL-WRITE` and `S061-0452-SC-SELECTED-ZERO-GUID-CANONICAL-LENGTH` | S→C `0x0452`, 14 bytes; same fields with canonical zero mask. | Independent expected bytes derived from native SmartGUID writer omitting zero octets (`0x0076DC80`), not from local codec output. |
| `dance-query-response-name-128.hex` | `S061-0452-SC-RECORD-NAME-128-CONTENT-READ; S061-0452-SC-RECORD-NAME-128-CONTENT-WRITE; S061-0452-SC-RECORD-NAME-128-CONTENT-LENGTH; S061-0452-SC-RECORD-NAME-128-CONTENT-BOUNDARY; S061-0452-SC-RECORD-NAME-128-CONTENT-PREFIX; S061-0452-SC-RECORD-NAME-128-CONTENT-TRAIL` | S→C `0x0452`, 150 bytes; 128 A bytes + following NUL, zero moves, version. | Full-buffer GetString branch consumes one byte past copied capacity without NUL validation; NUL here permits subsequent count/version. This exact case is admitted, not a generic length cap. |
| `dance-invalidate.hex` | `S061-0453-SC-INVALIDATE-READ; S061-0453-SC-INVALIDATE-WRITE; S061-0453-SC-INVALIDATE-LENGTH; S061-0453-SC-INVALIDATE-PREFIX; S061-0453-SC-INVALIDATE-TRAIL` | S→C `0x0453`, 4 bytes; raw ID 89ABCDEF. | Active ReceiveInvalidateDance reads one u32 then invalidates cache. |
| `learned-dance-moves-zero.hex` | `S061-0455-SC-LEARNED-ZERO-READ; S061-0455-SC-LEARNED-ZERO-WRITE; S061-0455-SC-LEARNED-ZERO-LENGTH; S061-0455-SC-LEARNED-ZERO-PREFIX; S061-0455-SC-LEARNED-ZERO-TRAIL` | S→C `0x0455`, 8 zero bytes. | Native reader is u64; ACore writes zero,u32 twice, corroborating same eight-byte serialization. |
| `learned-dance-moves-raw.hex` | `S061-0455-SC-LEARNED-RAW-READ; S061-0455-SC-LEARNED-RAW-WRITE; S061-0455-SC-LEARNED-RAW-LENGTH; S061-0455-SC-LEARNED-RAW-PREFIX; S061-0455-SC-LEARNED-RAW-TRAIL` | S→C `0x0455`, 8 bytes; raw mask FEDCBA9876543210. | Same native u64 field; independent asymmetric raw mask tests bit preservation. |

## S061-044E-CS-STOP-RAW-E7-READ

File `stop-dance-raw-e7.hex` stores one literal byte `E7` for build 12340,
C→S opcode `0x044E`, exact body length 1. Both stable operations use this saved
literal: `S061-044E-CS-STOP-RAW-E7-READ` decodes and preserves value `E7`, and
`S061-044E-CS-STOP-RAW-E7-WRITE` separately constructs raw value `E7` and
compares exact bytes; test also checks one-byte encoded length. This is a
synthetic raw-octet preservation boundary, not a claim that native sender emits
anything except zero. Native `CGPlayer_C::Dance` (`0x006DE870–0x006DE914`)
writes one literal-zero byte through `0x0047AFE0`; wowdecomp
`Player_C.cpp:13274–13308` corroborates. Pinned AzerothCore has never/null
metadata, and wow_messages has no matching body. This codec preserves raw byte
because sender evidence alone does not establish receiver-side constant
validation.

## Derived boundary cases

The following inputs are constructed from loaded literals in
`tests/spec_061.rs`; no duplicate packet literal is stored inline.

| Stable case ID | Source and mutation | Expected error or success |
| --- | --- | --- |
| `S061-02F6-SC-GAME-TYPE-UNSUPPORTED-UNKNOWN` | Setup state-01, selector byte offset 8 set to each value other than 1. | `UnsupportedLayout` with selector `game_type` and unchanged byte. |
| `S061-02F6-SC-STATE-ALL-OCTETS-BOUNDARY` | Setup state-01, state byte offset 9 varied across all u8; add FE only for state 2. | Every raw state succeeds; only state 2 has 91-byte body. |
| `S061-044A-SC-DANCE-NONUTF8-MISSING-NUL-READ` | Notify normal body, remove NUL at offset 9. | `Primitive(Read(MissingTerminator { offset: 8 }))`. |
| `S061-044A-SC-DANCE-NAME-128-CONTENT-BOUNDARY` | Notify body name bytes at 8..10 replaced by 128 A bytes and NUL. | Success, raw name length 128, full body size 141. |
| `S061-0452-SC-RECORD-NAME-127-MISSING-NUL-READ` | 127-name body: remove NUL at 140 and replace count/version suffix with FF. | `Primitive(Read(MissingTerminator { offset: 13 }))`. |
| `S061-0452-SC-RECORD-COUNT-ONE-MISSING-MOVE-BOUNDARY` | Zero-move body count word at offset 15 changed to 1. | `Read(Truncated)` before reserve/iteration. |
| `S061-0452-SC-RECORD-COUNT-U32-MAX-BOUNDARY` | Zero-move body count at offset 15 changed to `u32::MAX`. | `Read(Truncated)` on x86_64; checked `LengthOverflow` may precede on narrower targets. |
| `S061-0452-SC-RECORD-ONE-MOVE-MISSING-VERSION-PREFIX` | One-move fixture shortened by final four-byte version. | `Read(Truncated)` due count feasibility before allocation. |

Fuzz infrastructure and smoke command remain unavailable. Proptest supplies
arbitrary-input coverage but is not fuzz assurance. No captures, native run, or
hosted CI result are claimed.
