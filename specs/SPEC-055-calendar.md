# SPEC-055: Calendar messages

Status: unimplemented.

**Planning/evidence status:** source-backed candidate contracts and explicit
blocking research obligations; not a claim of completed compatibility.

Prerequisites: [SPEC-054](implemented/SPEC-054-achievements.md). Numeric implementation order still applies.

## Goal

Cover calendar events/invites/status/rank/notes/alerts/lockouts/pending-count and update/removal forms.

## Scope

Own the following 37 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x0429` | `CMSG_CALENDAR_GET_CALENDAR` | C→S | gt-layout |
| `0x042A` | `CMSG_CALENDAR_GET_EVENT` | C→S | gt-layout |
| `0x042B` | `CMSG_CALENDAR_GUILD_FILTER` | C→S | gt-layout |
| `0x042C` | `CMSG_CALENDAR_ARENA_TEAM` | C→S | gt-layout |
| `0x042D` | `CMSG_CALENDAR_ADD_EVENT` | C→S | gt-layout |
| `0x042E` | `CMSG_CALENDAR_UPDATE_EVENT` | C→S | gt-layout |
| `0x042F` | `CMSG_CALENDAR_REMOVE_EVENT` | C→S | gt-layout |
| `0x0430` | `CMSG_CALENDAR_COPY_EVENT` | C→S | gt-layout |
| `0x0431` | `CMSG_CALENDAR_EVENT_INVITE` | C→S | gt-layout |
| `0x0432` | `CMSG_CALENDAR_EVENT_RSVP` | C→S | gt-layout |
| `0x0433` | `CMSG_CALENDAR_EVENT_REMOVE_INVITE` | C→S | gt-layout |
| `0x0434` | `CMSG_CALENDAR_EVENT_STATUS` | C→S | gt-layout |
| `0x0435` | `CMSG_CALENDAR_EVENT_MODERATOR_STATUS` | C→S | gt-layout |
| `0x0436` | `SMSG_CALENDAR_SEND_CALENDAR` | S→C | gt-layout |
| `0x0437` | `SMSG_CALENDAR_SEND_EVENT` | S→C | gt-layout |
| `0x0438` | `SMSG_CALENDAR_FILTER_GUILD` | S→C | gt-layout |
| `0x0439` | `SMSG_CALENDAR_ARENA_TEAM` | S→C | gt-layout |
| `0x043A` | `SMSG_CALENDAR_EVENT_INVITE` | S→C | gt-layout |
| `0x043B` | `SMSG_CALENDAR_EVENT_INVITE_REMOVED` | S→C | gt-layout |
| `0x043C` | `SMSG_CALENDAR_EVENT_STATUS` | S→C | gt-layout |
| `0x043D` | `SMSG_CALENDAR_COMMAND_RESULT` | S→C | gt-layout |
| `0x043E` | `SMSG_CALENDAR_RAID_LOCKOUT_ADDED` | S→C | gt-layout |
| `0x043F` | `SMSG_CALENDAR_RAID_LOCKOUT_REMOVED` | S→C | gt-layout |
| `0x0440` | `SMSG_CALENDAR_EVENT_INVITE_ALERT` | S→C | gt-layout |
| `0x0441` | `SMSG_CALENDAR_EVENT_INVITE_REMOVED_ALERT` | S→C | gt-layout |
| `0x0442` | `SMSG_CALENDAR_EVENT_INVITE_STATUS_ALERT` | S→C native receive registration | native reader; wow_messages absent |
| `0x0443` | `SMSG_CALENDAR_EVENT_REMOVED_ALERT` | S→C | gt-layout |
| `0x0444` | `SMSG_CALENDAR_EVENT_UPDATED_ALERT` | S→C | gt-layout |
| `0x0445` | `SMSG_CALENDAR_EVENT_MODERATOR_STATUS_ALERT` | S→C | gt-layout |
| `0x0447` | `CMSG_CALENDAR_GET_NUM_PENDING` | C→S | gt-layout; native sender |
| `0x0448` | `SMSG_CALENDAR_SEND_NUM_PENDING` | S→C | gt-layout |
| `0x045F` | `CMSG_CALENDAR_EVENT_INVITE_NOTES` | C→S | catalog-only |
| `0x0460` | `SMSG_CALENDAR_EVENT_INVITE_NOTES` | S→C | gt-layout |
| `0x0461` | `SMSG_CALENDAR_EVENT_INVITE_NOTES_ALERT` | S→C | gt-layout |
| `0x0471` | `SMSG_CALENDAR_RAID_LOCKOUT_UPDATED` | S→C | gt-layout |
| `0x04BA` | `CMSG_CALENDAR_EVENT_SIGNUP` | C→S | gt-layout |
| `0x04BB` | `SMSG_CALENDAR_CLEAR_PENDING_ACTION` | S→C | gt-layout |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Calendar event/invitation records preserve 64-bit IDs, full/packed invitee GUIDs, packed event time, signed dungeon IDs, repeat/max-invite fields, masks and multiple nested count widths.
- Request/response and unsolicited alert variants have distinct tails; rank/status/notes/lockout selectors cannot be conflated.
- `CMSG_CALENDAR_GET_NUM_PENDING` (`0x0447`) is an empty C→S request. Native client `CGCalendar__QueryPendingInvites` sends opcode with no body; AzerothCore receives it and replies with distinct `SMSG_CALENDAR_SEND_NUM_PENDING` (`0x0448`). wow_messages declares `msg` and generates both direction traits, but this generic API surface is not evidence for S→C use. No evidence supports admitting a server→client direction.
- `SMSG_CALENDAR_EVENT_INVITE_STATUS_ALERT` (`0x0442`) native client reader reads these fields in order: u64 event ID, u32 event time, raw u32 flags, raw u8 pending marker. Native code masks flags with `0x440` for one behavior and tests pending marker as zero/nonzero; preserve all raw bits/byte. Its parser does not establish trailing-byte policy. Fixture `CAL-INVITE-STATUS-ALERT-RAW` is synthetic expected bytes, not capture. wow_messages has no declaration/codec/test; AzerothCore has matching comment but no exercised server writer. See [native dossier](../tests/fixtures/spec_055/README.md); do not claim two-source agreement.
- No time-zone conversion, scheduling, invitation permission, calendar visibility or lockout policy. Unknown ID values remain representable.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Freeze full calendars with several events/invites/lockouts, every event result/alert tail and distinct ID/GUID values.
- Test negative dungeon sentinel, packed-time boundaries, nested invite counts and empty strings without applying UI invite limits as wire limits.
- Assert `0x0447` is an empty C→S request and its `0x0448` response carries one u32; test exact opcode/direction independently. Do not infer S→C support from wow_messages' generic `msg` traits.
- Test `0x0442` exact 17-byte reader/writer fixture, each truncation point, raw unknown flag preservation, non-boolean nonzero pending marker, and strict trailing rejection under shared contract.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `src/server/game/Handlers/CalendarHandler.cpp`
- `src/server/game/Server/Packets/CalendarPackets.cpp`

Blocking rows (1):

- `0x045F` `CMSG_CALENDAR_EVENT_INVITE_NOTES` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.

`0x0442` native reader evidence closes its field-layout/direction question; wow_messages declaration absence remains documented, not an unresolved wire-layout claim. Codec and tests remain unimplemented with the rest of this spec.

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

### `CMSG_CALENDAR_GET_CALENDAR` (C→S declaration)

Definition: `wow_message_parser/wowm/world/calendar/cmsg_calendar_get_calendar.wowm:1–3`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_calendar_get_calendar.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `CMSG_CALENDAR_GET_EVENT` (C→S declaration)

Definition: `wow_message_parser/wowm/world/calendar/cmsg_calendar_get_event.wowm:1–5`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_calendar_get_event.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
event: Guid<u64>
```

