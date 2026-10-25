# SPEC-055: Calendar messages

Status: implemented and archived.

**Delivery:** 36 native-evidenced directional codecs across 36 slots; one
reviewed catalog-only/nonblocking row (`0x045F`); 45 independent synthetic body
fixtures; 18 focused public tests plus one arbitrary-input proptest case. All
admitted conditional shapes, raw values, nested counts, bounded strings, strict
prefixes, and suffix errors are covered.

**Evidence status:** Native direction/layout/branch review and independent
literal fixtures cover every admitted direction. No capture, native execution,
native EOF/trailing-byte behavior, fuzz assurance, or hosted-CI run is claimed.

Prerequisites: [SPEC-054](SPEC-054-achievements.md). Numeric implementation order still applies.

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
| `0x045F` | `CMSG_CALENDAR_EVENT_INVITE_NOTES` | nominal CMSG label only; no direction admitted | bounded catalog-only; no body admitted |
| `0x0460` | `SMSG_CALENDAR_EVENT_INVITE_NOTES` | S→C | gt-layout |
| `0x0461` | `SMSG_CALENDAR_EVENT_INVITE_NOTES_ALERT` | S→C | gt-layout |
| `0x0471` | `SMSG_CALENDAR_RAID_LOCKOUT_UPDATED` | S→C | gt-layout |
| `0x04BA` | `CMSG_CALENDAR_EVENT_SIGNUP` | C→S | gt-layout |
| `0x04BB` | `SMSG_CALENDAR_CLEAR_PENDING_ACTION` | S→C | gt-layout |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](../CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Calendar event/invitation records preserve 64-bit IDs, full/packed invitee GUIDs, packed event time, repeat/max-invite fields, masks and multiple nested count widths. Dungeon-ID signedness is message-specific: request and alert layouts retain their documented signed fields, while `SMSG_CALENDAR_SEND_EVENT` (`0x0437`) and the `0x0436` event records carry raw `u32` dungeon IDs; `0x0440` event type is a raw `u32` while its dungeon ID remains `i32`. `0x0436` event-type words, holiday region/looping/priority/filter words, and holiday durations are also raw `u32`. Native signed map interpretation applies only to `0x043F`; `0x0436` lockout/reset words and all `0x0471` map/difficulty/reset words are raw `u32`, including high-bit values.
- Request/response and unsolicited alert variants have distinct tails; rank/status/notes/lockout selectors cannot be conflated.
- `CMSG_CALENDAR_GET_NUM_PENDING` (`0x0447`) is an empty C→S request. Native client `CGCalendar__QueryPendingInvites` sends opcode with no body; AzerothCore receives it and replies with distinct `SMSG_CALENDAR_SEND_NUM_PENDING` (`0x0448`). wow_messages declares `msg` and generates both direction traits, but this generic API surface is not evidence for S→C use. No evidence supports admitting a server→client direction.
- `SMSG_CALENDAR_EVENT_INVITE_ALERT` (`0x0440`) event type is an uninterpreted raw `u32`: native `ProcessInviteAlert` reads a 32-bit word at `0x005C3B53`, pinned wow_messages declares `u32`, and AzerothCore `CalendarMgr.cpp:610` writes `uint32(calendarEvent.GetType())`. Independent fixture `S055-0440-SC-INVITE-ALERT-HIGH-EVENT-TYPE` exercises `0x80000004`; no signed interpretation or catalog restriction applies. Its dungeon ID is a separate signed `i32` field.
- `SMSG_CALENDAR_EVENT_INVITE_STATUS_ALERT` (`0x0442`) native client reader reads these fields in order: u64 event ID, u32 event time, raw u32 flags, raw u8 pending marker. Native code masks flags with `0x440` for one behavior and tests pending marker as zero/nonzero; preserve all raw bits/byte. Its parser does not establish trailing-byte policy. Fixture `CAL-INVITE-STATUS-ALERT-RAW` is synthetic expected bytes, not capture. wow_messages has no declaration/codec/test; AzerothCore has matching comment but no exercised server writer. See [native dossier](../../tests/fixtures/spec_055/README.md); do not claim two-source agreement.
- No time-zone conversion, scheduling, invitation permission, calendar visibility or lockout policy. Unknown ID values remain representable.
- NUL-terminated calendar strings are byte strings; require terminator and preserve bytes without UTF-8 policy. For S→C messages, enforce evidenced native destination capacities (including NUL): `0x043D` strings 128/48 bytes; `0x0436` title 128 and holiday filename 64; `0x0437` title 128, description 1024, and invite notes 128; `0x0440` title 128; `0x0444` title 128 and description 1024; `0x0460`/`0x0461` notes 128. Reject over-capacity text (max payload capacity minus one); never truncate. Native `0x0437`, `0x0460`, and `0x0461` notes readers pass `0x7fffffff` to `GetString` with 128-byte destinations, so codecs must cap these at 127 bytes to avoid constructing memory-unsafe client inputs. This is a documented native bug, not a claim native safely rejects overlong notes. C→S strings have no corresponding native receiver cap established here; do not reuse these S→C destination sizes as request limits.
- Native request writers adjudicate these candidate conflicts: `0x042D` omits invite count/records when `flags & 0x40 != 0`; `0x042F` ends with one u8 derived from `(flags & 0x440) != 0`, not a u32 flag word; `0x0433` starts with packed invitee GUID then invite ID, moderator invite ID, event ID as u64; `0x0434`/`0x0435` start with packed invitee GUID and use u32 status/rank selectors. `0x043F` reads map ID as signed i32; negative values select a one-field native reader branch, otherwise u32 difficulty/reset words and a u64 instance ID follow. The `0x0436` lockout/reset records and all `0x0471` words are unsigned raw u32; do not interpret their high bits as negative. For `0x043D`, native `GetString` calls read two NUL strings at capacities 128/48; AzerothCore's first zero byte is the empty first string, but no native server writer or nonempty first-string value is evidenced. `0x0444` always has the full update-alert body even though native skips its suffix when no current event matches. See native dossier for exact paths and unresolved evidence limits.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](../CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Freeze full calendars with several events/invites/lockouts, every event result/alert tail and distinct ID/GUID values. For each bounded S→C CString, test text at capacity−1 and capacity bytes; for notes, verify 127-byte text succeeds and 128-byte text fails without truncation.
- Test negative dungeon sentinel, packed-time boundaries, nested invite counts and empty strings without applying UI invite limits as wire limits. Fixture `S055-0440-SC-INVITE-ALERT-HIGH-EVENT-TYPE` verifies raw `u32` event type `0x80000004` on read/write.
- Assert `0x0447` is an empty C→S request and its `0x0448` response carries one u32; test exact opcode/direction independently. Do not infer S→C support from wow_messages' generic `msg` traits.
- Test `0x0442` exact 17-byte reader/writer fixture, each truncation point, raw unknown flag preservation, non-boolean nonzero pending marker, and strict trailing rejection under shared contract.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](../COVERAGE.md); registration status is not a wire-validity rule.

