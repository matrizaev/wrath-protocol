# SPEC-015: Character enumeration and character services

Status: unimplemented.

**Planning/evidence status:** catalog-only dispositions recorded; per-message
two-source review, independent fixtures, and implementation acceptance remain
pending. Not a claim of completed compatibility.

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
| `0x01E7` | `SMSG_INVALID_PROMOTION_CODE` | native S→C handler | empty-body candidate; native handler consumes no body |
| `0x0236` | `SMSG_LOGIN_VERIFY_WORLD` | S→C | gt-layout |
| `0x02C7` | `CMSG_CHAR_RENAME` | C→S | gt-layout |
| `0x02C8` | `SMSG_CHAR_RENAME` | S→C | gt-layout |
| `0x0338` | `SMSG_CHARACTER_PROFILE` | catalog label only; no native client route found | no build-12340 body contract admitted |
| `0x0339` | `SMSG_CHARACTER_PROFILE_REALM_CONNECTED` | catalog label only; no native client route found | no build-12340 body contract admitted |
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
| `0x050C` | `CMSG_SET_CHARACTER_MODEL` | catalog label only; no native client sender found | no build-12340 body contract admitted |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. The declined-name
request/result pair (`0x0419`/`0x041A`) belongs to [SPEC-043](SPEC-043-social-contacts-and-who.md), not this 25-slot scope. No production reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Character enumeration uses a `u8` record count, full GUIDs, name/appearance/class/race fields, positions/maps, character flags, pet fields, and exactly 23 Wrath equipment records. Check count feasibility against remaining bytes before allocation/iteration; do not adopt the client UI's 10-character display limit as wire validity. Character flags remain masks.
- Creation/delete/rename/customize/race/faction replies have result-dependent payloads. Distinguish absent character data on failure from a valid empty string or zero GUID.
- Equipment records are exactly `display_id:u32, inventory_type:u8, enchantment:u32`; native reader shows no reserved bytes. Preserve record order. Preserve raw race/class/style identifiers where they do not select an unknown layout.
- Do not enforce name availability, race/class eligibility, paid-service entitlement, or character-count policy. Retain catalog labels without inventing codecs when no build-12340 client/server wire endpoint or body contract is evidenced. Such dispositions are bounded to the reviewed target sources; they do not assert that custom servers cannot reuse an opcode.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Freeze empty and two-character enum fixtures with different flags and all equipment slots; check precise record count and length.
- Test every result-tail shape for create/delete/rename/customize and faction/race changes, plus missing name terminators. Declined-name arrays belong to SPEC-043 (`0x0419` request; `0x041A` result).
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

### Native-client evidence and catalog-only dispositions

