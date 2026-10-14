# SPEC-044: Chat, emotes and user-list messages

Status: unimplemented.

**Planning/evidence status:** source-backed candidate contracts and explicit
blocking research obligations; not a claim of completed compatibility.

Prerequisites: [SPEC-043](SPEC-043-social-contacts-and-who.md). Numeric implementation order still applies.

## Goal

Cover chat variants, whispers/addon traffic, text/emotes, server notices and user-list updates.

## Scope

Own the following 26 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x008C` | `CMSG_GUILD_DEMOTE` | C→S | gt-layout |
| `0x0095` | `CMSG_MESSAGECHAT` | C→S | gt-layout |
| `0x0096` | `SMSG_MESSAGECHAT` | S→C | gt-layout |
| `0x0097` | `CMSG_JOIN_CHANNEL` | C→S | gt-layout |
| `0x0098` | `CMSG_LEAVE_CHANNEL` | C→S | gt-layout |
| `0x0102` | `CMSG_EMOTE` | C→S | gt-layout |
| `0x0103` | `SMSG_EMOTE` | S→C | gt-layout |
| `0x0104` | `CMSG_TEXT_EMOTE` | C→S | gt-layout |
| `0x0105` | `SMSG_TEXT_EMOTE` | S→C | gt-layout |
| `0x01CB` | `SMSG_NOTIFICATION` | S→C | gt-layout |
| `0x0219` | `SMSG_CHAT_WRONG_FACTION` | S→C | gt-layout |
| `0x0225` | `CMSG_CHAT_IGNORED` | C→S | gt-layout |
| `0x0291` | `SMSG_CHAT_SERVER_MESSAGE`, `SMSG_SERVER_MESSAGE` | S→C | gt-layout |
| `0x0299` | `SMSG_CHAT_NOT_IN_PARTY` | S→C | catalog-only |
| `0x02A9` | `SMSG_CHAT_PLAYER_NOT_FOUND` | S→C | gt-layout |
| `0x02FD` | `SMSG_CHAT_RESTRICTED` | S→C | gt-layout |
| `0x032D` | `SMSG_CHAT_PLAYER_AMBIGUOUS` | S→C | gt-layout |
| `0x0331` | `CMSG_CHAT_FILTERED` | C→S | catalog-only |
| `0x0332` | `SMSG_EXPECTED_SPAM_RECORDS` | S→C | catalog-only |
| `0x033A` | `SMSG_DEFENSE_MESSAGE` | S→C | gt-layout |
| `0x033D` | `SMSG_MOTD` | S→C | gt-layout |
| `0x03B2` | `CMSG_GM_WHISPER` | C→S | catalog-only |
| `0x03B3` | `SMSG_GM_MESSAGECHAT` | S→C | gt-layout |
| `0x03F0` | `SMSG_USERLIST_ADD` | S→C | gt-layout |
| `0x03F1` | `SMSG_USERLIST_REMOVE` | S→C | gt-layout |
| `0x03F2` | `SMSG_USERLIST_UPDATE` | S→C | gt-layout |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Chat type/language selects channel/recipient/monster-speaker/target-name/achievement and other direction-specific fields. Message byte-length/terminator coverage is explicit; addon-language bodies may not have ordinary text semantics.
- Server chat messages distinguish sender/target GUIDs, names, chat tag and optional achievement/GM data. Client chat packets use their own target/channel fields, not a server-message parser in reverse.
- Emote/text-emote and user-list updates have separate scalar/GUID/name/count forms. The server-message name alias retains opcode 0x0291.
- No moderation, command parsing, whisper routing, chat permission, spam decisions or string normalization. Catalog-only filtered/spam/party notices need complete evidence.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Fixture matrix covers every admitted chat-type conditional branch in each direction, addon language, channel, whisper, monster text and achievement/GM tails.
- Use multibyte and raw binary-compatible string fields according to their contract; independently check byte counts and NUL coverage.
- Test wrong type/direction, missing selected names, contradictory lengths and high sender/target GUID octets; round trips are supplemental only.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `src/server/game/Handlers/ChatHandler.cpp`
- `src/server/game/Server/Packets/ChatPackets.cpp`

Blocking rows (4):

- `0x0299` `SMSG_CHAT_NOT_IN_PARTY` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0331` `CMSG_CHAT_FILTERED` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0332` `SMSG_EXPECTED_SPAM_RECORDS` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03B2` `CMSG_GM_WHISPER` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.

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

