# SPEC-003: Login logon proofs, results and login survey

Status: unimplemented.

**Planning/evidence status:** native wire contracts and independent fixtures
reviewed; implementation not started. [Native evidence](../docs/evidence/login-native-12340.md).

Prerequisites: [SPEC-002](implemented/SPEC-002-login-logon-challenge-replies.md). Numeric implementation order still applies.

## Goal

Represent protocol-8 client proofs and server proof results without performing account or credential policy in codecs.

## Scope

| Direction | Login message | Opcode |
| --- | --- | --- |
| C→S | `CMD_AUTH_LOGON_PROOF_Client` | `0x01` |
| S→C | `CMD_AUTH_LOGON_PROOF_Server` | `0x01` |
| C→S | `CMD_SURVEY_RESULT` | `0x04` |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Client opcode 0x01 carries A[32], M1[20], integrity hash[20], u8 telemetry count, 30-byte telemetry records (u16, u32, bytes[4], proof[20]), and the u8 security mask.
- PIN adds salt[16] and hash[20]; matrix adds proof[20]; authenticator adds u8-counted raw bytes, including NUL/non-UTF8. Combined bits independently append PIN→matrix→token; upper bits select no tail and survive. Complete client length75+30*K+36*PIN+20*MATRIX+(1+token_bytes)*AUTH; K/token0..255.
- Server result0 carries M2[20], raw account flags:u32, survey ID:u32, logon flags:u16 (complete32). Result4 alone carries raw flags:u16 (complete4); all other raw nonzero results carry no tail (complete2). Original native selector overrides universal reference padding. No optional-tail/buffer-length/EOF heuristic.
- Native client survey04 carries survey ID:u32, raw error:u8, report length:u16, exact binary report bytes; complete8+N, N0..65535. Original SendSurveyData/SendSurveyFailed prove target applicability despite gtker's protocol3-only export and missing AC handler. Report generation/content interpretation remains caller-owned.
- Account flags are a true mask; preserve unknown bits. Codec validity does not imply that a proof is cryptographically correct or that an authenticator token is acceptable.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Independent native failure01 08 is complete2;01 04 34 12 is result4/flags1234 complete4. Padded01 09 00 00 is trailing at2 in exact mode; prefix consumes2. Test all nonzero result octets against this fixed rule.
- Use two telemetry records with asymmetric values; independently check 30 bytes per record and count derivation.
- Test each security bit and every combination, empty/maximal length-prefixed token, multibyte token byte count, missing conditional data, and excessive telemetry/token lengths.

## Reviewed native evidence and completion gate

[Fixture dossier](../tests/fixtures/spec_003/README.md) and
[full branch/count cases](../tests/fixtures/spec_003/native-cases.md) fix literal
read/write/length/error expectations. Original ProveVersion008CE720..008CED10
confirms telemetry30/independent tails; CmdAuthLogonProof008CC7A0..008CC978
settles result4-specific flags. Native survey writers008CDB90/008CDD00 settle
opcode04. [Tracked evidence](../docs/evidence/login-native-12340.md) records both
mandatory pins/functions, native hash/instructions and missing-source paths.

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
