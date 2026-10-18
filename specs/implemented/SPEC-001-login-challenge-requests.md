# SPEC-001: Build-12340 login challenge requests

Status: implemented; challenge request codecs and acceptance tests pass the full
repository gate. Archived at `specs/implemented/SPEC-001-login-challenge-requests.md`.

## Goal

Read and write the first client login messages for unmodified WoW 3.3.5a,
client build 12340: logon challenge and reconnect challenge. Establish a small,
independently verifiable codec boundary before adding server replies or
cryptographic authentication.

This is an incremental slice, not a restriction of the project to these
messages. Complete build-12340 login/world coverage, both directions, remains
the project goal. Messages outside this spec remain unimplemented, not
unsupported by design.

## Phase 0: shared architecture foundations

Fixed-target metadata and structural checks support this active spec without
implementing native packet behavior or later features.
The binding decisions are in [docs/architecture.md](../../docs/architecture.md);
implementation status and reuse instructions are in
[docs/bootstrap.md](../../docs/bootstrap.md). Consumer adoption guidance is in
[docs/migration.md](../../docs/migration.md), not a library application dependency.

### Included foundations

- Shared `types::{CLIENT_BUILD, CLIENT_VERSION, LOGIN_PROTOCOL_VERSION}` constants
  for the already selected build 12340/version 3.3.5/login-8 target, without a
  version-negotiation abstraction or native codec claim.
- Development-only `cargo_metadata`, `syn` 2, and `toml` for real
  metadata/TOML/Rust-AST guards. Dependency purpose/review is recorded in
  `docs/bootstrap.md`. Crypto features and lint/formatter policy follow `AGENTS.md`.
- Structural enforcement for canonical layout, dependency/visibility boundaries,
  production test backdoors, lint guards, and macro/source bypasses; adversarial
  fixtures prove selected guard behavior. Explicit manual residual review remains.
- A canonical `Makefile`. `make check` runs format, Clippy, tests/doctests and
  rustdoc; `quality`, `fmt`, `clippy`,
  `test`, `doc`, and `architecture` support focused checks. CI runs that same
  full target in one quality job. Hosted execution/branch protection is not
  claimed by checking in workflows.

### Foundation acceptance

- A public target-metadata test checks the selected constants.
- Guard tests inspect the actual source graph and Cargo metadata/configuration,
  and reject synthetic violations of the listed contracts without requiring
  sibling repositories, services, or local oracle checkouts.
- Run focused foundation/guard tests and `make check`. Report unavailable checks
  and absent fuzz infrastructure honestly. Do not move this spec to `implemented/`
  until native challenge acceptance also passes; unavailable mandatory checks
  block all-green completion.

No native codec/framing/crypto/compression rule is implemented in Phase 0, so its
foundation/structural tests are not two-source wire compatibility evidence. The
manual two-source gate below remains mandatory before native implementation.
Private byte cursors/writers and their typed errors land in `codec` with their
first actual codec use; do not add unused methods or public parser-framework stubs.
Advanced wire types/helpers remain owned by SPEC-009 in normal order. That spec
extends these shared foundations rather than replacing or duplicating them.

## Scope

### Included

| Direction | Message | Opcode | Implementation required |
| --- | --- | --- | --- |
| Client → login server | `CMD_AUTH_LOGON_CHALLENGE_Client` | `0x00` (`u8`) | Decode and encode |
| Client → login server | `CMD_AUTH_RECONNECT_CHALLENGE_Client` | `0x02` (`u8`) | Decode and encode |

- Hand-maintained Rust wire representations with distinct logon/reconnect
  variants. The payload layout may be shared.
- Byte-slice decoding of exactly one complete request, including its opcode;
  encoding of the same complete request; observable encoded length.
- Build/protocol validation, checked lengths, lossless metadata, and typed
  errors. Introduce shared checked byte helpers in `codec` and `thiserror` 2.x
  with implemented errors; no other new dependency is needed for this codec.

### Excluded

- Server challenge replies, proofs, realm lists, patch-transfer messages, and
  every world message or world framing rule.
- SRP calculations, checksums, randomness, encryption, compression, and
  selection of cryptographic dependencies.
