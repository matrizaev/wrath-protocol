# SPEC-004: Login reconnect replies and proofs

Status: implemented.

Native wire contracts and independent fixtures reviewed. [Native evidence](../../docs/evidence/login-native-12340.md).

Prerequisite: [SPEC-003](SPEC-003-login-logon-proofs.md). Numeric implementation order remains.

## Goal

Complete the reconnect exchange after the request codecs in SPEC-001.

## Scope

| Direction | Login message | Opcode |
| --- | --- | --- |
| S→C | `CMD_AUTH_RECONNECT_CHALLENGE_Server` | `0x02` |
| C→S | `CMD_AUTH_RECONNECT_PROOF_Client` | `0x03` |
| S→C | `CMD_AUTH_RECONNECT_PROOF_Server` | `0x03` |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](../CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Server challenge opcode 0x02 carries u8 result; success appends challenge[16] and checksum salt[16]. Failure has no success tail.
- Client proof03 carries client challenge[16], proof[20], checksum[20], u8 K, then K30-byte telemetry records identical to SPEC-003; complete58+30*K, K0..255. Original native nonzero branch overrides reference constant0 and AC fixed receive struct.
- Server proof03 carries raw result:u8; only result0 appends flags:u16 (complete4). Every failure, even result4, has no tail (complete2). Preserve arbitrary flags; no M2 or unconditional padding.
- Preserve unauthenticated wire values. Reconnect proof calculation/verification and session-key lifetime belong to the crypto boundary and caller respectively.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](../CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Independent complete success proof result: 03 00 00 00 (4 bytes). Independent banned challenge reply: 02 03 (2 bytes).
- Use distinct 16/20-byte arrays to prove field boundaries; assert the client proof is 58 bytes including opcode when key count is zero.
- Test success/failure tails, every strict prefix, K0/2/255 and constructor256; native03 09 is complete2, padded03 09 00 00 trails at2 in exact mode. Successful03 00 without flags truncates. No EOF/buffer-length fallback.

## Reviewed native evidence and completion gate

[Fixture dossier](../../tests/fixtures/spec_004/README.md) and
[branch/count cases](../../tests/fixtures/spec_004/native-cases.md) fix literal
expectations. Original CmdAuthReconnectChallenge008CC980 and
CmdAuthReconnectProof008CCA50 distinguish result-selected boundaries;
ProveVersion reconnect branchEB77..EC30 emits nonzero telemetry records.
[Native dossier](../../docs/evidence/login-native-12340.md) records verified hash,
precise instructions and both mandatory source findings. Native parser's buggy
feasibility prechecks do not determine correct library stream thresholds.

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](../COVERAGE.md); registration status is not a wire-validity rule.

Two-source implementation review also inspected AzerothCore
`src/server/apps/authserver/Server/AuthSession.cpp` at `InitHandlers`,
`ReadHandler`, `HandleReconnectChallenge`, `ReconnectChallengeCallback`, and
`HandleReconnectProof`; comparisons and native overrides are recorded below.

## Implementation evidence and verification

Reviewed pinned wow_messages sources directly: challenge declaration and
version-8 `read_inner`/`write_into_vec`/`size`/tests;
version-2 proof-client `read_inner`/writer/size/tests; version-8 proof-server
reader/writer/size/tests. They confirm conditional challenge arrays and field
widths, but their closed result enum, fixed-zero client count, and unconditional
server padding do not represent native build-12340 behavior.

Reviewed pinned AzerothCore `AuthSession.cpp` directly: `InitHandlers`/`ReadHandler`,
`HandleReconnectChallenge`/`ReconnectChallengeCallback`, and
`HandleReconnectProof`. It writes challenge success as 34 bytes, accepts the
fixed zero-key client proof shape operationally, and writes proof success as
four bytes and version failure as two. That fixed client struct does not
establish absence of nonzero native keys. Original build-12340 instructions in
the linked dossier close both differences: challenge reads arrays only on
success, reconnect proof reads flags only on success, and `ProveVersion` emits
K 30-byte records. No unresolved wire-layout or direction blocker remains.

Public integration tests in `tests/spec_004.rs` exercise independent
`L004-*` fixtures, READ/independent WRITE/LENGTH, every strict prefix for
representative packets including K=255, trailing data, failures 03/04/09/19/FF,
K=0/2/255 and constructor 256, short counted records, opposite-direction
layouts, success-branch trailing rejection, redacted Debug, arbitrary bytes and
all structured count values. Exact
native failure09 and padded trailing regression both pass. Fuzz infrastructure
remains absent; property tests are not fuzz assurance.

Validation: `cargo test --test spec_004` (11 tests),
`cargo test --test architecture --test target`, and full `make check` passed.
No commits, reference changes, private dependency APIs or later-spec implementation.

## Source-layout candidate appendix

Field order below is a research baseline, not an unchecked adoption of oracle
behavior. Scalars are little-endian unless framing/field evidence says
otherwise. `mask predicate` retains the source selector names; review whether
it tests any/all bits and its branch precedence. Optional tails and self-size
coverage require field-specific review. Specialized types and nested records
are indexed in [WIRE-TYPES.md](../WIRE-TYPES.md). Source constants/ranges are
observations, not automatically valid input restrictions.

### `CMD_AUTH_RECONNECT_CHALLENGE_Server` (S→C declaration)

Definition: `wow_message_parser/wowm/login/cmd_auth_reconnect/challenge_server.wowm:35–43`.

Rust codec/re-export: `wow_login_messages/src/logon/version_8/cmd_auth_reconnect_challenge_server.rs`.

Attached source fixture cases: 2; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
result: LoginResult<u8; numeric catalog>
if selector(result; SUCCESS):
    challenge_data: u8[16]
    checksum_salt: u8[16]
```

### `CMD_AUTH_RECONNECT_PROOF_Client` (C→S declaration)

Definition: `wow_message_parser/wowm/login/cmd_auth_reconnect/proof_client.wowm:4–11`.

Rust codec/re-export: `wow_login_messages/src/logon/version_2/cmd_auth_reconnect_proof_client.rs`.

Attached source fixture cases: 1; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
proof_data: u8[16]
client_proof: u8[20]
client_checksum: u8[20]
key_count: u8; reference constant 0
```

### `CMD_AUTH_RECONNECT_PROOF_Server` (S→C declaration)

Definition: `wow_message_parser/wowm/login/cmd_auth_reconnect/proof_server.wowm:45–50`.

Rust codec/re-export: `wow_login_messages/src/logon/version_8/cmd_auth_reconnect_proof_server.rs`.

Attached source fixture cases: 2; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
result: LoginResult<u8; numeric catalog>
padding: u16; reference constant 0
```
