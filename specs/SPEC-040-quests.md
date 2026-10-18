# SPEC-040: Quest messages

Status: **unimplemented as canonical full feature**. SPEC-070's bounded
16-message subset has provisional codecs; no owner-spec promotion or full
compatibility claim.

**Planning/evidence status:** remaining source-backed contracts and explicit
blocking research obligations remain; provisional subset details and evidence
are recorded below and in the native dossier.

Prerequisites: [SPEC-039](SPEC-039-mail.md). Numeric implementation order still applies.

## SPEC-070 provisional subset delivered

These 16 rows are implemented under `src/world/messages/quest/` and covered by
`tests/spec_040.rs`: `CMSG_QUEST_QUERY`, `SMSG_QUEST_QUERY_RESPONSE`, questgiver
status query/status/hello/list/query/details/accept/complete/request-reward/
offer/choose-reward, questgiver completion, and quest-update complete/add-kill.
Independent synthetic body literals, source comparisons, and fixture IDs are in
[`tests/fixtures/spec_040/README.md`](../tests/fixtures/spec_040/README.md).
The selected rows remain provisional; remaining SPEC-040 rows, full feature
acceptance, fuzzing, captures, and compatibility are not established.

## Goal

Cover questgiver status/dialog/reward/accept/complete/abort/update/share/POI/completed-query and quest-template forms assigned here.

## Scope