- Sockets, asynchronous I/O, incremental stream buffering, session transitions,
  account lookup, authentication decisions, persistence, and server runtime.
- Account normalization, account eligibility rules, and support for other client
  builds or login protocol versions.

## Wire contract

### Field order and representation

Offsets start at the opcode. Both requests have the following layout; only the
opcode distinguishes them. This is a login-specific header, not a world packet
header.

| Offset | Width | Field | Representation |
| --- | --- | --- | --- |
| 0 | 1 | Opcode | `0x00` logon; `0x02` reconnect |
| 1 | 1 | Login protocol version | Exactly `0x08` for both requests |
| 2 | 2 | Body length `S` | Unsigned little-endian; bytes after this field |
| 4 | 4 | Game name | Exactly `57 6f 57 00` (`WoW\0`) |
| 8 | 1 | Major version | Exactly `3` |
| 9 | 1 | Minor version | Exactly `3` |
| 10 | 1 | Patch version | Exactly `5` |
| 11 | 2 | Client build | Unsigned little-endian `12340`, bytes `34 30` |
| 13 | 4 | Platform tag | Raw four-byte wire value, preserved exactly |
| 17 | 4 | Operating-system tag | Raw four-byte wire value, preserved exactly |
| 21 | 4 | Locale tag | Raw four-byte wire value, preserved exactly |
| 25 | 4 | UTC timezone offset | Signed little-endian `i32`, in minutes |
| 29 | 4 | Claimed client IPv4 address | Four address octets in network order |
| 33 | 1 | Account-name byte length `N` | Unsigned byte, not a character count |
| 34 | `N` | Account name | Length-prefixed UTF-8 bytes; no terminator |

Tag spelling and byte order must not be confused. Known examples are:

| Meaning | Wire bytes |
| --- | --- |
| x86 platform | `36 38 78 00` (`68x\0`) |
| PowerPC platform | `43 50 50 00` (`CPP\0`) |
| Windows | `6e 69 57 00` (`niW\0`) |
| Mac OS X | `58 53 4f 00` (`XSO\0`) |
| `enUS` locale | `53 55 6e 65` (`SUne`) |
| `ruRU` locale | `55 52 75 72` (`URur`) |

These tags correspond to little-endian encodings of the oracle's numeric tag
values. Representing them as raw bytes is acceptable. Known-value helpers must
not erase unrecognized values. No closed tag catalog is required by this spec.

The timezone offset is signed: `180` means UTC+3; `-300` means UTC-5. Preserve
all `i32` values without host-timezone conversion. Treat the claimed IPv4 field
as metadata, not proof of the socket peer's address.

### Length and conditional rules

- `S = 30 + N`; complete request length is `4 + S = 34 + N`.
- The four-byte opcode/protocol/length header is excluded from `S`.
- No optional fields, bitmask fields, padding, or alignment exist in these two
  layouts. Do not append a NUL byte to the account name.
- Wire length `N` permits `0..=255` UTF-8 bytes. Thus representable body lengths
  are `30..=285`, and complete lengths are `34..=289` bytes. Accept an empty
  string at the wire layer; it does not mean the account is eligible to log in.
- Measure names in UTF-8 bytes. Reject construction/encoding of names exceeding
  255 bytes; never truncate, wrap a cast, or truncate at a character boundary.
- Decode requires exactly one request. A short header/body is truncation;
  inconsistent `S` and `N` is a length error; bytes after a complete declared
  request are trailing-data error, not silently ignored. Concatenated requests
  must be split by the caller before using this decoder.
- Reject out-of-range `S` without allocating according to its untrusted value.
  A declared account name must stay within the declared body boundary.
- Encode derives both length fields from validated content. Callers must not
  supply independent, potentially inconsistent lengths.

### Unknown values and errors

- Any opcode other than `0x00` or `0x02` fails this challenge-request decoder
  with its raw opcode retained in the error. This does not classify other known
  login opcodes as undefined or implement their messages.
- Reject any protocol version other than `8`, any version/build tuple other
  than `(3, 3, 5, 12340)`, and a mismatched game-name constant. Do not select a
  different version-specific codec or silently rewrite these fields.
- Preserve every platform, OS, and locale tag byte, including unrecognized tags.
  Interpretation and runtime support decisions are separate from wire parsing.
