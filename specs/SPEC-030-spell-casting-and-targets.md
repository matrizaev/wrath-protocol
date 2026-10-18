# SPEC-030: Spell casting, channeling and targets

Status: unimplemented.

**Planning/evidence status:** source-backed candidate contracts and explicit
blocking research obligations; not a claim of completed compatibility.

Prerequisites: [SPEC-029](implemented/SPEC-029-death-and-resurrection.md). Numeric implementation order still applies.

## Goal

Cover cast/start/go/failure/channel/projectile messages and all shared Wrath target layouts.

## Scope

Own the following 22 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x012E` | `CMSG_CAST_SPELL` | C→S | gt-layout |
| `0x012F` | `CMSG_CANCEL_CAST` | C→S | gt-layout |
| `0x0130` | `SMSG_CAST_FAILED` | S→C | gt-layout |
| `0x0131` | `SMSG_SPELL_START` | S→C | gt-layout |
| `0x0132` | `SMSG_SPELL_GO` | S→C | gt-layout |
| `0x0133` | `SMSG_SPELL_FAILURE` | S→C | gt-layout |
| `0x0138` | `SMSG_PET_CAST_FAILED` | S→C | gt-layout |
| `0x0139` | `MSG_CHANNEL_START` | S→C | gt-layout; MSG review |
| `0x013A` | `MSG_CHANNEL_UPDATE` | S→C | gt-layout; MSG review |
| `0x013B` | `CMSG_CANCEL_CHANNELLING` | C→S | gt-layout |
| `0x014D` | `SMSG_RESUME_CAST_BAR` | S→C | catalog-only |
| `0x01E2` | `SMSG_SPELL_DELAYED` | S→C | gt-layout |
| `0x01F0` | `CMSG_PET_CAST_SPELL` | C→S | gt-layout |
| `0x02A6` | `SMSG_SPELL_FAILED_OTHER` | S→C | gt-layout |
| `0x0330` | `SMSG_SPELL_UPDATE_CHAIN_TARGETS` | S→C | gt-layout |
| `0x03D0` | `CMSG_TARGET_CAST` | C→S | catalog-only |
| `0x03D1` | `CMSG_TARGET_SCRIPT_CAST` | C→S | catalog-only |
| `0x03F8` | `CMSG_SPELLCLICK` | C→S | gt-layout |
| `0x0462` | `CMSG_UPDATE_MISSILE_TRAJECTORY` | C→S | gt-layout |
| `0x048E` | `SMSG_NOTIFY_DEST_LOC_SPELL_CAST` | S→C | catalog-only |
| `0x04BE` | `CMSG_UPDATE_PROJECTILE_POSITION` | C→S | gt-layout |
| `0x04BF` | `SMSG_SET_PROJECTILE_POSITION` | S→C | gt-layout |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Spell target masks select unit/item GUIDs, source/destination transport-relative locations, string targets and other Wrath fields independently. The native STRING target bit `0x2000` adds exactly 128 raw bytes; do not parse it as CString or assume NUL/zero padding. In spell start/go bodies, later optional fields follow that fixed-width field. Client cast flags/counts differ from server cast flags and notifications.
- SMSG_SPELL_GO and related results have hit/miss target arrays, miss-reason-specific data, rune/ammunition/projectile/extra-target branches selected by exact flags. Result tails are not one fixed union for every spell opcode.
- Channel and projectile updates use direction-specific GUID/sequence/time/position forms. Preserve wire spell IDs and scalar bits; no spell lookup, target legality, cooldown, resource-cost or projectile simulation.
- Catalog-only target-script/legacy cast notifications need native evidence; unknown flags whose extra fields cannot be sized must produce explicit unsupported-layout errors.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Fixtures cover each target bit alone and meaningful combinations, all miss-tail shapes, several hit/miss targets, transport-relative source/destination and rune/ammo branches.
- Use asymmetric GUIDs, cast counters and locations; test zero/maximal count fields and nested truncation.
- Named regression: source/destination/string/item/unit masks coexist; server SPELL_GO bytes cannot be checked only by re-encoding a decoded oracle object.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `src/server/game/Handlers/SpellHandler.cpp`
- `src/server/game/Spells/Spell.cpp`
- `src/server/game/Server/Packets/CombatLogPackets.cpp`

Blocking rows (4):

- `0x014D` `SMSG_RESUME_CAST_BAR` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03D0` `CMSG_TARGET_CAST` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03D1` `CMSG_TARGET_SCRIPT_CAST` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x048E` `SMSG_NOTIFY_DEST_LOC_SPELL_CAST` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.

