# SPEC-018: Shared Wrath movement information

Status: unimplemented.

**Planning/evidence status:** source-backed candidate contracts and explicit
blocking research obligations; not a claim of completed compatibility.

Prerequisites: [SPEC-017](SPEC-017-queries-and-template-responses.md). Numeric implementation order still applies.

## Goal

Establish the shared movement structure before implementing player movement, update blocks, or vehicles.

## Scope

This is a shared wire/crypto/catalog/integration feature; packet ownership
remains with the message features in [COVERAGE.md](COVERAGE.md).

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Review the two physical masks separately: u32 movement flags followed by u16 extra movement flags, then u32 timestamp and four f32 position/orientation words. Combining masks in a Rust value must not hide their wire order or bit semantics.
- ON_TRANSPORT selects packed transport GUID, four position/orientation words, transport time and seat; extra INTERPOLATED_MOVEMENT adds a second transport time only inside that transport block.
- SWIMMING or FLYING or extra ALWAYS_ALLOW_PITCHING selects exactly one pitch word. The falling-time word is always present. FALLING selects vertical speed, sine, cosine, and horizontal speed; SPLINE_ELEVATION selects one additional word.
- Native client `CGUnit_C__OnMoveEvent` calls shared reader `0x004F4D40`: fall time is read with the u32 getter, and FALLING selects four f32 words in z/slot-A/slot-B/XY physical order. Native `CMovementShared__UpdateFallState` stores the fall word as integer `FallTime`; do not decode it numerically as f32. The client reader does not name slot A/B as sine/cosine. AzerothCore and WowPacketParser name them sine then cosine, while wow_messages places cosine before sine. Semantic assignment remains unresolved pending independent evidence; zero/default fixtures cannot resolve it.
- Preserve unknown mask bits where their layout is understood. Do not import contradictory-motion, speed, map-coordinate, anticheat, or active-mover rules from server handlers.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Hand-build every conditional shape, including interpolation bit without ON_TRANSPORT, transport with/without second time, each pitch trigger, and combinations.
- Use fall time `0x01020304` and different middle jump-word values; independently check transport seat signedness and high packed-GUID octets. Preserve unresolved sine/cosine naming until native semantic evidence closes it.
- Assert base and branch lengths and all strict prefixes. Preserve representable opposing motion bits without applying server gameplay sanitization.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `wow_message_parser/wowm/world/movement/common_movement_3_3_5.wowm`
- `wow_world_messages/src/manual/wrath/movement_info.rs`
- `src/server/game/Server/WorldSession.cpp: ReadMovementInfo, WriteMovementInfo`
- Original build-12340 client `CGUnit_C__OnMoveEvent` (`0x00740D30–0x007410A9`) and reader helper `0x004F4D40`; see the [native evidence dossier](../tests/fixtures/spec_018/README.md).

Before implementation, inspect matching source declarations, Rust codecs/manual
helpers and tests plus AzerothCore readers/writers; freeze reviewed field
tables and independent expected bytes. Resolve every blocker and native-build
discrepancy. Do not declare coverage from round trips or opaque forwarding.
Run all project quality gates, update coverage/fixture statuses, then move only
this completed active spec to `implemented/`.
