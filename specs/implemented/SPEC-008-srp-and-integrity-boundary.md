# SPEC-008: SRP and login-integrity boundary

Status: implemented.

**Planning/evidence status:** protocol/API contract reviewed and implemented.
The user-approved trust policy accepts documented wow_srp panics and unavailable
deterministic RNG hooks. They are not implementation or readiness blockers.
[Public API and known panic cases](../../docs/evidence/srp-0.7-api.md).

Prerequisites: [SPEC-007](SPEC-007-login-framing-and-dispatch.md). Numeric implementation order still applies.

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

Packet ownership remains with message features in [COVERAGE.md](../COVERAGE.md).
Sockets, runtime/session orchestration, account provisioning/persistence,
application conversions and eligibility/rate-limit decisions remain caller-owned.

## Protocol/API contract

The [shared contract](../CONTRACT.md) applies to our validation, bounds, errors and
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
  and public-key validation; [12 input literals](../../tests/fixtures/spec_008/README.md)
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

[Source/API dossier](../../docs/evidence/srp-0.7-api.md) records published0.7.0,
normal-return state effects, known panic cases and unavailable modules. Those
accepted limitations do not require a patch, dependency change or new approval.
This policy clarification authorized the wrapper implemented below; it did not
change any packet codec or framing rule.

Mandatory wire pins remain wow_messages c649e09477528a36472f8c05baff60c0fc7db4d6 /
AzerothCore015976f5298ad374c4e6f8a8d22665946cb4ec32. Login declarations/codecs/
helpers/tests and AuthSession.cpp/SRP6.h/.cpp establish wire ingredients and
build-specific parameter choices, not a requirement to retest upstream crypto.
The published API, not checkout-only integrity/PIN/matrix exports, is used.

## Implementation record

Implemented public facade `crypto::login` in `src/crypto/login/mod.rs`, with
secret-safe typed errors in `src/crypto/login/error/mod.rs`. `src/crypto/mod.rs`
exposes the canonical crypto family. Wrappers privately own public wow_srp server
and client state; live wrappers are not cloneable and their custom `Debug`
implementations expose no fields. Credential errors discard
`NormalizedStringError`; proof mismatches discard `MatchProofsError`; safe
public-key errors retain typed context and source. No login/world message imports,
packet codec changes, dependencies, integrity/PIN/matrix algorithms, account
models, or runtime/session orchestration were added.

`ClientChallenge::new` checks exact generator `[07]` and published little-endian
prime32 before credential normalization and public-key validation. Database
verifier/salt arrays pass unchanged to `SrpVerifier::from_database_values`;
public-key validation applies only to A/B. Proof/hash/session/reconnect arrays
retain widths32/20/40/16 and byte order. Reconnect verification delegates to
wow_srp; current server challenge is exposed before every attempt. Public
`# Panics` documentation covers each dossier-listed transitive panic path and
makes no post-panic rollback or recovery promise. Integrity/PIN/matrix/token
verification remains caller-owned where published APIs are absent.

### Wire ingredient review

Pins: wow_messages fork `c649e09477528a36472f8c05baff60c0fc7db4d6`; AzerothCore
`015976f5298ad374c4e6f8a8d22665946cb4ec32`. Direct comparison and prior login
spec records inspected wow_messages `wow_message_parser/wowm/login/cmd_auth_logon/
challenge_server.wowm:300–343`, `proof_client.wowm:364–390`, matching
`wow_login_messages/src/logon/version_8/cmd_auth_logon_challenge_server.rs::{read_inner,
write_into_vec,size,tests}` and
`version_8/cmd_auth_logon_proof_client.rs::{read_inner,write_into_vec,size,tests}`;
proof-server and reconnect protocol-8 declarations/codecs/tests are recorded in
SPEC-003/SPEC-004 implementation evidence. These establish field widths and
packet fields, not crypto algorithms. No message/framing implementation changed.

AzerothCore `src/common/Cryptography/Authentication/SRP6.h::{Salt,Verifier,
EphemeralKey,g,N}` and `SRP6.cpp::{g,N,CalculateVerifier,SHA1Interleave,
SRP6,VerifyChallengeResponse}` use g7, N32, salt/verifier/A/B32 and a 40-byte
session key. `src/server/apps/authserver/Server/AuthSession.cpp::{HandleLogonChallenge,
LogonChallengeCallback,HandleLogonProof,HandleReconnectChallenge,
ReconnectChallengeCallback,HandleReconnectProof,VerifyVersion}` exercises those
ingredients and reconnect16/proof20. Its account, build-policy, integrity and
2FA handling are not adopted as codec validity. This agrees with the pinned
wow_messages field declarations and published wow_srp0.7.0 public constants/API;
original build-12340 login instructions in
[login-native-12340.md](../../docs/evidence/login-native-12340.md) independently
establish packet boundaries and later SRP preconditions. This is ingredient
compatibility evidence, not an upstream cryptographic audit. The complete public
API/panic comparison is in [srp-0.7-api.md](../../docs/evidence/srp-0.7-api.md).

### Acceptance evidence and validation

`tests/spec_008.rs` verifies saved SPEC-001 empty, maximum, NUL and UTF-8 account
packets remain decodable, byte-preserving, and independently rejected only at
crypto normalization; it also proves wire spelling is not normalized. Unit tests
in `src/crypto/login/tests.rs` consume all 12 `C008-*` boundary literals and
exercise fixed parameters, credential field/error mapping, accepted/rejected
public keys in both roles, stored verifier handling, successful mixed-case role
exchange, equal session-key arrays, wrong M1/M2 redaction/consumption, reconnect
success/mismatch/current-challenge use, secret-safe diagnostics, and arbitrary
username validation, including independent invalid-generator and invalid-prime cases. Crypto integration uses public `SrpVerifier` only to prepare
test values; no private wow_srp API, deterministic seed, forced panic, or upstream
algorithm assurance is claimed.

Local SPEC-008 results: `cargo test crypto::login::tests` (12 tests),
`cargo test --test spec_008` (2 tests), and `cargo test --test architecture`
(13 tests) pass. `cargo clippy --all-targets --all-features -- -D warnings` passes.
No decoder/compression surface was introduced; repository fuzz infrastructure
remains absent and no fuzz assurance is claimed. Full completion-gate results are
recorded in [bootstrap](../../docs/bootstrap.md).