`ORACLE-030-SPELL-TARGET-STRING-WIDTH` in
[KNOWN-ORACLE-BUGS.md](KNOWN-ORACLE-BUGS.md) resolves the source conflict by
binding native evidence priority: STRING is a fixed 128-byte raw field, and
later spell-start/go optionals follow it. Preserve all target-mask bits and do
not infer string termination or padding.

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

### `CMSG_CAST_SPELL` (C→S declaration)

Definition: `wow_message_parser/wowm/world/spell/cmsg_cast_spell.wowm:8–25`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_cast_spell.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
cast_count: u8
spell: Spell
cast_flags: ClientCastFlags<u8; numeric catalog>
targets: SpellCastTargets
if selector(cast_flags; EXTRA):
    elevation: f32 bits
    speed: f32 bits
    movement_data: ClientMovementData<u8; numeric catalog>
    if selector(movement_data; PRESENT):
        opcode: u32
        guid: PackedGuid
        info: MovementInfo
```

Native `SendCast` tests cast flag bit `0x02`; AzerothCore
`HandleClientCastFlags` also uses a bit test. Pinned wow_messages uses equality
with `EXTRA`. Use bitwise condition while preserving other raw flag bits
(`ORACLE-030-CAST-SPELL-EXTRA-MASK`). Source/destination target locations also
carry packed transport GUID before xyz floats; see
`ORACLE-030-SPELLCAST-TARGET-LAYOUT`.

### `CMSG_CANCEL_CAST` (C→S declaration)

Definition: `wow_message_parser/wowm/world/spell/cmsg_cancel_cast.wowm:1–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 2; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
id: Spell
```

Build-12340 native senders `Spell_C_CancelSpell`
(`0x00806200..0x0080638A`) and `Spell_C_SpellFailed`
(`0x00808200..0x00808B8E`) write a raw u8 cancel counter followed by u32 spell
ID. AzerothCore `WorldSession::HandleCancelCastOpcode`,
`SpellHandler.cpp:552–560`, reads that u8 then u32; pinned wow_messages omits
the counter. Use `u8 cancel_count + u32 spell_id` provisionally
(ORACLE-030-CANCEL-CAST). No independent Wrath fixture or native EOF policy is
claimed.

### `SMSG_CAST_FAILED` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_cast_failed.wowm:26–77`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_cast_failed.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
cast_count: u8
id: Spell
result: SpellCastResult<u8; numeric catalog>
multiple_casts: Bool<u8>
if selector(result; REQUIRES_SPELL_FOCUS):
    spell_focus: u32
else if selector(result; REQUIRES_AREA):
    area: Area<u32; numeric catalog>
else if selector(result; TOTEMS):
    totems: u32[2]
else if selector(result; TOTEM_CATEGORY):
    totem_categories: u32[2]
else if selector(result; EQUIPPED_ITEM_CLASS, EQUIPPED_ITEM_CLASS_OFFHAND, EQUIPPED_ITEM_CLASS_MAINHAND):
    item_class: u32
    item_sub_class: u32
else if selector(result; TOO_MANY_OF_ITEM):
    item_limit_category: u32
else if selector(result; CUSTOM_ERROR):
    custom_error: u32
else if selector(result; REAGENTS):
    missing_item: u32
else if selector(result; PREVENTED_BY_MECHANIC):
    mechanic: u32
else if selector(result; NEED_EXOTIC_AMMO):
    equipped_item_sub_class: u32
else if selector(result; NEED_MORE_ITEMS):
    item: Item
    count: u32
else if selector(result; MIN_SKILL):
    skill: Skill<u32; numeric catalog>
    skill_required: u32
else if selector(result; FISHING_TOO_LOW):
    fishing_skill_required: u32
