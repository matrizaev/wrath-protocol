# SPEC-070 — Rustshire world-message slice

**Status:** Historical delivery record; native-trace audit required under the current rule. The bounded slice added 75 codecs and reused 57 existing codecs, with tests. That delivery does not establish that native disassembly directly proves every codec's direction and body layout. SPEC-033 through SPEC-037 were later implemented and archived after canonical reviews; numeric work resumed at SPEC-037 and now continues at SPEC-038. Archiving did not transfer canonical opcode ownership.

**Delivery class:** Historical consumer-enablement work. Runtime availability is binary and carries no source-maturity label. Native disassembly must establish direction and body layout before a codec is accepted as implemented.

**Order exception:** User-approved bounded out-of-order implementation, now delivered. The exception covered only selected rows and retained canonical payload ownership in existing feature specs. SPEC-070 scheduled and gated this slice; it did not duplicate or transfer opcode ownership.

## Current status and remaining gaps

No selected-codec implementation tasks remain identified. `make check` passes on
current worktree: nightly formatting, all-target/all-feature Clippy, tests and
doctests, architecture tests, and warning-denied rustdoc. This establishes local
build/test health only.

Current acceptance gaps:

- No packet captures or client execution; native evidence is static disassembly
  review. Do not claim capture-verified or full build-12340 compatibility.
- No hosted CI result and no fuzz infrastructure/smoke run. Arbitrary-input
  tests do not equal fuzz assurance.
- SPEC-032–036 are implemented and archived after canonical reviews. SPEC-034
  resolved its ten selected inventory bodies and `0x00AF`; SPEC-035 completed its
  selected vendor and canonical trainer, bank, transfer, and auction coverage.
  SPEC-040–041, SPEC-050, SPEC-056, and SPEC-070 selected rows require review
  against the current native-trace rule; source findings remain in their dossiers.
- Rustshire provider migration and consumer integration remain Rustshire-owned
  and unverified here. Preserve opcode-first selection, unmatched behavior, and
  no fallback after decode errors.
- Full protocol coverage remains open. SPEC-001–037 are implemented and
  archived; numeric work resumes at SPEC-038. The 75-row slice covers only
  selected operational messages.

## Goal

Provide typed `wrath-protocol` body codecs for the selected operational world messages. Reuse existing codecs only when their direction and body layout meet the current native-trace requirement. AzerothCore and wow_messages may corroborate or guide research but cannot substitute for native evidence. Rows without direct native direction/layout evidence remain blocked.

This is a Rustshire adoption milestone, not a Rustshire-specific protocol model, runtime, decoder, or restriction on the library's eventual build-12340 scope. Callers retain adapters, session policy, persistence, transport, and gameplay.

## Scope and exact message set

The Rustshire source-use manifest is [the refreshed world-message audit](../../docs/evidence/rustshire-world-message-audit.md), based on Rustshire revision `96af28cd08cfbdcffd4a49333359a328b132a8de`. It records 125 explicitly referenced top-level message types. `CMSG_GMTICKET_CREATE` (`0x0205`) is capacity accounting only and is not a codec requirement. The remaining **124 operational message types** are the direct-use set.

The selected set consists of:

1. **57 existing codec message types**, reused unchanged from SPEC-014–017, SPEC-019–021, SPEC-026, and SPEC-028. The audit identifies each name and opcode. Do not reimplement or reassign these rows.
2. **67 additional direct-use message types** still unimplemented at audit time, owned by SPEC-030–036, SPEC-040–041, SPEC-050, and SPEC-056. Their exact names, opcodes, directions, and feature ownership are listed in the audit. SPEC-030's direct-use set includes server-to-client `MSG_CHANNEL_START` (`0x0139`) and `MSG_CHANNEL_UPDATE` (`0x013A`).
3. **Eight additional reputation message types** required by queued Rustshire SPEC-090 (`/home/matrizaev/rustshire/specs/queued/090-factions-and-quest-reputation.md`), pinned here to Rustshire revision `96af28cd08cfbdcffd4a49333359a328b132a8de`. The native client receiver makes `SMSG_SET_FACTION_ATWAR` (`0x0313`) an admitted message despite missing AzerothCore/wow_messages body paths:

| Opcode | Message | Direction | Canonical payload owner |
| --- | --- | --- | --- |
| `0x0122` | `SMSG_INITIALIZE_FACTIONS` | S→C | SPEC-050 |
| `0x0123` | `SMSG_SET_FACTION_VISIBLE` | S→C | SPEC-050 |
| `0x0124` | `SMSG_SET_FACTION_STANDING` | S→C | SPEC-050 |
| `0x0125` | `CMSG_SET_FACTION_ATWAR` | C→S | SPEC-050 |
| `0x02A5` | `SMSG_SET_FORCED_REACTIONS` | S→C | SPEC-050 |
| `0x0317` | `CMSG_SET_FACTION_INACTIVE` | C→S | SPEC-050 |
| `0x0313` | `SMSG_SET_FACTION_ATWAR` | S→C | SPEC-050 |
| `0x0318` | `CMSG_SET_WATCHED_FACTION` | C→S | SPEC-050 |

