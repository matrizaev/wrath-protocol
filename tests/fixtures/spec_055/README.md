# SPEC-055: native calendar evidence

Target: build 12340, world bodies only. Fixtures are synthetic exact bytes, not
captures. Local codec tests remain unimplemented.

| ID | File | Opcode / direction | Bytes | Expected fields / evidence |
| --- | --- | --- | ---: | --- |
| CAL-GET-NUM-PENDING-EMPTY | [calendar-get-num-pending-empty.hex](calendar-get-num-pending-empty.hex) | `0x0447` C→S | 0 | Native client writer emits opcode with no body; AzerothCore receives and replies with distinct `0x0448` |
| CAL-INVITE-STATUS-ALERT-RAW | [calendar-event-invite-status-alert.hex](calendar-event-invite-status-alert.hex) | `0x0442` S→C | 17 | Native client reader consumes u64 event ID, u32 event time, u32 raw flags, u8 pending marker |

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

[Owning spec](../../../specs/SPEC-055-calendar.md) ·
[Owning plan](../../../.codex/spec-055-implementation-plan.md).
