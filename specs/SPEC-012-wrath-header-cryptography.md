# SPEC-012: Wrath header cryptography

Status: unimplemented.

**Planning/evidence status:** source-backed candidate contracts and explicit
blocking research obligations; not a claim of completed compatibility.

Prerequisites: [SPEC-011](implemented/SPEC-011-world-framing.md). Numeric implementation order still applies.

## Goal

Supply a validated crypto/framing boundary for both client and server roles using wow_srp, not a socket/session implementation.

## Scope

This is a shared wire/crypto/catalog/integration feature; packet ownership
remains with the message features in [COVERAGE.md](COVERAGE.md).

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Use wow_srp::wrath_header proof and client/server crypto APIs with a validated 40-byte session key. Client/server encryption directions have independent state; only world headers are encrypted, not message payloads or login packets.
- Validate encodable frame sizes before mutating crypto state. Decryption of a server header consumes four encrypted octets first and exactly one extra octet if the decrypted large-header marker is set.
- Define incremental header ownership so incomplete retries cannot decrypt the same encrypted octets twice or advance a keystream twice. A rejected complete encrypted header cannot be safely replayed against already-mutated state.
- Plaintext-to-encrypted transition is explicitly chosen by callers. CMSG_AUTH_SESSION and the initial challenge remain plaintext; an auth error is not assumed plaintext merely because authentication failed. No autonomous connection policy.
- Trust approved wow_srp implementation under the shared policy. Document and accept known transitive dependency panics, including proof-seed RNG failures; no patch/fork, panic catcher, private API or deterministic RNG injection. Returned framing errors/progress remain explicit; no post-panic rollback/recovery promise.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Check published independent encrypted-header vectors for both directions and a sequential small/large/small series, not only matching local encrypt/decrypt halves.
- Split an extended encrypted header after every octet; verify equivalent keystream progress to the unsplit input and that payload bytes are untouched.
- Test our proof-error mapping and oversized encode rejection before state advancement. Exercise public APIs and our byte/direction/progress adaptation; do not require proof of upstream panic freedom, forced entropy failure or unavailable deterministic proof seeds. Independent header fixtures remain required.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `wow_srp: src/wrath_header/mod.rs, src/wrath_header/encrypt.rs, src/wrath_header/decrypt.rs`
- `src/server/game/Server/WorldSocket.cpp`
- `src/common/Cryptography/Authentication/AuthCrypt.cpp`

Before implementation, inspect matching source declarations, Rust codecs/manual
helpers and tests plus AzerothCore readers/writers; freeze reviewed field
tables and independent expected bytes. Resolve every blocker and native-build
discrepancy. Do not declare coverage from round trips or opaque forwarding.
Run all project quality gates, update coverage/fixture statuses, then move only
this completed active spec to `implemented/`.
