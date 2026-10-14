# SPEC-006: Login patch-transfer messages

Status: implemented.

**Evidence status:** native applicability/layout, independent fixtures, and
mandatory two-source comparison reviewed. [Evidence](../../docs/evidence/login-native-12340.md).

Prerequisite: [SPEC-005](SPEC-005-login-realm-lists.md).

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

The [shared contract](../CONTRACT.md) is normative for validation, unknown values,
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

Apply the per-message/direction matrix in [CONTRACT.md](../CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Independent complete accept/cancel fixtures: 32 and 34. Resume offset 0x0102030405060708: 33 08 07 06 05 04 03 02 01.
- Test zero/nonempty/maximal u16 chunks, a 65536-byte encode rejection, 254/255-byte native filename boundaries, binary data containing NUL, and u64 offset boundaries.
- Record when AzerothCore names a transfer opcode but supplies no corresponding serializer or handler; do not confuse file-serving absence with an empty layout.

## Reviewed native evidence and implementation record

[Fixture dossier](../../tests/fixtures/spec_006/README.md) and
[explicit cases](../../tests/fixtures/spec_006/native-cases.md) supply independent
read/write/length/error expectations, including binary contents, native filename
boundary, u16 chunk maximum and u64 metadata/offset limits. [Native evidence](../../docs/evidence/login-native-12340.md)
records original executable hash/instructions and mandatory source comparison.

Pinned wow_messages fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](../COVERAGE.md); registration status is not a wire-validity rule.

### Mandatory two-source comparison

- In wow_messages `wow_message_parser/wowm/login/cmd_xfer.wowm`, rows at
 1–7/23–28/42–44/53–57/69–71 declare server `0x30`/`0x31` and client
  `0x32`/`0x33`/`0x34`, with u8 filename, u16 data count, u64 file size/offset,
  and 16 digest bytes. Matching `wow_login_messages/src/logon/version_2/`
  `cmd_xfer_{initiate,data,accept,resume,cancel}.rs` readers, writers and
  size methods agree on those widths/order. Their tests use a login-version-3
  fixture, not independent build-12340 applicability evidence. The generated
  filename `String` applies UTF-8 and casts its length to u8; local codec instead
  preserves raw bytes and rejects native count `0xFF`. Generated counted-data
  writing narrows `usize` to u16 without validation; local constructor rejects
  65536 bytes. These source limitations do not override native evidence.
- AzerothCore `src/server/apps/authserver/Server/AuthSession.cpp` defines
  `eAuthCmd::XFER_INITIATE` through `XFER_CANCEL` at `0x30..0x34`, but
  `AuthSession::InitHandlers` registers only challenge/proof/reconnect/realm-list
  readers. `AuthSession::ReadHandler` has special framing only for the challenge
  opcodes and no transfer-body reader; no matching transfer serializer or
  handler exists in this authserver source. Thus AC confirms names/opcode
  registration only, not body layouts or directions. Do not treat this gap as
  an empty message or exclude supported native traffic.
- The identity-verified original client at SHA-256
  `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`
  resolves the missing operational evidence: `CmdXferInitiate` at
  `008CCB40..008CCC1F`, `CmdXferData` at `008CCC20..008CCCA9`, and `FileStatus`
  at `008CDE60..008CDFB5`. It establishes raw binary filename/data, LE widths,
  native filename clamp at 254 (count 255 misaligns the rest), server/client
  roles, and opcode-only accept/cancel. These inspected instructions override
  the older-build gtker fixtures and close the AC missing-path gap; no client
  execution or packet capture is claimed.

### Implementation and test coverage

Implementation reuses `codec::reader::Reader` and `codec::writer::Writer`, adds
only `login::messages::transfer`, and exposes five immutable packet types with
cached/derived counts, complete packet codecs and typed `TransferError`. Module
children use concise semantic names (`initiate`, `data`, `accept`, `resume`,
`cancel`) per `src/AGENTS.md`. No dependency, generator, filesystem, digest
algorithm, or application policy was added.

