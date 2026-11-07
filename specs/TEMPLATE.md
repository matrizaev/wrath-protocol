# SPEC-NNN: <message or wire behavior>

Status: unimplemented.

Prerequisites: <feature-specific dependency, if any.>

## Goal

<Observable build-12340 wire behavior and purpose.>

## Scope

### Included

- Message and direction:
- Opcode and codec boundary (`body`, `packet`, or `frame`):
- Exact `COVERAGE.md` rows owned:

### Excluded

- ...

## Implementation integration

Follow the binding choices in [architecture.md](../docs/architecture.md). Record only feature-specific decisions here.

- Canonical owning family and message modules:
- Existing shared types/helpers reused:
- New shared primitive needed and first concrete use:
- Coupled invariants requiring validation:
- Feature-specific error context or failure effects:
- Dependencies or architectural changes requiring review:

## Wire contract

Apply the [shared contract](CONTRACT.md) and [oracle policy](../docs/oracles.md). Record the reviewed behavior for each admitted direction; do not infer direction or layout from names or source declarations alone. Distinguish native-observed behavior from repository API policy and unresolved interpretation.

### `<message name>` — `<C→S or S→C>`

- Opcode and row disposition:
- Codec boundary (`body`, `packet`, or `frame`):
- Total length (fixed value, range, or formula):
- Evidence record and fixture IDs:

| Order / offset | Field | Wire representation | Presence / boundary | Read, write, and invalid-value behavior |
| --- | --- | --- | --- | --- |
|  |  |  |  |  |

Add rows for every field and conditional branch. Record widths, signedness, endianness, selectors, nested boundaries, unknown-value behavior, and typed failures. Public Rustdoc documents the API; this table documents the feature-specific wire contract.

## Protocol boundary

- Protocol-specific validation and representation:
- Caller-owned interpretation and policy:

## Feature-specific verification

List independent fixtures and named cases needed beyond the shared acceptance matrix in [CONTRACT.md](CONTRACT.md):

- Read fixture IDs and expected public fields/errors:
- Independently constructed write fixture IDs:
- Branch-specific values, limits, and regressions:
- Structured/arbitrary input cases, if relevant:

## Evidence record

Record exact source revisions, native function ranges/instructions, helper paths, adjudicated differences, fixture derivations, and remaining evidence limits. Follow [docs/oracles.md](../docs/oracles.md); consult [known oracle defects](KNOWN-ORACLE-BUGS.md). Link the owning [coverage row](COVERAGE.md) and fixture dossier.

## References

- <Pinned reference revisions and relevant source locations.>
- <Native evidence and independently constructed fixtures.>
