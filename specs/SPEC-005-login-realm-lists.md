# SPEC-005: Login realm lists

Status: unimplemented.

**Planning/evidence status:** source-backed candidate contracts and explicit
blocking research obligations; not a claim of completed compatibility.

Prerequisites: [SPEC-004](SPEC-004-login-reconnect-replies-and-proofs.md). Numeric implementation order still applies.

## Goal

Read and write all protocol-8 realm-list request and response forms.

## Scope

| Direction | Login message | Opcode |
| --- | --- | --- |
| C→S | `CMD_REALM_LIST_Client` | `0x10` |
| S→C | `CMD_REALM_LIST_Server` | `0x10` |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Client opcode 0x10 has a u32 reserved request field. Server opcode 0x10 has u16 little-endian body length, u32 header field, u16 realm count, realm records, and a two-byte footer. The length includes the footer and excludes opcode and length field.
- A realm contains u8 type, u8 locked field, u8 flag mask, NUL-terminated name/address, f32 population, u8 character count, u8 category, and u8 realm ID. SPECIFY_BUILD adds major/minor/patch u8 fields and a u16 build.
- Do not validate a listed realm's advertised build against 12340: the advertisement itself may name a different build. This is not cross-version decoding.
- The gtker footer constant is zero; AzerothCore emits 10 00 for Wrath. Preserve the two raw footer bytes pending native-client evidence; do not reject an observed footer solely to match either oracle.
- No DNS, endpoint selection, population policy, or realm eligibility rules. Check per-string, record-count, and u16 aggregate-length arithmetic before allocation/encoding.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Independent request fixture: 10 00 00 00 00 (5 bytes).
- Freeze independent empty and two-realm replies, one with SPECIFY_BUILD and one without; use different realm IDs, category values, and population bits.
- Test both observed footer values, unknown flags/types/categories, unterminated strings, contradictory body length/count, and the aggregate u16 limit.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `src/server/apps/authserver/Server/AuthSession.cpp: HandleRealmList`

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

### `CMD_REALM_LIST_Client` (C→S declaration)

Definition: `wow_message_parser/wowm/login/cmd_realm/client.wowm:3–7`.

Rust codec/re-export: `wow_login_messages/src/logon/version_2/cmd_realm_list_client.rs`, re-exported by `wow_login_messages/src/logon/version_8/mod.rs`.

Attached source fixture cases: 1; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
padding: u32; reference constant 0
```

### `CMD_REALM_LIST_Server` (S→C declaration)

Definition: `wow_message_parser/wowm/login/cmd_realm/server.wowm:301–309`.

Rust codec/re-export: `wow_login_messages/src/logon/version_8/cmd_realm_list_server.rs`.

Attached source fixture cases: 2; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
size: u16; self-size coverage requires review
header_padding: u32; reference constant 0
number_of_realms: u16; count/length for realms
realms: Realm[number_of_realms]
footer_padding: u16; reference constant 0
```
