# SPEC-055: native calendar evidence and independent body fixtures

Target: unmodified build 12340, world bodies only. All payloads are synthetic
independent expectations, not captures. Fixture files contain literal octets;
public codec tests exercise every admitted direction and conditional branch. Native wire findings and source
adjudications: [native-review.md](native-review.md).

| ID / file | Opcode / direction | Bytes | Expected layout / branch |
| --- | --- | ---: | --- |
| [S055-0429-CS-EMPTY](S055-0429-CS-EMPTY.hex) | `0x0429` C→S | 0 | Empty calendar request |
| [S055-042A-CS-EVENT-ID](S055-042A-CS-EVENT-ID.hex) | `0x042A` C→S | 8 | One event ID |
| [S055-042B-CS-GUILD-FILTER](S055-042B-CS-GUILD-FILTER.hex) | `0x042B` C→S | 12 | Three u32 selectors |
| [S055-042C-CS-ARENA-TEAM](S055-042C-CS-ARENA-TEAM.hex) | `0x042C` C→S | 4 | One u32 arena-team ID |
| [S055-042D-CS-ADD-EVENT-INVITES](S055-042D-CS-ADD-EVENT-INVITES.hex) | `0x042D` C→S | 41 | Invite-list branch (`flags & 0x40 == 0`), one packed GUID and two raw u8 selectors |
| [S055-042D-CS-ADD-EVENT-OMITTED-INVITES](S055-042D-CS-ADD-EVENT-OMITTED-INVITES.hex) | `0x042D` C→S | 26 | Omitted invite-list branch (`flags & 0x40 != 0`) |
| [S055-042E-CS-UPDATE-EVENT](S055-042E-CS-UPDATE-EVENT.hex) | `0x042E` C→S | 42 | Two u64 IDs, two C strings, raw selectors and time words |
| [S055-042F-CS-REMOVE-EVENT](S055-042F-CS-REMOVE-EVENT.hex) | `0x042F` C→S | 17 | Two u64 IDs plus derived u8 marker |
| [S055-0430-CS-COPY-EVENT](S055-0430-CS-COPY-EVENT.hex) | `0x0430` C→S | 20 | Two u64 IDs plus packed calendar word |
| [S055-0431-CS-EVENT-INVITE](S055-0431-CS-EVENT-INVITE.hex) | `0x0431` C→S | 20 | Two IDs, NUL name, two raw markers |
| [S055-0432-CS-EVENT-RSVP](S055-0432-CS-EVENT-RSVP.hex) | `0x0432` C→S | 20 | Two u64 IDs plus u32 status |
| [S055-0433-CS-REMOVE-INVITE](S055-0433-CS-REMOVE-INVITE.hex) | `0x0433` C→S | 33 | Packed invitee GUID, invite ID, moderator invite ID, event ID |
| [S055-0433-CS-REMOVE-INVITE-SELECTED-ZERO](S055-0433-CS-REMOVE-INVITE-SELECTED-ZERO.hex) | `0x0433` C→S | 27 | Noncanonical packed GUID selects a zero octet; three u64 IDs follow |
| [S055-0433-CS-REMOVE-INVITE-CANONICAL](S055-0433-CS-REMOVE-INVITE-CANONICAL.hex) | `0x0433` C→S | 26 | Expected canonical encoding of selected-zero fixture; zero GUID octet omitted |
| [S055-0434-CS-EVENT-STATUS](S055-0434-CS-EVENT-STATUS.hex) | `0x0434` C→S | 37 | Packed GUID, three u64 IDs, u32 status |
| [S055-0435-CS-MODERATOR-STATUS](S055-0435-CS-MODERATOR-STATUS.hex) | `0x0435` C→S | 37 | Packed GUID, three u64 IDs, u32 rank |
| [S055-0436-SC-CALENDAR-MULTI](S055-0436-SC-CALENDAR-MULTI.hex) | `0x0436` S→C | 401 | Two pending invites, two events, two lockouts, two resets, one full holiday record; high-bit event/dungeon/holiday/lockout/reset u32 values and fixed 26/10/10 arrays |
| [S055-0436-SC-CALENDAR-EMPTY](S055-0436-SC-CALENDAR-EMPTY.hex) | `0x0436` S→C | 32 | All five record counts and other fixed header words are zero |
| [S055-0437-SC-EVENT-ONE-INVITE](S055-0437-SC-EVENT-ONE-INVITE.hex) | `0x0437` S→C | 82 | Full event body with `dungeon_id = u32::MAX` (high-bit regression), one invite, bounded notes |
| [S055-0438-SC-FILTER-GUILD-TWO](S055-0438-SC-FILTER-GUILD-TWO.hex) | `0x0438` S→C | 10 | Two packed-GUID/level records |
| [S055-0438-SC-FILTER-GUILD-EMPTY](S055-0438-SC-FILTER-GUILD-EMPTY.hex) | `0x0438` S→C | 4 | Zero member count |
| [S055-0439-SC-ARENA-TEAM-TWO](S055-0439-SC-ARENA-TEAM-TWO.hex) | `0x0439` S→C | 10 | Two packed-GUID/level records |
| [S055-043A-SC-INVITE-NO-TIME](S055-043A-SC-INVITE-NO-TIME.hex) | `0x043A` S→C | 29 | Invite type other than 1; no response-time word |
| [S055-043A-SC-INVITE-WITH-TIME](S055-043A-SC-INVITE-WITH-TIME.hex) | `0x043A` S→C | 33 | Invite type 1; response-time word present |
| [S055-043B-SC-INVITE-REMOVED](S055-043B-SC-INVITE-REMOVED.hex) | `0x043B` S→C | 22 | Packed GUID, event ID, raw flags, marker |
| [S055-043C-SC-INVITE-STATUS](S055-043C-SC-INVITE-STATUS.hex) | `0x043C` S→C | 31 | Packed GUID, event/time/flags/status/rank/response values |
| [S055-043D-SC-COMMAND-RESULT](S055-043D-SC-COMMAND-RESULT.hex) | `0x043D` S→C | 11 | u32, empty C string, nonempty C string, u32 |
| [S055-043E-SC-LOCKOUT-ADDED](S055-043E-SC-LOCKOUT-ADDED.hex) | `0x043E` S→C | 24 | Packed time and unsigned map/difficulty/reset words plus full ID |
| [S055-043F-SC-LOCKOUT-REMOVED-NEGATIVE-MAP](S055-043F-SC-LOCKOUT-REMOVED-NEGATIVE-MAP.hex) | `0x043F` S→C | 4 | Negative signed map sentinel; native reads no conditional suffix |
| [S055-043F-SC-LOCKOUT-REMOVED-LOCKOUT](S055-043F-SC-LOCKOUT-REMOVED-LOCKOUT.hex) | `0x043F` S→C | 20 | Nonnegative map and full difficulty/reset/instance suffix |
| [S055-043F-SC-LOCKOUT-REMOVED-ZERO-MAP](S055-043F-SC-LOCKOUT-REMOVED-ZERO-MAP.hex) | `0x043F` S→C | 20 | Zero map takes nonnegative branch: difficulty 3, reset 60, instance ID `0x0102030405060708` |
| [S055-0440-SC-INVITE-ALERT](S055-0440-SC-INVITE-ALERT.hex) | `0x0440` S→C | 58 | Invite alert with title, raw selectors, two packed GUIDs |
| [S055-0440-SC-INVITE-ALERT-HIGH-EVENT-TYPE](S055-0440-SC-INVITE-ALERT-HIGH-EVENT-TYPE.hex) | `0x0440` S→C | 58 | High-bit raw u32 event type `0x80000004` |
| [S055-0441-SC-INVITE-REMOVED-ALERT](S055-0441-SC-INVITE-REMOVED-ALERT.hex) | `0x0441` S→C | 17 | Event/time/flags and raw status |
| [CAL-INVITE-STATUS-ALERT-RAW](calendar-event-invite-status-alert.hex) | `0x0442` S→C | 17 | Native reader: event ID, time, raw u32 flags, raw u8 marker |
| [S055-0443-SC-EVENT-REMOVED-ALERT](S055-0443-SC-EVENT-REMOVED-ALERT.hex) | `0x0443` S→C | 13 | Raw marker, event ID, packed time |
| [S055-0444-SC-EVENT-UPDATED-ALERT](S055-0444-SC-EVENT-UPDATED-ALERT.hex) | `0x0444` S→C | 53 | Full update body despite client state-dependent suffix consumption |
| [S055-0445-SC-MODERATOR-STATUS-ALERT](S055-0445-SC-MODERATOR-STATUS-ALERT.hex) | `0x0445` S→C | 19 | Packed GUID, event ID, raw rank and marker |
| [CAL-GET-NUM-PENDING-EMPTY](calendar-get-num-pending-empty.hex) | `0x0447` C→S | 0 | Native empty request; distinct from response |
| [S055-0448-SC-PENDING-COUNT](S055-0448-SC-PENDING-COUNT.hex) | `0x0448` S→C | 4 | One u32 pending count |
| [S055-0460-SC-INVITE-NOTES](S055-0460-SC-INVITE-NOTES.hex) | `0x0460` S→C | 24 | Packed GUID, event ID, bounded notes, raw marker |
| [S055-0461-SC-INVITE-NOTES-ALERT](S055-0461-SC-INVITE-NOTES-ALERT.hex) | `0x0461` S→C | 20 | Event ID and bounded notes |
| [S055-0471-SC-LOCKOUT-UPDATED](S055-0471-SC-LOCKOUT-UPDATED.hex) | `0x0471` S→C | 20 | Time and four high-bit raw u32 map/difficulty/reset words |
| [S055-04BA-CS-SIGNUP](S055-04BA-CS-SIGNUP.hex) | `0x04BA` C→S | 9 | Event ID and raw tentative marker |
| [S055-04BB-SC-EMPTY](S055-04BB-SC-EMPTY.hex) | `0x04BB` S→C | 0 | Active native handler clears pending state without body reads |

