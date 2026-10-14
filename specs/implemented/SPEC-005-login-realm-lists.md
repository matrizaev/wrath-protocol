# SPEC-005: Login realm lists

Status: implemented.

Native field/boundary contract and independent fixtures reviewed against both
pinned sources and original build-12340 instructions. Public packet codecs,
validated realm types, exact-byte tests, and shared string/float primitives are
implemented. [Native evidence](../../docs/evidence/login-native-12340.md).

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

The [shared contract](../CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Client opcode 0x10 has a u32 reserved request field. Server opcode 0x10 has u16 little-endian body length, u32 header field, u16 realm count, realm records, and a two-byte footer. The length includes the footer and excludes opcode and length field.
- A realm contains u8 type, u8 locked field, u8 flag mask, NUL-terminated name/address, f32 population, u8 character count, u8 category, and u8 realm ID. SPECIFY_BUILD adds major/minor/patch u8 fields and a u16 build.
- Do not validate a listed realm's advertised build against 12340: the advertisement itself may name a different build. This is not cross-version decoding.
- Original native reader preserves arbitrary header/footer words, type/locked/category/flags and population bits. Only flag04 selects a five-byte build. Retain both observed footers00 00/10 00 and unknown words; no constant restriction.
- Native name/address destination capacity256 establishes255 bytes excluding NUL per field. This is a field-specific native boundary, not a global CString cap. Minimum body8; record12+name+address+5*build; complete11+sum(records), body<=65535. Protect footer region from nested string/build reads; count feasibility before allocation.
- No DNS, endpoint selection, population policy, or realm eligibility rules. Check per-string, record-count, and u16 aggregate-length arithmetic before allocation/encoding.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](../CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Independent request fixture: 10 00 00 00 00 (5 bytes).
- Independent empty and multi-realm replies cover both SPECIFY_BUILD branches, unequal realm IDs/categories, and distinct population bit patterns.
- Public tests cover both observed footer values, unknown flags/types/categories, unterminated strings, contradictory body length/count, and the aggregate u16 limit.

## Reviewed native evidence and completion gate

[Original CmdRealmList008CC250..008CC3D2 and CDataStore string helper](../../docs/evidence/login-native-12340.md)
resolve raw-field/mask/footer/length behavior; both mandatory source findings and
native executable identity recorded there. [Existing literals](../../tests/fixtures/spec_005/README.md)
and [additional matrix](../../tests/fixtures/spec_005/native-cases.md) include unequal
records/raw values, selected build, protected missing NUL, name255/256,
infeasible count and exact maximum u16 body. Increasing final address by one
crosses aggregate limit without violating either string bound.

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](../COVERAGE.md); registration status is not a wire-validity rule.

Two-source findings, native resolution, field decisions, and independent fixture IDs
are recorded below and in the linked evidence dossiers. All evidence blockers are
closed. Completion gates and coverage/fixture statuses were updated when this spec
was archived.

## Implementation review and verification

- wow_messages revision `c649e09477528a36472f8c05baff60c0fc7db4d6`:
  `wow_message_parser/wowm/login/cmd_realm/client.wowm:3–7` and
  `server.wowm:283–309`; `version_2/cmd_realm_list_client.rs::{read_inner,
  write_into_vec}`; `version_8/cmd_realm_list_server.rs::{read_inner,
  write_into_vec,size}`; `version_8/realm.rs::{read,write_into_vec,size}` and
  `realm_flag.rs`. Field order, widths, and bit04 build selection agree.
  Generated reply reader ignores its advertised size; generated writer fixes
  header/footer to zero; closed bool/type/category/population representations
  lose native raw values. Its protocol-8 fixtures include a 5875 build and are
  not independent build-12340 evidence.
- AzerothCore revision `015976f5298ad374c4e6f8a8d22665946cb4ec32`:
  `AuthSession.cpp::InitHandlers`, `ReadHandler`, `HandleRealmList`, and
  `RealmListCallback`; `ByteBuffer.h` integer, float, and `string_view`
  serializers. The realm handler's `REALM_LIST_PACKET_SIZE` is five; `ReadHandler`
  consumes that fixed request boundary, while `HandleRealmList` does not parse
  request fields. Reply writer emits u32 header zero, u16 count, ordered records,
  and operational footer `00 10`; size covers body and footer but excludes opcode
  and its u16 length.
  Realm/account compatibility, lock policy, address selection, and realm
  eligibility are server policy, not copied into codec validity.
- Original build-12340 `CmdRealmList008CC250..008CC3D2` plus
  `CDataStore::GetCString` at `0047B480` resolves raw metadata, exact advertised
  region, bit04 selection, footer preservation, and per-field 255-byte maximum.
  Executable identity and instruction evidence are in the linked native dossier;
  no native execution or packet capture is claimed.
- Public exact-byte regressions in `tests/spec_005.rs` cover `REALM-REQUEST`,
  `REALM-EMPTY-ZERO`, `REALM-EMPTY-AC`, `REALM-ADVERTISED-BUILD`,
  `L005-UNEQUAL-RAW`, `L005-COUNT-MAX`, `L005-COUNT-OVER-FEASIBLE`,
  `L005-COUNT-IMPOSSIBLE`, `L005-STRING-MAX`, `L005-STRING-TOO-LONG`,
  `L005-STRING-UNTERMINATED`, `L005-BUILD-SHORT`, `L005-BODY-TOO-SMALL`,
  `L005-NAME-UNTERMINATED`, `L005-ADDRESS-UNTERMINATED`, `L005-BODY-MAX`,
  `L005-REQUEST-RAW`, and added `L005-SIGNED-ZERO`. Tests assert independent
  writes, exact lengths, all strict prefixes of accepted packets, trailing and
  direction errors, boundary/error precedence, and arbitrary/structured input.
- Focused `cargo test --test spec_005`, architecture/target tests, formatting,
  all-target/all-feature Clippy, all-feature tests/doctests, rustdoc, and `make check`
  passed locally. Hosted CI was not run. Fuzz infrastructure remains absent;
  property tests are not fuzz assurance.

## Source-layout candidate appendix

Field order below is a research baseline, not an unchecked adoption of oracle
behavior. Scalars are little-endian unless framing/field evidence says
otherwise. `mask predicate` retains the source selector names; review whether
it tests any/all bits and its branch precedence. Optional tails and self-size
coverage require field-specific review. Specialized types and nested records
are indexed in [WIRE-TYPES.md](../WIRE-TYPES.md). Source constants/ranges are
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
