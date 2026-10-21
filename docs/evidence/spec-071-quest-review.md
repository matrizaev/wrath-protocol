# SPEC-071 quest response evidence

SPEC-071 uses a user-approved bounded source-consensus exception for
`0x018B`, `0x018D`, `0x018F`, and `0x0192`: wowdecomp reconstructed body and
matching AzerothCore 3.3.5 writer agree, so existing layouts are accepted despite
the native registered dispatcher routing discrepancies below. This does not
claim native opcode/body association or absence.

Pins: native build-12340 SHA-256
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`,
AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`, wow_messages
`c649e09477528a36472f8c05baff60c0fc7db4d6`, and pinned wowdecomp
`b1c71b8bd108823bca952f16c6f83a7ad33b9648`. wowdecomp is an address-tagged
reconstruction; candidate paths were checked against pinned client instructions.

This dossier preserves SPEC-071's bounded review history. Its former provisional
`0x0187`, `0x0190`, `0x0193`, `0x0195`, and `0x019A` codec/fixture references
are superseded by canonical SPEC-040 review; current APIs, blockers, and evidence
status are in [SPEC-040 checkpoint](spec-040-review.md).

## Native `OnQuestGiverEvent` dispatcher audit

Cached registration instructions at `0x006E85C7..0x006E866F` register opcodes
`0x0183`, `0x0185`, `0x0188`, `0x018B`, `0x018D`, `0x018F`, `0x0191`,
`0x0192`, `0x0195`, and `0x0418` to `OnQuestGiverEvent` (`0x006D7F10`). The
function subtracts `0x0183` at `0x006D7F56`, bounds the result at `0x006D7F5B`,
loads a byte from `0x006D8018` at `0x006D7F64`, and jumps through the table at
`0x006D7FF0` (`0x006D7F6B`). Native `NetClient::ProcessMessage`
(`0x00631FE0`) reads the u16 message ID at `0x00631FFD` and passes that same
value to the registered callback at `0x0063202A`; no opcode adjustment occurs.
The reviewed byte table at `0x006D8018..0x006D802A` is:

```text
00 09 01 09 09 02 09 03 09 04 09 05 09 06 07 09 09 09 08
```

Decoding those bytes yields:

| Opcode | Leaf/path | Observed message-data reads |
| --- | --- | --- |
| `0x0183` | `0x006D11C0` | u64, then u8 |
| `0x0185` | `0x006D0240` | quest-list reader |
| `0x0188` | `0x006D0460` | quest-details reader |
| `0x018B` | default return `0x006D7FE9` | returns 0 without datastore reads; body not established |
| `0x018D` | default return `0x006D7FE9` | returns 0 without datastore reads; body not established |
| `0x018F` | default return `0x006D7FE9` | returns 0 without datastore reads; body not established |
| `0x0191` | `0x006CDA70` | two u32 reads at `0x006CDA7D`, `0x006CDA89`; handled return `0x006CDB3A` |
| `0x0192` | default return `0x006D7FE9` | returns 0 without datastore reads; body not established |
| `0x0195` | `0x006D7FCA` fallback | table index `0x12` selects local event `0xA6`; return `0x006D7FDD`, no datastore reads |
| `0x0418` | explicit equality branch to `0x006D1230` | u32 count, then count repetitions of u64 + u8; return `0x006D12B4` |

The byte table also sends unregistered slots `0x018A` to request-items reader
`0x006D08F0`, `0x018C` to offer-reward reader `0x006D0AB0`, `0x018E` to the
one-u32 leaf `0x006CD7C0`, and `0x0190` to the six-u32 leaf `0x006D1110`.
These slots do not establish those layouts for adjacent registered opcode
values. The `0x0418` equality branch at `0x006D7F45..0x006D7F50` bypasses byte-
table dispatch. For `0x0195`, index `0x12` selects local event `0xA6` at
`0x006D7FCA`, which returns without reading message data. Reusable native artifacts are
`.upstream/native-12340/message-handler-excerpts/0x006D7F10_OnQuestGiverEvent.asm`,
`.upstream/native-12340/spec-070/functions/006D7FF0_unlabeled_OnQuestGiverEvent_dispatch_tables_reviewed-dispatch-tables.asm`,
and the pinned full disassembly. A callback return of 0 without reads does not
establish an empty body, packet boundary, or universal handler absence.
Wowdecomp reconstructs body readers at matching target addresses, but its
switch associates several leaves with different opcode values than native byte-
table dispatch. This is an opcode-to-leaf discrepancy; native instructions
control callback routing. Do not describe matching body reads at the same
address as a native/wowdecomp layout conflict.

