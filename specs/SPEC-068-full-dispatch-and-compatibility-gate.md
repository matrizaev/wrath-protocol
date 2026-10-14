# SPEC-068: Full directional dispatch and compatibility gate

Status: unimplemented.

**Planning/evidence status:** source-backed candidate contracts and explicit
blocking research obligations; not a claim of completed compatibility.

Prerequisites: [SPEC-067](SPEC-067-umsg-and-catalog-boundaries.md). Numeric implementation order still applies.

## Goal

Close the complete native login/world protocol coverage claim after every payload, direction and evidence obligation is resolved.

## Scope

This is a shared wire/crypto/catalog/integration feature; packet ownership
remains with the message features in [COVERAGE.md](COVERAGE.md).

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Expose complete client/server world message dispatch, with codecs for every admitted opcode/direction and layouts shared only where independently demonstrated identical. Known enum/catalog entries cannot fall through to an opaque supported packet.
- Reconcile every COVERAGE.md row and every nested/specialized structure, update field, flag/discriminant, compressed inner form and Warden subcommand with its owning implemented spec and fixture IDs.
- Resolve all catalog-only and direction-conflict states to evidenced typed support or reviewed non-native/internal classification. Confirm the 403-slot gtker gap was investigated, not excluded as a batch.
- Confirm login framing, plaintext/encrypted world framing, SRP/header crypto and reviewed compression operate in both roles with exact byte/length/direction compatibility. No sockets or application dependency is needed.
- If captures reveal an additional native opcode/message missing from both references, extend the hand-maintained inventory and write its numbered spec before claiming completion. The present catalog is an audit baseline, not proof of universal completeness.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Check one-to-one feature ownership and complete per-direction fixture matrix for every admitted login/world message; no unresolved or opaque-only support row may remain.
- Run independent native-client sequence/capture comparisons for login, reconnect, realm list, world auth, character operations, updates/movement and each available feature; exercise client and server codecs, not only server output.
- Malformed-input/property regression suite covers all selectors, masks, counts, decompression output limits, encrypted extended headers and concatenated frames. Normal tests need no ignored checkouts.
- Run all project quality gates and retain reproducible audit counts, exclusions and fixture provenance before declaring complete build-12340 support.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `wow_world_messages/src/world/wrath/opcodes.rs`
- `wow_login_messages/src/logon/version_8/opcodes.rs`
- `src/server/game/Server/Protocol/Opcodes.h`
- `src/server/game/Server/Protocol/Opcodes.cpp`

Before implementation, inspect matching source declarations, Rust codecs/manual
helpers and tests plus AzerothCore readers/writers; freeze reviewed field
tables and independent expected bytes. Resolve every blocker and native-build
discrepancy. Do not declare coverage from round trips or opaque forwarding.
Run all project quality gates, update coverage/fixture statuses, then move only
this completed active spec to `implemented/`.
