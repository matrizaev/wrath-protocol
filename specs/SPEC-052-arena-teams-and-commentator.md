# SPEC-052: Arena teams and commentator messages

Status: unimplemented.

**Planning/evidence status:** source-backed candidate contracts and explicit
blocking research obligations; not a claim of completed compatibility.

Prerequisites: [SPEC-051](implemented/SPEC-051-battlegrounds-and-pvp.md). Numeric implementation order still applies.

## Goal

Cover arena-team roster/query/events/membership/inspection and native commentator/skirmish payloads.

## Scope

Own the following 40 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x0348` | `CMSG_ARENA_TEAM_CREATE` | C→S | catalog-only |
| `0x0349` | `SMSG_ARENA_TEAM_COMMAND_RESULT` | S→C | gt-layout |
| `0x034B` | `CMSG_ARENA_TEAM_QUERY` | C→S | catalog-only |
| `0x034C` | `SMSG_ARENA_TEAM_QUERY_RESPONSE` | S→C | gt-layout |
| `0x034D` | `CMSG_ARENA_TEAM_ROSTER` | C→S | gt-layout |
| `0x034E` | `SMSG_ARENA_TEAM_ROSTER` | S→C | gt-layout |
| `0x034F` | `CMSG_ARENA_TEAM_INVITE` | C→S | gt-layout |
| `0x0350` | `SMSG_ARENA_TEAM_INVITE` | S→C | gt-layout |
| `0x0351` | `CMSG_ARENA_TEAM_ACCEPT` | C→S | gt-layout |
| `0x0352` | `CMSG_ARENA_TEAM_DECLINE` | C→S | gt-layout |
| `0x0353` | `CMSG_ARENA_TEAM_LEAVE` | C→S | gt-layout |
| `0x0354` | `CMSG_ARENA_TEAM_REMOVE` | C→S | gt-layout |
| `0x0355` | `CMSG_ARENA_TEAM_DISBAND` | C→S | gt-layout |
| `0x0356` | `CMSG_ARENA_TEAM_LEADER` | C→S | gt-layout |
| `0x0357` | `SMSG_ARENA_TEAM_EVENT` | S→C | gt-layout |
| `0x035B` | `SMSG_ARENA_TEAM_STATS` | S→C | gt-layout |
| `0x0376` | `SMSG_ARENA_ERROR` | S→C | gt-layout |
| `0x0377` | `MSG_INSPECT_ARENA_TEAMS` | C↔S | gt-layout; MSG review |
| `0x03B5` | `CMSG_COMMENTATOR_ENABLE` | C→S | gt-layout |
| `0x03B6` | `SMSG_COMMENTATOR_STATE_CHANGED` | S→C | catalog-only |
| `0x03B7` | `CMSG_COMMENTATOR_GET_MAP_INFO` | C→S | catalog-only |
| `0x03B8` | `SMSG_COMMENTATOR_MAP_INFO` | S→C | catalog-only |
| `0x03B9` | `CMSG_COMMENTATOR_GET_PLAYER_INFO` | C→S | catalog-only |
| `0x03BA` | `SMSG_COMMENTATOR_GET_PLAYER_INFO` | S→C | catalog-only |
| `0x03BB` | `SMSG_COMMENTATOR_PLAYER_INFO` | S→C | catalog-only |
| `0x03BC` | `CMSG_COMMENTATOR_ENTER_INSTANCE` | C→S | catalog-only |
| `0x03BD` | `CMSG_COMMENTATOR_EXIT_INSTANCE` | C→S | catalog-only |
| `0x03BE` | `CMSG_COMMENTATOR_INSTANCE_COMMAND` | C→S | catalog-only |
| `0x0425` | `CMSG_CHANGE_PERSONAL_ARENA_RATING` | C→S | catalog-only |
| `0x04AC` | `CMSG_CHANGE_GDF_ARENA_RATING` | C→S | catalog-only |
| `0x04AD` | `CMSG_SET_ARENA_TEAM_RATING_BY_INDEX` | C→S | catalog-only |
| `0x04AE` | `CMSG_SET_ARENA_TEAM_WEEKLY_GAMES` | C→S | catalog-only |
| `0x04AF` | `CMSG_SET_ARENA_TEAM_SEASON_GAMES` | C→S | catalog-only |
| `0x04B0` | `CMSG_SET_ARENA_MEMBER_WEEKLY_GAMES` | C→S | catalog-only |
| `0x04B1` | `CMSG_SET_ARENA_MEMBER_SEASON_GAMES` | C→S | catalog-only |
| `0x04C7` | `SMSG_ARENA_UNIT_DESTROYED` | S→C | gt-layout |
| `0x04C8` | `SMSG_ARENA_TEAM_CHANGE_FAILED_QUEUED` | S→C | gt-layout |
| `0x051B` | `CMSG_COMMENTATOR_SKIRMISH_QUEUE_COMMAND` | C→S | catalog-only |
| `0x051C` | `SMSG_COMMENTATOR_SKIRMISH_QUEUE_RESULT1` | S→C | catalog-only |
| `0x051D` | `SMSG_COMMENTATOR_SKIRMISH_QUEUE_RESULT2` | S→C | catalog-only |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Arena team records retain team size/type, emblem fields, season/week stats, member GUID/name/class/online fields and command/event result tails.
- Commentator map/player/instance/enable/command forms and skirmish queue results need separately verified counts, IDs and flags. No assumption that an unhandled commentator packet is empty.
- No team authorization, rating calculation, game-count validation, roster eligibility or commentator control service. Preserve wire identifiers and signedness.
- Catalog-only team-query/create/rating control and commentator records remain assigned until layout/direction evidence is resolved.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Freeze zero/multiple-member rosters, every event/result shape and unequal week/season statistics.
- Require independent commentator map/player/instance fixtures with nonzero list counts and high GUID bytes.
- Test command-result string tails, count overflows and client/server differences in inspection messages.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `src/server/game/Handlers/ArenaTeamHandler.cpp`
- `src/server/game/Battlegrounds/ArenaTeam.cpp`
- `src/server/game/Handlers/MiscHandler.cpp`

Blocking rows (21):

- `0x0348` `CMSG_ARENA_TEAM_CREATE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x034B` `CMSG_ARENA_TEAM_QUERY` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03B6` `SMSG_COMMENTATOR_STATE_CHANGED` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03B7` `CMSG_COMMENTATOR_GET_MAP_INFO` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03B8` `SMSG_COMMENTATOR_MAP_INFO` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03B9` `CMSG_COMMENTATOR_GET_PLAYER_INFO` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03BA` `SMSG_COMMENTATOR_GET_PLAYER_INFO` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03BB` `SMSG_COMMENTATOR_PLAYER_INFO` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03BC` `CMSG_COMMENTATOR_ENTER_INSTANCE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03BD` `CMSG_COMMENTATOR_EXIT_INSTANCE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03BE` `CMSG_COMMENTATOR_INSTANCE_COMMAND` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0425` `CMSG_CHANGE_PERSONAL_ARENA_RATING` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x04AC` `CMSG_CHANGE_GDF_ARENA_RATING` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x04AD` `CMSG_SET_ARENA_TEAM_RATING_BY_INDEX` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x04AE` `CMSG_SET_ARENA_TEAM_WEEKLY_GAMES` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x04AF` `CMSG_SET_ARENA_TEAM_SEASON_GAMES` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x04B0` `CMSG_SET_ARENA_MEMBER_WEEKLY_GAMES` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x04B1` `CMSG_SET_ARENA_MEMBER_SEASON_GAMES` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x051B` `CMSG_COMMENTATOR_SKIRMISH_QUEUE_COMMAND` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x051C` `SMSG_COMMENTATOR_SKIRMISH_QUEUE_RESULT1` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x051D` `SMSG_COMMENTATOR_SKIRMISH_QUEUE_RESULT2` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.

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

