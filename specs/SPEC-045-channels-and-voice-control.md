# SPEC-045: Channels and voice control

Status: unimplemented.

**Planning/evidence status:** source-backed candidate contracts and explicit
blocking research obligations; not a claim of completed compatibility.

Prerequisites: [SPEC-044](implemented/SPEC-044-chat-and-emotes.md). Numeric implementation order still applies.

## Goal

Cover channel administration/notifications/rosters and world-protocol voice/COMSAT control messages.

## Scope

Own the following 45 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x0099` | `SMSG_CHANNEL_NOTIFY` | S→C | gt-layout |
| `0x009A` | `CMSG_CHANNEL_LIST` | C→S | gt-layout |
| `0x009B` | `SMSG_CHANNEL_LIST` | S→C | gt-layout |
| `0x009C` | `CMSG_CHANNEL_PASSWORD` | C→S | gt-layout |
| `0x009D` | `CMSG_CHANNEL_SET_OWNER` | C→S | gt-layout |
| `0x009E` | `CMSG_CHANNEL_OWNER` | C→S | gt-layout |
| `0x009F` | `CMSG_CHANNEL_MODERATOR` | C→S | gt-layout |
| `0x00A0` | `CMSG_CHANNEL_UNMODERATOR` | C→S | gt-layout |
| `0x00A1` | `CMSG_CHANNEL_MUTE` | C→S | gt-layout |
| `0x00A2` | `CMSG_CHANNEL_UNMUTE` | C→S | gt-layout |
| `0x00A3` | `CMSG_CHANNEL_INVITE` | C→S | gt-layout |
| `0x00A4` | `CMSG_CHANNEL_KICK` | C→S | gt-layout |
| `0x00A5` | `CMSG_CHANNEL_BAN` | C→S | gt-layout |
| `0x00A6` | `CMSG_CHANNEL_UNBAN` | C→S | gt-layout |
| `0x00A7` | `CMSG_CHANNEL_ANNOUNCEMENTS` | C→S | gt-layout |
| `0x00A8` | `CMSG_CHANNEL_MODERATE` | C→S | gt-layout |
| `0x039E` | `SMSG_VOICE_SESSION_ROSTER_UPDATE` | S→C | catalog-only |
| `0x039F` | `SMSG_VOICE_SESSION_LEAVE` | S→C | catalog-only |
| `0x03A0` | `SMSG_VOICE_SESSION_ADJUST_PRIORITY` | S→C | catalog-only |
| `0x03A1` | `CMSG_VOICE_SET_TALKER_MUTED_REQUEST` | C→S | catalog-only |
| `0x03A2` | `SMSG_VOICE_SET_TALKER_MUTED` | S→C | catalog-only |
| `0x03AF` | `CMSG_VOICE_SESSION_ENABLE` | C→S | gt-layout |
| `0x03B0` | `SMSG_VOICE_SESSION_ENABLE` | S→C | catalog-only |
| `0x03B1` | `SMSG_VOICE_PARENTAL_CONTROLS` | S→C | catalog-only |
| `0x03CC` | `CMSG_CHANNEL_SILENCE_VOICE` | C→S | catalog-only |
| `0x03CD` | `CMSG_CHANNEL_SILENCE_ALL` | C→S | catalog-only |
| `0x03CE` | `CMSG_CHANNEL_UNSILENCE_VOICE` | C→S | catalog-only |
| `0x03CF` | `CMSG_CHANNEL_UNSILENCE_ALL` | C→S | catalog-only |
| `0x03D2` | `CMSG_CHANNEL_DISPLAY_LIST` | C→S | gt-layout |
| `0x03D3` | `CMSG_SET_ACTIVE_VOICE_CHANNEL` | C→S | gt-layout |
| `0x03D4` | `CMSG_GET_CHANNEL_MEMBER_COUNT` | C→S | gt-layout |
| `0x03D5` | `SMSG_CHANNEL_MEMBER_COUNT` | S→C | gt-layout |
| `0x03D6` | `CMSG_CHANNEL_VOICE_ON` | C→S | gt-layout |
| `0x03D7` | `CMSG_CHANNEL_VOICE_OFF` | C→S | catalog-only |
| `0x03DA` | `SMSG_AVAILABLE_VOICE_CHANNEL` | S→C | catalog-only |
| `0x03DB` | `CMSG_ADD_VOICE_IGNORE` | C→S | catalog-only |
| `0x03DC` | `CMSG_DEL_VOICE_IGNORE` | C→S | catalog-only |
| `0x03E0` | `SMSG_COMSAT_RECONNECT_TRY` | S→C | catalog-only |
| `0x03E1` | `SMSG_COMSAT_DISCONNECT` | S→C | catalog-only |
| `0x03E2` | `SMSG_COMSAT_CONNECT_FAIL` | S→C | catalog-only |
| `0x03E3` | `SMSG_VOICE_CHAT_STATUS` | S→C | catalog-only |
| `0x03EF` | `CMSG_SET_CHANNEL_WATCH` | C→S | gt-layout |
| `0x03F3` | `CMSG_CLEAR_CHANNEL_WATCH` | C→S | gt-layout |
| `0x03FC` | `SMSG_VOICESESSION_FULL` | S→C | catalog-only |
| `0x0410` | `CMSG_DECLINE_CHANNEL_INVITE` | C→S | catalog-only |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Channel notify reason selects names, target GUIDs, old/new flags, password/owner/ban state or other distinct tails; member lists retain flags/count/order.
- Voice enable/session/channel/talker/parental-control/COMSAT records require exact world-packet field layouts, including IP/port byte order and identifiers where present.
- This spec covers world control traffic, not a separate external voice transport, audio codec or connection service. Do not confuse absent voice implementation in an emulator with zero-byte payloads.
- Channel/voice policy, moderation rights, ignore routing and external service orchestration remain caller-owned. Catalog-only voice/session variants are explicit blockers.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Freeze every channel-notify tail, multiple-member lists and name-only administration requests; preserve unknown member/channel flags.
- Use asymmetric IP/port/session identifiers for evidenced voice forms; test full count/length boundaries and direction handling.
- Require native control fixtures for catalog-only voice messages; raw forwarding alone is not completion.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `src/server/game/Handlers/ChannelHandler.cpp`
- `src/server/game/Handlers/VoiceChatHandler.cpp`
- `src/server/game/Chat/Channels`

Blocking rows (21):

- `0x039E` `SMSG_VOICE_SESSION_ROSTER_UPDATE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x039F` `SMSG_VOICE_SESSION_LEAVE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03A0` `SMSG_VOICE_SESSION_ADJUST_PRIORITY` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03A1` `CMSG_VOICE_SET_TALKER_MUTED_REQUEST` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03A2` `SMSG_VOICE_SET_TALKER_MUTED` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03B0` `SMSG_VOICE_SESSION_ENABLE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03B1` `SMSG_VOICE_PARENTAL_CONTROLS` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03CC` `CMSG_CHANNEL_SILENCE_VOICE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03CD` `CMSG_CHANNEL_SILENCE_ALL` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03CE` `CMSG_CHANNEL_UNSILENCE_VOICE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03CF` `CMSG_CHANNEL_UNSILENCE_ALL` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03D7` `CMSG_CHANNEL_VOICE_OFF` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03DA` `SMSG_AVAILABLE_VOICE_CHANNEL` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03DB` `CMSG_ADD_VOICE_IGNORE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03DC` `CMSG_DEL_VOICE_IGNORE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03E0` `SMSG_COMSAT_RECONNECT_TRY` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03E1` `SMSG_COMSAT_DISCONNECT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03E2` `SMSG_COMSAT_CONNECT_FAIL` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03E3` `SMSG_VOICE_CHAT_STATUS` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03FC` `SMSG_VOICESESSION_FULL` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0410` `CMSG_DECLINE_CHANNEL_INVITE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.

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