### `CMSG_CALENDAR_GUILD_FILTER` (C→S declaration)

Definition: `wow_message_parser/wowm/world/calendar/cmsg_calendar_guild_filter.wowm:1–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_calendar_guild_filter.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
minimum_level: Level32
maximum_level: Level32
minimum_rank: u32
```

### `CMSG_CALENDAR_ARENA_TEAM` (C→S declaration)

Definition: `wow_message_parser/wowm/world/calendar/cmsg_calendar_arena_team.wowm:1–5`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_calendar_arena_team.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
arena_team: u32
```

### `CMSG_CALENDAR_ADD_EVENT` (C→S declaration)

Definition: `wow_message_parser/wowm/world/calendar/cmsg_calendar_add_event.wowm:9–23`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_calendar_add_event.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
title: CString<NUL>
description: CString<NUL>
event_type: u8
repeatable: Bool<u8>
maximum_invites: u32
dungeon_id: u32
event_time: PackedCalendarTime<u32>
time_zone_time: PackedCalendarTime<u32>
flags: u32
amount_of_invitees: u32; count/length for invitees
invitees: CalendarInvitee[amount_of_invitees]
```

### `CMSG_CALENDAR_UPDATE_EVENT` (C→S declaration)

Definition: `wow_message_parser/wowm/world/calendar/cmsg_calendar_update_event.wowm:1–15`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_calendar_update_event.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
event: Guid<u64>
invite_id: Guid<u64>
title: CString<NUL>
description: CString<NUL>
event_type: u8
repeatable: Bool<u8>
maximum_invites: u32
dungeon_id: u32
event_time: PackedCalendarTime<u32>
time_zone_time: PackedCalendarTime<u32>
flags: u32
```

### `CMSG_CALENDAR_REMOVE_EVENT` (C→S declaration)

Definition: `wow_message_parser/wowm/world/calendar/cmsg_calendar_remove_event.wowm:1–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_calendar_remove_event.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
event: Guid<u64>
invite_id: Guid<u64>
flags: u32
```

### `CMSG_CALENDAR_COPY_EVENT` (C→S declaration)

Definition: `wow_message_parser/wowm/world/calendar/cmsg_calendar_copy_event.wowm:1–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_calendar_copy_event.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
event: Guid<u64>
invite_id: Guid<u64>
time: PackedCalendarTime<u32>
```

### `CMSG_CALENDAR_EVENT_INVITE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/calendar/cmsg_calendar_event_invite.wowm:1–9`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_calendar_event_invite.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
event: Guid<u64>
invite_id: Guid<u64>
name: CString<NUL>
pre_event: Bool<u8>
guild_event: Bool<u8>
```