- Reject invalid UTF-8 account bytes. Preserve valid bytes, including case and
  Unicode spelling; do not uppercase, trim, normalize, or enforce account
  creation/authentication policy in this codec. Embedded NUL is length-prefixed
  content, not a terminator; any account-policy rejection belongs elsewhere.
- Public failures are typed and distinguish truncation, unexpected opcode,
  unsupported protocol/client version, invalid game tag, inconsistent/invalid
  length, invalid UTF-8, excessive account byte length, and trailing data.
  Retain offending values or expected/actual lengths where applicable; exact
  Rust type names and error display strings are not prescribed.
- No malformed input may panic, read outside a supplied slice, or construct a
  trusted message before validation. Encoders likewise validate fallible input
  before returning encoded bytes. No production `unwrap`, `expect`, unchecked
  indexing, or unsafe code.

## Protocol boundary

These messages carry wire metadata and an unauthenticated account-name string.
Keep their representations and wire validation in `wrath-protocol`, independent
of application models.

Successful decoding establishes wire validity and the supported client tuple,
not account existence, canonical account identity, or authentication.
Conversions to application types, account policy, socket/session orchestration,
and account lookup are caller-owned and outside this spec.

## Acceptance tests

Test observable public codec behavior. Round trips supplement, but never replace,
the independent expected-byte checks below.

### Independent exact-byte fixtures

These are hand-constructed fixtures from the field table, not client captures
or bytes emitted by an oracle/local encoder. Whitespace only separates fields.
Record build, direction, opcode, source, and conditions with the tests.

**Fixture A — logon:** build 12340; client → server; opcode `0x00`; x86,
Windows, `enUS`, UTC offset `-300`, claimed IP `192.0.2.10`, account `TEST`.
`N = 4`, `S = 34` (`0x0022`), complete length `38`.

```text
00 08 22 00
57 6f 57 00
03 03 05 34 30
36 38 78 00
6e 69 57 00
53 55 6e 65
d4 fe ff ff
c0 00 02 0a
04 54 45 53 54
```

**Fixture B — reconnect:** build 12340; client → server; opcode `0x02`;
PowerPC, Mac OS X, `ruRU`, UTC offset `180`, claimed IP `203.0.113.7`, account
`ÉA` (`c3 89 41`). `N = 3` bytes, two Unicode scalar values; `S = 33`
(`0x0021`), complete length `37`.

```text
02 08 21 00
57 6f 57 00
03 03 05 34 30
43 50 50 00
58 53 4f 00
55 52 75 72
b4 00 00 00
cb 00 71 07
03 c3 89 41
```

For each fixture, separately assert decoded field values, variant/direction,
reported length, and encoding of an independently constructed message against
the literal bytes. Swapping only Fixture A's opcode to `0x02` must select the
reconnect variant without changing the payload or encoded length.

### Boundaries and failures

Exercise both variants, not only a shared private helper:

1. Every strict prefix of each fixture fails as truncated input; no prefix
   succeeds or panics. Both full fixtures succeed.
2. Check `N = 0`, `1`, `16`, `255`; independently assert `S = 30 + N` and total
   length `34 + N`. A 256-byte name fails construction/encoding. Include a valid
   multibyte name longer than 16 bytes to prevent an accidental 16-byte limit.
   These boundary fixtures test representation, not account eligibility.
3. Test `S` below `30`, above `285`, off by one in either direction, and a
   contradictory `N` within an otherwise complete declared body. Reject all.
4. Append a byte or second request to a valid fixture: reject trailing data.
5. Mutate opcode, protocol version, each version-tuple component, build, and
   each game-name byte separately. Assert the appropriate typed failure and
   retained offending value; include another known login opcode (`0x01`).
6. Use invalid UTF-8 account bytes with otherwise correct lengths: reject.
   Preserve valid lowercase/mixed-case names, Unicode bytes, and embedded NUL;
   no normalization or C-string truncation occurs.
7. Check timezone offsets `0`, positive/negative values, `i32::MIN`, and
   `i32::MAX`; assert exact signed little-endian bytes. Check non-palindromic
   IPv4 octets to expose accidental address-byte reversal.