Own the following 41 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x002A` | `CMSG_FLAG_QUEST` | C→S | catalog-only |
| `0x002B` | `CMSG_FLAG_QUEST_FINISH` | C→S | catalog-only |
| `0x002C` | `CMSG_CLEAR_QUEST` | C→S | catalog-only |
| `0x005C` | `CMSG_QUEST_QUERY` | C→S | gt-layout |
| `0x005D` | `SMSG_QUEST_QUERY_RESPONSE` | S→C | gt-layout |
| `0x0182` | `CMSG_QUESTGIVER_STATUS_QUERY` | C→S | gt-layout |
| `0x0183` | `SMSG_QUESTGIVER_STATUS` | S→C | gt-layout |
| `0x0184` | `CMSG_QUESTGIVER_HELLO` | C→S | gt-layout |
| `0x0185` | `SMSG_QUESTGIVER_QUEST_LIST` | S→C | gt-layout |
| `0x0186` | `CMSG_QUESTGIVER_QUERY_QUEST` | C→S | gt-layout |
| `0x0187` | `CMSG_QUESTGIVER_QUEST_AUTOLAUNCH` | C→S | gt-layout |
| `0x0188` | `SMSG_QUESTGIVER_QUEST_DETAILS` | S→C | gt-layout |
| `0x0189` | `CMSG_QUESTGIVER_ACCEPT_QUEST` | C→S | gt-layout |
| `0x018A` | `CMSG_QUESTGIVER_COMPLETE_QUEST` | C→S | gt-layout |
| `0x018B` | `SMSG_QUESTGIVER_REQUEST_ITEMS` | S→C | gt-layout |
| `0x018C` | `CMSG_QUESTGIVER_REQUEST_REWARD` | C→S | gt-layout |
| `0x018D` | `SMSG_QUESTGIVER_OFFER_REWARD` | S→C | gt-layout |
| `0x018E` | `CMSG_QUESTGIVER_CHOOSE_REWARD` | C→S | gt-layout |
| `0x018F` | `SMSG_QUESTGIVER_QUEST_INVALID` | S→C | gt-layout |
| `0x0190` | `CMSG_QUESTGIVER_CANCEL` | C→S | gt-layout |
| `0x0191` | `SMSG_QUESTGIVER_QUEST_COMPLETE` | S→C | gt-layout |
| `0x0192` | `SMSG_QUESTGIVER_QUEST_FAILED` | S→C | gt-layout |
| `0x0193` | `CMSG_QUESTLOG_SWAP_QUEST` | C→S | gt-layout |
| `0x0195` | `SMSG_QUESTLOG_FULL` | S→C | gt-layout |
| `0x0196` | `SMSG_QUESTUPDATE_FAILED` | S→C | gt-layout |
| `0x0197` | `SMSG_QUESTUPDATE_FAILEDTIMER` | S→C | gt-layout |
| `0x0198` | `SMSG_QUESTUPDATE_COMPLETE` | S→C | gt-layout |
| `0x0199` | `SMSG_QUESTUPDATE_ADD_KILL` | S→C | gt-layout |
| `0x019A` | `SMSG_QUESTUPDATE_ADD_ITEM` | S→C | gt-layout |
| `0x019B` | `CMSG_QUEST_CONFIRM_ACCEPT` | C→S | gt-layout |
| `0x019C` | `SMSG_QUEST_CONFIRM_ACCEPT` | S→C | gt-layout |
| `0x019D` | `CMSG_PUSHQUESTTOPARTY` | C→S | gt-layout |
| `0x01E3` | `CMSG_QUEST_POI_QUERY` | C→S | gt-layout |
| `0x01E4` | `SMSG_QUEST_POI_QUERY_RESPONSE` | S→C | gt-layout |
| `0x021E` | `SMSG_QUEST_FORCE_REMOVE` | S→C | gt-layout |
| `0x0276` | `MSG_QUEST_PUSH_RESULT` | C↔S | gt-layout; MSG review |
| `0x0417` | `CMSG_QUESTGIVER_STATUS_MULTIPLE_QUERY` | C→S | gt-layout |
| `0x0418` | `SMSG_QUESTGIVER_STATUS_MULTIPLE` | S→C | gt-layout |
| `0x0489` | `CMSG_START_QUEST` | C→S | catalog-only |
| `0x0500` | `CMSG_QUERY_QUESTS_COMPLETED` | C→S | gt-layout |
| `0x0501` | `SMSG_QUERY_QUESTS_COMPLETED_RESPONSE` | S→C | gt-layout |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Quest dialog/detail/request-items/offer-reward messages retain full NPC GUIDs, result fields, counted reward/cost/item/objective/emote records, localized strings and Wrath-specific flags/tails.
- Quest status and push-result forms distinguish client/server directions and known enum selectors. POI nested counts and completed-quest responses preserve exact ID widths and record boundaries.
- Template response ownership follows the message table rather than duplicating codecs in the generic query feature. Share compatible nested structures without collapsing different field orders.
- No quest availability, progress, faction/level eligibility, reward choice validity or game-content lookup. Debug/obsolete quest commands stay visible until independently evidenced or excluded.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Independent fixtures for every dialog shape, no/one/multiple reward and cost entries, different emotes and all status/push-result tails.
- Use multi-point/multi-POI quests to expose nested-count drift; test maximum count representations and missing strings. The provisional quest-list codec includes a feasible 255-entry u8 boundary regression.
- Regression: failure/nonexistent quest forms must not decode as success with an empty objective list.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `src/server/game/Handlers/QuestHandler.cpp`
- `src/server/game/Server/Packets/QuestPackets.cpp`
- `src/server/game/Quests`

Blocking rows (4):

- `0x002A` `CMSG_FLAG_QUEST` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x002B` `CMSG_FLAG_QUEST_FINISH` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x002C` `CMSG_CLEAR_QUEST` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0489` `CMSG_START_QUEST` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.

Before implementation, inspect matching source declarations, Rust codecs/manual
helpers and tests plus AzerothCore readers/writers; freeze reviewed field
tables and independent expected bytes. Resolve every blocker and native-build
discrepancy. Do not declare coverage from round trips or opaque forwarding.
Run all project quality gates, update coverage/fixture statuses, then move only
this completed active spec to `implemented/`.

## Source-layout candidate appendix

