# SPEC-029: Death and resurrection messages

Status: unimplemented.

**Planning/evidence status:** source-backed candidate contracts and explicit
blocking research obligations; not a claim of completed compatibility.

Prerequisites: [SPEC-028](implemented/SPEC-028-combat-control-and-duels.md). Numeric implementation order still applies.

## Goal

Cover corpse reclaim, spirit-healer, resurrection offer/response and death-location packets.

## Scope

Own the following 13 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x015B` | `SMSG_RESURRECT_REQUEST` | S→C | gt-layout; native reader confirms name-sized region plus two trailing octets; optional u32 tail unresolved |
| `0x015C` | `CMSG_RESURRECT_RESPONSE` | C→S | gt-layout |
| `0x01D2` | `CMSG_RECLAIM_CORPSE` | C→S | gt-layout |
| `0x01E5` | `CMSG_GHOST` | C→S | catalog-only |
| `0x021C` | `CMSG_SPIRIT_HEALER_ACTIVATE` | C→S | gt-layout |
| `0x0222` | `SMSG_SPIRIT_HEALER_CONFIRM` | S→C | gt-layout |
| `0x0252` | `SMSG_RESURRECT_FAILED` | S→C | gt-layout |
| `0x0269` | `SMSG_CORPSE_RECLAIM_DELAY` | S→C | gt-layout |
| `0x02B3` | `CMSG_SELF_RES` | C→S | gt-layout |
| `0x0378` | `SMSG_DEATH_RELEASE_LOC` | S→C | gt-layout |
| `0x037A` | `SMSG_FORCED_DEATH_UPDATE` | S→C | gt-layout |
| `0x0494` | `SMSG_PRE_RESURRECT` | S→C | gt-layout |
| `0x049C` | `CMSG_HEARTH_AND_RESURRECT` | C→S | gt-layout |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Distinguish corpse/player/healer GUID forms, resurrection status fields, names and location/delay payloads. Success/failure notifications may be empty but require their own evidenced lengths.
- Reclaim-delay and location words preserve units and signedness specified by the protocol. Corpse query templates remain in SPEC-017; battleground healer queue/time forms are assigned to SPEC-051.
- No dead/alive state machine, reclaim radius, cooldown eligibility, health restoration rules or corpse persistence. A valid wire response is not resurrection authorization.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Freeze offer/accept/refuse/failure fixtures with different GUIDs and nonzero reclaim delays; verify all conditional name/string fields.
- Test opcode-only requests, unexpected tails, high GUID octets and truncation at each scalar boundary.
- Check map/location byte order independently from a local coordinate round trip.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Native evidence recorded; additional reference locations to inspect:

- Native client binary `/tmp/wrath-protocol-research/native-fetch/archive-wow-0.exe`, SHA-256 `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`; Binana `3.3.5a-windows-386`, `player/func.sym::OnResurrectRequest` at `0x006DBD00`. Disassembly calls the GUID reader, u32 reader, sized in-situ byte reader, and two u8 readers in sequence. This resolves minimum consumed shape only; semantics, trailing-byte policy and the extra AC tail remain open.

- `src/server/game/Handlers/MiscHandler.cpp`
- `src/server/game/Entities/Player/Player.cpp`

Blocking rows (1):

- `0x01E5` `CMSG_GHOST` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.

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

### `SMSG_RESURRECT_REQUEST` (S→C declaration)

Definition: `wow_message_parser/wowm/world/resurrect/smsg_resurrect_request.wowm:1–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
name: SizedCString<review prefix/terminator>
player: Bool<u8>
```

Native build-12340 client `OnResurrectRequest` at `0x006DBD00` reads a GUID,
`u32` name-region size, that many bytes, then two `u8` values. This supports a
15-byte minimum normal body for the independent empty-name fixture: GUID 8,
size 4, one name byte, and two trailing octets. It conflicts with the gtker
one-boolean tail as a complete fixed layout and supports AzerothCore's normal
15-byte output shape. Native code observed here does not establish trailing
field semantics, rejection of extra bytes, or AzerothCore's conditional 4-byte
`NO_RES_TIMER` tail; that branch remains unresolved and must not be inferred as
an arbitrary optional extension.

### `CMSG_RESURRECT_RESPONSE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/resurrect/cmsg_resurrect_response.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
status: u8
```

### `CMSG_RECLAIM_CORPSE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/resurrect/cmsg_reclaim_corpse.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
```

### `CMSG_SPIRIT_HEALER_ACTIVATE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/resurrect/cmsg_spirit_healer_activate.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
```

### `SMSG_SPIRIT_HEALER_CONFIRM` (S→C declaration)

Definition: `wow_message_parser/wowm/world/resurrect/smsg_spirit_healer_confirm.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
```

### `SMSG_RESURRECT_FAILED` (S→C declaration)

Definition: `wow_message_parser/wowm/world/resurrect/smsg_resurrect_failed.wowm:1–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
unknown: u32
```

### `SMSG_CORPSE_RECLAIM_DELAY` (S→C declaration)

Definition: `wow_message_parser/wowm/world/resurrect/smsg_corpse_reclaim_delay.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
delay: Seconds
```

### `CMSG_SELF_RES` (C→S declaration)

Definition: `wow_message_parser/wowm/world/resurrect/cmsg_self_res.wowm:3–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `SMSG_DEATH_RELEASE_LOC` (S→C declaration)

Definition: `wow_message_parser/wowm/world/resurrect/smsg_death_release_loc.wowm:1–6`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_death_release_loc.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
map: Map<u32; numeric catalog>
position: Vector3d
```

### `SMSG_FORCED_DEATH_UPDATE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/resurrect/smsg_forced_death_update.wowm:2–4`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `SMSG_PRE_RESURRECT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/resurrect/smsg_pre_resurrect.wowm:1–5`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_pre_resurrect.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
player: PackedGuid
```

### `CMSG_HEARTH_AND_RESURRECT` (C→S declaration)

Definition: `wow_message_parser/wowm/world/resurrect/cmsg_hearth_and_resurrect.wowm:1–3`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_hearth_and_resurrect.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```
