# SPEC-062: Console and developer catalog families

Status: implemented.

**Planning/evidence status:** two native-evidenced S→C codecs are implemented;
All 17 codec-free assigned rows have bounded `ReviewedCatalogOnly`
dispositions from SPEC-068; `0x0002` retains an unadmitted lower-priority
CString candidate. This is not a claim of completed compatibility.

Prerequisites: [SPEC-061](SPEC-061-dance-and-minigame-catalog.md). Numeric implementation order still applies.

## Goal

Resolve database/zone/developer/force-action/world-state console packet layouts retained in the opcode catalog.

## Scope

Own the following 19 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction metadata / evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x0002` | `CMSG_DBLOOKUP` | C→S catalog claim; no native direction admitted | ReviewedCatalogOnly; wowm CString remains unadmitted; no body/empty-layout claim |
| `0x0003` | `SMSG_DBLOOKUP` | S→C catalog claim; ReviewedCatalogOnly | no body admitted; codec-free; no empty-layout claim |
| `0x000A` | `CMSG_ZONE_MAP` | C→S catalog claim; ReviewedCatalogOnly | no body admitted; codec-free; no empty-layout claim |
| `0x000B` | `SMSG_ZONE_MAP` | S→C catalog claim; ReviewedCatalogOnly | no body admitted; codec-free; no empty-layout claim |
| `0x000F` | `CMSG_RECHARGE` | C→S catalog claim; ReviewedCatalogOnly | no body admitted; codec-free; no empty-layout claim |
| `0x0011` | `CMSG_CREATEMONSTER` | C→S catalog claim; ReviewedCatalogOnly | no body admitted; codec-free; no empty-layout claim |
| `0x0012` | `CMSG_DESTROYMONSTER` | C→S catalog claim; ReviewedCatalogOnly | no body admitted; codec-free; no empty-layout claim |
| `0x0016` | `CMSG_MAKEMONSTERATTACKGUID` | C→S catalog claim; ReviewedCatalogOnly | no body admitted; codec-free; no empty-layout claim |
| `0x0018` | `CMSG_FORCEACTION` | C→S catalog claim; ReviewedCatalogOnly | no body admitted; codec-free; no empty-layout claim |
| `0x0019` | `CMSG_FORCEACTIONONOTHER` | C→S catalog claim; ReviewedCatalogOnly | no body admitted; codec-free; no empty-layout claim |
| `0x001A` | `CMSG_FORCEACTIONSHOW` | C→S catalog claim; ReviewedCatalogOnly | no body admitted; codec-free; no empty-layout claim |
| `0x001B` | `SMSG_FORCEACTIONSHOW` | S→C | catalog-only |
| `0x0020` | `CMSG_UNDRESSPLAYER` | C→S catalog claim; ReviewedCatalogOnly | no body admitted; codec-free; no empty-layout claim |
| `0x0021` | `CMSG_BEASTMASTER` | C→S catalog claim; ReviewedCatalogOnly | no body admitted; codec-free; no empty-layout claim |
| `0x0022` | `CMSG_GODMODE` | C→S catalog claim; ReviewedCatalogOnly | no body admitted; codec-free; no empty-layout claim |
| `0x0023` | `SMSG_GODMODE` | S→C | catalog-only |
| `0x0027` | `CMSG_SET_WORLDSTATE` | C→S catalog claim; ReviewedCatalogOnly | no body admitted; codec-free; no empty-layout claim |
| `0x002D` | `CMSG_SEND_EVENT` | C→S catalog claim; ReviewedCatalogOnly | no body admitted; codec-free; no empty-layout claim |
| `0x0031` | `CMSG_ADVANCE_SPAWN_TIME` | C→S catalog claim; ReviewedCatalogOnly | no body admitted; codec-free; no empty-layout claim |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Cover every assigned diagnostic console opcode with its actual build-12340 direction, operand widths, GUID/name/string fields, result variants and any counted data. Old pre-release declarations are not native proof.
- A gtker definition exists for some names while AzerothCore merely registers a null handler for many. Review both and native-client console command/capture evidence before freezing a layout.
- No command execution, spawning, money/state mutation, privilege checks or server diagnostics. Permission-denied application behavior cannot turn a defined packet into an invalid wire representation.
- Unresolved entries remain blocking; no catch-all empty-packet enum is permitted for this family.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Independent fixtures for each admitted console request/reply pair, using asymmetric operands and high GUID octets.
- Record actual build provenance for any historical test reused as evidence and add malformed/truncated argument cases.
- Every assigned slot needs an evidenced typed codec or reviewed non-native classification before marking the feature implemented.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `src/server/game/Server/Protocol/Opcodes.h`
- `src/server/game/Server/Protocol/Opcodes.cpp`

Original pre-implementation blocker inventory (18 rows; current dispositions are recorded above):

- `0x0003` `SMSG_DBLOOKUP` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x000A` `CMSG_ZONE_MAP` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x000B` `SMSG_ZONE_MAP` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x000F` `CMSG_RECHARGE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0011` `CMSG_CREATEMONSTER` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0012` `CMSG_DESTROYMONSTER` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0016` `CMSG_MAKEMONSTERATTACKGUID` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0018` `CMSG_FORCEACTION` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0019` `CMSG_FORCEACTIONONOTHER` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x001A` `CMSG_FORCEACTIONSHOW` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x001B` `SMSG_FORCEACTIONSHOW` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0020` `CMSG_UNDRESSPLAYER` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0021` `CMSG_BEASTMASTER` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0022` `CMSG_GODMODE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0023` `SMSG_GODMODE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0027` `CMSG_SET_WORLDSTATE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x002D` `CMSG_SEND_EVENT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0031` `CMSG_ADVANCE_SPAWN_TIME` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.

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

### `CMSG_DBLOOKUP` (C→S declaration)

Definition: `wow_message_parser/wowm/world/debug/cmsg_dblookup.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
query: CString<NUL>
```
