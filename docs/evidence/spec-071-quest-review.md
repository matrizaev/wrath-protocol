# SPEC-071 quest response evidence

Pins: native build-12340 SHA-256
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`,
AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`, and wow_messages
`c649e09477528a36472f8c05baff60c0fc7db4d6`.

## `SMSG_QUESTGIVER_STATUS_MULTIPLE` (`0x0418`, S→C)

- Cached native function `CGPlayer_C__OnQuestGiverStatusMultiple`
  (`0x006D1230..0x006D12B7`) reads u32 count, then loops reading eight bytes
  through helper `0x0047B400` and one byte through `0x0047B340` per entry.
  `OnQuestGiverEvent` (`0x006D7F10..0x006D7FED`) calls this function, but its
  cached opcode-to-leaf table interpretation remains unresolved; do not claim
  exact `0x0418` branch association. The static function does not establish EOF
  policy.
- AzerothCore `Player::SendQuestGiverStatusMultiple` in
  `Entities/Player/Player.cpp:7887+` writes u32 count then each full GUID and
  `uint8` status, finally patches count. No application count cap is part of
  body layout.
- Pinned wowm `world/quest/smsg_questgiver_status_multiple.wowm:1–18` declares
  count u32 plus records of full GUID and `QuestGiverStatus` u8. The generated
  Wrath codec agrees on record fields.
- Contract selected from ACore and wowm: count u32 followed by nine-byte
  full-GUID/raw-u8 records. Decoder checks count feasibility before allocation
  and preserves unknown status octets. Fixtures
  `S040-0418-SC-QUESTGIVER-STATUS-MULTIPLE-EMPTY/SINGLE-RAW/RECORDS` and
  `S040-0418-SC-QUESTGIVER-STATUS-MULTIPLE-COUNT-MAX-NO-RECORDS`, plus tests
  `questgiver_status_multiple_matches_counted_guid_octet_records` and
  `questgiver_status_multiple_checks_count_feasibility_before_allocation`,
  cover exact layouts, raw values, strict prefixes, trailing data, and
  feasibility. Native opcode-leaf/EOF attribution remains provisional.

## `CMSG_QUERY_QUESTS_COMPLETED` (`0x0500`, C→S)

- Native request sender path was not identified; no opcode literal is treated as
  packet construction proof.
- AzerothCore `WorldSession::HandleQueryQuestsCompleted` in
  `Handlers/QuestHandler.cpp:625–640` ignores packet bytes and responds with
  completed-quest IDs.
- Pinned wowm `world/quest/cmsg_query_quests_completed.wowm:1–3` declares
  empty body for build 3.3.5. No source test fixture.
- Contract selected provisionally from ACore and wowm: empty request body.
  Fixture `S040-0500-CS-QUERY-QUESTS-COMPLETED-EMPTY` and test
  `completed_quests_query_matches_empty_body_fixture` cover exact empty bytes
  and reject trailing data. Native sender/EOF remain unproven.

## `SMSG_QUERY_QUESTS_COMPLETED_RESPONSE` (`0x0501`, S→C)

- Native handler registration excerpt maps opcode `0x0501` at call site
  `0x005B6E69` to handler `0x005B5190`. That handler reads u32 count at
  `0x005B5197` via checked u32 reader `0x0047B3C0`, then loops `count` times
  reading one u32 ID per iteration at `0x005B5256`. Cached full disassembly:
  `.upstream/native-12340/client-12340.text.disassembly.txt` (addresses above).
  Static function has no observed explicit trailing/EOF check; it does not prove
  transport boundary policy.
- AzerothCore `WorldSession::HandleQueryQuestsCompleted`,
  `Handlers/QuestHandler.cpp:625–640`, writes u32 count and then raw u32 quest
  IDs.
- Pinned wowm `world/quest/smsg_query_quests_completed_response.wowm:1–5`
  declares u32 count plus counted u32 ID array for build 3.3.5. Generated
  Wrath codec agrees on fields; its allocation order/caps are not adopted.
- Contract: count u32 plus raw quest IDs. Decoder checks count-by-four
  feasibility before allocation. Fixtures
  `S040-0501-SC-QUERY-QUESTS-COMPLETED-EMPTY/IDS` and
  `S040-0501-SC-QUERY-QUESTS-COMPLETED-COUNT-MAX-NO-IDS`; tests
  `completed_quests_response_preserves_counted_raw_ids` and
  `completed_quests_response_checks_count_before_allocation`, cover exact
  bytes, strict prefixes, trailing data, and count feasibility.