### `SMSG_CHANNEL_NOTIFY` (S→C declaration)

Definition: `wow_message_parser/wowm/world/chat/smsg_channel_notify.wowm:152–161`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
notify_type: ChatNotify<u8; numeric catalog>
channel_name: CString<NUL>
optional tail unknown1 (review presence selector):
    unknown2: u32
    unkwown3: u32
```

### `CMSG_CHANNEL_LIST` (C→S declaration)

Definition: `wow_message_parser/wowm/world/chat/cmsg_channel_list.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
channel_name: CString<NUL>
```

### `SMSG_CHANNEL_LIST` (S→C declaration)

Definition: `wow_message_parser/wowm/world/chat/smsg_channel_list.wowm:29–36`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
channel_name: CString<NUL>
channel_flags: ChannelFlags<u8; mask>
amount_of_members: u32; count/length for members
members: ChannelMember[amount_of_members]
```

### `CMSG_CHANNEL_PASSWORD` (C→S declaration)

Definition: `wow_message_parser/wowm/world/chat/cmsg_channel_password.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
channel_name: CString<NUL>
channel_password: CString<NUL>
```

### `CMSG_CHANNEL_SET_OWNER` (C→S declaration)

Definition: `wow_message_parser/wowm/world/chat/cmsg_channel_set_owner.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
channel_name: CString<NUL>
new_owner: CString<NUL>
```

