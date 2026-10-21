# SPEC-NNN: <message or wire behavior>

Status: unimplemented.

Prerequisites: <Earlier numbered specs; numeric implementation order still applies.>

Planning/evidence status: <Reviewed contract or explicit blocking evidence work.>

## Goal

<Observable build-12340 wire behavior and reason.>

## Scope

### Included

- Direction and message/opcode:
- Layout/codec behavior:
- Exact message/direction rows owned in `COVERAGE.md`:

### Excluded

- ...

## Architecture integration

Follow `docs/architecture.md` and `docs/bootstrap.md`; these choices are binding,
not feature-local decisions.

- Canonical owning family and cohesive feature modules:
- Existing shared `codec` helpers/types reused; necessary additions only:
- Evidenced lengths/counts, checked arithmetic, and nested byte boundaries:
- Decompression output limits, where relevant:
- Concrete owned message types, coupled invariants, and explicit body/packet/frame API:
- Typed owning errors retaining shared/dependency sources and raw values:
- Framing/envelope/crypto preparation boundaries and failure progress, where relevant:
- Dependencies/features/targets requiring concrete review and guard/matrix updates:
- Architectural deviations needing explicit user approval (none by default):

No feature-local generic byte engine, hidden cap, runtime/session framework,
generated source, or production oracle dependency. Advanced helpers
land only in numeric order; the shared bootstrap is not completion of later specs.

## Wire contract

Apply `CONTRACT.md`. Record a wire table for every admitted message direction;
do not infer a second direction from an opcode name or a matching-looking
layout. A shared table may be referenced by multiple directions only when the
evidence for each direction is recorded separately. Source-layout candidates
do not automatically establish a compatible wire contract.
Use `MUST` and `MUST NOT` for requirements, and `SHOULD` and `MAY` for
recommendations and optional behavior. Distinguish native-observed behavior from
repository policy and unresolved interpretation.

Use this shape for each message/direction, adding rows for every field and
conditional branch. Offsets may be relative to a nested record or expressed as
length formulas when preceding fields are conditional.

### `<message name>` — `<C→S or S→C>`

- Opcode and admission status:
- Boundary covered by the codec (`body`, `packet`, or `frame`):
- Total length (fixed value, range, or formula):

| Order / offset | Field | Wire representation | Presence / boundary | Read, write, and invalid-value behavior |
| --- | --- | --- | --- | --- |
|  |  |  |  |  |

Record field order, widths, signedness, endianness, bit layout, conditional
presence, nested byte boundaries, unknown-value handling and typed failures.
Public Rustdoc describes the API contract; this table and its cited evidence
remain the wire-layout record.

## Protocol boundary

- Protocol-specific types and validation:
- Caller-owned interpretation and policy:

## Acceptance tests

- Exact-byte read fixture:
- Exact-byte write fixture:
- Size/length and truncation cases:
- Every admitted message/direction and conditional branch:
- Differential/oracle check and independent evidence:

## Evidence and completion gate

- Row admission status: admitted wire message/direction, reviewed catalog-only/nonblocking, or unresolved/blocking:
- Catalog-only layouts, disputed directions and native-build applicability:
- Mandatory per-message/direction comparison of wowdecomp, AzerothCore, and wow_messages against native evidence, including conditional branches and helpers:
- Exact revisions/functions, agreement/disagreement, chosen contract and rationale:
- Evidence hierarchy and chosen source: native build-12340 disassembly first; pinned wowdecomp second; matching exercised AzerothCore third; wow_messages fourth. Native trace remains required. Record any gaps/reasons:
- Missing source paths, supporting evidence and decision; independent native evidence resolving any remaining ambiguity:
- Reviewed resolution and required independent evidence for each blocker:
- Known-oracle-defect IDs and named local byte regressions:
- Manual four-source hierarchy review completed; automation must not be claimed unless implemented:
- Required project checks from `AGENTS.md` and `make check`, including architecture tests:
- Decoder arbitrary-input tests, fuzz target/smoke run, and explicitly reported unavailable infrastructure:
- Coverage statuses, reviewed field tables and local fixture IDs to update:

No invented empty layout or opaque-only support may discharge an admitted
message's codec requirements. A reviewed catalog-only/nonblocking disposition
may leave codec scope only under the bounded evidence policy in `CONTRACT.md`;
it records no admitted build-12340 wire contract, not universal nonexistence.
Absence from one oracle, `STATUS_NEVER`, or an `UNUSED` name is insufficient.
Apply the mandatory review in `docs/oracles.md`: unresolved material conflicts
or evidence gaps block affected codec implementation and spec completion. Do not
adopt server policy as wire validity or count hand-constructed fixtures as proof
of disputed assumptions.

## References

- <Exact wow_messages/AzerothCore revisions and source/test/manual-helper locations.>
- <Captures or independently constructed fixtures with build/direction/opcode/conditions.>