Reviewed pinned-source entry points include AzerothCore
`src/server/game/Handlers/CalendarHandler.cpp`,
`src/server/game/Server/Packets/CalendarPackets.cpp`,
`src/server/game/Calendar/CalendarMgr.cpp`, `src/server/game/Guilds/Guild.cpp`,
and `src/server/game/Battlegrounds/ArenaTeam.cpp`; wow_messages declarations,
manual/generated codecs, helpers, and available tests are indexed in the native
dossier. Exact pins and per-row locators are recorded there.

The [native review dossier](../../tests/fixtures/spec_055/native-review.md)
records per-row native reader/writer paths, control-flow branches, pinned-source
adjudications, and known hazards. The [fixture index](../../tests/fixtures/spec_055/README.md)
contains independent exact-byte expectations for every admitted direction and
conditional branch. `0x045F` is bounded catalog-only: no direction/body admitted,
with no empty-body or absent-traffic claim. Codec/test implementation is
complete for all admitted rows. The literals are independently assembled,
not captures or oracle-encoder output. Tests include arbitrary-input properties;
no dedicated fuzz target or smoke-run infrastructure exists, so fuzz assurance
remains an explicit gap.

The archived implementation passed `cargo +nightly fmt --all --check`,
`cargo clippy --all-targets --all-features -- -D warnings`,
`cargo test --all-features`, `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps
--all-features`, `make check`, `cargo test`, and
`cargo test --no-default-features`. The raw-u32 event-type correction passed
focused `cargo test --test spec_055` and `make check`, including the high-bit
event-type regression. `make check` includes architecture tests and doctests.
No hosted CI, native capture, native execution, or EOF behavior is claimed.

