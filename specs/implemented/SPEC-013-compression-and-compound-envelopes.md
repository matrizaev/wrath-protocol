# SPEC-013: Compression and compound packet envelopes

Status: implemented (envelope layer; nested typed payloads remain with their owning specs).

**Planning/evidence status:** envelope boundaries reviewed against both pinned
references and build-12340 client disassembly. `SMSG_MULTIPLE_PACKETS` has been
reassigned to SPEC-068 because its child boundaries require full typed server
dispatch. SPEC-013 has no remaining catalog-only or nested-dispatch blocker. No
compatibility claim.

Prerequisites: [SPEC-012](SPEC-012-wrath-header-cryptography.md). Numeric implementation order still applies.

## Goal

Define bounded zlib and nested-packet envelopes used by object updates and movement.

## Scope

Own the following 3 world opcode slots. Encode and decode every independently
admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x01F6` | `SMSG_COMPRESSED_UPDATE_OBJECT` | S→C | gt-layout; native handler |
| `0x02FB` | `SMSG_COMPRESSED_MOVES` | S→C | gt-layout; native correction |
| `0x051E` | `SMSG_MULTIPLE_MOVES` | S→C | gt-layout; native handler |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](../CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- SMSG_COMPRESSED_UPDATE_OBJECT carries a little-endian u32 inflated-body length and a zlib stream encoding an SMSG_UPDATE_OBJECT body. Compression threshold and level are caller policy, not wire compatibility rules.
- `SMSG_MULTIPLE_MOVES` body is `u32 mini_region_length` followed by mini records; the length covers all following records, not its own word. AzerothCore writes this value as packet size minus the leading word. `SMSG_COMPRESSED_MOVES` body is `u32 inflated_length` followed by one zlib stream; build-12340 client inflates that stream directly to mini records, with no additional inner `u32`.
- Each mini record is `u8 submessage_length` followed by exactly that many bytes: a little-endian `u16` server opcode and that opcode's ordinary body. The length excludes its own octet and includes the opcode. Build-12340 client passes each bounded submessage to the normal `NetClient::ProcessMessage`; it does not enforce the four-value gtker mini-opcode enum. That enum is explicitly marked incomplete, and AzerothCore's current compound writer emits four movement-state opcodes only. Do not infer an exhaustive allowlist from those writer examples.
- Compression backend review: `flate2` 1.x uses `default-features = false` and only `rust_backend`; this avoids native zlib FFI/build tooling and uses focused pure-Rust `miniz_oxide`, `crc32fast`, `adler2`, and `simd-adler32` crates for DEFLATE and checksum work. Streaming `Decompress`/`Compress` use fixed scratch buffers and fallible output reservations. Decoding enforces caller output limit during expansion, verifies declared versus actual output, and rejects incomplete, malformed, trailing, or concatenated streams. Output-limit exhaustion is distinct from malformed zlib. `ZlibCompressionLevel` exposes caller compression effort; level 0 has independent exact-byte fixtures.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed envelope structure, not identity, authorization, game-content
validity or eligibility. Caller-owned adapters perform application interpretation.

- `compression::{compress_zlib, decompress_zlib}` owns zlib-wrapped streaming
  operations and caller-selected output limits. `world::envelope` owns the three
  wire bodies and returns complete owned results only after validation.
- `CompressedUpdateObject` exposes inflated `SMSG_UPDATE_OBJECT` body bytes;
  SPEC-026 implements their structured codec for caller composition. Movement
  envelopes parse every u8/u16 boundary and preserve each opcode/body, while
  movement specs own child payload layouts. Raw envelope bytes alone are not
  claimed as typed child-message support.
- Decoders do not mutate caller state. Encoders prepare local output and expose
  no partial bytes on returned failure. Output-limit exhaustion remains distinct
  from malformed/truncated zlib; no retry or stream-state recovery is needed.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](../CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Independently construct zlib streams for empty, one-object, and multiple-object update bodies; enforce caller output limit during expansion and compare declared versus actual output before returning inflated bytes. The inflated A9 body can be passed to SPEC-026's complete decoder; mini child payload interpretation remains with their owning message specs.
- Test truncated stream/checksum, extra compressed bytes, output shorter/longer than declared, decompression output-limit exhaustion, nested-size mismatch, invalid mini lengths, and child records crossing outer boundaries.
- Use two mini records with different packed-GUID lengths and asymmetric counters; prove length exclusions and compressed/uncompressed semantic agreement against independent bytes. Preserve arbitrary child opcode values; do not use incomplete gtker mini-opcode enum as allowlist.
- Add arbitrary-input properties for zlib and envelope decoders. Fuzz infrastructure and smoke targets remain unavailable; property tests are not fuzz assurance.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](../COVERAGE.md); registration status is not a wire-validity rule.

Additional reviewed native-client evidence (binary is outside production and test dependencies):

- Input: `/tmp/wrath-protocol-research/native-fetch/archive-wow-0.exe`, SHA-256 `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`; identified as 3.3.5a build 12340. Addresses are PE virtual addresses.
- Binana profile `3.3.5a-windows-386`: `unit/func.sym` names `CGUnit_C__Initialize` at `0x742220`; `netclient/func.sym` names `NetClient__ProcessMessage` at `0x631FE0`.
- `CGUnit_C__Initialize` registers `0x02FB` to `0x716AD0` and `0x051E` to `0x716AF0` (`0x7428F9–0x742913`). These wrappers call shared handler `0x7169A0` with compressed flag `1` or `0`. The handler reads a leading `u32`; for `0x02FB` this is inflated output length and remaining bytes are zlib input. For `0x051E`, it uses actual remaining bytes after the word. Both paths then iterate mini records by reading one `u8` length, taking exactly that many child bytes, then calling `NetClient__ProcessMessage` (`0x716A32–0x716A78`). Therefore `0x02FB` inflated bytes begin directly with mini records; there is no second size word. Mini length excludes itself and bounds inner `u16` opcode plus body. Client uses ordinary opcode dispatch; it does not implement a four-opcode mini allowlist. This native behavior overrides the generated gtker compressed-move reader, which consumes an extra `u32` after inflation.
- `ObjectCompressedUpdateHandler` at `0x4D74D0` reads a leading `u32` output length and passes remaining compressed bytes to zlib wrapper `0x778180`; on successful inflate it calls `ObjectUpdateHandler` at `0x4D73A0` over inflated bytes. Wrapper initializes zlib version 1.2.2 and requests `Z_FINISH`. Client code does not visibly compare consumed compressed input with input length, so trailing compressed bytes may be tolerated natively; this codec will classify them as malformed and reject them per the shared exact-boundary contract. This is a deliberate stricter malformed-input boundary, not a claim that the client rejects such bytes.

Matching source review at pinned revisions:

- AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`: `WorldSocket.cpp:CompressIfNeeded` prefixes `size()` before zlib and changes opcode to `SMSG_COMPRESSED_UPDATE_OBJECT`; `Player.cpp:11856–11900` writes `SMSG_MULTIPLE_MOVES` with a u32 size placeholder, four observed mini opcodes, and sets size to total packet bytes minus four. `UpdateData.cpp:48–69` builds ordinary object-update body.
- gtker `c649e09477528a36472f8c05baff60c0fc7db4d6`: `smsg_multiple_moves.wowm` declares both move envelopes and a mini-record candidate; its mini opcode declaration says `TODO UNKNOWN_ENUMERATOR Is this all?`. Generated Rust readers/writers agree on length prefixes and zlib wrapper, but mini reader ignores declared u8 length and compressed reader does not establish strict zlib input exhaustion. Attached compressed-move examples are tagged 1.12, not independent Wrath fixtures.
Implementation notes and focused public tests are in [`tests/spec_013.rs`](../../tests/spec_013.rs); independent literal fixtures and source derivations are in [`tests/fixtures/spec_013/README.md`](../../tests/fixtures/spec_013/README.md) and [`native-cases.md`](../../tests/fixtures/spec_013/native-cases.md). The envelope layer preserves inflated update bodies and bounded mini child bodies without claiming typed nested-message coverage. Tests compare exact bytes, sizes, malformed boundaries, independent zlib vectors, and compressed/uncompressed movement semantics; round trips supplement those checks. `make check` passed locally for this implementation. Hosted CI has not run; fuzz infrastructure is absent and properties do not claim fuzz assurance.

