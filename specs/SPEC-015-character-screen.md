# SPEC-015: Character enumeration and character services

Status: unimplemented.

**Planning/evidence status:** source-backed candidate contracts and explicit
blocking research obligations; not a claim of completed compatibility.

Prerequisites: [SPEC-009](implemented/SPEC-009-wire-primitives-and-bounds.md), [SPEC-010](implemented/SPEC-010-world-opcode-catalogs.md), [SPEC-011](implemented/SPEC-011-world-framing.md). Numeric implementation order still applies.

## Goal

Cover character-screen requests, results, enumeration records, and appearance/name/race/faction services.

## Scope

Own the following 25 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x0036` | `CMSG_CHAR_CREATE` | C→S | gt-layout |
| `0x0037` | `CMSG_CHAR_ENUM` | C→S | gt-layout |
| `0x0038` | `CMSG_CHAR_DELETE` | C→S | gt-layout |
| `0x003A` | `SMSG_CHAR_CREATE` | S→C | gt-layout |
| `0x003B` | `SMSG_CHAR_ENUM` | S→C | gt-layout |
| `0x003C` | `SMSG_CHAR_DELETE` | S→C | gt-layout |
| `0x003D` | `CMSG_PLAYER_LOGIN` | C→S | gt-layout |
| `0x0041` | `SMSG_CHARACTER_LOGIN_FAILED` | S→C | gt-layout |
| `0x01E7` | `SMSG_INVALID_PROMOTION_CODE` | S→C | catalog-only |
| `0x0236` | `SMSG_LOGIN_VERIFY_WORLD` | S→C | gt-layout |
| `0x02C7` | `CMSG_CHAR_RENAME` | C→S | gt-layout |
| `0x02C8` | `SMSG_CHAR_RENAME` | S→C | gt-layout |
| `0x0338` | `SMSG_CHARACTER_PROFILE` | S→C | catalog-only |
| `0x0339` | `SMSG_CHARACTER_PROFILE_REALM_CONNECTED` | S→C | catalog-only |
| `0x038B` | `SMSG_REALM_SPLIT` | S→C | gt-layout |
| `0x038C` | `CMSG_REALM_SPLIT` | C→S | gt-layout |
| `0x0426` | `CMSG_ALTER_APPEARANCE` | C→S | gt-layout |
| `0x0427` | `SMSG_ENABLE_BARBER_SHOP` | S→C | gt-layout |
| `0x0428` | `SMSG_BARBER_SHOP_RESULT` | S→C | gt-layout |
| `0x0473` | `CMSG_CHAR_CUSTOMIZE` | C→S | gt-layout |
| `0x0474` | `SMSG_CHAR_CUSTOMIZE` | S→C | gt-layout |
| `0x04D9` | `CMSG_CHAR_FACTION_CHANGE` | C→S | gt-layout |
| `0x04DA` | `SMSG_CHAR_FACTION_CHANGE` | S→C | gt-layout |
| `0x04F8` | `CMSG_CHAR_RACE_CHANGE` | C→S | gt-layout |
| `0x050C` | `CMSG_SET_CHARACTER_MODEL` | C→S | catalog-only |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Character enumeration uses a bounded count, full GUIDs, name/appearance/class/race fields, positions/maps, character flags, pet fields, and the exact Wrath equipment record count/order. Character flags remain masks.
- Creation/delete/rename/customize/race/faction/declined-name replies have result-dependent payloads. Distinguish absent character data on failure from a valid empty string or zero GUID.
- Equipment display records and reserved fields retain exact widths; list order is caller-provided, not sorted by codec. Preserve raw race/class/style identifiers where they do not select an unknown layout.
- Do not enforce name availability, race/class eligibility, paid-service entitlement, or character-count policy. Catalog-only character service/profile slots need independent layout evidence.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Freeze empty and two-character enum fixtures with different flags and all equipment slots; check precise record count and length.
- Test every result-tail shape for create/delete/rename/customize and faction/race changes, including declined-name arrays and missing name terminators.
- Regression: high GUID bytes, character flag combinations, equipment count mismatch, and valid wire appearance values rejected only by application policy.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `src/server/game/Handlers/CharacterHandler.cpp`
- `src/server/game/Server/Packets/CharacterPackets.cpp`

Blocking rows (4):

- `0x01E7` `SMSG_INVALID_PROMOTION_CODE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0338` `SMSG_CHARACTER_PROFILE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0339` `SMSG_CHARACTER_PROFILE_REALM_CONNECTED` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x050C` `CMSG_SET_CHARACTER_MODEL` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.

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

### `CMSG_CHAR_CREATE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/character_screen/cmsg_char_create.wowm:46–59`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_char_create.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
name: CString<NUL>
race: Race<u8; numeric catalog>
class: Class<u8; numeric catalog>
gender: Gender<u8; numeric catalog>
skin_color: u8
face: u8
hair_style: u8
hair_color: u8
facial_hair: u8
outfit_id: u8; reference constant 0
```

### `CMSG_CHAR_ENUM` (C→S declaration)

Definition: `wow_message_parser/wowm/world/character_screen/cmsg_char_enum.wowm:2–4`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 1; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `CMSG_CHAR_DELETE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/character_screen/cmsg_char_delete.wowm:5–9`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 1; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
```