## `CMSG_QUESTGIVER_STATUS_MULTIPLE_QUERY` (`0x0417`, C→S)

- Native sender path was not identified. Native receiver evidence for paired
  `SMSG_QUESTGIVER_STATUS_MULTIPLE` does not prove request construction.
- AzerothCore `WorldSession::HandleQuestgiverStatusMultipleQuery`,
  `Handlers/QuestHandler.cpp:620–623`, receives an unused packet argument and
  reads no body fields.
- Pinned wowm `world/quest/cmsg_questgiver_status_multiple_query.wowm:5–7`
  declares empty body for build 3.3.5. No source test fixture.
- Contract selected provisionally from ACore and wowm: empty body. Fixture
  `S040-0417-CS-QUESTGIVER-STATUS-MULTIPLE-QUERY-EMPTY` and test
  `questgiver_status_multiple_query_matches_empty_fixture` cover exact empty
  bytes and reject trailing data. Native sender/EOF remain unproven.

## `CMSG_QUESTGIVER_QUEST_AUTOLAUNCH` (`0x0187`, C→S)

- Native sender path was not identified; no opcode literal is treated as packet
  construction evidence.
- AzerothCore packet `QuestGiverQuestAutoLaunch::Read` in
  `Server/Packets/QuestPackets.h:164–168` reads no fields.
- Pinned wowm `world/quest/cmsg_questgiver_quest_autolaunch.wowm:3` declares
  empty body; generated shared codec requires size zero. No source test fixture.
- Contract selected provisionally from ACore and wowm: empty body. Fixture
  `S040-0187-CS-QUESTGIVER-AUTOLAUNCH-EMPTY` and test
  `questgiver_autolaunch_matches_empty_body_fixture` cover exact empty bytes
  and reject trailing data. Native sender/EOF remain unproven.

## `CMSG_QUESTGIVER_CANCEL` (`0x0190`, C→S)

- Native client sender path was not identified. Literal hits in cached crossref
  indexes are not accepted as send evidence.
- AzerothCore `WorldSession::HandleQuestgiverCancel`,
  `Handlers/QuestHandler.cpp:381–384`, receives an unused packet argument and
  consumes no fields.
- Pinned wowm `world/quest/cmsg_questgiver_cancel.wowm:3` declares empty body;
  generated shared codec requires size zero. No wowm test fixture.
- Contract selected provisionally from ACore and wowm: empty body. Fixture
  `S040-0190-CS-QUESTGIVER-CANCEL-EMPTY` and test
  `questgiver_cancel_matches_empty_body_fixture` cover exact empty bytes and
  reject trailing data. Native sender applicability/EOF remain unproven.

## `SMSG_QUESTLOG_FULL` (`0x0195`, S→C)

- Native `OnQuestGiverEvent` common dispatcher is cached, but its opcode-to-leaf
  association is unresolved. Do not claim a native empty-body handler mapping.
- AzerothCore `WorldPackets::Quest::QuestLogFull` constructs packet with
  reserve size zero and `Write` returns packet without fields
  (`Server/Packets/QuestPackets.h:29–35`).
- Pinned wowm `world/quest/smsg_questlog_full.wowm:3` declares empty body;
  generated Wrath codec requires size zero. No source test fixture.
- Contract selected provisionally from ACore and wowm: empty body. Fixture
  `S040-0195-SC-QUESTLOG-FULL-EMPTY` and test
  `questlog_full_matches_empty_body_fixture` cover exact empty bytes and reject
  trailing data. Native branch/EOF remain unproven.

## `CMSG_QUESTLOG_SWAP_QUEST` (`0x0193`, C→S)

- Native sender path was not established. Cached opcode-literal hits were
  unrelated to packet construction; do not claim client-send or captured-packet
  evidence.
- AzerothCore `WorldPackets::Quest::QuestLogSwapQuest::Read`,
  `Server/Packets/QuestPackets.cpp:107–111`, reads `Slot1` then `Slot2`, both
  u8. Range/quest-log policy in the handler is not codec validation.
- Pinned wowm `world/quest/cmsg_questlog_swap_quest.wowm:3–7` and generated
  shared codec agree on two u8 fields and exact two-byte body. No source test
  fixture.
- Contract selected provisionally from ACore and wowm: preserve both bytes
  raw. Fixtures `S040-0193-CS-QUESTLOG-SWAP-ZERO/RAW/MAX` and public test
  `questlog_swap_preserves_both_raw_slot_bytes` cover exact bytes, zero/max,
  every strict prefix, and trailing data. Native sender applicability remains
  unproven.

