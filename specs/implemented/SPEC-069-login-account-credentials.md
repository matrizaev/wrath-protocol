# SPEC-069: Login account credential APIs

Status: implemented under explicitly approved out-of-order exception.

## Authorization and ordering

The user explicitly approved implementing this slice out of numeric order to
remove Rustshire's remaining direct login use of `wow_srp`. SPEC-069 was authorized
before SPEC-011–068, after implemented SPEC-008 prerequisite. The usual
lowest-numbered-unimplemented rule was waived for this spec alone; no other
order exception was authorized.

This exception does not activate, reorder or authorize implementation of other
later specs. SPEC-010 source, tests, fixtures, completion records and plan were
preserved without modification. The durable spec is stored in `specs/implemented/`;
the implementation plan remains local and Git-ignored under `.codex/`.

Prerequisite: implemented SPEC-008 public login crypto boundary. No dependency
on any world catalog, framing or header-crypto feature.

## Goal

Make `crypto::login` sufficient for username/password provisioning, canonical
account matching and existing login SRP exchange without exposing `wow_srp`
types to consumers. Rustshire can then restrict direct dependency use to its
unchanged world layer. No socket/session/account-policy ownership moves here.

## Scope

Included:

- Validated canonical username value using published dependency normalization.
- Username/password to randomized verifier/salt through public dependency API.
- Borrowed canonical username, verifier32 and salt32 observations on
  `ServerVerifier`, for caller-owned storage and repeated authentication.
- Fixed generator/prime observations on `ServerChallenge`, so login packet
  construction needs no direct dependency constants.
- Existing secret-safe credential errors, accepted dependency panic documentation,
  public integration tests and examples showing a dependency-free login path.

Excluded:

- Account models/repositories, persistence, eligibility, lookup, registration
  workflows, password policy beyond dependency preconditions, sockets or sessions.
- World proof/header wrappers, packet codecs/framing, new opcodes or wire rules.
- Handwritten crypto/normalization, dependency patches, entropy injection,
  deterministic provisioning APIs, private/test-only dependency calls, panic
  catching, zeroization assurances or new dependencies/features.
- Verified-reconnect policy changes or Rustshire source edits.

## Architecture integration

Extend existing `crypto::login`, not `types`, packet families or a new root.
Credential restrictions are crypto preconditions, not login packet validity.
Wire account names remain UTF-8 octets 0..255 and preserve original spelling;
canonical usernames do not replace `ChallengeData` wire names.

The crate owns algorithm adaptation and validated credential representation.
The caller chooses when to provision an account, whether it exists/is eligible,
where verifier/salt are stored, how requests are matched, and when a verified key
is retained. Supplying provisioning primitives does not create an account service.
`docs/architecture.md` records this enduring ownership distinction.

Reuse existing private `normalize_credential`, `LoginCryptoError`,
`CredentialField` and `CredentialErrorKind`. No byte helpers, parser, compression
surface, dependencies or architecture deviations are needed.

## Public API contract

All items remain under `wrath_protocol::crypto::login`.

### `CanonicalUsername`

Owned validated value with private representation wrapping dependency
`NormalizedString`. The dependency type must never appear in public signatures
or public fields/re-exports.

- `TryFrom<&str, Error = LoginCryptoError>` establishes the invariant once, using
  existing username normalization/error mapping.
- `AsRef<str>` borrows canonical spelling without allocation or normalization.
- Standard `Clone`, `PartialEq`, `Eq`, `Hash`, `PartialOrd`, `Ord` support caller
  identity retention and matching. This is an identifier, not live SRP state.
- `Debug` observes only canonical identifier spelling, not internal representation.
  Canonical username is intentionally observable; this type never holds a password.
- Mark type `#[must_use]`; document its invariant and runnable conversion example.

Published `NormalizedString::new` accepts 1..16 UTF-8 bytes, all ASCII except
control characters, then uppercases ASCII letters. Empty/overlength is a Length
error; otherwise non-ASCII/control is DisallowedCharacter. Preserve dependency
validation priority, including Length for an overlength string that also contains
invalid characters. Do not trim, Unicode-fold, tighten printable-character policy,
restrict to alphanumeric identifiers or accept non-ASCII.

Invalid names map to `InvalidCredential { field: Username, kind }`, without
retaining original input/offending characters or dependency source. Validation
has no caller state effects. No new password representation or duplicate parsing
framework is introduced.

### `ServerVerifier::from_credentials`

```rust
pub fn from_credentials(
    username: &str,
    password: &str,
) -> Result<ServerVerifier, LoginCryptoError>;
```

