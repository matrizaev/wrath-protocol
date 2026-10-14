# SPEC-004: Login reconnect replies and proofs

Status: unimplemented.

**Planning/evidence status:** source-backed candidate contracts and explicit
blocking research obligations; not a claim of completed compatibility.

Prerequisites: [SPEC-003](SPEC-003-login-logon-proofs.md). Numeric implementation order still applies.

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

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Server challenge opcode 0x02 carries u8 result; success appends challenge[16] and checksum salt[16]. Failure has no success tail.
- Client proof opcode 0x03 carries client challenge[16], proof[20], checksum[20], and u8 key count. The reference describes key count as zero; nonzero handling is an evidence obligation, not permission to discard a remainder.
- Server proof result opcode 0x03 carries u8 result and a two-byte protocol-8 reserved field on both success and failure. No logon server-proof bytes are appended.
- Preserve unauthenticated wire values. Reconnect proof calculation/verification and session-key lifetime belong to the crypto boundary and caller respectively.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Independent complete success proof result: 03 00 00 00 (4 bytes). Independent banned challenge reply: 02 03 (2 bytes).
- Use distinct 16/20-byte arrays to prove field boundaries; assert the client proof is 58 bytes including opcode when key count is zero.
- Test success/failure tails, every strict prefix, nonzero key count, and old-version replies that omit the protocol-8 reserved bytes.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `src/server/apps/authserver/Server/AuthSession.cpp: HandleReconnectChallenge, HandleReconnectProof`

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
