# Specification lifecycle

Every protocol behavior change starts with a numbered spec in this directory.

## Documentation map

- [PLAN.md](PLAN.md): SPEC-001 through SPEC-071, implementation order and feature ownership, including approved out-of-order exceptions SPEC-069–071.
- [COVERAGE.md](COVERAGE.md): legacy reference-catalog inventory, native-source findings, 16 login message/direction pairs, source-name discrepancies, and special classifications. The runtime world count still requires native-disassembly reconciliation.
- [CONTRACT.md](CONTRACT.md): shared validation, native-trace, direction, and exact-byte acceptance requirements.
- [WIRE-TYPES.md](WIRE-TYPES.md): nested structure candidates, enum/flag catalogs, specialized helpers and all 324 reference update-field groups.
- [ORACLE-LOCATORS.md](ORACLE-LOCATORS.md): exact protocol-8/Wrath codec re-exports and 429 non-null receiver method locators.
- [KNOWN-ORACLE-BUGS.md](KNOWN-ORACLE-BUGS.md): confirmed corrections, independent regression bodies and unresolved discrepancies. Review before implementing; corrected field tables override faulty source candidates.

## Documentation authority

Use each document for one kind of protocol fact:

- [architecture.md](../docs/architecture.md) is authoritative for enduring crate boundaries and design decisions.
- [PLAN.md](PLAN.md) is authoritative for feature ownership and implementation order.
- [COVERAGE.md](COVERAGE.md) is authoritative for each opcode/message-direction row and its current disposition.
- Numbered specs are the wire contracts for their feature; specs under `implemented/` preserve delivery records and source findings. SPEC-070 records an earlier delivery now requiring audit under the native-trace rule. SPEC-071 is implemented under a bounded user-approved evidence exception for four quest rows; it does not transfer canonical ownership or claim full native compatibility. SPEC-042's S→C `0x03C6` body is valid empty under the active-handler rule; native EOF behavior remains untraced.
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

Later specs are planning contracts; source-layout candidates are not proof of
compatibility. [CONTRACT.md](CONTRACT.md) defines row admission and catalog-only
handling; [COVERAGE.md](COVERAGE.md) tracks row status. Never invent layouts or
count opaque forwarding as codec support.

## Lifecycle

- The active spec is the lowest-numbered unimplemented spec, except for a narrowly approved out-of-order exception recorded in PLAN.md. Follow CONTRACT.md for evidence gaps and full-coverage closure; follow PLAN.md for work order.
- SPEC-070 is a historical delivery record for 75 codecs and 57 reuses; it requires audit under the current native-trace rule. SPEC-071 is implemented under its explicit bounded amendment: four concordant wowdecomp/AzerothCore quest layouts are accepted despite native opcode-routing discrepancies; exhaustive trace and census work remain outside the slice. This does not claim full compatibility or complete canonical owners. SPEC-042's S→C `0x03C6` is a valid empty-body message under the active-handler rule; native EOF behavior remains untraced. SPEC-029 through SPEC-051 are implemented and archived; SPEC-071's approved scheduling exception ran before SPEC-037. SPEC-043 stand-state sender/receiver layouts have direct native traces. SPEC-044 has 24 codecs and two reviewed catalog-only dispositions. [SPEC-045](implemented/SPEC-045-channels-and-voice-control.md) has 40 directional codecs, five reviewed catalog-only dispositions, native/source review, and required local gates complete. SPEC-046 is archived with 31 directional codecs across 28 slots, one reviewed catalog-only row, 24 valid fixtures plus one malformed `u32::MAX` roster-count fixture, and twelve focused tests including separately constructed writes for every direction, decoder-tested string bounds, and flat wire-record fields ([review](../docs/evidence/spec-046-review.md), [fixture index](../tests/fixtures/spec_046/README.md)). SPEC-047 is archived with 15 directional guild-bank codecs, 32 independent fixtures, 20 focused tests including separately constructed exact-byte writes and encoded-length agreement, explicit log event type 4–9 selector coverage, NUL-inclusive native `GetString` capacity, missing-terminator, and maximum-plus-one S→C constructor regressions, exhaustive four-oracle review, and required local gates complete ([owner spec](implemented/SPEC-047-guild-banks.md), [fixture dossier](../tests/fixtures/spec_047/README.md)). SPEC-048 implements 19 directional codecs across 16 slots, with 26 independent fixtures, eleven public tests, full native/source review, no catalog-only rows, showlist count bounded by native ten-record storage, and required local gates complete ([owner spec](implemented/SPEC-048-petitions-and-tabards.md), [fixture dossier](../tests/fixtures/spec_048/README.md)). SPEC-049 implements 33 codecs across 32 slots / 38 directions, five reviewed catalog-only dispositions, 94 independent fixtures, and 37 public tests; native/source review includes no codec-local stable-name cap (codec accepts 80 content bytes plus NUL; native handler proceeds to state read without established later rejection) and state-dependent five-row stable-array capacity, with required local gates complete ([owner spec](implemented/SPEC-049-pets-and-stables.md), [native dossier](../docs/evidence/spec-049-review.md), [fixture dossier](../tests/fixtures/spec_049/README.md)). SPEC-050 is archived with twelve admitted directional codecs, two bounded reviewed catalog-only dispositions, 35 independent literals, eleven public tests, and per-row four-source evidence; capture, native EOF, fuzz, and hosted-CI assurance remain unclaimed. Numeric work resumes at SPEC-052. SPEC-051 resolves all 47 slots with 34 codec-bearing slots / 37 directions and 13 reviewed catalog-only dispositions. `0x046F` is catalog-only: native reads an 8-byte prefix but does not establish complete body length; wowm/AzerothCore three-u32 writers are not promoted to native proof. See [its owner spec](implemented/SPEC-051-battlegrounds-and-pvp.md), [native review](../docs/evidence/spec-051-review.md), and [fixture index](../tests/fixtures/spec_051/README.md). Other higher-numbered specs wait unless an exact approved exception applies. See [SPEC-070](implemented/SPEC-070-rustshire-provisional-message-slice.md), [SPEC-071](implemented/SPEC-071-rustshire-queued-feature-protocol-slice.md), [SPEC-029](implemented/SPEC-029-death-and-resurrection.md), [SPEC-030](implemented/SPEC-030-spell-casting-and-targets.md), [SPEC-031](implemented/SPEC-031-aura-cooldown-and-spell-state.md), [SPEC-032](implemented/SPEC-032-combat-spell-and-threat-logs.md), [SPEC-033](implemented/SPEC-033-spellbooks-talents-and-skills.md), [SPEC-034](implemented/SPEC-034-inventory-and-equipment.md), [SPEC-035](implemented/SPEC-035-vendors-banks-and-trainers.md), [SPEC-036](implemented/SPEC-036-loot-and-rolls.md), [SPEC-037](implemented/SPEC-037-trade.md), [SPEC-038](implemented/SPEC-038-auctions.md), [SPEC-039](implemented/SPEC-039-mail.md), [SPEC-040](implemented/SPEC-040-quests.md), [SPEC-041](implemented/SPEC-041-gossip-and-npc-dialog.md), and [SPEC-042](implemented/SPEC-042-groups-and-raids.md), [SPEC-043](implemented/SPEC-043-social-contacts-and-who.md), and [SPEC-044](implemented/SPEC-044-chat-and-emotes.md), and [SPEC-047](implemented/SPEC-047-guild-banks.md), and [SPEC-048](implemented/SPEC-048-petitions-and-tabards.md), and [SPEC-050](implemented/SPEC-050-progression-and-reputation.md).
- SPEC-069 remains a separate completed out-of-order exception. SPEC-071's scheduling and bounded evidence exceptions are specific to that slice and do not change the Rustshire queue. SPEC-042's `0x03C6` empty body follows the general active-handler rule and does not alter AzerothCore evidence precedence.
- Move completed specs to `implemented/` as history; delete original root-level
  files. Do not leave redirects, stubs, or duplicate copies. Search all repository
  references to old root path, repair inbound links and relative URLs to archived
  path, then verify none remain. Update roadmap and coverage statuses, retaining
  reviewed wire evidence and fixture IDs.