### `CMSG_CHANNEL_OWNER` (C→S declaration)

Definition: `wow_message_parser/wowm/world/chat/cmsg_channel_owner.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
channel_name: CString<NUL>
```

### `CMSG_CHANNEL_MODERATOR` (C→S declaration)

Definition: `wow_message_parser/wowm/world/chat/cmsg_channel_moderator.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
channel_name: CString<NUL>
player_name: CString<NUL>
```

### `CMSG_CHANNEL_UNMODERATOR` (C→S declaration)

Definition: `wow_message_parser/wowm/world/chat/cmsg_channel_unmoderator.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
channel_name: CString<NUL>
player_name: CString<NUL>
```

### `CMSG_CHANNEL_MUTE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/chat/cmsg_channel_mute.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
channel_name: CString<NUL>
player_name: CString<NUL>
```

### `CMSG_CHANNEL_UNMUTE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/chat/cmsg_channel_unmute.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
channel_name: CString<NUL>
player_name: CString<NUL>
```

### `CMSG_CHANNEL_INVITE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/chat/cmsg_channel_invite.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
channel_name: CString<NUL>
player_name: CString<NUL>
```

### `CMSG_CHANNEL_KICK` (C→S declaration)

Definition: `wow_message_parser/wowm/world/chat/cmsg_channel_kick.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
channel_name: CString<NUL>
player_name: CString<NUL>
```

### `CMSG_CHANNEL_BAN` (C→S declaration)

Definition: `wow_message_parser/wowm/world/chat/cmsg_channel_ban.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
channel_name: CString<NUL>
player_name: CString<NUL>
```

### `CMSG_CHANNEL_UNBAN` (C→S declaration)

Definition: `wow_message_parser/wowm/world/chat/cmsg_channel_unban.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
channel_name: CString<NUL>
player_name: CString<NUL>
```

### `CMSG_CHANNEL_ANNOUNCEMENTS` (C→S declaration)

Definition: `wow_message_parser/wowm/world/chat/cmsg_channel_announcements.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
channel_name: CString<NUL>
```

### `CMSG_CHANNEL_MODERATE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/chat/cmsg_channel_moderate.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
channel_name: CString<NUL>
```

### `CMSG_VOICE_SESSION_ENABLE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/chat/cmsg_voice_session_enable.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
voice_enabled: Bool<u8>
microphone_enabled: Bool<u8>
```

### `CMSG_CHANNEL_DISPLAY_LIST` (C→S declaration)

Definition: `wow_message_parser/wowm/world/chat/cmsg_channel_display_list.wowm:7–11`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_channel_display_list.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
channel: CString<NUL>
```

### `CMSG_SET_ACTIVE_VOICE_CHANNEL` (C→S declaration)

Definition: `wow_message_parser/wowm/world/chat/cmsg_set_active_voice_channel.wowm:8–13`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_set_active_voice_channel.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
unknown1: u32
unknown2: CString<NUL>
```

### `CMSG_GET_CHANNEL_MEMBER_COUNT` (C→S declaration)

Definition: `wow_message_parser/wowm/world/chat/cmsg_get_channel_member_count.wowm:7–11`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_get_channel_member_count.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
channel: CString<NUL>
```

### `SMSG_CHANNEL_MEMBER_COUNT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/chat/smsg_channel_member_count.wowm:9–15`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_channel_member_count.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
channel: CString<NUL>
flags: u8
amount_of_members: u32
```

### `CMSG_CHANNEL_VOICE_ON` (C→S declaration)

Definition: `wow_message_parser/wowm/world/chat/cmsg_channel_voice_on.wowm:5–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_channel_voice_on.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `CMSG_SET_CHANNEL_WATCH` (C→S declaration)

Definition: `wow_message_parser/wowm/world/chat/cmsg_set_channel_watch.wowm:7–11`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_set_channel_watch.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
channel: CString<NUL>
```

### `CMSG_CLEAR_CHANNEL_WATCH` (C→S declaration)

Definition: `wow_message_parser/wowm/world/chat/cmsg_clear_channel_watch.wowm:7–11`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_clear_channel_watch.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
channel: CString<NUL>
```
