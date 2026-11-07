# wrath-protocol

`wrath-protocol` is a standalone, hand-maintained Rust protocol library. Its supported target and ownership boundaries are defined in the [protocol plan](specs/PLAN.md) and [architecture](docs/architecture.md).

## Documentation map

Each document below is the authority for its subject. Feature-specific decisions and evidence remain with their owning feature records; shared rules belong in the documents listed here.

- [Architecture](docs/architecture.md): crate boundaries, ownership, and enduring design decisions.
- [Protocol documentation index](specs/README.md): shared wire contract, plan, coverage, and supporting research records.
- [Oracle research policy](docs/oracles.md): source hierarchy, evidence review, and retained research artifacts.
- [Fixture conventions](tests/fixtures/README.md): byte evidence format and provenance.
- [Bootstrap status](docs/bootstrap.md): implemented shared foundations and known infrastructure gaps.
- [Consumer migration](docs/migration.md): Rustshire adoption boundaries and migration-specific concerns.
- [Agent instructions](AGENTS.md): repository-wide work and Rust guidance.

See [source guidance](src/AGENTS.md) and [test guidance](tests/AGENTS.md) for instructions scoped to those trees.
