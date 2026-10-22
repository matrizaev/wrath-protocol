# SPEC-043: Social contacts and who queries

Status: **unimplemented as canonical full feature**. SPEC-071 provisionally
delivers the stand-state request/update pair; remaining social rows and the
catalog-only `SMSG_RWHOIS` disposition are unresolved.

**Planning/evidence status:** remaining source-backed candidate contracts and
blocking research obligations; see the
[SPEC-071 stand-state review](../docs/evidence/spec-071-stand-state-review.md)
and [fixture dossier](../tests/fixtures/spec_043/README.md).

Prerequisites: [SPEC-042](implemented/SPEC-042-groups-and-raids.md). Numeric implementation order still applies.

## Goal

Cover contact/friend/ignore/note status packets, who/whois forms and assigned social metadata.

## Scope

Own the following 24 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x0062` | `CMSG_WHO` | C→S | gt-layout |
| `0x0063` | `SMSG_WHO` | S→C | gt-layout |
| `0x0064` | `CMSG_WHOIS` | C→S | gt-layout |
| `0x0065` | `SMSG_WHOIS` | S→C | gt-layout |
| `0x0066` | `CMSG_CONTACT_LIST` | C→S | gt-layout |
| `0x0067` | `SMSG_CONTACT_LIST` | S→C | gt-layout |
| `0x0068` | `SMSG_FRIEND_STATUS` | S→C | gt-layout |
| `0x0069` | `CMSG_ADD_FRIEND` | C→S | gt-layout |
| `0x006A` | `CMSG_DEL_FRIEND` | C→S | gt-layout |
| `0x006B` | `CMSG_SET_CONTACT_NOTES` | C→S | gt-layout |
| `0x006C` | `CMSG_ADD_IGNORE` | C→S | gt-layout |
| `0x006D` | `CMSG_DEL_IGNORE` | C→S | gt-layout |
| `0x0101` | `CMSG_STANDSTATECHANGE` | C→S | gt-layout |
| `0x01CC` | `CMSG_PLAYED_TIME` | C→S | gt-layout |
| `0x01CD` | `SMSG_PLAYED_TIME` | S→C | gt-layout |
| `0x01FE` | `SMSG_RWHOIS` | S→C | catalog-only |
| `0x029D` | `SMSG_STANDSTATE_UPDATE` | S→C | gt-layout |
| `0x031C` | `SMSG_INVALIDATE_PLAYER` | S→C | gt-layout |
| `0x0373` | `SMSG_TITLE_EARNED` | S→C | gt-layout |
| `0x0374` | `CMSG_SET_TITLE` | C→S | gt-layout |
| `0x03C1` | `SMSG_CROSSED_INEBRIATION_THRESHOLD` | S→C | gt-layout |
| `0x03C9` | `SMSG_FEATURE_SYSTEM_STATUS` | S→C | gt-layout |
| `0x0419` | `CMSG_SET_PLAYER_DECLINED_NAMES` | C→S | gt-layout |
| `0x041A` | `SMSG_SET_PLAYER_DECLINED_NAMES_RESULT` | S→C | gt-layout |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Contact lists retain relation masks and status-selected online/zone/level/class fields; friend-status variants have different GUID/name/note/tail combinations.
- Who requests distinguish counted zone/string filters and search fields; results distinguish displayed versus total counts and preserve names/guild/level/class/race/zone fields.
- Ignore/notes/identity metadata retain exact strings and flags without normalization. No online visibility, privacy, friendship eligibility or contact-limit rules.
- Whois/realm-whois catalog-only replies need actual field evidence before implementing a guessed text-only packet.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Freeze offline/online/AFK/DND contact variants and mixed friend/ignore flags, with distinct notes and GUIDs.
- Use several who zones/string filters and unequal displayed/total counts; test unterminated names and count limits.
- Check status-dependent tails independently rather than treating all social result codes as fixed size.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `src/server/game/Handlers/Socialhandler.cpp`
- `src/server/game/Handlers/MiscHandler.cpp`
- `src/server/game/Server/Packets/ChatPackets.cpp`

Blocking rows (1):

- `0x01FE` `SMSG_RWHOIS` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.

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

### `CMSG_WHO` (C→S declaration)

Definition: `wow_message_parser/wowm/world/social/cmsg_who.wowm:3–20`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
minimum_level: Level32
maximum_level: Level32
player_name: CString<NUL>
guild_name: CString<NUL>
race_mask: u32
class_mask: u32
amount_of_zones: u32; count/length for zones; reference range 0..10 (review)
zones: u32[amount_of_zones]
amount_of_strings: u32; count/length for search_strings; reference range 0..4 (review)
search_strings: CString<NUL>[amount_of_strings]
```

### `SMSG_WHO` (S→C declaration)

Definition: `wow_message_parser/wowm/world/social/smsg_who.wowm:24–30`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_who.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
listed_players: u32; count/length for players
online_players: u32
players: WhoPlayer[listed_players]
```

### `CMSG_WHOIS` (C→S declaration)

Definition: `wow_message_parser/wowm/world/social/cmsg_whois.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
character: CString<NUL>
```

### `SMSG_WHOIS` (S→C declaration)

Definition: `wow_message_parser/wowm/world/social/smsg_whois.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
message: CString<NUL>
```

### `CMSG_CONTACT_LIST` (C→S declaration)

Definition: `wow_message_parser/wowm/world/social/cmsg_contact_list.wowm:1–6`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
flags: u32
```

