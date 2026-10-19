# SPEC-049: Pets, stables and pet talents

Status: unimplemented.

**Planning/evidence status:** source-backed candidate contracts and explicit
blocking research obligations; not a claim of completed compatibility.

Prerequisites: [SPEC-048](SPEC-048-petitions-and-tabards.md). Numeric implementation order still applies.

## Goal

Cover pet actions/commands/names/spell bars/casts/talents/cooldowns and stable-service payloads.

## Scope

Own the following 37 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x001C` | `CMSG_PETGODMODE` | C→S | catalog-only |
| `0x001D` | `SMSG_PETGODMODE` | S→C | catalog-only |
| `0x0052` | `CMSG_PET_NAME_QUERY` | C→S | gt-layout |
| `0x0053` | `SMSG_PET_NAME_QUERY_RESPONSE` | S→C | gt-layout |
| `0x0173` | `SMSG_PET_TAME_FAILURE` | S→C | gt-layout |
| `0x0174` | `CMSG_PET_SET_ACTION` | C→S | gt-layout |
| `0x0175` | `CMSG_PET_ACTION` | C→S | gt-layout |
| `0x0176` | `CMSG_PET_ABANDON` | C→S | gt-layout |
| `0x0177` | `CMSG_PET_RENAME` | C→S | gt-layout |
| `0x0178` | `SMSG_PET_NAME_INVALID` | S→C | gt-layout |
| `0x0179` | `SMSG_PET_SPELLS` | S→C | gt-layout |
| `0x017A` | `SMSG_PET_MODE` | S→C | gt-layout |
| `0x026B` | `CMSG_PET_CANCEL_AURA` | C→S | gt-layout |
| `0x026F` | `MSG_LIST_STABLED_PETS` | C↔S | gt-layout; MSG review |
| `0x0270` | `CMSG_STABLE_PET` | C→S | gt-layout |
| `0x0271` | `CMSG_UNSTABLE_PET` | C→S | gt-layout |
| `0x0272` | `CMSG_BUY_STABLE_SLOT` | C→S | gt-layout |
| `0x0273` | `SMSG_STABLE_RESULT` | S→C | gt-layout |
| `0x0274` | `CMSG_STABLE_REVIVE_PET` | C→S | catalog-only |
| `0x0275` | `CMSG_STABLE_SWAP_PET` | C→S | gt-layout |
| `0x0279` | `CMSG_REQUEST_PET_INFO` | C→S | gt-layout |
| `0x02AF` | `SMSG_PET_BROKEN` | S→C | gt-layout |
| `0x02C6` | `SMSG_PET_ACTION_FEEDBACK` | S→C | gt-layout |
| `0x02EA` | `CMSG_PET_STOP_ATTACK` | C→S | gt-layout |
| `0x02F0` | `CMSG_PET_UNLEARN` | C→S | gt-layout |
| `0x02F1` | `SMSG_PET_UNLEARN_CONFIRM` | S→C | gt-layout |
| `0x02F3` | `CMSG_PET_SPELL_AUTOCAST` | C→S | gt-layout |
| `0x0324` | `SMSG_PET_ACTION_SOUND` | S→C | gt-layout |
| `0x0325` | `SMSG_PET_DISMISS_SOUND` | S→C | gt-layout |
| `0x0475` | `SMSG_PET_RENAMEABLE` | S→C | catalog-only |
| `0x047A` | `CMSG_PET_LEARN_TALENT` | C→S | gt-layout |
| `0x047B` | `CMSG_PET_UNLEARN_TALENTS` | C→S | catalog-only |
| `0x048D` | `CMSG_DISMISS_CRITTER` | C→S | gt-layout |
| `0x0492` | `SMSG_PET_UPDATE_COMBO_POINTS` | S→C | gt-layout |
| `0x0499` | `SMSG_PET_LEARNED_SPELL` | S→C | gt-layout |
| `0x049A` | `SMSG_PET_UNLEARNED_SPELL` | S→C | gt-layout |
| `0x04AA` | `SMSG_PET_GUIDS` | S→C | gt-layout |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Pet action words contain command/action-state bit fields; preserve raw bits and distinguish them from mutually exclusive command enums. Pet GUID/name/declined-name records retain their exact count/order.
- Pet spell/action bars, cooldown lists and talent groups have their own masks, fixed record counts and result branches, even when sharing spell/target structures with player packets. `SMSG_TALENTS_INFO` (`0x04C0`, including its pet selector branch) and `CMSG_LEARN_PREVIEW_TALENTS_PET` (`0x04C2`) are owned by SPEC-033, not this spec; SPEC-049 owns its separately listed pet-talent opcodes, including `0x047A` and `0x047B`.
- Stable lists/results and abandon/rename/unlearn forms preserve NPC/pet IDs, slots, levels and names. No ownership, tameability, pet AI, action authorization or stable-slot policy.
- Catalog-only revive/renameable/unlearn variants remain evidence obligations, not assumed counterparts of player spell messages.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Freeze complete pet action bars and several cooldown/talent records, combined action bits, cast target branches and all stable-result shapes.
- Test pet name/declined forms with high GUID bytes and distinct pet numbers; independently check fixed action-bar slots.
- Reject malformed counts/tails while retaining wire values that gameplay might reject, such as unknown pet spell IDs.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `src/server/game/Handlers/PetHandler.cpp`
- `src/server/game/Server/Packets/PetPackets.cpp`

Blocking rows (5):

- `0x001C` `CMSG_PETGODMODE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x001D` `SMSG_PETGODMODE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0274` `CMSG_STABLE_REVIVE_PET` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0475` `SMSG_PET_RENAMEABLE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x047B` `CMSG_PET_UNLEARN_TALENTS` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.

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

