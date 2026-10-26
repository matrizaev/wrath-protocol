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

Finish this contract and its acceptance criteria before Spec Loop implementation
starts. Spec Loop plan mode may revise the implementation plan; implementation,
checks, review, and repair do not edit the selected spec or approved plan in
place. Resolve any contract changes before restarting implementation.

- Row dispositions and evidence gaps: follow [CONTRACT.md](CONTRACT.md):
- Four-source comparison, exact revisions/functions, and adjudicated differences: follow [docs/oracles.md](../docs/oracles.md):
- Known-oracle-defect IDs and named local byte regressions:
- Remaining actionable evidence leads and review limits:
- Required project checks from `AGENTS.md` and `make check`, including architecture tests:
- Decoder arbitrary-input tests, fuzz target/smoke run, and explicitly reported unavailable infrastructure:
- Coverage row dispositions, frozen field tables, planned fixture IDs, and dossier links:

No guessed layout, server policy, or opaque forwarding may replace an admitted
codec contract. Evidence gaps and catalog-only rows follow `CONTRACT.md`; report
coverage limits without claiming unsupported behavior.

## References

- <Exact wow_messages/AzerothCore revisions and source/test/manual-helper locations.>
- <Captures or independently constructed fixtures with build/direction/opcode/conditions.>
