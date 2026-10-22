# SPEC-040: Quest messages

Status: **implemented**. All 41 opcode slots have final dispositions: 34
directional codec contracts across 33 slots, plus eight reviewed
catalog-only/nonblocking slots. No full compatibility claim.

**Evidence status:** source/native review and bounded row dispositions complete.
Checkpoint and per-row findings:
[docs/evidence/spec-040-review.md](../../docs/evidence/spec-040-review.md).

Prerequisites: [SPEC-039](SPEC-039-mail.md). Numeric implementation order applies.

## Implemented quest message codecs

All admitted directions are implemented under `src/world/messages/quest/` and
covered by `tests/spec_040.rs`: `CMSG_QUEST_QUERY`,
`SMSG_QUEST_QUERY_RESPONSE`, questgiver status query/status/hello/list/query/
details/accept/complete/request-reward/offer/choose-reward, questgiver
completion, quest-log-full, quest updates, quest push/confirm, POI, and
completed-quest messages.
Independent synthetic body literals, source comparisons, and fixture IDs are in
[`tests/fixtures/spec_040/README.md`](../../tests/fixtures/spec_040/README.md).
Rows without admitted build-12340 body contracts remain catalog-only and are
not represented by empty codecs. Fuzz assurance, captures, and full compatibility
are not established.

## Goal

Cover questgiver status/dialog/reward/accept/complete/abort/update/share/POI/completed-query and quest-template forms assigned here.

## Scope