### `CMSG_CALENDAR_EVENT_RSVP` (C→S declaration)

Definition: `wow_message_parser/wowm/world/calendar/cmsg_calendar_event_rsvp.wowm:16–22`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_calendar_event_rsvp.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
event: Guid<u64>
invite_id: Guid<u64>
status: CalendarStatus<u32; numeric catalog>
```

### `CMSG_CALENDAR_EVENT_REMOVE_INVITE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/calendar/cmsg_calendar_event_remove_invite.wowm:1–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_calendar_event_remove_invite.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
event: Guid<u64>
sender_invite_id: Guid<u64>
invite_id: Guid<u64>
```

### `CMSG_CALENDAR_EVENT_STATUS` (C→S declaration)

Definition: `wow_message_parser/wowm/world/calendar/cmsg_calendar_event_status.wowm:1–8`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_calendar_event_status.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
event: Guid<u64>
invite_id: Guid<u64>
sender_invite_id: Guid<u64>
status: CalendarStatus<u8; numeric catalog>
```

### `CMSG_CALENDAR_EVENT_MODERATOR_STATUS` (C→S declaration)

Definition: `wow_message_parser/wowm/world/calendar/cmsg_calendar_event_moderator_status.wowm:9–16`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_calendar_event_moderator_status.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
event: Guid<u64>
invite_id: Guid<u64>
sender_invite_id: Guid<u64>
rank: CalendarModeratorRank<u8; numeric catalog>
```

### `SMSG_CALENDAR_SEND_CALENDAR` (S→C declaration)

Definition: `wow_message_parser/wowm/world/calendar/smsg_calendar_send_calendar.wowm:55–71`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_calendar_send_calendar.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
amount_of_invites: u32; count/length for invites
invites: SendCalendarInvite[amount_of_invites]
amount_of_events: u32; count/length for events
events: SendCalendarEvent[amount_of_events]
current_time: u32
zone_time: PackedCalendarTime<u32>
amount_of_instances: u32; count/length for instances
instances: SendCalendarInstance[amount_of_instances]
relative_time: u32
amount_of_reset_times: u32; count/length for reset_times
reset_times: SendCalendarResetTime[amount_of_reset_times]
amount_of_holidays: u32; count/length for holidays
holidays: SendCalendarHoliday[amount_of_holidays]
```

