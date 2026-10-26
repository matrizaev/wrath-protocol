# Specification lifecycle

Every protocol behavior change starts with a numbered spec in this directory.

## Documentation map

- [PLAN.md](PLAN.md): protocol-wide target, ownership rules, and acceptance scope.
- [COVERAGE.md](COVERAGE.md): observed opcode/message-direction inventory and each row's disposition.
- [CONTRACT.md](CONTRACT.md): shared validation, native-trace, direction, and exact-byte acceptance requirements.
- [WIRE-TYPES.md](WIRE-TYPES.md): nested structure candidates, enum/flag catalogs, specialized helpers, and update-field groups.
- [ORACLE-LOCATORS.md](ORACLE-LOCATORS.md): exact protocol-8/Wrath codec re-exports and receiver-method locators.
- [KNOWN-ORACLE-BUGS.md](KNOWN-ORACLE-BUGS.md): confirmed corrections, independent regression bodies, and unresolved discrepancies.
- [docs/architecture.md](../docs/architecture.md): binding crate boundaries and design decisions.
- [docs/bootstrap.md](../docs/bootstrap.md): shared foundations, development checks, and infrastructure limits.
- [tests/fixtures/README.md](../tests/fixtures/README.md): byte-evidence conventions; feature fixture dossiers record bytes, provenance, and expected observations.

Numbered specs own feature wire contracts and delivery evidence. Rustdoc documents the consumer-facing API. Neither replaces the owning spec's wire contract.

## Lifecycle and ordering

Spec location is lifecycle authority:

- A numbered spec directly in `specs/` is not archived; its own status and evidence describe its work state.
- A numbered spec in `specs/implemented/` is archived. Its `Status: implemented` or `Status: complete` line is corroborating evidence, not a second status source. Archival does not claim complete native protocol coverage; unresolved catalog audits, evidence limits, and compatibility gaps stay documented in the owning spec.
- Keep the status line in unarchived specs in the template's exact form, `Status: unimplemented.` The `.spec-loop.toml` finish action replaces any `Status:` line with `Status: implemented.` before archival; keep the key format compatible with that GNU sed action.
- The next in-order spec is the lowest-numbered numbered spec directly in `specs/`, excluding `implemented/`. No document should copy or maintain a separate “next spec” number.
- Out-of-order work requires explicit approval and remains limited to the exception documented in the owning spec. SPEC-069–071 are historical approved exceptions; they do not change numeric order or canonical ownership.

Use the numbered files themselves to read the queue in order. Allocate new numbers after the full spec history; never reuse a number. If no unarchived spec remains, draft the next cohesive protocol slice before implementation.

The Spec Loop owns archival. Do not move, rename, delete, or manually edit the selected active spec to simulate archival. After checks and review approve completion, its configured GNU sed action changes the status line to `Status: implemented.` and the archive transition moves the spec to `specs/implemented/`, preserving its filename. Before review, retain reviewed wire evidence and fixture IDs, update per-message dispositions in COVERAGE.md, and verify inbound links/relative URLs. Do not duplicate spec lifecycle status in the root README, PLAN.md, or docs/bootstrap.md.

## Evidence and implementation rules

Later specs are planning contracts; source-layout candidates are not proof of compatibility. Follow [CONTRACT.md](CONTRACT.md) and [docs/oracles.md](../docs/oracles.md#mandatory-source-hierarchy-and-comparison) before implementing or changing a codec/framing rule. Native build-12340 disassembly has priority, followed by pinned wowdecomp, matching AzerothCore, and wow_messages. Record exact sources, trace limits, decisions, and independent fixture IDs in the owning spec or dossier. Missing native evidence blocks only affected compatibility claims; continue independently evidenced work.

An active message-specific native handler that performs its defined action without reading/writing body fields can establish a valid empty-body layout when routing and action are traced and available corroborating sources agree. Missing, unsupported, or no-op handlers do not establish an empty body. This rule does not establish native EOF/trailing-byte behavior. Bounded user-approved evidence exceptions remain specific to their owning specs; do not generalize them.

Specs state observable wire behavior: direction, opcode, layout, conditional rules, errors, evidence, and acceptance tests. Follow the binding [architecture](../docs/architecture.md), canonical modules, and shared `codec` kernel. Do not add runtime ownership, duplicate generic byte helpers, or weaken guards without an approved architecture change.

Use [TEMPLATE.md](TEMPLATE.md) for new specs. The catalog plan is not proof of native packet coverage. Never invent layouts or count opaque forwarding as codec support. See [COVERAGE.md](COVERAGE.md) for row ownership/dispositions and [PLAN.md](PLAN.md) for protocol-wide acceptance scope.