### `SMSG_CHAR_CREATE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/character_screen/smsg_char_create.wowm:3–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_char_create.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
result: WorldResult<u8; numeric catalog>
```

### `SMSG_CHAR_ENUM` (S→C declaration)

Definition: `wow_message_parser/wowm/world/character_screen/smsg_char_enum_3_3_5.wowm:3–8`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_char_enum.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
amount_of_characters: u8; count/length for characters
characters: Character[amount_of_characters]
```

### `SMSG_CHAR_DELETE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/character_screen/smsg_char_delete.wowm:3–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_char_delete.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
result: WorldResult<u8; numeric catalog>
```

### `CMSG_PLAYER_LOGIN` (C→S declaration)

Definition: `wow_message_parser/wowm/world/character_screen/cmsg_player_login.wowm:6–10`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 1; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
```

### `SMSG_CHARACTER_LOGIN_FAILED` (S→C declaration)

Definition: `wow_message_parser/wowm/world/character_screen/smsg_character_login_failed.wowm:3–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_character_login_failed.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
result: WorldResult<u8; numeric catalog>
```

### `SMSG_LOGIN_VERIFY_WORLD` (S→C declaration)

Definition: `wow_message_parser/wowm/world/character_screen/smsg_login_verify_world.wowm:4–9`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_login_verify_world.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
map: Map<u32; numeric catalog>
position: Vector4d
```

### `CMSG_CHAR_RENAME` (C→S declaration)

Definition: `wow_message_parser/wowm/world/character_screen/cmsg_char_rename.wowm:4–9`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 1; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
character: Guid<u64>
new_name: CString<NUL>
```

### `SMSG_CHAR_RENAME` (S→C declaration)

Definition: `wow_message_parser/wowm/world/character_screen/smsg_char_rename.wowm:2–10`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_char_rename.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
result: WorldResult<u8; numeric catalog>
if selector(result; RESPONSE_SUCCESS):
    character: Guid<u64>
    new_name: CString<NUL>
```

### `SMSG_REALM_SPLIT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/character_screen/smsg_realm_split.wowm:9–16`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
realm_id: u32
state: RealmSplitState<u32; numeric catalog>
split_date: CString<NUL>
```

### `CMSG_REALM_SPLIT` (C→S declaration)

Definition: `wow_message_parser/wowm/world/character_screen/cmsg_realm_split.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
realm_id: u32
```

### `CMSG_ALTER_APPEARANCE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/character_screen/cmsg_alter_appearance.wowm:1–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_alter_appearance.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
hair: u32
hair_color: u32
facial_hair: u32
```

### `SMSG_ENABLE_BARBER_SHOP` (S→C declaration)

Definition: `wow_message_parser/wowm/world/character_screen/smsg_enable_barber_shop.wowm:1–3`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_enable_barber_shop.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `SMSG_BARBER_SHOP_RESULT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/character_screen/smsg_barber_shop_result.wowm:10–14`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_barber_shop_result.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
result: BarberShopResult<u32; numeric catalog>
```

### `CMSG_CHAR_CUSTOMIZE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/character_screen/cmsg_char_customize.wowm:1–12`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_char_customize.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
player: Guid<u64>
new_name: CString<NUL>
gender: Gender<u8; numeric catalog>
skin_color: u8
hair_color: u8
hair_style: u8
facial_hair: u8
face: u8
```

### `SMSG_CHAR_CUSTOMIZE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/character_screen/smsg_char_customize.wowm:1–15`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_char_customize.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
result: WorldResult<u8; numeric catalog>
if selector(result; RESPONSE_SUCCESS):
    guid: Guid<u64>
    name: CString<NUL>
    gender: Gender<u8; numeric catalog>
    skin_color: u8
    face: u8
    hair_style: u8
    hair_color: u8
    facial_hair: u8
```

### `CMSG_CHAR_FACTION_CHANGE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/character_screen/cmsg_char_faction_change.wowm:1–13`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_char_faction_change.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
name: CString<NUL>
gender: Gender<u8; numeric catalog>
skin_color: u8
hair_color: u8
hair_style: u8
facial_hair: u8
face: u8
race: Race<u8; numeric catalog>
```

### `SMSG_CHAR_FACTION_CHANGE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/character_screen/smsg_char_faction_change.wowm:1–16`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_char_faction_change.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
result: WorldResult<u8; numeric catalog>
if selector(result; RESPONSE_SUCCESS):
    guid: Guid<u64>
    name: CString<NUL>
    gender: Gender<u8; numeric catalog>
    skin_color: u8
    face: u8
    hair_style: u8
    hair_color: u8
    facial_hair: u8
    race: Race<u8; numeric catalog>
```

### `CMSG_CHAR_RACE_CHANGE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/character_screen/cmsg_char_race_change.wowm:1–13`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_char_race_change.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
player: Guid<u64>
name: CString<NUL>
gender: Gender<u8; numeric catalog>
skin_color: u8
hair_color: u8
hair_style: u8
facial_hair: u8
face: u8
race: Race<u8; numeric catalog>
```