Own the following 41 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x002A` | `CMSG_FLAG_QUEST` | C→S catalog metadata | reviewed catalog-only / nonblocking; native/source disposition in evidence dossier |
| `0x002B` | `CMSG_FLAG_QUEST_FINISH` | C→S catalog metadata | reviewed catalog-only / nonblocking; native/source disposition in evidence dossier |
| `0x002C` | `CMSG_CLEAR_QUEST` | C→S catalog metadata | reviewed catalog-only / nonblocking; native/source disposition in evidence dossier |
| `0x005C` | `CMSG_QUEST_QUERY` | C→S | gt-layout |
| `0x005D` | `SMSG_QUEST_QUERY_RESPONSE` | S→C | gt-layout |
| `0x0182` | `CMSG_QUESTGIVER_STATUS_QUERY` | C→S | gt-layout |
| `0x0183` | `SMSG_QUESTGIVER_STATUS` | S→C | gt-layout |
| `0x0184` | `CMSG_QUESTGIVER_HELLO` | C→S | gt-layout |
| `0x0185` | `SMSG_QUESTGIVER_QUEST_LIST` | S→C | gt-layout |
| `0x0186` | `CMSG_QUESTGIVER_QUERY_QUEST` | C→S | gt-layout |
| `0x0187` | `CMSG_QUESTGIVER_QUEST_AUTOLAUNCH` | C→S catalog metadata | reviewed catalog-only / nonblocking; wowm/ACore empty candidates lack admitted native endpoint/body contract |
| `0x0188` | `SMSG_QUESTGIVER_QUEST_DETAILS` | S→C | gt-layout |
| `0x0189` | `CMSG_QUESTGIVER_ACCEPT_QUEST` | C→S | gt-layout |
| `0x018A` | `CMSG_QUESTGIVER_COMPLETE_QUEST` | C→S | gt-layout |
| `0x018B` | `SMSG_QUESTGIVER_REQUEST_ITEMS` | S→C | SPEC-071 user-approved bounded exception accepts wowdecomp and ACore 3.3.5 matching body; registered native callback returns unhandled without reads and table selects reader `0x006D08F0` from unregistered slot `0x018A`. Native opcode/body association remains discrepant; no absence claim |
| `0x018C` | `CMSG_QUESTGIVER_REQUEST_REWARD` | C→S | gt-layout |
| `0x018D` | `SMSG_QUESTGIVER_OFFER_REWARD` | S→C | SPEC-071 user-approved bounded exception accepts wowdecomp and ACore 3.3.5 matching body; registered native callback returns unhandled without reads and table selects reader `0x006D0AB0` from unregistered slot `0x018C`. Native opcode/body association remains discrepant; no absence claim |
| `0x018E` | `CMSG_QUESTGIVER_CHOOSE_REWARD` | C→S | gt-layout |
| `0x018F` | `SMSG_QUESTGIVER_QUEST_INVALID` | S→C | SPEC-071 user-approved bounded exception accepts matching wowdecomp/ACore 3.3.5 one-u32 body; native registered callback returns unhandled and table selects reader `0x006CD7C0` from unregistered slot `0x018E`. Native opcode/body association remains discrepant; no absence claim |
| `0x0190` | `CMSG_QUESTGIVER_CANCEL` | C→S catalog metadata | reviewed catalog-only / nonblocking; wowm empty candidate and ACore no-read handler lack native endpoint/body contract |
| `0x0191` | `SMSG_QUESTGIVER_QUEST_COMPLETE` | S→C | User-approved correction under SPEC-071: native route reads quest ID and raw failure-reason u32 (8 bytes); wowdecomp body agrees at target address but reconstructed switch associates it with `0x0192`. ACore/wowm six-u32 reward body is not native-compatible |
| `0x0192` | `SMSG_QUESTGIVER_QUEST_FAILED` | S→C | SPEC-071 user-approved bounded exception accepts matching wowdecomp/ACore 3.3.5 two-u32 body; native registered callback returns unhandled and table selects its reader `0x006CDA70` for `0x0191`. Native opcode/body association remains discrepant; no absence claim |
| `0x0193` | `CMSG_QUESTLOG_SWAP_QUEST` | C→S catalog metadata | reviewed catalog-only / nonblocking; two-u8 wowm/ACore candidate lacks native sender trace |
| `0x0195` | `SMSG_QUESTLOG_FULL` | S→C | Valid empty body; native and wowdecomp handlers display quest-log-full error without body reads; AzerothCore sends zero-field packet; wowm declares empty; native EOF policy untraced |
| `0x0196` | `SMSG_QUESTUPDATE_FAILED` | S→C | implemented under SPEC-071 owner review: native/wowm raw-u32 quest ID; no ACore writer found |
| `0x0197` | `SMSG_QUESTUPDATE_FAILEDTIMER` | S→C | implemented under SPEC-071 owner review: raw-u32 quest ID; native/ACore/wowm compared |
| `0x0198` | `SMSG_QUESTUPDATE_COMPLETE` | S→C | gt-layout |
| `0x0199` | `SMSG_QUESTUPDATE_ADD_KILL` | S→C | gt-layout |
| `0x019A` | `SMSG_QUESTUPDATE_ADD_ITEM` | S→C catalog metadata | reviewed catalog-only / nonblocking; native has no handler or body path; ACore zero-write alone does not establish a client contract |
| `0x019B` | `CMSG_QUEST_CONFIRM_ACCEPT` | C→S | Native sender + ACore reader + wowm agree: quest ID u32; `S040-019B-CS-QUEST-CONFIRM-ACCEPT` |
| `0x019C` | `SMSG_QUEST_CONFIRM_ACCEPT` | S→C | Native reader + ACore writer + wowm agree: u32, NUL title (native buffer allows 1023 content bytes), full u64 GUID; `S040-019C-SC-QUEST-CONFIRM-ACCEPT` |
| `0x019D` | `CMSG_PUSHQUESTTOPARTY` | C→S | Native sender + ACore reader + wowm agree: quest ID u32; `S040-019D-CS-PUSH-QUEST-TO-PARTY` |
| `0x01E3` | `CMSG_QUEST_POI_QUERY` | C→S | implemented under SPEC-071 owner review: native count+u32 IDs; ACore/wowm agree |
| `0x01E4` | `SMSG_QUEST_POI_QUERY_RESPONSE` | S→C | implemented under SPEC-071 owner review: native/ACore/wowm nested counted layout |
| `0x021E` | `SMSG_QUEST_FORCE_REMOVE` | S→C | implemented under SPEC-071 owner review: native/wowm raw-u32 body; no ACore writer; native EOF unproven |
| `0x0276` | `MSG_QUEST_PUSH_RESULT` | C↔S | Native C→S: GUID + quest ID u32 + result u8 (13 bytes); S→C: GUID + result u8 (9 bytes). wowm omits C→S quest ID; `S040-0276-CS/SC-QUEST-PUSH-RESULT` |
| `0x0417` | `CMSG_QUESTGIVER_STATUS_MULTIPLE_QUERY` | C→S | implemented under SPEC-071 owner review: native opcode-only senders; ACore/wowm agree empty body |
| `0x0418` | `SMSG_QUESTGIVER_STATUS_MULTIPLE` | S→C | implemented; native explicit branch and counted u64/u8 reader traced through return; native EOF untraced |
| `0x0489` | `CMSG_START_QUEST` | C→S | reviewed catalog-only; no build-12340 sender/body codec; retained audit row is nonblocking |
| `0x0500` | `CMSG_QUERY_QUESTS_COMPLETED` | C→S | implemented under SPEC-071 owner review: native opcode-only sender; ACore/wowm agree empty body |
| `0x0501` | `SMSG_QUERY_QUESTS_COMPLETED_RESPONSE` | S→C | implemented under SPEC-071 owner review: native count+raw-u32 IDs; ACore/wowm agree |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](../CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Quest dialog/detail/request-items/offer-reward messages retain full NPC GUIDs, result fields, counted reward/cost/item/objective/emote records, localized strings and Wrath-specific flags/tails.
- Quest status and push-result forms distinguish client/server directions and known enum selectors. POI nested counts and completed-quest responses preserve exact ID widths and record boundaries.
- Template response ownership follows the message table rather than duplicating codecs in the generic query feature. Share compatible nested structures without collapsing different field orders.
- Public opcode constants follow direction width: client-originated `CMSG`/client-side `MSG` values use `u32`; server-originated `SMSG` values use `u16`.
- No quest availability, progress, faction/level eligibility, reward choice validity or game-content lookup. Debug/obsolete quest commands stay visible until independently evidenced or excluded.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](../CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Independent fixtures for every dialog shape, no/one/multiple reward and cost entries, different emotes and all status/push-result tails.
- Use multi-point/multi-POI quests to expose nested-count drift; test maximum count representations and missing strings. The quest-list codec includes a feasible 255-entry u8 boundary regression.
- Regression: quest 747 (`4739 × 7`, `4740 × 7`) must decode as two item/count pairs, with following objective texts still aligned; see `S040-005D-SC-QUEST-QUERY-FULL-TEMPLATE`.
- Regression: failure/nonexistent quest forms must not decode as success with an empty objective list.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](../COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `src/server/game/Handlers/QuestHandler.cpp`
- `src/server/game/Server/Packets/QuestPackets.cpp`
- `src/server/game/Quests`

Final catalog-only dispositions (7 rows, plus `0x0489`):

- `0x002A` `CMSG_FLAG_QUEST` — no native sender/body contract; literal hits are local UI/constants.
- `0x002B` `CMSG_FLAG_QUEST_FINISH` — no native sender/body contract; literal hits are connection arithmetic/state.
- `0x002C` `CMSG_CLEAR_QUEST` — no native sender/body contract; local clear helpers are not packets.
- `0x0187` `CMSG_QUESTGIVER_QUEST_AUTOLAUNCH` — empty wowm/ACore candidates; no native body contract.
- `0x0190` `CMSG_QUESTGIVER_CANCEL` — empty wowm/ACore candidates; no native endpoint/body contract.
- `0x0193` `CMSG_QUESTLOG_SWAP_QUEST` — matching two-u8 source candidate; no native sender contract.
- `0x019A` `SMSG_QUESTUPDATE_ADD_ITEM` — native literal/handler review finds no body path. ACore's zero-write is insufficient to establish a build-12340 client body; lower-priority source conflicts remain recorded in the evidence dossier.

Exact literal-hit dispositions, per-source findings, native ranges and limits are
in [the final evidence dossier](../../docs/evidence/spec-040-review.md). Rows stay
visible in catalog/coverage inventories and are not codecs or empty-body claims.

Reviewed SPEC-071 catalog-only disposition: `0x0489` `CMSG_START_QUEST` remains
in the audit/coverage union, but no native client sender/body path was found;
the native header alias is `CMSG_QUERY_QUEST_COMPLETION_NPCS`, AzerothCore is
`STATUS_NEVER/Handle_NULL`, and pinned wowm has no declaration. Treat it as
nonblocking for build 12340, not as an empty-body codec or proof of universal
nonexistence. See [SPEC-071 quest review](../../docs/evidence/spec-071-quest-review.md).

All rows now have final dispositions; admitted directions have typed codecs and
independent fixtures, and catalog-only rows have bounded evidence records. Source
conflicts and native trace limits remain explicit in the dossier and oracle
records; do not upgrade them into protocol claims. Do not declare compatibility
from round trips or opaque forwarding. SPEC-040 is archived after current quality gates, coverage status, and fixture links are verified.

## Source-layout candidate appendix

Field order below is a research baseline, not an unchecked adoption of oracle
behavior. Scalars are little-endian unless framing/field evidence says
otherwise. `mask predicate` retains the source selector names; review whether
it tests any/all bits and its branch precedence. Optional tails and self-size
coverage require field-specific review. Specialized types and nested records
are indexed in [WIRE-TYPES.md](../WIRE-TYPES.md). Source constants/ranges are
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
[SPEC-070 native review](../../docs/evidence/spec-070-native-review.md).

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
item_requirements: QuestRequiredItem[6]  # each item_id:u32 + item_count:u32
objective_texts: CString<NUL>[4]
```

