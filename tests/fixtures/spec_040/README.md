# SPEC-040 quest fixtures

Synthetic independent body literals for SPEC-070's provisional SPEC-040 subset.
Target is unmodified WoW 3.3.5a build 12340; no frame headers or captures.
Native-first review is recorded in [`docs/evidence/spec-070-native-review.md`](../../../docs/evidence/spec-070-native-review.md); source pins are wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6` and AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`. Public tests are in [`tests/spec_040.rs`](../../spec_040.rs).

| Fixture ID | File | Bytes | Message/direction | Literal intent |
| --- | --- | ---: | --- | --- |
| `S040-005C-CS-QUEST-QUERY-ID` | `quest-query-request.hex` | 4 | `CMSG_QUEST_QUERY`, C→S, `0x005C` | Raw quest ID; native sender, AC reader and wow_messages agree. |
| `S040-005D-SC-QUEST-QUERY-FULL-TEMPLATE` | `quest-query-response-full-fields.hex` | 447 | `SMSG_QUEST_QUERY_RESPONSE`, S→C, `0x005D` | All fixed arrays, nine NUL strings, unequal records, high-bit raw words, signed-zero and NaN float bits. Native `ReceiveQuest`/`QuestCache__Unpack`, AC `PlayerMenu::SendQuestQueryResponse`, and wow_messages declaration reviewed. |
| `S040-0182-CS-QUESTGIVER-STATUS-QUERY` | `questgiver-status-query.hex` | 8 | `CMSG_QUESTGIVER_STATUS_QUERY`, C→S, `0x0182` | Full GUID; native sender, AC reader and wow_messages agree. |
| `S040-0184-CS-QUESTGIVER-HELLO` | `questgiver-hello.hex` | 8 | `CMSG_QUESTGIVER_HELLO`, C→S, `0x0184` | Full GUID; native sender paths and wow_messages agree; AC reader consumes GUID. |
| `S040-0186-CS-QUERY-QUEST-RAW-OCTET` | `questgiver-query-quest-raw-byte.hex` | 13 | `CMSG_QUESTGIVER_QUERY_QUEST`, C→S, `0x0186` | Full GUID, u32 ID and raw final octet. |
| `S040-0189-CS-ACCEPT-QUEST-RAW-WORD` | `questgiver-accept-raw-word.hex` | 16 | `CMSG_QUESTGIVER_ACCEPT_QUEST`, C→S, `0x0189` | Full GUID, u32 ID and raw unknown u32. |
| `S040-018A-CS-COMPLETE-QUEST` | `questgiver-complete-request.hex` | 12 | `CMSG_QUESTGIVER_COMPLETE_QUEST`, C→S, `0x018A` | Full GUID plus raw quest ID. |
| `S040-018C-CS-REQUEST-REWARD` | `questgiver-request-reward.hex` | 12 | `CMSG_QUESTGIVER_REQUEST_REWARD`, C→S, `0x018C` | Full GUID plus raw quest ID. |
| `S040-018E-CS-CHOOSE-REWARD-RAW-INDEX` | `questgiver-choose-reward-raw-index.hex` | 16 | `CMSG_QUESTGIVER_CHOOSE_REWARD`, C→S, `0x018E` | Full GUID, quest ID and raw u32 reward index. |
| `S040-0183-SC-QUESTGIVER-STATUS-U8` | `questgiver-status-raw-byte.hex` | 9 | `SMSG_QUESTGIVER_STATUS`, S→C, `0x0183` | Native/AC u8 status correction against wow_messages u32; unknown byte preserved. |
| `S040-0191-SC-QUEST-COMPLETE-REWARDS` | `questgiver-quest-complete-rewards.hex` | 24 | `SMSG_QUESTGIVER_QUEST_COMPLETE`, S→C, `0x0191` | Six u32 reward fields; native and AC writer agree. |
| `S040-0198-SC-QUEST-UPDATE-COMPLETE` | `quest-update-complete.hex` | 4 | `SMSG_QUESTUPDATE_COMPLETE`, S→C, `0x0198` | Raw quest ID only. |
| `S040-0199-SC-QUEST-UPDATE-ADD-KILL` | `quest-update-add-kill.hex` | 24 | `SMSG_QUESTUPDATE_ADD_KILL`, S→C, `0x0199` | Four u32 fields plus full objective GUID. |
| `S040-0185-SC-QUEST-LIST-EMPTY` | `questgiver-list-empty.hex` | 28 | `SMSG_QUESTGIVER_QUEST_LIST`, S→C, `0x0185` | Zero-entry list; native and AzerothCore field order. |
| `S040-0185-SC-QUEST-LIST-TWO-ENTRIES` | `questgiver-list-two-entries.hex` | 64 | `SMSG_QUESTGIVER_QUEST_LIST`, S→C, `0x0185` | Two unequal entries, raw repeatable octet, non-UTF8 title bytes; no 32-item wire cap. |
| `S040-0185-SC-QUEST-LIST-255-EMPTY-ENTRIES` | `questgiver-list-count-255-empty-entries.hex` | 4608 | `SMSG_QUESTGIVER_QUEST_LIST`, S→C, `0x0185` | Maximum u8 count, 255 feasible minimum-width empty-title records; synthetic boundary fixture, not normal application output. |
| `S040-0188-SC-QUEST-DETAILS-EMPTY` | `questgiver-details-empty.hex` | 145 | `SMSG_QUESTGIVER_QUEST_DETAILS`, S→C, `0x0188` | Empty counted lists; fixed arrays and all required terminators. |
| `S040-0188-SC-QUEST-DETAILS-ALL-FIELDS` | `questgiver-details-all-fields.hex` | 206 | `SMSG_QUESTGIVER_QUEST_DETAILS`, S→C, `0x0188` | Two GUIDs, non-UTF8 strings, all record groups, non-finite float bits, and raw finished byte. |
| `S040-018D-SC-QUEST-OFFER-EMPTY` | `questgiver-offer-empty.hex` | 139 | `SMSG_QUESTGIVER_OFFER_REWARD`, S→C, `0x018D` | Empty counted lists, zero words and empty strings. |
| `S040-018D-SC-QUEST-OFFER-ALL-FIELDS` | `questgiver-offer-all-fields.hex` | 202 | `SMSG_QUESTGIVER_OFFER_REWARD`, S→C, `0x018D` | Two emotes, choice/item records, raw reward tail and float bits; order corroborated by AzerothCore writer. |

All files are literal body bytes, independently specified rather than codec
output. The 255-entry fixture is the maximum count boundary with minimum-width
records. Fixed-body tests compare constructed write values and check every strict
prefix/trailing byte. The quest-template test covers every fixed array, raw
float bits, arbitrary byte strings, all prefix boundaries and missing final NUL;
arbitrary-input testing is not fuzz assurance. Template response, request/result
records and status width are provisional rows only; full SPEC-040 remains
incomplete.
