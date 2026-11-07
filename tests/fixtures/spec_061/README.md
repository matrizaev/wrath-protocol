# SPEC-061 dance and minigame byte evidence

Build-12340 world **body** fixtures for dance and minigame messages. All 23
hex files contain synthetic independent literals, not captures or oracle encoder
output. Thirteen native-evidenced directions have typed codecs. Ten other
assigned rows remain unimplemented and codec-free, with bounded
`ReviewedCatalogOnly` dispositions from SPEC-068. No type, empty codec, or body
fixture is introduced; these dispositions do not claim universal absence or a
body layout.

## Evidence pins and scope

- Native PE32/i386 build 12340 SHA-256:
  `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.
  Reviewed instructions and limits are frozen in
  [SPEC-061 §2–4](../../../specs/SPEC-061-dance-and-minigame-catalog.md)
  and [the approved plan §2–4](../../../.codex/spec-061-implementation-plan.md).
- wowdecomp `b1c71b8bd108823bca952f16c6f83a7ad33b9648`.
- AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
- wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`.
- Source priority: native instructions, wowdecomp, matching AzerothCore,
  wow_messages. The latter two have no minigame/dance bodies except the
  AzerothCore eight-byte learned-moves writer. No captured packets or native
  EOF behavior are claimed.

Each accepted nonempty read fixture has every strict prefix tested and rejects
one appended `A5` byte; errors are typed truncation/missing-NUL/trailing-byte
errors. Tests load each literal from its listed file. Write values are
independently constructed. The dance-cache response's packed GUID accepts a
selected zero octet and re-encodes canonically; both input and canonical output
have separate fixtures. `SMSG_NOTIFY_DANCE` has body-bounded CString with no
inferred capacity limit. DanceCache `GetString(..., 128)` explicitly tests both
127 content bytes plus NUL and the native full-buffer 128 content bytes plus
following NUL case.

## Accepted fixture inventory

All lengths are payload-body lengths. Operation IDs are exact stable fixture IDs;
for read fixtures `PREFIX` denotes every strict prefix and `TRAIL` one appended
`A5`. Every literal is build 12340 and direction/opcode shown here.

