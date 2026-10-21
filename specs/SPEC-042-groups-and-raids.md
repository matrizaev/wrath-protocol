# SPEC-042: Groups and raids

Status: unimplemented.

**Planning/evidence status:** source-backed candidate contracts and explicit
blocking research obligations; not a claim of completed compatibility.

Prerequisites: [SPEC-041](implemented/SPEC-041-gossip-and-npc-dialog.md). Numeric implementation order still applies.

## Goal

Cover group invites/rosters/roles, raid controls/targets/ready checks, party stats and loot-method metadata.

## Scope

Own the following 58 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x006E` | `CMSG_GROUP_INVITE` | C→S | gt-layout |
| `0x006F` | `SMSG_GROUP_INVITE` | S→C | gt-layout |
| `0x0070` | `CMSG_GROUP_CANCEL` | C→S | gt-layout |
| `0x0071` | `SMSG_GROUP_CANCEL` | S→C | catalog-only |
| `0x0072` | `CMSG_GROUP_ACCEPT` | C→S | gt-layout |
| `0x0073` | `CMSG_GROUP_DECLINE` | C→S | gt-layout |
| `0x0074` | `SMSG_GROUP_DECLINE` | S→C | gt-layout |
| `0x0075` | `CMSG_GROUP_UNINVITE` | C→S | gt-layout |
| `0x0076` | `CMSG_GROUP_UNINVITE_GUID` | C→S | gt-layout |
| `0x0077` | `SMSG_GROUP_UNINVITE` | S→C | gt-layout |
| `0x0078` | `CMSG_GROUP_SET_LEADER` | C→S | gt-layout |
| `0x0079` | `SMSG_GROUP_SET_LEADER` | S→C | gt-layout |
| `0x007A` | `CMSG_LOOT_METHOD` | C→S | gt-layout |
| `0x007B` | `CMSG_GROUP_DISBAND` | C→S | gt-layout |
| `0x007C` | `SMSG_GROUP_DESTROYED` | S→C | gt-layout |
| `0x007D` | `SMSG_GROUP_LIST` | S→C | gt-layout |
| `0x007E` | `SMSG_PARTY_MEMBER_STATS` | S→C | gt-layout |
| `0x007F` | `SMSG_PARTY_COMMAND_RESULT` | S→C | gt-layout |
| `0x013F` | `CMSG_INSTANCE_LOCK_RESPONSE` | C→S | gt-layout |
| `0x01D5` | `MSG_MINIMAP_PING` | C↔S | gt-layout; MSG review |
| `0x0214` | `SMSG_UPDATE_INSTANCE_ENCOUNTER_UNIT` | S→C | gt-layout |
| `0x027E` | `CMSG_GROUP_CHANGE_SUB_GROUP` | C→S | gt-layout |
| `0x027F` | `CMSG_REQUEST_PARTY_MEMBER_STATS` | C→S | gt-layout |
| `0x0280` | `CMSG_GROUP_SWAP_SUB_GROUP` | C→S | gt-layout |
| `0x0286` | `SMSG_RAID_GROUP_ONLY` | S→C | gt-layout |
| `0x028E` | `CMSG_GROUP_RAID_CONVERT` | C→S | gt-layout |
| `0x028F` | `CMSG_GROUP_ASSISTANT_LEADER` | C→S | gt-layout |
| `0x0292` | `CMSG_SET_SAVED_INSTANCE_EXTEND` | C→S | gt-layout |
| `0x02CB` | `SMSG_INSTANCE_SAVE_CREATED` | S→C | gt-layout |
| `0x02CC` | `SMSG_RAID_INSTANCE_INFO` | S→C | gt-layout |
| `0x02CD` | `CMSG_REQUEST_RAID_INFO` | C→S | gt-layout |
| `0x02E8` | `SMSG_GROUP_JOINED_BATTLEGROUND` | S→C | gt-layout |
| `0x02F2` | `SMSG_PARTY_MEMBER_STATS_FULL` | S→C | gt-layout |
| `0x02FA` | `SMSG_RAID_INSTANCE_MESSAGE` | S→C | gt-layout |
| `0x031D` | `CMSG_RESET_INSTANCES` | C→S | gt-layout |
| `0x031E` | `SMSG_INSTANCE_RESET` | S→C | gt-layout |
| `0x031F` | `SMSG_INSTANCE_RESET_FAILED` | S→C | gt-layout |
| `0x0320` | `SMSG_UPDATE_LAST_INSTANCE` | S→C | gt-layout |
| `0x0321` | `MSG_RAID_TARGET_UPDATE` | C↔S | gt-layout; MSG review |
| `0x0322` | `MSG_RAID_READY_CHECK` | C↔S | gt-layout; MSG review |
| `0x032B` | `SMSG_UPDATE_INSTANCE_OWNERSHIP` | S→C | gt-layout |
| `0x033B` | `SMSG_INSTANCE_DIFFICULTY` | S→C | gt-layout |
| `0x0371` | `CMSG_LFD_PARTY_LOCK_INFO_REQUEST` | C→S | gt-layout |
| `0x038E` | `MSG_PARTY_ASSIGNMENT` | C→S | gt-layout; MSG review |
| `0x0396` | `SMSG_RESET_FAILED_NOTIFY` | S→C | gt-layout |
| `0x0397` | `SMSG_REAL_GROUP_UPDATE` | S→C | catalog-only |
| `0x03AE` | `MSG_RAID_READY_CHECK_CONFIRM` | C↔S | gt-layout; MSG review |
| `0x03C6` | `MSG_RAID_READY_CHECK_FINISHED` | C→S | gt-layout; MSG review |
| `0x03DD` | `CMSG_PARTY_SILENCE` | C→S | catalog-only |
| `0x03DE` | `CMSG_PARTY_UNSILENCE` | C→S | catalog-only |
| `0x03DF` | `MSG_NOTIFY_PARTY_SQUELCH` | unresolved MSG | catalog-only |
| `0x03F6` | `SMSG_ECHO_PARTY_SQUELCH` | S→C | catalog-only |
| `0x0408` | `SMSG_RAID_READY_CHECK_ERROR` | S→C | catalog-only |
| `0x0411` | `SMSG_GROUPACTION_THROTTLED` | S→C | catalog-only |
| `0x0415` | `CMSG_EXPIRE_RAID_INSTANCE` | C→S | catalog-only |
| `0x047C` | `SMSG_SET_PHASE_SHIFT` | S→C | gt-layout |
| `0x04EB` | `MSG_SET_RAID_DIFFICULTY` | C↔S | gt-layout; MSG review |
| `0x0506` | `SMSG_CORPSE_NOT_IN_INSTANCE` | S→C | gt-layout |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Group roster flags select battleground/raid/LFG-like metadata, member records, leader GUID, loot method and difficulty fields in exact Wrath order.
- Party-stat update masks independently select health/power/level/zone/position/aura/pet/vehicle sections. Aura masks and pet records require complete count/presence handling; do not truncate unknown stat bits without an explicit rule.
- Ready-check and raid-target MSG client/server bodies differ. Assist/subgroup/leader/party assignment messages keep full names/GUIDs and raw role/flag values.
- No membership authorization, roster mutation, ready-check timing, loot distribution or difficulty eligibility. Some group-in-battleground notifications are owned here by explicit table assignment.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Freeze normal/raid/battleground/group-flag combinations, unequal member GUIDs and each party-stat mask bit alone and in combinations.
- Test pet-present/absent stats, multi-aura updates, different ready-check directions and raid-target clear/set forms.
- Named regressions cover mask-selected field order, high GUID bytes, and list count disagreement.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `src/server/game/Handlers/GroupHandler.cpp`
- `src/server/game/Groups/Group.cpp`

Blocking rows (9):

- `0x0071` `SMSG_GROUP_CANCEL` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0397` `SMSG_REAL_GROUP_UPDATE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03DD` `CMSG_PARTY_SILENCE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03DE` `CMSG_PARTY_UNSILENCE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03DF` `MSG_NOTIFY_PARTY_SQUELCH` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03F6` `SMSG_ECHO_PARTY_SQUELCH` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0408` `SMSG_RAID_READY_CHECK_ERROR` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0411` `SMSG_GROUPACTION_THROTTLED` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0415` `CMSG_EXPIRE_RAID_INSTANCE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.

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

### `CMSG_GROUP_INVITE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/social/cmsg_group_invite.wowm:7–12`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_group_invite.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
name: CString<NUL>
unknown1: u32
```

