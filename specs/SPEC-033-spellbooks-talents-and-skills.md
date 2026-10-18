# SPEC-033: Spellbooks, talents, glyphs and skills

Status: partially implemented by SPEC-070 provisional slice; full SPEC-033 unimplemented.

**Planning/evidence status:** one native-reviewed body codec is provisional. Remaining rows retain source-backed candidate contracts and explicit blocking research obligations; no full compatibility claim.

Prerequisites: [SPEC-032](implemented/SPEC-032-combat-spell-and-threat-logs.md). Numeric implementation order still applies.

## Goal

Cover spellbook initialization/changes, talent previews/reset/inspection, glyph and skill/proficiency payloads.

## Scope

Own the following 21 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x0127` | `SMSG_SET_PROFICIENCY` | S→C | gt-layout |
| `0x012A` | `SMSG_INITIAL_SPELLS` | S→C | native body reviewed; two u16-counted record arrays |
| `0x012B` | `SMSG_LEARNED_SPELL` | S→C | gt-layout |
| `0x012C` | `SMSG_SUPERCEDED_SPELL` | S→C | gt-layout |
| `0x0201` | `CMSG_UNLEARN_SPELL` | C→S | catalog-only |
| `0x0202` | `CMSG_UNLEARN_SKILL` | C→S | gt-layout |
| `0x0203` | `SMSG_REMOVED_SPELL` | S→C | gt-layout |
| `0x0213` | `CMSG_UNLEARN_TALENTS` | C→S | gt-layout |
| `0x021F` | `CMSG_SKILL_BUY_STEP` | C→S | catalog-only |
| `0x0220` | `CMSG_SKILL_BUY_RANK` | C→S | catalog-only |
| `0x0251` | `CMSG_LEARN_TALENT` | C→S | gt-layout |
| `0x02AA` | `MSG_TALENT_WIPE_CONFIRM` | C↔S | gt-layout; MSG review |
| `0x03F4` | `SMSG_INSPECT_TALENT` | S→C | gt-layout |
| `0x041E` | `SMSG_SEND_UNLEARN_SPELLS` | S→C | gt-layout |
| `0x0466` | `CMSG_SET_GLYPH_SLOT` | C→S | catalog-only |
| `0x0467` | `CMSG_SET_GLYPH` | C→S | catalog-only |
| `0x04C0` | `SMSG_TALENTS_INFO` | S→C | gt-layout |
| `0x04C1` | `CMSG_LEARN_PREVIEW_TALENTS` | C→S | gt-layout |
| `0x04C2` | `CMSG_LEARN_PREVIEW_TALENTS_PET` | C→S | gt-layout |
| `0x04C3` | `CMSG_SET_ACTIVE_TALENT_GROUP_OBSOLETE` | C→S | catalog-only |
| `0x04FA` | `SMSG_TALENTS_INVOLUNTARILY_RESET` | S→C | gt-layout |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Wrath spellbook and talent data preserve group count, active group, counted talent/glyph/spell entries and result flags, including their exact count widths and reserved fields.
- Player and pet talent records have distinct structures; player forms are owned here while pet-specific opcode forms remain assigned to SPEC-049. Shared structures still require complete definitions.
- Inspection gear/talent masks, glyph IDs and proficiency masks retain full bits and selected fields. Obsolete active-group or legacy skill-buy layouts need explicit evidence.
- No talent prerequisites, spec activation rules, allowed glyph slots, skill caps or trainer pricing. Do not narrow valid numeric IDs to available application content.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Freeze zero/one/two-group talent fixtures with distinct glyph arrays and active group values; inspect all relevant mask branches.
- Test learned/removed/superseded spell forms independently, preview talent count limits, reset results and fixed Wrath record widths.
- Named regressions cover pet/player inspection differences and preserving unknown proficiency bits.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `src/server/game/Handlers/SkillHandler.cpp`
- `src/server/game/Handlers/SpellHandler.cpp`
- `src/server/game/Entities/Player/Player.cpp`

Blocking rows (6):

- `0x0201` `CMSG_UNLEARN_SPELL` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x021F` `CMSG_SKILL_BUY_STEP` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0220` `CMSG_SKILL_BUY_RANK` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0466` `CMSG_SET_GLYPH_SLOT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0467` `CMSG_SET_GLYPH` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x04C3` `CMSG_SET_ACTIVE_TALENT_GROUP_OBSOLETE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.

Before implementing each remaining row, inspect matching source declarations,
Rust codecs/manual helpers and tests plus AzerothCore readers/writers; freeze
reviewed field tables and independent expected bytes. Resolve every blocker and
native-build discrepancy. `SMSG_INITIAL_SPELLS` is a SPEC-070 provisional
exception: its codec, count bounds, and fixtures are documented in
[`tests/fixtures/spec_033/README.md`](../tests/fixtures/spec_033/README.md).
Do not declare coverage from round trips or opaque forwarding.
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

