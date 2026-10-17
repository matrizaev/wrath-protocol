# SPEC-027: Gameobject interactions and notifications

Status: unimplemented.

**Planning/evidence status:** source-backed candidate contracts and explicit
blocking research obligations; not a claim of completed compatibility.

Prerequisites: [SPEC-026](implemented/SPEC-026-object-update-and-destruction.md). Numeric implementation order still applies.

## Goal

Cover gameobject use/report-use, animations, despawn/reset/page-text and destructible-building notifications assigned here.

## Scope

Own the following 11 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x0014` | `CMSG_CREATEGAMEOBJECT` | C→S | catalog-only |
| `0x0032` | `SMSG_DESTRUCTIBLE_BUILDING_DAMAGE` | S→C | catalog-only |
| `0x00B1` | `CMSG_GAMEOBJ_USE` | C→S | gt-layout |
| `0x00B3` | `SMSG_GAMEOBJECT_CUSTOM_ANIM` | S→C | gt-layout |
| `0x00B4` | `CMSG_AREATRIGGER` | C→S | gt-layout |
| `0x01DF` | `SMSG_GAMEOBJECT_PAGETEXT` | S→C | gt-layout |
| `0x0215` | `SMSG_GAMEOBJECT_DESPAWN_ANIM` | S→C | gt-layout |
| `0x0278` | `SMSG_PLAY_OBJECT_SOUND` | S→C | gt-layout |
| `0x02A7` | `SMSG_GAMEOBJECT_RESET_STATE` | S→C | catalog-only |
| `0x02B8` | `SMSG_AREA_TRIGGER_MESSAGE` | S→C | gt-layout |
| `0x0481` | `CMSG_GAMEOBJ_REPORT_USE` | C→S | gt-layout |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Use exact message-specific full/packed GUID, animation, model, state and damage fields; static gameobject queries remain in SPEC-017 and updates in SPEC-026.
- Gameobject page/custom animation forms are not interchangeable with generic sound or unit animation packets. Preserve IDs and unknown state/flag bits where the body remains sizeable.
- No spawn lookup, use range, ownership, lock/key checks, destructible-state simulation or gameplay eligibility. Catalog-only state/damage records are blocked on their own evidence.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Independent use fixture with a high-octet full GUID; separate custom-animation and despawn fixtures prove scalar/GUID ordering.
- Test binary damage/state fields at width boundaries and page string termination where present.
- Do not count a generic object-update fixture as standalone interaction-message coverage.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `src/server/game/Handlers/SpellHandler.cpp`
- `src/server/game/Entities/GameObject`

Blocking rows (3):

- `0x0014` `CMSG_CREATEGAMEOBJECT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0032` `SMSG_DESTRUCTIBLE_BUILDING_DAMAGE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x02A7` `SMSG_GAMEOBJECT_RESET_STATE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.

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

### `CMSG_GAMEOBJ_USE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/gameobject/cmsg_gameobj_use.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
```

### `SMSG_GAMEOBJECT_CUSTOM_ANIM` (S→C declaration)

Definition: `wow_message_parser/wowm/world/gameobject/smsg_gameobject_custom_anim.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
animation_id: u32
```

### `CMSG_AREATRIGGER` (C→S declaration)

Definition: `wow_message_parser/wowm/world/gameobject/cmsg_areatrigger.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
trigger_id: u32
```

### `SMSG_GAMEOBJECT_PAGETEXT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/gameobject/smsg_gameobject_pagetext.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
```

### `SMSG_GAMEOBJECT_DESPAWN_ANIM` (S→C declaration)

Definition: `wow_message_parser/wowm/world/gameobject/smsg_gameobject_despawn_anim.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
```

### `SMSG_PLAY_OBJECT_SOUND` (S→C declaration)

Definition: `wow_message_parser/wowm/world/gameobject/smsg_player_object_sound.wowm:4–9`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
sound_id: u32
guid: Guid<u64>
```

### `SMSG_AREA_TRIGGER_MESSAGE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/gameobject/smsg_area_trigger_message.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
message: SizedCString<review prefix/terminator>
```

### `CMSG_GAMEOBJ_REPORT_USE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/gameobject/cmsg_gameobj_report_use.wowm:1–5`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_gameobj_report_use.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
```
