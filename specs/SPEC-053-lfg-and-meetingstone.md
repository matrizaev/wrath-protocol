# SPEC-053: Looking-for-group and meetingstone messages

Status: unimplemented.

**Planning/evidence status:** source-backed candidate contracts and explicit
blocking research obligations; not a claim of completed compatibility.

Prerequisites: [SPEC-052](implemented/SPEC-052-arena-teams-and-commentator.md). Numeric implementation order still applies.

## Goal

Cover Wrath dungeon-finder roles/proposals/queue/rewards/boot/teleport/lock data and retained meetingstone forms.

## Scope

Own the following 28 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x01FF` | `SMSG_LFG_PLAYER_REWARD` | S→C | gt-layout |
| `0x0293` | `SMSG_LFG_OFFER_CONTINUE` | S→C | gt-layout |
| `0x0296` | `CMSG_LFG_GET_STATUS` | C→S | gt-layout |
| `0x02BB` | `SMSG_LFG_ROLE_CHOSEN` | S→C | gt-layout |
| `0x035C` | `CMSG_LFG_JOIN` | C→S | gt-layout |
| `0x035D` | `CMSG_LFG_LEAVE` | C→S | gt-layout |
| `0x035E` | `CMSG_SEARCH_LFG_JOIN` | C→S | gt-layout |
| `0x035F` | `CMSG_SEARCH_LFG_LEAVE` | C→S | gt-layout |
| `0x0360` | `SMSG_UPDATE_LFG_LIST` | S→C | gt-layout |
| `0x0361` | `SMSG_LFG_PROPOSAL_UPDATE` | S→C | gt-layout |
| `0x0362` | `CMSG_LFG_PROPOSAL_RESULT` | C→S | gt-layout |
| `0x0363` | `SMSG_LFG_ROLE_CHECK_UPDATE` | S→C | gt-layout |
| `0x0364` | `SMSG_LFG_JOIN_RESULT` | S→C | gt-layout |
| `0x0365` | `SMSG_LFG_QUEUE_STATUS` | S→C | gt-layout |
| `0x0366` | `CMSG_SET_LFG_COMMENT` | C→S | gt-layout |
| `0x0367` | `SMSG_LFG_UPDATE_PLAYER` | S→C | gt-layout |
| `0x0368` | `SMSG_LFG_UPDATE_PARTY` | S→C | gt-layout |
| `0x0369` | `SMSG_LFG_UPDATE_SEARCH` | S→C | gt-layout |
| `0x036A` | `CMSG_LFG_SET_ROLES` | C→S | gt-layout |
| `0x036B` | `CMSG_LFG_SET_NEEDS` | C→S | catalog-only |
| `0x036C` | `CMSG_LFG_SET_BOOT_VOTE` | C→S | gt-layout |
| `0x036D` | `SMSG_LFG_BOOT_PROPOSAL_UPDATE` | S→C | gt-layout |
| `0x036E` | `CMSG_LFD_PLAYER_LOCK_INFO_REQUEST` | C→S | gt-layout |
| `0x036F` | `SMSG_LFG_PLAYER_INFO` | S→C | gt-layout |
| `0x0372` | `SMSG_LFG_PARTY_INFO` | S→C | gt-layout |
| `0x0398` | `SMSG_LFG_DISABLED` | S→C | gt-layout |
| `0x03C5` | `SMSG_KICK_REASON` | S→C | gt-layout |
| `0x0515` | `SMSG_OPEN_LFG_DUNGEON_FINDER` | S→C | catalog-only |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Role masks, dungeon-entry flags and LFG update/proposal states independently select player/dungeon/reward/queue/lock/result fields with exact count widths and optional strings.
- Proposal and boot/vote messages retain player GUID/status/role/answer arrays. Reward/lock-info records include every Wrath item/currency/quest/dungeon field rather than a generic result code.
- Meetingstone/LFM/older LFG catalog slots stay inventoried; prove their native applicability or exact layouts before reuse of an older version.
- No matchmaking, role validation, vote threshold, dungeon eligibility, teleport permission or reward calculation.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Freeze all LFG update/proposal state branches, mixed role masks, multi-player locks and several dungeon/reward entries.
- Test empty/maximal count fields, boot answers, successful/failed teleports and distinct client/server role checks.
- Regression: absent optional queue/reward data is not equivalent to present zero-valued records.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `src/server/game/Handlers/LFGHandler.cpp`
- `src/server/game/DungeonFinding`
- `src/server/game/Server/Packets/LFGPackets.cpp`

Blocking rows (2):

- `0x036B` `CMSG_LFG_SET_NEEDS` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0515` `SMSG_OPEN_LFG_DUNGEON_FINDER` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.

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

