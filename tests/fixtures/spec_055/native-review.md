# SPEC-055 native evidence checkpoint

Status: **native/source layout review complete; implementation delivered**. This
dossier records reviewed native paths, per-row layouts, branches, and source
discrepancies. Independent fixtures, codecs, and tests are indexed below and in
the linked fixture README. No captured packet, native execution, or native EOF
behavior is claimed.

Target client: unmodified build 12340, SHA-256
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.
Research artifact: `.upstream/native-12340/client-12340.text.disassembly.txt`;
cache identity is recorded in `.upstream/native-12340/manifest.json`.
Reference pins: wowdecomp `b1c71b8bd108823bca952f16c6f83a7ad33b9648`,
AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`, and wow_messages
`c649e09477528a36472f8c05baff60c0fc7db4d6`.

## Native server-to-client routing

`CGCalendar__InitializeGame` (`0x005C4240`) registers the calendar callback
`CGCalendar__OnCalendarMessage` (`0x005C3FE0`) for the server opcodes below.
The callback subtracts `0x0436` (`0x005C3FE7`), bounds the index
(`0x005C3FEC`), looks up a byte at `0x005C41B0` (`0x005C3FF7`), then dispatches
through the jump table at `0x005C4160` (`0x005C3FFE`). Reviewed table entries
route as follows:

| Opcode | Native path called by callback | Direction/layout status |
| --- | --- | --- |
| `0x0436` | `0x005C29C0` | S→C; reviewed full-calendar fields, loops, and arrays |
| `0x0437` | `0x005BED20` | S→C; reviewed event fields and invite loop |
| `0x0438`, `0x0439` | `0x005B7CC0` | S→C; reviewed shared count/GUID/level list |
| `0x043A` | `CGCalendar__ProcessInvite` (`0x005BF030`) | S→C; reviewed selector-conditioned time |
| `0x043B` | `CGCalendar__ProcessInviteRemoved` (`0x005BF250`) | S→C; reviewed fixed fields |
| `0x043C` | `CGCalendar__ProcessInviteStatus` (`0x005BF420`) | S→C; reviewed fixed fields |
| `0x043D` | separate `OnCalendarCommandResult` registration (`0x006CD380`) | S→C; reviewed bounded strings and result switch |
| `0x043E` | `CGCalendar__ProcessLockoutAdded` (`0x005C37D0`) | S→C; reviewed fixed fields |
| `0x043F` | `CGCalendar__ProcessLockoutRemoved` (`0x005C07E0`) | S→C; reviewed signed-map branch |
| `0x0440` | `CGCalendar__ProcessInviteAlert` (`0x005C3AB0`) | S→C; reviewed fixed fields |
| `0x0441` | `CGCalendar__ProcessInviteRemovedAlert` (`0x005C0AE0`) | S→C; reviewed fixed fields |
| `0x0442` | `CGCalendar__ProcessInviteStatusAlert` (`0x005BF590`) | S→C; reader details below |
| `0x0443` | `CGCalendar__ProcessEventRemovedAlert` (`0x005C0CF0`) | S→C; reviewed fixed fields |
| `0x0444` | `CGCalendar__ProcessEventUpdatedAlert` (`0x005C3D30`) | S→C; reviewed full body and state-dependent consumption |
| `0x0445` | `CGCalendar__ProcessInviteModeratorStatusAlert` (`0x005C0E70`) | S→C; reviewed fixed fields |
| `0x0448` | `0x005B7CE0` | S→C; reviewed one-u32 response |
| `0x0460` | `CGCalendar__ProcessInviteNotes` (`0x005BBC20`) | S→C; reviewed GUID, ID, bounded notes, marker |
| `0x0461` | `CGCalendar__ProcessInviteNotesAlert` (`0x005BBCD0`) | S→C; reviewed ID and bounded notes |
| `0x0471` | `CGCalendar__ProcessLockoutUpdated` (`0x005C3880`) | S→C; reviewed fixed fields |
| `0x04BB` | initialized map index `0x85` → case `0x12` → `0x005C4037` | registered S→C; no body fields read; empty-body evidence below |

The native handler map also identifies the separate `0x043D` handler. The
initialized table extraction is retained at
`.upstream/native-12340/spec-055/dispatch/calendar-dispatch-table.tsv` and is
reproducible with `.upstream/native-12340/cache-spec-055-dispatch.py`. For
`0x04BB`, the index byte maps to case `0x12`, which branches directly to
`0x005C4037`; that path clears the pending-action byte and signals the change,
without calling a body reader. The extraction is a locator aid; reviewed
instructions establish the branch meaning.

## Native client request writers (C→S)

The following writer paths emit the listed build-12340 fields. Native source
paths are in pinned wowdecomp `WoW/Source/Ui/Calendar.cpp` and
`CalendarEvent.cpp`; the corresponding symbol-bounded native traces are in
`.upstream/native-12340/spec-055/literal-functions/`. Direction is established
by the opcode write followed by `ClientServices::Send2`, not by names alone.

| Opcode | Native writer | Emitted body, in order |
| --- | --- | --- |
| `0x0429` | `CGCalendar::GetCalendar` (`0x005BBB40`) | empty |
| `0x042A` | `CGCalendar::GetEvent` (`0x005B9310`) | event ID u64 |
| `0x042B` | `CGCalendar::GuildFilter` (`0x005BC160`) | minimum level u32, maximum level u32, minimum rank u32 |
| `0x042C` | `CGCalendar::GetArenaTeam` (`0x005BC240`) | arena-team ID u32 |
| `0x042D` | `CGCalendarEvent::AddEvent` (`0x005F1B90`) | detailed conditional body below |
| `0x042E` | `CGCalendarEvent::Update` (`0x005F1EF0`) | event ID u64, moderator invite ID u64, title CString, description CString, event type u8, repeat option u8, maximum invites u32, dungeon/texture ID u32, event time u32, timezone time u32, flags u32 |
| `0x042F` | `CGCalendarEvent::RemoveEvent` (`0x005F1E30`) | event ID u64, moderator invite ID u64, `flags & 0x440 != 0` as u8 |
| `0x0430` | `CGCalendar::ContextMenuEventPaste` (`0x005BC870`) | copied event ID u64, copied invite ID u64, target packed calendar time u32 |
| `0x0431` | `CGCalendarEvent::Invite` (`0x005F2070`) | event ID u64, moderator invite ID u64, character-name CString, new-event marker u8, guild-event marker u8 |
| `0x0432` | `CGCalendarEvent::InviteRSVP` (`0x005F23F0`) | event ID u64, invite ID u64, status u32 |
| `0x0433` | `CGCalendarEvent::RemoveInvite` (`0x005F2220`) | packed invitee GUID, invite ID u64, moderator invite ID u64, event ID u64 |
| `0x0434` | `CGCalendarEvent::SetInviteStatus` (`0x005F2750`) | packed invitee GUID, event ID u64, invite ID u64, moderator invite ID u64, status u32 |
| `0x0435` | `CGCalendarEvent::SetModeratorStatus` (`0x005F2860`) | packed invitee GUID, event ID u64, invite ID u64, moderator invite ID u64, rank u32 |
| `0x0447` | `CGCalendar::QueryPendingInvites` (`0x005BBBB0`) | empty |
| `0x04BA` | `CGCalendarEvent::SignUp` (`0x005F2530`) | event ID u64, tentative marker u8 |

`CString` means bytes through the first NUL, including the NUL terminator; native
`CDataStore::PutString` at `0x0047B300` writes `SStrLen(string) + 1` bytes. The
u32/u64 helpers are `CDataStore::Put` at `0x0047B0A0`/`0x0047B100`, the u8
helper is `0x0047AFE0`, and packed GUID uses `SmartGUID::Put` at
`0x0076DC80`. These helper bodies establish widths/encoding; callers establish
field order and branches.

For `0x042D`, native emits title CString, description CString, event type u8,
repeat option u8, maximum invites u32, dungeon/texture ID u32, event time u32,
timezone time u32, and flags u32. If `(flags & 0x40) == 0`, it then emits a
u32 invite count and each packed invitee GUID plus two u8 selectors (status and
moderator rank); if bit `0x40` is set, count and records are omitted. The
native sender separately tests `flags & 0x440` for guild-event preconditions;
do not conflate that with the wire-layout branch. AzerothCore
`HandleCalendarAddEvent` branches on `IsGuildAnnouncement` (`0x40`) before
reading the count and records. wow_messages lists count/invites
unconditionally. Native and AzerothCore control flow adjudicate the
conditional layout. The native UI checks for maximum invite counts are
application behavior, not a protocol validity cap.

The writers serialize values from native UI state. Their local eligibility,
permission, name, event-time, and invite-count checks are not wire validity
rules for this standalone codec.

## Reviewed body findings

### `0x0440 SMSG_CALENDAR_EVENT_INVITE_ALERT`: event type is raw u32

Native `CGCalendar__ProcessInviteAlert` (`0x005C3AB0`) reads the event-type
word through `CDataStore::Get(uint32_t*)` at `0x005C3B53`; neighboring reads
establish flags at `0x005C3B45` and dungeon ID at `0x005C3B61`. The native path
preserves the word's bits and does not establish a signed interpretation.
Pinned wowdecomp `WoW/Source/Ui/Calendar.cpp::CGCalendar::ProcessInviteAlert`
reconstructs the same `reinterpret_cast<uint32_t&>(event->m_eventType)` read.
Pinned wow_messages `smsg_calendar_event_invite_alert.wowm` and generated
Wrath codec both declare/read/write `u32 event_type`. AzerothCore
`CalendarMgr.cpp::CalendarMgr::SendCalendarEventInviteAlert` writes
`uint32(calendarEvent.GetType())` at line 610. All sources agree on the wire
word; the prior local `i32` representation was unsupported semantic narrowing.
The codec now exposes and serializes `u32`. Independent synthetic fixture
`S055-0440-SC-INVITE-ALERT-HIGH-EVENT-TYPE` carries `0x80000004` and is tested
through public decode, encode, exact length, every strict prefix, and trailing
rejection. It is not a capture and does not imply application eligibility.

### `0x0442 SMSG_CALENDAR_EVENT_INVITE_STATUS_ALERT`

The callback route above reaches `0x005BF590`. Native reads, in order, one
u64 at `0x005BF5D0`, two u32 values at `0x005BF5DB` and `0x005BF5E6`, and one
u8 at `0x005BF5F1`: event ID, event time, raw flags, raw pending marker. The
reader masks flags with `0x440` for one behavior and treats the pending marker
as zero/nonzero; it does not validate either as a closed enum. This establishes
17 consumed bytes, not native trailing-byte policy. Existing exact synthetic
fixture `CAL-INVITE-STATUS-ALERT-RAW` is indexed in [README](README.md).
AzerothCore `CalendarHandler.cpp:22–24` has matching comment-only widths; no
exercised server writer is present. wow_messages has no declaration or codec.

### `0x043D SMSG_CALENDAR_COMMAND_RESULT`

Separate handler `OnCalendarCommandResult` (`0x006CD380`) reads u32 at
`0x006CD393`, two NUL-terminated strings via `GetString` at `0x006CD3A6`
(destination capacity 128) and `0x006CD3B3` (capacity 48), then u32 at
`0x006CD3BE`. It switches on the final result value after these reads. This
adjudicates wow_messages' candidate `u32, u8, CString, u32`: the native client
reads the second field as a CString too. AzerothCore writes u32 zero, one zero
byte (empty first CString), then an optional parameter CString or one zero byte
(empty second CString), followed by u32 error code. The single zero-byte forms
match native's empty-CString read; no native server writer or packet capture
was found. Preserve both string fields and raw u32 values; do not promote
AzerothCore's closed error catalog into codec rejection rules.

### `0x0444 SMSG_CALENDAR_EVENT_UPDATED_ALERT`

Native handler `0x005C3D30` always reads show-alert u8, event ID u64, old time
u32, flags u32, new time u32, event type u8, dungeon ID u32, and title CString.
It saves reader position immediately after old time. If current event matches,
it rewinds to that position and `CGCalendarEvent::ProcessUpdateEvent`
(`0x005F14B0`) reads the remaining common body as flags u32, new time u32, event
type u8, dungeon ID u32, title CString, description CString, repeat option u8,
maximum invites u32, timezone time u32. Otherwise it skips suffix. This is
client-state-dependent consumption, not alternate wire layouts: pinned
AzerothCore `CalendarMgr.cpp:537–554` and wow_messages
`smsg_calendar_event_updated_alert.wowm` both emit/declare the full body. Native
reader's early-return path does not establish suffix rejection or absence.

### `0x0447 CMSG_CALENDAR_GET_NUM_PENDING`

`CGCalendar__QueryPendingInvites` (`0x005BBBB0–0x005BBC16`) writes opcode
`0x0447` and sends without body fields. AzerothCore receives it and sends a
distinct `0x0448` response carrying one u32. Existing empty synthetic fixture
`CAL-GET-NUM-PENDING-EMPTY` is indexed in [README](README.md). No S→C
`0x0447` use is evidenced.

### `0x04BB SMSG_CALENDAR_CLEAR_PENDING_ACTION`

Native registration routes `0x04BB` to the calendar callback; callback fallback
clears the pending-action state without reading body fields. AzerothCore
`CalendarMgr.cpp:687–693` constructs `WorldPacket(SMSG_CALENDAR_CLEAR_PENDING_ACTION,
0)` and sends it. wow_messages declares an empty body at
`wow_message_parser/wowm/world/calendar/smsg_calendar_clear_pending_action.wowm`.
These paths support an empty-body message; no native suffix/EOF claim follows.

### `0x042F CMSG_CALENDAR_REMOVE_EVENT`: flag-width discrepancy

Native `CGCalendarEvent::RemoveEvent` (`0x005F1E30`) writes event ID u64,
moderator invite ID u64, then one u8 equal to whether `event flags & 0x440` is
nonzero. wow_messages `cmsg_calendar_remove_event.wowm` declares a u32 `flags`
field. AzerothCore `HandleCalendarRemoveEvent` reads event ID then calls
`rfinish()` and ignores the remaining bytes, so it does not adjudicate width.
The native writer establishes the client body as two u64 IDs plus the derived
one-byte marker; do not serialize the full event flag word or widen this marker.

### Client request writer discrepancies: `0x0433`–`0x0435`

Native `CGCalendarEvent::RemoveInvite` (`0x005F2220`) and pinned wowdecomp
`WoW/Source/Ui/CalendarEvent.cpp` write a packed invitee GUID first, then full
u64 invite ID, full u64 moderator/owner invite ID, and full u64 event ID for
`0x0433`. AzerothCore `HandleCalendarEventRemoveInvite` reads those same fields
in that order. wow_messages' `cmsg_calendar_event_remove_invite.wowm` instead
lists only event, sender-invite ID, and invite ID, in a different order. Native
writer and AzerothCore adjudicate this discrepancy; wow_messages candidate is
not the native layout.

Native `CGCalendarEvent::SetInviteStatus` (`0x005F2750`) and
`SetModeratorStatus` (`0x005F2860`), plus wowdecomp `CalendarEvent.cpp` around
lines 841–900, write a packed invitee GUID, three full u64 values (event ID,
invite ID, moderator/owner invite ID), then a four-byte status/rank value.
AzerothCore handlers confirm packed invitee GUID and three full IDs, but consume
status/rank as u8. wow_messages declarations omit the packed invitee GUID and
list only the three full IDs plus u8 selector. Native writer proves the client
emits a u32 selector; the reviewed field table and independent fixture IDs are
listed in the owning spec and [fixture index](README.md). The helper at `0x0047B0A0` writes four bytes; `0x0047AFE0`
writes one byte. The packed-GUID writer is
`SmartGUID::Put` / `operator<<` (`wowdecomp/WoW/Source/Object/WGUID.cpp`,
`0x0076DC80` / `0x0076DD00`).

## Reviewed native S→C body matrix

The callback/router and direct reader calls above provide native direction and
field-width evidence. Pinned AzerothCore writers are corroboration only; the
native client remains layout authority. `PackedGuid` means native
`SmartGUID::Put`/`operator>>` mask byte followed by present GUID bytes.
`CString` has no length prefix and includes terminating NUL. Preserve raw
status/flag/marker bytes; do not narrow them to application enums or booleans.
Several handlers have client-lifecycle early exits: `0x043C`, `0x0442`, `0x0460`,
and `0x0461` mark the datastore consumed when no active player exists;
`0x0440` returns before parsing in that state. These do not define alternate
wire layouts; matrix records fields read on the active path.

| Opcode | Native body, in wire order; conditional/nested notes |
| --- | --- |
| `0x0436` | u32 pending-invite count; each `{event ID u64, invite ID u64, status u8, rank u8, invite type u8, inviter PackedGuid}`; u32 event count; each `{event ID u64, title CString, event type u32, event time u32, flags u32, dungeon ID u32, creator PackedGuid}`; server time u32, server calendar time u32; u32 lockout count; each `{map ID u32, difficulty u32, reset duration u32, instance ID u64}`; raid-reset base time u32, u32 reset count; each `{map ID u32, period u32, offset u32}`; u32 holiday count; each `{ID u32, region u32, looping u32, priority u32, filter type u32, 26*u32 dates, 10*u32 durations, 10*u32 flags, texture filename CString}`. All count widths are u32; count loops and fixed arrays follow native reads in `PH_SMSG_CALENDAR_SEND_CALENDAR` (`0x005C29C0`). AzerothCore `CalendarHandler.cpp:53–181` corroborates order. Its writer initializes holiday count from `ModifiedHolidays.size()` but can skip disabled holidays while writing records; this is an AzerothCore count/body bug, not a build-12340 validity rule. |
| `0x0437` | send type u8; creator PackedGuid; event ID u64; title CString; description CString; event type u8; repeat option u8; maximum invites u32; dungeon ID u32; flags u32; event time u32; timezone time u32; guild ID u32; u32 invite count; each `{invitee PackedGuid, level u8, status u8, rank u8, invite type u8, invite ID u64, response time u32, notes CString}`. Native wrapper `0x005BED20` reads send type then calls `CGCalendarEvent::ProcessGetEvent` (`0x005F2C00`), whose calls/loops establish rest. AzerothCore `CalendarMgr.cpp:627–670` corroborates. |
| `0x0438`, `0x0439` | u32 invitee count; each `{invitee PackedGuid, level u8}`. Both opcodes reach native `ProcessInitialInviteList` (`0x005F2F90`) through `0x005B7CC0`; local insertion of the current player reads no extra fields. AzerothCore `Guild.cpp:2169–2194` and `ArenaTeam.cpp:609–624` corroborate. Server's invite caps are not wire caps. |
| `0x043A` | invitee PackedGuid, event ID u64, invite ID u64, level u8, status u8, invite type u8; if invite type equals 1, response time u32; clear-pending marker u8. Native `0x005BF030` branches on invite type. AzerothCore `CalendarMgr.cpp:503–534` emits a one-byte presence marker, optional packed time, then marker. |
| `0x043B` | invitee PackedGuid, event ID u64, flags u32, clear-pending marker u8. Native `0x005BF250`; AzerothCore `CalendarMgr.cpp:581–590`. |
| `0x043C` | invitee PackedGuid, event ID u64, event time u32, flags u32, status u8, raw marker/rank u8, response time u32. Native `0x005BF420`; AzerothCore `CalendarMgr.cpp:557–569` corroborates widths/order. Preserve marker raw; native treats zero/nonzero for pending behavior. |
| `0x043D` | u32, CString (native destination capacity 128), CString (capacity 48), u32. Native `0x006CD380`; see discrepancy review above. |
| `0x043E` | event time u32, map ID u32, difficulty u32, reset duration u32, instance ID u64. Native `0x005C37D0`; AzerothCore `CalendarHandler.cpp:814–831`. |
| `0x043F` | map ID interpreted as i32; if negative, native reads no further body fields; otherwise difficulty u32, reset duration u32, instance ID u64. Native `0x005C07E0` takes this branch. AzerothCore `CalendarHandler.cpp:814–831` sends only nonnegative map IDs with all fields; wow_messages candidate is unconditional. Four-byte negative-sentinel shape is a native branch finding, not native EOF/trailing-byte evidence. |
| `0x0440` | event ID u64, title CString, event time u32, flags u32, event type u32, dungeon ID i32, invite ID u64, status u8, rank u8, creator PackedGuid, inviter PackedGuid. Native `0x005C3AB0`; AzerothCore `CalendarMgr.cpp:603–625`. |
| `0x0441` | event ID u64, event time u32, flags u32, status u8. Native `0x005C0AE0`; AzerothCore `CalendarMgr.cpp:673–685`. |
| `0x0442` | event ID u64, event time u32, raw flags u32, raw pending marker u8. See exact native call sites above; no matching exercised AzerothCore writer or wow_messages declaration. |
| `0x0443` | clear-pending marker u8, event ID u64, event time u32. Native `0x005C0CF0`; AzerothCore `CalendarMgr.cpp:571–579`. |
| `0x0444` | show-alert marker u8, event ID u64, old event time u32, flags u32, new event time u32, event type u8, dungeon ID u32, title CString, description CString, repeat option u8, maximum invites u32, timezone time u32. See state-dependent native consumption above; AzerothCore `CalendarMgr.cpp:537–554` writes full body. |
| `0x0445` | invitee PackedGuid, event ID u64, raw status/rank u8, raw clear-pending marker u8. Native `0x005C0E70`; AzerothCore `CalendarMgr.cpp:592–601`. |
| `0x0448` | pending count u32. Native `0x005B7CE0`; AzerothCore `CalendarHandler.cpp:774–784`. Distinct response to empty C→S `0x0447`. |
| `0x0460` | invitee PackedGuid, event ID u64, notes CString, clear-pending marker u8. Native `0x005BBC20`; matching AzerothCore writer is absent (only comment at `CalendarHandler.cpp:21`). |
| `0x0461` | event ID u64, notes CString. Native `0x005BBCD0`; matching AzerothCore writer is absent (only comment at `CalendarHandler.cpp:23`). |
| `0x0471` | event time u32, map ID u32, difficulty u32, old reset duration u32, new reset duration u32. Native `0x005C3880`; AzerothCore `CalendarHandler.cpp:833–845`. |
| `0x04BB` | empty body. See registration, mapped callback case, native pending-state effect, and zero-size AzerothCore writer above. |

### Native reader-call and branch locators

These are direct call/branch addresses in cached native disassembly, not just
wowdecomp reconstructions. `G8/G32/G64` denote calls to native
`CDataStore::Get` for the given width, `GS` `GetString`, and `PG` packed GUID
reader (`0x0076DC20`). They corroborate the matrix field widths/order.

- `0x0436`, `0x005C29C0`: counts `G32@29E7,2BD9,3183,318E,320D,3395,33AA,3531`; pending invite loop `G64@29FE,2A09; G8@2A14,2A1F,2A2A; PG@2A34`; event loop `G64@2C6A, G S@2C7D, G32@2C8B,2C99,2CAD,2CBB, PG@2CC5`; lockout records `G32@3227,3232,323D; G64@324B`; reset records `G32@33C9,33D4,33DF`; holiday fields `G32@35B1,35BC,35C7,35D2,35DD`, 26/10/10 repeated `G32@35F3/360B/3626`, `GS@363E`. Count loops branch at `29F2/2AFE`, `2BE4/30DA`, `3218/3381`, `33B5/3522`, `3539/3794`; fixed-array loops at `35FE/3616/3631`.
- `0x0437`, wrapper `0x005BED20` then body `0x005F2C00`: `PG@2C46; G64@2C63; GS@2C73,2C86; G8@2C91,2CA6; G32@2CBE,2CCC,2CDA,2CE5,2CF0,2D21,2D2F; invite-loop PG@2DFA, G8@2E37/2E42/2E4D/2E58, G64@2E63, G32@2E6E, GS@2F26`. Count loop uses `2D39/2DE0` and `2DEF/2F31`; body reads each note after fixed invite fields.
- `0x0438`/`0x0439`, body `0x005F2F90`: `G32@2FE0`, then count loop `PG@30BB, G8@30F8` (loop edge `3162`).
- `0x043A`, `0x005BF030`: `PG@BF048; G64@BF056,BF061; G8@BF06C,BF077,BF082; if selector==1 (`cmpb`/`jne@BF08B`) `G32@BF093`; final `G8@BF09E`.
- `0x043B`, `0x005BF250`: `PG@BF261; G64@BF26F; G32@BF27A; G8@BF285`.
- `0x043C`, `0x005BF420`: `PG@BF45F; G64@BF46D; G32@BF478,BF483; G8@BF48E,BF499; G32@BF4A4`.
- `0x043D`, `0x006CD380`: `G32@CD393; GS@CD3A6` (max `0x80`), `GS@CD3B3` (max `0x30`); `G32@CD3BE`; result range/switch branch at `CD3C9–CD3DB`.
- `0x043E`, `0x005C37D0`: `G32@C37E8,C3803,C380E,C3819; G64@C3824`.
- `0x043F`, `0x005C07E0`: map `G32@C0807`; `jl@C080F` skips all remaining reads for negative signed map; otherwise `G32@C081B,C0826; G64@C0831`.
- `0x0440`, `0x005C3AB0`: `G64@C3B13; GS@C3B23; G32@C3B31,C3B45,C3B53,C3B61; G64@C3B6F; G8@C3B7D,C3B88; PG@C3B92,C3B9C`.
- `0x0441`, `0x005C0AE0`: `G64@C0AF2; G32@C0AFD,C0B08; G8@C0B13`.
- `0x0443`, `0x005C0CF0`: `G8@C0D01; G64@C0D18; G32@C0D23`.
- `0x0444`, `0x005C3D30`: prefix `G8@C3D43; G64@C3D5C; G32@C3D67`; active-event suffix `G32@C3D78,C3D83; G8@C3D8E; G32@C3D99; GS@C3DAC`. Nested body `0x005F14B0`: `G32@5F14C6,14D1; G8@14DC; G32@14F4; GS@1504,1517; G8@1522; G32@153A,1545`. Native saves/rewinds reader around old-time boundary; no alternate transmitted suffix is evidenced.
- `0x0445`, `0x005C0E70`: `PG@C0E7F; G64@C0E8D; G8@C0E98,C0EA3`.
- `0x0448`, `0x005B7CE0`: `G32@5B7CF2`.
- `0x0460`, `0x005BBC20`: player-absent branch skips body; active path `PG@BBC5E; G64@BBC6C; GS@BBC7F` (`max=0x7fffffff`); `G8@BBC8A`.
- `0x0461`, `0x005BBCD0`: player-absent branch skips body; active path `G64@BBD13; GS@BBD26` (`max=0x7fffffff`).
- `0x0471`, `0x005C3880`: `G32@C38AF,C38DD,C38E8,C38F3,C38FE`.

