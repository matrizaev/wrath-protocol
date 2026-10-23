# SPEC-032: Combat, spell and threat logs

Status: implemented and archived; 21 body codecs and three reviewed catalog-only dispositions. `0x0250` has a SPEC-070 source finding; verify native direction/body-layout evidence under the current rule. Local `make check` passed at archive.

**Planning/evidence status:** All 24 rows have supported wire contracts or reviewed catalog-only dispositions. `0x0514` and `0x027C` are explicitly native-only receive-side contracts; source writer gaps remain recorded and do not claim server production. See [row-by-row evidence dossier](../../docs/evidence/spec-032-review.md).

Prerequisites: [SPEC-031](SPEC-031-aura-cooldown-and-spell-state.md). Numeric implementation order is complete; next is SPEC-033.

## Goal

Cover damage/heal/energize/miss/execute/dispel/steal/kill and threat record layouts.

## Scope

Own the following 24 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x0150` | `SMSG_SPELLHEALLOG` | S→C | gt-layout |
| `0x0151` | `SMSG_SPELLENERGIZELOG` | S→C | gt-layout |
| `0x01D6` | `SMSG_RESISTLOG` | S→C | reviewed catalog-only; wow_messages definition is Vanilla-only and TODO layout |
| `0x01D7` | `SMSG_ENCHANTMENTLOG` | S→C | gt-layout |
| `0x01F5` | `SMSG_PARTYKILLLOG` | S→C | gt-layout |
| `0x024B` | `SMSG_SPELLLOGMISS` | S→C | gt-layout |
| `0x024C` | `SMSG_SPELLLOGEXECUTE` | S→C | native effect union; signed counts; effects 8/62 share power-drain layout; 24/59/157 carry u32; 101 carries feed-pet u32 |
| `0x024E` | `SMSG_PERIODICAURALOG` | S→C | native nested dispatch; signed aura count and aura-selected layouts |
| `0x024F` | `SMSG_SPELLDAMAGESHIELD` | S→C | gt-layout |
| `0x0250` | `SMSG_SPELLNONMELEEDAMAGELOG` | S→C | native body reviewed; conditional extension tail |
| `0x0261` | `SMSG_COMBAT_EVENT_FAILED` | S→C | native-only fixed read sequence; raw final u32 |
| `0x0262` | `SMSG_DISPEL_FAILED` | S→C | gt-layout |
| `0x0263` | `SMSG_SPELLORDAMAGE_IMMUNE` | S→C | gt-layout |
| `0x027B` | `SMSG_SPELLDISPELLOG` | S→C | gt-layout |
| `0x027C` | `SMSG_DAMAGE_CALC_LOG` | S→C | native-only signed-count diagnostics; 30-byte `GetString` buffer including NUL, maximum 29 text bytes |
| `0x032F` | `SMSG_SPELLINSTAKILLLOG` | S→C | gt-layout |
| `0x0333` | `SMSG_SPELLSTEALLOG` | S→C | gt-layout |
| `0x03AA` | `SMSG_SPELL_CHANCE_PROC_LOG` | S→C | reviewed catalog-only; no native receiver or matching source body |
| `0x0404` | `SMSG_SPELL_CHANCE_RESIST_PUSHBACK` | S→C | reviewed catalog-only; no native receiver or matching source body |
| `0x0482` | `SMSG_HIGHEST_THREAT_UPDATE` | S→C | gt-layout |
| `0x0483` | `SMSG_THREAT_UPDATE` | S→C | gt-layout |
| `0x0484` | `SMSG_THREAT_REMOVE` | S→C | gt-layout |
| `0x0485` | `SMSG_THREAT_CLEAR` | S→C | gt-layout |
| `0x0514` | `SMSG_SEND_ALL_COMBAT_LOG` | S→C | native-only signed-count batch; raw words, full-width inner opcode, table-selected shared-cursor payloads |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](../CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Log subrecords are selected by exact effect/result/hit flags and include count-controlled target records, GUIDs, amounts, schools, absorb/resist/block and optional debug data. For `0x024C`, native dispatch selects per-target layouts: effects 8/62 share power-drain fields; effects 24/59/157 carry one u32; effect 101 carries one feed-pet item u32; other admitted selectors retain their exact GUID or GUID-plus-word payloads. Signed and unsigned amounts are field-specific.
- Threat update/highest-threat/remove/clear forms distinguish full lists and individual targets. Preserve threat values and raw spell IDs without applying combat ordering or aggro rules.
- Keep periodic aura logs and execution-effect unions fully typed. Safely bounded opaque forwarding does not count as support for a known effect layout.
- Preserve native signed loop-count words for `0x024C`, `0x024E`, `0x027C`, and `0x0514`; nonpositive values select no records where direct control flow proves that behavior. Do not cast these raw counts to unsigned sizes before applying native loop semantics.
- `0x0514` preserves both raw u32 size-like words without assigning units or deriving byte bounds. Its wrapper dispatches only the reviewed table entries; default selectors consume no payload. Expose consumed length and separate complete-body trailing-byte rejection from native handler EOF behavior.
- Catalog-only combat/debug notifications need positive receiver and body evidence before codec implementation; a default empty body is not inferred.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](../CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Construct fixtures for every admitted effect union and relevant flag combination, with multiple targets and unequal damage/absorb/resist values.
- Test full and incremental threat messages with high GUID bytes; assert record counts and wrong/truncated effect cases.
- Freeze named regressions for zero-count versus absent arrays, signed amounts and multi-school subdamage records.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](../COVERAGE.md); registration status is not a wire-validity rule.

Reviewed source locations are indexed row-by-row in the [evidence dossier](../../docs/evidence/spec-032-review.md); this candidate list is not exhaustive:

- `src/server/game/Spells/Spell.cpp`
- `src/server/game/Entities/Unit/Unit.cpp`
- `src/server/game/Server/Packets/CombatLogPackets.cpp`

Reviewed catalog-only dispositions: `0x01D6` is Vanilla-only with an explicit TODO layout; `0x03AA` and `0x0404` have catalog entries but no build-12340 direct receiver, 0x0514 inner-dispatch route, matching wow_messages body, or AzerothCore sender. See [review dossier](../../docs/evidence/spec-032-review.md).

No unresolved material layout or direction ambiguity remains in the owned rows. Two accepted native-only contracts lack pinned server writer/body sources:

- `0x027C` — native registered reader establishes the receive-side field sequence and NUL-inclusive 30-byte `GetString` capacity. Maximum text is 29 bytes; missing NUL makes subsequent fields unreachable, and the codec rejects that input. No server-production claim is made.
- `0x0514` — native registered wrapper establishes signed count, raw fields, exact table dispatch, parser-driven cursor consumption, and return-after-loop behavior. The wrapping difference is not a nested byte bound. No server-production or network EOF claim is made.

`0x0250` has a native receiver trace for direction and conditional body layout; this does not establish captures or EOF policy. Catalog-only rows `0x01D6`, `0x03AA`, and `0x0404` have no inferred bodies. Fixture and row findings are indexed in the [evidence dossier](../../docs/evidence/spec-032-review.md) and [fixture dossier](../../tests/fixtures/spec_032/README.md). Implementation and row review are complete. `make check` passes locally, including nightly formatting, all-target/all-feature Clippy, all-feature tests/doctests, architecture tests, and warning-denied rustdoc. Synthetic fixtures are not captures; decoder fuzz infrastructure, hosted CI, server production for native-only receive contracts, and native network EOF policy remain unestablished.

## Historical source-layout candidate appendix

The layouts below are the initial source-candidate inventory, retained for
traceability. They are not current contract where native or reviewed source
findings differ; the dossier and row-level decisions above control. References
to locating codecs or reviewing predicates record initial research tasks and
are superseded by the current implementation/evidence status. Scalars are
little-endian unless framing/field evidence says otherwise. `mask predicate`
retains source selector names; any/all-bit semantics and branch precedence
require row-specific review. Optional tails and self-size coverage require
field-specific review. Specialized types and nested records are indexed in
[WIRE-TYPES.md](../WIRE-TYPES.md). Source constants/ranges are observations, not
automatically valid input restrictions.

### `SMSG_SPELLHEALLOG` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_spellheallog.wowm:23–35`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_spellheallog.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
victim: PackedGuid
caster: PackedGuid
id: Spell
damage: u32
overheal: u32
absorb: u32
critical: Bool<u8>
unknown: u8
```

### `SMSG_SPELLENERGIZELOG` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_spellenergizelog.wowm:11–19`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_spellenergizelog.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
victim: PackedGuid
caster: PackedGuid
spell: Spell
power: Power<u32; numeric catalog>
damage: u32
```

### `SMSG_ENCHANTMENTLOG` (S→C declaration)

Definition: `wow_message_parser/wowm/world/item/smsg_enchantmentlog.wowm:15–25`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_enchantmentlog.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
target: PackedGuid
caster: PackedGuid
item: Item
spell: Spell
show_affiliation: Bool<u8>
```