## `SMSG_QUESTGIVER_STATUS_MULTIPLE` (`0x0418`, S→C)

- Native `OnQuestGiverEvent` explicitly compares opcode with `0x0418` at
  `0x006D7F45` and calls `CGPlayer_C__OnQuestGiverStatusMultiple`
  (`0x006D1230..0x006D12B7`) at `0x006D7FE2`. That leaf reads u32 count at
  `0x006D1241`, then loops reading a full u64 through `0x0047B400` at
  `0x006D1256` and one u8 through `0x0047B340` at `0x006D1261` per entry.
  It compares loop index against count at `0x006D12A4..0x006D12A7`, exits, and
  returns handled at `0x006D12B4`. Native route, repeated record reads, and
  normal return are traced; transport EOF policy remains untraced.
- AzerothCore `Player::SendQuestGiverStatusMultiple` in
  `Entities/Player/Player.cpp:7887+` writes u32 count then each full GUID and
  `uint8` status, finally patches count. No application count cap is part of
  body layout.
- Pinned wowm `world/quest/smsg_questgiver_status_multiple.wowm:1–18` declares
  count u32 plus records of full GUID and `QuestGiverStatus` u8. The generated
  Wrath codec agrees on record fields.
- Contract: count u32 followed by nine-byte full-GUID/raw-u8 records, now
  directly corroborated by the native `0x0418` branch. Decoder checks count
  feasibility before allocation and preserves unknown status octets. Fixtures
  `S040-0418-SC-QUESTGIVER-STATUS-MULTIPLE-EMPTY/SINGLE-RAW/RECORDS` and
  `S040-0418-SC-QUESTGIVER-STATUS-MULTIPLE-COUNT-MAX-NO-RECORDS`, plus tests
  `questgiver_status_multiple_matches_counted_guid_octet_records` and
  `questgiver_status_multiple_checks_count_feasibility_before_allocation`,
  cover exact layouts, raw values, strict prefixes, trailing data, and
  feasibility. Native branch route and reader sequence are traced; EOF policy
  is untraced.

## `CMSG_QUERY_QUESTS_COMPLETED` (`0x0500`, C→S)

- Native sender `Script_QueryQuestsCompleted` (`0x005B1BB0..0x005B1C17`)
  writes opcode `0x0500` at `0x005B1BB9`, then calls the send routine at
  `0x005B1BE7` without body-field writes. Empty C→S sender shape is observed;
  server receive and EOF traces are untraced.
- AzerothCore `WorldSession::HandleQueryQuestsCompleted` in
  `Handlers/QuestHandler.cpp:625–640` ignores packet bytes and responds with
  completed-quest IDs.
- Pinned wowm `world/quest/cmsg_query_quests_completed.wowm:1–3` declares
  empty body for build 3.3.5. Native, ACore, and wowm agree on body shape.
- Fixture `S040-0500-CS-QUERY-QUESTS-COMPLETED-EMPTY` and test
  `completed_quests_query_matches_empty_body_fixture` cover exact empty bytes
  and reject trailing data. Native writer trace is independent of those fixtures.

## `SMSG_QUERY_QUESTS_COMPLETED_RESPONSE` (`0x0501`, S→C)

- Native handler registration excerpt maps opcode `0x0501` at call site
  `0x005B6E69` to handler `0x005B5190`. That handler reads u32 count at
  `0x005B5197` via checked u32 reader `0x0047B3C0`, then loops `count` times
  reading one u32 ID per iteration at `0x005B5256`. Cached full disassembly:
  `.upstream/native-12340/client-12340.text.disassembly.txt` (addresses above).
  Handler field-read sequence is recorded; EOF policy is untraced.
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

- `CGPlayer_C__UpdateQuestStatusAll` (`0x006D50C0..0x006D5125`) writes
  opcode `0x0417` at `0x006D50C9`, then sends at `0x006D50F7` without body
  fields. `CGPlayer_C__UpdateInteractStatusAll`
  (`0x006DC5A0..0x006DC633`) independently writes and sends the same opcode-only
  form. Empty C→S sender shape is observed; server receive and EOF traces are
  untraced.