### `CMSG_GUILD_DEMOTE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/guild/cmsg_guild_demote.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
player_name: CString<NUL>
```

### `CMSG_MESSAGECHAT` (C→S declaration)

Definition: `wow_message_parser/wowm/world/chat/cmsg_messagechat.wowm:44–55`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_messagechat.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
chat_type: ChatType<u32; numeric catalog>
language: Language<u32; numeric catalog>
if selector(chat_type; WHISPER):
    target_player: CString<NUL>
else if selector(chat_type; CHANNEL):
    channel: CString<NUL>
message: CString<NUL>
```

### `SMSG_MESSAGECHAT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/chat/smsg_messagechat.wowm:116–164`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_messagechat.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
chat_type: ChatType<u8; numeric catalog>
language: Language<u32; numeric catalog>
sender: Guid<u64>
flags: u32
if selector(chat_type; MONSTER_SAY, MONSTER_PARTY, MONSTER_YELL, MONSTER_WHISPER, RAID_BOSS_WHISPER, RAID_BOSS_EMOTE, MONSTER_EMOTE, BATTLENET):
    sender1: SizedCString<review prefix/terminator>
    target1: NamedGuid
else if selector(chat_type; WHISPER_FOREIGN):
    sender2: SizedCString<review prefix/terminator>
    target2: Guid<u64>
else if selector(chat_type; BG_SYSTEM_NEUTRAL, BG_SYSTEM_ALLIANCE, BG_SYSTEM_HORDE):
    target3: NamedGuid
else if selector(chat_type; ACHIEVEMENT, GUILD_ACHIEVEMENT):
    target4: Guid<u64>
else if selector(chat_type; CHANNEL):
    channel_name: CString<NUL>
    target5: Guid<u64>
else if selector(chat_type; SYSTEM, SAY, PARTY, RAID, GUILD, OFFICER, YELL, WHISPER, WHISPER_INFORM, EMOTE, TEXT_EMOTE, CHANNEL_JOIN, CHANNEL_LEAVE, CHANNEL_LIST, CHANNEL_NOTICE, CHANNEL_NOTICE_USER, AFK, DND, IGNORED, SKILL, LOOT, MONEY, OPENING, TRADESKILLS, PET_INFO, COMBAT_MISC_INFO, COMBAT_XP_GAIN, COMBAT_HONOR_GAIN, COMBAT_FACTION_CHANGE, RAID_LEADER, RAID_WARNING, FILTERED, BATTLEGROUND, BATTLEGROUND_LEADER, RESTRICTED, ARENA_POINTS, PARTY_LEADER):
    target6: Guid<u64>
message: SizedCString<review prefix/terminator>
tag: PlayerChatTag<u8; numeric catalog>
if selector(chat_type; ACHIEVEMENT, GUILD_ACHIEVEMENT):
    achievement_id: u32
```

### `CMSG_JOIN_CHANNEL` (C→S declaration)

Definition: `wow_message_parser/wowm/world/chat/cmsg_join_channel.wowm:32–40`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
channel_id: u32
unknown1: u8
unknown2: u8
channel_name: CString<NUL>
channel_password: CString<NUL>
```

### `CMSG_LEAVE_CHANNEL` (C→S declaration)

Definition: `wow_message_parser/wowm/world/chat/cmsg_leave_channel.wowm:7–12`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
channel_id: u32
channel_name: CString<NUL>
```

### `CMSG_EMOTE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/chat/cmsg_emote.wowm:1–5`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_emote.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
emote: Emote<u32; numeric catalog>
```

### `SMSG_EMOTE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/chat/smsg_emote.wowm:1–6`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_emote.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
emote: Emote<u32; numeric catalog>
guid: Guid<u64>
```

### `CMSG_TEXT_EMOTE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/chat/cmsg_text_emote.wowm:3–10`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_text_emote.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
text_emote: TextEmote<u32; numeric catalog>
emote: u32
target: Guid<u64>
```

### `SMSG_TEXT_EMOTE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/chat/smsg_text_emote.wowm:1–8`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_text_emote.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
text_emote: TextEmote<u32; numeric catalog>
emote: u32
name: SizedCString<review prefix/terminator>
```

### `SMSG_NOTIFICATION` (S→C declaration)

Definition: `wow_message_parser/wowm/world/chat/smsg_notification.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
notification: CString<NUL>
```

### `SMSG_CHAT_WRONG_FACTION` (S→C declaration)

Definition: `wow_message_parser/wowm/world/chat/smsg_chat_wrong_faction.wowm:3–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `CMSG_CHAT_IGNORED` (C→S declaration)

