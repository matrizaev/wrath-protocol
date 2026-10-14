# SPEC-008: published wow_srp 0.7 boundary and accepted panic behavior

## Approved trust policy

Trust wow_srp's implementation unless a concrete correctness/compatibility bug is
established. Report genuine bugs without silently claiming affected behavior is
correct. Do not patch/fork it, hand-write crypto, catch its panics, or use private/
test-only APIs. Our scope is protocol adaptation, public-API preconditions, byte
representations, safe errors and normal-return state effects—not testing or
hardening upstream crypto/RNG.

Known dependency panics are accepted and may propagate, including through methods
returning Result. Missing deterministic randomness injection/fallible entropy APIs
are not blockers. No dependency no-panic proof, runtime panic probe or forced RNG
failure testing is required. Our own codecs still validate untrusted bytes and
obey unchanged forbidden-construct/lint rules. This policy closes the former
SPEC-008 approval gate; the owning spec records implementation and local checks.

## Reviewed source identity and API availability

Published wow_srp0.7.0, selected by Cargo.lock, defaults-off with srp-default-math/
wrath-header. Registry package checksum:
cc239609a34604bf1c3fc5c00ce4c9534acea0413f98af3a19d66184b0a3787d.
Mandatory wire pins: wow_messages c649e09477528a36472f8c05baff60c0fc7db4d6 /
AzerothCore015976f5298ad374c4e6f8a8d22665946cb4ec32.

Comparative checkout25ffab6433e1ee5eee629200cf42b592c1f36121 exports integrity/
pin/matrix_card at lib.rs153/155/158; published lib.rs108–144 does not. Private
fixed-input constructors/calculators are not available public APIs. Neither
copying those modules nor switching dependency sources is authorized or needed.
No reference/manifest change accompanies this policy.

## Protocol adaptation and ordinary state effects

- Wire structs retain raw G/P/key/salt/proof/security bytes. Crypto boundary
  accepts fixed g7/exact LARGE_SAFE_PRIME_LITTLE_ENDIAN32 and delegates A/B
  validation to PublicKey::from_le_bytes. PublicKey rules do not apply to stored
  verifiers; pass verifier/salt32 to SrpVerifier::from_database_values unchanged.
  No speculative cryptographic checks or handwritten arithmetic.
- NormalizedString::new, normalized_string.rs120–145, accepts noncontrol ASCII
  strings1..16 bytes and uppercases them. Preserve credential-field distinction,
  not the offending-character-bearing dependency source. Wire accounts remain
  UTF8 octets0..255, case-preserving and independent of this crypto eligibility.
- Preserve salt/verifier/A/B32, M1/M2=20, session key40 and reconnect data16.
  Do not reverse proof/hash arrays. No account/session persistence policy here.
- Wrappers privately own public SrpVerifier/SrpProof/SrpServer/
  SrpClientChallenge/SrpClient values. Redact our Debug and avoid live-state Clone.
  Consuming verification loses its challenge on an ordinary returned error.
- MatchProofsError Debug/Display exposes both proofs; map to redacted ProofMismatch
  without retaining that source. Safe public-key errors keep typed context/source.
- Client calculate_reconnect_values(&self,challenge) generates client data without
  mutating session on normal return. Server verify_reconnection_attempt(&mut self)
  refreshes challenge on both true/false. Read current challenge for each attempt;
  do not promise byte uniqueness, mismatch rollback or reuse of the previous one.

## Known dependency panic cases

Source-inspected, non-exhaustive. No dynamic reproduction or remote-exploit claim.
These cases are accepted dependency behavior, not new typed wrapper errors or
unresolved gates. A Result return does not cover all transitive panic cases.

| Published entry/path | Known condition | Affected protocol adapter |
| --- | --- | --- |
| server.rs292–296 SrpVerifier::into_proof | RNG failure; expect if generated server public key is invalid | ServerVerifier::challenge |
| client.rs172–216 SrpClientChallenge::new | RNG failure; expect if generated client public key is invalid | ClientChallenge::new |
| key.rs288–301 SKey::as_equal_slice | unchecked first-nonzero scan runs past an all-zero intermediate | client construction / server proof verification that reaches interleaving |
| key.rs key_new/randomized, ReconnectData::randomize_data | dependency RNG initialization/fill may panic rather than return an entropy error | operations using generated private keys or reconnect data |
| server.rs496–545 SrpProof::into_server | session-key computation reaches intermediate scan; reconnect RNG after matching M1 | ServerChallenge::verify, despite Result return |
| client.rs113–130 calculate_reconnect_values | reconnect client-data RNG failure | ClientSession::reconnect |
| server.rs668–687 verify_reconnection_attempt | reconnect challenge RNG failure on either proof outcome | ServerSession::verify_reconnect |

Affected public methods must document these known transitive cases under
# Panics and reference this boundary policy. Do not assert rare generated-key
probabilities as an assurance or claim input validation eliminates every panic.
Do not convert panics into Result, add retry loops, inject entropy, replace
calculators or alter upstream source. Panic propagation may unwind or abort
according to the caller/build panic strategy. No rollback, state validity, retry
safety or recovery guarantee is offered after a dependency panic; process/session
recovery policy is caller-owned. Normal-return errors/progress remain specified.
The same trust policy applies to delegated Wrath header proof/RNG/crypto calls;
our framing preparation and ordinary cipher-progress guarantees remain required.

## Integrity/2FA and test scope

Published lib.rs has no integrity/PIN/matrix module; client docs exclude CRC.
AC AuthSession.cpp VerifyVersion uses configured material; message definitions
carry checksum/security evidence. Keep missing verification caller-owned; do not
implement SHA/MD5 or infer published APIs from the comparative checkout.

Test our adapters: credential/parameter/public-key handling, exact byte transfer,
role mapping, normal proof mismatch, consuming errors, reconnect current-challenge
use and safe diagnostics. Public upstream verifier generation may prepare test
credentials; supported public role flows are suitable integration tests. They do
not claim to independently validate cryptographic mathematics or RNG quality.

Use useful fixed-byte checks where supported APIs permit, especially existing
header-direction/progression fixtures. Private internal SRP vectors and fixed
seed injection are not prerequisites. Do not add deep deterministic-randomness,
entropy-failure or dependency panic tests. Known source behavior is documented,
not promoted into an out-of-scope upstream test/security-assurance project.

SPEC-008 is implemented; its owning spec records adapters, tests, and delivery
status. No dependency/API approval or deterministic SRP vector gate remains.