## Reviewed wire-contract appendix

Field order below is the native build-12340 contract established by the linked
dossier. Scalars are little-endian unless the field evidence says otherwise;
raw status/flag/marker values are preserved. Source discrepancies are resolved
by native evidence and recorded in the dossier. Source constants and ranges
are observations, not automatically valid input restrictions.

### `CMSG_CALENDAR_GET_CALENDAR` (C→S declaration)

Definition: `wow_message_parser/wowm/world/calendar/cmsg_calendar_get_calendar.wowm:1–3`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_calendar_get_calendar.rs`.

Independent local expected-byte fixture(s): see indexed ID(s) in
[tests/fixtures/spec_055/README.md](../../tests/fixtures/spec_055/README.md).

```text
(empty payload in this reference declaration; verify native applicability)
```

### `CMSG_CALENDAR_GET_EVENT` (C→S declaration)

Definition: `wow_message_parser/wowm/world/calendar/cmsg_calendar_get_event.wowm:1–5`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_calendar_get_event.rs`.

Independent local expected-byte fixture(s): see indexed ID(s) in
[tests/fixtures/spec_055/README.md](../../tests/fixtures/spec_055/README.md).

```text
event: Guid<u64>
```

### `CMSG_CALENDAR_GUILD_FILTER` (C→S declaration)

Definition: `wow_message_parser/wowm/world/calendar/cmsg_calendar_guild_filter.wowm:1–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_calendar_guild_filter.rs`.

Independent local expected-byte fixture(s): see indexed ID(s) in
[tests/fixtures/spec_055/README.md](../../tests/fixtures/spec_055/README.md).

```text
minimum_level: Level32
maximum_level: Level32
minimum_rank: u32
```

### `CMSG_CALENDAR_ARENA_TEAM` (C→S declaration)

Definition: `wow_message_parser/wowm/world/calendar/cmsg_calendar_arena_team.wowm:1–5`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_calendar_arena_team.rs`.

Independent local expected-byte fixture(s): see indexed ID(s) in
[tests/fixtures/spec_055/README.md](../../tests/fixtures/spec_055/README.md).

```text
arena_team: u32
```

### `CMSG_CALENDAR_ADD_EVENT` (C→S declaration)

Definition: `wow_message_parser/wowm/world/calendar/cmsg_calendar_add_event.wowm:9–23`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_calendar_add_event.rs`.

Independent local expected-byte fixture(s): see indexed ID(s) in
[tests/fixtures/spec_055/README.md](../../tests/fixtures/spec_055/README.md).

```text
title: CString<NUL>
description: CString<NUL>
event_type: u8
repeatable: raw u8
maximum_invites: u32
dungeon_id: i32
event_time: PackedCalendarTime<u32>
time_zone_time: PackedCalendarTime<u32>
flags: raw u32
if (flags & 0x40) == 0:
    amount_of_invitees: u32; count/length for invitees
    invitees: CalendarInvitee[amount_of_invitees]
else:
    invite count and invitees are omitted
CalendarInvitee: packed GUID, raw status u8, raw moderator-rank u8
```

