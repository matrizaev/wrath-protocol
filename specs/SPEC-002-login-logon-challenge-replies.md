# SPEC-002: Login logon challenge replies

Status: active; unimplemented.

**Planning/evidence status:** reviewed native wire contract and independent
fixture matrix; implementation not started. See [native evidence](../docs/evidence/login-native-12340.md).

Prerequisites: [SPEC-001](implemented/SPEC-001-login-challenge-requests.md). Numeric implementation order still applies.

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

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- The reply begins with opcode 0x00, the one-byte protocol/reserved field, and a one-byte LoginResult. Success carries B[32], generator byte count and bytes, prime byte count and bytes, salt[32], CRC salt[16], and a u8 security bitmask.
- PIN (0x01) adds u32 grid seed and salt[16]; MATRIX_CARD (0x02) adds four u8 parameters and u64 seed; AUTHENTICATOR (0x04) adds u8 required. Extensions follow that order and coexist. Failure does not consume the success tail.
- Keep the wire codec separate from SRP parameter acceptance and credential policy. Preserve representable parameter arrays; validate lengths and native-client bounds from evidence rather than assuming the usual generator 7 or a fixed parameter length.
- Reserved octet must be00. Result00 alone selects success; all raw nonzero result octets select three-byte failure. Preserve raw result values. Upper security bitsF8 select no tail in original native reader and must survive. Selected matrix challenge_count must be nonzero; other matrix octets remain raw. G/P counts independently0..255 are structural; crypto acceptance is separate.
- Admit operational failure result 0x19 (`WOW_FAIL_UNLOCKABLE_LOCK`) as the three-byte reply `00 00 19`; the reference protocol-8 result catalog is incomplete. Derive known security presence bits from independent selected records; never copy reference `clear_*` methods using `reverse_bits()`, which destroy other bits and can leave selected tails inconsistent. See [ORACLE-002](KNOWN-ORACLE-BUGS.md#oracle-002-challenge-result-catalog-and-security-state).

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Independent failure fixture: complete server reply 00 00 08 means FAIL_DB_BUSY with no success tail (3 bytes). Reject a success tail appended to that failure.
- Build success fixtures for security masks 0 through 7; assign visibly different PIN, matrix, and authenticator bytes so incorrect extension order cannot round-trip unnoticed.
- Exercise truncated public key/prime/salt, count overflow on encode, and unknown security bits. Compare failure and mixed-security cases with AuthSession, noting extensions it does not implement.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

[Tracked byte dossier](../tests/fixtures/spec_002/README.md) and
[native boundary cases](../tests/fixtures/spec_002/native-cases.md) fix offsets,
all mask combinations/high bits, all-result shape rule, parameter0/33/255,
reserved/matrix constraints and independent expectations. Original
CmdAuthLogonChallenge008CC3E0..008CC794 closes AC's unexercised PIN/matrix gap;
[native dossier](../docs/evidence/login-native-12340.md) records instructions,
verified executable identity and precise source differences. No codec tests or
native execution/capture are claimed.

Additional source-entry locations:

- `src/server/apps/authserver/Server/AuthSession.cpp: HandleLogonChallenge`

Before implementation, inspect matching source declarations, Rust codecs/manual
helpers and tests plus AzerothCore readers/writers; freeze reviewed field
tables and independent expected bytes. Resolve every blocker and native-build
discrepancy. Do not declare coverage from round trips or opaque forwarding.
Run all project quality gates, update coverage/fixture statuses, then move only
this completed active spec to `implemented/`.

## Source-layout candidate appendix

Field order below is a research baseline, not an unchecked adoption of oracle
behavior. Scalars are little-endian unless framing/field evidence says
otherwise. `mask predicate` retains the source selector names; review whether
it tests any/all bits and its branch precedence. Optional tails and self-size
coverage require field-specific review. Specialized types and nested records
are indexed in [WIRE-TYPES.md](WIRE-TYPES.md). Source constants/ranges are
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