Field order below is a research baseline, not an unchecked adoption of oracle
behavior. Scalars are little-endian unless framing/field evidence says
otherwise. `mask predicate` retains the source selector names; review whether
it tests any/all bits and its branch precedence. Optional tails and self-size
coverage require field-specific review. Specialized types and nested records
are indexed in [WIRE-TYPES.md](WIRE-TYPES.md). Source constants/ranges are
observations, not automatically valid input restrictions.

### `CMSG_QUEST_QUERY` (C→S declaration)

Definition: `wow_message_parser/wowm/world/queries/cmsg_quest_query.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
quest_id: u32
```

Native `DBCache__QuestCache__SendSingleQuery` serializes quest ID as u32. Its
build-12340 cache instance uses opcode `0x005C` with optional context-GUID flag
zero, so generic sender skips its conditional u64 write. AzerothCore
`WorldSession::HandleQuestQueryOpcode`, `QuestHandler.cpp:237–247`, reads one u32.
Matches pinned wow_messages; body length 4 bytes. See
[SPEC-070 native review](../docs/evidence/spec-070-native-review.md).

### `SMSG_QUEST_QUERY_RESPONSE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/quest/smsg_quest_query_response.wowm:93–151`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_quest_query_response.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
quest_id: u32
quest_method: u32
quest_level: u32
minimum_quest_level: u32
zone_or_sort: u32
quest_type: u32
suggest_player_amount: u32
reputation_objective_faction: Faction<u32; numeric catalog>
reputation_objective_value: u32
required_opposite_faction: Faction<u32; numeric catalog>
required_opposite_reputation_value: u32
next_quest_in_chain: u32
xp_id: u32
money_reward: Gold
max_level_money_reward: Gold
reward_spell: u32
casted_reward_spell: u32
honor_reward: u32
honor_reward_multiplier: f32 bits
source_item_id: u32
quest_flags: u32
title_reward: u32
players_slain: u32
bonus_talents: u32
bonus_arena_points: u32
unknown1: u32
rewards: QuestItemReward[4]
choice_rewards: QuestItemReward[6]
reputation_rewards: u32[5]
reputation_reward_amounts: u32[5]
reputation_reward_overrides: u32[5]
point_map_id: u32
position: Vector2d
point_opt: u32
title: CString<NUL>
objective_text: CString<NUL>
details: CString<NUL>
end_text: CString<NUL>
completed_text: CString<NUL>
objectives: QuestObjective[4]
item_requirements: QuestItemRequirement[6]
objective_texts: CString<NUL>[4]
```

Native `QuestCache__Unpack` and AzerothCore `PlayerMenu::SendQuestQueryResponse`
confirm 26 leading 32-bit fields (one f32 honor multiplier), fixed reward,
reputation, objective and requirement arrays, followed by NUL-terminated
strings. No count prefixes; hidden-reward policy zeroes fixed fields only.
See [SPEC-070 native review](../docs/evidence/spec-070-native-review.md).

### `CMSG_QUESTGIVER_STATUS_QUERY` (C→S declaration)

Definition: `wow_message_parser/wowm/world/queries/cmsg_questgive_status_query.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
```

Native `CGPlayer_C__UpdateQuestStatus` sends full u64 GUID; AzerothCore
`HandleQuestgiverStatusQueryOpcode`, `QuestHandler.cpp:36–39`, reads one
`ObjectGuid`. Matches pinned wow_messages. See
[SPEC-070 native review](../docs/evidence/spec-070-native-review.md).

### `SMSG_QUESTGIVER_STATUS` (S→C declaration)

Definition: `wow_message_parser/wowm/world/quest/smsg_questgiver_status.wowm:3–8`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_questgiver_status.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
status: QuestGiverStatus<u8; numeric catalog>
```

Pinned wow_messages declares status u32, but AzerothCore
`PlayerMenu::SendQuestGiverStatus`, `GossipDef.cpp:378–385`, writes u8 and native
`CGPlayer_C__OnQuestGiverStatus` (`0x006D11C0..0x006D1227`) reads u8 after full
u64 GUID. Use u8 status; track as ORACLE-040-QUESTGIVER-STATUS. See
[SPEC-070 native review](../docs/evidence/spec-070-native-review.md).

