# SPEC-066: Legacy world authentication and redirection

Status: unimplemented.

**Planning/evidence status:** six native-reviewed wire contracts and five
implementation-stage catalog-only candidates are documented. SPEC-066 completion
covers the six codec rows; final catalog-only dispositions remain deferred under
[CONTRACT.md](CONTRACT.md) until all planned codec implementation across the
crate is complete. This is not a claim of completed protocol compatibility.

Prerequisites: [SPEC-065](SPEC-065-legacy-services-and-reserved-slots.md). Numeric implementation order still applies.

## Goal

Implement six native-evidenced redirect, suspend/resume, and auth-continuation codecs. Retain five unresolved catalog-only candidates as nonblocking rows; final row dispositions follow the shared post-codec review.

## Scope

Own the following 11 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x0033` | `CMSG_AUTH_SRP6_BEGIN` | C→S | catalog-only candidate; body unresolved |
| `0x0034` | `CMSG_AUTH_SRP6_PROOF` | C→S | catalog-only candidate; body unresolved |
| `0x0035` | `CMSG_AUTH_SRP6_RECODE` | C→S | catalog-only candidate; body unresolved |
| `0x0039` | `SMSG_AUTH_SRP6_RESPONSE` | S→C | catalog-only candidate; body unresolved |
| `0x050D` | `SMSG_REDIRECT_CLIENT` | S→C | native-reviewed; fixed 30-byte body |
| `0x050E` | `CMSG_REDIRECTION_FAILED` | C→S | native-reviewed; u32 redirect key |
| `0x050F` | `SMSG_SUSPEND_COMMS` | S→C | native-reviewed; u32 serial |
| `0x0510` | `CMSG_SUSPEND_COMMS_ACK` | C→S | native-reviewed; u32 serial |
| `0x0511` | `SMSG_FORCE_SEND_QUEUED_PACKETS` | S→C | native-reviewed; empty body |
| `0x0512` | `CMSG_REDIRECTION_AUTH_PROOF` | C→S | native-reviewed; NUL account, u64 proof, 20-byte digest |
| `0x0513` | `CMSG_DROP_NEW_CONNECTION` | C→S | catalog-only candidate; body unresolved |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Legacy world CMSG_AUTH_SRP6_* and SMSG_AUTH_SRP6_RESPONSE are not the login protocol SRP packets or CMSG_AUTH_SESSION. Do not borrow login-protocol layouts for these unresolved world candidates.
- Native-reviewed redirect, redirect-failure, suspend/ACK/resume, and auth-continuation bodies have separate contracts. The five catalog-only candidates, including CMSG_DROP_NEW_CONNECTION, have no admitted body contract here.
- Do not substitute TC9 sidecar extensions at 0x051F/0x0520 for native redirection messages. No opening sockets, endpoint trust policy, handoff orchestration or account/session storage.
- Any required proof/hash transform must use reviewed library support; wire digest bytes can be represented without hand-written cryptography. Body applicability/layout for the five catalog-only candidates remains unresolved; do not infer a body or borrow a login-protocol layout.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Use asymmetric address and port values plus distinct proof bytes to prove exact order; independently verify every control packet length/direction.
- Freeze native-client redirect/suspend/resume sequences as framing/crypto fixtures without implementing a session host.
- Preserve `0x0033`, `0x0034`, `0x0035`, `0x0039`, and `0x0513` as visible, codec-free implementation-stage catalog-only candidates. Do not borrow login layouts, claim universal absence, or force final catalog-only dispositions in this spec. Their bounded evidence and unresolved questions must remain documented in COVERAGE.md and the fixture dossier.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `src/server/game/Server/WorldSocket.cpp`
- `src/server/game/Server/Protocol/Opcodes.h`
- `src/server/game/Server/Protocol/Opcodes.cpp`

### Implementation-stage catalog-only candidates (5; nonblocking for SPEC-066)

- `0x0033` `CMSG_AUTH_SRP6_BEGIN`
- `0x0034` `CMSG_AUTH_SRP6_PROOF`
- `0x0035` `CMSG_AUTH_SRP6_RECODE`
- `0x0039` `SMSG_AUTH_SRP6_RESPONSE`
- `0x0513` `CMSG_DROP_NEW_CONNECTION`

These rows have no admitted build-12340 body contract. Preserve their opcode
metadata and bounded evidence in [COVERAGE.md](COVERAGE.md) and the
[fixture dossier](../tests/fixtures/spec_066/README.md); do not add codecs, infer
empty bodies, claim universal absence, or repeat speculative searches solely to
close implementation-stage status. They remain provisional here. Under
[CONTRACT.md](CONTRACT.md), independently reassess all catalog-only rows once
after all planned codec implementation across the crate and before full-coverage
closure. That global review is not a SPEC-066 completion prerequisite; the
full-coverage gate is owned by SPEC-068.

### Completion gate

Before implementation handoff, freeze source comparisons, field tables, and
independent expected bytes for the six native-reviewed codec rows. During
implementation, verify those contracts, implement each evidenced direction,
and meet the per-message fixture/error requirements above. Retain all 11 opcode
records; update the six admitted codec dispositions and keep the five candidates
visible and codec-free. Do not resolve their final catalog-only dispositions in
this feature or claim full protocol coverage. Do not declare coverage from round
trips or opaque forwarding. Run all project quality gates and update
coverage/fixture statuses before this spec is approved for archival to
`implemented/`.

## Source-layout candidate appendix

Field order below is a research baseline, not an unchecked adoption of oracle
behavior. Scalars are little-endian unless framing/field evidence says
otherwise. `mask predicate` retains the source selector names; review whether
it tests any/all bits and its branch precedence. Optional tails and self-size
coverage require field-specific review. Specialized types and nested records
are indexed in [WIRE-TYPES.md](WIRE-TYPES.md). Source constants/ranges are
observations, not automatically valid input restrictions.

### `SMSG_REDIRECT_CLIENT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/login_logout/smsg_redirect_client.wowm:2–10`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_redirect_client.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
ip_address: u32
port: u16
unknown: u32
hash: u8[20]
```