### `CMSG_CALENDAR_UPDATE_EVENT` (C→S declaration)

Definition: `wow_message_parser/wowm/world/calendar/cmsg_calendar_update_event.wowm:1–15`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_calendar_update_event.rs`.

Independent local expected-byte fixture(s): see indexed ID(s) in
[tests/fixtures/spec_055/README.md](../../tests/fixtures/spec_055/README.md).

```text
event: Guid<u64>
invite_id: Guid<u64>
title: CString<NUL>
description: CString<NUL>
event_type: u8
repeatable: raw u8
maximum_invites: u32
dungeon_id: i32
event_time: PackedCalendarTime<u32>
time_zone_time: PackedCalendarTime<u32>
flags: raw u32
```

### `CMSG_CALENDAR_REMOVE_EVENT` (C→S declaration)

Definition: `wow_message_parser/wowm/world/calendar/cmsg_calendar_remove_event.wowm:1–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_calendar_remove_event.rs`.

Independent local expected-byte fixture(s): see indexed ID(s) in
[tests/fixtures/spec_055/README.md](../../tests/fixtures/spec_055/README.md).

```text
event_id: u64
moderator_invite_id: u64
guild_event_marker: raw u8; native derives 0/1 from `(event_flags & 0x440) != 0`
```

### `CMSG_CALENDAR_COPY_EVENT` (C→S declaration)

Definition: `wow_message_parser/wowm/world/calendar/cmsg_calendar_copy_event.wowm:1–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_calendar_copy_event.rs`.

Independent local expected-byte fixture(s): see indexed ID(s) in
[tests/fixtures/spec_055/README.md](../../tests/fixtures/spec_055/README.md).

```text
event: Guid<u64>
invite_id: Guid<u64>
time: PackedCalendarTime<u32>
```

### `CMSG_CALENDAR_EVENT_INVITE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/calendar/cmsg_calendar_event_invite.wowm:1–9`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_calendar_event_invite.rs`.

Independent local expected-byte fixture(s): see indexed ID(s) in
[tests/fixtures/spec_055/README.md](../../tests/fixtures/spec_055/README.md).

```text
event: Guid<u64>
invite_id: Guid<u64>
name: CString<NUL>
pre_event: raw u8
guild_event: raw u8
```

### `CMSG_CALENDAR_EVENT_RSVP` (C→S declaration)

Definition: `wow_message_parser/wowm/world/calendar/cmsg_calendar_event_rsvp.wowm:16–22`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_calendar_event_rsvp.rs`.

Independent local expected-byte fixture(s): see indexed ID(s) in
[tests/fixtures/spec_055/README.md](../../tests/fixtures/spec_055/README.md).

```text
event: Guid<u64>
invite_id: Guid<u64>
status: raw u32
```

### `CMSG_CALENDAR_EVENT_REMOVE_INVITE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/calendar/cmsg_calendar_event_remove_invite.wowm:1–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_calendar_event_remove_invite.rs`.

Independent local expected-byte fixture(s): see indexed ID(s) in
[tests/fixtures/spec_055/README.md](../../tests/fixtures/spec_055/README.md).

```text
invitee: packed GUID
event_invite_id: u64
moderator_invite_id: u64
event_id: u64
```

### `CMSG_CALENDAR_EVENT_STATUS` (C→S declaration)

Definition: `wow_message_parser/wowm/world/calendar/cmsg_calendar_event_status.wowm:1–8`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_calendar_event_status.rs`.

Independent local expected-byte fixture(s): see indexed ID(s) in
[tests/fixtures/spec_055/README.md](../../tests/fixtures/spec_055/README.md).

```text
invitee: packed GUID
event_id: u64
event_invite_id: u64
moderator_invite_id: u64
status: raw u32
```

### `CMSG_CALENDAR_EVENT_MODERATOR_STATUS` (C→S declaration)

