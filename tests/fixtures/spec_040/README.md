# SPEC-040 quest fixtures

Synthetic independent body literals for admitted SPEC-040 quest codecs; not packet captures. Native-derived rows are identified individually. SPEC-071's bounded source-consensus exception accepts `0x018B`, `0x018D`, `0x018F`, and `0x0192` layouts despite native opcode-routing discrepancies; it does not claim native association. See [SPEC-071 quest review](../../../docs/evidence/spec-071-quest-review.md) and [SPEC-040 review](../../../docs/evidence/spec-040-review.md).
Target is unmodified WoW 3.3.5a build 12340; no frame headers or captures.
Native-first SPEC-070 review is recorded in [`docs/evidence/spec-070-native-review.md`](../../../docs/evidence/spec-070-native-review.md); the SPEC-071 quest codec review is in [`docs/evidence/spec-071-quest-review.md`](../../../docs/evidence/spec-071-quest-review.md); source pins are wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6` and AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`. Public tests are in [`tests/spec_040.rs`](../../spec_040.rs).

| Fixture ID | File | Bytes | Message/direction | Literal intent |
| --- | --- | ---: | --- | --- |
| `S040-005C-CS-QUEST-QUERY-ID` | `quest-query-request.hex` | 4 | `CMSG_QUEST_QUERY`, C→S, `0x005C` | Raw quest ID; native sender, AC reader and wow_messages agree. |
| `S040-005D-SC-QUEST-QUERY-FULL-TEMPLATE` | `quest-query-response-full-fields.hex` | 434 | `SMSG_QUEST_QUERY_RESPONSE`, S→C, `0x005D` | Quest 747 with required-item pairs 4739 × 7 and 4740 × 7; following objective texts remain aligned. Also covers all fixed arrays, nine NUL strings, high-bit words, signed-zero and NaN bits. Native and AzerothCore establish 8-byte records; pinned wow_messages' shared 12-byte record is corrected under ORACLE-040-QUEST-QUERY-ITEM-WIDTH. |
| `S040-0182-CS-QUESTGIVER-STATUS-QUERY` | `questgiver-status-query.hex` | 8 | `CMSG_QUESTGIVER_STATUS_QUERY`, C→S, `0x0182` | Full GUID; native sender, AC reader and wow_messages agree. |
| `S040-0184-CS-QUESTGIVER-HELLO` | `questgiver-hello.hex` | 8 | `CMSG_QUESTGIVER_HELLO`, C→S, `0x0184` | Full GUID; native sender paths and wow_messages agree; AC reader consumes GUID. |
| `S040-0186-CS-QUERY-QUEST-RAW-OCTET` | `questgiver-query-quest-raw-byte.hex` | 13 | `CMSG_QUESTGIVER_QUERY_QUEST`, C→S, `0x0186` | Full GUID, u32 ID and raw final octet. |
| `S040-0189-CS-ACCEPT-QUEST-RAW-WORD` | `questgiver-accept-raw-word.hex` | 16 | `CMSG_QUESTGIVER_ACCEPT_QUEST`, C→S, `0x0189` | Full GUID, u32 ID and raw unknown u32. |
| `S040-018A-CS-COMPLETE-QUEST` | `questgiver-complete-request.hex` | 12 | `CMSG_QUESTGIVER_COMPLETE_QUEST`, C→S, `0x018A` | Full GUID plus raw quest ID. |
| `S040-018B-SC-REQUEST-ITEMS-ONE-RECORD` | `questgiver-request-items-one-record.hex` | 76 | `SMSG_QUESTGIVER_REQUEST_ITEMS`, S→C, `0x018B` | Source-consensus body accepted under SPEC-071 exception; native registered callback returns unhandled, so opcode/body association remains discrepant. |
| `S040-018B-SC-REQUEST-ITEMS-ZERO-RECORDS` | `questgiver-request-items-zero-records.hex` | 58 | `SMSG_QUESTGIVER_REQUEST_ITEMS`, S→C, `0x018B` | Zero count with all four trailing words. |
| `S040-018B-SC-REQUEST-ITEMS-HIGHBIT-COUNT` | `questgiver-request-items-highbit-count.hex` | 58 | `SMSG_QUESTGIVER_REQUEST_ITEMS`, S→C, `0x018B` | High-bit count branch retained from the shared reader reconstruction; body accepted under SPEC-071 source-consensus exception, native binding remains discrepant. |
| `S040-018B-SC-REQUEST-ITEMS-COUNT-MAX-NO-RECORDS` | `questgiver-request-items-count-max-no-records.hex` | 58 | `SMSG_QUESTGIVER_REQUEST_ITEMS`, S→C, `0x018B` | Maximum signed-positive u32 count rejected as infeasible before allocation. |
| `S040-018C-CS-REQUEST-REWARD` | `questgiver-request-reward.hex` | 12 | `CMSG_QUESTGIVER_REQUEST_REWARD`, C→S, `0x018C` | Full GUID plus raw quest ID. |
| `S040-018E-CS-CHOOSE-REWARD-RAW-INDEX` | `questgiver-choose-reward-raw-index.hex` | 16 | `CMSG_QUESTGIVER_CHOOSE_REWARD`, C→S, `0x018E` | Full GUID, quest ID and raw u32 reward index. |
| `S040-0183-SC-QUESTGIVER-STATUS-U8` | `questgiver-status-raw-byte.hex` | 9 | `SMSG_QUESTGIVER_STATUS`, S→C, `0x0183` | Native/AC u8 status correction against wow_messages u32; unknown byte preserved. |
| `S040-0191-SC-QUEST-COMPLETE-NATIVE-ZERO` | `questgiver-quest-complete-zero.hex` | 8 | `SMSG_QUESTGIVER_QUEST_COMPLETE`, S→C, `0x0191` | Native registered route consumes two raw u32 words: quest ID and failure reason. |
| `S040-0191-SC-QUEST-COMPLETE-NATIVE-RAW-WORDS` | `questgiver-quest-complete-raw-words.hex` | 8 | `SMSG_QUESTGIVER_QUEST_COMPLETE`, S→C, `0x0191` | Independent nontrivial quest ID and raw failure-reason word. |
| `S040-0191-SC-QUEST-COMPLETE-NATIVE-MAX` | `questgiver-quest-complete-max.hex` | 8 | `SMSG_QUESTGIVER_QUEST_COMPLETE`, S→C, `0x0191` | Both raw u32 words at maximum. |
| `S040-0191-SC-QUEST-COMPLETE-ACORE-SIX-U32-SOURCE-WITNESS` | `questgiver-quest-complete-azerothcore-six-u32.hex` | 24 | `SMSG_QUESTGIVER_QUEST_COMPLETE`, S→C, `0x0191` | ACore/wowm six-u32 source shape rejected as trailing bytes by native-selected 8-byte codec. |
| `S040-0192-SC-QUEST-FAILED-ZERO` | `questgiver-quest-failed-zero.hex` | 8 | `SMSG_QUESTGIVER_QUEST_FAILED`, S→C, `0x0192` | Zero body under the accepted source consensus; native callback returns unhandled, so opcode/body association remains discrepant. |
| `S040-0192-SC-QUEST-FAILED-MAX` | `questgiver-quest-failed-max.hex` | 8 | `SMSG_QUESTGIVER_QUEST_FAILED`, S→C, `0x0192` | Maximum raw quest ID and reason under the accepted source consensus; native callback returns unhandled, so association remains discrepant. |
| `S040-0192-SC-QUEST-FAILED-RAW-REASON` | `questgiver-quest-failed-raw-reason.hex` | 8 | `SMSG_QUESTGIVER_QUEST_FAILED`, S→C, `0x0192` | Unknown all-ones reason retained under accepted source consensus; native opcode/body association remains discrepant. |
| `S040-0195-SC-QUESTLOG-FULL-EMPTY` | `questlog-full-empty.hex` | 0 | `SMSG_QUESTLOG_FULL`, S→C, `0x0195` | Native/wowdecomp active error handler reads no fields; AzerothCore sends an empty body; wowm agrees. |
| `S040-0197-SC-QUEST-FAILED-TIMER-ZERO` | `quest-update-failedtimer-zero.hex` | 4 | `SMSG_QUESTUPDATE_FAILEDTIMER`, S→C, `0x0197` | Zero quest ID. |
| `S040-0197-SC-QUEST-FAILED-TIMER-RAW` | `quest-update-failedtimer-raw.hex` | 4 | `SMSG_QUESTUPDATE_FAILEDTIMER`, S→C, `0x0197` | Raw nonzero quest ID. |
| `S040-0197-SC-QUEST-FAILED-TIMER-MAX` | `quest-update-failedtimer-max.hex` | 4 | `SMSG_QUESTUPDATE_FAILEDTIMER`, S→C, `0x0197` | Maximum quest ID. |
| `S040-0196-SC-QUEST-UPDATE-FAILED-ZERO` | `quest-update-failed-zero.hex` | 4 | `SMSG_QUESTUPDATE_FAILED`, S→C, `0x0196` | Zero quest ID. |
| `S040-0196-SC-QUEST-UPDATE-FAILED-RAW` | `quest-update-failed-raw.hex` | 4 | `SMSG_QUESTUPDATE_FAILED`, S→C, `0x0196` | Raw nonzero quest ID. |
| `S040-0196-SC-QUEST-UPDATE-FAILED-MAX` | `quest-update-failed-max.hex` | 4 | `SMSG_QUESTUPDATE_FAILED`, S→C, `0x0196` | Maximum quest ID. |
| `S040-018F-SC-QUEST-INVALID-ZERO` | `questgiver-invalid-zero.hex` | 4 | `SMSG_QUESTGIVER_QUEST_INVALID`, S→C, `0x018F` | Zero raw reason under accepted source consensus; native opcode/body association remains discrepant. |
| `S040-018F-SC-QUEST-INVALID-RAW` | `questgiver-invalid-raw.hex` | 4 | `SMSG_QUESTGIVER_QUEST_INVALID`, S→C, `0x018F` | Unlisted raw reason preserved under accepted source consensus; native opcode/body association remains discrepant. |
| `S040-018F-SC-QUEST-INVALID-MAX` | `questgiver-invalid-max.hex` | 4 | `SMSG_QUESTGIVER_QUEST_INVALID`, S→C, `0x018F` | Maximum raw reason under accepted source consensus; native opcode/body association remains discrepant. |
| `S040-01E3-CS-QUEST-POI-QUERY-EMPTY` | `quest-poi-query-empty.hex` | 4 | `CMSG_QUEST_POI_QUERY`, C→S, `0x01E3` | Zero u32 count. |
| `S040-01E3-CS-QUEST-POI-QUERY-DUPLICATES` | `quest-poi-query-duplicates.hex` | 16 | `CMSG_QUEST_POI_QUERY`, C→S, `0x01E3` | Three raw quest IDs; duplicate preserved. |
| `S040-01E3-CS-QUEST-POI-QUERY-COUNT-MAX-NO-IDS` | `quest-poi-query-count-max-no-ids.hex` | 4 | `CMSG_QUEST_POI_QUERY`, C→S, `0x01E3` | Maximum declared count rejected as infeasible before allocation. |
| `S040-0417-CS-QUESTGIVER-STATUS-MULTIPLE-QUERY-EMPTY` | `questgiver-status-multiple-query-empty.hex` | 0 | `CMSG_QUESTGIVER_STATUS_MULTIPLE_QUERY`, C→S, `0x0417` | Native opcode-only senders, ACore reader, and wowm establish empty body. |
| `S040-0418-SC-QUESTGIVER-STATUS-MULTIPLE-EMPTY` | `questgiver-status-multiple-empty.hex` | 4 | `SMSG_QUESTGIVER_STATUS_MULTIPLE`, S→C, `0x0418` | Zero u32 report count. |
| `S040-0418-SC-QUESTGIVER-STATUS-MULTIPLE-SINGLE-RAW` | `questgiver-status-multiple-single-raw.hex` | 13 | `SMSG_QUESTGIVER_STATUS_MULTIPLE`, S→C, `0x0418` | Full nontrivial GUID and raw status octet. |
| `S040-0418-SC-QUESTGIVER-STATUS-MULTIPLE-RECORDS` | `questgiver-status-multiple-records.hex` | 22 | `SMSG_QUESTGIVER_STATUS_MULTIPLE`, S→C, `0x0418` | Zero/max GUID and status values. |
| `S040-0418-SC-QUESTGIVER-STATUS-MULTIPLE-COUNT-MAX-NO-RECORDS` | `questgiver-status-multiple-count-max-no-records.hex` | 4 | `SMSG_QUESTGIVER_STATUS_MULTIPLE`, S→C, `0x0418` | Maximum count rejected before allocation. |
| `S040-0500-CS-QUERY-QUESTS-COMPLETED-EMPTY` | `query-quests-completed-empty.hex` | 0 | `CMSG_QUERY_QUESTS_COMPLETED`, C→S, `0x0500` | Empty request. |
| `S040-0501-SC-QUERY-QUESTS-COMPLETED-EMPTY` | `query-quests-completed-response-empty.hex` | 4 | `SMSG_QUERY_QUESTS_COMPLETED_RESPONSE`, S→C, `0x0501` | Zero u32 count. |
| `S040-0501-SC-QUERY-QUESTS-COMPLETED-IDS` | `query-quests-completed-response-ids.hex` | 16 | `SMSG_QUERY_QUESTS_COMPLETED_RESPONSE`, S→C, `0x0501` | Counted raw ID array preserves maximum/unknown values. |
| `S040-0501-SC-QUERY-QUESTS-COMPLETED-COUNT-MAX-NO-IDS` | `query-quests-completed-response-count-max-no-ids.hex` | 4 | `SMSG_QUERY_QUESTS_COMPLETED_RESPONSE`, S→C, `0x0501` | Maximum count rejected as infeasible before allocation. |
| `S040-01E4-SC-QUEST-POI-RESPONSE-EMPTY` | `quest-poi-response-empty.hex` | 4 | `SMSG_QUEST_POI_QUERY_RESPONSE`, S→C, `0x01E4` | Zero quest count. |
| `S040-01E4-SC-QUEST-POI-RESPONSE-EMPTY-LIST` | `quest-poi-response-empty-list.hex` | 12 | `SMSG_QUEST_POI_QUERY_RESPONSE`, S→C, `0x01E4` | One quest record with zero POIs. |
| `S040-01E4-SC-QUEST-POI-RESPONSE-SINGLE-TWO-POINTS` | `quest-poi-response-single-two-points.hex` | 60 | `SMSG_QUEST_POI_QUERY_RESPONSE`, S→C, `0x01E4` | One POI with two raw coordinate pairs and nontrivial field words. |
| `S040-01E4-SC-QUEST-POI-RESPONSE-MIXED-NESTING` | `quest-poi-response-mixed-nesting.hex` | 92 | `SMSG_QUEST_POI_QUERY_RESPONSE`, S→C, `0x01E4` | Two quests; empty and populated nested POI/point lists. |
| `S040-01E4-SC-QUEST-POI-RESPONSE-QUEST-COUNT-MAX-NO-LISTS` | `quest-poi-response-quest-count-max-no-lists.hex` | 4 | `SMSG_QUEST_POI_QUERY_RESPONSE`, S→C, `0x01E4` | Maximum outer count rejected before allocation. |
| `S040-01E4-SC-QUEST-POI-RESPONSE-POI-COUNT-MAX-NO-RECORDS` | `quest-poi-response-poi-count-max-no-records.hex` | 12 | `SMSG_QUEST_POI_QUERY_RESPONSE`, S→C, `0x01E4` | Maximum POI count rejected before allocation. |
| `S040-01E4-SC-QUEST-POI-RESPONSE-POINT-COUNT-MAX-NO-POINTS` | `quest-poi-response-point-count-max-no-points.hex` | 44 | `SMSG_QUEST_POI_QUERY_RESPONSE`, S→C, `0x01E4` | Maximum point count rejected before allocation. |
| `S040-021E-SC-QUEST-FORCE-REMOVE-ZERO` | `quest-force-remove-zero.hex` | 4 | `SMSG_QUEST_FORCE_REMOVE`, S→C, `0x021E` | Zero raw quest ID. |
| `S040-021E-SC-QUEST-FORCE-REMOVE-RAW` | `quest-force-remove-raw.hex` | 4 | `SMSG_QUEST_FORCE_REMOVE`, S→C, `0x021E` | Raw nonzero quest ID. |
| `S040-021E-SC-QUEST-FORCE-REMOVE-MAX` | `quest-force-remove-max.hex` | 4 | `SMSG_QUEST_FORCE_REMOVE`, S→C, `0x021E` | Maximum raw quest ID. |
| `S040-0198-SC-QUEST-UPDATE-COMPLETE` | `quest-update-complete.hex` | 4 | `SMSG_QUESTUPDATE_COMPLETE`, S→C, `0x0198` | Raw quest ID only. |
| `S040-0199-SC-QUEST-UPDATE-ADD-KILL` | `quest-update-add-kill.hex` | 24 | `SMSG_QUESTUPDATE_ADD_KILL`, S→C, `0x0199` | Four u32 fields plus full objective GUID. |
| `S040-0185-SC-QUEST-LIST-EMPTY` | `questgiver-list-empty.hex` | 28 | `SMSG_QUESTGIVER_QUEST_LIST`, S→C, `0x0185` | Zero-entry list; native and AzerothCore field order. |
| `S040-0185-SC-QUEST-LIST-TWO-ENTRIES` | `questgiver-list-two-entries.hex` | 64 | `SMSG_QUESTGIVER_QUEST_LIST`, S→C, `0x0185` | Two unequal entries, raw repeatable octet, non-UTF8 title bytes; no 32-item wire cap. |
| `S040-0185-SC-QUEST-LIST-255-EMPTY-ENTRIES` | `questgiver-list-count-255-empty-entries.hex` | 4608 | `SMSG_QUESTGIVER_QUEST_LIST`, S→C, `0x0185` | Maximum u8 count, 255 feasible minimum-width empty-title records; synthetic boundary fixture, not normal application output. |
| `S040-0188-SC-QUEST-DETAILS-EMPTY` | `questgiver-details-empty.hex` | 145 | `SMSG_QUESTGIVER_QUEST_DETAILS`, S→C, `0x0188` | Empty counted lists; fixed arrays and all required terminators. |
| `S040-0188-SC-QUEST-DETAILS-ALL-FIELDS` | `questgiver-details-all-fields.hex` | 206 | `SMSG_QUESTGIVER_QUEST_DETAILS`, S→C, `0x0188` | Two GUIDs, non-UTF8 strings, all record groups, non-finite float bits, and raw finished byte. |
| `S040-018D-SC-QUEST-OFFER-EMPTY` | `questgiver-offer-empty.hex` | 139 | `SMSG_QUESTGIVER_OFFER_REWARD`, S→C, `0x018D` | Empty counted lists, zero words and empty strings. |
| `S040-018D-SC-QUEST-OFFER-ALL-FIELDS` | `questgiver-offer-all-fields.hex` | 202 | `SMSG_QUESTGIVER_OFFER_REWARD`, S→C, `0x018D` | Two emotes, choice/item records, raw reward tail and float bits; wowdecomp and AzerothCore agree on layout; accepted under SPEC-071 exception despite native binding discrepancy. |

