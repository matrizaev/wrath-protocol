# SPEC-028: Combat control and duels

Status: unimplemented.

**Planning/evidence status:** source-backed candidate contracts and explicit
blocking research obligations; not a claim of completed compatibility.

Prerequisites: [SPEC-027](implemented/SPEC-027-gameobject-interactions.md).
Numeric implementation order still applies.

## Goal

Cover attack start/stop/results, combat toggles and duel request/response/countdown/winner packets.

## Scope

Own the following 24 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x013C` | `SMSG_AI_REACTION` | S→C | gt-layout |
| `0x0141` | `CMSG_ATTACKSWING` | C→S | gt-layout |
| `0x0142` | `CMSG_ATTACKSTOP` | C→S | gt-layout |
| `0x0143` | `SMSG_ATTACKSTART` | S→C | gt-layout |
| `0x0144` | `SMSG_ATTACKSTOP` | S→C | gt-layout |
| `0x0145` | `SMSG_ATTACKSWING_NOTINRANGE` | S→C | gt-layout |
| `0x0146` | `SMSG_ATTACKSWING_BADFACING` | S→C | gt-layout |
| `0x0148` | `SMSG_ATTACKSWING_DEADTARGET` | S→C | gt-layout |
| `0x0149` | `SMSG_ATTACKSWING_CANT_ATTACK` | S→C | gt-layout |
| `0x014A` | `SMSG_ATTACKERSTATEUPDATE` | S→C | gt-layout |
| `0x014E` | `SMSG_CANCEL_COMBAT` | S→C | gt-layout |
| `0x0167` | `SMSG_DUEL_REQUESTED` | S→C | gt-layout |
| `0x0168` | `SMSG_DUEL_OUTOFBOUNDS` | S→C | gt-layout |
| `0x0169` | `SMSG_DUEL_INBOUNDS` | S→C | gt-layout |
| `0x016A` | `SMSG_DUEL_COMPLETE` | S→C | gt-layout |
| `0x016B` | `SMSG_DUEL_WINNER` | S→C | gt-layout |
| `0x016C` | `CMSG_DUEL_ACCEPTED` | C→S | gt-layout |
| `0x016D` | `CMSG_DUEL_CANCELLED` | C→S | gt-layout |
| `0x01FC` | `SMSG_ENVIRONMENTAL_DAMAGE_LOG` | S→C | gt-layout |
| `0x0254` | `SMSG_ZONE_UNDER_ATTACK` | S→C | gt-layout |
| `0x0260` | `SMSG_PROCRESIST` | S→C | gt-layout |
| `0x0298` | `SMSG_RESET_RANGED_COMBAT_TIMER` | S→C | catalog-only |
| `0x02B7` | `SMSG_DUEL_COUNTDOWN` | S→C | gt-layout |
| `0x02BD` | `SMSG_DURABILITY_DAMAGE_DEATH` | S→C | gt-layout |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Attack requests, attacker/victim pair notifications and attack-state updates distinguish full/packed GUIDs and hit-info-selected damage/subdamage/absorb/resist/rage fields.
- Hit/status masks are independent flags; preserve combinations and validate their conditional data structurally. Do not decide whether an attack can land or apply damage.
- Duel messages have their own full GUID, countdown, winner-name and completion forms. Codec success does not establish duel consent, hostility or valid timing.
- Spell/threat log messages are assigned to SPEC-032. Any historic attack-result/status form with no layout remains an evidence obligation here.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Freeze full attacker-state fixtures with multiple subdamage entries and independent absorb/resist/rage branches; include zero-valued but present fields.
- Use distinct attacker/victim high GUID values and each empty/error response form.
- Test duel names/terminators and complete/cancel branches, with no combat engine or player state in tests.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `src/server/game/Handlers/CombatHandler.cpp`
- `src/server/game/Handlers/DuelHandler.cpp`
- `src/server/game/Server/Packets/CombatPackets.cpp`

Blocking rows (1):

- `0x0298` `SMSG_RESET_RANGED_COMBAT_TIMER` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.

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

### `SMSG_AI_REACTION` (S→C declaration)

Definition: `wow_message_parser/wowm/world/combat/smsg_ai_reaction.wowm:16–21`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
reaction: AiReaction<u32; numeric catalog>
```

### `CMSG_ATTACKSWING` (C→S declaration)

Definition: `wow_message_parser/wowm/world/combat/cmsg_attackswing.wowm:5–9`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 1; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
```

### `CMSG_ATTACKSTOP` (C→S declaration)

Definition: `wow_message_parser/wowm/world/combat/cmsg_attackstop.wowm:3–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `SMSG_ATTACKSTART` (S→C declaration)

