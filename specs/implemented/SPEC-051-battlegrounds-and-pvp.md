# SPEC-051: Battlegrounds and PvP

Status: implemented; ready for independent review.

**Delivery:** 35 codec-bearing slots / 38 admitted directional codecs and 12
reviewed catalog-only/nonblocking slots. All 47 owned catalog rows have final
per-row dispositions. `0x046F` uses the 12-byte three-word body emitted by
wowm/AzerothCore and required by wow_messages. Native client consumes the first
two words only; native suffix handling remains unproven.

Prerequisites: [SPEC-050](SPEC-050-progression-and-reputation.md). Numeric implementation order was followed.

## Goal

Cover battleground queues/status/list/port/log/objectives, battlefield-manager control and PvP metadata.

## Scope

Own the following 47 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x014B` | `SMSG_BATTLEFIELD_PORT_DENIED` | S→C | native-reviewed active empty handler |
| `0x0170` | `SMSG_REMOVED_FROM_PVP_QUEUE` | S→C | native-reviewed u32 body |
| `0x023C` | `CMSG_BATTLEFIELD_LIST` | C→S | native-reviewed; see dossier |
| `0x023D` | `SMSG_BATTLEFIELD_LIST` | S→C | native-reviewed; see dossier |
| `0x023E` | `CMSG_BATTLEFIELD_JOIN` | catalog-only; no build-12340 endpoint | reviewed catalog-only/nonblocking |
| `0x0253` | `CMSG_TOGGLE_PVP` | C→S | native-reviewed; see dossier |
| `0x028B` | `CMSG_SET_PVP_TITLE` | catalog-only; no build-12340 sender | reviewed catalog-only/nonblocking |
| `0x028C` | `SMSG_PVP_CREDIT` | S→C | native-reviewed; see dossier |
| `0x02D3` | `CMSG_BATTLEFIELD_STATUS` | C→S | native-reviewed empty sender |
| `0x02D4` | `SMSG_BATTLEFIELD_STATUS` | S→C | native-reviewed; see dossier |
| `0x02D5` | `CMSG_BATTLEFIELD_PORT` | C→S | native-reviewed; see dossier |
| `0x02D6` | `MSG_INSPECT_HONOR_STATS` | C↔S | native-reviewed both directions |
| `0x02D7` | `CMSG_BATTLEMASTER_HELLO` | C→S | native-reviewed; see dossier |
| `0x02E0` | `MSG_PVP_LOG_DATA` | C↔S | native-reviewed both directions |
| `0x02E1` | `CMSG_LEAVE_BATTLEFIELD` | C→S | native-reviewed; see dossier |
| `0x02E3` | `CMSG_AREA_SPIRIT_HEALER_QUEUE` | C→S | native-reviewed; see dossier |
| `0x02E4` | `SMSG_AREA_SPIRIT_HEALER_TIME` | S→C | native-reviewed; see dossier |
| `0x02E9` | `MSG_BATTLEGROUND_PLAYER_POSITIONS` | C↔S | native-reviewed both directions |
| `0x02EC` | `SMSG_BATTLEGROUND_PLAYER_JOINED` | S→C | native-reviewed; see dossier |
| `0x02ED` | `SMSG_BATTLEGROUND_PLAYER_LEFT` | S→C | native-reviewed; see dossier |
| `0x02EE` | `CMSG_BATTLEMASTER_JOIN` | C→S | native-reviewed; see dossier |
| `0x0358` | `CMSG_BATTLEMASTER_JOIN_ARENA` | C→S | native-reviewed; see dossier |
| `0x038A` | `SMSG_JOINED_BATTLEGROUND_QUEUE` | no native receiver or sender | reviewed catalog-only/nonblocking |
| `0x03E4` | `CMSG_REPORT_PVP_AFK` | C→S | native-reviewed; see dossier |
| `0x03E5` | `SMSG_REPORT_PVP_AFK_RESULT` | S→C | native-reviewed active handler |
| `0x046F` | `SMSG_QUESTUPDATE_ADD_PVP_KILL` | S→C | native consumes quest ID and kill count; wowm/AzerothCore emit third required-count word; codec models full 12-byte body |
| `0x04A6` | `SMSG_BATTLEGROUND_INFO_THROTTLED` | S→C | native-reviewed active empty handler |
| `0x04DB` | `CMSG_PVP_QUEUE_STATS_REQUEST` | no native sender | reviewed catalog-only/nonblocking |
| `0x04DC` | `SMSG_PVP_QUEUE_STATS` | no native handler or sender | reviewed catalog-only/nonblocking |
| `0x04DE` | `SMSG_BATTLEFIELD_MGR_ENTRY_INVITE` | S→C | native-reviewed; see dossier |
| `0x04DF` | `CMSG_BATTLEFIELD_MGR_ENTRY_INVITE_RESPONSE` | C→S | native-reviewed; see dossier |
| `0x04E0` | `SMSG_BATTLEFIELD_MGR_ENTERED` | S→C | native-reviewed; see dossier |
| `0x04E1` | `SMSG_BATTLEFIELD_MGR_QUEUE_INVITE` | S→C | native-reviewed; see dossier |
| `0x04E2` | `CMSG_BATTLEFIELD_MGR_QUEUE_INVITE_RESPONSE` | C→S | native-reviewed; see dossier |
| `0x04E3` | `CMSG_BATTLEFIELD_MGR_QUEUE_REQUEST` | C→S | native-reviewed sender; no A handler body |
| `0x04E4` | `SMSG_BATTLEFIELD_MGR_QUEUE_REQUEST_RESPONSE` | S→C | native-reviewed; see dossier |
| `0x04E5` | `SMSG_BATTLEFIELD_MGR_EJECT_PENDING` | S→C | native-reviewed; see dossier |
| `0x04E6` | `SMSG_BATTLEFIELD_MGR_EJECTED` | S→C | native-reviewed; see dossier |
| `0x04E7` | `CMSG_BATTLEFIELD_MGR_EXIT_REQUEST` | C→S | native-reviewed; see dossier |
| `0x04E8` | `SMSG_BATTLEFIELD_MGR_STATE_CHANGE` | S→C | native-reviewed; see dossier |
| `0x04E9` | `CMSG_BATTLEFIELD_MANAGER_ADVANCE_STATE` | no native sender | reviewed catalog-only/nonblocking |
| `0x04EA` | `CMSG_BATTLEFIELD_MANAGER_SET_NEXT_TRANSITION_TIME` | no native sender | reviewed catalog-only/nonblocking |
| `0x0503` | `CMSG_AFK_MONITOR_INFO_REQUEST` | no native sender | reviewed catalog-only/nonblocking |
| `0x0504` | `SMSG_AFK_MONITOR_INFO_RESPONSE` | no native handler or sender | reviewed catalog-only/nonblocking |
| `0x0505` | `CMSG_AFK_MONITOR_INFO_CLEAR` | no native sender | reviewed catalog-only/nonblocking |
| `0x0519` | `CMSG_CLEAR_RANDOM_BG_WIN_TIME` | no native sender | reviewed catalog-only/nonblocking |
| `0x051A` | `CMSG_CLEAR_HOLIDAY_BG_WIN_TIME` | no native endpoint | reviewed catalog-only/nonblocking |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](../CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Battlefield status is selector-dependent: not queued, queued, invited and active forms have distinct map/instance/team/time tails. Do not flatten absent state data into zero-filled structs.
- PvP logs and battleground objectives preserve score/player GUID/count and arena-like conditional fields where the packet itself requires them. Battlefield-manager forms have their own invite/queue/entry/exit structures. The PvP-log score count is `u32`; native initialization allocates 80 score-record pointer slots, while the receiver loops over the declared count without an 80-record check. This codec enforces 80 as a fixed-receiver-storage safety bound, not as an observed native count validation. Arena team names use native `GetString` destinations of 96 bytes including NUL (maximum 95 content bytes); exact caller/helper trace and source comparison are in the [native review](../../docs/evidence/spec-051-review.md#native-arena-team-name-capacity).
- Derived counts must fit wire widths in both `encode_body()` and `encoded_body_len()`; a length query cannot succeed where encoding fails. This includes the `u32` battlefield-instance count and each `u32` PvP objective count. Before allocation or iteration, the teammate-position count must leave the carrier-count word, and each PvP objective count must leave minimum fixed records for every later score.
- `0x046F` is modeled as `quest_id:u32, kill_count:u32, required_count:u32` (`players_slain` in wowm), exactly 12 bytes. wowm, generated wow_messages, and AzerothCore agree on the emitted body. Native consumes the first two words and derives required kills from local quest data; it neither reads the third word nor checks packet end. The codec follows the source-emitted body; native suffix handling remains unproven.
- Admitted AFK reports, healer queue/time, and PvP option/reward codecs preserve raw wire data without running PvP policy. Queue-statistics rows remain reviewed catalog-only and have no codec.
- No matchmaking, eligibility, queue timeout, faction assignment, result scoring or battlefield state machine. Preserve documented unknown fields and bits.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](../CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Independent fixtures for every battlefield-status selector, multiple-instance lists, battleground versus arena-like score tails and manager invites.
- Use multiple player scores with different GUIDs and objective counts; test zero counts, raw invite-response octets, AFK result fields and healer timing.
- Named regression: status packet length differs by selector and queue-related timers are distinct words, not interchangeable fields.

## Final evidence and completion status

The final [native review and four-source adjudication](../../docs/evidence/spec-051-review.md)
records the pinned client/disassembly hashes, exact native endpoints and helper
widths, all 47 row dispositions, source conflicts, native EOF limits and fixture
IDs. The [fixture index](../../tests/fixtures/spec_051/README.md) identifies all 48
accepted independent synthetic literals, five malformed count fixtures, one
malformed arena-name decoder fixture, and three named count regressions, plus
a displaced inspect-honor candidate and comparative three-u32 PvP-quest source
literal. Pinned revisions: wow_messages
`c649e09477528a36472f8c05baff60c0fc7db4d6`, AzerothCore
`015976f5298ad374c4e6f8a8d22665946cb4ec32`, and wowdecomp
`b1c71b8bd108823bca952f16c6f83a7ad33b9648`. Exact AzerothCore registration and
body-use locators are in [coverage](../COVERAGE.md); registration alone is not a
wire-validity rule.

The codec suite has 23 public integration tests covering exact bytes, matching
`encoded_body_len()` to literal length for every admitted direction and
conditional fixture, all 38 public opcode constants and directional widths,
all representative strict prefixes and trailing bytes, conditional layouts,
raw selectors, native capacities, count feasibility and arbitrary input.
Malformed count fixtures prove teammate/score suffix feasibility and reject
`u32::MAX` objective counts in both battleground and arena records before
allocation. The arena-name decoder regression rejects 96 content bytes before
NUL, while the maximum-valid case accepts 95. Named count regressions
`teammate_count_requires_carrier_count_before_reserving_records`,
`pvp_objective_count_reserves_later_score_before_allocating_values`, and
`maximum_objective_counts_reject_before_array_allocation` preserve these cases.
Focused tests, nightly formatting, Clippy, all-feature tests/doctests,
warning-denied rustdoc, architecture checks, and `make check` passed locally
after this correction. No packet capture, native execution, hosted CI,
or fuzz assurance is claimed; fuzz infrastructure remains a project gap.

The source-layout appendix below is retained as a pinned lower-priority
candidate record, not as accepted field contracts. Native dispositions and
selected wire contracts are authoritative in the linked review dossier and
implemented codecs.

## Pinned source-layout candidate appendix

Field order below records lower-priority source candidates for comparison; it
is not the accepted contract. Native dispositions and conflicts are resolved in
the linked review dossier and codec docs. Scalars are little-endian unless framing/field evidence says
otherwise. `mask predicate` retains the source selector names; review whether
it tests any/all bits and its branch precedence. Optional tails and self-size
coverage require field-specific review. Specialized types and nested records
are indexed in [WIRE-TYPES.md](../WIRE-TYPES.md). Source constants/ranges are
observations, not automatically valid input restrictions.

### `CMSG_BATTLEFIELD_LIST` (C→S declaration)

Definition: `wow_message_parser/wowm/world/battleground/cmsg_battlefield_list.wowm:16–23`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_battlefield_list.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
battleground_type: BattlegroundType<u32; numeric catalog>
location: BattlefieldListLocation<u8; numeric catalog>
can_gain_exp: Bool<u8>
```

