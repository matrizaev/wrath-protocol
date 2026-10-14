# SPEC-003: Login logon proofs and results

Status: unimplemented.

**Planning/evidence status:** source-backed candidate contracts and explicit
blocking research obligations; not a claim of completed compatibility.

Prerequisites: [SPEC-002](SPEC-002-login-logon-challenge-replies.md). Numeric implementation order still applies.

## Goal

Represent protocol-8 client proofs and server proof results without performing account or credential policy in codecs.

## Scope

| Direction | Login message | Opcode |
| --- | --- | --- |
| C→S | `CMD_AUTH_LOGON_PROOF_Client` | `0x01` |
| S→C | `CMD_AUTH_LOGON_PROOF_Server` | `0x01` |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Client opcode 0x01 carries A[32], M1[20], integrity hash[20], u8 telemetry count, 30-byte telemetry records (u16, u32, bytes[4], proof[20]), and the u8 security mask.
- PIN adds salt[16] and hash[20]; matrix adds proof[20]; authenticator adds a byte-length-prefixed string. Combined flags append all indicated blocks in wire order; do not treat them as mutually exclusive.
- Server opcode 0x01 carries u8 result. Success carries M2[20], raw u32 account flags, u32 survey ID, and a u16 field; failure carries a u16 reserved field in protocol 8. Review reserved-field and result behavior before making zero a decoding restriction.
- Account flags are a true mask; preserve unknown bits. Codec validity does not imply that a proof is cryptographically correct or that an authenticator token is acceptable.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Independent complete failure fixture: 01 08 00 00 is FAIL_DB_BUSY with the protocol-8 two-byte failure tail (4 bytes), not the older two-byte packet.
- Use two telemetry records with asymmetric values; independently check 30 bytes per record and count derivation.
- Test each security bit and every combination, empty/maximal length-prefixed token, multibyte token byte count, missing conditional data, and excessive telemetry/token lengths.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `src/server/apps/authserver/Server/AuthSession.cpp: AUTH_LOGON_PROOF_C, AUTH_LOGON_PROOF_S, HandleLogonProof`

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

### `CMD_AUTH_LOGON_PROOF_Client` (C→S declaration)

Definition: `wow_message_parser/wowm/login/cmd_auth_logon/proof_client.wowm:365–390`.

Rust codec/re-export: `wow_login_messages/src/logon/version_8/cmd_auth_logon_proof_client.rs`.

Attached source fixture cases: 4; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
client_public_key: u8[32]
client_proof: u8[20]
crc_hash: u8[20]
number_of_telemetry_keys: u8; count/length for telemetry_keys
telemetry_keys: TelemetryKey[number_of_telemetry_keys]
security_flag: SecurityFlag<u8; mask>
if mask predicate(security_flag; PIN):
    pin_salt: u8[16]
    pin_hash: u8[20]
if mask predicate(security_flag; MATRIX_CARD):
    matrix_card_proof: u8[20]
if mask predicate(security_flag; AUTHENTICATOR):
    authenticator: String<u8 byte length>
```

### `CMD_AUTH_LOGON_PROOF_Server` (S→C declaration)

Definition: `wow_message_parser/wowm/login/cmd_auth_logon/proof_server.wowm:61–73`.

Rust codec/re-export: `wow_login_messages/src/logon/version_8/cmd_auth_logon_proof_server.rs`.

Attached source fixture cases: 2; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
result: LoginResult<u8; numeric catalog>
if selector(result; SUCCESS):
    server_proof: u8[20]
    account_flag: AccountFlag<u32; mask>
    hardware_survey_id: u32
    unknown: u16
else if selector(result; FAIL_UNKNOWN0, FAIL_UNKNOWN1, FAIL_BANNED, FAIL_UNKNOWN_ACCOUNT, FAIL_INCORRECT_PASSWORD, FAIL_ALREADY_ONLINE, FAIL_NO_TIME, FAIL_DB_BUSY, FAIL_VERSION_INVALID, LOGIN_DOWNLOAD_FILE, FAIL_INVALID_SERVER, FAIL_SUSPENDED, FAIL_NO_ACCESS, SUCCESS_SURVEY, FAIL_PARENTALCONTROL, FAIL_LOCKED_ENFORCED):
    padding: u16; reference constant 0
```