### `SMSG_GROUP_INVITE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/social/smsg_group_invite.wowm:14–27`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_group_invite.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
status: PlayerInviteStatus<u8; numeric catalog>
name: CString<NUL>
optional tail unknown (review presence selector):
    unknown1: u32
    count: u8
    unknown2: u32
```

### `CMSG_GROUP_CANCEL` (C→S declaration)

Definition: `wow_message_parser/wowm/world/social/cmsg_group_cancel.wowm:1–3`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `CMSG_GROUP_ACCEPT` (C→S declaration)

Definition: `wow_message_parser/wowm/world/social/cmsg_group_accept.wowm:5–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_group_accept.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `CMSG_GROUP_DECLINE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/social/cmsg_group_decline.wowm:3–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `SMSG_GROUP_DECLINE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/social/smsg_group_decline.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
name: CString<NUL>
```

### `CMSG_GROUP_UNINVITE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/social/cmsg_group_uninvite.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
name: CString<NUL>
```

### `CMSG_GROUP_UNINVITE_GUID` (C→S declaration)

Definition: `wow_message_parser/wowm/world/social/cmsg_group_uninvite_guid.wowm:7–12`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_group_uninvite_guid.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
reason: CString<NUL>
```

### `SMSG_GROUP_UNINVITE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/social/smsg_group_uninvite.wowm:3–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `CMSG_GROUP_SET_LEADER` (C→S declaration)