- AzerothCore `WorldSession::HandleQuestgiverStatusMultipleQuery`,
  `Handlers/QuestHandler.cpp:620–623`, receives an unused packet argument and
  reads no body fields.
- Pinned wowm `world/quest/cmsg_questgiver_status_multiple_query.wowm:5–7`
  declares empty body for build 3.3.5. Native, ACore, and wowm agree on body
  shape.
- Fixture `S040-0417-CS-QUESTGIVER-STATUS-MULTIPLE-QUERY-EMPTY` and test
  `questgiver_status_multiple_query_matches_empty_fixture` cover exact empty
  bytes and reject trailing data. Native sender trace is independent of those
  fixtures.

## `CMSG_QUESTGIVER_QUEST_AUTOLAUNCH` (`0x0187`, C→S)

- Native sender/body remains untraced. Exhaustive cached literal review found
  ten `0x0187` immediates (`extract-message-evidence.py ... --all-literals`);
  none establishes an opcode write or complete sender. `CGAuctionHouse__IsSellItemValid`
  (`0x0059D0B0`) moves the value into EAX at `0x0059D1B8`/`0x0059D1CE` on a
  failure path. Pinned wowdecomp identifies `0x0187` there as local UI error
  `ERR_AUCTION_LIMITED_DURATION_ITEM` (`Ui/Types.h:421`); `AuctionHouse.cpp`
  follows the predicate through `DisplayError`/false return. `OnPlayerEvent`
  passes the value with a string pointer to local helper `0x0081B530` at
  `0x006E39E9` and returns at `0x006E3A01`. Other hits include `StaticDBLoadAll`
  (`0x006337D0`), local lookup/resource paths, and `AssertAndCrash`'s
  `0x0099F7E6` bound comparison. No referenced function has a correlated
  `ClientServices::Send`. wowdecomp declares the opcode but has no source use
  beyond that declaration. Its `CGQuestInfo::AcceptQuest` path instead calls
  `CGPlayer_C::AcceptQuest` (`Ui/QuestFrame.cpp:725–736`,
  `Object/ObjectClient/Player_C.cpp:1810–1817`); the matching native method
  (`0x006D4CA0..0x006D4D2F`) writes opcode `0x0189`, a full GUID, and two u32
  words before send and return. That adjacent accept path does not establish
  `0x0187` behavior. These findings do not prove native absence or an empty
  body.
- AzerothCore packet `QuestGiverQuestAutoLaunch::Read` in
  `Server/Packets/QuestPackets.h:164–168` reads no fields.
- Pinned wowm `world/quest/cmsg_questgiver_quest_autolaunch.wowm:3` declares
  empty body; generated shared codec requires size zero. No source test fixture.
- Contract selected provisionally from ACore and wowm: empty body. Fixture
  `S040-0187-CS-QUESTGIVER-AUTOLAUNCH-EMPTY` and test
  `questgiver_autolaunch_matches_empty_body_fixture` cover exact empty bytes
  and reject trailing data. Native sender and EOF traces remain untraced.

## `CMSG_QUESTGIVER_CANCEL` (`0x0190`, C→S)

- Native client sender/body remains untraced. Exhaustive cached literal review
  found 35 `0x0190` immediates; no complete `0x0190` sender was established.
  `CGAuctionHouse__IsSellItemValid` (`0x0059D0B0`) uses this value on a failure
  path at `0x0059D132`; pinned wowdecomp identifies it as local UI error
  `ERR_AUCTION_REPAIR_ITEM` (`Ui/Types.h:430`). In `Script_StartAuction`
  (`0x0059F990`), the apparent hit is the same repair-error branch: native
  control returns at `0x0059FA94`. Its only correlated send is a separate
  successful branch constructing `0x0256` and calling `ClientServices::Send`
  at `0x0059FC66`. Other immediate hits resolve to unrelated arithmetic,
  storage, static-data, or UI paths. wowdecomp uses the opcode name only in its
  enum declaration. Literal review does not prove no native sender exists or
  establish a body. Separately, native `CGQuestInfo::DeclineQuest`
  (`0x0058CE00..0x0058CF31`) was followed through its return paths. Depending
  on object state it calls local quest/gossip handling, invokes a game-object
  right-click, or constructs opcode `0x0184` with a GUID and sends before
  returning; none of these reviewed branches constructs `0x0190`. The pinned
  reconstruction at `Ui/QuestFrame.cpp:755–792` agrees on those local branches
  and the hello request. This traces one decline-UI path, not every possible
  sender, so `0x0190` remains untraced.