Native `QuestCache__Unpack` and AzerothCore
`PlayerMenu::SendQuestQueryResponse` establish six required-item pairs with no
display-ID word, immediately followed by four objective-text strings. Their
48-byte array overrides the pinned wow_messages generated three-word shared
record in this message only. Questgiver dialog requirement/reward records and
`QuestGiverReward` remain three-word records. The other fixed arrays have no
count prefixes; hidden-reward policy zeroes fixed fields only. See
[SPEC-070 native review](../../docs/evidence/spec-070-native-review.md) and
[ORACLE-040-QUEST-QUERY-ITEM-WIDTH](../KNOWN-ORACLE-BUGS.md#oracle-040-quest-query-item-width-quest-objective-items-are-pairs).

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
[SPEC-070 native review](../../docs/evidence/spec-070-native-review.md).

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
[SPEC-070 native review](../../docs/evidence/spec-070-native-review.md).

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
[SPEC-070 native review](../../docs/evidence/spec-070-native-review.md).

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
See [SPEC-070 native review](../../docs/evidence/spec-070-native-review.md).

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
[SPEC-070 native review](../../docs/evidence/spec-070-native-review.md).

### `CMSG_QUESTGIVER_QUEST_AUTOLAUNCH` (C→S)

No body codec admitted. wowm/generated and AzerothCore contain empty-body
candidates, but indexed native reports contain no sender/registration trace;
that does not prove universal absence. The isolated `0x0187` immediate is in an
unrelated error-display path, not packet construction. Preserve catalog
metadata; do not claim empty-body validity. See [SPEC-040 evidence
checkpoint](../../docs/evidence/spec-040-review.md).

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
[SPEC-070 review](../../docs/evidence/spec-070-native-review.md).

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
[SPEC-070 native review](../../docs/evidence/spec-070-native-review.md).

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
[SPEC-070 native review](../../docs/evidence/spec-070-native-review.md).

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

wowdecomp's `OnQuestGiverRequestItems` body at `0x006D08F0` and AzerothCore
`PlayerMenu::SendQuestGiverRequestItems` (`GossipDef.cpp:752–840`) agree on this
field layout. Native table selects that reader from unregistered slot `0x018A`,
while registered `0x018B` returns without reads. SPEC-071's bounded
user-approved source-consensus exception accepts the layout for `0x018B` without
claiming native opcode/body association. The shared reader uses signed loop
branches; high-bit counts skip item records. Reader buffer sizes are not protocol
limits. The codec preserves raw count/words and checks count feasibility before
allocation. Independent zero-, one-record, high-bit-count, and maximum-positive-
count fixtures test it; native EOF policy remains unproven. See
[full source review](../../docs/evidence/spec-071-quest-review.md).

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
[SPEC-070 native review](../../docs/evidence/spec-070-native-review.md).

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

wowdecomp's `OnQuestGiverOfferReward` reader at `0x006D0AB0` and pinned
AzerothCore `PlayerMenu::SendQuestGiverOfferReward`, `GossipDef.cpp:647–749`,
write/read this body in the declared order. Native table selects the reader from
unregistered slot `0x018C`; registered `0x018D` returns without reads. SPEC-071's
bounded user-approved source-consensus exception accepts this body for `0x018D`
without claiming native opcode/body association. Its four-emote data bound is
not a codec count cap. See [SPEC-071 quest review](../../docs/evidence/spec-071-quest-review.md).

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
[SPEC-070 native review](../../docs/evidence/spec-070-native-review.md).

### `SMSG_QUESTGIVER_QUEST_INVALID` (S→C)

Codec `SmsgQuestgiverQuestInvalid` in
`src/world/messages/quest/invalid.rs` preserves raw u32 reason word. wowdecomp
and ACore agree on a one-u32 body; native table selects that reader from
unregistered slot `0x018E`, while registered `0x018F` returns without reads.
SPEC-071's bounded user-approved source-consensus exception accepts the layout
without claiming native opcode/body association. Generated enum narrowing is
documented in [ORACLE-040](../KNOWN-ORACLE-BUGS.md#oracle-040-quest-failed-raw-reason)
and [quest evidence review](../../docs/evidence/spec-071-quest-review.md).

Fixtures `S040-018F-SC-QUEST-INVALID-ZERO/RAW/MAX`; test
`questgiver_invalid_preserves_raw_reason_word`.

```text
reason: raw u32
```

### `CMSG_QUESTGIVER_CANCEL` (C→S)

No body codec admitted. AzerothCore handler and wowm/generated codec provide
empty-body candidates, but indexed native reports contain no sender trace; that
does not prove universal absence. No empty-body fixture is retained as an
accepted expectation. See
[SPEC-040 evidence checkpoint](../../docs/evidence/spec-040-review.md).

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

Despite the symbolic name and source-shaped 24-byte candidate, native registered
opcode `0x0191` routes to `0x006CDA70`, which reads quest ID plus raw
failure-reason u32. wowdecomp's body at that address agrees, although its
reconstructed switch assigns the leaf to `0x0192`; ACore/wowm six-u32 layout is
not used for `0x0191`. Runtime codec follows the native 8-byte route. See
[ORACLE-040](../KNOWN-ORACLE-BUGS.md#oracle-040-quest-failed-raw-reason) and
[SPEC-071 quest review](../../docs/evidence/spec-071-quest-review.md).

### `SMSG_QUESTGIVER_QUEST_FAILED` (S→C)

Codec `SmsgQuestgiverQuestFailed` in
`src/world/messages/quest/failure.rs` preserves quest ID and failure reason as
raw u32 values. wowdecomp and ACore establish a two-word body for source opcode
`0x0192`; native routes that reader from registered opcode `0x0191`, while
registered `0x0192` returns without reads. SPEC-071's bounded user-approved
source-consensus exception accepts the body for `0x0192` without claiming native
association. wowm's reason enum omits ACore-listed values. See
[ORACLE-040-QUEST-FAILED-RAW-REASON](../KNOWN-ORACLE-BUGS.md#oracle-040-quest-failed-raw-reason)
and [quest evidence review](../../docs/evidence/spec-071-quest-review.md).

Fixtures `S040-0192-SC-QUEST-FAILED-ZERO/MAX/RAW-REASON`; test
`questgiver_failed_preserves_unknown_raw_reason_word`.

```text
quest_id: u32
reason: raw u32
```

### `CMSG_QUESTLOG_SWAP_QUEST` (C→S)

wowm and AzerothCore declare two raw u8 slot values. Complete native literal
review finds five references, all UI error/event, source-line, or object-pointer
uses; no native sender/body contract is established. No codec or body fixture
is exposed. Final bounded disposition: reviewed catalog-only/nonblocking. See
[final evidence dossier](../../docs/evidence/spec-040-review.md).

### `SMSG_QUESTLOG_FULL` (S→C)

Opcode `0x0195` carries a valid empty body. Native registration dispatches it to
`OnQuestGiverEvent`; selector 8 calls `CGGameUI__DisplayError(0xA6)` and reads
no body fields. wowdecomp's quest dispatch also displays the error, AzerothCore
sends its zero-field `QuestLogFull` packet, and pinned wowm declares an empty
body. The codec enforces complete-body input; native trailing-byte behavior
remains untraced. This is an ordinary empty-body codec, not a catalog-only row
or bounded evidence exception. See [final evidence dossier](../../docs/evidence/spec-040-review.md).

### `SMSG_QUESTUPDATE_FAILED` (S→C)

Provisional codec `SmsgQuestUpdateFailed` in
`src/world/messages/quest/update_failed.rs` carries one raw u32 quest ID.
Native `OnQuestUpdate` consumes that word; wowm/generated codec agrees, but no
matching AzerothCore sender was found. See [quest evidence review](../../docs/evidence/spec-071-quest-review.md).

Fixtures `S040-0196-SC-QUEST-UPDATE-FAILED-ZERO/RAW/MAX`; test
`quest_update_failed_preserves_raw_quest_id`.

```text
quest_id: raw u32
```

### `SMSG_QUESTUPDATE_FAILEDTIMER` (S→C)

Provisional codec `SmsgQuestUpdateFailedTimer` in
`src/world/messages/quest/failed_timer.rs` carries one raw u32 quest ID.
Native `OnQuestUpdate`, AzerothCore writer, and wowm/generated codec agree.
See [quest evidence review](../../docs/evidence/spec-071-quest-review.md).

Fixtures `S040-0197-SC-QUEST-FAILED-TIMER-ZERO/RAW/MAX`; test
`quest_update_failed_timer_preserves_raw_quest_id`.

```text
quest_id: raw u32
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
[SPEC-070 native review](../../docs/evidence/spec-070-native-review.md).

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
[SPEC-070 native review](../../docs/evidence/spec-070-native-review.md).

### `SMSG_QUESTUPDATE_ADD_ITEM` (S→C)

Native review finds no `0x019A` message-handler registration or body reader;
`OnQuestUpdate` routes `0x0196`–`0x0199` and `0x046F`. The literal at
`0x006B08E2` calls `CGGameUI__DisplayError(0x19A)` in
`ClientConnection__HandleLogoutResponse`. AzerothCore's zero-byte writer
conflicts with wowm's two-u32 declaration. Neither source candidate is native
wire evidence. Final bounded disposition: reviewed catalog-only/nonblocking;
no codec or guessed fixture. See [final evidence dossier](../../docs/evidence/spec-040-review.md).

### `CMSG_QUEST_CONFIRM_ACCEPT` (C→S)

`CmsgQuestConfirmAccept` in `src/world/messages/quest/confirm_accept.rs` is
one raw u32 quest ID, 4 bytes. Native `Script_ConfirmAcceptQuest`
(`0x0058C910`) puts pending quest ID after opcode `0x019B` and sends; CDataStore
`Put(uint32_t)` writes four bytes. AzerothCore
`QuestConfirmAcceptClient::Read` and pinned wowm agree. Independent fixture
`S040-019B-CS-QUEST-CONFIRM-ACCEPT`; test
`confirm_accept_push_party_and_directional_push_results_match_native_bodies`.

### `SMSG_QUEST_CONFIRM_ACCEPT` (S→C)

`SmsgQuestConfirmAccept` in `confirm_accept.rs` reads u32 quest ID, NUL-
terminated title bytes, then full u64 GUID. Native registered reader
`Packet_SMSG_QUEST_CONFIRM_ACCEPT` (`0x006CBC50`) and AzerothCore writer agree
with wowm. Native handler passes `0x400` at `0x006CBC71` to `GetString`
(`0x0047B480`); helper advances read position beyond datastore when bound
exhausts without NUL. NUL must fit within 1024 bytes, so codec enforces 1023
maximum title-content bytes. Do not impose wow_messages generated UTF-8 or its
268-byte maximum. Trace proves terminator consumption, not EOF policy. Independent fixture
`S040-019C-SC-QUEST-CONFIRM-ACCEPT` includes non-UTF8 title bytes; tests cover
all strict prefixes/trailing bytes and 1023/1024-byte title boundaries.

### `CMSG_PUSHQUESTTOPARTY` (C→S)

`CmsgPushQuestToParty` in `src/world/messages/quest/push_to_party.rs` is one
raw u32 quest ID, 4 bytes. Native `CGPlayer_C::PushQuestToParty`
(`0x006D4F00`) puts opcode `0x019D`, quest ID, and sends; CDataStore's u32
writer establishes width. AzerothCore reader and wowm agree. Independent
fixture `S040-019D-CS-PUSH-QUEST-TO-PARTY`; same focused test above checks
strict prefixes and trailing bytes.

### `CMSG_QUEST_POI_QUERY` (C→S)

Provisional codec `CmsgQuestPoiQuery` in
`src/world/messages/quest/poi_query.rs` encodes u32 count plus ordered raw u32
quest IDs. ACore reader and wowm agree; native sender is unproven. ACore's
25-quest application cap is not a wire limit. Decoder validates count
feasibility before allocation. See [quest evidence review](../../docs/evidence/spec-071-quest-review.md).

Fixtures `S040-01E3-CS-QUEST-POI-QUERY-EMPTY/DUPLICATES` and
`S040-01E3-CS-QUEST-POI-QUERY-COUNT-MAX-NO-IDS`; tests
`quest_poi_query_preserves_counted_raw_ids_and_duplicates` and
`quest_poi_query_checks_count_feasibility_before_allocation`.

```text
count: u32
quest_ids: u32[count]
```

### `SMSG_QUEST_POI_QUERY_RESPONSE` (S→C)

Provisional codec `SmsgQuestPoiQueryResponse` and records `QuestPoiList`,
`QuestPoi`, and `QuestPoiPoint` in
`src/world/messages/quest/poi_response.rs` decode nested quest, POI, and point
counts. Native reader, ACore writer, and wowm agree on layout. Raw map/objective/
unknown/coordinate words remain unfiltered. All nested counts are checked for
feasibility before reservation. See [quest evidence review](../../docs/evidence/spec-071-quest-review.md).

Fixtures `S040-01E4-SC-QUEST-POI-RESPONSE-EMPTY/EMPTY-LIST/SINGLE-TWO-POINTS/MIXED-NESTING`
and per-level count-max infeasible fixtures; tests
`quest_poi_response_matches_nested_counted_layouts` and
`quest_poi_response_rejects_infeasible_nested_counts_before_allocation`.

```text
quest_count: u32
quests: { quest_id: u32, poi_count: u32, pois: Poi[poi_count] }[quest_count]
Poi: seven raw u32 words + point_count: u32 + (x: u32, y: u32)[point_count]
```

### `SMSG_QUEST_FORCE_REMOVE` (S→C)

Provisional codec `SmsgQuestForceRemove` in
`src/world/messages/quest/force_remove.rs` reads and writes one raw u32 quest
ID. Native handler and wowm agree; AzerothCore catalog comment also lists a u32
quest ID, but no server writer was found. Native EOF remains unproven. See
[quest evidence review](../../docs/evidence/spec-071-quest-review.md).

Fixtures `S040-021E-SC-QUEST-FORCE-REMOVE-ZERO/RAW/MAX`; test
`quest_force_remove_preserves_raw_u32_and_exact_four_byte_body`.

### `MSG_QUEST_PUSH_RESULT` (C↔S)

Direction-specific codecs in `src/world/messages/quest/push_result.rs`:

```text
C→S: guid: u64, quest_id: u32, result: u8       # 13 bytes
S→C: guid: u64, result: u8                      # 9 bytes
```

Native client senders at `CGQuestInfo::QuestGiverFinished` (`0x0058CA70`) and
`CGPlayer_C` quest response code serialize the 13-byte form. Native registered
server-to-client handler `Packet_Group_9` routes `0x0276` to the
`OnPlayerEvent` path, which reads only full GUID and result octet. AzerothCore
separates 13-byte `QuestPushResultClient::Read` and 9-byte `QuestPushResult::Write`.
Pinned wowm Wrath's shared bidirectional message omits the client-only quest ID;
that body matches S→C only. Preserve arbitrary result octets instead of
narrowing to source enums. Independent fixtures
`S040-0276-CS-QUEST-PUSH-RESULT` and `S040-0276-SC-QUEST-PUSH-RESULT`; tests
cover exact bytes, lengths, strict prefixes and trailing bytes.

### `CMSG_QUESTGIVER_STATUS_MULTIPLE_QUERY` (C→S)

Provisional codec `CmsgQuestgiverStatusMultipleQuery` in
`src/world/messages/quest/status_multiple_query.rs` has empty body. ACore
handler and wowm agree; native sender path remains unproven. See
[quest evidence review](../../docs/evidence/spec-071-quest-review.md).

Fixture `S040-0417-CS-QUESTGIVER-STATUS-MULTIPLE-QUERY-EMPTY`; test
`questgiver_status_multiple_query_matches_empty_fixture`.

```text
(empty body)
```

### `SMSG_QUESTGIVER_STATUS_MULTIPLE` (S→C)

Provisional codec `SmsgQuestgiverStatusMultiple` and raw record
`QuestGiverStatusReport` in `src/world/messages/quest/status_multiple.rs` encode
u32 count plus full-GUID/u8 records. ACore and wowm agree; cached native reader
shape is compatible, but opcode-to-leaf association remains unresolved. The
codec preserves status octets and imposes no application count cap. See
[quest evidence review](../../docs/evidence/spec-071-quest-review.md).

Fixtures `S040-0418-SC-QUESTGIVER-STATUS-MULTIPLE-EMPTY/SINGLE-RAW/RECORDS` and
`S040-0418-SC-QUESTGIVER-STATUS-MULTIPLE-COUNT-MAX-NO-RECORDS`; tests
`questgiver_status_multiple_matches_counted_guid_octet_records` and
`questgiver_status_multiple_checks_count_feasibility_before_allocation`.

```text
count: u32
statuses: { npc: full Guid<u64>, raw status: u8 }[count]
```

### `CMSG_QUERY_QUESTS_COMPLETED` (C→S)

Provisional codec `CmsgQueryQuestsCompleted` in
`src/world/messages/quest/completed_query.rs` has empty body. ACore handler and
wowm agree; native sender path is unproven. See
[quest evidence review](../../docs/evidence/spec-071-quest-review.md).

Fixture `S040-0500-CS-QUERY-QUESTS-COMPLETED-EMPTY`; test
`completed_quests_query_matches_empty_body_fixture`.

```text
(empty body)
```

### `SMSG_QUERY_QUESTS_COMPLETED_RESPONSE` (S→C)

Provisional codec `SmsgQueryQuestsCompletedResponse` in
`src/world/messages/quest/completed_response.rs` encodes u32 count followed by
raw u32 quest IDs. Native reader, ACore writer, and wowm agree. Decoder checks
count feasibility before allocation. See
[quest evidence review](../../docs/evidence/spec-071-quest-review.md).

Fixtures `S040-0501-SC-QUERY-QUESTS-COMPLETED-EMPTY/IDS` and
`S040-0501-SC-QUERY-QUESTS-COMPLETED-COUNT-MAX-NO-IDS`; tests
`completed_quests_response_preserves_counted_raw_ids` and
`completed_quests_response_checks_count_before_allocation`.

```text
count: u32
quest_ids: u32[count]
```
