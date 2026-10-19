# SPEC-036 loot fixtures

Twenty-five hand-authored, independent synthetic payload-body literals for
unmodified WoW 3.3.5a build 12340. No frame headers, captures, codec-generated
bytes, or upstream-encoder output. Native-first contracts and pinned source
comparisons are in [`native-review.md`](native-review.md); public codec tests
are in [`tests/spec_036.rs`](../../spec_036.rs).

| Fixture ID | File | Bytes | Message/direction | Intent |
| --- | --- | ---: | --- | --- |
| `S036-0108-CS-AUTOSTORE-ITEM-RAW-SLOT` | `autostore-loot-item-raw-slot.hex` | 1 | `CMSG_AUTOSTORE_LOOT_ITEM`, C→S, `0108` | Raw slot octet. |
| `S036-0109-CS-STORE-IN-SLOT-3B` | `store-loot-in-slot-three-octets.hex` | 3 | `CMSG_STORE_LOOT_IN_SLOT`, C→S, `0109` | Three native-written octets retained without invented semantics. |
| `S036-015D-CS-LOOT-FULL-GUID` | `loot-request-full-guid.hex` | 8 | `CMSG_LOOT`, C→S, `015D` | Full GUID, little-endian. |
| `S036-015E-CS-LOOT-MONEY-EMPTY` | `loot-money-empty.hex` | 0 | `CMSG_LOOT_MONEY`, C→S, `015E` | Exact empty body. |
| `S036-015F-CS-LOOT-RELEASE-GUID` | `loot-release-request-full-guid.hex` | 8 | `CMSG_LOOT_RELEASE`, C→S, `015F` | Full GUID, little-endian. |
| `LOOT-ERROR-DIDNT-KILL-10B` | `loot-error-didnt-kill-10b.hex` | 10 | `SMSG_LOOT_RESPONSE`, S→C, `0160` | Error-only `guid + method 0 + error`; no success tail. |
| `S036-0160-SC-LOOT-EMPTY-SUCCESS` | `loot-empty-success.hex` | 14 | `SMSG_LOOT_RESPONSE`, S→C, `0160` | Nonzero raw method, gold, zero item count. |
| `S036-0160-SC-LOOT-TWO-RAW-ITEMS` | `loot-two-items-raw-fields.hex` | 58 | `SMSG_LOOT_RESPONSE`, S→C, `0160` | Two unequal 22-byte records; unknown method/type and high-bit random values preserved. |
| `S036-0161-SC-LOOT-RELEASE-RAW-STATUS` | `loot-release-response-raw-result.hex` | 9 | `SMSG_LOOT_RELEASE_RESPONSE`, S→C, `0161` | Full GUID plus noncanonical raw status. |
| `S036-0162-SC-LOOT-REMOVED-RAW-SLOT` | `loot-removed-raw-slot.hex` | 1 | `SMSG_LOOT_REMOVED`, S→C, `0162` | Raw slot octet. |
| `S036-0163-SC-LOOT-MONEY-NOTIFY-RAW-BYTE` | `loot-money-notify-raw-byte.hex` | 5 | `SMSG_LOOT_MONEY_NOTIFY`, S→C, `0163` | u32 amount and noncanonical raw flag byte. |
| `S036-0164-SC-LOOT-ITEM-NOTIFY-RAW-CSTRING` | `loot-item-notify-raw-cstring.hex` | 18 | `SMSG_LOOT_ITEM_NOTIFY`, S→C, `0164` | Full GUID, raw octets/word, non-UTF-8 NUL-terminated text. |
| `S036-0165-SC-LOOT-CLEAR-MONEY-EMPTY` | `clear-money-empty.hex` | 0 | `SMSG_LOOT_CLEAR_MONEY`, S→C, `0165` | Exact empty body. |
| `S036-01FB-CS-RANDOM-ROLL-BOUNDS` | `random-roll-client-raw-bounds.hex` | 8 | `MSG_RANDOM_ROLL`, C→S, `01FB` | Two raw u32 bounds. |
| `S036-01FB-SC-RANDOM-ROLL-FULL-GUID` | `random-roll-server-full-guid.hex` | 20 | `MSG_RANDOM_ROLL`, S→C, `01FB` | Three distinct u32 words then full roller GUID. |
| `S036-029E-SC-LOOT-ALL-PASSED-RAW` | `loot-all-passed-raw-fields.hex` | 24 | `SMSG_LOOT_ALL_PASSED`, S→C, `029E` | Distinct source/item/property/suffix words. |
| `S036-029F-SC-LOOT-ROLL-WON-RAW` | `loot-roll-won-raw-values.hex` | 34 | `SMSG_LOOT_ROLL_WON`, S→C, `029F` | Distinct source/winner GUIDs and raw result/vote. |
| `S036-02A0-CS-LOOT-ROLL-RAW-VOTE` | `loot-roll-request-raw-vote.hex` | 13 | `CMSG_LOOT_ROLL`, C→S, `02A0` | Full item GUID, u32 slot, raw vote. |
| `S036-02A1-SC-LOOT-START-ROLL-37B` | `loot-start-roll-native-37-byte.hex` | 37 | `SMSG_LOOT_START_ROLL`, S→C, `02A1` | Seven distinct u32 words plus raw flags; catches omitted wow_messages `item_count`. |
| `S036-02A2-SC-LOOT-ROLL-RAW` | `loot-roll-raw-bytes.hex` | 35 | `SMSG_LOOT_ROLL`, S→C, `02A2` | Distinct source/player GUIDs, words, and all raw result bytes. |
| `S036-02A3-CS-MASTER-GIVE-TWO-GUIDS` | `loot-master-give-two-full-guids.hex` | 17 | `CMSG_LOOT_MASTER_GIVE`, C→S, `02A3` | Two full GUIDs around raw slot octet. |
| `S036-02A4-SC-MASTER-LIST-TWO-GUIDS` | `loot-master-list-two-guid.hex` | 17 | `SMSG_LOOT_MASTER_LIST`, S→C, `02A4` | u8 count and two full GUIDs. |
| `S036-03F9-SC-LOOT-LIST-PACKED-GUIDS` | `loot-list-packed-guids.hex` | 13 | `SMSG_LOOT_LIST`, S→C, `03F9` | Full source GUID then two independently packed GUIDs. |
| `S036-0409-CS-OPT-OUT-RAW-U32` | `opt-out-raw-u32.hex` | 4 | `CMSG_OPT_OUT_OF_LOOT`, C→S, `0409` | Full raw u32, not narrowed to boolean. |
| `S036-04FD-SC-LOOT-SLOT-CHANGED-RAW-WORDS` | `loot-slot-changed-five-raw-words.hex` | 29 | `SMSG_LOOT_SLOT_CHANGED`, S→C, `04FD` | Full GUID, raw slot, five ordered u32 words. |

Tests use production public decode/encode paths. Every exact fixture checks
fields and byte equality; representative complete bodies check every strict
prefix and trailing-byte rejection. Conditional response tests cover error,
empty success, multiple items, invalid selector/body pairings and count
feasibility. Counted master-list tests cover zero, u8 maximum 255, max+1
constructor rejection, and infeasible bytes before allocation. Other tests
cover canonical packed-GUID decoding, raw unknown values, empty bodies, and
arbitrary inputs across all admitted decoders. `SMSG_DYNAMIC_DROP_ROLL_RESULT`
(`0469`) intentionally has no body fixture or codec: see its reviewed
catalog-only disposition in [`native-review.md`](native-review.md).

Native's 18-item loot-display clamp and item-notify destination buffer are
consumer behavior, not codec validity bounds. No codec maximum is imposed on
NUL-terminated item-notify text beyond input availability and required
termination. No fuzz, capture, or live-client assurance is claimed.