Definition: `wow_message_parser/wowm/world/social/cmsg_group_set_leader.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
```

### `SMSG_GROUP_SET_LEADER` (S→C declaration)

Definition: `wow_message_parser/wowm/world/social/smsg_group_set_leader.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
name: CString<NUL>
```

### `CMSG_LOOT_METHOD` (C→S declaration)

Definition: `wow_message_parser/wowm/world/social/cmsg_loot_method.wowm:17–23`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_loot_method.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
loot_setting: GroupLootSetting<u32; numeric catalog>
loot_master: Guid<u64>
loot_threshold: ItemQuality<u32; numeric catalog>
```

### `CMSG_GROUP_DISBAND` (C→S declaration)

Definition: `wow_message_parser/wowm/world/social/cmsg_group_disband.wowm:3–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `SMSG_GROUP_DESTROYED` (S→C declaration)

Definition: `wow_message_parser/wowm/world/social/smsg_group_destroyed.wowm:3–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `SMSG_GROUP_LIST` (S→C declaration)

Definition: `wow_message_parser/wowm/world/social/smsg_group_list.wowm:88–111`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_group_list.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
group_type: u8
group_id: u8
flags: u8
roles: u8
group: Guid<u64>
counter: u32
amount_of_members: u32; count/length for members
members: GroupListMember[amount_of_members]
leader: Guid<u64>
optional tail group_not_empty (review presence selector):
    loot_setting: GroupLootSetting<u8; numeric catalog>
    master_loot: Guid<u64>
    loot_threshold: ItemQuality<u8; numeric catalog>
    difficulty: DungeonDifficulty<u8; numeric catalog>
    raid_difficulty: RaidDifficulty<u8; numeric catalog>
    heroic: Bool<u8>
```

### `SMSG_PARTY_MEMBER_STATS` (S→C declaration)

Definition: `wow_message_parser/wowm/world/social/smsg_party_member_stats.wowm:148–217`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_party_member_stats.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
mask: GroupUpdateFlags<u32; mask>
if mask predicate(mask; STATUS):
    status: GroupMemberOnlineStatus<u8; mask>
if mask predicate(mask; CUR_HP):
    current_health: u32
if mask predicate(mask; MAX_HP):
    max_health: u32
if mask predicate(mask; POWER_TYPE):
    power: Power<u8; numeric catalog>
if mask predicate(mask; CUR_POWER):
    current_power: u16
if mask predicate(mask; MAX_POWER):
    max_power: u16
if mask predicate(mask; LEVEL):
    level: Level16
if mask predicate(mask; ZONE):
    area: Area<u32; numeric catalog>
if mask predicate(mask; POSITION):
    position_x: u16
    position_y: u16
if mask predicate(mask; AURAS):
    auras: AuraMask