Validate username, then password with existing private helper and corresponding
credential fields before generating salt. Delegate exactly to public
`SrpVerifier::from_username_and_password`; no replacement math, random source,
manual uppercase operation, verifier public-key check or dependency debug output.
Reuse existing private `ServerVerifier(SrpVerifier)` representation.

Result covers credential validation errors only. Document accepted entropy/RNG
panics during randomized salt creation under `# Panics`, with no rollback/recovery
promise after a dependency panic. No synthetic entropy error or panic catcher.
Password is not retained in the returned wrapper; do not claim secure erasure of
transient dependency memory. Verifier material is sensitive even without password.

### `ServerVerifier` borrowed observations

```rust
pub fn username(&self) -> &str;
pub fn password_verifier(&self) -> &[u8; 32];
pub fn salt(&self) -> &[u8; 32];
```

Delegate to corresponding published accessors. `username` returns canonical
spelling. Arrays retain exact native little-endian byte representation, no
reversal, transformation or copying within accessors. Documentation warns callers
not to log verifier material or treat it as harmless public metadata.

Keep `ServerVerifier` custom redacted `Debug`. Do not add `Clone`, equality/hash,
serialization, public dependency access, or a stored-password field to secret
wrappers. Existing consuming `challenge()` and `from_database` stay compatible.

Stored verifier bytes are not public keys. `from_database` must continue to accept
any 32-byte verifier/salt without speculative crypto validation. New observations
also work on restored wrappers and return those bytes unchanged.

### `ServerChallenge` fixed parameter observations

```rust
pub fn generator(&self) -> u8;
pub fn large_safe_prime(&self) -> &[u8; 32];
```

Expose fixed build-12340 generator 7 and the published little-endian prime32
through existing challenge facade. Delegate to public dependency constants, not
copied crypto tables. No mutation, allocation, validation or fallibility. These
values are public SRP parameters, not secret state; no dependency type escapes.
Callers can construct challenge packet generator/prime fields with these values
without importing `wow_srp` constants. Existing wider structurally valid packet
representations and client parameter checks remain unchanged.

## Consumer composition and failure effects

Concrete intended usage, not a caller-specific adapter in this crate:

1. Caller provisions once with `ServerVerifier::from_credentials`.
2. Caller stores/retains canonical username and verifier/salt by its own policy.
3. Caller parses a received account spelling to `CanonicalUsername`, compares
   `as_ref()` with provisioned canonical username and decides eligibility.
4. For each accepted logon, caller reconstructs `ServerVerifier::from_database`
   from retained ingredients and invokes existing `challenge()`/`verify()`.
5. Caller uses existing client adapters for client role, and retains verified
   session key/identity only according to its session transitions.

Copying borrowed 32-byte arrays for a stored account is intentional caller-owned
retention, not live cipher/challenge cloning. Repeated challenge creation needs
neither `ServerVerifier::Clone` nor a new account framework.

Returned credential validation failure does not mutate caller storage or expose
partial provisioned state. Borrowed observations are read-only. Existing consuming
verification failure and reconnect challenge-rotation contracts remain unchanged.
Known dependency panics may propagate; no no-panic, retry or recovery assurance.

A caller may convert canonical identity into existing world dependency types at
its world adapter. This feature neither exposes dependency types here nor migrates
world authentication/header crypto.

## Acceptance tests

Use public production paths; no external services, sockets or oracle checkout.
Public acceptance suite `tests/spec_069.rs`; no unit-test helper changes were
needed under `src/crypto/login/tests.rs`.

Required labeled/named cases:

- `canonical_username_has_independent_expected_spelling_and_identity_traits`:
  `aLiCe -> ALICE`, punctuation/spaces/digits preserved, one and sixteen
  printable ASCII bytes; different case spellings compare/hash/order equally.
- `canonical_username_rejects_invalid_input_with_safe_categories_and_priority`:
  empty, seventeen bytes, NUL/tab/newline/DEL, non-ASCII, and mixed
  invalid/overlength priority cases. Errors identify Username and safe category.
- `credential_provisioning_validates_fields_before_randomized_provisioning`:
  invalid username/password separately, username-first priority when both fail;
  password one/sixteen accepted, zero/seventeen/non-ASCII/control rejected.
- `challenge_parameters_match_spec_008_literals_and_build_typed_reply`: generator
  and prime match independent C008-GENERATOR/C008-PRIME fixtures; those accessors
  construct and encode a typed logon challenge reply without dependency imports.
