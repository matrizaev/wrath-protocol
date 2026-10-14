# SPEC-008: SRP and login-integrity boundary

Status: unimplemented.

**Planning/evidence status:** source-backed candidate contracts and explicit
blocking research obligations; not a claim of completed compatibility.

Prerequisites: [SPEC-007](SPEC-007-login-framing-and-dispatch.md). Numeric implementation order still applies.

## Goal

Connect validated login values to reviewed wow_srp cryptographic APIs, supporting client and server roles without owning a connection state machine.

## Scope

This is a shared wire/crypto/catalog/integration feature; packet ownership
remains with the message features in [COVERAGE.md](COVERAGE.md).

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Use wow_srp 0.7 server/client typestate APIs for SRP6 and reconnect proofs; preserve the library's little-endian public-key, salt, proof, verifier, and 40-byte session-key representations.
- Validate raw wire public keys through the library's fallible constructors before crypto use. Account normalization required by cryptographic APIs is an explicit fallible boundary, not a restriction or rewrite in login codecs.
- Integrity/hash support must use the published library APIs where available. PIN/matrix/authenticator fields remain representable even when verification needs a separately reviewed feature or is caller-owned. Do not implement missing algorithms by hand.
- No credential persistence, account provisioning service, expiration/rate-limit decisions, or authentication orchestration. Avoid wrappers with no implemented behavior and avoid exposing secrets through Debug/error formatting.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Check independent published SRP and reconnect vectors for both roles, invalid public-key rejection, wrong proof failure, and session-key byte order/length.
- Show that a structurally valid wire username rejected by NormalizedString remains decodable by the message codec.
- Inspect locked published APIs and error/secret handling; no test may compare only two calculations from the same local wrapper.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `wow_srp: src/server.rs, src/client.rs, src/key.rs, src/integrity.rs, src/test.rs`
- `src/server/apps/authserver/Server/AuthSession.cpp`

Before implementation, inspect matching source declarations, Rust codecs/manual
helpers and tests plus AzerothCore readers/writers; freeze reviewed field
tables and independent expected bytes. Resolve every blocker and native-build
discrepancy. Do not declare coverage from round trips or opaque forwarding.
Run all project quality gates, update coverage/fixture statuses, then move only
this completed active spec to `implemented/`.
