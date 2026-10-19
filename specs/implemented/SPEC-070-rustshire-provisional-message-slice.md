# SPEC-070 — Rustshire provisional world-message slice

**Status:** Archived provisional-delivery record. Bounded slice delivered locally: 75 new codecs implemented and tested, with 57 existing codecs reused. At delivery, SPEC-001–032 were complete and numeric work resumed at SPEC-033. SPEC-033 through SPEC-036 have since been implemented and archived after canonical source/native reviews; numeric work resumes at SPEC-037. SPEC-070-selected `0x0250` and `0x012A` remain provisional despite their canonical owners' reviews. Archiving did not itself promote evidence or transfer canonical opcode ownership.

**Delivery class:** Provisional consumer-enablement slice. A delivered codec is usable by an explicitly pinned Rustshire build, but does not establish native-reviewed wire compatibility or complete build-12340 coverage.

**Order exception:** User-approved bounded out-of-order implementation, now delivered. The exception covered only selected rows and retained canonical payload ownership in existing feature specs. SPEC-070 scheduled and gated this slice; it did not duplicate or transfer opcode ownership.

## Current status and remaining gaps

No selected-codec implementation tasks remain identified. `make check` passes on
current worktree: nightly formatting, all-target/all-feature Clippy, tests and
doctests, architecture tests, and warning-denied rustdoc. This establishes local
build/test health only.

Still outstanding beyond provisional delivery:

- No packet captures or client execution; native evidence is static disassembly
  review. Do not claim capture-verified or full build-12340 compatibility.
- No hosted CI result and no fuzz infrastructure/smoke run. Arbitrary-input
  tests do not equal fuzz assurance.
- SPEC-032–036 are now implemented and archived after canonical native/source
  review; SPEC-070-selected `0x0250` and `0x012A` remain provisional despite
  their owners' reviews. SPEC-034 promoted its ten selected inventory bodies
  and separately resolved `0x00AF`; SPEC-035 promoted its nine selected vendor
  codecs and added canonical trainer, bank, transfer, and auction coverage.
  SPEC-040–041, SPEC-050 and SPEC-056 still need canonical-owner work and/or
  evidence promotion.
- Rustshire provider migration and consumer integration remain Rustshire-owned
  and unverified here. Preserve opcode-first selection, unmatched behavior, and
  no fallback after decode errors.
- Full protocol coverage remains open. SPEC-001–036 are implemented and
  archived; numeric work resumes at SPEC-037. The 75-row slice covers only
  selected operational messages.

## Goal

Provide typed `wrath-protocol` body codecs for every operational world message Rustshire currently uses, plus every additional world message needed by queued Rustshire SPEC-090 (Factions and quest reputation). Reuse already implemented codecs. Implement the remaining selected rows as one opt-in provisional batch, using available native evidence and one eligible pinned source per row; finish evidence research where native paths exist, while deferring unavailable second-source/native confirmation to later refinement.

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

## Approved provisional evidence policy

This section is the deliberately narrow, active exception to mandatory two-source/native gates. Companion policy updates are recorded in `AGENTS.md`, `specs/README.md`, `specs/CONTRACT.md`, `docs/oracles.md`, `docs/architecture.md`, `specs/PLAN.md`, and `specs/COVERAGE.md`. The exception applies only to the exact SPEC-070 rows.

For each of the 75 new message types and each admitted direction:

1. Review existing cached native endpoint evidence first for every selected row and admitted direction. Reuse adequate retained instructions; do not repeat disassembly. For a concrete sender/receiver path, inspect relevant instructions and helper calls; native build-12340 disassembly/capture evidence is highest priority and directly observed wire behavior controls over both source projects. Function names, opcode literals, registrations, or unreviewed locators alone are not wire proof. Record exact addresses, operations, and evidence limits.
2. If native evidence does not establish a complete detail, use matching, exercised build-12340 AzerothCore packet code before wow_messages. A complete applicable contract from one pinned source is sufficient for this provisional draft; use wow_messages only where AzerothCore lacks the layout. Record revision, file/function/helper, chosen fields, and why source applies to build 12340. Do not require a second-source comparison or new native disassembly when higher-priority evidence suffices; record absent/unreviewed paths and do not claim native compatibility.
3. Inspect `KNOWN-ORACLE-BUGS.md` before adopting either source. Existing reviewed corrections and mandatory regressions still override defective candidates. For SPEC-050 reputation identifiers, use corrected widths/namespaces and regressions in ORACLE-050 and ORACLE-050-FORCED, not faulty `Faction<u16>` codecs.
4. A source must still specify the complete selected layout well enough to implement it: direction, field order/width, conditional boundaries, and count/length rules. Do not invent a missing field or condition. If neither eligible source gives a complete layout, that row remains blocked and must not receive a guessed, empty, or opaque codec.
5. Apply hierarchy consistently: native evidence first; AzerothCore second when native is silent; wow_messages third when neither native nor applicable AzerothCore settles the detail. Record every disagreement and why higher-priority evidence controls. If material native behavior remains unresolved and lower-priority sources cannot establish a complete applicable shape, keep the row blocked; this exception permits deferred validation, not arbitrary wire invention.
6. Record the selected-source evidence separately from fixture derivation. Provisional fixtures must be independently hand-authored from the recorded field table, with exact bytes and lengths; never compute expected bytes using the source encoder or prove correctness with round trips alone. Synthetic fixtures are not captures or independent proof of native behavior.

