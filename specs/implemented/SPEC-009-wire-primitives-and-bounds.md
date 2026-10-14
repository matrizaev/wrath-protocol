# SPEC-009: Wire primitives and bounded codec errors

Status: implemented.

**Delivery status:** reviewed primitive contracts are implemented with public
codecs and tests. SPEC-001–008 were completed prerequisites. [Evidence](../../docs/evidence/wire-primitives-12340.md).

Prerequisites: [SPEC-008](SPEC-008-srp-and-integrity-boundary.md). Numeric implementation order remains recorded in [PLAN.md](../PLAN.md).

## Goal

Extend reusable fixed-build wire representations without leaking application
policy into payload codecs. Basic private byte helpers and their typed errors
land with their first earlier codec use. Reuse and extend `codec`, never replace
it or create a feature-local equivalent.
This completed spec was the lowest unimplemented feature. Reviewed concrete
primitives and fixtures do not authorize speculative parser/helper APIs.

## Scope

This is a shared wire/crypto/catalog/integration feature; packet ownership
remains with the message features in [COVERAGE.md](../COVERAGE.md).

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](../CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Extend the shared private `codec::reader`/`codec::writer` for little-endian integers including signed/nonstandard-width values, big-endian frame lengths, IEEE-754 f32 words, fixed bytes, full u64 GUIDs, and packed GUIDs. Do not introduce a second cursor or generic parser framework.
- Follow the binding [architecture](../../docs/architecture.md). Check lengths/counts against the enclosing input before allocation or iteration, preserve nested byte boundaries, and document each primitive's failure effects.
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

Apply the per-message/direction matrix in [CONTRACT.md](../CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Independent packed-GUID fixtures: 00 for zero; 81 08 01 for 0x0100000000000008. A high-only GUID is 80 01, not 01 01.
- Independent u32/f32-bit fixtures prove byte order, signed zero, NaN payload preservation, and checked signed/nonstandard-width boundaries.
- Exercise missing NUL, explicit-length overflow, invalid UTF-8 only where required, count arithmetic overflow, and no-progress remainder structures. Test observable public types/errors, not private cursor methods.

## Implementation review and completion status

Manual two-source review completed against wow_messages
`c649e09477528a36472f8c05baff60c0fc7db4d6` and AzerothCore
`015976f5298ad374c4e6f8a8d22665946cb4ec32`:

- wow_messages `wow_world_messages/src/util/functions/shared.rs`:
  `read_guid`, `read_packed_guid`, `write_packed_guid`, `packed_guid_size`,
  packed-vector helpers, and Vector2d/3d/4d readers/writers; matching AzerothCore
  `ByteBuffer.h` full/packed GUID and XYZ packing, `ObjectGuid.cpp` full GUID
  operators, and `Position.cpp` XY/XYZ/XYZO streams. Both GUID helpers agree on
  eight-byte full GUIDs and mask-selected low-to-high packed octets; selected
  zero octets decode, while writers omit them. Vector records are 2/3/4 raw
  little-endian float words; Vector4's final word is orientation.
- wow_messages `util/functions/base.rs` and its sized-string callers were
  compared with AzerothCore `ByteBuffer.h` string writers and `Chat.cpp::BuildChatPacket`.
  The reference unsized helper's hidden cap/missing-terminator behavior and
  sized helper's zero underflow/allocation-before-boundary/Bool terminator are
  not adopted. Native client ChatMessageReceived and AzerothCore chat fields
  evidence a u32 count including exactly one final NUL; the distinct public
  `WireSizedNul` preserves interior NUL and non-UTF-8 bytes.
- wow_messages `util/functions/shared.rs::packed_to_vector3d` and
  `util/functions/wrath.rs::packed_to_vector3d`/`sign_extend`, including
  `wrath/tests.rs`, were compared with AzerothCore `ByteBuffer.h::appendPackXYZ`.
  The Wrath signed 11/11/10 component widths and quarter-unit scale are retained;
  the older unsigned/integer-dividing helper is rejected. Independent regression
  `P009-PACKED-VECTOR-SIGNED` freezes `800037FF -> (-1, 6, -512)`.
- wow_messages `world/wrath/movement_block.rs` reads/writes packed rotation as
  raw u64 LE; AzerothCore `GameObject::UpdatePackedRotation` and
  `Object::BuildMovementUpdate` establish z/y/x masks and raw eight-byte use.
  The shared type retains raw bits and exposes masks only; quaternion conversion,
  normalization, and writer w-sign policy are not decode validity.
- wow_messages manual `DateTime` and AzerothCore `ByteBuffer.cpp::ReadPackedTime`/
  `AppendPackedTime` were compared with inspected original client
  `WowDecodeTime0076C970`/`WowEncodeTime0076CA50`. Native five-bit year,
  all-ones component sentinels, unnamed bits 29..30 and preserved bit31 override
  both civil-date abstractions. `P009-CALENDAR-*` fixtures cover all sentinels,
  high bit and an asymmetric live value.
- AzerothCore `WorldSession::ReadMovementInfo`/`WriteMovementInfo` and the
  matching wow_messages Wrath movement declarations establish consecutive low
  u32/high u16 flag words as six-byte LE storage. `U48` adds no signedness,
  flag eligibility, or application interpretation.

Shared checked `codec::Reader`/`Writer` are reused; existing operations suffice,
so no unused byte-engine methods, feature-local parser, or dependency was added.
New public representations live under `types::{guid,calendar,vector,packed,u48}`;
`WireSizedNul` and exercised `PrimitiveError` variants extend existing string/error
families. Public fixtures cover all49 saved literals, independent writes and
lengths, every fixed-layout strict prefix, trailing bytes, all256 GUID masks,
noncanonical present-zero GUIDs, raw float patterns, string failures and binary
content, U48 overflow, every calendar sentinel, signed packed-vector boundaries,
rotation masks, and arbitrary/structured decoder properties.

Local SPEC-009 checks passed: focused public tests, architecture/target tests,
all-target/all-feature Clippy and the full `make check` gate. Fuzz infrastructure
is absent; property tests do not claim fuzz assurance. No native execution or
capture is claimed. The reviewed literal corpus remains synthetic.

## Reviewed primitives and completion gate

[Two-source/native dossier](../../docs/evidence/wire-primitives-12340.md) records
GUID packing, string/Bool helper defects, signed packed-vector corrections,
rotation raw word and original calendar decoder0076C970/encoder0076CA50 masks.
[Primitive literals](../../tests/fixtures/spec_009/README.md) freeze exact public
fields/canonicalization/errors, including binary/sized-NUL, zero count,
nonzero terminator, float payloads, signed components and calendar sentinels.
No private cursor tests, generic parser framework or out-of-order crypto work.

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](../COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `wow_world_messages/src/util/functions/shared.rs`
- `wow_world_messages/src/util/functions/wrath.rs`
- `src/server/shared/Packets/ByteBuffer.h`

Implementation review, two-source comparisons, fixture coverage and local gate
results are recorded above. The spec remains bounded to shared representations;
message-specific layouts and future reader/writer primitives stay with their
owning numbered features.