### `CMSG_QUESTGIVER_HELLO` (C→S declaration)

Definition: `wow_message_parser/wowm/world/quest/cmsg_questgiver_hello.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
```

Native `CGPlayer_C__TalkToQuestUnit` sends full u64 GUID; AzerothCore
`HandleQuestgiverHelloOpcode`, `QuestHandler.cpp:79–82`, reads one
`ObjectGuid`. Matches pinned wow_messages. See
[SPEC-070 native review](../docs/evidence/spec-070-native-review.md).

### `SMSG_QUESTGIVER_QUEST_LIST` (S→C declaration)

Definition: `wow_message_parser/wowm/world/quest/smsg_questgiver_quest_list.wowm:16–29`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_questgiver_quest_list.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
npc: Guid<u64>
title: CString<NUL>
emote_delay: u32
emote: u32
amount_of_entries: u8; count/length for quest_items; native path has no 32-entry wire cap
quest_items: QuestItem[amount_of_entries]
```

Native `OnQuestGiverEvent` routes to `OnQuestGiverListQuests`, reading full NPC
GUID, title CString, two u32 emotes, u8 entry count, then each entry as four
u32s, u8 repeatable, and title CString. Native has 32-slot backing arrays but
no explicit count<=32 branch before its count-driven loop. wow_messages declares
range 0..32; pinned AzerothCore `PlayerMenu::SendQuestGiverQuestList`,
`GossipDef.cpp:317–375`, writes the same fields and narrows its resulting count
to u8. Treat source/native UI count observations as non-wire caps. Independent
fixture `S040-0185-SC-QUEST-LIST-255-EMPTY-ENTRIES` exercises the maximum
feasible u8 count; it is synthetic, not normal application output or a capture.
See [SPEC-070 native review](../docs/evidence/spec-070-native-review.md).

### `CMSG_QUESTGIVER_QUERY_QUEST` (C→S declaration)

Definition: `wow_message_parser/wowm/world/queries/cmsg_questgiver_query_quest.wowm:8–14`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_questgiver_query_quest.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
quest_id: u32
unknown1: u8
```

Native sender emits full u64 GUID, u32 quest ID, and u8 value 1. AzerothCore
`HandleQuestgiverQueryQuestOpcode`, `QuestHandler.cpp:203–209`, reads those
three fields. Preserve final byte raw. See
[SPEC-070 native review](../docs/evidence/spec-070-native-review.md).

### `CMSG_QUESTGIVER_QUEST_AUTOLAUNCH` (C→S declaration)

Definition: `wow_message_parser/wowm/world/quest/cmsg_questgiver_quest_autolaunch.wowm:3–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `SMSG_QUESTGIVER_QUEST_DETAILS` (S→C declaration)

Definition: `wow_message_parser/wowm/world/quest/smsg_questgiver_quest_details.wowm:60–101`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_questgiver_quest_details.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
guid2: Guid<u64>
quest_id: u32
title: CString<NUL>
details: CString<NUL>
objectives: CString<NUL>
auto_finish: Bool<u8>
quest_flags: u32
suggested_players: u32
is_finished: u8
amount_of_choice_item_rewards: u32; count/length for choice_item_rewards
choice_item_rewards: QuestGiverReward[amount_of_choice_item_rewards]
amount_of_item_rewards: u32; count/length for item_rewards
item_rewards: QuestGiverReward[amount_of_item_rewards]
money_reward: Gold
experience_reward: u32
honor_reward: u32
honor_reward_multiplier: f32 bits
reward_spell: Spell
casted_spell: Spell
title_reward: u32
talent_reward: u32
arena_point_reward: u32
unknown2: u32
reward_factions: u32[5]
reward_reputations: u32[5]
reward_reputations_override: u32[5]
amount_of_emotes: u32; count/length for emotes
emotes: QuestDetailsEmote[amount_of_emotes]
```