- AzerothCore `WorldSession::HandleQuestgiverCancel`,
  `Handlers/QuestHandler.cpp:381–384`, receives an unused packet argument and
  consumes no fields.
- Pinned wowm `world/quest/cmsg_questgiver_cancel.wowm:3` declares empty body;
  generated shared codec requires size zero. No wowm test fixture.
- Contract selected provisionally from ACore and wowm: empty body. Fixture
  `S040-0190-CS-QUESTGIVER-CANCEL-EMPTY` and test
  `questgiver_cancel_matches_empty_body_fixture` cover exact empty bytes and
  reject trailing data. Native sender applicability and EOF traces remain untraced.

## `SMSG_QUESTLOG_FULL` (`0x0195`, S→C)

- Native registration maps `0x0195` to `OnQuestGiverEvent`. Subtracting base
  `0x0183` yields index `0x12`; byte `0x08` at `0x006D802A` selects jump target
  `0x006D7FCA`. The fallback calls `0x005216F0` with local event `0xA6`, then
  returns handled at `0x006D7FDD` without datastore reads. Native proves no
  body fields are consumed on this path, not EOF/trailing-byte behavior.
- AzerothCore `WorldPackets::Quest::QuestLogFull` constructs packet with
  reserve size zero and `Write` returns packet without fields
  (`Server/Packets/QuestPackets.h:29–35`).
- Pinned wowm `world/quest/smsg_questlog_full.wowm:3` declares empty body;
  generated Wrath codec requires size zero. No source test fixture.
- ACore and wowm declare empty bodies. Native receiver consumes no body fields
  on this path; native EOF/trailing-byte behavior remains untraced. Fixture
  `S040-0195-SC-QUESTLOG-FULL-EMPTY` and test
  `questlog_full_matches_empty_body_fixture` exercise the source-selected shape,
  not native proof.

## `CMSG_QUESTLOG_SWAP_QUEST` (`0x0193`, C→S)

- Native sender/body remains untraced. All five cached literal hits were
  followed. `CGMailInfo__CloseMail` (`0x00571730`) and `Script_CloseMail`
  (`0x00571A40`) pass `0x0193` to local helper `0x0081B530`; reconstructed
  source identifies this as `SCRIPT_EVENT_MAIL_CLOSED`, not a datastore send.
  In `CGAuctionHouse__OnAuctionCommandResult`, branch `0x005A01F9` passes
  `0x0193` to local UI handling; pinned wowdecomp identifies this branch as
  `ERR_AUCTION_REMOVED` (`Ui/Types.h:433`). The same function's actual send is
  a separate earlier `action == 2` branch: opcode `0x0102`, send at
  `0x005A01D5`. The remaining hits are static-data and world-text contexts.
  wowdecomp uses the opcode name only in its enum declaration. No `0x0193`
  sender/body is established; these findings do not prove absence.
- AzerothCore `WorldPackets::Quest::QuestLogSwapQuest::Read`,
  `Server/Packets/QuestPackets.cpp:107–111`, reads `Slot1` then `Slot2`, both
  u8. Range/quest-log policy in the handler is not codec validation.
- Pinned wowm `world/quest/cmsg_questlog_swap_quest.wowm:3–7` and generated
  shared codec agree on two u8 fields and exact two-byte body. No source test
  fixture.
- Contract selected provisionally from ACore and wowm: preserve both bytes
  raw. Fixtures `S040-0193-CS-QUESTLOG-SWAP-ZERO/RAW/MAX` and public test
  `questlog_swap_preserves_both_raw_slot_bytes` cover exact bytes, zero/max,
  every strict prefix, and trailing data. Native sender applicability remains untraced.

## `SMSG_QUEST_FORCE_REMOVE` (`0x021E`, S→C)

- Native registration at `0x006E8E97` selects `OnQuestForceRemoved`
  (`0x006D8370..0x006D8406`). Its opcode branch compares `0x021E` at
  `0x006D8376`, then reads one u32 quest ID through helper `0x0047B3C0` at
  `0x006D83A9`; subsequent work uses that value and performs no additional
  message-data reads. Cached handler excerpt:
  `.upstream/native-12340/message-handler-excerpts/0x006D8370_OnQuestForceRemoved.asm`.
  Packet EOF policy remains untraced.