8. Replace each metadata tag with an unrecognized four-byte value. Decode and
   encode must preserve it exactly, never substitute a default enum variant.

### Oracle comparison and completion gate

- Compare the two independent fixtures against inspected `wow_login_messages`
  protocol-version-8 client dispatch and corresponding encoders/decoders, using
  known tags. Record the commands/reproducer and results during implementation.
  Do not introduce an oracle as a production dependency or require ignored
  checkouts for normal `cargo test` execution.
- Cross-check offsets, body-length exclusion, and shared request layout against
  AzerothCore's packed challenge struct, `ReadHandler`, `HandleLogonChallenge`,
  and `HandleReconnectChallenge`.
- Do not require agreement with permissive or policy-specific oracle behavior
  on malformed packets, unknown tags, or synthetic account-length boundaries.
  Preserve a minimal reproducer if valid fixture behavior disagrees; resolve
  the discrepancy before declaring this spec implemented.
- Apply the binding architecture and shared foundations. Run architecture and
  fixed-target tests alongside focused codec tests; use `make check` for the
  full gate.
- Run focused codec tests, `cargo +nightly fmt --all --check`,
  `cargo clippy --all-targets --all-features -- -D warnings`,
  `cargo test --all-features`, and
  `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features`.
- Move this spec to `specs/implemented/` only after implementation and acceptance
  tests pass. Drafting this document does not implement protocol behavior.

## Property-test tooling at first actual use

Follow current AGENTS.md: use labeled table-driven cases and proptest where
relevant. SPEC-001's first decoder properties introduce proptest1.12 dev-only,
default-features=false/features=[std], alongside thiserror2 for real errors.
Update exact development-dependency guard and wrong-kind/version/feature/default
regressions together; do not weaken authoritative lint/tooling policy. No live
manifest/dependency change is made during research. [Review and test scope](../../docs/evidence/spec-001-009-readiness.md)
cover arbitrary bytes, structured valid requests and targeted length mutations;
independent fixtures/prefix tables/named regressions remain mandatory.

## Native corroboration and saved boundary cases

[Identity-verified original PackLogon008CCE00..008CCEDB](../../docs/evidence/login-native-12340.md)
corroborates field order, byte-count account and body-size backfill. Existing
mandatory two-source findings remain below. [Saved additional boundaries](../../tests/fixtures/spec_001/native-cases.md)
cover empty account, embeddedNUL and byte-count255; [original dossier](../../tests/fixtures/spec_001/README.md)
retains independent request and malformed literals. Native UI normalization/account
policy does not replace this spec's raw UTF8 byte-preserving codec contract.

## Implementation record

Implemented public API: `login::messages::challenge_request::{CmsgChallengeRequest,
ChallengeData, ChallengeMetadata, ChallengeError}`. Shared checked reader/writer
and typed errors live in `codec`. Public exact-byte tests cover fixtures
`S001-LOGON-A`, `S001-RECONNECT-B`, `S001-BAD-PROTOCOL`,
`S001-BAD-NAME-LENGTH`, `S001-BAD-UTF8`, `S001-TRAILING`,
`L001-LOGON-EMPTY`, `L001-RECONNECT-NUL`, and `L001-LOGON-MAX`, plus all-prefix,
length, metadata, UTF-8, and property regressions in `tests/spec_001.rs`.

Manual implementation review reconfirmed wow_messages commit
`c649e09477528a36472f8c05baff60c0fc7db4d6` and AzerothCore commit
`015976f5298ad374c4e6f8a8d22665946cb4ec32`. The former's logon and reconnect
`read_inner`, `write_into_vec`, `size`, `.wowm` declarations, and protocol-8
client dispatch agree on the shared field order, IPv4 octets, and opcodes. Its
readers ignore `size`/game-name validation, closed tag enums reject unknown
bytes, and writers narrow name lengths unchecked; these are not adopted. The
latter's packed `AUTH_LOGON_CHALLENGE_C`, `AuthSession::ReadHandler`,
`HandleLogonChallenge`, and `HandleReconnectChallenge` confirm header/body
size coverage and `S = 30 + N` for both paths. Its 16-byte accepted-name cap
is server policy, not codec validity. Independent fixtures were hand-derived,
not emitted by either oracle. Original-client `PackLogon` corroboration is
recorded in [native evidence](../../docs/evidence/login-native-12340.md).