No provisional result may be described as reviewed, native-confirmed, or full build-12340 compatibility. Later evidence review promotes rows through ordinary coverage review and adds named regressions for corrections. A provisional byte contract may change before promotion; Rustshire must pin an exact preview revision and accept that API/wire corrections can require consumer changes.

## Wire contract and implementation records

The existing canonical owner spec supplies each row's candidate field table, required nested layouts, and message-specific semantics. For every row selected by SPEC-070, implementation must add a concise provisional record to its canonical owner's evidence dossier containing:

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
- Update opcode metadata/coverage so codec presence and evidence maturity remain distinct. Clarify public `CodecStatus::Implemented` docs to mean codec code exists, independently of evidence maturity; preserve `EvidenceStatus` as candidate/correction until reviewed. Coverage marks these rows `provisional / single-source`; do not mark evidence reviewed or use provisional status to close unrelated catalog rows.
- Run focused tests and full `make check`; report unavailable checks and any deferred evidence. No hosted CI result is implied.

Rustshire adoption requires a separate consumer-owned spec and gate. Its bridge must select provider by opcode before body decoding; it must not decrypt headers twice or fall back to legacy parsing after a `wrath-protocol` decode error. Preserve unmatched-message behavior explicitly. Rustshire integration success demonstrates consumer wiring, not independent wire compatibility.

## Promotion and completion states

Track two independent facts per selected row:

1. **Codec delivery:** absent or present (provisional implementation).
2. **Evidence maturity:** candidate/single-source, then normally reviewed under the canonical owner spec.

SPEC-070's provisional delivery is locally complete: all 75 codecs and owner-specific tests exist, and `make check` passed at that milestone. This does not complete remaining canonical owner features, discharge their blockers, close full-protocol coverage, or promote selected rows automatically. SPEC-031–036 were later completed and archived after their source/native reviews; SPEC-034 promoted its ten selected inventory bodies, SPEC-035 its nine selected vendor bodies, and SPEC-036 its six provisional loot codecs plus complete loot/roll scope, while numbered work resumes at SPEC-037. SPEC-070 rows `0x0250` and `0x012A` retain provisional status, as do other selected rows without canonical promotion. Do not move a parent spec to `implemented/` solely because its Rustshire subset landed.

## Approval record

The user approved this bounded out-of-order, provisional evidence exception. Companion changes are active in:

- `AGENTS.md`, `specs/README.md`, `specs/CONTRACT.md`, and `docs/oracles.md`: exact-slice scheduling and one-source provisional evidence rules;
- `docs/architecture.md`: bounded evidence-policy exception only; architecture, resource-safety, and lint contracts unchanged;
- `specs/PLAN.md` and `specs/COVERAGE.md`: active status, canonical owner preservation, provisional maturity, and full-protocol target;
- this spec and the Rustshire audit: pinned revisions and opt-in migration boundary.

Normal two-source and numeric-order gates remain in force outside the exact SPEC-070 slice. All 75 selected codecs have owner-specific fixtures/tests: 9 SPEC-030, 3 SPEC-031, 1 SPEC-032, 1 SPEC-033, 10 SPEC-034, 9 SPEC-035, 6 SPEC-036, 16 SPEC-040, 2 SPEC-041, 10 SPEC-050 and 8 SPEC-056. SPEC-031–036 were later reviewed under their canonical owners; SPEC-034 promoted its ten delivered inventory bodies, SPEC-035 its nine delivered vendor bodies, and SPEC-036 promoted its six provisional loot codecs. SPEC-070 rows `0x0250` and `0x012A` remain provisional, and other selected rows still await canonical promotion. The SPEC-050 `0x0313` row relies on native receiver evidence without a matching pinned source body; SPEC-056 account-times high-mask behavior corrects wow_messages under ORACLE-056. `make check` passed locally. Hosted CI, fuzz assurance, captures, client execution, remaining canonical evidence promotion, Rustshire integration, and full build-12340 coverage remain unestablished or out of scope.

## References

- Current Rustshire usage audit: [`rustshire-world-message-audit.md`](../../docs/evidence/rustshire-world-message-audit.md), audited at `96af28cd08cfbdcffd4a49333359a328b132a8de`.
- Queued Rustshire feature: `/home/matrizaev/rustshire/specs/queued/090-factions-and-quest-reputation.md`, same Rustshire revision. Consumer requirements do not serve as wire evidence.
- Existing message candidates and owners: SPEC-030–036, SPEC-040–041, SPEC-050, and SPEC-056; previously implemented dependencies remain in their archived owner specs.
- Known reputation oracle corrections and literal regressions: [`KNOWN-ORACLE-BUGS.md`](../KNOWN-ORACLE-BUGS.md#oracle-050-reputation-list-namespace-and-width-defect).
- Cached build-12340 endpoint survey and instruction-reviewed faction paths: [SPEC-070 native review](../../docs/evidence/spec-070-native-review.md).
