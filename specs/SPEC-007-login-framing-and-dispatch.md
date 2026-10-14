# SPEC-007: Login framing and directional dispatch

Status: unimplemented.

**Planning/evidence status:** source-backed candidate contracts and explicit
blocking research obligations; not a claim of completed compatibility.

Prerequisites: [SPEC-006](SPEC-006-login-patch-transfer.md). Numeric implementation order still applies.

## Goal

Compose all admitted login codecs without assuming a world-style universal length header.

## Scope

This is a shared wire/crypto/catalog/integration feature; packet ownership
remains with the message features in [COVERAGE.md](COVERAGE.md).

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Expose separate client/server login dispatch over the 15 admitted message/direction pairs. Shared numeric opcodes select different direction-specific payloads.
- Login framing is message-specific: challenge requests and realm replies have explicit lengths; fixed packets, counted proofs, and transfer records use their own contracts. An incomplete slice must not be mistaken for an unsupported opcode or a complete malformed message.
- Provide pure consumed-length/incomplete APIs for callers managing streams, alongside exact-one-message decoding. No socket buffering, async I/O, session transitions, or account lookup.
- CMD_SURVEY_RESULT at 0x04 has protocol-3-only evidence and is not admitted merely because a generic login opcode map contains it. Keep its build-12340 status in the coverage audit.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Dispatch all literal fixtures from SPEC-001 through SPEC-006 in both relevant directions; concatenate packets and check exact consumed lengths.
- Split every fixture at every byte; repeated inspection of incomplete input must neither consume a following packet nor manufacture a success result.
- Reject a server realm reply through client dispatch and a client proof through server dispatch, retaining the opcode and direction context.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `wow_login_messages/src/logon/version_8/opcodes.rs`
- `src/server/apps/authserver/Server/AuthSession.cpp: ReadHandler`

Before implementation, inspect matching source declarations, Rust codecs/manual
helpers and tests plus AzerothCore readers/writers; freeze reviewed field
tables and independent expected bytes. Resolve every blocker and native-build
discrepancy. Do not declare coverage from round trips or opaque forwarding.
Run all project quality gates, update coverage/fixture statuses, then move only
this completed active spec to `implemented/`.