### `SMSG_LFG_PLAYER_REWARD` (S→C declaration)

Definition: `wow_message_parser/wowm/world/lfg/smsg_lfg_player_reward.wowm:1–17`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_lfg_player_reward.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
random_dungeon_entry: u32
dungeon_finished_entry: u32
done: Bool<u8>
unknown1: u32
money_reward: Gold
experience_reward: u32
unknown2: u32
unknown3: u32
amount_of_rewards: u8; count/length for rewards
rewards: QuestGiverReward[amount_of_rewards]
```

### `SMSG_LFG_OFFER_CONTINUE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/lfg/smsg_lfg_offer_continue.wowm:1–5`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_lfg_offer_continue.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
dungeon_entry: u32
```

### `CMSG_LFG_GET_STATUS` (C→S declaration)

Definition: `wow_message_parser/wowm/world/lfg/cmsg_lfg_get_status.wowm:3–4`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_lfg_get_status.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `SMSG_LFG_ROLE_CHOSEN` (S→C declaration)

Definition: `wow_message_parser/wowm/world/lfg/smsg_lfg_role_chosen.wowm:1–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_lfg_role_chosen.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
ready: Bool<u8>
roles: u32
```

### `CMSG_LFG_JOIN` (C→S declaration)

Definition: `wow_message_parser/wowm/world/lfg/cmsg_lfg_join.wowm:1–12`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_lfg_join.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
roles: u32
no_partial_clear: Bool<u8>
achievements: Bool<u8>
amount_of_slots: u8; count/length for slots
slots: u32[amount_of_slots]
amount_of_needs: u8; count/length for needs
needs: u8[amount_of_needs]
comment: CString<NUL>
```

### `CMSG_LFG_LEAVE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/lfg/cmsg_lfg_leave.wowm:1–3`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_lfg_leave.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `CMSG_SEARCH_LFG_JOIN` (C→S declaration)

Definition: `wow_message_parser/wowm/world/lfg/cmsg_search_lfg_join.wowm:1–5`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_search_lfg_join.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
dungeon_id: u32
```

### `CMSG_SEARCH_LFG_LEAVE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/lfg/cmsg_search_lfg_leave.wowm:1–5`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_search_lfg_leave.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
dungeon_id: u32
```

### `SMSG_UPDATE_LFG_LIST` (S→C declaration)

Definition: `wow_message_parser/wowm/world/lfg/smsg_update_lfg_list.wowm:107–125`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_update_lfg_list.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
lfg_type: LfgType<u32; numeric catalog>
dungeon_id: u32
update_type: LfgListUpdateType<u8; numeric catalog>
if selector(update_type; PARTIAL):
    amount_of_deleted_guids: u32; count/length for deleted_guids
    deleted_guids: Guid<u64>[amount_of_deleted_guids]
amount_of_groups: u32; count/length for groups
unknown1: u32
groups: LfgListGroup[amount_of_groups]
amount_of_players: u32; count/length for players
unknown2: u32
players: LfgListPlayer[amount_of_players]
```

### `SMSG_LFG_PROPOSAL_UPDATE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/lfg/smsg_lfg_proposal_update.wowm:1–11`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_lfg_proposal_update.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
dungeon_id: u32
proposal_state: u8
proposal_id: u32
encounters_finished_mask: u32
silent: u8
amount_of_proposals: u8; count/length for proposals
proposals: LfgProposal[amount_of_proposals]
```

### `CMSG_LFG_PROPOSAL_RESULT` (C→S declaration)

Definition: `wow_message_parser/wowm/world/lfg/cmsg_lfg_proposal_result.wowm:1–6`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_lfg_proposal_result.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
proposal_id: u32
accept_join: Bool<u8>
```

### `SMSG_LFG_ROLE_CHECK_UPDATE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/lfg/smsg_lfg_role_check_update.wowm:1–11`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_lfg_role_check_update.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
rolecheck_state: u32
rolecheck_initializing: u8
amount_of_dungeon_entries: u8; count/length for dungeon_entries
dungeon_entries: u32[amount_of_dungeon_entries]
amount_of_roles: u8; count/length for roles
roles: LfgRole[amount_of_roles]
```

### `SMSG_LFG_JOIN_RESULT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/lfg/smsg_lfg_join_result.wowm:1–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_lfg_join_result.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
result: u32
state: u32
players: LfgJoinPlayer[*payload remainder]
```

### `SMSG_LFG_QUEUE_STATUS` (S→C declaration)

Definition: `wow_message_parser/wowm/world/lfg/smsg_lfg_queue_status.wowm:1–14`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_lfg_queue_status.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
dungeon: u32
average_wait_time: i32
wait_time: i32
wait_time_tank: i32
wait_time_healer: i32
wait_time_dps: i32
tanks_needed: u8
healers_needed: u8
dps_needed: u8
queue_time: u32
```

