# SPEC-031: Auras, cooldowns and spell state

Status: unimplemented; three SPEC-070 provisional codecs now exist.

**Planning/evidence status:** selected rows have native/source contracts and
independent body fixtures; remaining owner rows retain explicit blocking
research obligations. No full SPEC-031 compatibility claim.

Prerequisites: [SPEC-030](implemented/SPEC-030-spell-casting-and-targets.md). Numeric implementation order still applies.

## Goal

Cover aura updates, cooldown/modifier/rune/power/combo/visual and other assigned spell-state payloads.

## Scope

Own the following 49 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x0010` | `CMSG_LEARN_SPELL` | C→S | catalog-only |
| `0x012D` | `CMSG_NEW_SPELL_SLOT` | C→S | catalog-only |
| `0x0134` | `SMSG_SPELL_COOLDOWN` | S→C | gt-layout |
| `0x0135` | `SMSG_COOLDOWN_EVENT` | S→C | gt-layout |
| `0x0136` | `CMSG_CANCEL_AURA` | C→S | gt-layout |
| `0x014F` | `SMSG_SPELLBREAKLOG` | S→C | catalog-only |
| `0x0152` | `SMSG_BREAK_TARGET` | S→C | gt-layout |
| `0x01C8` | `SMSG_FISH_NOT_HOOKED` | S→C | gt-layout |
| `0x01C9` | `SMSG_FISH_ESCAPED` | S→C | gt-layout |
| `0x01D1` | `SMSG_AURACASTLOG` | S→C | catalog-only |
| `0x01D9` | `SMSG_START_MIRROR_TIMER` | S→C | gt-layout |
| `0x01DA` | `SMSG_PAUSE_MIRROR_TIMER` | S→C | gt-layout |
| `0x01DB` | `SMSG_STOP_MIRROR_TIMER` | S→C | gt-layout |
| `0x01DE` | `SMSG_CLEAR_COOLDOWN` | S→C | gt-layout |
| `0x01F3` | `SMSG_PLAY_SPELL_VISUAL` | S→C | gt-layout |
| `0x01F7` | `SMSG_PLAY_SPELL_IMPACT` | S→C | gt-layout |
| `0x020D` | `SMSG_CLEAR_FAR_SIGHT_IMMEDIATE` | S→C | catalog-only |
| `0x0266` | `SMSG_SET_FLAT_SPELL_MODIFIER` | S→C | gt-layout |
| `0x0267` | `SMSG_SET_PCT_SPELL_MODIFIER` | S→C | gt-layout |
| `0x026D` | `CMSG_CANCEL_AUTO_REPEAT_SPELL` | C→S | gt-layout |
| `0x027A` | `CMSG_FAR_SIGHT` | C→S | gt-layout |
| `0x029B` | `CMSG_CANCEL_GROWTH_AURA` | C→S | gt-layout |
| `0x029C` | `SMSG_CANCEL_AUTO_REPEAT` | S→C | gt-layout |
| `0x02AB` | `SMSG_SUMMON_REQUEST` | S→C | gt-layout |
| `0x02AC` | `CMSG_SUMMON_RESPONSE` | C→S | gt-layout |
| `0x02B4` | `SMSG_FEIGN_DEATH_RESISTED` | S→C | gt-layout |
| `0x02BC` | `SMSG_PLAYER_SKINNED` | S→C | gt-layout |
| `0x0379` | `CMSG_CANCEL_TEMP_ENCHANTMENT` | C→S | gt-layout |
| `0x039D` | `SMSG_UPDATE_COMBO_POINTS` | S→C | gt-layout |
| `0x03A3` | `SMSG_INIT_EXTRA_AURA_INFO_OBSOLETE` | S→C | catalog-only |
| `0x03A4` | `SMSG_SET_EXTRA_AURA_INFO_OBSOLETE` | S→C | catalog-only |
| `0x03A5` | `SMSG_SET_EXTRA_AURA_INFO_NEED_UPDATE_OBSOLETE` | S→C | catalog-only |
| `0x03A6` | `SMSG_CLEAR_EXTRA_AURA_INFO_OBSOLETE` | S→C | catalog-only |
| `0x03BF` | `SMSG_CLEAR_TARGET` | S→C | gt-layout |
| `0x0401` | `CMSG_GET_MIRRORIMAGE_DATA` | C→S | gt-layout |
| `0x0402` | `SMSG_MIRRORIMAGE_DATA` | S→C | gt-layout |
| `0x0413` | `SMSG_TOTEM_CREATED` | S→C | gt-layout |
| `0x0414` | `CMSG_TOTEM_DESTROYED` | C→S | gt-layout |
| `0x0416` | `CMSG_NO_SPELL_VARIANCE` | C→S | catalog-only |
| `0x0458` | `CMSG_SET_RUNE_COUNT` | C→S | catalog-only |
| `0x0459` | `CMSG_SET_RUNE_COOLDOWN` | C→S | catalog-only |
| `0x047F` | `SMSG_HEALTH_UPDATE` | S→C | catalog-only |
| `0x0480` | `SMSG_POWER_UPDATE` | S→C | gt-layout |
| `0x0486` | `SMSG_CONVERT_RUNE` | S→C | gt-layout |
| `0x0487` | `SMSG_RESYNC_RUNES` | S→C | gt-layout |
| `0x0488` | `SMSG_ADD_RUNE_POWER` | S→C | gt-layout |
| `0x0491` | `SMSG_MODIFY_COOLDOWN` | S→C | gt-layout |
| `0x0495` | `SMSG_AURA_UPDATE_ALL` | S→C | gt-layout |
| `0x0496` | `SMSG_AURA_UPDATE` | S→C | gt-layout |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Aura slot records distinguish removal from present-spell data; flags select caster, duration, level/stacks and other Wrath fields. All-aura records are bounded by the payload contract, not a guessed fixed aura count.
- Cooldown lists, modifier fields, power/rune masks, mirror timers, combo points and visual notifications have separate count/mask/scalar forms. Preserve unknown spell/power identifiers and raw bits unless they select an unknown body.
- Use exact full/packed GUID and integer/float distinctions. Historic extra-aura info, rune-control and health updates remain assigned and evidence-blocked if references do not establish the layout.
- No aura stacking, resource validation, cooldown policy, mirror-timer scheduling or gameplay application of spell modifiers.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Independent aura fixtures for removal, duration-present, omitted/self caster, high caster GUID and several slots; verify complete-list termination.
- Test rune/power mask combinations, cooldown count/length arithmetic and nonzero/negative timer wire words according to their signed contract.
- Prove modifier/visual packets keep exact scalar widths and do not normalize IDs or float bits.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `src/server/game/Spells/Auras`
- `src/server/game/Entities/Unit/Unit.cpp`
- `src/server/game/Server/Packets/TotemPackets.cpp`

Blocking rows (13):

- `0x0010` `CMSG_LEARN_SPELL` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x012D` `CMSG_NEW_SPELL_SLOT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x014F` `SMSG_SPELLBREAKLOG` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x01D1` `SMSG_AURACASTLOG` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x020D` `SMSG_CLEAR_FAR_SIGHT_IMMEDIATE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03A3` `SMSG_INIT_EXTRA_AURA_INFO_OBSOLETE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03A4` `SMSG_SET_EXTRA_AURA_INFO_OBSOLETE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03A5` `SMSG_SET_EXTRA_AURA_INFO_NEED_UPDATE_OBSOLETE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03A6` `SMSG_CLEAR_EXTRA_AURA_INFO_OBSOLETE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0416` `CMSG_NO_SPELL_VARIANCE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0458` `CMSG_SET_RUNE_COUNT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0459` `CMSG_SET_RUNE_COOLDOWN` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x047F` `SMSG_HEALTH_UPDATE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.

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