if mask predicate(mask; PET_GUID):
    pet: Guid<u64>
if mask predicate(mask; PET_NAME):
    pet_name: CString<NUL>
if mask predicate(mask; PET_MODEL_ID):
    pet_display_id: u16
if mask predicate(mask; PET_CUR_HP):
    pet_current_health: u32
if mask predicate(mask; PET_MAX_HP):
    pet_max_health: u32
if mask predicate(mask; PET_POWER_TYPE):
    pet_power_type: Power<u8; numeric catalog>
if mask predicate(mask; PET_CUR_POWER):
    pet_current_power: u16
if mask predicate(mask; PET_MAX_POWER):
    pet_max_power: u16
if mask predicate(mask; PET_AURAS):
    pet_auras: AuraMask
if mask predicate(mask; VEHICLE_SEAT):
    transport: u32
```

### `SMSG_PARTY_COMMAND_RESULT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/social/smsg_party_command_result.wowm:49–57`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_party_command_result.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
operation: PartyOperation<u32; numeric catalog>
member: CString<NUL>
result: PartyResult<u32; numeric catalog>
```

### `CMSG_INSTANCE_LOCK_RESPONSE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/raid/cmsg_instance_lock_response.wowm:1–5`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_instance_lock_response.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
accept: Bool<u8>
```

### `MSG_MINIMAP_PING_Client` (C→S declaration)

Definition: `wow_message_parser/wowm/world/social/msg_minimap_ping_client.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
position_x: f32 bits
position_y: f32 bits
```

### `MSG_MINIMAP_PING_Server` (S→C declaration)

Definition: `wow_message_parser/wowm/world/social/msg_minimap_ping_server.wowm:3–9`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
position_x: f32 bits
position_y: f32 bits
```

### `SMSG_UPDATE_INSTANCE_ENCOUNTER_UNIT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/raid/smsg_update_instance_encounter_unit.wowm:15–36`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_update_instance_encounter_unit.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
frame: EncounterFrame<u32; numeric catalog>
if selector(frame; ENGAGE, DISENGAGE, UPDATE_PRIORITY):
    guid: PackedGuid
    parameter1: u8
else if selector(frame; ADD_TIMER, ENABLE_OBJECTIVE, DISABLE_OBJECTIVE):
    parameter2: u8
else if selector(frame; UPDATE_OBJECTIVE):
    parameter3: u8
    parameter4: u8
```

### `CMSG_GROUP_CHANGE_SUB_GROUP` (C→S declaration)

Definition: `wow_message_parser/wowm/world/social/cmsg_group_change_sub_group.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
name: CString<NUL>
group_number: u8
```

### `CMSG_REQUEST_PARTY_MEMBER_STATS` (C→S declaration)

Definition: `wow_message_parser/wowm/world/social/cmsg_request_party_member_stats.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
```

### `CMSG_GROUP_SWAP_SUB_GROUP` (C→S declaration)

Definition: `wow_message_parser/wowm/world/social/cmsg_group_swap_sub_group.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
name: CString<NUL>
swap_with_name: CString<NUL>
```

### `SMSG_RAID_GROUP_ONLY` (S→C declaration)

Definition: `wow_message_parser/wowm/world/social/smsg_raid_group_only.wowm:9–13`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
homebind_timer: u32
error: RaidGroupError<u32; numeric catalog>
```

### `CMSG_GROUP_RAID_CONVERT` (C→S declaration)

Definition: `wow_message_parser/wowm/world/social/cmsg_group_raid_convert.wowm:3–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `CMSG_GROUP_ASSISTANT_LEADER` (C→S declaration)

Definition: `wow_message_parser/wowm/world/social/cmsg_group_assistant_leader.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
set_assistant: Bool<u8>
```

### `CMSG_SET_SAVED_INSTANCE_EXTEND` (C→S declaration)

Definition: `wow_message_parser/wowm/world/raid/cmsg_set_saved_instance_extend.wowm:1–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_set_saved_instance_extend.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
map: Map<u32; numeric catalog>
difficulty: RaidDifficulty<u8; numeric catalog>
toggle_extend: Bool<u8>
```

### `SMSG_INSTANCE_SAVE_CREATED` (S→C declaration)

Definition: `wow_message_parser/wowm/world/raid/smsg_instance_save_created.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
unknown: u32
```

### `SMSG_RAID_INSTANCE_INFO` (S→C declaration)

Definition: `wow_message_parser/wowm/world/raid/smsg_raid_instance_info.wowm:9–14`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_raid_instance_info.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
amount_of_raid_infos: u32; count/length for raid_infos
raid_infos: RaidInfo[amount_of_raid_infos]
```

