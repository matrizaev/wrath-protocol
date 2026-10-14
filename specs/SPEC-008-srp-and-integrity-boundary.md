# SPEC-008: SRP and login-integrity boundary

Status: unimplemented.

**Planning/evidence status:** protocol/API contract reviewed; order-waiting.
The user-approved trust policy accepts documented wow_srp panics and unavailable
deterministic RNG hooks. They are not implementation or readiness blockers.
[Public API and known panic cases](../docs/evidence/srp-0.7-api.md).

Prerequisites: [SPEC-007](implemented/SPEC-007-login-framing-and-dispatch.md). Numeric implementation order still applies.

## Goal

Adapt validated login ingredients to published wow_srp APIs for client and server
roles. Own the protocol boundary, not upstream cryptographic implementation,
randomness testing, or a connection/session state machine.

## Scope

Use wow_srp 0.7, default features disabled, with srp-default-math and wrath-header.
Trust its implementation unless a concrete correctness/compatibility bug is
established; report genuine bugs without silently claiming affected behavior is
correct. Do not patch/fork it, hand-write crypto, catch its panics, or access
private/test-only APIs. No deterministic seed injection, RNG failure injection,
or proof of dependency no-panic behavior is required.

Packet ownership remains with message features in [COVERAGE.md](COVERAGE.md).
Sockets, runtime/session orchestration, account provisioning/persistence,
application conversions and eligibility/rate-limit decisions remain caller-owned.

## Protocol/API contract

The [shared contract](CONTRACT.md) applies to our validation, bounds, errors and
wire representations. In addition:

- Delegate SRP6 and reconnect operations to public server/client APIs. Preserve
  public-key/salt/verifier32, proof20, session-key40 and reconnect-data16 byte
  arrays without endian reversal of hash/proof bytes.
- Normalize credentials explicitly through NormalizedString and validate client/
  server public keys through PublicKey::from_le_bytes. Crypto accepts fixed g7/
  published N32 separately from the wider structurally valid packet values.
  Do not add speculative cryptographic checks or apply PublicKey rules to a
  stored verifier; delegate database verifier/salt values to from_database_values.
- Keep Result for actual returned validation/proof failures. Direct challenge/
  reconnect operations without returned errors need no artificial Result or
  invented entropy/panic error. Result-returning methods may still propagate
  documented upstream panics.
- Redact our secret-bearing Debug/errors. Do not expose proof-bearing mismatch
  sources or password-character-bearing normalization errors.
- Consuming verification loses its challenge on an ordinary error. Server
  reconnect verification refreshes its challenge on both true and false;
  callers read the current challenge for each attempt. Do not promise random
  bytes are always different or unchanged state on mismatch.
- Document known transitive panic cases on affected public methods. Accept
  propagation; do not promise rollback, retry safety or recovery after a panic.
  Our own codec validation, forbidden constructs and lint policy stay unchanged.
- Integrity/PIN/matrix/token evidence remains caller-supplied where published
  APIs are absent. Preserve wire fields without implementing missing algorithms.

## Acceptance tests

Test our production adapters through public APIs, not wow_srp internals:

- Labeled boundary cases for credentials, fixed parameters, safe error mapping,
  and public-key validation; [12 input literals](../tests/fixtures/spec_008/README.md)
  cover these without acting as expected SRP proof vectors.
- Show structurally valid wire names rejected at the crypto boundary remain
  decodable and unchanged by message codecs.
- Exercise both role adapters, successful proof exchange, wrong M1/M2, session-key
  array transfer and reconnect success/mismatch using supported public APIs.
  Public upstream verifier generation may prepare test credentials; this is
  adapter integration, not independent validation of upstream mathematics/RNG.
- Verify consuming error behavior, use of the current reconnect challenge and
  redacted diagnostics. Keep arbitrary/structured tests on our validation paths;
  do not turn delegated crypto calls into an upstream panic-freedom campaign.
- Use deterministic expected bytes where public APIs permit useful protocol
  checks, but do not require unavailable fixed randomness, private calculators,
  deep RNG/entropy tests or forced dependency panic reproduction. Independent
  packet/header fixtures remain required for our wire codecs/framing.

## Evidence and completion gate

[Source/API dossier](../docs/evidence/srp-0.7-api.md) records published0.7.0,
normal-return state effects, known panic cases and unavailable modules. Those
accepted limitations do not require a patch, dependency change or new approval.
No protocol codec or crypto wrapper is implemented by this policy clarification.

Mandatory wire pins remain wow_messages c649e09477528a36472f8c05baff60c0fc7db4d6 /
AzerothCore015976f5298ad374c4e6f8a8d22665946cb4ec32. Login declarations/codecs/
helpers/tests and AuthSession.cpp/SRP6.h/.cpp establish wire ingredients and
build-specific parameter choices, not a requirement to retest upstream crypto.
The published API, not checkout-only integrity/PIN/matrix exports, is used.

Review our invariants, resource bounds, safe sources and documented failure/
state effects. Run focused adapter tests, architecture tests and make check.
Retain fuzz gaps honestly; move only the completed active spec to implemented/.