```

Build-12340 evidence correction: native `CastFailedHandler`
`0x00809AF0..0x00809C6B` reads six-byte base (`u8 cast_count`, `u32 id`,
`u8 result`), then reads up to two u32 words while body bytes remain, without
checking result code first. AzerothCore `Spell::WriteCastResultInfo`,
`Spell.cpp:4551–4668`, writes same base and no `multiple_casts` byte; its
result-specific writer can omit zero-valued totem words. The pinned wow_messages
3.3.5 declaration's extra `Bool multiple_casts` is a known source defect
(ORACLE-030-CAST-FAILED). Codec therefore preserves zero, one, or two raw tail
words based on remaining body length, independently of `result`; result-to-word
meaning remains caller interpretation. Complete-body decoder rejects partial
words/trailing bytes, but native EOF policy is unknown.

### `SMSG_SPELL_START` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_spell_start.wowm:34–56`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_spell_start.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
cast_item: PackedGuid
caster: PackedGuid
cast_count: u8
spell: Spell
flags: CastFlags<u32; mask>
timer: u32
targets: SpellCastTargets
if mask predicate(flags; POWER_LEFT_SELF):
    power: Power<u32; numeric catalog>
if mask predicate(flags; AMMO):
    ammo_display_id: u32
    ammo_inventory_type: u32
if mask predicate(flags; UNKNOWN_23):
    unknown1: u32
    unknown2: u32
```

Native start receiver also checks `RUNE_LIST` bit `0x00200000` after targets:
when set, two u8 rune masks follow, then one u8 cooldown for each of six bits
set before and clear after. Pinned wow_messages omits this group. See
`ORACLE-030-SPELL-START-RUNE-LIST`.

### `SMSG_SPELL_GO` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_spell_go.wowm:47–89`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_spell_go.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
cast_item: PackedGuid
caster: PackedGuid
extra_casts: u8
spell: Spell
flags: GameobjectCastFlags<u32; mask>
timestamp: u32
amount_of_hits: u8; count/length for hits
hits: Guid<u64>[amount_of_hits]
amount_of_misses: u8; count/length for misses
misses: SpellMiss[amount_of_misses]
targets: SpellCastTargets
if mask predicate(flags; POWER_UPDATE):
    power: Power<u32; numeric catalog>
if mask predicate(flags; RUNE_UPDATE):
    rune_mask_initial: u8
    rune_mask_after_cast: u8
    rune_cooldowns: u8[6]
if mask predicate(flags; ADJUST_MISSILE):
    elevation: f32 bits
    delay_trajectory: u32
if mask predicate(flags; AMMO):
    ammo_display_id: u32
    ammo_inventory_type: u32
if mask predicate(flags; VISUAL_CHAIN):
    unknown1: u32
    unknown2: u32
if mask predicate(flags; DEST_LOCATION):
    unknown3: u8
```

Native and AzerothCore establish `RUNE_UPDATE` cooldown payload as variable:
two mask bytes, then one cooldown byte per rune transitioned from set to clear,
not fixed six bytes. The final u8 is selected by target-mask
`DEST_LOCATION` (`0x40`), not cast flags. Each flagged source/destination
location in `SpellCastTargets` also includes packed transport GUID before its
three f32 coordinates. See `ORACLE-030-SPELL-GO-RUNE-COOLDOWNS` and
`ORACLE-030-SPELLCAST-TARGET-LAYOUT`.

### `SMSG_SPELL_FAILURE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_spell_failure.wowm:9–16`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_spell_failure.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
extra_casts: u8
spell: Spell
result: SpellCastResult<u8; numeric catalog>
```

### `SMSG_PET_CAST_FAILED` (S→C declaration)

Definition: `wow_message_parser/wowm/world/pet/smsg_pet_cast_failed.wowm:35–86`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_pet_cast_failed.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
cast_count: u8
id: Spell
result: SpellCastResult<u8; numeric catalog>
multiple_casts: Bool<u8>
if selector(result; REQUIRES_SPELL_FOCUS):
    spell_focus: u32
else if selector(result; REQUIRES_AREA):
    area: Area<u32; numeric catalog>
else if selector(result; TOTEMS):
    totems: u32[2]
else if selector(result; TOTEM_CATEGORY):
    totem_categories: u32[2]
else if selector(result; EQUIPPED_ITEM_CLASS, EQUIPPED_ITEM_CLASS_OFFHAND, EQUIPPED_ITEM_CLASS_MAINHAND):
    item_class: u32
    item_sub_class: u32
else if selector(result; TOO_MANY_OF_ITEM):
    item_limit_category: u32
else if selector(result; CUSTOM_ERROR):
    custom_error: u32
else if selector(result; REAGENTS):
    missing_item: u32
else if selector(result; PREVENTED_BY_MECHANIC):
    mechanic: u32
else if selector(result; NEED_EXOTIC_AMMO):
    equipped_item_sub_class: u32