### `SMSG_SPELL_COOLDOWN` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_spell_cooldown.wowm:15–21`.

Pinned Wrath codec: `wow_world_messages/src/world/shared/smsg_spell_cooldown_tbc_wrath.rs`; local provisional codec: `src/world/messages/spell_state/cooldown.rs`.

Source fixture cases: 0. Independent local literals are `S031-0134-SC-COOLDOWN-EMPTY` and `S031-0134-SC-COOLDOWN-TWO-RAW`; public test `cooldown_empty_and_multiple_entries_match_independent_literals` in `tests/spec_031.rs`.

```text
guid: Guid<u64>
flags: u8
cooldowns: SpellCooldownStatus[*payload remainder]
```

Build-12340 native handler `SpellCooldownHandler`
(`0x00806DD0..0x00807057`) reads full u64 GUID, raw u8 flags, and repeated
`(u32 spell ID, u32 cooldown)` entries. This matches AzerothCore
`Unit::BuildCooldownPacket`, `Unit.cpp:17035–17053`, and the pinned
wow_messages declaration. Preserve unknown flag bits; native tests of `0x01`
and `0x02` do not define an allowlist. Native path does not establish local
complete-body EOF behavior. See [SPEC-070 native review](../docs/evidence/spec-070-native-review.md).