Total slice: **132 operational message types** (57 reused + 75 to implement). This is a bounded consumer slice, not a statement that other build-12340 messages are unsupported or out of scope for the crate.

SPEC-090 also needs existing quest status, gossip, detail, acceptance, progress, and reward messages already present in the direct-use manifest. Their protocol codecs remain owned by their existing feature specs; SPEC-070 adds no second quest protocol model. The reputation feature's gameplay, content import, character state, persistence, and application-to-wire conversions remain Rustshire-owned.

### Excluded

- `CMSG_GMTICKET_CREATE` packet codec or ticket-handler support; Rustshire currently uses its size for capacity accounting only.
- Any message absent from the pinned manifest and the seven SPEC-090 additions, unless added by an approved scope amendment.
- Login payloads/framing, socket/runtime/session ownership, Rustshire application adapters, quest/reputation rules, database schemas, and deployment automation.
- A Rustshire-only dispatcher, partial-library global dispatch contract, `wow_messages` production dependency, opaque pass-through codec, or codec fallback after a decode error.

## Architecture integration

Follow binding decisions in [`docs/architecture.md`](../../docs/architecture.md) and reuse foundations recorded in [`docs/bootstrap.md`](../../docs/bootstrap.md).

- Add codecs under existing canonical owners (`world::messages` and shared `world::movement`/`world::update` types where required). Do not create a `rustshire` module or duplicate generic byte helpers.
- Reuse completed SPEC-018 MovementInfo and SPEC-025 update-field foundations; reuse all existing message codecs in the 57-message set.
- Keep payload codecs separate from framing, crypto, compression, sessions, and application conversion. Rustshire chooses legacy versus `wrath-protocol` explicitly by opcode at its adapter boundary until its own migration is complete.
- Preserve typed errors, checked length/count arithmetic, allocation feasibility checks, complete-body trailing-byte rejection, prefix progress contracts, and failure-effect documentation. Existing lint levels and forbidden constructs remain unchanged.
- No new production dependency, generated source, global partial dispatcher, public parser framework, or architecture deviation is authorized by this spec.

## Native-trace requirement

The current shared rule applies without a SPEC-070 exception. Native build-12340
disassembly must directly establish each codec's direction and body layout.
AzerothCore and wow_messages may corroborate or guide research but cannot
substitute for native evidence. Function names, opcode literals, registrations,
and unreviewed cache locators are not proof. Record exact native instructions,
helpers, source revisions, comparisons, and limits in the canonical-owner dossier.
If direction or body layout remains unestablished, block implementation; do not
represent the gap as a runtime maturity state. Retain exact-byte fixtures and all
codec safety, bounds, lint, and test requirements. Synthetic fixtures do not
prove native behavior.

## Wire contract and implementation records

The existing canonical owner spec supplies each row's research record and message-specific semantics. For every row selected by SPEC-070, its canonical-owner dossier must record:

- opcode, canonical name, direction, and body boundary;
- exact fields, widths, signedness, byte order, selectors, count widths, nested boundaries, and size formula;
- selected source and revision, exact reader/writer/helper, comparison notes if the other source was inspected, and deferred research;
- known-oracle bug IDs and required fixture IDs;
- exact-byte read/write and size tests, strict truncation/trailing cases, malformed/count-boundary tests, unknown-value/bit preservation, and arbitrary-input coverage for decoders.

Use the following reviewed reputation wire contracts and fixtures for the eight SPEC-090 additions; no new interpretation is authorized by this draft:

- Initialization: `u32 count`, then `count × (u8 flags, u32 standing_bits)`; check feasibility before iteration/allocation; do not impose AC's standard count 128 as a native cap.
- Visible: `u32 reputation_list_id`.
- Standing: `f32 bonus bits`, raw `u8 rank-increased`, `u32 count`, then `count × (u32 reputation_list_id, u32 signed-standing bits)`.
- At-war and inactive: `u32 reputation_list_id`, raw zero/nonzero `u8`.
- Watched faction: `u32 reputation_list_id`; `0xFFFFFFFF` means none.
- Forced reactions: `u32 count`, then `count × (u32 base_faction_id, u32 rank)`; this ID namespace is not a reputation-list index.
- Server at-war update (`0x0313`): native client reads `u32 reputation_list_id`, then `u8 state_bits`; its handler tests bit `0x02` to set/clear at-war state. Preserve the full raw octet; do not normalize it to the client-request zero/nonzero boolean. AzerothCore and wow_messages have no operational body path for this message.
- Required existing literal regressions: `REP-INIT-ZERO`, `REP-INIT-ONE`, `REP-INIT-128-ZEROS`, `REP-VISIBLE-32`, `REP-STANDING-32`, `REP-ATWAR-RAW`, `REP-ATWAR-SERVER-RAW`, `REP-INACTIVE-RAW`, `REP-WATCH-NONE`, and `REP-FORCED-32` in [`KNOWN-ORACLE-BUGS.md`](../KNOWN-ORACLE-BUGS.md).