### `SMSG_BATTLEFIELD_LIST` (S→C declaration)

Definition: `wow_message_parser/wowm/world/battleground/smsg_battlefield_list.wowm:77–97`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_battlefield_list.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
battlemaster: Guid<u64>
battleground_type: BattlegroundType<u32; numeric catalog>
unknown1: u8
unknown2: u8
has_win: u8
win_honor: u32
win_arena: u32
loss_honor: u32
random: RandomBg<u8; numeric catalog>
if selector(random; RANDOM):
    win_random: u8
    reward_honor: u32
    reward_arena: u32
    honor_lost: u32
number_of_battlegrounds: u32; count/length for battlegrounds
battlegrounds: u32[number_of_battlegrounds]
```

### `CMSG_TOGGLE_PVP` (C→S declaration)

Definition: `wow_message_parser/wowm/world/pvp/cmsg_toggle_pvp.wowm:4–10`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
optional tail set (review presence selector):
    enable_pvp: Bool<u8>
```

### `SMSG_PVP_CREDIT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/pvp/smsg_pvp_credit.wowm:3–9`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
honor_points: u32
victim: Guid<u64>
rank: PvpRank<u32; numeric catalog>
```

### `CMSG_BATTLEFIELD_STATUS` (C→S declaration)

Definition: `wow_message_parser/wowm/world/battleground/cmsg_battlefield_status.wowm:2–4`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 1; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `SMSG_BATTLEFIELD_STATUS` (S→C declaration)

Definition: `wow_message_parser/wowm/world/battleground/smsg_battlefield_status.wowm:88–122`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_battlefield_status.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
queue_slot: u32
arena_type: ArenaType<u8; numeric catalog>
is_arena: u8
battleground_type: BattlegroundType<u32; numeric catalog>
unknown1: u16
minimum_level: u8
maximum_level: u8
client_instance_id: u32
rated: Bool<u8>
status_id: StatusId<u8; numeric catalog>
if selector(status_id; WAIT_QUEUE):
    average_wait_time_in_ms: u32
    time_in_queue_in_ms: u32
else if selector(status_id; WAIT_JOIN):
    map1: Map<u32; numeric catalog>
    unknown2: u64
    time_to_remove_in_queue_in_ms: u32
else if selector(status_id; IN_PROGRESS):
    map2: Map<u32; numeric catalog>
    unknown3: u64
    time_to_bg_autoleave_in_ms: u32
    time_to_bg_start_in_ms: u32
    faction: ArenaFaction<u8; numeric catalog>
```

