# SPEC-025: Update-field catalog and masks

Status: unimplemented.

**Planning/evidence status:** source-backed candidate contracts and explicit
blocking research obligations; not a claim of completed compatibility.

Prerequisites: [SPEC-024](implemented/SPEC-024-vehicle-messages.md). Numeric implementation order still applies.

## Goal

Own the full build-12340 object update-field indices and lossless sparse mask representation.

## Scope

This is a shared wire/crypto/catalog/integration feature; packet ownership
remains with the message features in [COVERAGE.md](COVERAGE.md).

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Inventory Object, Item, Container, Unit, Player, GameObject, DynamicObject and Corpse fields, including inherited indices, array spans, GUID pairs and packed subword fields. WIRE-TYPES.md records the reference field groups; validate against UpdateFields.h before assigning trusted indices.
- A values mask carries a u8 count of little-endian u32 mask words, followed by one u32 value for each set bit in ascending field-index order. Counts and popcount must agree with available bytes.
- Preserve raw value words and unknown representable field indices. Named field views are helpers, not permission to discard unknown fields or impose gameplay stats/DBC bounds.
- Setter overwrite is last-write-wins; zero retains presence, remove clears it. Encode mask count from highest present index. Preserve arbitrary raw field words and partial multiword presence; whole-field getters distinguish absent, complete and `PartialField`. Do not copy reference GUID getter's unwrap or mandatory field2/type dispatch; see [ORACLE-025](KNOWN-ORACLE-BUGS.md#oracle-025-values-type-requirement-and-partial-guid-panic).

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Independent mask example: 01 81 00 00 00 44 33 22 11 88 77 66 55 represents field indices 0 and 7 with values 0x11223344/0x55667788.
- Test mask-word boundaries 31/32/63/64, all object-kind inheritance endpoints, full GUID two-word order, sparse unknown indices and explicitly present zero words.
- Reject truncated word arrays/value lists and unencodable word counts; exact-byte checks must not use an oracle setter to build expectations.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Reviewed raw core: [12 independent literals and source/helper comparison](../tests/fixtures/spec_025/README.md), including count/order/length, explicit zero, padding, partial GUID and max index8159. This does not complete the named catalog's 324 groups. Prefix/error/canonicalization tests remain unimplemented.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `wow_world_messages/src/helper/wrath/update_mask/indices.rs`
- `wow_world_messages/src/helper/wrath/update_mask/impls.rs`
- `src/server/game/Entities/Object/Updates/UpdateFields.h`
- `src/server/game/Entities/Object/Updates/UpdateMask.h`

Before implementation, inspect matching source declarations, Rust codecs/manual
helpers and tests plus AzerothCore readers/writers; freeze reviewed field
tables and independent expected bytes. Resolve every blocker and native-build
discrepancy. Do not declare coverage from round trips or opaque forwarding.
Run all project quality gates, update coverage/fixture statuses, then move only
this completed active spec to `implemented/`.
