# Specification lifecycle

Every protocol behavior change starts with a numbered spec in this directory.

## Documentation map

- [PLAN.md](PLAN.md): SPEC-001 through SPEC-071, implementation order and feature ownership, including approved out-of-order exceptions SPEC-069–071.
- [COVERAGE.md](COVERAGE.md): all 1,310 observed world opcode slots and16 login message/direction pairs, aliases, evidence gaps and special classifications.
- [CONTRACT.md](CONTRACT.md): shared validation, direction, evidence and exact-byte acceptance requirements.
- [WIRE-TYPES.md](WIRE-TYPES.md): nested structure candidates, enum/flag catalogs, specialized helpers and all 324 reference update-field groups.
- [ORACLE-LOCATORS.md](ORACLE-LOCATORS.md): exact protocol-8/Wrath codec re-exports and 429 non-null receiver method locators.
- [KNOWN-ORACLE-BUGS.md](KNOWN-ORACLE-BUGS.md): confirmed corrections, independent regression bodies and unresolved discrepancies. Review before implementing; corrected field tables override faulty source candidates.

## Documentation authority

Use each document for one kind of protocol fact:

- [architecture.md](../docs/architecture.md) is authoritative for enduring crate boundaries and design decisions.
- [PLAN.md](PLAN.md) is authoritative for feature ownership and implementation order.
- [COVERAGE.md](COVERAGE.md) is authoritative for each opcode/message-direction row and its current disposition.
- Numbered specs are the wire contracts for their feature; specs under `implemented/` preserve completion records and evidence maturity. SPEC-070 is archived as a provisional-delivery record; SPEC-071 is an unimplemented provisional-delivery plan. Neither transfers canonical ownership or promotes evidence by itself.
- [tests/fixtures/README.md](../tests/fixtures/README.md) defines byte-evidence conventions; feature fixture dossiers record bytes, provenance and expected observations.
- [docs/bootstrap.md](../docs/bootstrap.md) records implemented foundations, local verification results and unavailable infrastructure.
- Rustdoc documents the consumer-facing Rust API. It complements, but does not replace, the spec's wire contract and evidence.

This file describes navigation and lifecycle, not a second status ledger. The
root README is a project overview; avoid copying rolling spec counts or per-row
status into it. Use the documents above for current facts.

The [SPEC-001–009 research handoff](../docs/evidence/spec-001-009-readiness.md)
records reviewed contracts and fixtures. SPEC-010's catalog snapshot is tracked
separately in `tests/fixtures/spec_010/catalog.tsv`. Follow the approved SPEC-008
policy: trust wow_srp, document and accept its known panics, and test our
adaptation rather than upstream crypto or RNG.

Later specs are planning contracts with explicit evidence obligations;
source-layout candidates are not proof of compatibility. Distinguish missing
reference layouts from reviewed `catalog-only / nonblocking` dispositions using
[CONTRACT.md](CONTRACT.md): only evidence-closed rows leave codec scope; unresolved
candidates are provisional research states that block affected codec work and
spec completion, not final coverage dispositions. Preserve every resolved
disposition in COVERAGE.md. Never invent layouts for catalog-only rows or count
opaque forwarding as codec support.

## Lifecycle

- The active spec is the lowest-numbered unimplemented spec, except for a narrowly approved out-of-order exception recorded in PLAN.md.
- SPEC-070 is archived as a completed provisional-delivery record under its user-approved exception: 75 new codecs and 57 reused codecs. SPEC-071 is an approved, unimplemented full queued-Rustshire protocol slice; run it next, before SPEC-037 begins. SPEC-036 is implemented and archived. Delivery does not itself promote evidence or complete canonical owners. SPEC-029 through SPEC-036 are implemented and archived; SPEC-071 runs before numeric work resumes at SPEC-037. Other higher-numbered specs wait unless an exact approved exception applies. See [SPEC-070](implemented/SPEC-070-rustshire-provisional-message-slice.md), [SPEC-071](SPEC-071-rustshire-queued-feature-protocol-slice.md), [SPEC-029](implemented/SPEC-029-death-and-resurrection.md), [SPEC-030](implemented/SPEC-030-spell-casting-and-targets.md), [SPEC-031](implemented/SPEC-031-aura-cooldown-and-spell-state.md), [SPEC-032](implemented/SPEC-032-combat-spell-and-threat-logs.md), [SPEC-033](implemented/SPEC-033-spellbooks-talents-and-skills.md), [SPEC-034](implemented/SPEC-034-inventory-and-equipment.md), [SPEC-035](implemented/SPEC-035-vendors-banks-and-trainers.md), and [SPEC-036](implemented/SPEC-036-loot-and-rolls.md).
- SPEC-069 remains a separate completed out-of-order exception. SPEC-071 is a separate unimplemented exception scheduled next, before SPEC-037; it does not change the Rustshire queue.
- Move completed specs to `implemented/` as history; delete original root-level
  files. Do not leave redirects, stubs, or duplicate copies. Search all repository
  references to old root path, repair inbound links and relative URLs to archived
  path, then verify none remain. Update roadmap and coverage statuses, retaining
  reviewed wire evidence and fixture IDs.
- Specs state observable wire behavior: direction, opcode, layout, conditional rules, errors, compatibility evidence, and acceptance tests.
- Feature specs follow the binding architecture, canonical modules and shared `codec` kernel. Record reuse and additions in the template's architecture section. Do not choose alternate general architecture, duplicate generic byte helpers, add runtime ownership, or weaken guards without an approved architecture change.
- Run `cargo test --test architecture` while changing structure and `make check` before completion. Hosted CI configuration does not prove hosted execution or branch protection.
- Keep specs cohesive and independently verifiable. Incremental delivery must not silently narrow complete build-12340 login/world coverage.
- Mandatory source comparison applies to every codec/framing implementation or change, including SPEC-001: inspect both wow_messages and AzerothCore per message/direction/conditional branch. Binding priority: applicable native build-12340 evidence first (especially reviewed original-client disassembly), matching exercised AzerothCore packet code second, wow_messages third. Native observations control over source conflicts; if native is silent, prefer AzerothCore over wow_messages. Never copy server policy as native wire validity. SPEC-070 and SPEC-071 are the only current provisional evidence exceptions, each limited to its exact selected rows: provisional delivery may use one complete pinned source after native-first review, preferring AzerothCore and using wow_messages only where AzerothCore lacks a complete applicable contract. Record gaps and do not claim native compatibility. Codec safety and quality requirements remain unchanged.
- Record exact revisions/functions, comparison findings, contract decisions and independent fixture/regression IDs. Document missing source paths and supporting evidence without claiming agreement; material layout/direction/native-applicability ambiguity remaining after applying the hierarchy requires independent native evidence. Material unresolved gaps/conflicts block affected implementation and spec completion, except explicitly provisional SPEC-070/071 rows with a complete selected-source shape. This is a manual gate, not implemented automation. See [docs/oracles.md](../docs/oracles.md#mandatory-two-source-implementation-review).

Use `TEMPLATE.md` for new specs. Allocate the next unused number after the full
spec history; never restart numbering or silently reuse an existing number.
If no unimplemented spec exists, draft the next cohesive protocol slice first;
do not implement behavior until its spec exists. New native-message discoveries
extend the coverage inventory and require an owning spec before full coverage
can be claimed.