### `SMSG_COOLDOWN_EVENT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_cooldown_event.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
id: Spell
guid: Guid<u64>
```

### `CMSG_CANCEL_AURA` (C→S declaration)

Definition: `wow_message_parser/wowm/world/spell/cmsg_cancel_aura.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
id: Spell
```

### `SMSG_BREAK_TARGET` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_break_target.wowm:1–5`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_break_target.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
```

### `SMSG_FISH_NOT_HOOKED` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_fish_not_hooked.wowm:3–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `SMSG_FISH_ESCAPED` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_fish_escaped.wowm:3–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `SMSG_START_MIRROR_TIMER` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_start_mirror_timer.wowm:3–12`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
timer: TimerType<u32; numeric catalog>
time_remaining: u32
duration: u32
scale: u32
is_frozen: Bool<u8>
id: Spell
```

### `SMSG_PAUSE_MIRROR_TIMER` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_pause_mirror_timer.wowm:4–9`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
timer: TimerType<u32; numeric catalog>
is_frozen: Bool<u8>
```

### `SMSG_STOP_MIRROR_TIMER` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_stop_mirror_timer.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
timer: TimerType<u32; numeric catalog>
```

### `SMSG_CLEAR_COOLDOWN` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_clear_cooldown.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
id: Spell
target: Guid<u64>
```

### `SMSG_PLAY_SPELL_VISUAL` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_play_spell_visual.wowm:3–9`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
spell_art_kit: u32
```

### `SMSG_PLAY_SPELL_IMPACT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_play_spell_impact.wowm:3–9`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
spell_visual_kit: u32
```

### `SMSG_SET_FLAT_SPELL_MODIFIER` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_set_flat_spell_modifier.wowm:1–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
eff: u8
op: u8
value: u32
```

### `SMSG_SET_PCT_SPELL_MODIFIER` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_set_pct_spell_modifier.wowm:3–11`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
eff: u8
op: u8
value: u32
```

### `CMSG_CANCEL_AUTO_REPEAT_SPELL` (C→S declaration)

Definition: `wow_message_parser/wowm/world/spell/cmsg_cancel_auto_repeat_spell.wowm:3–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `CMSG_FAR_SIGHT` (C→S declaration)

Definition: `wow_message_parser/wowm/world/spell/cmsg_far_sight.wowm:8–12`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
operation: FarSightOperation<u8; numeric catalog>
```

### `CMSG_CANCEL_GROWTH_AURA` (C→S declaration)

Definition: `wow_message_parser/wowm/world/spell/cmsg_cancel_growth_aura.wowm:3–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `SMSG_CANCEL_AUTO_REPEAT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_cancel_auto_repeat.wowm:5–9`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_cancel_auto_repeat.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
target: PackedGuid
```

### `SMSG_SUMMON_REQUEST` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_summon_request.wowm:3–9`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_summon_request.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
summoner: Guid<u64>
area: Area<u32; numeric catalog>
auto_decline_time: Milliseconds
```

### `CMSG_SUMMON_RESPONSE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/spell/cmsg_summon_response.wowm:7–12`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
summoner: Guid<u64>
agree: Bool<u8>
```

### `SMSG_FEIGN_DEATH_RESISTED` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_feign_death_resisted.wowm:3–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `SMSG_PLAYER_SKINNED` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_player_skinned.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
spirit_released: Bool<u8>
```

### `CMSG_CANCEL_TEMP_ENCHANTMENT` (C→S declaration)

Definition: `wow_message_parser/wowm/world/spell/cmsg_cancel_temp_enchantment.wowm:1–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
slot: u32
```

### `SMSG_UPDATE_COMBO_POINTS` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_update_combo_points.wowm:1–6`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
target: PackedGuid
combo_points: u8
```

### `SMSG_CLEAR_TARGET` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_clear_target.wowm:7–11`.