### `CMSG_SET_LFG_COMMENT` (C→S declaration)

Definition: `wow_message_parser/wowm/world/lfg/cmsg_set_lfg_comment.wowm:1–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
comment: CString<NUL>
```

### `SMSG_LFG_UPDATE_PLAYER` (S→C declaration)

Definition: `wow_message_parser/wowm/world/lfg/smsg_lfg_update_player.wowm:27–40`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_lfg_update_player.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
update_type: LfgUpdateType<u8; numeric catalog>
join_status: LfgJoinStatus<u8; numeric catalog>
if selector(join_status; JOINED):
    queued: u8
    no_partial_clear: u8
    achievements: u8
    amount_of_dungeons: u8; count/length for dungeons
    dungeons: u32[amount_of_dungeons]
    comment: CString<NUL>
```

### `SMSG_LFG_UPDATE_PARTY` (S→C declaration)

Definition: `wow_message_parser/wowm/world/lfg/smsg_lfg_update_party.wowm:1–15`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_lfg_update_party.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
update_type: LfgUpdateType<u8; numeric catalog>
join_status: LfgJoinStatus<u8; numeric catalog>
if selector(join_status; JOINED):
    joined: u8
    queued: u8
    no_partial_clear: u8
    achievements: u8
    amount_of_dungeons: u8; count/length for dungeons
    dungeons: u32[amount_of_dungeons]
    comment: CString<NUL>
```

### `SMSG_LFG_UPDATE_SEARCH` (S→C declaration)

Definition: `wow_message_parser/wowm/world/lfg/smsg_lfg_update_search.wowm:1–5`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_lfg_update_search.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
in_lfg_queue: Bool<u8>
```

### `CMSG_LFG_SET_ROLES` (C→S declaration)

Definition: `wow_message_parser/wowm/world/lfg/cmsg_lfg_set_roles.wowm:1–5`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_lfg_set_roles.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
roles: u8
```

### `CMSG_LFG_SET_BOOT_VOTE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/lfg/cmsg_lfg_set_boot_vote.wowm:1–5`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_lfg_set_boot_vote.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
agree_to_kick_player: Bool<u8>
```

### `SMSG_LFG_BOOT_PROPOSAL_UPDATE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/lfg/smsg_lfg_boot_proposal_update.wowm:1–13`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_lfg_boot_proposal_update.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
vote_in_progress: Bool<u8>
did_vote: Bool<u8>
agreed_with_kick: Bool<u8>
victim: Guid<u64>
total_votes: u32
votes_agree: u32
time_left: Seconds
votes_needed: u32
reason: CString<NUL>
```

### `CMSG_LFD_PLAYER_LOCK_INFO_REQUEST` (C→S declaration)

Definition: `wow_message_parser/wowm/world/lfg/cmsg_lfg_player_lock_info_request.wowm:3–4`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_lfd_player_lock_info_request.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `SMSG_LFG_PLAYER_INFO` (S→C declaration)

Definition: `wow_message_parser/wowm/world/lfg/smsg_lfg_player_info.wowm:22–29`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_lfg_player_info.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
amount_of_available_dungeons: u8; count/length for available_dungeons
available_dungeons: LfgAvailableDungeon[amount_of_available_dungeons]
amount_of_locked_dungeons: u8; count/length for locked_dungeons
locked_dungeons: LfgJoinLockedDungeon[amount_of_locked_dungeons]
```

### `SMSG_LFG_PARTY_INFO` (S→C declaration)

Definition: `wow_message_parser/wowm/world/lfg/smsg_lfg_party_info.wowm:9–14`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_lfg_party_info.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
amount_of_infos: u8; count/length for infos
infos: LfgPartyInfo[amount_of_infos]
```

### `SMSG_LFG_DISABLED` (S→C declaration)

Definition: `wow_message_parser/wowm/world/lfg/smsg_lfg_disabled.wowm:1–3`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `SMSG_KICK_REASON` (S→C declaration)

Definition: `wow_message_parser/wowm/world/lfg/smsg_kick_reason.wowm:10–15`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_kick_reason.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
reason: u8
text: CString<NUL>
```