### `SMSG_ARENA_TEAM_COMMAND_RESULT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/arena/smsg_arena_team_command_result.wowm:31–38`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
command: ArenaTeamCommand<u32; numeric catalog>
team: CString<NUL>
player: CString<NUL>
error: ArenaTeamCommandError<u32; numeric catalog>
```

### `SMSG_ARENA_TEAM_QUERY_RESPONSE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/queries/smsg_arena_team_query_response.wowm:1–12`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
arena_team: u32
team_name: CString<NUL>
team_type: ArenaType<u8; numeric catalog>
background_color: u32
emblem_style: u32
emblem_color: u32
border_style: u32
border_color: u32
```

### `CMSG_ARENA_TEAM_ROSTER` (C→S declaration)

Definition: `wow_message_parser/wowm/world/arena/cmsg_arena_team_roster.wowm:1–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
arena_team: u32
```

### `SMSG_ARENA_TEAM_ROSTER` (S→C declaration)

Definition: `wow_message_parser/wowm/world/arena/smsg_arena_team_roster.wowm:32–42`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_arena_team_roster.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
arena_team: u32
unknown: u8
amount_of_members: u32; count/length for members
arena_type: ArenaType<u8; numeric catalog>
members: ArenaTeamMember[amount_of_members]
```

### `CMSG_ARENA_TEAM_INVITE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/arena/cmsg_arena_team_invite.wowm:1–6`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
arena_team: u32
player: CString<NUL>
```