### `SMSG_PARTYKILLLOG` (S→C declaration)

Definition: `wow_message_parser/wowm/world/social/smsg_partykilllog.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
player_with_killing_blow: Guid<u64>
victim: Guid<u64>
```

### `SMSG_SPELLLOGMISS` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_spelllogmiss.wowm:8–17`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
id: Spell
caster: Guid<u64>
unknown1: u8
amount_of_targets: u32; count/length for targets
targets: SpellLogMiss[amount_of_targets]
```

### `SMSG_SPELLLOGEXECUTE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_spelllogexecute.wowm:1–8`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_spelllogexecute.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
caster: PackedGuid
spell: Spell
amount_of_effects: u32; count/length for logs
logs: SpellLog[amount_of_effects]
```

### `SMSG_PERIODICAURALOG` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_periodicauralog.wowm:1–9`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_periodicauralog.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
target: PackedGuid
caster: PackedGuid
spell: Spell
amount_of_auras: u32; count/length for auras
auras: AuraLog[amount_of_auras]
```

### `SMSG_SPELLDAMAGESHIELD` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_spelldamageshield.wowm:20–29`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_spelldamageshield.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
victim: Guid<u64>
caster: Guid<u64>
spell: Spell
damage: u32
overkill: u32
school: SpellSchool<u32; numeric catalog>
```

### `SMSG_SPELLNONMELEEDAMAGELOG` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_spellnonmeleedamagelog.wowm:21–40`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_spellnonmeleedamagelog.rs`.

Independent synthetic fixtures `S032-0250-SC-NONMELEE-*` cover base, extension
zero/nonzero, unknown HitInfo bits, and every known debug-group combination; see
[`tests/fixtures/spec_032/README.md`](../../tests/fixtures/spec_032/README.md).

```text
target: PackedGuid
attacker: PackedGuid
spell: Spell
damage: u32
overkill: u32
school: SpellSchool<u8; numeric catalog>
absorbed_damage: u32
resisted: u32
periodic_log: Bool<u8>
unused: u8
blocked: u32
hit_info: HitInfo<u32; mask>
extend_flag: u8
```

Native `OnSpellNonMeleeDamageLog` (`0x006D3C10..0x006D3C22`) calls shared
parser `0x006D3840..0x006D3C0F`; native consumes optional f32 groups only when
`extend_flag != 0`: 2 floats for HitInfo bit `0x01`, 2 for `0x04`, and 6 for
`0x20`. The pinned wow_messages declaration stops after extension byte.
AzerothCore `Unit::SendSpellNonMeleeDamageLog`, `Unit.cpp:6740–6785`, sets the
extension flag from those bits but leaves float writes commented out. Native
wins; preserve unknown HitInfo bits and raw float words. See
`ORACLE-032-NONMELEE-LOG-EXTENSION` and
[SPEC-070 native review](../../docs/evidence/spec-070-native-review.md). The
provisional codec lives in `src/world/messages/combat_log/non_melee_damage.rs`;
ten independent literal bodies and public tests are indexed in
[`tests/fixtures/spec_032/README.md`](../../tests/fixtures/spec_032/README.md) and
`tests/spec_032.rs`.

### `SMSG_DISPEL_FAILED` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_dispel_failed.wowm:3–9`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
caster: Guid<u64>
target: Guid<u64>
spells: Spell[*payload remainder]
```

### `SMSG_SPELLORDAMAGE_IMMUNE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_spellordamage_immune.wowm:3–10`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
caster: Guid<u64>
target: Guid<u64>
id: Spell
debug_log_format: Bool<u8>
```

