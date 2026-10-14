# SPEC-066: Legacy world authentication and redirection

Status: unimplemented.

**Planning/evidence status:** source-backed candidate contracts and explicit
blocking research obligations; not a claim of completed compatibility.

Prerequisites: [SPEC-065](SPEC-065-legacy-services-and-reserved-slots.md). Numeric implementation order still applies.

## Goal

Resolve cataloged world-SRP6 and native redirect/suspend/resume/connection-control wire families.

## Scope

Own the following 11 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x0033` | `CMSG_AUTH_SRP6_BEGIN` | C→S | catalog-only |
| `0x0034` | `CMSG_AUTH_SRP6_PROOF` | C→S | catalog-only |
| `0x0035` | `CMSG_AUTH_SRP6_RECODE` | C→S | catalog-only |
| `0x0039` | `SMSG_AUTH_SRP6_RESPONSE` | S→C | catalog-only |
| `0x050D` | `SMSG_REDIRECT_CLIENT` | S→C | gt-layout |
| `0x050E` | `CMSG_REDIRECTION_FAILED` | C→S | catalog-only |
| `0x050F` | `SMSG_SUSPEND_COMMS` | S→C | catalog-only |
| `0x0510` | `CMSG_SUSPEND_COMMS_ACK` | C→S | catalog-only |
| `0x0511` | `SMSG_FORCE_SEND_QUEUED_PACKETS` | S→C | catalog-only |
| `0x0512` | `CMSG_REDIRECTION_AUTH_PROOF` | C→S | catalog-only |
| `0x0513` | `CMSG_DROP_NEW_CONNECTION` | C→S | catalog-only |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Legacy world CMSG_AUTH_SRP6_* and SMSG_AUTH_SRP6_RESPONSE are not the login protocol SRP packets or CMSG_AUTH_SESSION. Establish native applicability and exact layouts independently.
- Native redirect-client records include address/port/unknown/proof bytes in the evidenced byte order; suspend/ACK/queued-packet/proof/drop-connection forms have separate contracts.
- Do not substitute TC9 sidecar extensions at 0x051F/0x0520 for native redirection messages. No opening sockets, endpoint trust policy, handoff orchestration or account/session storage.
- Any required proof/hash transform must use reviewed library support; wire digest bytes can be represented without hand-written cryptography. Unknown connection-control tails remain evidence-blocked.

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
- Catalog-only SRP6 forms need evidence or a reviewed non-native classification, never a borrowed login layout.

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

Blocking rows (10):

- `0x0033` `CMSG_AUTH_SRP6_BEGIN` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0034` `CMSG_AUTH_SRP6_PROOF` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0035` `CMSG_AUTH_SRP6_RECODE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0039` `SMSG_AUTH_SRP6_RESPONSE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x050E` `CMSG_REDIRECTION_FAILED` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x050F` `SMSG_SUSPEND_COMMS` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0510` `CMSG_SUSPEND_COMMS_ACK` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0511` `SMSG_FORCE_SEND_QUEUED_PACKETS` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0512` `CMSG_REDIRECTION_AUTH_PROOF` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0513` `CMSG_DROP_NEW_CONNECTION` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.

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