| File | Base fixture ID / operations | Direction, opcode | Bytes | Expected fields / case |
| --- | --- | --- | ---: | --- |
| `minigame-setup-state-01.hex` | `S061-02F6-SC-STATE-01-READ; S061-02F6-SC-STATE-01-WRITE; S061-02F6-SC-STATE-01-LENGTH; S061-02F6-SC-STATE-01-PREFIX; S061-02F6-SC-STATE-01-TRAIL` | S→C `0x02F6` | 90 | Full GUID `8877665544332211`, selector 1, state 1, two asymmetric u64s, board `00..3F`; no tail. |
| `minigame-setup-state-02.hex` | `S061-02F6-SC-STATE-02-READ; S061-02F6-SC-STATE-02-WRITE; S061-02F6-SC-STATE-02-LENGTH; S061-02F6-SC-STATE-02-PREFIX; S061-02F6-SC-STATE-02-TRAIL` | S→C `0x02F6` | 91 | Same fields, state 2 and final `FE`. |
| `minigame-state-update.hex` | `S061-02F7-SC-STATE-UPDATE-READ; S061-02F7-SC-STATE-UPDATE-WRITE; S061-02F7-SC-STATE-UPDATE-LENGTH; S061-02F7-SC-STATE-UPDATE-PREFIX; S061-02F7-SC-STATE-UPDATE-TRAIL` | S→C `0x02F7` | 10 | Board `10..18`, unknown `A5`. |
| `minigame-move-raw.hex` | `S061-02F8-CS-MOVE-RAW-READ; S061-02F8-CS-MOVE-RAW-WRITE; S061-02F8-CS-MOVE-RAW-LENGTH; S061-02F8-CS-MOVE-RAW-PREFIX; S061-02F8-CS-MOVE-RAW-TRAIL` | C→S `0x02F8` | 13 | Full GUID `8877665544332211`, raw type `E3`, signed parameter with raw bits `89ABCDEF`. |
| `notify-dance-error.hex` | `S061-044A-SC-ERROR-READ; S061-044A-SC-ERROR-WRITE; S061-044A-SC-ERROR-LENGTH; S061-044A-SC-ERROR-PREFIX; S061-044A-SC-ERROR-TRAIL` | S→C `0x044A` | 8 | Flags `00000088`, bit 3 selects raw error 2; other flags preserved. |
| `notify-dance-nonutf8.hex` | `S061-044A-SC-DANCE-NONUTF8-READ; S061-044A-SC-DANCE-NONUTF8-WRITE; S061-044A-SC-DANCE-NONUTF8-LENGTH; S061-044A-SC-DANCE-NONUTF8-PREFIX; S061-044A-SC-DANCE-NONUTF8-TRAIL` | S→C `0x044A` | 14 | Flags `80000001`, dance ID `11223344`, raw name `80`, unknown `AABBCCDD`. |
| `play-dance-request.hex` | `S061-044B-CS-PLAY-READ; S061-044B-CS-PLAY-WRITE; S061-044B-CS-PLAY-LENGTH; S061-044B-CS-PLAY-PREFIX; S061-044B-CS-PLAY-TRAIL` | C→S `0x044B` | 8 | Raw words `11223344`, `AABBCCDD`. |
| `play-dance-update.hex` | `S061-044C-SC-PLAY-READ; S061-044C-SC-PLAY-WRITE; S061-044C-SC-PLAY-LENGTH; S061-044C-SC-PLAY-PREFIX; S061-044C-SC-PLAY-TRAIL` | S→C `0x044C` | 24 | Full GUID, dance ID -2, start `10203040`, seed `55667788`, version `99AABBCC`. |
| `stop-dance-zero.hex` | `S061-044E-CS-STOP-ZERO-READ; S061-044E-CS-STOP-ZERO-WRITE; S061-044E-CS-STOP-ZERO-LENGTH; S061-044E-CS-STOP-ZERO-PREFIX; S061-044E-CS-STOP-ZERO-TRAIL` | C→S `0x044E` | 1 | Native sender's literal-zero byte. |
| `stop-dance-raw-e7.hex` | `S061-044E-CS-STOP-RAW-E7-READ`; `S061-044E-CS-STOP-RAW-E7-WRITE` | C→S `0x044E` | 1 | Synthetic raw-octet preservation value `E7`, not native sender output. See required detailed [entry](native-cases.md#s061-044e-cs-stop-raw-e7-read). |
| `stop-dance-update.hex` | `S061-044F-SC-STOP-READ; S061-044F-SC-STOP-WRITE; S061-044F-SC-STOP-LENGTH; S061-044F-SC-STOP-PREFIX; S061-044F-SC-STOP-TRAIL` | S→C `0x044F` | 8 | Full GUID `0123456789ABCDEF`. |
| `dance-sync-empty.hex` | `S061-0450-CS-EMPTY-READ; S061-0450-CS-EMPTY-WRITE; S061-0450-CS-EMPTY-LENGTH; S061-0450-CS-EMPTY-TRAIL` | C→S `0x0450` | 0 | Native active sender writes opcode and no body fields. One-byte `A5` suffix is rejected; no strict prefixes exist. |
| `dance-query-request.hex` | `S061-0451-CS-QUERY-READ; S061-0451-CS-QUERY-WRITE; S061-0451-CS-QUERY-LENGTH; S061-0451-CS-QUERY-PREFIX; S061-0451-CS-QUERY-TRAIL` | C→S `0x0451` | 4 | Signed raw query key -2. |
| `dance-query-denied.hex` | `S061-0452-SC-DENIED-READ; S061-0452-SC-DENIED-WRITE; S061-0452-SC-DENIED-LENGTH; S061-0452-SC-DENIED-PREFIX; S061-0452-SC-DENIED-TRAIL` | S→C `0x0452` | 4 | High-bit marker and denied key 42. |
| `dance-query-record-zero-moves.hex` | `S061-0452-SC-RECORD-ZERO-MOVES-READ; S061-0452-SC-RECORD-ZERO-MOVES-WRITE; S061-0452-SC-RECORD-ZERO-MOVES-LENGTH; S061-0452-SC-RECORD-ZERO-MOVES-PREFIX; S061-0452-SC-RECORD-ZERO-MOVES-TRAIL` | S→C `0x0452` | 23 | ID `12345678`, packed GUID `8877665544332211`, name `D`, zero moves, version `10203040`. |
| `dance-query-response-name-127.hex` | `S061-0452-SC-RECORD-NAME-127-CONTENT-READ; S061-0452-SC-RECORD-NAME-127-CONTENT-WRITE; S061-0452-SC-RECORD-NAME-127-CONTENT-LENGTH; S061-0452-SC-RECORD-NAME-127-CONTENT-PREFIX; S061-0452-SC-RECORD-NAME-127-CONTENT-TRAIL` | S→C `0x0452` | 149 | 127 raw `A` name bytes plus NUL, zero moves. |
| `dance-query-record-one-move.hex` | `S061-0452-SC-RECORD-ONE-MOVE-READ; S061-0452-SC-RECORD-ONE-MOVE-WRITE; S061-0452-SC-RECORD-ONE-MOVE-LENGTH; S061-0452-SC-RECORD-ONE-MOVE-PREFIX; S061-0452-SC-RECORD-ONE-MOVE-TRAIL` | S→C `0x0452` | 27 | One move `i16 -16657`, chance `7D`, type `A6`; version `10203040`. |
| `dance-query-selected-zero-guid.hex` | `S061-0452-SC-SELECTED-ZERO-GUID-READ` | S→C `0x0452` | 15 | Selected zero packed-GUID octet decodes to zero; canonicalizes to separate output below. |
| `dance-query-selected-zero-guid-canonical.hex` | `S061-0452-SC-SELECTED-ZERO-GUID-CANONICAL-WRITE; S061-0452-SC-SELECTED-ZERO-GUID-CANONICAL-LENGTH` | S→C `0x0452` | 14 | Independently specified canonical zero packed GUID output. |
| `dance-query-response-name-128.hex` | `S061-0452-SC-RECORD-NAME-128-CONTENT-READ; S061-0452-SC-RECORD-NAME-128-CONTENT-WRITE; S061-0452-SC-RECORD-NAME-128-CONTENT-LENGTH; S061-0452-SC-RECORD-NAME-128-CONTENT-BOUNDARY; S061-0452-SC-RECORD-NAME-128-CONTENT-PREFIX; S061-0452-SC-RECORD-NAME-128-CONTENT-TRAIL` | S→C `0x0452` | 150 | Native full-buffer case: 128 raw `A` bytes followed by NUL, zero moves; accepted. |
| `dance-invalidate.hex` | `S061-0453-SC-INVALIDATE-READ; S061-0453-SC-INVALIDATE-WRITE; S061-0453-SC-INVALIDATE-LENGTH; S061-0453-SC-INVALIDATE-PREFIX; S061-0453-SC-INVALIDATE-TRAIL` | S→C `0x0453` | 4 | Raw ID `89ABCDEF`. |
| `learned-dance-moves-zero.hex` | `S061-0455-SC-LEARNED-ZERO-READ; S061-0455-SC-LEARNED-ZERO-WRITE; S061-0455-SC-LEARNED-ZERO-LENGTH; S061-0455-SC-LEARNED-ZERO-PREFIX; S061-0455-SC-LEARNED-ZERO-TRAIL` | S→C `0x0455` | 8 | AzerothCore's two zero u32 writes, corroborating one raw u64 word. |
| `learned-dance-moves-raw.hex` | `S061-0455-SC-LEARNED-RAW-READ; S061-0455-SC-LEARNED-RAW-WRITE; S061-0455-SC-LEARNED-RAW-LENGTH; S061-0455-SC-LEARNED-RAW-PREFIX; S061-0455-SC-LEARNED-RAW-TRAIL` | S→C `0x0455` | 8 | Raw u64 mask `FEDCBA9876543210`. |

## Derived malformed and exhaustive cases

These cases derive from loaded accepted fixture files; no inline expected packet
bytes are used.

| Stable case ID | Mutation | Expected result |
| --- | --- | --- |
| `S061-02F6-SC-GAME-TYPE-UNSUPPORTED-UNKNOWN` | Replace setup selector at offset 8 with every u8 except 1. | `UnsupportedLayout { selector: "game_type", value }` retains raw byte. |
| `S061-02F6-SC-STATE-ALL-OCTETS-BOUNDARY` | Replace state at offset 9 with every u8; append tail only for state 2. | Only state 2 has length 91; all others length 90. |
| `S061-044A-SC-DANCE-NONUTF8-MISSING-NUL-READ` | Remove name NUL at offset 9. | `Primitive(Read(MissingTerminator { offset: 8 }))`. |
| `S061-044A-SC-DANCE-NAME-128-CONTENT-BOUNDARY` | Replace one-byte name with 128 `A` bytes plus NUL, preserve suffix. | Successful raw name; exact length 141; no NotifyDance cap. |
| `S061-0452-SC-RECORD-NAME-127-MISSING-NUL-READ` | Remove name NUL and overwrite count/version suffix with nonzero `FF`. | `Primitive(Read(MissingTerminator { offset: 13 }))`. |
| `S061-0452-SC-RECORD-COUNT-ONE-MISSING-MOVE-BOUNDARY` | Change zero-move count to 1 without adding move. | `Read(Truncated)` before allocation/iteration. |
| `S061-0452-SC-RECORD-COUNT-U32-MAX-BOUNDARY` | Set count to `u32::MAX`. | `Read(Truncated)` on x86_64; checked overflow is also accepted on narrower targets. |
| `S061-0452-SC-RECORD-ONE-MOVE-MISSING-VERSION-PREFIX` | Truncate one-move fixture by four version bytes. | `Read(Truncated)`. |

Fuzz targets and smoke infrastructure are absent; arbitrary-input proptests are
not fuzz assurance. Native captures, native execution, and hosted CI are not
claimed.