- Specs state observable wire behavior: direction, opcode, layout, conditional rules, errors, compatibility evidence, and acceptance tests.
- Feature specs follow the binding architecture, canonical modules and shared `codec` kernel. Record reuse and additions in the template's architecture section. Do not choose alternate general architecture, duplicate generic byte helpers, add runtime ownership, or weaken guards without an approved architecture change.
- Run `cargo test --test architecture` while changing structure and `make check` before completion. Hosted CI configuration does not prove hosted execution or branch protection.
- Keep specs cohesive and independently verifiable. Incremental delivery must not silently narrow complete build-12340 login/world coverage.
- Mandatory source comparison applies to every codec/framing implementation or change, including SPEC-001: inspect native build-12340 disassembly, pinned wowdecomp, matching AzerothCore, and wow_messages per message/direction/conditional branch. Binding priority: native disassembly, wowdecomp, AzerothCore, wow_messages. Native disassembly must establish direction and body layout for implemented codecs, subject to the active-handler empty-body rule and explicit bounded evidence exceptions. An active message-specific handler that performs its defined action without body reads establishes a valid empty-body layout when native routing/action is traced and wowdecomp plus matching AzerothCore handler/sender evidence corroborate as available. Missing, unsupported, or genuinely no-op handlers do not establish an empty body. Lower sources otherwise guide research/corroborate but cannot substitute for native proof; record disagreements with the controlling evidence. SPEC-070 has a scheduling exception only. SPEC-071 has one documented user-approved source-consensus exception for `0x018B`, `0x018D`, `0x018F`, and `0x0192`; do not generalize it. SPEC-042's S→C `0x03C6` valid empty body follows the active-handler rule; native EOF remains untraced. Do not copy server policy as native wire validity. Codec safety and quality gates remain unchanged.
- Record exact revisions/functions, comparison findings, contract decisions, native trace limits, and independent fixture/regression IDs. Document source gaps without claiming agreement. Missing native direction/layout evidence blocks only the affected codec and full-coverage claims; defer no-lead gaps and continue independently evidenced codec work. This is a manual gate, not implemented automation. See [docs/oracles.md](../docs/oracles.md#mandatory-source-hierarchy-and-comparison).

Use `TEMPLATE.md` for new specs. Allocate the next unused number after the full
spec history; never restart numbering or silently reuse an existing number.
If no unimplemented spec exists, draft the next cohesive protocol slice first;
do not implement behavior until its spec exists. New native-message discoveries
extend the coverage inventory and require an owning spec before full coverage
can be claimed.