### `CMSG_REQUEST_RAID_INFO` (C→S declaration)

Definition: `wow_message_parser/wowm/world/raid/cmsg_request_raid_info.wowm:2–4`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 1; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `SMSG_GROUP_JOINED_BATTLEGROUND` (S→C declaration)

Definition: `wow_message_parser/wowm/world/social/smsg_group_joined_battleground.wowm:48–52`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_group_joined_battleground.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
id: BgTypeId<u32; numeric catalog>
```

### `SMSG_PARTY_MEMBER_STATS_FULL` (S→C declaration)

Definition: `wow_message_parser/wowm/world/social/smsg_party_member_stats_full.wowm:137–206`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_party_member_stats_full.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
mask: GroupUpdateFlags<u32; mask>
if mask predicate(mask; STATUS):
    status: GroupMemberOnlineStatus<u8; mask>
if mask predicate(mask; CUR_HP):
    current_health: u32
if mask predicate(mask; MAX_HP):
    max_health: u32
if mask predicate(mask; POWER_TYPE):
    power: Power<u8; numeric catalog>
if mask predicate(mask; CUR_POWER):
    current_power: u16
if mask predicate(mask; MAX_POWER):
    max_power: u16
if mask predicate(mask; LEVEL):
    level: Level16
if mask predicate(mask; ZONE):
    area: Area<u32; numeric catalog>
if mask predicate(mask; POSITION):
    position_x: u16
    position_y: u16
if mask predicate(mask; AURAS):
    auras: AuraMask
if mask predicate(mask; PET_GUID):
    pet: Guid<u64>
if mask predicate(mask; PET_NAME):
    pet_name: CString<NUL>
if mask predicate(mask; PET_MODEL_ID):
    pet_display_id: u16
if mask predicate(mask; PET_CUR_HP):
    pet_current_health: u32
if mask predicate(mask; PET_MAX_HP):
    pet_max_health: u32
if mask predicate(mask; PET_POWER_TYPE):
    pet_power_type: Power<u8; numeric catalog>
if mask predicate(mask; PET_CUR_POWER):
    pet_current_power: u16
if mask predicate(mask; PET_MAX_POWER):
    pet_max_power: u16
if mask predicate(mask; PET_AURAS):
    pet_auras: AuraMask
if mask predicate(mask; VEHICLE_SEAT):
    transport: u32
```

### `SMSG_RAID_INSTANCE_MESSAGE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/raid/smsg_raid_instance_message.wowm:37–45`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_raid_instance_message.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
message_type: RaidInstanceMessage<u32; numeric catalog>
map: Map<u32; numeric catalog>
difficulty: RaidDifficulty<u32; numeric catalog>
time_left: u32
```

### `CMSG_RESET_INSTANCES` (C→S declaration)

Definition: `wow_message_parser/wowm/world/raid/cmsg_reset_instances.wowm:3–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `SMSG_INSTANCE_RESET` (S→C declaration)

Definition: `wow_message_parser/wowm/world/raid/smsg_instance_reset.wowm:1–5`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_instance_reset.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
map: Map<u32; numeric catalog>
```

### `SMSG_INSTANCE_RESET_FAILED` (S→C declaration)

Definition: `wow_message_parser/wowm/world/raid/smsg_instance_reset_failed.wowm:13–18`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_instance_reset_failed.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
reason: InstanceResetFailedReason<u32; numeric catalog>
map: Map<u32; numeric catalog>
```

### `SMSG_UPDATE_LAST_INSTANCE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/raid/smsg_update_last_instance.wowm:3–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_update_last_instance.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
map: Map<u32; numeric catalog>
```

### `MSG_RAID_TARGET_UPDATE_Client` (C→S declaration)

Definition: `wow_message_parser/wowm/world/raid/raid_target.wowm:35–42`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
target_index: RaidTargetIndex<u8; numeric catalog>
if selector(target_index; UNKNOWN0, UNKNOWN1, UNKNOWN2, UNKNOWN3, UNKNOWN4, UNKNOWN5, UNKNOWN6, UNKNOWN7, UNKNOWN8):
    target: Guid<u64>
```