### `CMSG_BATTLEFIELD_PORT` (C→S declaration)

Definition: `wow_message_parser/wowm/world/battleground/cmsg_battlefield_port.wowm:21–33`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
arena_type: u8
unknown1: u8
bg_type_id: u32
unknown2: u16
action: BattlefieldPortAction<u8; numeric catalog>
```

### `MSG_INSPECT_HONOR_STATS_Client` (C→S declaration)

Definition: `wow_message_parser/wowm/world/pvp/msg_inspect_honor_stats_client.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
```

### `MSG_INSPECT_HONOR_STATS_Server` (S→C declaration)

Definition: `wow_message_parser/wowm/world/pvp/msg_inspect_honor_stats_server.wowm:25–34`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
amount_of_honor: u8
kills: u32
honor_today: u32
honor_yesterday: u32
lifetime_honorable_kills: u32
```

### `CMSG_BATTLEMASTER_HELLO` (C→S declaration)

Definition: `wow_message_parser/wowm/world/battleground/cmsg_battlemaster_hello.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
```

### `MSG_PVP_LOG_DATA_Client` (C→S declaration)

Definition: `wow_message_parser/wowm/world/pvp/msg_pvp_log_data_client.wowm:3–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `CMSG_LEAVE_BATTLEFIELD` (C→S declaration)

Definition: `wow_message_parser/wowm/world/battleground/cmsg_leave_battlefield.wowm:7–14`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_leave_battlefield.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
unknown1: u8
unknown2: u8
map: Map<u32; numeric catalog>
unknown3: u16
```