- AzerothCore `Opcodes.h:572` comments `uint32 questid`; opcode is
  `STATUS_NEVER`, and no matching sender/writer was found in searched game
  sources. This is catalog evidence, not an ACore body implementation.
- Pinned wowm `world/quest/smsg_quest_force_remove.wowm:1–5` declares one u32
  quest ID; generated Wrath codec writes/reads exactly four bytes.
- Contract selected from native and wowm: one raw little-endian u32, with no
  quest-catalog validation. Fixtures `S040-021E-SC-QUEST-FORCE-REMOVE-ZERO/RAW/MAX`
  and test `quest_force_remove_preserves_raw_u32_and_exact_four_byte_body` cover
  exact bytes and all strict prefixes/trailing data. Native EOF policy remains untraced.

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
  Packet EOF policy remains untraced.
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

- Native sender `CGQuestLog__Update` (`0x005E6940..0x005E6DD7`) writes
  opcode `0x01E3` at `0x005E6CD1`, the u32 count at `0x005E6CF4..0x005E6CF8`,
  then emits one u32 quest ID per counted nonzero slot in loop
  `0x005E6D00..0x005E6D1A`; it sends at `0x005E6D23`. Native establishes
  C→S existence and count-plus-ID layout.
- AzerothCore `WorldSession::HandleQuestPOIQuery`,
  `Handlers/QueryHandler.cpp:411–423`, reads u32 count then that many u32 quest
  IDs. Its `MAX_QUEST_LOG_SIZE` check (`25`) is gameplay/application policy;
  the protocol codec does not impose it. Server deduplication after parsing
  does not alter request wire semantics.
- Pinned wowm `world/quest/cmsg_quest_poi_query.wowm:1–5` declares u32 count
  followed by that many u32 values for build 3.3.5. Native, ACore, and wowm
  agree on field shape; generated size/allocation caps are not native limits.
- Contract: count u32 plus ordered raw u32 IDs, preserving duplicates.
  Decoder checks count-by-four feasibility before allocation. Fixtures
  `S040-01E3-CS-QUEST-POI-QUERY-EMPTY/DUPLICATES` and
  `S040-01E3-CS-QUEST-POI-QUERY-COUNT-MAX-NO-IDS`, plus public tests
  `quest_poi_query_preserves_counted_raw_ids_and_duplicates` and
  `quest_poi_query_checks_count_feasibility_before_allocation`, cover layout,
  duplicate retention, feasibility, truncation, and trailing data. Native
  writer evidence is independent of these fixtures.

## `SMSG_QUESTGIVER_QUEST_INVALID` (`0x018F`, S→C)

- `0x018F` is registered to `OnQuestGiverEvent`, but its byte-table slot
  selects default return `0x006D7FE9`; callback returns 0 without datastore
  reads. This does not establish an empty body or packet-boundary policy.
  Pinned wowdecomp's reconstructed switch associates `0x018F` with
  `OnQuestGiverQuestInvalid` at `0x006CD7C0`, which reads one u32; native table
  routes that leaf from unregistered slot `0x018E`, not registered `0x018F`.
  Native and reconstructed opcode-to-leaf association disagree.
- AzerothCore `Player::SendCanTakeQuestResponse` in
  `Entities/Player/PlayerQuest.cpp:2475–2481` assigns `QuestFailedReason`;
  `QuestGiverQuestInvalid::Write` in `Server/Packets/QuestPackets.cpp:54–58`
  writes one four-byte enum value.
- Pinned wowm `world/quest/smsg_questgiver_quest_invalid.wowm:3–5` declares
  one `QuestFailedReason` u32. Generated Wrath codec validates enum through
  `TryFrom`; retain raw u32 to avoid narrowing values accepted by the ACore
  field/writer.
- ACore and wowm declare one u32, matching the reconstructed one-u32 leaf.
  Under the user-approved bounded SPEC-071 exception, accept this source-
  consensus body layout. Native opcode binding remains discrepant; do not call
  it natively validated or absent. Fixtures
  `S040-018F-SC-QUEST-INVALID-ZERO/RAW/MAX` and test
  `questgiver_invalid_preserves_raw_reason_word` exercise the selected shape.

## `SMSG_QUESTGIVER_QUEST_FAILED` (`0x0192`, S→C)