`0x045F` is bounded catalog-only: no direction/body admitted, therefore no
packet fixture or empty-body claim. These fixture IDs cover each admitted
message direction and conditional branch. Bytes are independently assembled
from the reviewed field order and hand-selected values; they are not native
captures or oracle-encoder output. Source pins, direct native call/branch
locators, and discrepancies are recorded in [native-review.md](native-review.md).

## Additional zero-count and packed-GUID literals

All five added files contain synthetic build-12340 body bytes, not captures or
oracle output. The zero-map fixture independently freezes the nonnegative
`0x043F` branch; native `CGCalendar__ProcessLockoutRemoved` at `0x005C07E0`
reads map as signed i32 and reads difficulty/reset/instance fields when map is
nonnegative. The empty `0x0436` body contains eight zero u32 words (all five
counts plus current time, zone time, and relative time); native handler
`0x005C29C0` reads those fixed words and skips all zero-count loops. The empty `0x0438` body is one zero u32 member count;
native `ProcessInitialInviteList` at `0x005F2F90` then performs no record reads.

For `0x0433`, the selected-zero input uses packed GUID mask `0x03`, GUID bytes
`01 00`, then invite ID 1, moderator invite ID 2, and event ID 3. This is a
synthetic noncanonical representation regression; it does not claim the native
sender emits selected zero octets. The separate canonical-output fixture omits
the zero GUID octet while preserving all IDs. Native request writer
`CGCalendarEvent::RemoveInvite` at `0x005F2220` establishes packed GUID followed
by three u64 IDs; see [native-review.md](native-review.md) for source revisions,
comparison, and trace limits.