### `CMSG_AREA_SPIRIT_HEALER_QUEUE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/resurrect/cmsg_area_spirit_healer_queue.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
```

### `SMSG_AREA_SPIRIT_HEALER_TIME` (S→C declaration)

Definition: `wow_message_parser/wowm/world/resurrect/smsg_area_spirit_healer_time.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
next_resurrect_time: u32
```

### `MSG_BATTLEGROUND_PLAYER_POSITIONS_Client` (C→S declaration)

Definition: `wow_message_parser/wowm/world/battleground/msg_battleground_player_positions.wowm:1–3`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `MSG_BATTLEGROUND_PLAYER_POSITIONS_Server` (S→C declaration)

Definition: `wow_message_parser/wowm/world/battleground/msg_battleground_player_positions.wowm:13–21`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
amount_of_teammates: u32; count/length for teammates
teammates: BattlegroundPlayerPosition[amount_of_teammates]
amount_of_carriers: u8; count/length for carriers
carriers: BattlegroundPlayerPosition[amount_of_carriers]
```

### `SMSG_BATTLEGROUND_PLAYER_JOINED` (S→C declaration)

Definition: `wow_message_parser/wowm/world/battleground/smsg_battleground_player_joined.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
player: Guid<u64>
```

### `SMSG_BATTLEGROUND_PLAYER_LEFT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/battleground/smsg_battleground_player_left.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
```

### `CMSG_BATTLEMASTER_JOIN` (C→S declaration)

Definition: `wow_message_parser/wowm/world/battleground/cmsg_battlemaster_join.wowm:1–10`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_battlemaster_join.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
map: Map<u32; numeric catalog>
instance_id: u32
join_as_group: Bool<u8>
```