Disassembly target: unmodified build-12340 Windows 386 client, SHA-256
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`; reviewed
with `llvm-objdump` 18.1.3 against the `3.3.5a-windows-386` Binana profile.
These are static-client findings, not packet captures.

- `0x01E7 SMSG_INVALID_PROMOTION_CODE`: native dispatch registration at
  `0x0052B63F` binds opcode `0x01E7` to handler `0x00526530`. Its opcode branch
  at `0x0052653C` jumps to `0x00526656`, which displays client error `0x01E5`
  and returns without reading the packet reader argument. The pinned
  wow_messages generated document
  `wowm_language/src/docs/smsg_invalid_promotion_code.md` declares an empty
  body; its originating `.wowm` file is not present in the pinned checkout.
  AzerothCore marks the server opcode `STATUS_NEVER` and has no writer. Decision:
  retain S→C empty-body candidate. Native trailing-byte acceptance/rejection
  remains unknown; an exact-body codec may reject tails under this crate's
  complete-message contract without claiming native rejection.
- `0x0338 SMSG_CHARACTER_PROFILE` and
  `0x0339 SMSG_CHARACTER_PROFILE_REALM_CONNECTED`: neither opcode appears in
  the native client's direct `SetMessageHandler` registration calls; no
  corresponding client body reader was found. The pinned wow_messages tree has
  no layout/codec, and AzerothCore marks both `STATUS_NEVER` with no writer.
  Disassembly immediates matching `0x0338` are structure sizes/offsets;
  `0x0339` uses are arguments to `ClntObjMgrObjectPtr` (`0x004D4DB0`), not
  message dispatch. An exhaustive static scan of all 597 direct calls to the
  registration wrapper at `0x006B0B80` found no registration for either
  opcode. Decision: keep catalog names only; do not create empty
  message codecs or claim a body layout/direction beyond catalog labels.
- `0x050C CMSG_SET_CHARACTER_MODEL`: no native client message writer was found.
  Its only opcode-sized immediate use at `0x006FA321` is passed to
  `ClntObjMgrObjectPtr` (`0x004D4DB0`) with an object-manager lookup; it is not
  a network send. AzerothCore registers `STATUS_NEVER/Handle_NULL`, and no
  wow_messages body declaration exists. Decision: retain catalog name only;
  do not infer an empty C→S packet.

The profile/model decisions mean no official target-build wire endpoint was
established in the reviewed client/server sources; they do not prove that an
unmodified third-party server cannot emit or accept reused opcodes. No blocker
among these four catalog-only rows remains, but per-message source review,
independent fixtures, and implementation acceptance remain separate gates.

Additional native layout findings relevant to field-table evidence:

- `ClientConnection__HandleCharEnum` (`0x00464C10–0x00464F4D`) reads a `u8`
  character count, full `u64` GUID, NUL-terminated name, nine `u8` identity /
  appearance / level fields, then zone/map `u32`, three `f32` coordinates,
  guild ID and two flag words (`u32` each), first-login `u8`, three pet `u32`
  fields, and exactly 23 equipment records of `u32 + u8 + u32`. No reserved
  bytes occur in this reader. Excluding name bytes, each record has 269 fixed
  bytes; encoded size is `269 + name_bytes + 1`. The native UI clamps counts
  above 10 (`0x00464C4C–0x00464C5D`); this is client policy, not a wire count
  limit. AzerothCore `Player::BuildEnumData` (`Entities/Player/Player.cpp:1154–1346`)
  and the pinned wow_messages 3.3.5 enum declaration agree on the field sequence
  and 23 `display_id:u32, inventory_type:u8, enchantment:u32` entries.
- Native result readers: create (`ClientConnection__HandleCharacterCreate`,
  `0x006B15C0`), delete (`ClientConnection__HandleCharacterDelete`,
  `0x006B1A10`), and login-failed
  (`ClientConnection__HandleCharacterLoginFailed`, `0x006B2070`) consume result
  byte only. Rename (`CGlueMgr__OnCharRenameResult`, `0x004DA090`) has a success
  (`result == 0`) tail of `u64 GUID + CString`; failure has no tail.
  Customize (`CGlueMgr__OnCharCustomizeResult`, `0x004D9190`) adds
  `u64 GUID + CString + gender:u8 + skin:u8 + face:u8 + hair_style:u8 +
  hair_color:u8 + facial_hair:u8` on success. Faction/race response
  (`CGlueMgr__OnCharFactionChangeResult`, `0x004D92D0`) adds
  `u64 GUID + CString + gender:u8 + skin:u8 + face:u8 + hair_style:u8 +
  hair_color:u8 + facial_hair:u8 + race:u8` on success. Failure branches
  have no character tail. AzerothCore `SendCharRename` (`CharacterHandler.cpp:2634`),
  `SendCharCustomize` (`:2665`), and `SendCharFactionChange` (`:2646`) agree;
  raw result values remain codec data, not an application eligibility rule.
- Declined-name arrays are not a SPEC-015 message. Native
  `CGlueMgr__OnCharDeclineResult` (`0x004DA190`) reads a `u32` result and only
  on success a `u64` GUID; request-side name forms belong to SPEC-043. Barber
  result `0x0428` is one `u32` (`CharacterHandler.cpp:1562–1590`); native
  registration at `0x0052FE71` binds it to reader `0x0052E5B0`, which reads one
  `u32`. Native registration at `0x0052FE60` binds enable-barber `0x0427` to
  `0x0052F9B0`, which consumes no packet body.

Before implementation, complete the per-message two-source review of matching
source declarations/codecs/helpers/tests and AzerothCore readers/writers; freeze
independent expected-byte fixtures. Do not declare coverage from round trips or
opaque forwarding. Run all project quality gates, update coverage/fixture
statuses, then move only this completed active spec to `implemented/`.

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