Definition: `wow_message_parser/wowm/world/calendar/cmsg_calendar_event_moderator_status.wowm:9–16`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_calendar_event_moderator_status.rs`.

Independent local expected-byte fixture(s): see indexed ID(s) in
[tests/fixtures/spec_055/README.md](../../tests/fixtures/spec_055/README.md).

```text
invitee: packed GUID
event_id: u64
event_invite_id: u64
moderator_invite_id: u64
rank: raw u32
```

### `SMSG_CALENDAR_SEND_CALENDAR` (S→C declaration)

Definition: `wow_message_parser/wowm/world/calendar/smsg_calendar_send_calendar.wowm:55–71`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_calendar_send_calendar.rs`.

Independent local expected-byte fixture(s): see indexed ID(s) in
[tests/fixtures/spec_055/README.md](../../tests/fixtures/spec_055/README.md).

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

CalendarLockout: map_id u32, difficulty u32, reset_duration u32, instance_id u64
CalendarReset: map_id u32, period u32, offset u32
```

### `SMSG_CALENDAR_SEND_EVENT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/calendar/smsg_calendar_send_event.wowm:14–32`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_calendar_send_event.rs`.

Independent local expected-byte fixture(s): see indexed ID(s) in
[tests/fixtures/spec_055/README.md](../../tests/fixtures/spec_055/README.md).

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

Independent local expected-byte fixture(s): see indexed ID(s) in
[tests/fixtures/spec_055/README.md](../../tests/fixtures/spec_055/README.md).

```text
amount_of_members: u32; count/length for members
members: CalendarMember[amount_of_members]
```

### `SMSG_CALENDAR_ARENA_TEAM` (S→C declaration)

Definition: `wow_message_parser/wowm/world/calendar/smsg_calendar_arena_team.wowm:1–6`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_calendar_arena_team.rs`.

Independent local expected-byte fixture(s): see indexed ID(s) in
[tests/fixtures/spec_055/README.md](../../tests/fixtures/spec_055/README.md).

```text
amount_of_members: u32; count/length for members
members: CalendarMember[amount_of_members]
```

### `SMSG_CALENDAR_EVENT_INVITE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/calendar/smsg_calendar_event_invite.wowm:8–21`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_calendar_event_invite.rs`.

Independent local expected-byte fixture(s): see indexed ID(s) in
[tests/fixtures/spec_055/README.md](../../tests/fixtures/spec_055/README.md).

```text
invitee: PackedGuid
event_id: u64
invite_id: u64
level: raw u8
status: raw u8
invite_type: raw u8
if invite_type == 1:
    response_time: u32
clear_pending_marker: raw u8
```

### `SMSG_CALENDAR_EVENT_INVITE_REMOVED` (S→C declaration)

Definition: `wow_message_parser/wowm/world/calendar/smsg_calendar_event_invite_removed.wowm:1–8`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_calendar_event_invite_removed.rs`.

Independent local expected-byte fixture(s): see indexed ID(s) in
[tests/fixtures/spec_055/README.md](../../tests/fixtures/spec_055/README.md).

```text
invitee: PackedGuid
event_id: Guid<u64>
flags: u32
clear_pending_marker: raw u8
```

### `SMSG_CALENDAR_EVENT_STATUS` (S→C declaration)

Definition: `wow_message_parser/wowm/world/calendar/smsg_calendar_event_status.wowm:1–11`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_calendar_event_status.rs`.

Independent local expected-byte fixture(s): see indexed ID(s) in
[tests/fixtures/spec_055/README.md](../../tests/fixtures/spec_055/README.md).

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

Independent local expected-byte fixture(s): see indexed ID(s) in
[tests/fixtures/spec_055/README.md](../../tests/fixtures/spec_055/README.md).

```text
result_context: u32
parameter: CString<NUL> (native destination capacity 128)
secondary_text: CString<NUL> (native destination capacity 48)
result: raw u32
```

### `SMSG_CALENDAR_RAID_LOCKOUT_ADDED` (S→C declaration)