## `SMSG_QUEST_FORCE_REMOVE` (`0x021E`, S→C)

- Native registration at `0x006E8E97` selects `OnQuestForceRemoved`
  (`0x006D8370..0x006D8406`). Its opcode branch compares `0x021E` at
  `0x006D8376`, then reads one u32 quest ID through helper `0x0047B3C0` at
  `0x006D83A9`; subsequent work uses that value and performs no additional
  message-data reads. Cached handler excerpt:
  `.upstream/native-12340/message-handler-excerpts/0x006D8370_OnQuestForceRemoved.asm`.
  This static path does not establish packet EOF policy.
- AzerothCore `Opcodes.h:572` comments `uint32 questid`; opcode is
  `STATUS_NEVER`, and no matching sender/writer was found in searched game
  sources. This is catalog evidence, not an ACore body implementation.
- Pinned wowm `world/quest/smsg_quest_force_remove.wowm:1–5` declares one u32
  quest ID; generated Wrath codec writes/reads exactly four bytes.
- Contract selected from native and wowm: one raw little-endian u32, with no
  quest-catalog validation. Fixtures `S040-021E-SC-QUEST-FORCE-REMOVE-ZERO/RAW/MAX`
  and test `quest_force_remove_preserves_raw_u32_and_exact_four_byte_body` cover
  exact bytes and all strict prefixes/trailing data. Native EOF remains
  unproven.

## `SMSG_QUEST_POI_QUERY_RESPONSE` (`0x01E4`, S→C)

- Native registered handler `OnQuestPOIResponse`
  (`0x006CBCB0..0x006CBCE1`, call site `0x006E8E64`) calls parser
  `0x005E7370`. Cached instructions directly show: u32 outer quest count at
  `0x005E7389`; per quest, quest ID and POI count at `0x005E73A3`/`0x005E73AF`;
  eight u32 POI words including point count at `0x005E7463..0x005E74B3`; then
  point-count pairs of u32 coordinates at `0x005E757D`/`0x005E7589`. Reusable
  reviewed handler excerpt:
  `.upstream/native-12340/message-handler-excerpts/0x006CBCB0_OnQuestPOIResponse.asm`;
  nested parser is in `.upstream/native-12340/client-12340.text.disassembly.txt`.
  Static reads do not establish packet EOF policy.
- AzerothCore `WorldSession::HandleQuestPOIQuery` response writer in
  `Handlers/QueryHandler.cpp:427–484` writes count, quest ID/count, seven POI
  data words plus point count, then x/y u32 pairs. Its request cap and quest-log
  eligibility are application policy, not wire validation.
- Pinned wowm `world/quest/smsg_quest_poi_query_response.wowm:1–49` agrees on
  all nested counts, field order, and point pairs. Generated Wrath codec agrees
  on declarations; its allocation cap/order is not adopted.
- Contract: u32 quest count; each quest has u32 quest ID and POI count; each POI
  has seven raw data words plus u32 point count; each point is two raw u32 words.
  Check all nested minimum-size arithmetic before allocation, preserving all
  raw values. Fixtures `S040-01E4-SC-QUEST-POI-RESPONSE-EMPTY/EMPTY-LIST/
  SINGLE-TWO-POINTS/MIXED-NESTING` and maximum-count infeasible regressions for
  quest, POI, and point levels cover nested shapes, every strict prefix,
  trailing bytes, and pre-allocation feasibility.

## `CMSG_QUEST_POI_QUERY` (`0x01E3`, C→S)

- Native sender path was not established; reverse-direction POI response
  evidence does not prove this client's request writer.
- AzerothCore `WorldSession::HandleQuestPOIQuery`,
  `Handlers/QueryHandler.cpp:411–423`, reads u32 count then that many u32 quest
  IDs. Its `MAX_QUEST_LOG_SIZE` check (`25`) is gameplay/application policy;
  the protocol codec does not impose it. Server deduplication after parsing
  does not alter request wire semantics.
- Pinned wowm `world/quest/cmsg_quest_poi_query.wowm:1–5` declares u32 count
  followed by that many u32 values for build 3.3.5. Generated Wrath declaration
  agrees, but generated size/allocation caps are not treated as native limits.