Native `OnQuestGiverSendQuest` reads two full GUIDs, quest ID, three CStrings,
then fields and count-prefixed reward/emote arrays in declared order. Native
records 3-u32 reward elements, three 5-u32 arrays, and 2-u32 emotes. Pinned
AzerothCore `PlayerMenu::SendQuestGiverQuestDetails`, `GossipDef.cpp:404–503`,
writes the same body; hidden-reward zero values do not alter layout. See
[SPEC-070 review](../docs/evidence/spec-070-native-review.md).

### `CMSG_QUESTGIVER_ACCEPT_QUEST` (C→S declaration)

Definition: `wow_message_parser/wowm/world/quest/cmsg_questgiver_accept_quest.wowm:8–14`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_questgiver_accept_quest.rs`.

Attached source fixture cases: 1; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
quest_id: u32
unk1: u32
```

Native sender emits full u64 GUID, quest ID u32, and raw unknown u32.
AzerothCore `HandleQuestgiverAcceptQuestOpcode`, `QuestHandler.cpp:113–118`,
reads same field sequence. See
[SPEC-070 native review](../docs/evidence/spec-070-native-review.md).

### `CMSG_QUESTGIVER_COMPLETE_QUEST` (C→S declaration)

Definition: `wow_message_parser/wowm/world/quest/cmsg_questgiver_complete_quest.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
quest_id: u32
```

Native `CGPlayer_C__CompleteQuest` sends full u64 GUID and u32 quest ID;
AzerothCore `HandleQuestgiverCompleteQuest`, `QuestHandler.cpp:478–484`, reads
same. Matches pinned wow_messages. See
[SPEC-070 native review](../docs/evidence/spec-070-native-review.md).

### `SMSG_QUESTGIVER_REQUEST_ITEMS` (S→C declaration)

Definition: `wow_message_parser/wowm/world/quest/smsg_questgiver_request_item.wowm:64–87`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_questgiver_request_items.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
npc: Guid<u64>
quest_id: u32
title: CString<NUL>
request_items_text: CString<NUL>
emote_delay: u32
emote: u32
auto_finish: Bool<u32>
flags1: u32
suggested_players: u32
required_money: Gold
amount_of_required_items: u32; count/length for required_items
required_items: QuestItemRequirement[amount_of_required_items]
completable: QuestCompletable<u32; numeric catalog>
flags2: u32
flags3: u32
flags4: u32
```

### `CMSG_QUESTGIVER_REQUEST_REWARD` (C→S declaration)

Definition: `wow_message_parser/wowm/world/quest/cmsg_questgiver_request_reward.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
quest_id: u32
```

Native `CGPlayer_C__GiveQuestItems` sends full u64 GUID and u32 quest ID;
AzerothCore `HandleQuestgiverRequestRewardOpcode`, `QuestHandler.cpp:355–360`,
reads same. Matches pinned wow_messages. See
[SPEC-070 native review](../docs/evidence/spec-070-native-review.md).

### `SMSG_QUESTGIVER_OFFER_REWARD` (S→C declaration)

Definition: `wow_message_parser/wowm/world/quest/smsg_questgiver_offer_reward.wowm:51–88`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_questgiver_offer_reward.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
npc: Guid<u64>
quest_id: u32
title: CString<NUL>
offer_reward_text: CString<NUL>
auto_finish: Bool<u8>
flags1: u32
suggested_players: u32
amount_of_emotes: u32; count/length for emotes; reference range 0..4 (review)
emotes: NpcTextUpdateEmote[amount_of_emotes]
amount_of_choice_item_rewards: u32; count/length for choice_item_rewards
choice_item_rewards: QuestItemRequirement[amount_of_choice_item_rewards]
amount_of_item_rewards: u32; count/length for item_rewards
item_rewards: QuestItemRequirement[amount_of_item_rewards]
money_reward: Gold
experience_reward: u32
honor_reward: u32
honor_reward_multiplier: f32 bits
unknown1: u32
reward_spell: Spell
reward_spell_cast: Spell
title_reward: u32
reward_talents: u32
reward_arena_points: u32
reward_reputation_mask: u32
reward_factions: u32[5]
reward_reputations: u32[5]
reward_reputations_override: u32[5]
```