- `0x0192` is registered to `OnQuestGiverEvent`, but its byte-table slot
  selects default return `0x006D7FE9`; callback returns 0 without datastore
  reads. This does not establish an empty body. Pinned wowdecomp's reconstructed
  switch associates `0x0192` with `OnQuestGiverQuestFailed` at `0x006CDA70`,
  which reads two u32 values; native byte-table dispatch selects that same leaf
  for registered opcode `0x0191`, not `0x0192`. This is an opcode-to-leaf
  discrepancy, not a native nine-byte `0x0192` trace.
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
- AzerothCore and wowm declare two u32 words for `0x0192`, as does the
  reconstructed body function at `0x006CDA70`; native routing selects that
  function for `0x0191`, not `0x0192`. Under the user-approved bounded SPEC-071
  exception, accept the source-consensus two-u32 layout for `0x0192`, while
  retaining native opcode binding as discrepant and unproven. Independent
  fixtures `S040-0192-SC-QUEST-FAILED-ZERO/MAX/RAW-REASON` and public test
  `questgiver_failed_preserves_unknown_raw_reason_word` cover zero, maximum,
  unlisted reason, every strict prefix, and trailing data.

## Existing SPEC-040 reuse affected by dispatcher trace: `0x0191`

`SMSG_QUESTGIVER_QUEST_COMPLETE` (`0x0191`) is not one of SPEC-071's 64 retained new
codec-work rows, but its existing SPEC-040 codec is a reused dependency. Native
byte-table dispatch for registered `0x0191` selects `0x006CDA70`, which reads
two u32 words and returns at `0x006CDB3A` without further datastore reads.
Wowdecomp's body at this same address also reads two u32s, but its reconstructed
switch associates that function with opcode `0x0192`; its `0x0191` case selects
six-u32 `0x006D1110`, which native table data places at unregistered slot
`0x0190`. Native opcode-to-leaf mapping controls. AzerothCore/wowm use six reward u32s for numeric opcode `0x0191`, contrary to
the native registered route. The runtime codec now follows the native eight-byte
reader as raw quest ID plus raw failure-reason u32; those semantics are named by
the matching wowdecomp function at the same address. Native body-end policy and
unread-suffix handling remain unresolved. Fixtures
`S040-0191-SC-QUEST-COMPLETE-NATIVE-ZERO/RAW-WORDS/MAX` verify the corrected
body, and `S040-0191-SC-QUEST-COMPLETE-ACORE-SIX-U32-SOURCE-WITNESS` verifies
rejection of the lower-source 24-byte shape.

## `SMSG_QUESTUPDATE_FAILED` (`0x0196`, S→C)

- Native registration at `0x006E88F6` binds `0x0196` to `OnQuestUpdate`
  (`0x006D8030..0x006D8353`). Entry reads one u32 through `CDataStore::Get`
  helper `0x0047B3C0` at `0x006D8040`; dispatch subtracts `0x0196` and selects
  table slot 0 at `0x006D8354`, entering `0x006D8120`. Every branch uses the
  loaded quest ID and reaches handled return at `0x006D8147` without another
  datastore read. Full receiver path traced; EOF/trailing-byte behavior remains
  untraced. Cached excerpt:
  `.upstream/native-12340/message-handler-excerpts/0x006D8030_OnQuestUpdate.asm`;
  full disassembly is `.upstream/native-12340/client-12340.text.disassembly.txt`.
- Search of pinned AzerothCore game-source writer paths found opcode metadata
  only and no matching `SMSG_QUESTUPDATE_FAILED` sender/packet writer; no
  two-source agreement is claimed.
- Pinned wowm `world/quest/smsg_questupdate_failed.wowm:3–5` and generated
  shared codec declare/encode one u32 quest ID.
- Provisional codec contract: one raw u32, selected from the observed native
  read and wowm. Complete native body/return trace and matching ACore writer
  review remain open. Independent
  fixtures `S040-0196-SC-QUEST-UPDATE-FAILED-ZERO/RAW/MAX` and public test
  `quest_update_failed_preserves_raw_quest_id` cover exact bytes, bounds, all
  strict prefixes, and trailing data.

## `SMSG_QUESTUPDATE_FAILEDTIMER` (`0x0197`, S→C)