- Contract selected provisionally from ACore and wowm: count u32 plus ordered
  raw u32 IDs, preserving duplicates. Decoder checks count-by-four feasibility
  before allocation. Fixtures `S040-01E3-CS-QUEST-POI-QUERY-EMPTY/DUPLICATES`
  and `S040-01E3-CS-QUEST-POI-QUERY-COUNT-MAX-NO-IDS`, plus public tests
  `quest_poi_query_preserves_counted_raw_ids_and_duplicates` and
  `quest_poi_query_checks_count_feasibility_before_allocation`, cover layout,
  duplicate retention, feasibility, truncation, and trailing data. Native
  sender/EOF remain unproven.

## `SMSG_QUESTGIVER_QUEST_INVALID` (`0x018F`, S→C)

- Native `OnQuestGiverEvent` registers `0x018F` on its shared handler, but the
  cached dispatcher/table interpretation does not establish an opcode-specific
  leaf. Candidate two-word leaf attribution is unresolved.
- AzerothCore `Player::SendCanTakeQuestResponse` in
  `Entities/Player/PlayerQuest.cpp:2475–2481` assigns `QuestFailedReason`;
  `QuestGiverQuestInvalid::Write` in `Server/Packets/QuestPackets.cpp:54–58`
  writes one four-byte enum value.
- Pinned wowm `world/quest/smsg_questgiver_quest_invalid.wowm:3–5` declares
  one `QuestFailedReason` u32. Generated Wrath codec validates enum through
  `TryFrom`; retain raw u32 to avoid narrowing values accepted by the ACore
  field/writer.
- Contract selected provisionally from ACore and wowm: exact one-u32 body.
  Fixtures `S040-018F-SC-QUEST-INVALID-ZERO/RAW/MAX` and test
  `questgiver_invalid_preserves_raw_reason_word` cover exact bytes, raw values,
  every strict prefix, and trailing data. Native leaf/EOF remain unproven.

## `SMSG_QUESTGIVER_QUEST_FAILED` (`0x0192`, S→C)

- Native `OnQuestGiverEvent` (`0x006D7F10..0x006D7FED`) registers `0x0192` on
  shared event handler. Cached dispatcher/table interpretation does not
  reconcile opcode `0x0192` with a specific leaf: candidate leaf
  `CGPlayer_C__OnQuestGiverQuestFailed` (`0x006CDA70..0x006CDB3D`) reads two
  u32s, but its opcode-specific attribution is not accepted as proven. Retain
  this native branch-association gap; do not claim native layout agreement or
  EOF policy. Reusable cached artifacts:
  `.upstream/native-12340/message-handler-excerpts/0x006D7F10_OnQuestGiverEvent.asm`,
  `.upstream/native-12340/spec-070/functions/006D7FF0_unlabeled_OnQuestGiverEvent_dispatch_tables_reviewed-dispatch-tables.asm`,
  and `.upstream/native-12340/client-12340.text.disassembly.txt`.
- AzerothCore `WorldSession::SendQuestFailed` in
  `Entities/Player/PlayerQuest.cpp:2454–2463` sets `QuestId` and raw
  `FailureReason`; `WorldPackets::Quest::QuestGiverQuestFailed::Write` in
  `Server/Packets/QuestPackets.cpp` serializes each as u32. ACore comments
  explicitly name reasons 4, 16, 50, 17, and 74, with other values using a
  default message.