## `0x0440` raw event-type word

The native `CGCalendar__ProcessInviteAlert` reader at `0x005C3AB0` reads the
event-type word as u32 at `0x005C3B53`. Pinned wow_messages declares `u32
event_type`; AzerothCore `CalendarMgr.cpp::SendCalendarEventInviteAlert`
writes `uint32(calendarEvent.GetType())` at line 610. Independent fixture
`S055-0440-SC-INVITE-ALERT-HIGH-EVENT-TYPE` uses raw value `0x80000004` to
prevent signed interpretation or narrowing. Fixture is synthetic, not a capture.

## `0x0442` native reader

Original client SHA-256:
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`;
Binana profile `3.3.5a-windows-386`.

- `CGCalendar__InitializeGame` at `0x005C4240` registers opcode `0x0442` to
  `CGCalendar__OnCalendarMessage` at `0x005C3FE0`. The callback's switch maps
  `0x0442` to `CGCalendar__ProcessInviteStatusAlert` at `0x005BF590`.
- Native reader `0x005BF590` calls `CDataStore__Get(uint64_t*)`
  (`0x0047B400`), `Get(uint32_t*)` (`0x0047B3C0`) twice, then
  `Get(uint8_t*)` (`0x0047B340`). Order: event ID, event time, raw flag word,
  pending marker. Exact reader call sites: `0x005BF5D0`, `0x005BF5DB`,
  `0x005BF5E6`, `0x005BF5F1`.
- Native code masks the u32 flag word with `0x440` for one local behavior; it
  does not validate or discard other bits at parse time. It tests pending marker
  for zero/nonzero, not strict `0/1`. Preserve both raw fields. Reader consumes
  17 bytes but does not establish trailing-byte policy; strict complete codec
  must follow shared contract without claiming native trailing rejection.
- AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`,
  `CalendarHandler.cpp:22–24`, documents same ordered widths and fields. Its
  opcode registration at `Opcodes.cpp:1221` is `STATUS_NEVER/server`; no
  corresponding server writer is present, so this is comment corroboration,
  not a second exercised writer oracle.
- wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6` has no
  `SMSG_CALENDAR_EVENT_INVITE_STATUS_ALERT` wowm declaration, Rust codec or test
  at this revision. Record this oracle gap; native reader directly establishes
  client receive layout/direction. Do not claim two-source codec agreement.

Fixture values: event ID `0x8877665544332211`, event time `0x11223344`, raw
flags `0xA1B20440`, pending marker `0x02`. Expected bytes independently encode
those values little-endian. This is not a packet capture.

## `0x0447` direction and body

- Original client `CGCalendar__QueryPendingInvites` at
  `0x005BBBB0–0x005BBC16` writes opcode `0x0447` with no body fields and calls
  `ClientServices__Send` at `0x006B0B50`. Native `message.h` names it
  `CMSG_CALENDAR_GET_NUM_PENDING`.
- AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`:
  `CalendarHandler.cpp:774–785`, `HandleCalendarGetNumPending`, ignores the
  receive buffer and emits distinct `SMSG_CALENDAR_SEND_NUM_PENDING` (`0x0448`)
  with one u32 count. `Opcodes.cpp:1226` registers `0x0447` as client request.
- wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6` declares
  `msg CMSG_CALENDAR_GET_NUM_PENDING = 0x0447 {}` and generated Rust has zero
  body but both direction traits. This generic `msg` surface does not prove
  S→C use; native sender, CMSG name and AC receiver establish C→S request.

Native sender proves emitted empty body, not trailing-byte acceptance. Complete
codec must reject trailing bytes under shared contract.

[Owning spec](../../../specs/implemented/SPEC-055-archived.md) ·
[Owning plan](../../../.codex/spec-055-implementation-plan.md)
