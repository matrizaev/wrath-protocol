# SPEC-046: Guild messages

Status: unimplemented.

**Planning/evidence status:** source-backed candidate contracts and explicit
blocking research obligations; not a claim of completed compatibility.

Prerequisites: [SPEC-045](implemented/SPEC-045-channels-and-voice-control.md). Numeric implementation order still applies.

## Goal

Cover guild queries/rosters/ranks/events/permissions/invites/notes and membership controls assigned here.

## Scope

Own the following 29 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x0054` | `CMSG_GUILD_QUERY` | C→S | gt-layout |
| `0x0055` | `SMSG_GUILD_QUERY_RESPONSE` | S→C | gt-layout |
| `0x0081` | `CMSG_GUILD_CREATE` | C→S | gt-layout |
| `0x0082` | `CMSG_GUILD_INVITE` | C→S | gt-layout |
| `0x0083` | `SMSG_GUILD_INVITE` | S→C | gt-layout |
| `0x0084` | `CMSG_GUILD_ACCEPT` | C→S | gt-layout |
| `0x0085` | `CMSG_GUILD_DECLINE` | C→S | gt-layout |
| `0x0086` | `SMSG_GUILD_DECLINE` | S→C | gt-layout |
| `0x0087` | `CMSG_GUILD_INFO` | C→S | gt-layout |
| `0x0088` | `SMSG_GUILD_INFO` | S→C | gt-layout |
| `0x0089` | `CMSG_GUILD_ROSTER` | C→S | gt-layout |
| `0x008A` | `SMSG_GUILD_ROSTER` | S→C | gt-layout |
| `0x008B` | `CMSG_GUILD_PROMOTE` | C→S | gt-layout |
| `0x008D` | `CMSG_GUILD_LEAVE` | C→S | gt-layout |
| `0x008E` | `CMSG_GUILD_REMOVE` | C→S | gt-layout |
| `0x008F` | `CMSG_GUILD_DISBAND` | C→S | gt-layout |
| `0x0090` | `CMSG_GUILD_LEADER` | C→S | gt-layout |
| `0x0091` | `CMSG_GUILD_MOTD` | C→S | gt-layout |
| `0x0092` | `SMSG_GUILD_EVENT` | S→C | gt-layout |
| `0x0093` | `SMSG_GUILD_COMMAND_RESULT` | S→C | gt-layout |
| `0x01F1` | `MSG_SAVE_GUILD_EMBLEM` | C↔S | gt-layout; MSG review |
| `0x0231` | `CMSG_GUILD_RANK` | C→S | gt-layout |
| `0x0232` | `CMSG_GUILD_ADD_RANK` | C→S | gt-layout |
| `0x0233` | `CMSG_GUILD_DEL_RANK` | C→S | gt-layout |
| `0x0234` | `CMSG_GUILD_SET_PUBLIC_NOTE` | C→S | gt-layout |
| `0x0235` | `CMSG_GUILD_SET_OFFICER_NOTE` | C→S | gt-layout |
| `0x02FC` | `CMSG_GUILD_INFO_TEXT` | C→S | gt-layout |
| `0x03FD` | `MSG_GUILD_PERMISSIONS` | C↔S | gt-layout; MSG review |
| `0x03FF` | `MSG_GUILD_EVENT_LOG_QUERY` | C↔S | gt-layout; MSG review |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Guild roster records distinguish online/offline fields and preserve full GUIDs, rank/zone/class/level, activity-time bits and public/officer notes. Rank records include Wrath bank permissions where present.
- Guild command/event selectors control string counts and result tails; exact name/rank/emblem/catalog widths are wire facts. Guild query/rank records are owned by the table even if related template queries live elsewhere.
- Flags and permission masks retain unknown bits. No recruitment, guild membership/rank authority, money policy, roster filtering or persistence.
- Unimplemented legacy guild updates are not collapsed into a generic opaque event; their opcode/direction evidence remains visible.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Freeze mixed online/offline roster entries, several ranks with distinct permission bits, and every guild-event/result tail.
- Test officer/public notes, maximum encodable counts/strings, high member GUIDs and conditional activity fields.
- Independent opcode-only accept/decline/leave/disband fixtures still need correct direction and exact lengths.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `src/server/game/Handlers/GuildHandler.cpp`
- `src/server/game/Guilds`
- `src/server/game/Server/Packets/GuildPackets.cpp`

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

### `CMSG_GUILD_QUERY` (C→S declaration)

Definition: `wow_message_parser/wowm/world/queries/cmsg_guild_query.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guild_id: u32
```

### `SMSG_GUILD_QUERY_RESPONSE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/queries/smsg_guild_query_response.wowm:1–12`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
id: u32
name: CString<NUL>
rank_names: CString<NUL>[10]
emblem_style: u32
emblem_color: u32
border_style: u32
border_color: u32
background_color: u32
```

### `CMSG_GUILD_CREATE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/guild/cmsg_guild_create.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guild_name: CString<NUL>
```

### `CMSG_GUILD_INVITE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/guild/cmsg_guild_invite.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
invited_player: CString<NUL>
```

### `SMSG_GUILD_INVITE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/guild/smsg_guild_invite.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
player_name: CString<NUL>
guild_name: CString<NUL>
```

### `CMSG_GUILD_ACCEPT` (C→S declaration)

Definition: `wow_message_parser/wowm/world/guild/cmsg_guild_accept.wowm:3–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `CMSG_GUILD_DECLINE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/guild/cmsg_guild_decline.wowm:3–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `SMSG_GUILD_DECLINE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/guild/smsg_guild_decline.wowm:1–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
player: CString<NUL>
```

### `CMSG_GUILD_INFO` (C→S declaration)

Definition: `wow_message_parser/wowm/world/guild/cmsg_guild_info.wowm:3–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `SMSG_GUILD_INFO` (S→C declaration)