- `stored_verifier_observations_preserve_independent_little_endian_bytes`:
  independent unequal arrays transfer unchanged; zero/all-FF arrays remain
  representable by `from_database`, without public-key validation.
- `provisioned_account_material_restores_two_independent_logon_exchanges`:
  mixed-case credentials use the new constructor and existing role adapters;
  matching 40-byte keys/M2 succeed twice after restoration without cloning live
  state or assuming generated salts differ.
- `wrong_password_and_m1_m2_map_to_safe_consuming_proof_errors`: all three
  failures map to redacted proof errors; failed consuming challenges are not
  retried.
- `verifier_diagnostics_are_field_free_and_credential_errors_are_redacted`:
  provisioned/restored `ServerVerifier` Debug stays field-free; credential
  diagnostics and source chains disclose no offending credential text.
- Public examples and integration tests import no `wow_srp` for login operations.
  Existing SPEC-008 tests retain observed behavior; existing wire account tests
  still show raw spelling and crypto-specific eligibility are separate.

Arbitrary/structured properties for canonical username conversion use existing
proptest: successful conversion is 1..16 noncontrol ASCII bytes, matches independent
ASCII uppercase expectations, is idempotent, and equality follows canonical
spelling. Exercise validation, not arbitrary delegated crypto internals. No deep
RNG tests, fixed randomness, dependency panic probes or deterministic verifier
vector requirements. Exchanges demonstrate adaptation, not independent validation
of upstream mathematics. No decoder/compression surface added; existing absent
fuzz infrastructure remains an explicitly unclaimed assurance.

## Reviewed evidence and limits

Inspected published `wow_srp` 0.7.0, Cargo.lock checksum
`cc239609a34604bf1c3fc5c00ce4c9534acea0413f98af3a19d66184b0a3787d`:

- `src/normalized_string.rs::{NormalizedString::new, AsRef<str>}`: 1..16 bytes,
  ASCII/noncontrol validation, ASCII uppercase, fixed-size private storage.
- `src/server.rs::SrpVerifier::{from_username_and_password, from_database_values,
  username, password_verifier, salt}`: public provisioning/restoration/observations;
  randomized salt generation is delegated, no deterministic public hook needed.
- Existing crate `src/crypto/login/{mod.rs,error/mod.rs,tests.rs}` and implemented
  SPEC-008 provide private wrapper/error patterns and supported role operations.

This feature changes no packet/framing rule or credential wire validity. SPEC-008's
reviewed g7/N32 and native ingredient widths remain unchanged; its owning evidence
links exact wow_messages/AzerothCore pins. No new two-source wire agreement or
upstream crypto security audit is claimed. The added tests consume the independent
C008-GENERATOR and C008-PRIME literals; no new SRP calculation vector is claimed.

The published API review was performed against the installed 0.7.0 registry
source and lockfile checksum above. No dependency or manifest change was needed.

## Implementation and verification record

Implemented only `crypto::login` credential APIs and public tests. No dependency,
feature, packet codec, framing rule, account service, Rustshire consumer, private
wow_srp API, entropy hook or lint exception was added. Existing SPEC-008 behavior
and SPEC-010 WIP remain unchanged. `docs/architecture.md`, `docs/bootstrap.md`,
`specs/README.md` and `specs/PLAN.md` record enduring ownership and delivery status.

Published source review: `normalized_string.rs::{NormalizedString::new,
AsRef<str>}` and `server.rs::SrpVerifier::{from_username_and_password,
from_database_values,username,password_verifier,salt}` provide normalization,
provisioning, restoration and borrowed ingredients; `primes.rs::{GENERATOR,
LARGE_SAFE_PRIME_LITTLE_ENDIAN}` provide fixed challenge parameters. Credential
validation precedes randomized salt generation. Dependency RNG panics propagate;
no rollback/recovery guarantee is added. All exposed 32-byte arrays retain native
little-endian order and stored verifier bytes receive no public-key validation.

Local results:

- `cargo test crypto::login::`: 12 existing adapter unit tests passed.
- `cargo test --test spec_008`: 2 existing public compatibility tests passed.
- `cargo test --test spec_069`: 10 new public tests passed.
- `cargo test --test architecture`: 13 structural tests passed.
- `make check`: passed — nightly format check, all-target/all-feature Clippy with
  warnings denied, all tests/doctests, and warning-denied rustdoc.

No decoder/compression surface changed; fuzz infrastructure remains absent and no
fuzz assurance is claimed. No commit, push, history rewrite or SPEC-010 edit was
made.
