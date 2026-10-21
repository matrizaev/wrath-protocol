# SPEC-010 opcode catalog fixture

`catalog.tsv` records each build-12340 candidate numeric slot, canonical name,
aliases, direction claims, review-only source findings, and codec state. It is an
independent metadata expectation for public catalog tests. Source findings are
fixture documentation only, not runtime catalog/API state. This is not packet
bytes, a native capture, or proof that every candidate is admitted by the client.

The 1,310 canonical numeric/name pairs were compared against AzerothCore's
`enum Opcodes : uint16` in `src/server/game/Server/Protocol/Opcodes.h` at
`015976f5298ad374c4e6f8a8d22665946cb4ec32`. Overlapping gtker names were
compared against `opcode_to_name` and Wrath directional dispatch at
`c649e09477528a36472f8c05baff60c0fc7db4d6`; four alternate gtker names remain
aliases on their single AzerothCore numeric record. Direction and research-only source-finding columns retain the reviewed snapshot
in `specs/COVERAGE.md`, including unresolved MSG candidates and the
teleport/calendar disputes. Codec-state columns track actual
later delivery: SPEC-014/015 and fourteen reviewed SPEC-016 payloads are marked
implemented. SPEC-017 adds25 query/inspect rows; SPEC-019 adds24 movement rows
with47 reviewed directions (23 bidirectional,034A server-only).034A's native
receiver corrects prior catalog-only label; absent gtker/AC body remains explicit.
BOOTME remains codec-free with `ReviewedCatalogOnly` evidence
from SPEC-016's bounded native endpoint review. SPEC-024 adds ten implemented
vehicle-body rows and three more `ReviewedCatalogOnly` dispositions after source
and native review. SPEC-026 marks A9 implemented with `CorrectionRequired`
evidence (native selector-1 and POSITION-width overrides) and AA implemented
with `LayoutCandidate` evidence; both retain their reviewed S→C catalog claims. This differs from `CatalogOnly`, which merely records absence
of a matching gtker declaration. Neither catalog-only status is codec coverage. SPEC-037 marks all twelve trade
rows (`0x0116–0x0121`) implemented after native/source review; the independent
codec-status snapshot changes do not alter their catalog direction/evidence columns.

`tests/spec_010.rs` compares every row against the public production catalog,
checks each numeric slot once, checks aliases do not create duplicate names, and
exercises width, direction, sentinel, extension, and unresolved-state behavior.