### `MSG_RAID_TARGET_UPDATE_Server` (S→C declaration)

Definition: `wow_message_parser/wowm/world/raid/raid_target.wowm:26–35`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
update_type: RaidTargetUpdateType<u8; numeric catalog>
if selector(update_type; FULL):
    raid_targets: RaidTargetUpdate[8]
else if selector(update_type; PARTIAL):
    raid_target: RaidTargetUpdate
```

### `MSG_RAID_READY_CHECK_Client` (C→S declaration)

Definition: `wow_message_parser/wowm/world/raid/msg_raid_ready_check.wowm:3–9`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
optional tail answer (review presence selector):
    state: u8
```

### `MSG_RAID_READY_CHECK_Server` (S→C declaration)

Definition: `wow_message_parser/wowm/world/raid/msg_raid_ready_check.wowm:9–15`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
optional tail state_check (review presence selector):
    guid: Guid<u64>
    state: u8
```

### `SMSG_UPDATE_INSTANCE_OWNERSHIP` (S→C declaration)

Definition: `wow_message_parser/wowm/world/raid/smsg_update_instance_ownership.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
player_is_saved_to_a_raid: Bool<u32>
```

### `SMSG_INSTANCE_DIFFICULTY` (S→C declaration)

Definition: `wow_message_parser/wowm/world/raid/smsg_instance_difficulty.wowm:1–6`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
difficulty: u32
dynamic_difficulty: Bool<u32>
```

### `CMSG_LFD_PARTY_LOCK_INFO_REQUEST` (C→S declaration)

Definition: `wow_message_parser/wowm/world/lfg/cmsg_lfd_party_lock_info_request.wowm:1–3`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_lfd_party_lock_info_request.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `MSG_PARTY_ASSIGNMENT_Client` (C→S declaration)

Definition: `wow_message_parser/wowm/world/social/msg_party_assignment.wowm:8–14`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
role: PartyRole<u8; numeric catalog>
apply: Bool<u8>
player: Guid<u64>
```

### `SMSG_RESET_FAILED_NOTIFY` (S→C declaration)

Definition: `wow_message_parser/wowm/world/raid/smsg_reset_failed_notify.wowm:1–5`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_reset_failed_notify.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
map: Map<u32; numeric catalog>
```

### `MSG_RAID_READY_CHECK_CONFIRM_Client` (C→S declaration)

Definition: `wow_message_parser/wowm/world/raid/msg_raid_ready_check_confirm.wowm:1–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
optional tail set (review presence selector):
    state: u8
```

### `MSG_RAID_READY_CHECK_CONFIRM_Server` (S→C declaration)

Definition: `wow_message_parser/wowm/world/raid/msg_raid_ready_check_confirm.wowm:9–14`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
player: Guid<u64>
state: u8
```

### `MSG_RAID_READY_CHECK_FINISHED_Client` (C→S declaration)

Definition: `wow_message_parser/wowm/world/raid/msg_raid_ready_check_finished.wowm:7–9`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/msg_raid_ready_check_finished_client.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `SMSG_SET_PHASE_SHIFT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/raid/smsg_set_phase_shift.wowm:1–5`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_set_phase_shift.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
new_phase: u32
```

### `MSG_SET_RAID_DIFFICULTY_Client` (C→S declaration)

Definition: `wow_message_parser/wowm/world/raid/msg_set_raid_difficulty.wowm:1–5`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/msg_set_raid_difficulty_client.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
difficulty: RaidDifficulty<u32; numeric catalog>
```

### `MSG_SET_RAID_DIFFICULTY_Server` (S→C declaration)

Definition: `wow_message_parser/wowm/world/raid/msg_set_raid_difficulty.wowm:7–14`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/msg_set_raid_difficulty_server.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
difficulty: RaidDifficulty<u32; numeric catalog>
unknown1: u32
in_group: Bool<u32>
```

### `SMSG_CORPSE_NOT_IN_INSTANCE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/raid/smsg_corpse_not_in_instance.wowm:1–3`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_corpse_not_in_instance.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```