Definition: `wow_message_parser/wowm/world/chat/cmsg_chat_ignored.wowm:7–13`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
unknown: u8
```

### `SMSG_SERVER_MESSAGE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/chat/smsg_server_message.wowm:32–37`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_server_message.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
message_type: ServerMessageType<u32; numeric catalog>
message: CString<NUL>
```

### `SMSG_CHAT_PLAYER_NOT_FOUND` (S→C declaration)

Definition: `wow_message_parser/wowm/world/chat/smsg_chat_player_not_found.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
name: CString<NUL>
```

### `SMSG_CHAT_RESTRICTED` (S→C declaration)

Definition: `wow_message_parser/wowm/world/chat/smsg_chat_restricted.wowm:22–26`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_chat_restricted.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
restriction: ChatRestrictionType<u8; numeric catalog>
```

### `SMSG_CHAT_PLAYER_AMBIGUOUS` (S→C declaration)

Definition: `wow_message_parser/wowm/world/chat/smsg_chat_player_ambiguous.wowm:2–6`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
player: CString<NUL>
```

### `SMSG_DEFENSE_MESSAGE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/chat/smsg_defense_message.wowm:8–13`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_defense_message.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
area: Area<u32; numeric catalog>
message: SizedCString<review prefix/terminator>
```

### `SMSG_MOTD` (S→C declaration)

Definition: `wow_message_parser/wowm/world/chat/smsg_motd.wowm:1–6`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 1; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
amount_of_motds: u32; count/length for motds
motds: CString<NUL>[amount_of_motds]
```

### `SMSG_GM_MESSAGECHAT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/chat/smsg_gm_messagechat.wowm:40–89`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_gm_messagechat.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
chat_type: ChatType<u8; numeric catalog>
language: Language<u32; numeric catalog>
sender: Guid<u64>
flags: u32
if selector(chat_type; MONSTER_SAY, MONSTER_PARTY, MONSTER_YELL, MONSTER_WHISPER, RAID_BOSS_WHISPER, RAID_BOSS_EMOTE, MONSTER_EMOTE, BATTLENET):
    sender1: SizedCString<review prefix/terminator>
    target1: NamedGuid
else if selector(chat_type; WHISPER_FOREIGN):
    sender2: SizedCString<review prefix/terminator>
    target2: Guid<u64>
else if selector(chat_type; BG_SYSTEM_NEUTRAL, BG_SYSTEM_ALLIANCE, BG_SYSTEM_HORDE):
    target3: NamedGuid
else if selector(chat_type; ACHIEVEMENT, GUILD_ACHIEVEMENT):
    target4: Guid<u64>
else if selector(chat_type; CHANNEL):
    channel_name: CString<NUL>
    target5: Guid<u64>
else if selector(chat_type; SYSTEM, SAY, PARTY, RAID, GUILD, OFFICER, YELL, WHISPER, WHISPER_INFORM, EMOTE, TEXT_EMOTE, CHANNEL_JOIN, CHANNEL_LEAVE, CHANNEL_LIST, CHANNEL_NOTICE, CHANNEL_NOTICE_USER, AFK, DND, IGNORED, SKILL, LOOT, MONEY, OPENING, TRADESKILLS, PET_INFO, COMBAT_MISC_INFO, COMBAT_XP_GAIN, COMBAT_HONOR_GAIN, COMBAT_FACTION_CHANGE, RAID_LEADER, RAID_WARNING, FILTERED, BATTLEGROUND, BATTLEGROUND_LEADER, RESTRICTED, ARENA_POINTS, PARTY_LEADER):
    sender_name: SizedCString<review prefix/terminator>
    target6: Guid<u64>
message: SizedCString<review prefix/terminator>
chat_tag: PlayerChatTag<u8; numeric catalog>
if selector(chat_type; ACHIEVEMENT, GUILD_ACHIEVEMENT):
    achievement_id: u32
```

### `SMSG_USERLIST_ADD` (S→C declaration)

Definition: `wow_message_parser/wowm/world/social/smsg_userlist_add.wowm:11–19`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_userlist_add.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
player: Guid<u64>
player_flags: u8
flags: u8
amount_of_players: u32
name: CString<NUL>
```

### `SMSG_USERLIST_REMOVE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/social/smsg_userlist_remove.wowm:10–17`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_userlist_remove.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
player: Guid<u64>
flags: u8
amount_of_players: u32
name: CString<NUL>
```

### `SMSG_USERLIST_UPDATE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/social/smsg_userlist_update.wowm:11–19`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_userlist_update.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
player: Guid<u64>
player_flags: u8
flags: u8
amount_of_players: u32
name: CString<NUL>
```