### `SMSG_SPELLDISPELLOG` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_spelldispellog.wowm:10–20`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
victim: PackedGuid
caster: PackedGuid
dispell_spell: Spell
unknown: u8
amount_of_spells: u32; count/length for spells
spells: DispelledSpell[amount_of_spells]
```

### `SMSG_SPELLINSTAKILLLOG` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_spellinstakilllog.wowm:8–14`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
caster: Guid<u64>
target: Guid<u64>
spell: Spell
```

### `SMSG_SPELLSTEALLOG` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_spellsteallog.wowm:15–24`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
victim: PackedGuid
caster: PackedGuid
spell: Spell
unknown: u8
amount_of_spell_steals: u32; count/length for spell_steals
spell_steals: SpellSteal[amount_of_spell_steals]
```

### `SMSG_HIGHEST_THREAT_UPDATE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/threat/smsg_highest_threat_update.wowm:8–15`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_highest_threat_update.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
unit: PackedGuid
new_victim: PackedGuid
amount_of_units: u32; count/length for units
units: ThreatUpdateUnit[amount_of_units]
```

### `SMSG_THREAT_UPDATE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/threat/smsg_threat_update.wowm:1–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_threat_update.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
unit: PackedGuid
amount_of_units: u32; count/length for units
units: ThreatUpdateUnit[amount_of_units]
```

### `SMSG_THREAT_REMOVE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/threat/smsg_threat_remove.wowm:1–6`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_threat_remove.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
unit: PackedGuid
victim: PackedGuid
```

### `SMSG_THREAT_CLEAR` (S→C declaration)

Definition: `wow_message_parser/wowm/world/threat/smsg_threat_clear.wowm:1–5`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_threat_clear.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
unit: PackedGuid
```