### `SMSG_CALENDAR_SEND_EVENT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/calendar/smsg_calendar_send_event.wowm:14–32`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_calendar_send_event.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
send_type: u8
creator: PackedGuid
event_id: Guid<u64>
title: CString<NUL>
description: CString<NUL>
event_type: u8
repeatable: u8
max_invitees: u32
dungeon_id: u32
flags: u32
event_time: PackedCalendarTime<u32>
time_zone_time: PackedCalendarTime<u32>
guild_id: u32
amount_of_invitees: u32; count/length for invitees
invitees: CalendarSendInvitee[amount_of_invitees]
```

### `SMSG_CALENDAR_FILTER_GUILD` (S→C declaration)

Definition: `wow_message_parser/wowm/world/calendar/smsg_calendar_filter_guild.wowm:8–13`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_calendar_filter_guild.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
amount_of_members: u32; count/length for members
members: CalendarMember[amount_of_members]
```

### `SMSG_CALENDAR_ARENA_TEAM` (S→C declaration)

Definition: `wow_message_parser/wowm/world/calendar/smsg_calendar_arena_team.wowm:1–6`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_calendar_arena_team.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
amount_of_members: u32; count/length for members
members: CalendarMember[amount_of_members]
```

### `SMSG_CALENDAR_EVENT_INVITE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/calendar/smsg_calendar_event_invite.wowm:8–21`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_calendar_event_invite.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
invitee: PackedGuid
event_id: Guid<u64>
invite_id: Guid<u64>
level: Level
invite_status: u8
time: CalendarStatusTime<u8; numeric catalog>
if selector(time; PRESENT):
    status_time: PackedCalendarTime<u32>
is_sign_up: Bool<u8>
```

### `SMSG_CALENDAR_EVENT_INVITE_REMOVED` (S→C declaration)

Definition: `wow_message_parser/wowm/world/calendar/smsg_calendar_event_invite_removed.wowm:1–8`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_calendar_event_invite_removed.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
invitee: PackedGuid
event_id: Guid<u64>
flags: u32
show_alert: Bool<u8>
```

### `SMSG_CALENDAR_EVENT_STATUS` (S→C declaration)

Definition: `wow_message_parser/wowm/world/calendar/smsg_calendar_event_status.wowm:1–11`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_calendar_event_status.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
invitee: PackedGuid
event_id: Guid<u64>
event_time: PackedCalendarTime<u32>
flags: u32
status: u8
rank: u8
status_time: PackedCalendarTime<u32>
```

### `SMSG_CALENDAR_COMMAND_RESULT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/calendar/smsg_calendar_command_result.wowm:1–10`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_calendar_command_result.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
unknown1: u32
unknown2: u8
name: CString<NUL>
result: u32
```

### `SMSG_CALENDAR_RAID_LOCKOUT_ADDED` (S→C declaration)

Definition: `wow_message_parser/wowm/world/calendar/smsg_calendar_raid_lockout_added.wowm:1–9`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_calendar_raid_lockout_added.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
time: PackedCalendarTime<u32>
map: Map<u32; numeric catalog>
difficulty: u32
remaining_time: u32
instance_id: Guid<u64>
```

### `SMSG_CALENDAR_RAID_LOCKOUT_REMOVED` (S→C declaration)

Definition: `wow_message_parser/wowm/world/calendar/smsg_calendar_raid_lockout_removed.wowm:1–8`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_calendar_raid_lockout_removed.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
map: Map<u32; numeric catalog>
difficulty: u32
remaining_time: u32
instance_id: Guid<u64>
```

### `SMSG_CALENDAR_EVENT_INVITE_ALERT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/calendar/smsg_calendar_event_invite_alert.wowm:1–15`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_calendar_event_invite_alert.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
event_id: Guid<u64>
title: CString<NUL>
event_time: PackedCalendarTime<u32>
flags: u32
event_type: u32
dungeon_id: u32
invite_id: Guid<u64>
status: u8
rank: u8
event_creator: PackedGuid
invite_sender: PackedGuid
```