Definition: `wow_message_parser/wowm/world/guild/smsg_guild_info.wowm:12–19`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_guild_info.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guild_name: CString<NUL>
created: PackedCalendarTime<u32>
amount_of_characters_in_guild: u32
amount_of_accounts_in_guild: u32
```

### `CMSG_GUILD_ROSTER` (C→S declaration)

Definition: `wow_message_parser/wowm/world/guild/cmsg_guild_roster.wowm:3–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `SMSG_GUILD_ROSTER` (S→C declaration)

Definition: `wow_message_parser/wowm/world/guild/smsg_guild_roster.wowm:82–91`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_guild_roster.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
amount_of_members: u32; count/length for members
motd: CString<NUL>
guild_info: CString<NUL>
amount_of_rights: u32; count/length for rights
rights: GuildRights[amount_of_rights]
members: GuildMember[amount_of_members]
```

### `CMSG_GUILD_PROMOTE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/guild/cmsg_guild_promote.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
player_name: CString<NUL>
```

### `CMSG_GUILD_LEAVE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/guild/cmsg_guild_leave.wowm:3–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `CMSG_GUILD_REMOVE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/guild/cmsg_guild_remove.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
player_name: CString<NUL>
```

### `CMSG_GUILD_DISBAND` (C→S declaration)

Definition: `wow_message_parser/wowm/world/guild/cmsg_guild_disband.wowm:3–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `CMSG_GUILD_LEADER` (C→S declaration)

Definition: `wow_message_parser/wowm/world/guild/cmsg_guild_leader.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
new_guild_leader_name: CString<NUL>
```

### `CMSG_GUILD_MOTD` (C→S declaration)

Definition: `wow_message_parser/wowm/world/guild/cmsg_guild_motd.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
message_of_the_day: CString<NUL>
```

### `SMSG_GUILD_EVENT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/guild/smsg_guild_event.wowm:65–71`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
event: GuildEvent<u8; numeric catalog>
amount_of_events: u8; count/length for event_descriptions
event_descriptions: CString<NUL>[amount_of_events]
```

### `SMSG_GUILD_COMMAND_RESULT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/guild/smsg_guild_command_result.wowm:107–113`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_guild_command_result.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
command: GuildCommand<u32; numeric catalog>
string: CString<NUL>
result: GuildCommandResult<u32; numeric catalog>
```

### `MSG_SAVE_GUILD_EMBLEM_Client` (C→S declaration)

Definition: `wow_message_parser/wowm/world/guild/msg_save_guild_emblem_client.wowm:3–12`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
vendor: Guid<u64>
emblem_style: u32
emblem_color: u32
border_style: u32
border_color: u32
background_color: u32
```

### `MSG_SAVE_GUILD_EMBLEM_Server` (S→C declaration)

Definition: `wow_message_parser/wowm/world/guild/msg_save_guild_emblem_server.wowm:34–38`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/msg_save_guild_emblem_server.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
result: GuildEmblemResult<u32; numeric catalog>
```

### `CMSG_GUILD_RANK` (C→S declaration)

Definition: `wow_message_parser/wowm/world/guild/cmsg_guild_rank.wowm:16–24`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
rank_id: u32
rights: u32
rank_name: CString<NUL>
money_per_day: Gold
bank_tab_rights: GuildBankRights[6]
```

### `CMSG_GUILD_ADD_RANK` (C→S declaration)

Definition: `wow_message_parser/wowm/world/guild/cmsg_guild_add_rank.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
rank_name: CString<NUL>
```

### `CMSG_GUILD_DEL_RANK` (C→S declaration)

Definition: `wow_message_parser/wowm/world/guild/cmsg_guild_del_rank.wowm:3–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `CMSG_GUILD_SET_PUBLIC_NOTE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/guild/cmsg_guild_set_public_note.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
player_name: CString<NUL>
note: CString<NUL>
```

### `CMSG_GUILD_SET_OFFICER_NOTE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/guild/cmsg_guild_set_officer_note.wowm:3–9`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
player_name: CString<NUL>
note: CString<NUL>
```

### `CMSG_GUILD_INFO_TEXT` (C→S declaration)

Definition: `wow_message_parser/wowm/world/guild/cmsg_guild_info_text.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guild_info: CString<NUL>
```

### `MSG_GUILD_PERMISSIONS_Client` (C→S declaration)

Definition: `wow_message_parser/wowm/world/guild/msg_guild_permissions.wowm:5–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/msg_guild_permissions_client.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `MSG_GUILD_PERMISSIONS_Server` (S→C declaration)

Definition: `wow_message_parser/wowm/world/guild/msg_guild_permissions.wowm:26–34`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/msg_guild_permissions_server.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
id: u32
rights: u32
gold_limit_per_day: Gold
purchased_bank_tabs: u8
bank_tabs: BankTab[6]
```

### `MSG_GUILD_EVENT_LOG_QUERY_Client` (C→S declaration)

Definition: `wow_message_parser/wowm/world/queries/msg_guild_event_log_query.wowm:5–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/msg_guild_event_log_query_client.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `MSG_GUILD_EVENT_LOG_QUERY_Server` (S→C declaration)

Definition: `wow_message_parser/wowm/world/queries/msg_guild_event_log_query.wowm:34–39`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/msg_guild_event_log_query_server.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
amount_of_events: u8; count/length for events
events: GuildLogEvent[amount_of_events]
```