### `SMSG_SET_PROFICIENCY` (S→C declaration)

Definition: `wow_message_parser/wowm/world/item/smsg_set_proficiency.wowm:1–6`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_set_proficiency.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
class: ItemClass<u8; numeric catalog>
item_sub_class_mask: u32
```

### `SMSG_INITIAL_SPELLS` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_initial_spells.wowm:54–63`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_initial_spells.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
unknown1: u8
spell_count: u16; count/length for initial_spells
initial_spells: InitialSpell[spell_count]
cooldown_count: u16; count/length for cooldowns
cooldowns: CooldownSpell[cooldown_count]
```

Native `OnInitialSpells` reads u8 header, u16 spell count, 6-byte spell records,
u16 cooldown count, then 16-byte cooldown records. AzerothCore
`Player::SendInitialSpells`, `Player.cpp:2793–2892`, writes same order. Native
uses category-cooldown high bit internally but codec must preserve raw bits. Body
length `5 + 6 * spell_count + 16 * cooldown_count`; see
[SPEC-070 native review](../docs/evidence/spec-070-native-review.md).

### `SMSG_LEARNED_SPELL` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_learned_spell.wowm:7–13`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_learned_spell.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
id: Spell
unknown: u16
```

### `SMSG_SUPERCEDED_SPELL` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_superceded_spell.wowm:8–13`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_superceded_spell.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
new: Spell
old: Spell
```

### `CMSG_UNLEARN_SKILL` (C→S declaration)

Definition: `wow_message_parser/wowm/world/spell/cmsg_unlearn_skill.wowm:1–5`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_unlearn_skill.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
skill: Skill<u32; numeric catalog>
```

### `SMSG_REMOVED_SPELL` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_removed_spell.wowm:7–11`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_removed_spell.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
spell: Spell
```

### `CMSG_UNLEARN_TALENTS` (C→S declaration)

Definition: `wow_message_parser/wowm/world/spell/cmsg_unlearn_talents.wowm:1–3`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `CMSG_LEARN_TALENT` (C→S declaration)

Definition: `wow_message_parser/wowm/world/spell/cmsg_learn_talent.wowm:1–6`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_learn_talent.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
talent: Talent<u32; numeric catalog>
requested_rank: u32
```

### `MSG_TALENT_WIPE_CONFIRM_Client` (C→S declaration)

Definition: `wow_message_parser/wowm/world/spell/msg_talent_wipe_confirm_client.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
wiping_npc: Guid<u64>
```

### `MSG_TALENT_WIPE_CONFIRM_Server` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/msg_talent_wipe_confirm_server.wowm:5–10`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
wiping_npc: Guid<u64>
cost_in_copper: u32
```

### `SMSG_INSPECT_TALENT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_inspect_talent.wowm:33–44`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_inspect_talent.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
player: PackedGuid
unspent_talent_points: u32
amount_of_specs: u8; count/length for specs
active_spec: u8
specs: InspectTalentSpec[amount_of_specs]
amount_of_glyphs: u8; count/length for glyphs
glyphs: u16[amount_of_glyphs]
talent_gear_mask: InspectTalentGearMask
```

### `SMSG_SEND_UNLEARN_SPELLS` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_send_unlearn_spells.wowm:8–13`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_send_unlearn_spells.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
amount_of_spells: u32; count/length for spells
spells: Spell[amount_of_spells]
```

### `SMSG_TALENTS_INFO` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_talents_info.wowm:17–30`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_talents_info.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
talent_type: TalentInfoType<u8; numeric catalog>
points_left: u32
if selector(talent_type; PET):
    amount_of_talents: u8; count/length for talents
    talents: InspectTalent[amount_of_talents]
else if selector(talent_type; PLAYER):
    amount_of_specs: u8; count/length for specs
    active_spec: u8
    specs: TalentInfoSpec[amount_of_specs]
```

### `CMSG_LEARN_PREVIEW_TALENTS` (C→S declaration)

Definition: `wow_message_parser/wowm/world/spell/cmsg_learn_preview_talents.wowm:8–13`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_learn_preview_talents.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
amount_of_talents: u32; count/length for talents
talents: PreviewTalent[amount_of_talents]
```

### `CMSG_LEARN_PREVIEW_TALENTS_PET` (C→S declaration)

Definition: `wow_message_parser/wowm/world/spell/cmsg_learn_preview_talents_pet.wowm:1–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_learn_preview_talents_pet.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
pet: Guid<u64>
amount_of_talents: u32; count/length for talents
talents: PreviewTalent[amount_of_talents]
```

### `SMSG_TALENTS_INVOLUNTARILY_RESET` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_talents_involuntarily_reset.wowm:2–6`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_talents_involuntarily_reset.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
unknown: u8
```