### `SMSG_CONTACT_LIST` (S→C declaration)

Definition: `wow_message_parser/wowm/world/social/smsg_contact_list.wowm:38–45`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_contact_list.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
list_mask: RelationType<u32; mask>
amount_of_relations: u32; count/length for relations
relations: Relation[amount_of_relations]
```

### `SMSG_FRIEND_STATUS` (S→C declaration)

Definition: `wow_message_parser/wowm/world/social/smsg_friend_status.wowm:62–67`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_friend_status.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
result: FriendResult<u8; numeric catalog>
guid: Guid<u64>
```

### `CMSG_ADD_FRIEND` (C→S declaration)

Definition: `wow_message_parser/wowm/world/social/cmsg_add_friend.wowm:7–12`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
name: CString<NUL>
note: CString<NUL>
```

### `CMSG_DEL_FRIEND` (C→S declaration)

Definition: `wow_message_parser/wowm/world/social/cmsg_del_friend.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
```

### `CMSG_SET_CONTACT_NOTES` (C→S declaration)

Definition: `wow_message_parser/wowm/world/social/cmsg_set_contact_notes.wowm:1–6`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
player: Guid<u64>
note: CString<NUL>
```

### `CMSG_ADD_IGNORE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/social/cmsg_add_ignore.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
name: CString<NUL>
```

### `CMSG_DEL_IGNORE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/social/cmsg_del_ignore.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
```

### `CMSG_STANDSTATECHANGE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/social/cmsg_standstatechange.wowm:2–6`.

Rust codec/re-export: `src/world/messages/social/stand_state.rs`, facade
`CmsgStandStateChange`; reference declaration and codec are the pinned
`cmsg_standstatechange.wowm` and
`wow_world_messages/src/world/shared/cmsg_standstatechange_vanilla_tbc_wrath.rs`.

Independent local fixture: `S043-0101-CS-STANDSTATECHANGE-U32`. Native sender
and AzerothCore receiver establish u32 width; implementation preserves raw
u32 values instead of narrowing them to the generated enum.

```text
animation_state: UnitStandState<u32; numeric catalog>
```

### `CMSG_PLAYED_TIME` (C→S declaration)

Definition: `wow_message_parser/wowm/world/social/cmsg_played_time.wowm:6–11`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_played_time.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
show_on_ui: Bool<u8>
```

### `SMSG_PLAYED_TIME` (S→C declaration)

Definition: `wow_message_parser/wowm/world/social/smsg_played_time.wowm:9–19`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_played_time.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
total_played_time: u32
level_played_time: u32
show_on_ui: Bool<u8>
```

### `SMSG_STANDSTATE_UPDATE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/social/smsg_standstate_update.wowm:3–7`.

Rust codec/re-export: `src/world/messages/social/stand_state.rs`, facade
`SmsgStandStateUpdate`; reference declaration and codec are the pinned
`smsg_standstate_update.wowm` and
`wow_world_messages/src/world/shared/smsg_standstate_update_vanilla_tbc_wrath.rs`.

Independent local fixture: `S043-029D-SC-STANDSTATE-UPDATE-U8`. Native
receiver and AzerothCore writer establish one raw u8 value; implementation
retains values not represented by the generated enum.

```text
state: UnitStandState<u8; numeric catalog>
```

### `SMSG_INVALIDATE_PLAYER` (S→C declaration)

Definition: `wow_message_parser/wowm/world/social/smsg_invalidate_player.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
```

### `SMSG_TITLE_EARNED` (S→C declaration)

Definition: `wow_message_parser/wowm/world/social/smsg_title_earned.wowm:8–13`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
title: u32
status: TitleEarnStatus<u32; numeric catalog>
```

### `CMSG_SET_TITLE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/social/cmsg_set_title.wowm:1–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
title: u32
```

### `SMSG_CROSSED_INEBRIATION_THRESHOLD` (S→C declaration)

Definition: `wow_message_parser/wowm/world/social/smsg_crossed_inebriation_threshold.wowm:9–15`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_crossed_inebriation_threshold.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
player: Guid<u64>
state: u32
item: Item
```

### `SMSG_FEATURE_SYSTEM_STATUS` (S→C declaration)

Definition: `wow_message_parser/wowm/world/social/smsg_feature_system_status.wowm:16–21`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_feature_system_status.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
complaint_status: ComplaintStatus<u8; numeric catalog>
voice_chat_enabled: Bool<u8>
```

### `CMSG_SET_PLAYER_DECLINED_NAMES` (C→S declaration)

Definition: `wow_message_parser/wowm/world/social/cmsg_set_player_declined_names.wowm:9–15`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_set_player_declined_names.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
player: Guid<u64>
name: CString<NUL>
declined_names: CString<NUL>[5]
```

### `SMSG_SET_PLAYER_DECLINED_NAMES_RESULT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/social/smsg_set_player_declined_names_result.wowm:8–13`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_set_player_declined_names_result.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
result: u32
guid: Guid<u64>
```