Definition: `wow_message_parser/wowm/world/calendar/smsg_calendar_raid_lockout_added.wowm:1–9`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_calendar_raid_lockout_added.rs`.

Independent local expected-byte fixture(s): see indexed ID(s) in
[tests/fixtures/spec_055/README.md](../../tests/fixtures/spec_055/README.md).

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

Independent local expected-byte fixture(s): see indexed ID(s) in
[tests/fixtures/spec_055/README.md](../../tests/fixtures/spec_055/README.md).

```text
map_id: i32
if map_id < 0:
    no additional fields
else:
    difficulty: u32
    remaining_time: u32
    instance_id: u64
```

### `SMSG_CALENDAR_EVENT_INVITE_ALERT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/calendar/smsg_calendar_event_invite_alert.wowm:1–15`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_calendar_event_invite_alert.rs`.

Independent local expected-byte fixture(s): see indexed ID(s) in
[tests/fixtures/spec_055/README.md](../../tests/fixtures/spec_055/README.md).

```text
event_id: Guid<u64>
title: CString<NUL>
event_time: PackedCalendarTime<u32>
flags: u32
event_type: u32
dungeon_id: i32
invite_id: u64
status: u8
rank: u8
event_creator: PackedGuid
invite_sender: PackedGuid
```

### `SMSG_CALENDAR_EVENT_INVITE_REMOVED_ALERT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/calendar/smsg_calendar_event_invite_removed_alert.wowm:1–8`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_calendar_event_invite_removed_alert.rs`.

Independent local expected-byte fixture(s): see indexed ID(s) in
[tests/fixtures/spec_055/README.md](../../tests/fixtures/spec_055/README.md).

```text
event_id: Guid<u64>
event_time: PackedCalendarTime<u32>
flags: u32
status: u8
```

### `SMSG_CALENDAR_EVENT_REMOVED_ALERT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/calendar/smsg_calendar_event_removed_alert.wowm:1–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_calendar_event_removed_alert.rs`.

Independent local expected-byte fixture(s): see indexed ID(s) in
[tests/fixtures/spec_055/README.md](../../tests/fixtures/spec_055/README.md).

```text
clear_pending_marker: raw u8
event_id: Guid<u64>
event_time: PackedCalendarTime<u32>
```

### `SMSG_CALENDAR_EVENT_UPDATED_ALERT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/calendar/smsg_calendar_event_updated_alert.wowm:1–16`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_calendar_event_updated_alert.rs`.

Independent local expected-byte fixture(s): see indexed ID(s) in
[tests/fixtures/spec_055/README.md](../../tests/fixtures/spec_055/README.md).

```text
show_alert_marker: raw u8
event_id: Guid<u64>
old_event_time: PackedCalendarTime<u32>
flags: u32
new_event_time: PackedCalendarTime<u32>
event_type: u8
dungeon_id: i32
title: CString<NUL> (native destination capacity 128)
description: CString<NUL> (native destination capacity 1024)
repeatable: u8
max_invitees: u32
unknown_time: PackedCalendarTime<u32>
```

### `SMSG_CALENDAR_EVENT_MODERATOR_STATUS_ALERT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/calendar/smsg_calendar_event_moderator_status_alert.wowm:1–8`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_calendar_event_moderator_status_alert.rs`.

Independent local expected-byte fixture(s): see indexed ID(s) in
[tests/fixtures/spec_055/README.md](../../tests/fixtures/spec_055/README.md).

```text
invitee: PackedGuid
event_id: Guid<u64>
rank: raw u8
clear_pending_marker: raw u8
```

### `CMSG_CALENDAR_GET_NUM_PENDING` (C→S declaration)

Native sender evidence establishes empty client request. The wow_messages `msg`
annotation and reverse Rust trait implementation do not establish S→C wire use.