A temporary offline scratch crate compared both independent literals with the
pinned wow_messages public `Message::write` encoder and protocol-8
`ClientOpcodeMessage::read` dispatch/decoder. It constructed each oracle message
using the fixture's known tags, version/build, timezone, IP, and name. Command:
`CARGO_TARGET_DIR=/tmp/wow-login-oracle-target cargo run --manifest-path /tmp/wow-login-oracle-check/Cargo.toml --offline`.
Result: both oracle encodings matched the literal arrays byte-for-byte, and both
decoded oracle values matched every expected field and opcode variant. The
scratch crate is outside this repository and is not a test/build dependency.

Local results: all 19 SPEC-001 public codec tests, target test, and 13
architecture tests pass. `make check` passes nightly formatting, all-target /
all-feature Clippy, all tests/doctests, and warning-denied rustdoc. The manifest
guard parsing issue was fixed by using `toml::from_str` for complete TOML
documents; no lint or guard was weakened. Hosted CI has not been run. Fuzz
infrastructure is absent; property tests do not claim fuzz assurance.

## References

Inspected read-only local snapshots, identified by their actual Git revisions:

### gtker/wow_messages oracle (local matrizaev fork)

Revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Paths below are relative to `.upstream/wow_messages/`.

- `wow_message_parser/wowm/login/cmd_auth_logon/challenge_client.wowm`:
  `ProtocolVersion::EIGHT` documents build 12340 for both login and reconnect;
  request declaration and independent older-build test layout.
- `wow_message_parser/wowm/login/cmd_auth_reconnect/challenge_client.wowm`:
  reconnect declaration and one-/sixteen-byte-name fixtures. Its examples are
  build 5875, not build-12340 compatibility captures.
- `wow_message_parser/wowm/login/challenge_client_commons.wowm`:
  version structure and numeric platform/OS/locale tag meanings.
- `wow_login_messages/src/logon/all/cmd_auth_logon_challenge_client.rs` and
  `wow_login_messages/src/logon/all/cmd_auth_reconnect_challenge_client.rs`:
  `read_inner`, `write_into_vec`, `size`, and `test` modules.
- `wow_login_messages/src/logon/all/version.rs`: five-byte version codec.
- `wow_login_messages/src/logon/version_8/opcodes.rs`:
  `ClientOpcodeMessage` dispatch for `0x00` and `0x02`.
- `examples/wrath_server/src/auth.rs`: `handle` requires protocol version eight
  for both initial request variants.

Observed caveats: generated readers consume but do not validate `size` or
`game_name`; generated tag enums reject unrecognized values; name writing casts
length to `u8` without enforcing its bound. This spec deliberately requires
checked lengths/constants and lossless metadata instead. Oracle comments about
16 UTF-8 characters describe real-client account entry, not a 16-byte wire
field. Reconnect fixture comments also contain incorrect size/length labels;
actual bytes and field arithmetic take precedence.

### AzerothCore

Revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Path relative to `.upstream/azerothcore-wotlk/`:

- `src/server/apps/authserver/Server/AuthSession.cpp`:
  `eAuthCmd`, packed `AUTH_LOGON_CHALLENGE_C` (lines 37–71),
  `AuthSession::InitHandlers` (lines 122–135), `AuthSession::ReadHandler`
  (lines 219–274), `AuthSession::HandleLogonChallenge` (lines 284–316), and
  `AuthSession::HandleReconnectChallenge` (lines 621–653).

The packed struct establishes the same byte order for both messages. Both
handlers require the account byte length to equal the declared body size minus
30; the read handler adds the four-byte initial header to that size. OS/locale
reversal corroborates the tag order. Its `error` field name at offset 1 is not
proof that this client byte is a server-result discriminant.

AzerothCore additionally caps accepted challenges at
`sizeof(AUTH_LOGON_CHALLENGE_C) + 16` (51 total bytes in this snapshot). That is
its server acceptance restriction, not the capacity of the `u8` account byte
length. Do not copy it into this wire codec or claim the larger synthetic
fixtures authenticate against AzerothCore.