else if selector(result; NEED_MORE_ITEMS):
    item: Item
    count: u32
else if selector(result; MIN_SKILL):
    skill: Skill<u32; numeric catalog>
    skill_required: u32
else if selector(result; FISHING_TOO_LOW):
    fishing_skill_required: u32
```

### `MSG_CHANNEL_START_Server` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/msg_channel_start.wowm:8–14`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
caster: PackedGuid
spell: Spell
duration: u32
```

Native `SpellChannelStart` reads packed caster GUID, spell ID, and duration;
AzerothCore `Spell::SendChannelStart`, `Spell.cpp:5215–5223`, writes same
sequence. Body length 9–17 bytes. Native later branches on duration value; that
client behavior is not codec-level validation. See
[SPEC-070 native review](../docs/evidence/spec-070-native-review.md).

### `MSG_CHANNEL_UPDATE_Server` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/msg_channel_update.wowm:7–12`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
caster: PackedGuid
time: u32
```

Native `SpellChannelUpdate` reads packed caster GUID and u32 time; AzerothCore
`Spell::SendChannelUpdate`, `Spell.cpp:5201–5204`, writes same sequence. Body
length 5–13 bytes. See
[SPEC-070 native review](../docs/evidence/spec-070-native-review.md).

### `CMSG_CANCEL_CHANNELLING` (C→S declaration)

Definition: `wow_message_parser/wowm/world/chat/cmsg_cancel_channelling.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
id: Spell
```

### `SMSG_SPELL_DELAYED` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_spell_delayed.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
delay_time: u32
```

### `CMSG_PET_CAST_SPELL` (C→S declaration)

Definition: `wow_message_parser/wowm/world/pet/cmsg_pet_cast_spell.wowm:9–27`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_pet_cast_spell.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
cast_count: u8
id: Spell
cast_flags: ClientCastFlags<u8; numeric catalog>
targets: SpellCastTargets
if selector(cast_flags; EXTRA):
    elevation: f32 bits
    speed: f32 bits
    movement_data: ClientMovementData<u8; numeric catalog>
    if selector(movement_data; PRESENT):
        opcode: u32
        movement: PackedGuid
        info: MovementInfo
```

### `SMSG_SPELL_FAILED_OTHER` (S→C declaration)

Pinned wow_messages definition: `wow_message_parser/wowm/world/spell/smsg_spell_failed_other.wowm:1–6`.
Its two-field declaration is defective; see [ORACLE-030](KNOWN-ORACLE-BUGS.md).
The pinned AzerothCore `Spell::SendInterrupted` writer and registered
build-12340 client handler agree on the corrected four-field layout; see the
[SPEC-070 native review](../docs/evidence/spec-070-native-review.md).

Provisional wire contract:

```text
caster: PackedGuid
cast_count: u8
spell_id: u32
result: u8
```

Independent literal fixture and local codec regression remain required before
this row is complete. Do not reuse the `SMSG_SPELL_FAILURE` codec by opcode
alias: `0x0133` and `0x02A6` remain distinct messages.

### `SMSG_SPELL_UPDATE_CHAIN_TARGETS` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_spell_update_chain_targets.wowm:3–10`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
caster: Guid<u64>
spell: Spell
amount_of_targets: u32; count/length for targets
targets: Guid<u64>[amount_of_targets]
```

### `CMSG_SPELLCLICK` (C→S declaration)

Definition: `wow_message_parser/wowm/world/spell/cmsg_spellclick.wowm:7–11`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_spellclick.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
target: Guid<u64>
```

### `CMSG_UPDATE_MISSILE_TRAJECTORY` (C→S declaration)

Definition: `wow_message_parser/wowm/world/spell/cmsg_update_missile_trajectory.wowm:1–11`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_update_missile_trajectory.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
spell: Spell
elevation: f32 bits
speed: f32 bits
position: Vector3d
target: Vector3d
```

### `CMSG_UPDATE_PROJECTILE_POSITION` (C→S declaration)

Definition: `wow_message_parser/wowm/world/spell/cmsg_update_projectile_position.wowm:1–8`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_update_projectile_position.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
caster: Guid<u64>
spell: Spell
cast_count: u8
position: Vector3d
```

### `SMSG_SET_PROJECTILE_POSITION` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_set_projectile_position.wowm:1–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_set_projectile_position.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
caster: Guid<u64>
amount_of_casts: u8
position: Vector3d
```
