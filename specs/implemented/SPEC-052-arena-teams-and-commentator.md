# SPEC-052: Arena teams and commentator messages

Status: implemented; archived after full row-by-row native/source review.

**Delivery:** 31 codec-bearing slots / 32 directional codecs, nine reviewed
catalog-only/nonblocking rows, 57 independent synthetic body fixtures, and 13
focused public tests. Native/source findings and limitations: [review dossier](../../docs/evidence/spec-052-review.md).

Prerequisites: [SPEC-051](SPEC-051-battlegrounds-and-pvp.md). Numeric implementation order still applies.

## Goal

Cover arena-team roster/query/events/membership/inspection and native commentator/skirmish payloads.

## Scope

Own the following 40 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Reviewed disposition |
| --- | --- | --- |
| `0x0348` | `CMSG_ARENA_TEAM_CREATE` | Reviewed catalog-only; direction/body not admitted |
| `0x0349` | `SMSG_ARENA_TEAM_COMMAND_RESULT` | S→C codec |
| `0x034B` | `CMSG_ARENA_TEAM_QUERY` | C→S codec |
| `0x034C` | `SMSG_ARENA_TEAM_QUERY_RESPONSE` | S→C codec |
| `0x034D` | `CMSG_ARENA_TEAM_ROSTER` | C→S codec |
| `0x034E` | `SMSG_ARENA_TEAM_ROSTER` | S→C codec |
| `0x034F` | `CMSG_ARENA_TEAM_INVITE` | C→S codec |
| `0x0350` | `SMSG_ARENA_TEAM_INVITE` | S→C codec |
| `0x0351` | `CMSG_ARENA_TEAM_ACCEPT` | C→S codec; empty body |
| `0x0352` | `CMSG_ARENA_TEAM_DECLINE` | C→S codec; empty body |
| `0x0353` | `CMSG_ARENA_TEAM_LEAVE` | C→S codec |
| `0x0354` | `CMSG_ARENA_TEAM_REMOVE` | C→S codec |
| `0x0355` | `CMSG_ARENA_TEAM_DISBAND` | C→S codec |
| `0x0356` | `CMSG_ARENA_TEAM_LEADER` | C→S codec |
| `0x0357` | `SMSG_ARENA_TEAM_EVENT` | S→C codec |
| `0x035B` | `SMSG_ARENA_TEAM_STATS` | S→C codec |
| `0x0376` | `SMSG_ARENA_ERROR` | S→C codec |
| `0x0377` | `MSG_INSPECT_ARENA_TEAMS` | C→S and S→C codecs |
| `0x03B5` | `CMSG_COMMENTATOR_ENABLE` | C→S codec |
| `0x03B6` | `SMSG_COMMENTATOR_STATE_CHANGED` | S→C codec |
| `0x03B7` | `CMSG_COMMENTATOR_GET_MAP_INFO` | C→S codec |
| `0x03B8` | `SMSG_COMMENTATOR_MAP_INFO` | S→C codec |
| `0x03B9` | `CMSG_COMMENTATOR_GET_PLAYER_INFO` | C→S codec |
| `0x03BA` | `SMSG_COMMENTATOR_GET_PLAYER_INFO` | Reviewed catalog-only; direction/body not admitted |
| `0x03BB` | `SMSG_COMMENTATOR_PLAYER_INFO` | S→C codec |
| `0x03BC` | `CMSG_COMMENTATOR_ENTER_INSTANCE` | C→S codec |
| `0x03BD` | `CMSG_COMMENTATOR_EXIT_INSTANCE` | C→S codec; empty body |
| `0x03BE` | `CMSG_COMMENTATOR_INSTANCE_COMMAND` | C→S codec |
| `0x0425` | `CMSG_CHANGE_PERSONAL_ARENA_RATING` | Reviewed catalog-only; direction/body not admitted |
| `0x04AC` | `CMSG_CHANGE_GDF_ARENA_RATING` | Reviewed catalog-only; direction/body not admitted |
| `0x04AD` | `CMSG_SET_ARENA_TEAM_RATING_BY_INDEX` | Reviewed catalog-only; direction/body not admitted |
| `0x04AE` | `CMSG_SET_ARENA_TEAM_WEEKLY_GAMES` | Reviewed catalog-only; direction/body not admitted |
| `0x04AF` | `CMSG_SET_ARENA_TEAM_SEASON_GAMES` | Reviewed catalog-only; direction/body not admitted |
| `0x04B0` | `CMSG_SET_ARENA_MEMBER_WEEKLY_GAMES` | Reviewed catalog-only; direction/body not admitted |
| `0x04B1` | `CMSG_SET_ARENA_MEMBER_SEASON_GAMES` | Reviewed catalog-only; direction/body not admitted |
| `0x04C7` | `SMSG_ARENA_UNIT_DESTROYED` | S→C codec |
| `0x04C8` | `SMSG_ARENA_TEAM_CHANGE_FAILED_QUEUED` | S→C codec |
| `0x051B` | `CMSG_COMMENTATOR_SKIRMISH_QUEUE_COMMAND` | C→S codec |
| `0x051C` | `SMSG_COMMENTATOR_SKIRMISH_QUEUE_RESULT1` | S→C codec |
| `0x051D` | `SMSG_COMMENTATOR_SKIRMISH_QUEUE_RESULT2` | S→C codec |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](../CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Arena team records retain team size/type, emblem fields, season/week stats, member GUID/name/class/online fields and command/event result tails. Native client `GetString` destination capacities include NUL: command-result team/player names allow 95/47 content bytes, query-response team names 95, roster member names 47, invite names 47/95, event strings 255, and commentator player names 47. Decoders require terminators within these widths; constructors and encoded-size checks reject overlong server-to-client strings so writers cannot emit bodies the native bounded reader would parse at different field boundaries. Client-to-server strings remain unrestricted by these receive-buffer capacities.
- `MSG_INSPECT_ARENA_TEAMS` (`0x0377`) has distinct directional layouts and types: `CmsgInspectArenaTeamsClient` for C→S and `SmsgInspectArenaTeamsServer` for S→C. Preserve the native `_Client`/`_Server` distinction; do not expose a shared `Msg` codec for these different bodies.
- Commentator map/player/instance/enable/command forms and skirmish queue results preserve native counts, IDs, raw flags and signedness; exact nested layouts and empty-body cases are recorded in the review dossier. No assumption that an unhandled commentator packet is empty.
- No team authorization, rating calculation, game-count validation, roster eligibility or commentator control service. Preserve wire identifiers and signedness.
- The nine catalog-only dispositions are `0x0348`, `0x03BA`, `0x0425`, and `0x04AC`–`0x04B1`. Their opcode metadata remains assigned, but no body, empty layout, or native direction is claimed; see the bounded per-row findings in the review dossier.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](../CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- `tests/fixtures/spec_052/bodies.hex` contains 57 independent synthetic payload bodies, indexed in [`tests/fixtures/spec_052/README.md`](../../tests/fixtures/spec_052/README.md); expected bytes are separately constructed in `tests/spec_052.rs`.
- Tests cover zero/multiple-member rosters, raw rating selectors, event selectors 3–8, unequal week/season statistics, both inspect directions, commentator nested lists, full GUIDs, all command/result selectors, exact lengths, every fixture prefix, trailing bytes, count failures, native bounded-string maximum/maximum-plus-one cases, and arbitrary input. Each successful arbitrary decode is re-encoded, checked against `encoded_body_len`, and decoded again for equality.
- Independent `CommentatorMap`, `CommentatorInstanceKey`, `CommentatorInstance`, and `SkirmishQueueEntry` records expose public fields and use struct literals; `CommentatorMap::instances` count derives during encoding.
- Synthetic fixtures do not claim native captures. Fuzz targets are unavailable; arbitrary-input property coverage is recorded without claiming fuzz assurance.

## Evidence and completion record

Source pins: wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`,
AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`, and wowdecomp
`b1c71b8bd108823bca952f16c6f83a7ad33b9648`. Native target identity, exact
function/control-flow traces, per-row body contracts, source disagreements,
catalog-only dispositions, literal-hit triage, and trace limits are recorded in
[the review dossier](../../docs/evidence/spec-052-review.md). Coverage rows link
native/source locators and fixture IDs; registration status is not a wire-validity
rule. Nine bounded catalog-only rows remain explicitly nonblocking and do not
claim no traffic or empty bodies.

The evidence review resolved every row and applicable direction/branch in the
40-slot scope. Native traces override reference discrepancies for query-response
type width, inspect-response words, arena-event GUID branches, commentator
signed/count layouts, and receiver-side bounded C-string capacities. For an
input without NUL within native buffer capacity, `CDataStore::GetString` advances
only through its bounded read; the codec rejects it rather than claiming native
explicit rejection or allowing subsequent fields to be parsed at a different
boundary. Outgoing codecs enforce the same receiver-compatible content widths.
Tests and local gate results are maintained in the coverage/bootstrap records;
no packet captures, native EOF/trailing-byte policy, fuzz assurance, or
hosted-CI result is claimed.

## Historical source-layout candidate appendix (superseded)

This appendix preserves initial research only. Its candidate field tables,
provisional codec/re-export locators, and fixture counts are not current
contracts or gates. Native-reviewed contracts, source corrections, fixture IDs,
and limits in the final delivery record and [review dossier](../../docs/evidence/spec-052-review.md)
supersede this entire appendix. Scalars remain little-endian unless the final
contract says otherwise; source constants/ranges are not automatically valid
input restrictions.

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