Definition: `wow_message_parser/wowm/world/calendar/cmsg_calendar_get_num_pending.wowm:4–5`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_calendar_get_num_pending.rs`.

Independent local expected-byte fixture(s): see indexed ID(s) in
[tests/fixtures/spec_055/README.md](../../tests/fixtures/spec_055/README.md).

```text
empty payload; native client sends opcode only
```

Native evidence: original build-12340 client `CGCalendar__QueryPendingInvites`
at `0x005BBBB0–0x005BBC16` writes opcode `0x0447` with no body fields and calls
`ClientServices__Send` at `0x006B0B50`. AzerothCore
`CalendarHandler.cpp:774–785` receives that request and sends distinct `0x0448`
with u32 count. wow_messages `msg` classification and bidirectional Rust traits
do not prove server→client use. See
[empty-request fixture dossier](../../tests/fixtures/spec_055/README.md).

### `SMSG_CALENDAR_SEND_NUM_PENDING` (S→C declaration)

Definition: `wow_message_parser/wowm/world/calendar/smsg_calendar_send_num_pending.wowm:4–8`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_calendar_send_num_pending.rs`.

Independent local expected-byte fixture(s): see indexed ID(s) in
[tests/fixtures/spec_055/README.md](../../tests/fixtures/spec_055/README.md).

```text
pending_events: u32
```

### `SMSG_CALENDAR_EVENT_INVITE_NOTES` (S→C declaration)

Definition: `wow_message_parser/wowm/world/calendar/smsg_calendar_event_invite_notes.wowm:2–9`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_calendar_event_invite_notes.rs`.

Independent local expected-byte fixture(s): see indexed ID(s) in
[tests/fixtures/spec_055/README.md](../../tests/fixtures/spec_055/README.md).

```text
invitee: PackedGuid
event_id: u64
notes: CString<NUL> (native destination capacity 128 including NUL; codec payload maximum 127 bytes)
clear_pending_marker: raw u8
```

### `SMSG_CALENDAR_EVENT_INVITE_NOTES_ALERT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/calendar/smsg_calendar_event_invite_notes_alert.wowm:2–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_calendar_event_invite_notes_alert.rs`.

Independent local expected-byte fixture(s): see indexed ID(s) in
[tests/fixtures/spec_055/README.md](../../tests/fixtures/spec_055/README.md).

```text
event_id: u64
notes: CString<NUL> (native destination capacity 128 including NUL; codec payload maximum 127 bytes)
```

### `SMSG_CALENDAR_RAID_LOCKOUT_UPDATED` (S→C declaration)

Definition: `wow_message_parser/wowm/world/calendar/smsg_calendar_raid_lockout_updated.wowm:1–9`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_calendar_raid_lockout_updated.rs`.

Independent local expected-byte fixture(s): see indexed ID(s) in
[tests/fixtures/spec_055/README.md](../../tests/fixtures/spec_055/README.md).

```text
current_time: PackedCalendarTime<u32>
map_id: u32
difficulty: u32
old_time_to_update: u32
new_time_to_update: u32
```

### `CMSG_CALENDAR_EVENT_SIGNUP` (C→S declaration)

Definition: `wow_message_parser/wowm/world/calendar/cmsg_calendar_event_signup.wowm:1–6`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_calendar_event_signup.rs`.

Independent local expected-byte fixture(s): see indexed ID(s) in
[tests/fixtures/spec_055/README.md](../../tests/fixtures/spec_055/README.md).

```text
event_id: Guid<u64>
tentative_marker: raw u8
```

### `SMSG_CALENDAR_CLEAR_PENDING_ACTION` (S→C declaration)

Definition: `wow_message_parser/wowm/world/calendar/smsg_calendar_clear_pending_action.wowm:1–3`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_calendar_clear_pending_action.rs`.

Independent local expected-byte fixture(s): see indexed ID(s) in
[tests/fixtures/spec_055/README.md](../../tests/fixtures/spec_055/README.md).

```text
(empty payload in this reference declaration; verify native applicability)
```