- Pinned wowm `world/quest/smsg_questgiver_questfailed.wowm:3–6` declares u32
  quest ID and u32 `QuestFailedReason`. Its 3.3.5 enum in
  `world/quest/quest_common.wowm:55–74` omits at least ACore-listed 50 and 74;
  generated Wrath codec converts reason through enum `TryFrom`, rejecting those
  raw values. Keep reason as u32; see
  [ORACLE-040-QUEST-FAILED-RAW-REASON](../../specs/KNOWN-ORACLE-BUGS.md#oracle-040-quest-failed-raw-reason).
- Contract selected provisionally from matching AzerothCore writer and wowm:
  exact 8-byte body, quest ID then raw reason, both little-endian. Native
  common-handler registration is reviewed, but native leaf association remains
  unresolved and is not counted as corroboration.
  Independent fixtures `S040-0192-SC-QUEST-FAILED-ZERO/MAX/RAW-REASON` and
  public test `questgiver_failed_preserves_unknown_raw_reason_word` cover zero,
  maximum, unlisted reason, every strict prefix, and trailing data.

## `SMSG_QUESTUPDATE_FAILED` (`0x0196`, S→C)

- Native `OnQuestUpdate` dispatch (`0x006D8030..0x006D8353`) registers opcode
  `0x0196`; common handler reads one u32 at entry through checked helper
  `0x0047B3C0`. The opcode-specific branch uses that quest ID and consumes no
  further input. Cached excerpt:
  `.upstream/native-12340/message-handler-excerpts/0x006D8030_OnQuestUpdate.asm`;
  full disassembly is `.upstream/native-12340/client-12340.text.disassembly.txt`.
  Static reader evidence does not establish EOF policy.
- Search of pinned AzerothCore game-source writer paths found opcode metadata
  only and no matching `SMSG_QUESTUPDATE_FAILED` sender/packet writer; no
  two-source agreement is claimed.
- Pinned wowm `world/quest/smsg_questupdate_failed.wowm:3–5` and generated
  shared codec declare/encode one u32 quest ID.
- Contract: exact four-byte raw quest ID, selected provisionally from direct
  native read plus wowm because matching ACore writer is absent. Independent
  fixtures `S040-0196-SC-QUEST-UPDATE-FAILED-ZERO/RAW/MAX` and public test
  `quest_update_failed_preserves_raw_quest_id` cover exact bytes, bounds, all
  strict prefixes, and trailing data.

## `SMSG_QUESTUPDATE_FAILEDTIMER` (`0x0197`, S→C)

- Native `OnQuestUpdate` dispatch (`0x006D8030..0x006D8353`) registers opcode
  `0x0197`; common handler reads one u32 at entry through checked helper
  `0x0047B3C0` before opcode-specific dispatch. Timer-failure branch consumes
  no further input. Cached excerpt:
  `.upstream/native-12340/message-handler-excerpts/0x006D8030_OnQuestUpdate.asm`;
  full disassembly is `.upstream/native-12340/client-12340.text.disassembly.txt`.
  This proves observed reader operations, not native EOF policy.
- AzerothCore `Player::SendQuestTimerFailed`,
  `Entities/Player/PlayerQuest.cpp:2466–2473`, assigns quest ID;
  `WorldPackets::Quest::QuestUpdateFailedTimer::Write`,
  `Server/Packets/QuestPackets.cpp:47–52`, writes one u32.
- Pinned wowm `world/quest/smsg_questupdate_failedtimer.wowm:3–5` and generated
  shared codec agree on a four-byte u32 quest ID; no source test case.
- Contract: exact four-byte raw quest ID. Independent fixtures
  `S040-0197-SC-QUEST-FAILED-TIMER-ZERO/RAW/MAX` and public test
  `quest_update_failed_timer_preserves_raw_quest_id` exercise exact bytes,
  strict prefixes, and trailing data.

## `SMSG_QUESTGIVER_REQUEST_ITEMS` (`0x018B`, S→C) — provisional codec delivered

- Native dispatcher `OnQuestGiverEvent` (`0x006D7F10..0x006D7FED`) maps opcode
  `0x018B` through reviewed table byte `0x006D8020` to case `0x006D7F93`, which
  calls body reader `0x006D08F0`. The reader consumes full u64 GUID, u32 quest
  ID, two CStrings, then six fixed u32 fields and a u32 item count; each item
  is three u32 words. It reads four further u32 words after the item
  records. This establishes observed field widths/order, not EOF policy.
- Native count uses signed `jle`/`jl` loop branches. A high-bit u32 count follows
  the no-item loop path; do not blindly allocate/iterate from its unsigned
  magnitude. String helper destinations are 0x200 and 0xBB8 bytes; these local
  buffers are not protocol length limits.
- AzerothCore `PlayerMenu::SendQuestGiverRequestItems`,
  `Entities/Creature/GossipDef.cpp:752–840`, writes the same 3.3.5 fields:
  GUID, quest ID, title/text CStrings, six fixed u32 fields, u32 count and item
  triples, then completable and three trailing u32 flags. Count is produced
  from server quest state; that application bound is not copied to wire rules.
- Pinned wowm `world/quest/smsg_questgiver_request_item.wowm:40–87` 3.3.5
  declaration agrees on field order/widths. Its `Bool32` and numeric catalogs
  are not codec validation rules; preserve raw u32 values. The two CStrings and
  count/items remain bounded by input feasibility, with checked arithmetic
  before allocation or iteration.
- Contract: full GUID and quest ID; two NUL-terminated byte strings; six raw
  u32 words; raw u32 item count; `QuestItemRequirement` triples (three u32
  words each) when count is positive as signed i32; four trailing raw u32
  words. High-bit counts are retained but select zero records, matching the
  native signed branch. Every positive count is checked against remaining
  record-plus-tail bytes before allocation; native string buffer sizes are not
  adopted as limits. `auto_finish`, money, flags, and catalog fields remain raw.
- Provisional public codec: `world::messages::quest::SmsgQuestgiverRequestItems`
  under canonical SPEC-040. Independent fixture IDs
  `S040-018B-SC-REQUEST-ITEMS-ONE-RECORD`, `...-ZERO-RECORDS`,
  `...-HIGHBIT-COUNT`, and `...-COUNT-MAX-NO-RECORDS`; public regression
  `questgiver_request_items_preserves_signed_count_branch_and_native_fields`.
  Tests compare exact encoding/size, inspect raw fields, exercise each strict
  prefix and trailing data, accept high-bit count without records, and reject
  maximum signed-positive count before allocation. Arbitrary-input property test
  `arbitrary_questgiver_request_items_bodies_remain_bounded` covers successful
  decode/encode/size agreement; fuzz infrastructure remains unavailable.
- No capture, server emission from unmodified native-client traffic, or native
  EOF policy is established. Static native reads establish field operations and
  branch behavior only.

## `SMSG_QUESTUPDATE_ADD_ITEM` (`0x019A`, S→C) — provisional empty-body codec

- No opcode-specific native receiver/body layout for `0x019A` is registered in
  the reviewed native handler map. Immediate hits were disambiguated:
  `Script_RespondMailLockSendItem` (`0x0056F410`) signals a frame-script event;
  `CGGossipInfo__OnGossipMessage` (`0x0058B1B0`) uses the value in local
  UI/string processing; `StaticDBLoadAll` (`0x006337D0`, hit at `0x0063436F`)
  registers a static descriptor; `ClientConnection__HandleLogoutResponse`
  (`0x006B08B0`, hit at `0x006B08E2`) passes it as a display-error code; and
  `LoadItemCacheCallback` (`0x0070AE90`, hit at `0x0070AED0`) passes it to a
  local object lookup. These do not establish native packet construction,
  parsing, acceptance, or EOF policy.
- AzerothCore `QuestUpdateAddItem` in `Server/Packets/QuestPackets.h:117–121`
  constructs `ServerPacket(SMSG_QUESTUPDATE_ADD_ITEM, 0)` and `Write` returns
  the packet without fields. `Player::SendQuestUpdateAddItem` at
  `Entities/Player/PlayerQuest.cpp:2517–2524` sends it without setting fields;
  the source comment says the item ID/count payload is optional and not
  required by the 3.3.5 client.
- Pinned wowm `world/quest/smsg_questupdate_add_item.wowm:3–8` declares two
  little-endian u32 fields (`required_item_id`, `items_required`); generated
  shared codec serializes eight bytes.
- Candidate analysis: AzerothCore's empty writer is the higher-priority
  non-native candidate; wowm's two-u32 layout is a lower-priority conflicting
  hint. Native disassembly establishes no receiver/body layout, so neither
  source authorizes implementation. Keep this finding and existing fixture in
  documentation only; `0x019A` codec/type/opcode references must be absent from
  runtime code until native trace establishes direction and body layout.

## `CMSG_START_QUEST` (`0x0489`, C→S) — reviewed catalog-only

- AzerothCore catalog entry is `STATUS_NEVER/Handle_NULL`
  (`Server/Protocol/Opcodes.cpp:1292`). The pinned wowm lookup for
  `world/quest/cmsg_start_quest.wowm` returned `ENOENT`; no declaration exists
  at pinned revision `c649e09477528a36472f8c05baff60c0fc7db4d6`.
- Cached native header `binana-profile/include/net/message.h:1168` names
  `0x0489` `CMSG_QUERY_QUEST_COMPLETION_NPCS`; Rustshire's audit and AzerothCore
  catalog name it `CMSG_START_QUEST`. Native
  `CGGameObject_C_Type_QuestGiver__StartInteraction` (`0x0070FE10`) does not
  establish a packet sender or body; no native sender path was identified.
- Retain this audit-named row as reviewed catalog-only and nonblocking for
  build 12340. `CGGameObject_C_Type_QuestGiver__StartInteraction`
  (`0x0070FE10..0x0070FF16`) contains no `ClientServices::Send` call; its quest
  interaction path does not establish `0x0489` construction. AzerothCore's
  `STATUS_NEVER/Handle_NULL`, the native alias, and wowm absence do not provide
  a body. Do not infer an empty layout or claim universal nonexistence; reopen
  if native sender/body evidence appears.