### `CMSG_BATTLEMASTER_JOIN_ARENA` (C→S declaration)

Definition: `wow_message_parser/wowm/world/battleground/cmsg_battlemaster_join_arena.wowm:9–16`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
battlemaster: Guid<u64>
arena_type: JoinArenaType<u8; numeric catalog>
as_group: Bool<u8>
rated: Bool<u8>
```

### `CMSG_REPORT_PVP_AFK` (C→S declaration)

Definition: `wow_message_parser/wowm/world/battleground/cmsg_report_pvp_afk.wowm:7–11`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_report_pvp_afk.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
player: Guid<u64>
```

### `SMSG_QUESTUPDATE_ADD_PVP_KILL` (S→C; 12-byte emitted body)

Native `OnQuestUpdate` consumes quest ID and current kill count, then uses local
quest data for required kills. It does not read the third word or check packet
end. The source-emitted wire body is three `u32`s: wowm names third field
`players_slain`, and AzerothCore writes its `RequiredCount`; generated
wow_messages requires exactly 12 body bytes. The codec models that full emitted
body, while native suffix rejection remains unproven. See the
[native dossier](../../docs/evidence/spec-051-review.md).

```text
quest_id: u32
kill_count: u32
required_count: u32
```

### `SMSG_BATTLEGROUND_INFO_THROTTLED` (S→C declaration)

Definition: `wow_message_parser/wowm/world/battleground/smsg_battleground_info_throttled.wowm:2–4`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_battleground_info_throttled.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `SMSG_BATTLEFIELD_MGR_ENTRY_INVITE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/battleground/smsg_battlefield_mgr_entry_invite.wowm:1–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_battlefield_mgr_entry_invite.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
battle_id: u32
area: Area<u32; numeric catalog>
accept_time: Seconds
```

### `CMSG_BATTLEFIELD_MGR_ENTRY_INVITE_RESPONSE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/battleground/cmsg_battlefield_mgr_entry_invite_response.wowm:1–6`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_battlefield_mgr_entry_invite_response.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
battle_id: u32
accepted: Bool<u8>
```

### `SMSG_BATTLEFIELD_MGR_ENTERED` (S→C declaration)

Definition: `wow_message_parser/wowm/world/battleground/smsg_battlefield_mgr_entered.wowm:1–8`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_battlefield_mgr_entered.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
battle_id: u32
unknown1: u8
unknown2: u8
clear_afk: Bool<u8>
```

### `SMSG_BATTLEFIELD_MGR_QUEUE_INVITE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/battleground/smsg_battlefield_mgr_queue_invite.wowm:1–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_battlefield_mgr_queue_invite.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
battle_id: u32
warmup: u8
```

### `CMSG_BATTLEFIELD_MGR_QUEUE_INVITE_RESPONSE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/battleground/cmsg_battlefield_mgr_queue_invite_response.wowm:1–6`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_battlefield_mgr_queue_invite_response.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
battle_id: u32
accepted: Bool<u8>
```

### `SMSG_BATTLEFIELD_MGR_QUEUE_REQUEST_RESPONSE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/battleground/smsg_battlefield_mgr_queue_request_response.wowm:1–9`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_battlefield_mgr_queue_request_response.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
battle_id: u32
area: Area<u32; numeric catalog>
queued: Bool<u8>
full: Bool<u8>
warmup: Bool<u8>
```

### `SMSG_BATTLEFIELD_MGR_EJECT_PENDING` (S→C declaration)

Definition: `wow_message_parser/wowm/world/battleground/smsg_battlefield_mgr_eject_pending.wowm:2–6`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_battlefield_mgr_eject_pending.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
unknown: u32
```

### `SMSG_BATTLEFIELD_MGR_EJECTED` (S→C declaration)

Definition: `wow_message_parser/wowm/world/battleground/smsg_battlefield_mgr_ejected.wowm:1–8`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_battlefield_mgr_ejected.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
battle_id: u32
reason: u8
battle_status: u8
relocated: u8
```

### `CMSG_BATTLEFIELD_MGR_EXIT_REQUEST` (C→S declaration)

Definition: `wow_message_parser/wowm/world/battleground/cmsg_battlefield_mgr_exit_request.wowm:1–5`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_battlefield_mgr_exit_request.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
battle_id: u32
```

### `SMSG_BATTLEFIELD_MGR_STATE_CHANGE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/battleground/smsg_battlefield_mgr_state_change.wowm:2–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_battlefield_mgr_state_change.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
unknown1: u32
unknown2: u32
```
