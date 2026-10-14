# SPEC-010: World opcode catalogs and direction metadata

Status: unimplemented.

**Planning/evidence status:** source-backed candidate contracts and explicit
blocking research obligations; not a claim of completed compatibility.

Prerequisites: [SPEC-009](implemented/SPEC-009-wire-primitives-and-bounds.md). Numeric implementation order still applies.

## Goal

Own the complete named build-12340 catalog independently of which payload codecs are implemented.

## Scope

This is a shared wire/crypto/catalog/integration feature; packet ownership
remains with the message features in [COVERAGE.md](COVERAGE.md).

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Catalog all 1,310 observed native-candidate numeric slots from 0x0001 through 0x051E, with raw numeric values, canonical names, aliases, directional evidence, and codec/evidence status. CMSG and SMSG do not have interchangeable directions; MSG requires message-specific review.
- Keep the four named aliases at 0x01E0, 0x0291, 0x02B9, and 0x02BA without duplicate numeric discriminants. Preserve client header opcodes as u32 even though current catalog entries fit u16.
- NULL_OPCODE 0x0000 and NUM_MSG_TYPES 0x0521 are sentinels. TC9 slots 0x051F/0x0520 are non-native extensions, not silently admitted client packets. Do not infer the maximum representable opcode from the reference server's handler-array bound.
- Raw framed packets preserve unrecognized opcodes and bytes. Typed decoding distinguishes unknown, known-unimplemented, disputed/unresolved, and wrong-direction states. Full typed dispatch is completed by SPEC-068 after payload features.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Check every numeric value/name against COVERAGE.md; assert aliases agree and no native-candidate row is omitted or assigned twice.
- Test u32 client opcodes above 0xFFFF without narrowing, sentinel/extension distinctions, and direction-specific lookups for asymmetric MSG packets.
- Add named regressions for teleport/calendar direction conflicts rather than reproducing gtker dispatch uncritically.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `wow_world_messages/src/helper/wrath/opcode_to_name.rs`
- `wow_world_messages/src/world/wrath/opcodes.rs`
- `src/server/game/Server/Protocol/Opcodes.h`
- `src/server/game/Server/Protocol/Opcodes.cpp`

Before implementation, inspect matching source declarations, Rust codecs/manual
helpers and tests plus AzerothCore readers/writers; freeze reviewed field
tables and independent expected bytes. Resolve every blocker and native-build
discrepancy. Do not declare coverage from round trips or opaque forwarding.
Run all project quality gates, update coverage/fixture statuses, then move only
this completed active spec to `implemented/`.
