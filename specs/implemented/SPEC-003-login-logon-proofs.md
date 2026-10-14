# SPEC-003: Login logon proofs, results and login survey

Status: implemented; codecs, public byte tests and local quality gates pass.

**Evidence status:** native wire contracts, independent fixtures, and two-source
comparison reviewed. [Native evidence](../../docs/evidence/login-native-12340.md).

Prerequisites: [SPEC-002](SPEC-002-login-logon-challenge-replies.md). Numeric implementation order still applies.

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

The [shared contract](../CONTRACT.md) is normative for validation, unknown values,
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

Apply the per-message/direction matrix in [CONTRACT.md](../CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Independent native failure01 08 is complete2;01 04 34 12 is result4/flags1234 complete4. Padded01 09 00 00 is trailing at2 in exact mode; prefix consumes2. Test all nonzero result octets against this fixed rule.
- Use two telemetry records with asymmetric values; independently check 30 bytes per record and count derivation.
- Test each security bit and every combination, empty/maximal length-prefixed token, multibyte token byte count, missing conditional data, and excessive telemetry/token lengths.
- Run every strict server fixture prefix through both complete and prefix decoders; require typed truncation. Check wrong opcode and concatenate each 32/4/2-byte server shape with a following packet; assert consumed length and unchanged remainder.

## Reviewed native evidence and completion gate

[Fixture dossier](../../tests/fixtures/spec_003/README.md) and
[full branch/count cases](../../tests/fixtures/spec_003/native-cases.md) fix literal
read/write/length/error expectations. Original ProveVersion008CE720..008CED10
confirms telemetry30/independent tails; CmdAuthLogonProof008CC7A0..008CC978
settles result4-specific flags. Native survey writers008CDB90/008CDD00 settle
opcode04. [Tracked evidence](../../docs/evidence/login-native-12340.md) records both
mandatory pins/functions, native hash/instructions and missing-source paths.

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](../COVERAGE.md); registration status is not a wire-validity rule.

## Implementation and two-source review record

Reviewed `wow_messages` fork `c649e09477528a36472f8c05baff60c0fc7db4d6`:
`proof_client.wowm:365–390`, `proof_server.wowm:61–73`, and matching protocol-8
`cmd_auth_logon_proof_{client,server}.rs::{read_inner,write_into_vec,size}`.
`version_2/telemetry_key.rs::{read,write_into_vec}` confirms wire record order
u16LE/u32LE/raw[4]/proof[20], total30 bytes. Client paths agree on fixed fields,
all independent security bits, and PIN→matrix→token order. The reference client
reader allocates from K before feasibility, decodes authenticator bytes as
UTF-8, and writes a byte count from `String`; local code checks K*30 before
reserve/loop and represents authenticator as binary octets. Reference proof
reply writer emits u16 padding for every failure and uses a closed result
catalog; neither behavior is copied. Its success field order and widths agree.
Attached reference tests were inspected, but are not independent local fixtures.

The protocol-3 `survey_result.wowm` and matching version-3
`cmd_survey_result.rs::{read_inner,write_into_vec,size,tests}` were inspected.
They establish a counted u32/u8/u16/data candidate only, not protocol-8
applicability. The reference writer narrows data length and reader allocates
before proving bytes exist. No protocol-8 survey codec/export exists.

Reviewed AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`:
`AuthSession.cpp::{AUTH_LOGON_PROOF_C,AUTH_LOGON_PROOF_S,ReadHandler,
HandleLogonProof}`. Success writer emits the 32-byte shape; both padded
failure paths emit result04 with u16 flags, while version-invalid result09 emits
only opcode/result. These exercised branches do not establish the original
native boundary; its disassembly remains authoritative. Its client receive
struct/read-size is fixed at75 and does not consume K telemetry records or PIN/
matrix tails; its TOTP path reads a counted token after that fixed struct. These
paths do not establish optional branches. AzerothCore has no survey04 handler;
this absence is not treated as exclusion or agreement. Original native
`ProveVersion008CE720..008CED10`, `CmdAuthLogonProof008CC7A0..008CC978`, and
`SendSurveyData008CDB90..008CDCFB` / `SendSurveyFailed008CDD00..008CDE54`
resolve these gaps and the result-specific boundary. No native execution or
capture is claimed.

Independent fixture IDs are exercised in `tests/spec_003.rs`: all eight
`L003-PROOF-MASK-*`, `L003-PROOF-MIN/MAX`, `L003-PROOF-UPPER/ALL-UPPER`,
`L003-TOKEN-EMPTY/UTF8`, `L003-KEYS-SHORT`, `L003-TOKEN-SHORT`, all listed
`L003-SERVER-*`, both `LOGON-VERSION-FAIL-*`, and `L003-SURVEY-*`. Tests compare
independently built public values against literal files, assert exact lengths,
strict-prefix truncation in both server decoders, trailing bytes, K/token/report
boundaries, all raw nonzero result octets, 32/4/2-byte prefix consumption and
remainder preservation, and
arbitrary plus structured inputs. Decode uses the shared checked reader and
writer; `Reader::position` was added for the required result-prefix API.

Fuzz infrastructure remains absent; arbitrary-input property tests do not
claim fuzz assurance. Local completion checks and outcomes are recorded in
`docs/bootstrap.md`. No dependency or tooling policy changed.

## Source-layout candidate appendix

Field order below is a research baseline, not an unchecked adoption of oracle
behavior. Scalars are little-endian unless framing/field evidence says
otherwise. `mask predicate` retains the source selector names; review whether
it tests any/all bits and its branch precedence. Optional tails and self-size
coverage require field-specific review. Specialized types and nested records
are indexed in [WIRE-TYPES.md](../WIRE-TYPES.md). Source constants/ranges are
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
