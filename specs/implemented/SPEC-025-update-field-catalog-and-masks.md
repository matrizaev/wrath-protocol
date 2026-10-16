# SPEC-025: Update-field catalog and masks

Status: implementation and evidence review complete; archived after passing local gates.

**Evidence disposition:** pinned wow_messages and AzerothCore review covers the
raw values-mask layout and all 324 named field ranges/types/component layouts.
Cached native build-12340 evidence establishes the 42-word mask limit, a
maximum observed 1,326-word object scan bound, update-object dispatch and
compressed-envelope routing. Raw mask storage preserves all 1,344 positions
addressable within 42 words; this does not claim client application of bits
beyond an object's scan bound. Native evidence does not establish per-field
semantic meaning. Named
views are reversible, source-backed interpretations of raw words and make no
gameplay claims. See [source/native review](../../tests/fixtures/spec_025/source-review.md).

Prerequisite: [SPEC-024](SPEC-024-vehicle-messages.md). Numeric order
applies; SPEC-025 owns no packet opcode. Packet payload ownership remains with
[SPEC-026](../SPEC-026-object-update-and-destruction.md).

## Goal and scope

Own build-12340 update-field indices, sparse values-mask representation and
named accessors for Object, Item, Container, Unit, Player, GameObject,
DynamicObject and Corpse. Own wire representations only; exclude sockets,
sessions, application conversions, persistence and gameplay policy. No
reference-code runtime dependency or ongoing source generator.

## Wire contract

- Values mask is u8 word count N, N little-endian u32 mask words, then one
  little-endian u32 value per set bit in ascending field-index order. Exact
  length: `1 + 4*N + 4*K`, where K is popcount. Native accepts N<=42, so raw
  mask storage represents up to 1,344 positions (indices 0..=1343), K<=1344,
  and maximum raw-format length 5545 bytes. Native object readers scan only the selected
  type's field count; AzerothCore's largest catalog ends at 1325. Raw storage
  does not infer object type or discard mask-representable tail bits.
- Decode accepts zero-padded mask words through N=42; canonical encode trims
  only trailing zero masks. Present zero remains present. Unknown representable
  indices, padding words, and partial multiword presence remain lossless in raw
  storage; named catalog access ends at the evidenced per-type spans.
- Named accessors are optional views over the same sparse words. Missing values
  are not fabricated; multiword readers distinguish absent, complete and
  `PartialField`. Typed interpretation never imposes DBC/gameplay ranges.
- Setters overwrite last-write-wins; zero retains presence; remove clears it.
  Array indices and spans are checked. Multiword and packed setters validate
  and reserve before mutation, preserving neighboring components and existing
  storage on returned error.
- Full GUID words are low then high. `VISIBLE_ITEM` uses 19 records of two
  words: entry u32 then two low/high u16 enchantments. `SKILL_INFO` uses 128
  records of three words, with paired u16 components; skill ID remains raw u16.
  `PLAYER_FIELD_BYTES2` remains reversible little-endian octets/raw u32 without
  semantic byte labels.

The complete field-group offsets, spans and source types are in
[WIRE-TYPES.md](../WIRE-TYPES.md). `OBJECT_FIELD_TYPE` is not required on a VALUES
delta. See [ORACLE-025](../KNOWN-ORACLE-BUGS.md#oracle-025-values-type-requirement-partial-guid-panic-and-record-ranges)
for reference defects and local policy.

## Implementation and API

`world::update::fields::{FieldIndex, UpdateFields, UpdateFieldError}` provides
bounded sorted sparse storage, raw word access, zero-presence semantics,
insert/overwrite/remove, complete and prefix mask decoding, canonical encoding,
exact size and low/high GUID access. Borrowed immutable/mutable family views
provide getter/setter pairs for all **324** catalog groups. Packed and record
views preserve component ordering and unknown representable raw values.

Implementation reuses shared `codec::{Reader, Writer}` and typed shared errors.
It adds no dependency, duplicate byte engine, application model or generated
source. Failure contracts and public API details are documented on the Rust
items and in the [implementation record](../../.codex/spec-025-implementation-plan.md).

## Evidence and fixtures

Pinned wow_messages: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
The [source/native review](../../tests/fixtures/spec_025/source-review.md) records
exact helper/writer functions, comparison results, each of 324 absolute spans,
inheritance/padding, record layouts, the `PLAYER_FIELD_BYTES2` conflict,
native artifact identity/locators, evidence limits and decisions.

The [fixture dossier](../../tests/fixtures/spec_025/README.md) lists 17 independent
synthetic literals, including native max-count/max-index boundaries and rejected
count 43. Fixtures are not packet captures; expected bytes are not built with an
oracle encoder.

Public tests in `tests/spec_025.rs` cover exact bytes, zero/padding/trailing,
maximum index/count representation, prefixes, arbitrary input, family and
inheritance boundaries, array endpoints/max-plus-one, packed neighbors, both
record layouts, reversible octets and partial GUID behavior. No approved fuzz
target/smoke infrastructure exists; arbitrary-input tests are not fuzz
assurance.

## Completion and known limits

Review confirms the generic raw layout against both pinned source oracles,
then applies native build-12340's 42-word count ceiling. Native trace also shows
object-type scan bounds (maximum observed 1326), without establishing field
semantics or client application of the remaining mask-representable tail bits.
These are explicit contract limits; raw APIs preserve bytes and avoid semantic
claims. `PLAYER_FIELD_BYTES2` exposes octets only because source metadata
conflicts; unknown bytes stay accessible through raw u32 methods.

All local gates pass: focused SPEC-025 tests (12), architecture tests (13),
nightly format check, all-target/all-feature Clippy, all-feature tests/doctests,
warning-denied rustdoc, and `make check`. Hosted CI, fuzz assurance, native
execution, packet captures and field-level native semantics are not claimed.