Reputation identifiers remain lossless protocol values. Application validation of a slot, faction, rank, toggle permission, or player state belongs to Rustshire.

## Acceptance tests

- All 57 existing message codecs remain unchanged and pass existing tests.
- All 75 new message types have public, direction-specific body codecs and independent exact-byte read/write fixtures. Exercise every selected message and every evidenced conditional layout.
- Every decoder rejects malformed/truncated complete bodies and trailing bytes with typed errors; prefix/frame APIs retain their documented consumed progress. Count/length feasibility is checked before allocation or iteration.
- Preserve unknown scalar IDs, raw flag bits, float words, and nonzero boolean octets wherever their selected contract requires it. Do not impose application/gameplay eligibility in a codec.
- Include table-driven and arbitrary-input tests for new decoder surfaces, size/encode agreement, and structured nested cases. Existing fuzz-infrastructure gap remains explicit; do not claim fuzz assurance.
- Wire tests run hermetically through production codec APIs and do not require Rustshire, sockets, reference checkouts, MPQs, databases, or a local oracle at test time.
- Keep runtime opcode metadata limited to direction and truthful codec availability; expose no source-maturity field. Every codec must have native-disassembly evidence establishing direction and body layout. Keep source findings and gaps in specs and dossiers; AzerothCore and wow_messages may corroborate or guide research but cannot substitute for native evidence.
- Run focused tests and full `make check`; report unavailable checks and any deferred evidence. No hosted CI result is implied.

Rustshire adoption requires a separate consumer-owned spec and gate. Its bridge must select provider by opcode before body decoding; it must not decrypt headers twice or fall back to legacy parsing after a `wrath-protocol` decode error. Preserve unmatched-message behavior explicitly. Rustshire integration success demonstrates consumer wiring, not independent wire compatibility.

## Native-trace acceptance and owner completion

The current tree contains 75 SPEC-070 codecs, but code presence alone does not
satisfy the native-trace requirement. Each codec is accepted only after native
disassembly establishes direction and body layout. Rows with missing native
trace remain blocked from implementation acceptance; document exact source
findings and gaps here or in canonical-owner dossiers, not as runtime states.
Canonical-owner completion remains separate from codec availability. SPEC-031–036
were later completed and archived after their source/native reviews; SPEC-034
promoted its ten selected inventory bodies, SPEC-035 its nine selected vendor
bodies, and SPEC-036 its six loot codecs plus complete loot/roll scope, while
numbered work resumed at SPEC-037; SPEC-037 is now complete and numeric order
continues at SPEC-038. Do not move a parent spec to `implemented/`
solely because its Rustshire subset landed.

## Approval record

The user-approved out-of-order scheduling remains. Earlier one-source evidence exceptions are superseded by the native-trace requirement. Companion policy lives in `AGENTS.md`, `specs/CONTRACT.md`, `docs/oracles.md`, and `docs/architecture.md`; this spec and Rustshire audits retain pinned revisions, source findings, and consumer migration boundaries.

The 75 selected codecs and 57 reused APIs have owner-specific fixtures/tests, but this historical delivery is not accepted wholesale under the current rule. Every retained codec must independently have native disassembly establishing existence, direction, and body layout; source-only rows must be removed from code and kept in documentation. SPEC-031–036 received later canonical reviews. SPEC-050 `0x0313` has native receiver evidence without a matching pinned source body; SPEC-056 account-times high-mask behavior corrects wow_messages under ORACLE-056. `make check` passed locally. Hosted CI, fuzz assurance, captures, client execution, the full native catalog census, Rustshire integration, and complete build-12340 coverage remain unestablished.

## References

- Current Rustshire usage audit: [`rustshire-world-message-audit.md`](../../docs/evidence/rustshire-world-message-audit.md), audited at `96af28cd08cfbdcffd4a49333359a328b132a8de`.
- Queued Rustshire feature: `/home/matrizaev/rustshire/specs/queued/090-factions-and-quest-reputation.md`, same Rustshire revision. Consumer requirements do not serve as wire evidence.
- Existing message candidates and owners: SPEC-030–036, SPEC-040–041, SPEC-050, and SPEC-056; previously implemented dependencies remain in their archived owner specs.
- Known reputation oracle corrections and literal regressions: [`KNOWN-ORACLE-BUGS.md`](../KNOWN-ORACLE-BUGS.md#oracle-050-reputation-list-namespace-and-width-defect).
- Cached build-12340 endpoint survey and instruction-reviewed faction paths: [SPEC-070 native review](../../docs/evidence/spec-070-native-review.md).