### `SMSG_CALENDAR_EVENT_INVITE_REMOVED_ALERT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/calendar/smsg_calendar_event_invite_removed_alert.wowm:1–8`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_calendar_event_invite_removed_alert.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
event_id: Guid<u64>
event_time: PackedCalendarTime<u32>
flags: u32
status: u8
```

### `SMSG_CALENDAR_EVENT_REMOVED_ALERT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/calendar/smsg_calendar_event_removed_alert.wowm:1–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_calendar_event_removed_alert.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
show_alert: Bool<u8>
event_id: Guid<u64>
event_time: PackedCalendarTime<u32>
```

### `SMSG_CALENDAR_EVENT_UPDATED_ALERT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/calendar/smsg_calendar_event_updated_alert.wowm:1–16`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_calendar_event_updated_alert.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
show_alert: Bool<u8>
event_id: Guid<u64>
old_event_time: PackedCalendarTime<u32>
flags: u32
new_event_time: PackedCalendarTime<u32>
event_type: u8
dungeon_id: u32
title: CString<NUL>
description: CString<NUL>
repeatable: u8
max_invitees: u32
unknown_time: PackedCalendarTime<u32>
```

### `SMSG_CALENDAR_EVENT_MODERATOR_STATUS_ALERT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/calendar/smsg_calendar_event_moderator_status_alert.wowm:1–8`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_calendar_event_moderator_status_alert.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
invitee: PackedGuid
event_id: Guid<u64>
rank: u8
show_alert: Bool<u8>
```

### `CMSG_CALENDAR_GET_NUM_PENDING` (C→S declaration)

Native sender evidence establishes empty client request. The wow_messages `msg`
annotation and reverse Rust trait implementation do not establish S→C wire use.

Definition: `wow_message_parser/wowm/world/calendar/cmsg_calendar_get_num_pending.wowm:4–5`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_calendar_get_num_pending.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
empty payload; native client sends opcode only
```

Native evidence: original build-12340 client `CGCalendar__QueryPendingInvites`
at `0x005BBBB0–0x005BBC16` writes opcode `0x0447` with no body fields and calls
`ClientServices__Send` at `0x006B0B50`. AzerothCore
`CalendarHandler.cpp:774–785` receives that request and sends distinct `0x0448`
with u32 count. wow_messages `msg` classification and bidirectional Rust traits
do not prove server→client use. See
[empty-request fixture dossier](../tests/fixtures/spec_055/README.md).

### `SMSG_CALENDAR_SEND_NUM_PENDING` (S→C declaration)

Definition: `wow_message_parser/wowm/world/calendar/smsg_calendar_send_num_pending.wowm:4–8`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_calendar_send_num_pending.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
pending_events: u32
```

### `SMSG_CALENDAR_EVENT_INVITE_NOTES` (S→C declaration)

Definition: `wow_message_parser/wowm/world/calendar/smsg_calendar_event_invite_notes.wowm:2–9`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_calendar_event_invite_notes.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
invitee: PackedGuid
invite_id: Guid<u64>
text: CString<NUL>
unknown: Bool<u8>
```

### `SMSG_CALENDAR_EVENT_INVITE_NOTES_ALERT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/calendar/smsg_calendar_event_invite_notes_alert.wowm:2–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_calendar_event_invite_notes_alert.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
invite_id: Guid<u64>
text: CString<NUL>
```

### `SMSG_CALENDAR_RAID_LOCKOUT_UPDATED` (S→C declaration)

Definition: `wow_message_parser/wowm/world/calendar/smsg_calendar_raid_lockout_updated.wowm:1–9`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_calendar_raid_lockout_updated.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
current_time: PackedCalendarTime<u32>
map: Map<u32; numeric catalog>
difficulty: u32
old_time_to_update: Seconds
new_time_to_update: Seconds
```

### `CMSG_CALENDAR_EVENT_SIGNUP` (C→S declaration)

Definition: `wow_message_parser/wowm/world/calendar/cmsg_calendar_event_signup.wowm:1–6`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_calendar_event_signup.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
event_id: Guid<u64>
tentative: Bool<u8>
```

### `SMSG_CALENDAR_CLEAR_PENDING_ACTION` (S→C declaration)

Definition: `wow_message_parser/wowm/world/calendar/smsg_calendar_clear_pending_action.wowm:1–3`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_calendar_clear_pending_action.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```