Native `OnQuestGiverChooseReward` reads full NPC GUID, quest ID, two CStrings,
u8 auto-finish, flags/suggested-player u32s, count-prefixed emote and reward
arrays, then scalar rewards and three fixed five-u32 arrays in declared order.
Pinned AzerothCore `PlayerMenu::SendQuestGiverOfferReward`,
`GossipDef.cpp:659–748`, writes the same body. Its four-emote data bound is not
a native codec count cap. See [SPEC-070 native review](../docs/evidence/spec-070-native-review.md).

### `CMSG_QUESTGIVER_CHOOSE_REWARD` (C→S declaration)

Definition: `wow_message_parser/wowm/world/quest/cmsg_questgiver_choose_reward.wowm:3–9`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
quest_id: u32
reward: u32
```

Native sender emits full u64 GUID and two u32 values. AzerothCore
`HandleQuestgiverChooseRewardOpcode`, `QuestHandler.cpp:250–254`, reads same
layout; reward eligibility/range is application policy. See
[SPEC-070 native review](../docs/evidence/spec-070-native-review.md).

### `SMSG_QUESTGIVER_QUEST_INVALID` (S→C declaration)

Definition: `wow_message_parser/wowm/world/quest/smsg_questgiver_quest_invalid.wowm:3–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_questgiver_quest_invalid.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
msg: QuestFailedReason<u32; numeric catalog>
```

### `CMSG_QUESTGIVER_CANCEL` (C→S declaration)

Definition: `wow_message_parser/wowm/world/quest/cmsg_questgiver_cancel.wowm:3–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `SMSG_QUESTGIVER_QUEST_COMPLETE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/quest/smsg_questgiver_quest_complete.wowm:30–39`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_questgiver_quest_complete.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
quest_id: u32
experience_reward: u32
money_reward: Gold
honor_reward: u32
talent_reward: u32
arena_point_reward: u32
```

Native `OnQuestGiverQuestComplete` reads six u32s in declared order. AzerothCore
`QuestGiverQuestComplete::Write`, `QuestPackets.cpp:27–34`, writes same 24-byte
body. See [SPEC-070 native review](../docs/evidence/spec-070-native-review.md).

### `SMSG_QUESTGIVER_QUEST_FAILED` (S→C declaration)

Definition: `wow_message_parser/wowm/world/quest/smsg_questgiver_questfailed.wowm:3–8`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_questgiver_quest_failed.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
quest_id: u32
reason: QuestFailedReason<u32; numeric catalog>
```

### `CMSG_QUESTLOG_SWAP_QUEST` (C→S declaration)

Definition: `wow_message_parser/wowm/world/quest/cmsg_questlog_swap_quest.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
slot1: u8
slot2: u8
```

### `SMSG_QUESTLOG_FULL` (S→C declaration)

Definition: `wow_message_parser/wowm/world/quest/smsg_questlog_full.wowm:3–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `SMSG_QUESTUPDATE_FAILED` (S→C declaration)

Definition: `wow_message_parser/wowm/world/quest/smsg_questupdate_failed.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
quest_id: u32
```

### `SMSG_QUESTUPDATE_FAILEDTIMER` (S→C declaration)

Definition: `wow_message_parser/wowm/world/quest/smsg_questupdate_failedtimer.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
quest_id: u32
```

### `SMSG_QUESTUPDATE_COMPLETE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/quest/smsg_questupdate_complete.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
quest_id: u32
```

Native `OnQuestUpdate` reads quest ID u32 for opcode `0x0198`; dispatcher branch
adds no reads. AzerothCore `QuestUpdateComplete::Write`, `QuestPackets.cpp:20–25`,
writes only QuestId. Body length 4 bytes. See
[SPEC-070 native review](../docs/evidence/spec-070-native-review.md).

### `SMSG_QUESTUPDATE_ADD_KILL` (S→C declaration)

Definition: `wow_message_parser/wowm/world/quest/smsg_questupdate_add_kill.wowm:3–12`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
quest_id: u32
creature_id: u32
kill_count: u32
required_kill_count: u32
guid: Guid<u64>
```