- Native registration at `0x006E8907` binds `0x0197` to `OnQuestUpdate`
  (`0x006D8030..0x006D8353`). Entry reads one u32 through `CDataStore::Get`
  helper `0x0047B3C0` at `0x006D8040`; dispatch selects table slot 1 at
  `0x006D8358`, entering `0x006D8114`. That branch marks the quest expired,
  then joins the shared failure handling and returns handled at `0x006D8147`
  without another datastore read. Full receiver path traced; EOF/trailing-byte
  behavior remains untraced. Cached excerpt:
  `.upstream/native-12340/message-handler-excerpts/0x006D8030_OnQuestUpdate.asm`;
  full disassembly is `.upstream/native-12340/client-12340.text.disassembly.txt`.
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

## `SMSG_QUESTGIVER_REQUEST_ITEMS` (`0x018B`, S→C) — accepted source-consensus body; native binding discrepancy

- `0x018B` is registered to `OnQuestGiverEvent`, but its native byte-table
  slot selects default return `0x006D7FE9`, with no datastore reads. The body
  reader `0x006D08F0` is selected by table slot `0x018A`, which is not registered
  to this callback. Pinned wowdecomp's reconstructed switch associates
  `0x018B` with that reader, so native byte-table routing and reconstruction
  disagree on opcode-to-leaf association. The reader's instructions establish
  what that function reads, not a wire layout for registered opcode `0x018B`.
- The unregistered table slot `0x018A` selects `0x006D08F0`; that leaf uses
  signed `jle`/`jl` loop branches. A high-bit u32 count follows its no-item
  loop path. These are reader-function observations, not established
  `0x018B` semantics. String helper destinations are 0x200 and 0xBB8 bytes;
  these local buffers are not protocol length limits.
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
- Accepted body contract under the bounded SPEC-071 exception: full GUID and
  quest ID; two NUL-terminated byte strings; six raw u32 words; raw u32 item
  count; `QuestItemRequirement` triples (three u32 words each); four trailing
  raw u32 words. The high-bit-count behavior follows the shared reader
  reconstruction/native function at `0x006D08F0`; binding that reader to
  `0x018B` is the explicit source-consensus exception. Positive counts are
  checked against remaining record-plus-tail bytes before allocation; native
  string buffer sizes are not adopted as limits. Raw values remain unvalidated.
- Public codec: `world::messages::quest::SmsgQuestgiverRequestItems` under
  canonical SPEC-040. Independent fixture IDs
  `S040-018B-SC-REQUEST-ITEMS-ONE-RECORD`, `...-ZERO-RECORDS`,
  `...-HIGHBIT-COUNT`, and `...-COUNT-MAX-NO-RECORDS`; public regression
  `questgiver_request_items_preserves_candidate_signed_count_branch_and_fields`.
  Tests compare exact encoding/size, inspect raw fields, exercise each strict
  prefix and trailing data, accept high-bit count without records, and reject
  maximum signed-positive count before allocation. Arbitrary-input property test
  `arbitrary_questgiver_request_items_bodies_remain_bounded` covers successful
  decode/encode/size agreement; fuzz infrastructure remains unavailable.
- No capture, server emission from unmodified native-client traffic, or native
  EOF policy is established. Static native reads establish field operations and
  branch behavior only.

## `SMSG_QUESTGIVER_OFFER_REWARD` (`0x018D`, S→C) — accepted source-consensus body; native binding discrepancy

- Native registered opcode `0x018D` takes the no-read default return. Native
  table selects body reader `0x006D0AB0` from unregistered slot `0x018C`.
  wowdecomp's reconstructed switch associates the reader with `0x018D`.
- The reader consumes full GUID, quest ID, two CStrings, u8 auto-finish, raw
  flags and suggested-player words, counted emotes, counted choice/item rewards,
  then fixed reward words and three five-u32 arrays. AzerothCore
  `PlayerMenu::SendQuestGiverOfferReward` (`GossipDef.cpp:647–749`) and wowm's
  3.3.5 declaration agree on field order and widths.
- Under the user-approved bounded SPEC-071 exception, accept the existing
  `SmsgQuestgiverOfferReward` body. Native opcode/body association remains
  discrepant; no native absence or compatibility claim. Fixtures
  `S040-018D-SC-QUEST-OFFER-EMPTY/ALL-FIELDS` and public codec tests cover
  exact bytes, counts, truncation, and trailing input. Native EOF/unread-suffix
  behavior remains unestablished.