### `CMSG_PET_NAME_QUERY` (C→S declaration)

Definition: `wow_message_parser/wowm/world/queries/cmsg_pet_name_query.wowm:1–6`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 1; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
pet_number: u32
guid: Guid<u64>
```

### `SMSG_PET_NAME_QUERY_RESPONSE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/queries/smsg_pet_name_query_response.wowm:30–40`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
pet_number: u32
name: CString<NUL>
pet_name_timestamp: u32
names: PetQueryDisabledNames<u8; numeric catalog>
if selector(names; PRESENT):
    declined_names: CString<NUL>[5]
```

### `SMSG_PET_TAME_FAILURE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/pet/smsg_pet_tame_failure.wowm:48–52`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_pet_tame_failure.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
reason: PetTameFailureReason<u8; numeric catalog>
```

### `CMSG_PET_SET_ACTION` (C→S declaration)

Definition: `wow_message_parser/wowm/world/pet/cmsg_pet_set_action.wowm:3–13`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
position1: u32
data1: u32
optional tail extra (review presence selector):
    position2: u32
    data2: u32
```

### `CMSG_PET_ACTION` (C→S declaration)

Definition: `wow_message_parser/wowm/world/pet/cmsg_pet_action.wowm:3–10`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
pet: Guid<u64>
data: u32
target: Guid<u64>
```

### `CMSG_PET_ABANDON` (C→S declaration)

Definition: `wow_message_parser/wowm/world/pet/cmsg_pet_abandon.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
pet: Guid<u64>
```

### `CMSG_PET_RENAME` (C→S declaration)

Definition: `wow_message_parser/wowm/world/pet/cmsg_pet_rename.wowm:8–14`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
pet: Guid<u64>
name: CString<NUL>
declined: Bool<u8>
```

### `SMSG_PET_NAME_INVALID` (S→C declaration)

Definition: `wow_message_parser/wowm/world/pet/smsg_pet_name_invalid.wowm:32–41`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
reason: PetNameInvalidReason<u32; numeric catalog>
name: CString<NUL>
included: DeclinedPetNameIncluded<u8; numeric catalog>
if selector(included; INCLUDED):
    declined_names: CString<NUL>[5]
```

### `SMSG_PET_SPELLS` (S→C declaration)

Definition: `wow_message_parser/wowm/world/pet/smsg_pet_spells.wowm:40–58`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_pet_spells.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
pet: Guid<u64>
optional tail action_bars (review presence selector):
    family: CreatureFamily<u16; numeric catalog>
    duration: u32
    react: PetReactState<u8; numeric catalog>
    command: PetCommandState<u8; numeric catalog>
    unknown: u8
    pet_enabled: PetEnabled<u8; numeric catalog>
    action_bars: u32[10]
    amount_of_spells: u8; count/length for spells
    spells: u32[amount_of_spells]
    amount_of_cooldowns: u8; count/length for cooldowns
    cooldowns: PetSpellCooldown[amount_of_cooldowns]
```

### `SMSG_PET_MODE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/pet/smsg_pet_mode.wowm:8–17`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
react_state: PetReactState<u8; numeric catalog>
command_state: PetCommandState<u8; numeric catalog>
unknown1: u8
pet_enabled: PetEnabled<u8; numeric catalog>
```

### `CMSG_PET_CANCEL_AURA` (C→S declaration)

Definition: `wow_message_parser/wowm/world/pet/cmsg_pet_cancel_aura.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
id: Spell
```

### `MSG_LIST_STABLED_PETS_Client` (C→S declaration)

Definition: `wow_message_parser/wowm/world/pet/msg_list_stabled_pets_client.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
npc: Guid<u64>
```

### `MSG_LIST_STABLED_PETS_Server` (S→C declaration)

Definition: `wow_message_parser/wowm/world/pet/msg_list_stabled_pets_server.wowm:13–20`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
npc: Guid<u64>
amount_of_pets: u8; count/length for pets
stable_slots: u8
pets: StabledPet[amount_of_pets]
```