Public exact-byte tests in `tests/spec_006.rs` cover fixture IDs
`L006-INIT-EMPTY`, `L006-INIT-BINARY`, `L006-INIT-MAX`,
`L006-INIT-OVERLONG`, `L006-DATA-EMPTY`, `L006-DATA-BINARY`, `L006-DATA-MAX`,
`L006-DATA-SHORT`, `L006-ACCEPT`, `L006-ACCEPT-TRAILING`, `L006-CANCEL`,
`L006-CANCEL-TRAILING`, `L006-RESUME`, `L006-RESUME-ZERO`, and
`L006-RESUME-MAX`. Tests assert independent decoded fields, independently built
encodings, exact packet sizes, every strict prefix of accepted layouts, trailing
bytes, wrong opcodes, all u8 filename counts, 255/256 constructor rejection,
chunk 65536 rejection, and arbitrary/structured count properties. Fuzz
infrastructure remains absent; property tests do not claim fuzz assurance.

Validation passed locally: focused `cargo test --test spec_006`,
`cargo test --test architecture --test target`, nightly formatting, all-target /
all-feature Clippy with warnings denied, all-feature tests/doctests, and
warning-denied rustdoc via `make check`. Fuzz infrastructure is absent; no fuzz
assurance is claimed. No native capture, hosted CI run, or application-level
transfer behavior is claimed.

## Source-layout candidate appendix

Field order below is a research baseline, not an unchecked adoption of oracle
behavior. Scalars are little-endian unless framing/field evidence says
otherwise. `mask predicate` retains the source selector names; review whether
it tests any/all bits and its branch precedence. Optional tails and self-size
coverage require field-specific review. Specialized types and nested records
are indexed in [WIRE-TYPES.md](../WIRE-TYPES.md). Source constants/ranges are
observations, not automatically valid input restrictions.

### `CMD_XFER_INITIATE` (S→C declaration)

Definition: `wow_message_parser/wowm/login/cmd_xfer.wowm:1–7`.

Rust codec/re-export: `wow_login_messages/src/logon/version_2/cmd_xfer_initiate.rs`.

Attached wow_messages source fixture: one login-version-3 case; it is not an
independent build-12340 fixture. Native applicability is established by the
reviewed client function above.

```text
filename: String<u8 byte length>
file_size: u64
file_md5: u8[16]
```

### `CMD_XFER_DATA` (S→C declaration)

Definition: `wow_message_parser/wowm/login/cmd_xfer.wowm:23–28`.

Rust codec/re-export: `wow_login_messages/src/logon/version_2/cmd_xfer_data.rs`.

Attached wow_messages source fixture: one login-version-3 case; it is not an
independent build-12340 fixture. Native applicability is established by the
reviewed client function above.

```text
size: u16; count/length for data
data: u8[size]
```

### `CMD_XFER_ACCEPT` (C→S declaration)

Definition: `wow_message_parser/wowm/login/cmd_xfer.wowm:42–44`.

Rust codec/re-export: `wow_login_messages/src/logon/version_2/cmd_xfer_accept.rs`.

Attached wow_messages source fixture: one login-version-3 case; it is not an
independent build-12340 fixture. Native code confirms opcode-only shape.

```text
(empty payload in this reference declaration; native confirms opcode-only packet)
```

### `CMD_XFER_RESUME` (C→S declaration)

Definition: `wow_message_parser/wowm/login/cmd_xfer.wowm:53–57`.

Rust codec/re-export: `wow_login_messages/src/logon/version_2/cmd_xfer_resume.rs`.

Attached wow_messages source fixture: one login-version-3 case; it is not an
independent build-12340 fixture. Native applicability is established by the
reviewed client function above.

```text
offset: u64
```

### `CMD_XFER_CANCEL` (C→S declaration)

Definition: `wow_message_parser/wowm/login/cmd_xfer.wowm:69–71`.

Rust codec/re-export: `wow_login_messages/src/logon/version_2/cmd_xfer_cancel.rs`.

Attached wow_messages source fixture: one login-version-3 case; it is not an
independent build-12340 fixture. Native code confirms opcode-only shape.

```text
(empty payload in this reference declaration; native confirms opcode-only packet)
```
