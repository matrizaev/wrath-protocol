# SPEC-009: Wire primitives and bounded codec errors

Status: unimplemented.

**Planning/evidence status:** source-backed candidate contracts and explicit
blocking research obligations; not a claim of completed compatibility.

Prerequisites: [SPEC-008](SPEC-008-srp-and-integrity-boundary.md). Numeric implementation order still applies.

## Goal

Extend reusable fixed-build wire representations without leaking application
policy into payload codecs. Shared resource/error infrastructure is bootstrapped
in SPEC-001; basic private byte helpers land with their first earlier codec use.
Reuse and extend `codec`, never replace it or create a feature-local equivalent.
This spec remains unimplemented: GUID/string/vector/nonstandard-width and other
native primitive behavior still needs its own reviewed evidence and fixtures.

## Scope

This is a shared wire/crypto/catalog/integration feature; packet ownership
remains with the message features in [COVERAGE.md](COVERAGE.md).

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Extend the shared private `codec::reader`/`codec::writer` for little-endian integers including signed/nonstandard-width values, big-endian frame lengths, IEEE-754 f32 words, fixed bytes, full u64 GUIDs, and packed GUIDs. Do not introduce a second cursor, generic parser framework, error ledger, or resource policy.
- Use `codec::{Budget, Limits, CodecError, Resource}` and the binding [architecture](../docs/architecture.md). Forward one budget through nested operations and document each primitive's cost/failure effects.
- Packed GUID: one presence-mask byte followed by selected GUID octets from least to most significant. Zero is mask 00; bit 7 selects the high octet. Accept or explicitly document noncanonical present-zero octets; canonical encoding may use a shorter mask.
- Distinguish raw NUL-terminated strings, u8-length-prefixed strings, and sized-NUL string forms. Document whether each size includes its terminator. Raw string storage does not globally require UTF-8.
- Named GUIDs, packed calendar time, vectors, 32-bit numeric spell/item/money fields, counted/remainder arrays, sentinel arrays, and specialized masks need explicit wire types. WIRE-TYPES.md inventories their reference declarations, not application invariants.
- Use thiserror 2.x when typed codec errors are introduced. Use bitflags 2.x only where true masks are implemented. No logging or serde-driven parsing.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Independent packed-GUID fixtures: 00 for zero; 81 08 01 for 0x0100000000000008. A high-only GUID is 80 01, not 01 01.
- Independent u32/f32-bit fixtures prove byte order, signed zero, NaN payload preservation, and checked signed/nonstandard-width boundaries.
- Exercise missing NUL, explicit-length overflow, invalid UTF-8 only where required, count arithmetic overflow, and no-progress remainder structures. Test observable public types/errors, not private cursor methods.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `wow_world_messages/src/util/functions/shared.rs`
- `wow_world_messages/src/util/functions/wrath.rs`
- `src/server/shared/Packets/ByteBuffer.h`

Before implementation, inspect matching source declarations, Rust codecs/manual
helpers and tests plus AzerothCore readers/writers; freeze reviewed field
tables and independent expected bytes. Resolve every blocker and native-build
discrepancy. Do not declare coverage from round trips or opaque forwarding.
Run all project quality gates, update coverage/fixture statuses, then move only
this completed active spec to `implemented/`.
