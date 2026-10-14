# SPEC-058: Warden envelopes, subcommands and crypto boundary

Status: unimplemented.

**Planning/evidence status:** source-backed candidate contracts and explicit
blocking research obligations; not a claim of completed compatibility.

Prerequisites: [SPEC-057](SPEC-057-world-state-and-client-presentation.md). Numeric implementation order still applies.

## Goal

Specify both Warden packet directions and the native decrypted subcommand layouts without treating opaque encrypted data as full protocol support.

## Scope

Own the following 2 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x02E6` | `SMSG_WARDEN_DATA` | S→C | gt-layout |
| `0x02E7` | `CMSG_WARDEN_DATA` | C→S | gt-layout |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- CMSG_WARDEN_DATA and SMSG_WARDEN_DATA bodies are bounded encrypted byte sequences at the outer world layer. That known envelope alone does not establish any decrypted subcommand structure.
- Inventory native Windows and Mac module-use/cache/init/check/hash/result/failure subcommands, command byte values, conditional lengths/checksums and variable check record shapes from Warden readers/writers and native evidence. Do not import module execution or memory-check policy into codecs.
- Separate plaintext subcommand codecs from encryption transforms. The approved wow_srp header crypto is not automatically an approved Warden cipher API; missing required primitives need a concrete dependency/security review. Never implement RC4/hash/encryption by hand.
- Block full completion until inner layouts, cryptographic vectors and both directions are evidenced. Do not execute downloaded modules, inspect processes, choose check targets or run an anticheat service.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Independent outer binary-payload fixtures preserve every byte, including zero; each admitted plaintext subcommand gets exact count/checksum/conditional fixtures.
- Use independent encrypted vectors for both directions and sequential messages once a library boundary is reviewed; test truncated module/check/hash records and output/work limits.
- Record gaps in gtker (encrypted_data only) and AzerothCore OS-specific coverage. No opaque-only implementation can satisfy this feature's complete-support gate.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `src/server/game/Warden/Warden.h`
- `src/server/game/Warden/Warden.cpp`
- `src/server/game/Warden/WardenWin.cpp`
- `src/server/game/Warden/WardenMac.cpp`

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

### `SMSG_WARDEN_DATA` (S→C declaration)

Definition: `wow_message_parser/wowm/world/warden/smsg_warden_data.wowm:1–6`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
encrypted_data: u8[*payload remainder]
```

### `CMSG_WARDEN_DATA` (C→S declaration)

Definition: `wow_message_parser/wowm/world/warden/cmsg_warden_data.wowm:1–6`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
encrypted_data: u8[*payload remainder]
```
