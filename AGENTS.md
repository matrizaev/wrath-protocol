# Agent instructions

## Work approach

- Read task-relevant source, tests, configuration, and documentation before editing. Search narrowly; avoid broad repository or research-source inspection without a task-specific reason.
- Make the smallest complete change. Preserve user data and unrelated work.
- Before changing code, trace affected behavior and failure paths. Review the final diff for scope, unintended effects, brittle assumptions, and accidental secret exposure.
- Treat shell commands as having the current user's access. Avoid commands that expose secrets or affect systems outside the task's scope.
- Never use destructive Git recovery commands (`reset`, `clean`, checkout, stash, or equivalents). Do not stage, commit, rewrite history, or push without explicit user authorization.

## Rust engineering

- Prefer borrowing underlying data (`&[T]`, `&str`, `Option<&T>`) and unique ownership. Avoid needless clones or `Rc`/`Arc`; use shared ownership only when borrowing becomes unreasonably complex.
- Use enums for mutually exclusive states and booleans for independent facts. Prefer named fields over opaque tuples, except for newtypes and clear local cases.
- Use `Option` for expected absence and `Result` when callers need failure context. Propagate errors; do not discard them or mask failures with fallback values.
- Make inferred types explicit when inference obscures conversions, parsing, or complex iterator results. Prefer iterator composition when clear; use loops when stateful work reads better.
- Use standard traits when their semantics fit; avoid ad hoc conversion APIs. Name conversions consistently (`as_`, `to_`, `into_`) and fallible constructors `try_new`.
- Expose public APIs only for real in-repository callers. Mark functions/types `#[must_use]` when ignoring results loses important behavior; derive standard traits when they fit the protocol type.
- Add dependencies only for implemented needs; review maintenance, license, MSRV/features, transitive cost, and supply-chain risk. Keep wire encoding explicit; do not add serde or logging to shape codec behavior.
- Make comments explain rationale rather than syntax.
- Avoid unstable Rust features and `panic::catch_unwind`.

## Project references

- **Overview and design:** [README](README.md) for the project map; [architecture](docs/architecture.md) for binding design and ownership; [bootstrap](docs/bootstrap.md) for shared foundations; [migration](docs/migration.md) for consumer-side boundaries.
- **Wire contracts and evidence:** [oracle policy](docs/oracles.md), [shared protocol contract](specs/CONTRACT.md), [known oracle defects](specs/KNOWN-ORACLE-BUGS.md), and [fixture conventions](tests/fixtures/README.md). Key reviewed evidence: [native login](docs/evidence/login-native-12340.md), [wire primitives](docs/evidence/wire-primitives-12340.md), and [wow_srp API](docs/evidence/srp-0.7-api.md).
- **Protocol scope and inventories:** [spec documentation index](specs/README.md), [feature-contract template](specs/TEMPLATE.md), [protocol plan](specs/PLAN.md), [message coverage](specs/COVERAGE.md), [wire-type research](specs/WIRE-TYPES.md), and [oracle source locators](specs/ORACLE-LOCATORS.md). Feature-specific contracts and evidence are linked from their owning entries.
- **Scoped instructions:** [source guidance](src/AGENTS.md) applies under `src/`; [test guidance](tests/AGENTS.md) applies under `tests/`.