Definition: `wow_message_parser/wowm/world/combat/smsg_attackstart.wowm:1–6`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 1; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
attacker: Guid<u64>
victim: Guid<u64>
```

### `SMSG_ATTACKSTOP` (S→C declaration)

Definition: `wow_message_parser/wowm/world/combat/smsg_attackstop.wowm:10–17`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 1; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
player: PackedGuid
enemy: PackedGuid
unknown1: u32
```

### `SMSG_ATTACKSWING_NOTINRANGE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/combat/smsg_attackswing_notinrange.wowm:3–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `SMSG_ATTACKSWING_BADFACING` (S→C declaration)

Definition: `wow_message_parser/wowm/world/combat/smsg_attackswing_badfacing.wowm:3–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `SMSG_ATTACKSWING_DEADTARGET` (S→C declaration)

Definition: `wow_message_parser/wowm/world/combat/smsg_attackswing_deadtarget.wowm:3–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `SMSG_ATTACKSWING_CANT_ATTACK` (S→C declaration)

Definition: `wow_message_parser/wowm/world/combat/smsg_attackswing_cant_attack.wowm:3–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `SMSG_ATTACKERSTATEUPDATE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/combat/smsg_attackerstateupdate_3_3_5.wowm:64–104`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_attackerstateupdate.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
hit_info: HitInfo<u32; mask>
attacker: PackedGuid
target: PackedGuid
total_damage: u32
overkill: u32
amount_of_damages: u8; count/length for damage_infos
damage_infos: DamageInfo[amount_of_damages]
if mask predicate(hit_info; ALL_ABSORB):
    absorb: u32
if mask predicate(hit_info; ALL_RESIST):
    resist: u32
victim_state: VictimState<u8; mask>
unknown1: u32
unknown2: u32
if mask predicate(hit_info; BLOCK):
    blocked_amount: u32
if mask predicate(hit_info; UNK19):
    unknown3: u32
if mask predicate(hit_info; UNK1):
    unknown4: u32
    unknown5: f32 bits
    unknown6: f32 bits
    unknown7: f32 bits
    unknown8: f32 bits
    unknown9: f32 bits
    unknown10: f32 bits
    unknown11: f32 bits
    unknown12: f32 bits
    unknown13: f32 bits
    unknown14: f32 bits
    unknown15: u32
```

### `SMSG_CANCEL_COMBAT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/combat/smsg_cancel_combat.wowm:3–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `SMSG_DUEL_REQUESTED` (S→C declaration)

Definition: `wow_message_parser/wowm/world/duel/smsg_duel_requested.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
initiator: Guid<u64>
target: Guid<u64>
```

### `SMSG_DUEL_OUTOFBOUNDS` (S→C declaration)

Definition: `wow_message_parser/wowm/world/duel/smsg_duel_outofbounds.wowm:3–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `SMSG_DUEL_INBOUNDS` (S→C declaration)

Definition: `wow_message_parser/wowm/world/duel/smsg_duel_inbounds.wowm:3–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `SMSG_DUEL_COMPLETE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/duel/smsg_duel_complete.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
ended_without_interruption: Bool<u8>
```

### `SMSG_DUEL_WINNER` (S→C declaration)

Definition: `wow_message_parser/wowm/world/duel/smsg_duel_winner.wowm:8–14`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
reason: DuelWinnerReason<u8; numeric catalog>
opponent_name: CString<NUL>
initiator_name: CString<NUL>
```

### `CMSG_DUEL_ACCEPTED` (C→S declaration)

Definition: `wow_message_parser/wowm/world/duel/cmsg_duel_accepted.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
```

### `CMSG_DUEL_CANCELLED` (C→S declaration)

Definition: `wow_message_parser/wowm/world/duel/cmsg_duel_cancelled.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
```

### `SMSG_ENVIRONMENTAL_DAMAGE_LOG` (S→C declaration)

Definition: `wow_message_parser/wowm/world/combat/smsg_environmentaldamagelog.wowm:12–20`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
damage_type: EnvironmentalDamageType<u8; numeric catalog>
damage: u32
absorb: u32
resist: u32
```

### `SMSG_ZONE_UNDER_ATTACK` (S→C declaration)

Definition: `wow_message_parser/wowm/world/combat/smsg_zone_under_attack.wowm:13–17`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_zone_under_attack.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
zone_id: Area<u32; numeric catalog>
```

### `SMSG_PROCRESIST` (S→C declaration)

Definition: `wow_message_parser/wowm/world/combat/smsg_procresist.wowm:9–16`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
caster: Guid<u64>
target: Guid<u64>
id: Spell
log_format: LogFormat<u8; numeric catalog>
```

### `SMSG_DUEL_COUNTDOWN` (S→C declaration)

Definition: `wow_message_parser/wowm/world/duel/smsg_duel_countdown.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
time: Seconds
```

### `SMSG_DURABILITY_DAMAGE_DEATH` (S→C declaration)

Definition: `wow_message_parser/wowm/world/combat/smsg_durability_damage_death.wowm:4–6`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```
