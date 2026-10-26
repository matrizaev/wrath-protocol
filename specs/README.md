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

Numbered specs freeze feature wire contracts and acceptance criteria before implementation. Fixture dossiers hold measured byte evidence and verification results. Rustdoc documents the consumer-facing API; neither replaces the frozen contract.

## Lifecycle and ordering

Spec location is lifecycle authority:

- A numbered spec in `specs/implemented/` is implemented and archived. Its `Status: implemented` or `Status: complete` line is supporting evidence; location remains authoritative. Archival does not claim complete native protocol coverage. Keep unresolved catalog audits, evidence limits, and compatibility gaps in the owning spec.
- Among numbered specs directly in `specs/`, the lowest-numbered file is active; every higher-numbered file is unimplemented. Status lines are supporting evidence only and never select the active spec. Do not infer active work from a plan, evidence note, or another document.
- The `.spec-loop.toml` finish action replaces the selected spec's `Status:` line with `Status: implemented.` before moving it to `specs/implemented/`; keep the key format compatible with its GNU sed action.
- Do not copy lifecycle classifications or a “next spec” number into other documents. Numeric order follows the numbered files in these locations.
- Out-of-order work requires explicit approval and remains limited to the exception documented in the owning spec. SPEC-069–071 are historical approved exceptions; they do not change the remaining numeric order or canonical ownership.

Use the numbered files themselves to read the queue in order. Allocate new numbers after the full spec history; never reuse a number. If no unarchived spec remains, draft the next cohesive protocol slice before implementation.

A spec's wire contract and acceptance criteria must be implementation-ready before Spec Loop starts. Spec Loop plan mode may create or revise the selected implementation plan; plan approval hands that fixed plan to implementation. During implementation, checks, review, and repair, treat the selected spec and approved plan as read-only. No implementation step may require editing either in place. If new evidence contradicts them, stop and return to planning; resolve required spec-contract changes outside the implementation run, then reapprove the plan before resuming.

The Spec Loop owns archival. Do not move, rename, delete, or manually edit the selected spec to simulate archival. After checks and review approve completion, let configured Spec Loop actions archive the spec unchanged; configured completion actions may update its lifecycle line after review. Before archival, retain byte fixtures and evidence in their permitted dossiers, update per-message dispositions in COVERAGE.md, and verify inbound links/relative URLs. Do not duplicate lifecycle classifications or current/next spec numbers in other documents.

## Evidence and implementation rules

Later specs are planning contracts; source-layout candidates are not proof of compatibility. Follow [CONTRACT.md](CONTRACT.md) and [docs/oracles.md](../docs/oracles.md#mandatory-source-hierarchy-and-comparison) before implementing or changing a codec/framing rule. Native build-12340 disassembly has priority, followed by pinned wowdecomp, matching AzerothCore, and wow_messages. Record exact sources, trace limits, decisions, and independent fixture IDs in the owning spec or dossier. Missing native evidence blocks only affected compatibility claims; continue independently evidenced work.

An active message-specific native handler that performs its defined action without reading/writing body fields can establish a valid empty-body layout when routing and action are traced and available corroborating sources agree. Missing, unsupported, or no-op handlers do not establish an empty body. This rule does not establish native EOF/trailing-byte behavior. Bounded user-approved evidence exceptions remain specific to their owning specs; do not generalize them.

Specs state observable wire behavior: direction, opcode, layout, conditional rules, errors, evidence, and acceptance tests. Follow the binding [architecture](../docs/architecture.md), canonical modules, and shared `codec` kernel. Do not add runtime ownership, duplicate generic byte helpers, or weaken guards without an approved architecture change.

Use [TEMPLATE.md](TEMPLATE.md) for new specs. The catalog plan is not proof of native packet coverage. Never invent layouts or count opaque forwarding as codec support. See [COVERAGE.md](COVERAGE.md) for row ownership/dispositions and [PLAN.md](PLAN.md) for protocol-wide acceptance scope.