Native `OnQuestUpdate` reads the common quest ID u32, then creature entry,
current count, required count as three u32s, and full u64 objective GUID.
AzerothCore `QuestUpdateAddKill::Write`, `QuestPackets.cpp:78–86`, writes same
fields. Body length 24 bytes. See
[SPEC-070 native review](../docs/evidence/spec-070-native-review.md).

### `SMSG_QUESTUPDATE_ADD_ITEM` (S→C declaration)

Definition: `wow_message_parser/wowm/world/quest/smsg_questupdate_add_item.wowm:3–10`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
required_item_id: u32
items_required: u32; reference range 0..63 (review)
```

### `CMSG_QUEST_CONFIRM_ACCEPT` (C→S declaration)

Definition: `wow_message_parser/wowm/world/quest/cmsg_quest_confirm_accept.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
quest_id: u32
```

### `SMSG_QUEST_CONFIRM_ACCEPT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/quest/smsg_quest_confirm_accept.wowm:3–9`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
quest_id: u32
quest_title: CString<NUL>
guid: Guid<u64>
```

### `CMSG_PUSHQUESTTOPARTY` (C→S declaration)

Definition: `wow_message_parser/wowm/world/quest/cmsg_pushquesttoparty.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
quest_id: u32
```

### `CMSG_QUEST_POI_QUERY` (C→S declaration)

Definition: `wow_message_parser/wowm/world/quest/cmsg_quest_poi_query.wowm:1–6`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_quest_poi_query.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
amount_of_pois: u32; count/length for points_of_interests
points_of_interests: u32[amount_of_pois]
```

### `SMSG_QUEST_POI_QUERY_RESPONSE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/quest/smsg_quest_poi_query_response.wowm:30–35`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_quest_poi_query_response.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
amount_of_quests: u32; count/length for quests
quests: QuestPoiList[amount_of_quests]
```

### `SMSG_QUEST_FORCE_REMOVE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/quest/smsg_quest_force_remove.wowm:1–5`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_quest_force_remove.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
quest_id: u32
```

### `MSG_QUEST_PUSH_RESULT` (C↔S candidate declaration)

Definition: `wow_message_parser/wowm/world/quest/msg_quest_push_result.wowm:49–54`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/msg_quest_push_result.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
message: QuestPartyMessage<u8; numeric catalog>
```

### `CMSG_QUESTGIVER_STATUS_MULTIPLE_QUERY` (C→S declaration)

Definition: `wow_message_parser/wowm/world/quest/cmsg_questgiver_status_multiple_query.wowm:5–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_questgiver_status_multiple_query.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `SMSG_QUESTGIVER_STATUS_MULTIPLE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/quest/smsg_questgiver_status_multiple.wowm:15–20`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_questgiver_status_multiple.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
amount_of_statuses: u32; count/length for statuses
statuses: QuestGiverStatusReport[amount_of_statuses]
```

### `CMSG_QUERY_QUESTS_COMPLETED` (C→S declaration)

Definition: `wow_message_parser/wowm/world/quest/cmsg_query_quests_completed.wowm:1–3`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_query_quests_completed.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `SMSG_QUERY_QUESTS_COMPLETED_RESPONSE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/quest/smsg_query_quests_completed_response.wowm:1–6`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_query_quests_completed_response.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
amount_of_reward_quests: u32; count/length for reward_quests
reward_quests: u32[amount_of_reward_quests]
```
