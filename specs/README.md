# Specification lifecycle

Every protocol behavior change starts with a numbered spec in this directory.

## Complete coverage roadmap

- [PLAN.md](PLAN.md): SPEC-001 through SPEC-069, implementation order and feature ownership, including SPEC-069's approved out-of-order exception.
- [COVERAGE.md](COVERAGE.md): all 1,310 observed world opcode slots and16 login message/direction pairs, aliases, evidence gaps and special classifications.
- [CONTRACT.md](CONTRACT.md): shared validation, direction, evidence and exact-byte acceptance requirements.
- [WIRE-TYPES.md](WIRE-TYPES.md): nested structure candidates, enum/flag catalogs, specialized helpers and all 324 reference update-field groups.
- [ORACLE-LOCATORS.md](ORACLE-LOCATORS.md): exact protocol-8/Wrath codec re-exports and 429 non-null receiver method locators.
- [KNOWN-ORACLE-BUGS.md](KNOWN-ORACLE-BUGS.md): confirmed corrections, independent regression bodies and unresolved discrepancies. Review before implementing; corrected field tables override faulty source candidates.

**SPEC-001 through SPEC-020 are implemented and archived. SPEC-069 is also
implemented and archived under its explicitly approved out-of-order exception.
SPEC-016 has 14 admitted message codecs and a reviewed BOOTME catalog-only /
nonblocking disposition from [native endpoint review](../tests/fixtures/spec_016/native-bootme.md).
It is archived. SPEC-017 implements25 admitted opcode rows /26 query bodies;
eight additional rows have reviewed catalog-only / nonblocking dispositions in
[bounded native review](../tests/fixtures/spec_017/native-catalog-review.md).
[Archived SPEC-017](implemented/SPEC-017-queries-and-template-responses.md)
records signed item counts, full templates, native19-slot inspect updates,
independent fixtures and passing local gates. SPEC-018 implements shared
movement information with raw integer fall time and ordered jump slots A/B;
[archived spec](implemented/SPEC-018-movement-info.md) records130 literal shapes
and eight public tests. SPEC-019 adds24 movement bodies /47 directions, including
native S→C034A; [archived spec](implemented/SPEC-019-player-movement.md) and
[evidence/fixtures](../tests/fixtures/spec_019/README.md) record resolved contracts,
28 public tests and passing local gates. [Archived SPEC-020](implemented/SPEC-020-movement-control-and-acknowledgements.md)
implements80 admitted opcode
rows /81 directions, with33 public tests and one doctest. [Final contracts](../tests/fixtures/spec_020/contracts.md)
and [bounded catalog review](../tests/fixtures/spec_020/catalog-review.md) close
all98 assigned rows, including18 reviewed catalog-only/nonblocking dispositions.
[Computed-opcode correction](../tests/fixtures/spec_020/native-computed-opcodes.md)
admits00E0 after tracing original console arithmetic and sender.
It is archived. SPEC-021 is next; no later codec work is claimed. SPEC-015's per-message
codecs, independent fixtures, focused
tests, and local quality gates are recorded in
[its archived spec](implemented/SPEC-015-character-screen.md) and
[fixture dossier](../tests/fixtures/spec_015/README.md). `SMSG_MULTIPLE_PACKETS`
(`0x04CD`) belongs to SPEC-068 because its unlength-delimited children require
full typed dispatch.
ORACLE-013 records native correction to the gtker compressed-movement reader.
SPEC-011's
native nonminimal-header acceptance evidence and quality gates are recorded in
[its archived spec](implemented/SPEC-011-world-framing.md) and the
[native dossier](../docs/evidence/login-native-12340.md). SPEC-012's independent
header vectors, source review, wrapper/progress tests, and quality gates are in
[its archived spec](implemented/SPEC-012-wrath-header-cryptography.md) and
[fixture dossier](../tests/fixtures/spec_012/README.md). SPEC-014's authentication
and addon codecs, public byte tests, wire evidence and verification status are
recorded in [its archived spec](implemented/SPEC-014-world-authentication-and-addons.md)
and [fixture dossier](../tests/fixtures/spec_014/README.md). Other later feature
specs remain unimplemented. Catalog and credential results and quality gates
appear in [bootstrap](../docs/bootstrap.md).
Read [docs/architecture.md](../docs/architecture.md) for binding decisions and
[docs/bootstrap.md](../docs/bootstrap.md) for implemented foundations/reuse.
[SPEC-001–009 handoff](../docs/evidence/spec-001-009-readiness.md) records reviewed
protocol/API contracts and literal fixtures. SPEC-010's catalog snapshot is
tracked separately in `tests/fixtures/spec_010/catalog.tsv`. SPEC-008 follows the approved policy:
trust wow_srp, document/accept dependency panics, and test our adaptation rather
than upstream crypto/RNG.
Later specs are planning contracts with explicit evidence obligations;
source-layout candidates are not proof of compatibility. Distinguish missing
reference layouts from reviewed `catalog-only / nonblocking` dispositions using
[CONTRACT.md](CONTRACT.md): only evidence-closed rows leave codec scope; unresolved
candidates are provisional research states that block affected codec work and
spec completion, not final coverage dispositions. Preserve every resolved
disposition in COVERAGE.md. Never invent layouts for catalog-only rows or count
opaque forwarding as codec support.

## Lifecycle

- The active spec is the lowest-numbered unimplemented spec.
- Implement only the active spec. Higher-numbered specs wait.
- Move completed specs to `implemented/` as history; delete original root-level
  files. Do not leave redirects, stubs, or duplicate copies. Search all repository
  references to old root path, repair inbound links and relative URLs to archived
  path, then verify none remain. Update roadmap and coverage statuses, retaining
  reviewed wire evidence and fixture IDs.
- Specs state observable wire behavior: direction, opcode, layout, conditional rules, errors, compatibility evidence, and acceptance tests.
- Feature specs follow the binding architecture, canonical modules and shared `codec` kernel. Record reuse and additions in the template's architecture section. Do not choose alternate general architecture, duplicate generic byte helpers, add runtime ownership, or weaken guards without an approved architecture change.
- Run `cargo test --test architecture` while changing structure and `make check` before completion. Hosted CI configuration does not prove hosted execution or branch protection.
- Keep specs cohesive and independently verifiable. Incremental delivery must not silently narrow complete build-12340 login/world coverage.
- Mandatory two-source review applies to every codec/framing implementation or change, including SPEC-001: inspect both wow_messages and AzerothCore per message/direction/conditional branch. Treat matching, exercised AzerothCore packet code as primary operational wire evidence, subject to stronger native-client evidence; never copy server policy as wire validity.
- Record exact revisions/functions, comparison findings, contract decisions and independent fixture/regression IDs. Document missing source paths and supporting evidence without claiming agreement; remaining layout/direction/native-applicability ambiguity requires independent native evidence. Material unresolved gaps/conflicts block affected implementation and spec completion. This is a manual gate, not implemented automation. See [docs/oracles.md](../docs/oracles.md#mandatory-two-source-implementation-review).

Use `TEMPLATE.md` for new specs. Allocate the next unused number after the full
spec history; never restart numbering or silently reuse an existing number.
If no unimplemented spec exists, draft the next cohesive protocol slice first;
do not implement behavior until its spec exists. New native-message discoveries
extend the coverage inventory and require an owning spec before full coverage
can be claimed.
