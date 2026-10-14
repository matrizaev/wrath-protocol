# SPEC-009: Wire primitives and bounded codec errors

Status: unimplemented.

**Planning/evidence status:** primitive contracts, corrected source helpers and
independent fixtures reviewed. Implementation waits for earlier specs, including
completion of SPEC-001–008. [Evidence](../docs/evidence/wire-primitives-12340.md).

Prerequisites: [SPEC-008](SPEC-008-srp-and-integrity-boundary.md). Numeric implementation order still applies.

## Goal

Extend reusable fixed-build wire representations without leaking application
policy into payload codecs. Basic private byte helpers and their typed errors
land with their first earlier codec use. Reuse and extend `codec`, never replace
it or create a feature-local equivalent.
This spec remains unimplemented. Reviewed concrete primitives and fixtures do
not authorize skipping SPEC-008 or adding speculative parser/helper APIs.

## Scope

This is a shared wire/crypto/catalog/integration feature; packet ownership
remains with the message features in [COVERAGE.md](COVERAGE.md).

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Extend the shared private `codec::reader`/`codec::writer` for little-endian integers including signed/nonstandard-width values, big-endian frame lengths, IEEE-754 f32 words, fixed bytes, full u64 GUIDs, and packed GUIDs. Do not introduce a second cursor or generic parser framework.
- Follow the binding [architecture](../docs/architecture.md). Check lengths/counts against the enclosing input before allocation or iteration, preserve nested byte boundaries, and document each primitive's failure effects.
- Packed GUID: one presence-mask byte followed by selected GUID octets from least to most significant. Zero is mask 00; bit 7 selects the high octet. Accept or explicitly document noncanonical present-zero octets; canonical encoding may use a shorter mask.
- Distinguish raw NUL-terminated strings, u8-length-prefixed strings, and sized-NUL string forms. Document whether each size includes its terminator. Raw string storage does not globally require UTF-8.
- Shared primitives: Guid, F32Bits, WireCString, distinct u32-sized-NUL WireSizedNul, PackedCalendarTime, Vector2/3/4, U48, PackedVector3 and raw PackedRotation. Every u32 calendar word survives; native component widths6/5/3/6/4/5/2 use all-ones as unspecified and preserve bit31. No host date/weekday validation.
- Gtker NamedGuid's nonzero→unprefixed name rule is not a native shared contract; AC and original chat instructions show context-selected u32-sized names. SPEC-044 owns those fields using shared primitives. No false generic NamedGuid/Bool/collection helper. Numeric spell/item/money IDs/masks and sentinel/remainder loops receive concrete types/bounds/progress checks with their first real owning messages, not speculative frameworks here.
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

## Reviewed primitives and completion gate

[Two-source/native dossier](../docs/evidence/wire-primitives-12340.md) records
GUID packing, string/Bool helper defects, signed packed-vector corrections,
rotation raw word and original calendar decoder0076C970/encoder0076CA50 masks.
[Primitive literals](../tests/fixtures/spec_009/README.md) freeze exact public
fields/canonicalization/errors, including binary/sized-NUL, zero count,
nonzero terminator, float payloads, signed components and calendar sentinels.
No private cursor tests, generic parser framework or out-of-order crypto work.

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