Pinned Wrath codec: `wow_world_messages/src/world/wrath/smsg_clear_target.rs`; local provisional codec: `src/world/messages/spell_state/target_clear.rs`.

Source fixture cases: 0. Independent local literal is `S031-03BF-SC-CLEAR-TARGET-FULL-GUID`; public test `clear_target_uses_exact_full_guid_body` in `tests/spec_031.rs`.

```text
target: Guid<u64>
```

Native `OnUnitCombatEvent` reads one full u64 target GUID for opcode `0x03BF`.
AzerothCore `SpellEffects.cpp:4786–4788` writes same 8-byte body. See
[SPEC-070 native review](../docs/evidence/spec-070-native-review.md).

### `CMSG_GET_MIRRORIMAGE_DATA` (C→S declaration)

Definition: `wow_message_parser/wowm/world/spell/cmsg_get_mirrorimage_data.wowm:7–11`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_get_mirrorimage_data.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
target: Guid<u64>
```

### `SMSG_MIRRORIMAGE_DATA` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_mirrorimage_data.wowm:18–34`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_mirrorimage_data.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
display_id: u32
race: Race<u8; numeric catalog>
gender: Gender<u8; numeric catalog>
class: Class<u8; numeric catalog>
skin_color: u8
face: u8
hair_style: u8
hair_color: u8
facial_hair: u8
guild_id: u32
display_ids: u32[11]
```

### `SMSG_TOTEM_CREATED` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_totem_created.wowm:10–17`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_totem_created.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
slot: u8
totem: Guid<u64>
duration: u32
spell: Spell
```

### `CMSG_TOTEM_DESTROYED` (C→S declaration)

Definition: `wow_message_parser/wowm/world/spell/cmsg_totem_destroyed.wowm:7–11`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_totem_destroyed.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
slot: u8
```

### `SMSG_POWER_UPDATE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_power_update.wowm:1–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_power_update.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
unit: PackedGuid
power: Power<u8; numeric catalog>
amount: u32
```

### `SMSG_CONVERT_RUNE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_convert_rune.wowm:1–6`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_convert_rune.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
index: u8
new_type: u8
```

### `SMSG_RESYNC_RUNES` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_resync_runes.wowm:8–13`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_resync_runes.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
amount_of_runes: u32; count/length for runes
runes: ResyncRune[amount_of_runes]
```

### `SMSG_ADD_RUNE_POWER` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_add_rune_power.wowm:1–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_add_rune_power.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
rune: u32
```

### `SMSG_MODIFY_COOLDOWN` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_modify_cooldown.wowm:1–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_modify_cooldown.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
spell: Spell
player: Guid<u64>
cooldown: Milliseconds
```

### `SMSG_AURA_UPDATE_ALL` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_aura_update_all.wowm:34–39`.

Pinned Wrath codec: `wow_world_messages/src/world/wrath/smsg_aura_update_all.rs`; local provisional codec: `src/world/messages/spell_state/aura_update.rs`.

Source fixture cases: 0. Independent local literal is `S031-0495-SC-AURA-UPDATE-ALL-MIXED-RAW`; public tests `aura_update_mixed_records_match_native_removal_and_flag_contract` and `aura_update_constructors_enforce_removal_and_conditional_invariants` in `tests/spec_031.rs`.

```text
unit: PackedGuid
aura_updates: AuraUpdate[*payload remainder]
```

Native reader and AzerothCore establish removal record `u8 slot + u32 zero`;
nonzero records read flags/level/stack, packed caster GUID when bit `0x08` is
clear, then duration/time when bit `0x20` is set. Pinned wow_messages reverses
the caster selector and omits removal branch. See `ORACLE-031-AURA-UPDATE` and
[SPEC-070 native review](../docs/evidence/spec-070-native-review.md).

### `SMSG_AURA_UPDATE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_aura_update.wowm:1–6`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_aura_update.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
unit: PackedGuid
aura_update: AuraUpdate
```
