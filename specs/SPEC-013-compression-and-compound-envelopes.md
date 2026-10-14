# SPEC-013: Compression and compound packet envelopes

Status: unimplemented.

**Planning/evidence status:** source-backed candidate contracts and explicit
blocking research obligations; not a claim of completed compatibility.

Prerequisites: [SPEC-012](implemented/SPEC-012-wrath-header-cryptography.md). Numeric implementation order still applies.

## Goal

Define bounded zlib and nested-packet envelopes used by object updates and movement, including catalog-only aggregate forms.

## Scope

Own the following 4 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x01F6` | `SMSG_COMPRESSED_UPDATE_OBJECT` | S→C | gt-layout |
| `0x02FB` | `SMSG_COMPRESSED_MOVES` | S→C | gt-layout |
| `0x04CD` | `SMSG_MULTIPLE_PACKETS` | S→C | catalog-only |
| `0x051E` | `SMSG_MULTIPLE_MOVES` | S→C | gt-layout |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- SMSG_COMPRESSED_UPDATE_OBJECT carries a little-endian u32 inflated-body length and a zlib stream encoding an SMSG_UPDATE_OBJECT body. Compression threshold and level are caller policy, not wire compatibility rules.
- SMSG_MULTIPLE_MOVES and SMSG_COMPRESSED_MOVES require separately verified aggregate-size and per-mini-message length contracts. AzerothCore's mini-message u8 size excludes that size octet and includes u16 subopcode plus payload; gtker's self-size metadata must not be copied without verification.
- The gtker mini opcode enum is not evidence that only four mini layouts exist. Inventory all native inner opcodes and their conditional payloads; preserve or explicitly reject safely bounded unknown inner messages. Compressed output needs verified stream boundaries and inflated-length semantics.
- SMSG_MULTIPLE_PACKETS is catalog-only in the supplied gtker snapshot. Its subheader format/direction and nesting rules are blocked on evidence; do not reuse the mini-movement format by name analogy.
- Require a documented compression dependency/security review before implementation: format/checksum support, maintained backend, panic/unsafe surface, output-limit enforcement, concatenated-stream behavior, and reproducible known vectors. Do not add a library speculatively.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Independently construct zlib streams for empty, one-object, and multiple-object bodies; verify declared output length before decoding nested data.
- Test truncated stream/checksum, extra compressed bytes, output shorter/longer than declared, decompression output-limit exhaustion, nested-size overflow, and inner packets crossing outer boundaries.
- Use two mini messages with different packed-GUID lengths and asymmetric counters; prove size exclusions and compressed/uncompressed semantic agreement against independent bytes.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `src/server/game/Server/WorldSocket.cpp: CompressIfNeeded`
- `src/server/game/Entities/Player/Player.cpp: SMSG_MULTIPLE_MOVES`
- `wow_message_parser/wowm/world/movement/smsg/smsg_multiple_moves.wowm`

Blocking rows (1):

- `0x04CD` `SMSG_MULTIPLE_PACKETS` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.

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

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

**Reference marks the body compressed; envelope/size boundaries require SPEC-013 review.**

```text
size: u32; self-size coverage requires review
moves: MiniMoveMessage[*payload remainder]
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
