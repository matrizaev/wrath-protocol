# SPEC-002: Login logon challenge replies

Status: implemented; server logon challenge reply codec and acceptance tests
pass local quality gates.

**Evidence status:** both reference sources and original build-12340 instructions
reviewed; independent fixture matrix implemented in public codec tests. See
[native evidence](../../docs/evidence/login-native-12340.md).

Prerequisites: [SPEC-001](SPEC-001-login-challenge-requests.md).
Numeric implementation order still applies.

## Goal

Encode and decode protocol-8 server challenge success and every failure result, including combined security extensions.

## Scope

| Direction | Login message | Opcode |
| --- | --- | --- |
| S→C | `CMD_AUTH_LOGON_CHALLENGE_Server` | `0x00` |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](../CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- The reply begins with opcode 0x00, the one-byte protocol/reserved field, and a one-byte LoginResult. Success carries B[32], generator byte count and bytes, prime byte count and bytes, salt[32], CRC salt[16], and a u8 security bitmask.
- PIN (0x01) adds u32 grid seed and salt[16]; MATRIX_CARD (0x02) adds four u8 parameters and u64 seed; AUTHENTICATOR (0x04) adds u8 required. Extensions follow that order and coexist. Failure does not consume the success tail.
- Keep the wire codec separate from SRP parameter acceptance and credential policy. Preserve representable parameter arrays; validate lengths and native-client bounds from evidence rather than assuming the usual generator 7 or a fixed parameter length.
- Reserved octet must be00. Result00 alone selects success; all raw nonzero result octets select three-byte failure. Preserve raw result values. Upper security bitsF8 select no tail in original native reader and must survive. Selected matrix challenge_count must be nonzero; other matrix octets remain raw. G/P counts independently0..255 are structural; crypto acceptance is separate.
- Admit operational failure result 0x19 (`WOW_FAIL_UNLOCKABLE_LOCK`) as the three-byte reply `00 00 19`; the reference protocol-8 result catalog is incomplete. Derive known security presence bits from independent selected records; never copy reference `clear_*` methods using `reverse_bits()`, which destroy other bits and can leave selected tails inconsistent. See [ORACLE-002](../KNOWN-ORACLE-BUGS.md#oracle-002-challenge-result-catalog-and-security-state).

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](../CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Independent failure fixture: complete server reply 00 00 08 means FAIL_DB_BUSY with no success tail (3 bytes). Reject a success tail appended to that failure.
- Build success fixtures for security masks 0 through 7; assign visibly different PIN, matrix, and authenticator bytes so incorrect extension order cannot round-trip unnoticed.
- Exercise truncated public key/prime/salt, count overflow on encode, and unknown security bits. Compare failure and mixed-security cases with AuthSession, noting extensions it does not implement.

## Evidence and completion record

Pinned wow_messages fork revision:
`c649e09477528a36472f8c05baff60c0fc7db4d6`. Pinned AzerothCore revision:
`015976f5298ad374c4e6f8a8d22665946cb4ec32`. Paths in source notes are relative
to the corresponding reference checkout. Opcode registration/body-use locators
appear in [COVERAGE.md](../COVERAGE.md); registration is not wire validity.

Mandatory two-source comparison reviewed:

- wow_messages `wow_message_parser/wowm/login/cmd_auth_logon/challenge_server.wowm:300–343` and `wow_login_messages/src/logon/version_8/cmd_auth_logon_challenge_server.rs::{write_into_vec,read_inner,size}` plus `version_8/security_flag.rs` and seven attached test cases. Field order, independent PIN/matrix/authenticator predicates, LE scalar encodings and block sizes match the selected contract. Reader ignores reserved byte, closed result conversion rejects operational result `0x19`, count writes narrow with `as u8`, and `reverse_bits()` clear helpers corrupt independent mask state; none are copied.
- AzerothCore `AuthSession::LogonChallengeCallback` (`AuthSession.cpp:318–454`), `AuthSession::HandleLogonChallenge` (`:284–316`), `AuthCodes.h:29–59`, and `ByteBuffer.h::append`, integer operators, array append. Server writes opcode/reserved/result, three-byte failures, B/G/P/salt/version challenge/security, with independent optional blocks in reviewed order. Callback emits `WOW_FAIL_UNLOCKABLE_LOCK=0x19`; its current assignment exercises only masks0/4, so AC's PIN/matrix branch serializers are not claimed as all-mask operational evidence. AC failure policy and zero placeholder extension values are not adopted.
- Identity-verified original client `CmdAuthLogonChallenge` at VA `008CC3E0..008CC794` resolves reserved00, every nonzero result as three-byte failure, G/P structural counts0..255, independent mask blocks/high-bit preservation, and selected matrix count nonzero. Later SRP checks are outside this packet codec. [Native dossier](../../docs/evidence/login-native-12340.md) records instructions, artifact identity and remaining evidence limits; executable was inspected, not run.

The [tracked byte dossier](../../tests/fixtures/spec_002/README.md) and
[native boundary cases](../../tests/fixtures/spec_002/native-cases.md) provide
independent expected bytes and IDs. `tests/spec_002.rs` tests all eight masks,
result `0x19`, every nonzero result shape, high security bits, raw authenticator,
parameter counts0/33/255, matrix count boundaries, reserved/opcode errors,
truncation, trailing data, constructor overflow, and arbitrary input. ORACLE-002
regressions `CHALLENGE-FAIL-UNLOCKABLE` and `CHALLENGE-MASK-0` through
`CHALLENGE-MASK-7` are covered by public codec tests. No native execution,
capture, or fuzz assurance is claimed; fuzz infrastructure is absent.

`LogonChallengeError::FailureResult` preserves the shared
`LoginResultError::NotFailure` source at the packet boundary; all other packet
errors retain the reviewed typed distinctions. Decode validates borrowed
regions before allocating owned parameter vectors. Encode computes checked size
and reserves output before writing.

Public API: `login::messages::logon_challenge_reply` exposes the complete
server-to-client reply codec. The similarly named request codec lives at
`login::messages::challenge_request`; direction and full module names distinguish
the two opcode-`0x00` layouts.

Local checks passed: focused `cargo test --test spec_002`, architecture/target
checks, nightly format check, all-target/all-feature Clippy, all-feature tests
including doctests, warning-denied rustdoc, and `make check`. Hosted CI execution
is not claimed.

## Source-layout candidate appendix

Field order below is a research baseline, not an unchecked adoption of oracle
behavior. Scalars are little-endian unless framing/field evidence says
otherwise. `mask predicate` retains the source selector names; review whether
it tests any/all bits and its branch precedence. Optional tails and self-size
coverage require field-specific review. Specialized types and nested records
are indexed in [WIRE-TYPES.md](../WIRE-TYPES.md). Source constants/ranges are
observations, not automatically valid input restrictions.

### `CMD_AUTH_LOGON_CHALLENGE_Server` (S→C declaration)

Definition: `wow_message_parser/wowm/login/cmd_auth_logon/challenge_server.wowm:300–343`.

Rust codec/re-export: `wow_login_messages/src/logon/version_8/cmd_auth_logon_challenge_server.rs`.

Attached source fixture cases: 7; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
protocol_version: u8; reference constant 0
result: LoginResult<u8; numeric catalog>
if selector(result; SUCCESS):
    server_public_key: u8[32]
    generator_length: u8; count/length for generator
    generator: u8[generator_length]
    large_safe_prime_length: u8; count/length for large_safe_prime; reference range 0..32 (review)
    large_safe_prime: u8[large_safe_prime_length]
    salt: u8[32]
    crc_salt: u8[16]
    security_flag: SecurityFlag<u8; mask>
    if mask predicate(security_flag; PIN):
        pin_grid_seed: u32
        pin_salt: u8[16]
    if mask predicate(security_flag; MATRIX_CARD):
        width: u8
        height: u8
        digit_count: u8
        challenge_count: u8
        seed: u64
    if mask predicate(security_flag; AUTHENTICATOR):
        required: u8
```
