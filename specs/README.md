# Protocol documentation index

This directory separates shared protocol rules, coverage records, reference research, and feature-specific wire contracts. Each document below owns its subject; do not copy its shared rules into feature records.

- [PLAN.md](PLAN.md): protocol-wide target and coverage objective.
- [COVERAGE.md](COVERAGE.md): message/direction inventory, codec availability, and ownership.
- [CONTRACT.md](CONTRACT.md): shared wire validity, bounds, error behavior, and acceptance tests.
- [WIRE-TYPES.md](WIRE-TYPES.md): candidate nested structures and specialized wire-type research.
- [ORACLE-LOCATORS.md](ORACLE-LOCATORS.md): exact reference codec and receiver-method source locations.
- [KNOWN-ORACLE-BUGS.md](KNOWN-ORACLE-BUGS.md): confirmed reference defects and regression obligations.
- [TEMPLATE.md](TEMPLATE.md): structure for feature-specific wire contracts.

The [architecture](../docs/architecture.md) owns crate boundaries and implementation decisions. [Oracle policy](../docs/oracles.md) owns source comparison and evidence procedure. [Fixture conventions](../tests/fixtures/README.md) own byte-data format and provenance. Feature-specific contracts and evidence remain with their owning records.