### `SMSG_ARENA_TEAM_INVITE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/arena/smsg_arena_team_invite.wowm:1–6`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
player_name: CString<NUL>
team_name: CString<NUL>
```

### `CMSG_ARENA_TEAM_ACCEPT` (C→S declaration)

Definition: `wow_message_parser/wowm/world/arena/cmsg_arena_team_accept.wowm:1–3`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `CMSG_ARENA_TEAM_DECLINE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/arena/cmsg_arena_team_decline.wowm:1–3`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `CMSG_ARENA_TEAM_LEAVE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/arena/cmsg_arena_team_leave.wowm:1–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
arena_team: u32
```

### `CMSG_ARENA_TEAM_REMOVE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/arena/cmsg_arena_team_remove.wowm:1–6`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
arena_team: u32
player: CString<NUL>
```

### `CMSG_ARENA_TEAM_DISBAND` (C→S declaration)

Definition: `wow_message_parser/wowm/world/arena/cmsg_arena_team_disband.wowm:1–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
arena_team: u32
```

### `CMSG_ARENA_TEAM_LEADER` (C→S declaration)

Definition: `wow_message_parser/wowm/world/arena/cmsg_arena_team_leader.wowm:1–6`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
arena_team: u32
player: CString<NUL>
```

### `SMSG_ARENA_TEAM_EVENT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/arena/smsg_arena_team_event.wowm:18–46`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
event: ArenaTeamEvent<u8; numeric catalog>
if selector(event; JOIN):
    joiner_name: CString<NUL>
    arena_team_name1: CString<NUL>
    joiner: Guid<u64>
else if selector(event; LEAVE):
    leaver_name: CString<NUL>
    leaver: Guid<u64>
else if selector(event; REMOVE):
    kicked_player_name: CString<NUL>
    arena_team_name2: CString<NUL>
    kicker_name: CString<NUL>
else if selector(event; LEADER_IS, DISBANDED):
    leader_name: CString<NUL>
    arena_team_name3: CString<NUL>
else if selector(event; LEADER_CHANGED):
    old_leader: CString<NUL>
    new_leader: CString<NUL>
amount_of_strings: u8; count/length for string
string: CString<NUL>[amount_of_strings]
```

### `SMSG_ARENA_TEAM_STATS` (S→C declaration)

Definition: `wow_message_parser/wowm/world/arena/smsg_arena_team_stats.wowm:1–11`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
arena_team: u32
rating: u32
games_played_this_week: u32
games_won_this_week: u32
games_played_this_season: u32
games_won_this_season: u32
ranking: u32
```

### `SMSG_ARENA_ERROR` (S→C declaration)

Definition: `wow_message_parser/wowm/world/arena/smsg_arena_error.wowm:1–6`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
unknown: u32
arena_type: ArenaType<u8; numeric catalog>
```

### `MSG_INSPECT_ARENA_TEAMS_Client` (C→S declaration)

Definition: `wow_message_parser/wowm/world/arena/msg_inspect_arena_teams.wowm:14–18`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
player: Guid<u64>
```

### `MSG_INSPECT_ARENA_TEAMS_Server` (S→C declaration)

Definition: `wow_message_parser/wowm/world/arena/msg_inspect_arena_teams.wowm:1–12`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
player: Guid<u64>
slot: u8
arena_team: u32
rating: u32
games_played_this_season: u32
wins_this_season: u32
total_games_played: u32
personal_rating: u32
```

### `CMSG_COMMENTATOR_ENABLE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/social/cmsg_commentator_enable.wowm:15–19`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_commentator_enable.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
option: CommentatorEnableOption<u32; numeric catalog>
```

### `SMSG_ARENA_UNIT_DESTROYED` (S→C declaration)

Definition: `wow_message_parser/wowm/world/arena/smsg_arena_unit_destroyed.wowm:1–5`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_arena_unit_destroyed.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
unit: Guid<u64>
```

### `SMSG_ARENA_TEAM_CHANGE_FAILED_QUEUED` (S→C declaration)

Definition: `wow_message_parser/wowm/world/arena/smsg_arena_team_change_failed_queued.wowm:2–6`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_arena_team_change_failed_queued.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
unknown: u32
```