### `CMSG_STABLE_PET` (C→S declaration)

Definition: `wow_message_parser/wowm/world/pet/cmsg_stable_pet.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
stable_master: Guid<u64>
```

### `CMSG_UNSTABLE_PET` (C→S declaration)

Definition: `wow_message_parser/wowm/world/pet/cmsg_unstable_pet.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
stable_master: Guid<u64>
pet_number: u32
```

### `CMSG_BUY_STABLE_SLOT` (C→S declaration)

Definition: `wow_message_parser/wowm/world/pet/cmsg_buy_stable_slot.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
npc: Guid<u64>
```

### `SMSG_STABLE_RESULT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/pet/smsg_stable_result.wowm:39–43`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_stable_result.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
result: StableResult<u8; numeric catalog>
```

### `CMSG_STABLE_SWAP_PET` (C→S declaration)

Definition: `wow_message_parser/wowm/world/pet/cmsg_stable_swap_pet.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
npc: Guid<u64>
pet_slot: u32
```

### `CMSG_REQUEST_PET_INFO` (C→S declaration)

Definition: `wow_message_parser/wowm/world/pet/cmsg_request_pet_info.wowm:3–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `SMSG_PET_BROKEN` (S→C declaration)

Definition: `wow_message_parser/wowm/world/pet/smsg_pet_broken.wowm:4–6`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `SMSG_PET_ACTION_FEEDBACK` (S→C declaration)

Definition: `wow_message_parser/wowm/world/pet/smsg_pet_action_feedback.wowm:10–14`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
feedback: PetFeedback<u8; numeric catalog>
```

### `CMSG_PET_STOP_ATTACK` (C→S declaration)

Definition: `wow_message_parser/wowm/world/pet/cmsg_pet_stop_attack.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
pet: Guid<u64>
```

### `CMSG_PET_UNLEARN` (C→S declaration)

Definition: `wow_message_parser/wowm/world/pet/cmsg_pet_unlearn.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
pet: Guid<u64>
```

### `SMSG_PET_UNLEARN_CONFIRM` (S→C declaration)

Definition: `wow_message_parser/wowm/world/pet/smsg_pet_unlearn_confirm.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
pet: Guid<u64>
talent_reset_cost: u32
```

### `CMSG_PET_SPELL_AUTOCAST` (C→S declaration)

Definition: `wow_message_parser/wowm/world/pet/cmsg_pet_spell_autocast.wowm:3–9`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
id: Spell
autocast_enabled: Bool<u8>
```

### `SMSG_PET_ACTION_SOUND` (S→C declaration)

Definition: `wow_message_parser/wowm/world/pet/smsg_pet_action_sound.wowm:8–13`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
reason: PetTalkReason<u32; numeric catalog>
```

### `SMSG_PET_DISMISS_SOUND` (S→C declaration)

Definition: `wow_message_parser/wowm/world/pet/smsg_pet_dismiss_sound.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
sound_id: u32
position: Vector3d
```

### `CMSG_PET_LEARN_TALENT` (C→S declaration)

Definition: `wow_message_parser/wowm/world/spell/cmsg_pet_learn_talent.wowm:1–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_pet_learn_talent.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
pet: Guid<u64>
talent: u32
rank: u32
```

### `CMSG_DISMISS_CRITTER` (C→S declaration)

Definition: `wow_message_parser/wowm/world/pet/cmsg_dismiss_critter.wowm:1–5`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_dismiss_critter.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
critter: Guid<u64>
```

### `SMSG_PET_UPDATE_COMBO_POINTS` (S→C declaration)

Definition: `wow_message_parser/wowm/world/pet/smsg_pet_update_combo_points.wowm:1–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_pet_update_combo_points.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
unit: PackedGuid
target: PackedGuid
combo_points: u8
```

### `SMSG_PET_LEARNED_SPELL` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_pet_learned_spell.wowm:1–5`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_pet_learned_spell.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
spell: Spell
```

### `SMSG_PET_UNLEARNED_SPELL` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_pet_unlearned_spell.wowm:1–5`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_pet_unlearned_spell.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
spell: Spell
```

### `SMSG_PET_GUIDS` (S→C declaration)

Definition: `wow_message_parser/wowm/world/pet/smsg_pet_guids.wowm:1–6`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_pet_guids.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
amount_of_guids: u32; count/length for guids
guids: Guid<u64>[amount_of_guids]
```