For `0x0442`, see its exact four call sites above. `0x04BB` reaches the
registered no-reader callback case already documented. Function boundaries and
helper targets are in the retained disassembly; this locator table is not a
native execution or capture claim.

### Pinned-source adjudication summary

The 37-slot comparison is not uniform evidence: native readers/writers govern;
pinned references corroborate only exercised paths. Body-byte conflicts
resolved into the owning wire contract include: `0x042D` invite list is conditional on flag
`0x40`; `0x042F` final field is a derived u8 rather than wow_messages' u32
flags; `0x0433`–`0x0435` include packed GUID and use native order/u32 selectors;
`0x043D` client reads two NUL strings while wow_messages describes u8 plus one
string (AzerothCore's first zero byte is byte-compatible as empty string);
`0x043F` has native negative-map branch absent from wow_messages. AzerothCore's
`0x0436` holiday count can exceed records when disabled holidays are skipped.
`0x0442` has no pinned wow_messages declaration or exercised AzerothCore
writer. `0x0460`/`0x0461` have client readers but no exercised AzerothCore
writers (only unused-opcode comments). Reviewed remaining row comparisons match
field widths/order; marker names in references are not stronger than native
raw-byte behavior. Independent body fixtures are indexed in [README](README.md)
and exercised by the delivered public codec tests; no native capture or EOF
policy is claimed.

### NUL-string reader bounds and native notes hazard

`CDataStore::GetString` implementation (`Engine/Source/Base/CDataStore.cpp`
`0x0047B480`, lines 343–395) copies bytes through NUL, bounded by its
`maxChars` argument; no length prefix exists. Fixed native destinations observed
in reviewed reader instructions: `0x043D` uses capacities 128 and 48; `0x0436`
event title 128 and holiday filename 64; `0x0437` event title 128, description 1024, and invite notes 128; `0x0440` title 128;
`0x0444` title 128 and description 1024; `0x0460`/`0x0461` notes 128. Owning
SPEC-055 treats these destination sizes as native receiver bounds, including
the NUL byte, and codecs reject overlong text rather than truncate.

A separate concrete hazard needs explicit implementation policy: `0x0437`
passes `0x7fffffff` to `GetString` at `0x005F2F26` while destination is
`EventInviteInfo::m_notes[128]` (`CalendarEvent.h`). `0x0460` similarly passes
`0x7fffffff` at `0x005BBC7F` into a 128-byte stack array, and `0x0461` does so
at `0x005BBD26`. Under the reviewed `GetString` copy loop, an overlong
server-controlled NUL string can write past each 128-byte destination. Do not
replicate this native behavior or claim oversized-note safety. Owning
SPEC-055 resolves codec behavior conservatively: reject note text over 127
bytes with no truncation; tests must cover 127/128-byte payloads. This bound
protects inputs produced for the identified native paths; it does not mean the
native client safely rejects longer strings.

This per-row field inventory records reviewed native layouts, branches, source
adjudications, and direct reader/writer locators. Independent exact fixtures for
each admitted direction and branch are indexed in the linked fixture README.
The bounded `0x045F` independent disposition review is complete.

## `0x045F CMSG_CALENDAR_EVENT_INVITE_NOTES`: bounded catalog-only disposition

- The native receive-handler map/calendar registration review has no `0x045F`
  S→C route; that map does not adjudicate a C→S sender. The complete cached
  numeric-literal cross-reference has zero direct instruction hits and zero
  literal-derived `ClientServices::Send` candidates. This is bounded static
  search evidence, not proof that no indirect/dynamic send can exist. The
  handler-map's zero rows establish no S→C registration only. One
  name/function overlap is `CGCalendarEvent__UpdateInviteNotes` at
  `0x005F1670` only.
- Reviewed native function `0x005F1670` searches the local invite array by GUID
  and copies note bytes into the local invite record; it does not build or send
  a packet. The two calendar note receive paths call this local update routine.
- wowdecomp `Net/Types.h` has the enum value but no CMSG reader/writer path;
  `CalendarEvent.cpp`'s local note update is not a sender. AzerothCore
  `Opcodes.cpp:1250` registers `STATUS_NEVER` / `Handle_NULL`; its
  `CalendarHandler.cpp:22` five-u32 comment is explicitly uncertain and has no
  corresponding reader. wow_messages has no CMSG declaration/codec at the
  pinned revision.

Bounded disposition after independent reassessment: **catalog-only; no
build-12340 client direction/body admitted**. Native writer search and reviewed
local `UpdateInviteNotes` function, pinned wowdecomp, AzerothCore's disabled
handler, and wow_messages' absent message definition provide no admitted client
sender body. This does not assert universal nonexistence, absence of custom
server traffic, or an empty body. Keep row visible; add no codec or empty-body
fixture. The CMSG label remains catalog metadata, not direction evidence.

## Evidence handoff status

Native instruction/control-flow review, pinned-source adjudication, bounded
`0x045F` disposition, independent exact-byte fixtures, public codecs/tests,
coverage updates, and required local gates are complete. The fixture index links
each literal to its body contract. SPEC-055 is archived; numeric implementation
resumes with SPEC-056. Retain resolved source discrepancies for `0x042D`,
`0x042F`, `0x0433`–`0x0435`, `0x043D`, `0x0436`'s AzerothCore holiday count, and
`0x043F`. Search hits outside reviewed calendar paths remain leads, not wire
evidence. No capture, native execution, or native EOF/trailing-byte behavior is
claimed.