## `SMSG_QUESTUPDATE_ADD_ITEM` (`0x019A`, S→C) — deferred from SPEC-071; provisional empty-body codec

- Native receiver/body remains untraced. Exhaustive cached literal review
  found seven `0x019A` immediates. `Script_RespondMailLockSendItem`
  (`0x0056F410`) passes the value to local helper `0x0081B530` at
  `0x0056F46F`/`0x0056F4C3`, then returns. wowdecomp's
  `MailInfo_Scripts.cpp:775–810` reconstructs this as local mail-lock/script
  event handling, not packet construction. `CGGossipInfo__OnGossipMessage`
  (`0x0058B1B0`) uses it in local UI/string handling; `StaticDBLoadAll`
  (`0x006337D0`, `0x0063436F`) registers static data. In
  `ClientConnection__HandleLogoutResponse` (`0x006B08B0`), wowdecomp identifies
  `0x019A` as local UI error `ERR_LOGOUT_FAILED` (`Ui/Types.h:440`), and the
  native path returns after local handling. The `0x0070AED0` hit is in native
  `LoadItemCacheCallback` (`0x0070AE90`);
  wowdecomp `Item_C.cpp:268–284` traces item-cache completion and local object
  updates, not packet construction.
  The remaining hit at `0x0093A7BB` is in an unlabeled format/size path and
  passes the value to `0x008CFFF0`; its semantics remain unresolved, not packet
  evidence. The cached direct handler map contains 597
  `ClientServices__SetMessageHandler` calls and no `0x019A` registration.
  Native `OnQuestUpdate` routes `0x0196`–`0x0199` and `0x046F`; it does not
  provide a `0x019A` branch. This establishes no receiver in those reviewed
  registrations/routes, not universal absence, body size, or EOF policy.
  wowdecomp's reconstructed initialization likewise has no `0x019A`
  registration, but does not replace native evidence.
- AzerothCore `QuestUpdateAddItem` in `Server/Packets/QuestPackets.h:117–121`
  constructs `ServerPacket(SMSG_QUESTUPDATE_ADD_ITEM, 0)` and `Write` returns
  the packet without fields. `Player::SendQuestUpdateAddItem` at
  `Entities/Player/PlayerQuest.cpp:2517–2524` sends it without setting fields;
  the source comment says the item ID/count payload is optional and not
  required by the 3.3.5 client.
- Pinned wowm `world/quest/smsg_questupdate_add_item.wowm:3–8` declares two
  little-endian u32 fields (`required_item_id`, `items_required`); generated
  shared codec serializes eight bytes.
- Candidate analysis follows native > wowdecomp > AzerothCore > wow_messages.
  Native review establishes no receiver/body layout. wowdecomp's pinned source
  has no `0x019A` handler or use beyond its opcode declaration; this silence is
  not native absence evidence. Among non-native body candidates, AzerothCore's
  empty writer outranks wowm's two-u32 declaration, but neither establishes a
  native contract. User-approved amendment defers this row from SPEC-071 only;
  it does not declare native absence or remove canonical SPEC-040 ownership.
  Existing runtime API remains provisional and is not accepted as a verified
  build-12340 codec. No runtime change was made.

## `CMSG_START_QUEST` (`0x0489`, C→S) — reviewed catalog-only

- AzerothCore catalog entry is `STATUS_NEVER/Handle_NULL`
  (`Server/Protocol/Opcodes.cpp:1292`). The pinned wowm lookup for
  `world/quest/cmsg_start_quest.wowm` returned `ENOENT`; no declaration exists
  at pinned revision `c649e09477528a36472f8c05baff60c0fc7db4d6`.
- Cached native header `binana-profile/include/net/message.h:1168` names
  `0x0489` `CMSG_QUERY_QUEST_COMPLETION_NPCS`; Rustshire's audit and AzerothCore
  catalog name it `CMSG_START_QUEST`. Native
  `CGGameObject_C_Type_QuestGiver__StartInteraction` (`0x0070FE10`) was only
  partially reviewed; complete sender/body trace remains untraced.
- Retain the audit-named row's current catalog-only/nonblocking disposition
  without a body codec or empty-body claim. The available native fragment,
  AzerothCore `STATUS_NEVER/Handle_NULL`, native alias, and wowm absence do not
  complete a wire trace. No nonexistence conclusion is made.
