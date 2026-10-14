# SPEC-006: Login patch-transfer messages

Status: unimplemented.

**Planning/evidence status:** native applicability/layout and independent
fixtures reviewed; implementation not started. [Evidence](../docs/evidence/login-native-12340.md).

Prerequisites: [SPEC-005](implemented/SPEC-005-login-realm-lists.md). Numeric implementation order still applies.

## Goal

Cover the protocol-8 transfer opcode family even though serving files and accepting client upgrades are out of scope.

## Scope

| Direction | Login message | Opcode |
| --- | --- | --- |
| S→C | `CMD_XFER_INITIATE` | `0x30` |
| S→C | `CMD_XFER_DATA` | `0x31` |
| C→S | `CMD_XFER_ACCEPT` | `0x32` |
| C→S | `CMD_XFER_RESUME` | `0x33` |
| C→S | `CMD_XFER_CANCEL` | `0x34` |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Server XFER_INITIATE (0x30) carries a byte-length-prefixed filename, little-endian u64 file size, and 16 raw digest bytes. XFER_DATA (0x31) carries u16 byte count and that many raw data bytes.
- Client XFER_ACCEPT (0x32) and XFER_CANCEL (0x34) are opcode-only. XFER_RESUME (0x33) carries a little-endian u64 offset. Both reader and writer support every direction in this family.
- Derive chunk counts from bytes, preserve offsets and metadata, and never implement MD5 by hand. Digest bytes are wire data; file access, path handling, resume eligibility, and checksum computation are not needed for this codec.
- Original build12340 CmdXferInitiate008CCB40/CmdXferData008CCC20/FileStatus008CDE60 establish applicability and all five directional layouts. AC lacks serving handlers; record missing path, not agreement. Native filename count0..254; reject255 because original clamps copy to254 and misaligns remaining fields. Preserve binary filename/NUL/nonUTF8 inside bound. Complete sizes26+filename,3+chunk,1,9,1 respectively.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Independent complete accept/cancel fixtures: 32 and 34. Resume offset 0x0102030405060708: 33 08 07 06 05 04 03 02 01.
- Test zero/nonempty/maximal u16 chunks, a 65536-byte encode rejection, 254/255-byte native filename boundaries, binary data containing NUL, and u64 offset boundaries.
- Record when AzerothCore names a transfer opcode but supplies no corresponding serializer or handler; do not confuse file-serving absence with an empty layout.

## Reviewed native evidence and completion gate

[Fixture dossier](../tests/fixtures/spec_006/README.md) and
[explicit cases](../tests/fixtures/spec_006/native-cases.md) supply independent
read/write/length/error expectations, including binary contents, native filename
boundary, u16 chunk maximum and u64 metadata/offset limits. [Native evidence](../docs/evidence/login-native-12340.md)
records original executable hash/instructions and mandatory source comparison.

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `src/server/apps/authserver/Server/AuthSession.cpp: eAuthCmd`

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

### `CMD_XFER_INITIATE` (S→C declaration)

Definition: `wow_message_parser/wowm/login/cmd_xfer.wowm:1–7`.

Rust codec/re-export: `wow_login_messages/src/logon/version_2/cmd_xfer_initiate.rs`.

Attached source fixture cases: 1; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
filename: String<u8 byte length>
file_size: u64
file_md5: u8[16]
```

### `CMD_XFER_DATA` (S→C declaration)

Definition: `wow_message_parser/wowm/login/cmd_xfer.wowm:23–28`.

Rust codec/re-export: `wow_login_messages/src/logon/version_2/cmd_xfer_data.rs`.

Attached source fixture cases: 1; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
size: u16; count/length for data
data: u8[size]
```

### `CMD_XFER_ACCEPT` (C→S declaration)

Definition: `wow_message_parser/wowm/login/cmd_xfer.wowm:42–44`.

Rust codec/re-export: `wow_login_messages/src/logon/version_2/cmd_xfer_accept.rs`.

Attached source fixture cases: 1; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `CMD_XFER_RESUME` (C→S declaration)

Definition: `wow_message_parser/wowm/login/cmd_xfer.wowm:53–57`.

Rust codec/re-export: `wow_login_messages/src/logon/version_2/cmd_xfer_resume.rs`.

Attached source fixture cases: 1; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
offset: u64
```

### `CMD_XFER_CANCEL` (C→S declaration)

Definition: `wow_message_parser/wowm/login/cmd_xfer.wowm:69–71`.

Rust codec/re-export: `wow_login_messages/src/logon/version_2/cmd_xfer_cancel.rs`.

Attached source fixture cases: 1; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```