| `S040-019B-CS-QUEST-CONFIRM-ACCEPT` | `quest-confirm-accept-request.hex` | 4 | `CMSG_QUEST_CONFIRM_ACCEPT`, C→S, `0x019B` | Pending quest ID, exact u32. |
| `S040-019C-SC-QUEST-CONFIRM-ACCEPT` | `quest-confirm-accept-response.hex` | 15 | `SMSG_QUEST_CONFIRM_ACCEPT`, S→C, `0x019C` | Quest ID, non-UTF8 NUL title, full player GUID; native 1024-byte buffer boundary tested separately. |
| `S040-019D-CS-PUSH-QUEST-TO-PARTY` | `quest-push-to-party-request.hex` | 4 | `CMSG_PUSHQUESTTOPARTY`, C→S, `0x019D` | Raw quest ID, exact u32. |
| `S040-0276-CS-QUEST-PUSH-RESULT` | `quest-push-result-client-to-server.hex` | 13 | `MSG_QUEST_PUSH_RESULT`, C→S, `0x0276` | Full GUID, quest ID, unknown result octet. |
| `S040-0276-SC-QUEST-PUSH-RESULT` | `quest-push-result-server-to-client.hex` | 9 | `MSG_QUEST_PUSH_RESULT`, S→C, `0x0276` | Full GUID, raw result octet; no client-only quest ID. |

All files are literal body bytes, independently specified rather than codec
output. The 255-entry fixture is the maximum count boundary with minimum-width
records. Fixed-body tests compare constructed write values and check every strict
prefix/trailing byte. The quest-template test covers every fixed array, raw
float bits, arbitrary byte strings, the quest-747 item/text alignment regression,
all prefix boundaries and missing final NUL. Quest-confirm title boundary test
covers 1023-byte content acceptance and 1024-byte rejection against native's
1024-byte buffer including NUL. Arbitrary-input testing is not fuzz assurance.
Rows lacking an admitted native body contract have no accepted body fixture; eight rows have final reviewed catalog-only dispositions, plus pre-existing `0x0489`. All 41 SPEC-040 opcode slots now have final dispositions. See the completed [evidence dossier](../../../docs/evidence/spec-040-review.md).