## Source-layout candidate appendix

Field order below is a research baseline, not an unchecked adoption of oracle
behavior. Scalars are little-endian unless framing/field evidence says
otherwise. `mask predicate` retains the source selector names; review whether
it tests any/all bits and its branch precedence. Optional tails and self-size
coverage require field-specific review. Specialized types and nested records
are indexed in [WIRE-TYPES.md](../WIRE-TYPES.md). Source constants/ranges are
observations, not automatically valid input restrictions.

### `SMSG_COMPRESSED_UPDATE_OBJECT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/gameobject/smsg_update_compressed_object.wowm:12–18`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_compressed_update_object.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

**Reference marks the body compressed; envelope/size boundaries require SPEC-013 review.**

```text
amount_of_objects: u32; count/length for objects
objects: Object[amount_of_objects]
```

### `SMSG_COMPRESSED_MOVES` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_multiple_moves.wowm:27–33`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_compressed_moves.rs`.

Attached source fixture cases: examples tagged 1.12; none establish a build-12340
literal. Native handler establishes the inflated boundary and record start.

**Native correction:** the leading u32 is inflated output length; after inflate,
records start immediately. Generated reader's extra post-inflate u32 contradicts
native client `0x7169A0` and must not be copied.

```text
inflated_length: u32
compressed_records: zlib stream yielding MiniMoveMessage[*payload remainder]
```

### `SMSG_MULTIPLE_MOVES` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_multiple_moves.wowm:20–25`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_multiple_moves.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
size: u32; self-size coverage requires review
moves: MiniMoveMessage[*payload remainder]
```
