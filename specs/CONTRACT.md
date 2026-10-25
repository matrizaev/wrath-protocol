# Shared build-12340 specification contract

Applies to all feature work. SPEC-001 retains its explicit request contract and
independent byte fixtures, plus shared architecture foundations.
This document describes shared codec requirements, not server behavior or an
additional numbered feature. [Architecture](../docs/architecture.md) is binding;
[bootstrap](../docs/bootstrap.md) records actual reusable infrastructure.

## Scope and ownership

- Support exactly the unmodified WoW 3.3.5a client, build 12340, login protocol 8.
- Implement both encoding and decoding in every evidenced message direction.
  A client opcode needs a client encoder and server decoder; a server opcode
  needs a server encoder and client decoder. Bidirectional messages need both
  direction-specific layouts, which need not match.
- Own packet representations, opcode metadata, bounded byte codecs, framing,
  and protocol cryptographic/compression boundaries. No sockets, asynchronous
  runtime, account lookup, persistence, gameplay decisions, or application models.
- Hand-maintain Rust declarations and codecs. Reference-generated Rust and
  intermediate representations are research material, not production source.
  These Markdown catalogs are reviewable snapshots; no ongoing generator is
  added to this repository.

## What the roadmap does and does not establish

[PLAN.md](PLAN.md) assigns work. [COVERAGE.md](COVERAGE.md) assigns every observed
world opcode slot to exactly one feature and lists the login message directions.
A catalog slot is not proof that a native client sends a packet using it.

Each new numbered spec is **unimplemented**. Its source-layout appendix is a
candidate extracted from the version-matching reference declarations, not a
claim that all referenced bytes, directions, comments, or test cases are correct.
Feature-specific corrections and independent evidence take precedence.

### Row admission and nonblocking catalog-only dispositions

For a full protocol-coverage claim, every inventory row must eventually resolve
to one of two final dispositions:

- **Admitted wire message/direction:** implement typed encode/decode codecs for
  every evidenced direction and conditional layout.
- **Reviewed catalog-only / nonblocking:** retain opcode metadata and evidence,
  but do not implement a message codec because bounded review does not admit a
  build-12340 body contract. A native sender or receiver may exist; its path
  must be reviewed and adjudicated before this disposition is allowed. If that
  review still establishes no body contract, the row closes for feature
  completion without implying an empty body or absence of traffic. This is not
  codec coverage.

During implementation, mark a row **catalog-only** when pinned wowdecomp has
no matching handler/body path or only a no-op handler, and the body layout is
not established by evidence already at hand. Record the wowdecomp revision,
available handler/path locator, and unresolved body question in COVERAGE.md and
the owning spec. Do not require additional source searches or native
disassembly solely to assign this status. Catalog-only means no codec is
implemented for that row; it does not assert absence, an empty body, or no
traffic. It adds no runtime codec support and does not block independently
evidenced codecs or their delivery. After all planned codec implementation
across the crate is complete, independently reassess every catalog-only row
once, including entries already reviewed, before final coverage closure—not
after each spec. Update each to an admitted codec or a final reviewed
catalog-only disposition as evidence warrants. Keep catalog-only rows visible and exclude
them from supported-codec counts. Do not claim full protocol coverage until the
independent review is complete. Never guess a layout or count opaque forwarding
as codec support.

`catalog-only` in COVERAGE.md's *layout evidence* column means only “no matching
layout in pinned wow_messages.” It is not itself a nonblocking disposition.

A reviewed catalog-only disposition must document: exact opcode/name and source
revisions; whether each reference occurrence is only catalog metadata or an
actual body declaration, codec, reader or writer; pinned wowdecomp reconstruction
paths; AzerothCore registration and packet-path findings; matching build-12340
client identity and reviewed native registration, dispatch, reader and sender
paths for relevant directions; every material numeric-literal hit and its
disambiguation; and limitations of the search/disassembly. Apply source priority
native disassembly > wowdecomp > AzerothCore > wow_messages; source discrepancies
must be explicitly adjudicated, not left as competing protocol contracts. A
matching native sender/receiver path, body reader/writer, capture, or other
concrete build-specific wire evidence prevents exclusion until its contract is
reviewed. Review means tracing and adjudicating the evidence; it need not resolve
body shape when the native path does not establish one. A fully reviewed row may
therefore close as catalog-only/nonblocking while retaining that evidence gap.
Known source-positive leads and trace limits for catalog-only rows belong in
the owning spec and are inputs to the single independent review after all
planned codec implementation across the crate. Do not implement an unsupported
codec or claim full coverage before those rows
are revised. Such leads do not block independently evidenced codecs or their
delivery.

Absence from any one source, `STATUS_NEVER`, `Handle_NULL`, an obsolete/unused
name, or absence from a supplementary parser is not sufficient alone for a final
reviewed catalog-only disposition. The independent review must distinguish
catalog entries from operational wire evidence across all four sources and the
matching native client, then adjudicate findings by priority. No proof of
universal nonexistence is required: the disposition is
bounded to unmodified build-12340 behavior and makes no claim about other builds
or custom servers.

Keep dispositioned rows in the opcode and coverage inventories, marked
`reviewed catalog-only / nonblocking`; do not add typed message variants,
guessed empty codecs, opaque success paths, or packet fixtures for nonexistent
layouts. Exclude them from the feature's codec/fixture denominator. They do not
block that feature or the final build-12340 coverage reconciliation once the
required disposition is recorded. Final reports must keep them visible and must
not describe them as codec-supported. Reopen a row if new concrete wire evidence
appears.

The [mandatory source review](../docs/oracles.md#mandatory-source-hierarchy-and-comparison)
applies to every codec/framing implementation or change, including SPEC-001.
Inspect all four sources in binding priority: native build-12340 disassembly,
pinned wowdecomp, matching exercised AzerothCore, then wow_messages. Native
disassembly must establish each codec's existence, direction, and body layout,
and must back exact runtime-catalog membership and count, subject to the
active-handler empty-body rule and explicit bounded evidence exceptions below.
Lower sources guide research and corroborate, but cannot substitute for required
native evidence outside those rules. Record
source discrepancies and the winning source; do not describe a hierarchy-
adjudicated contract as unresolved. For an active message-specific handler that
performs its defined action but reads no body fields, admit the valid empty-body
layout after tracing native route/action and corroborating with wowdecomp and
matching AzerothCore handler or sender evidence as available. A matching empty
wow_messages declaration is corroboration. Do not classify active empty-body
messages as catalog-only. Missing, unsupported, or genuinely no-op handlers do
not establish an empty body. No-field handling does not establish native frame
boundary or EOF/trailing-byte behavior; strict suffix rejection is local
complete-body API policy. If native evidence does not establish a row,
continue tracing while concrete leads remain. When the negative-path stopping
rule above applies, document the gap and stop repeating speculative searches;
do not add its codec, message type, opcode constant, or catalog record absent an
approved bounded exception. Keep no source-maturity state at runtime. This rule
applies to every spec, including
SPEC-070 and SPEC-071, with SPEC-071's separately bounded user-approved
source-consensus exception below. SPEC-071 accepts only body layouts of `0x018B`, `0x018D`, `0x018F`,
and `0x0192` from pinned wowdecomp and matching AzerothCore 3.3.5 agreement
despite recorded native opcode-routing discrepancies; this does not establish
native opcode/body association, absence, catalog membership, or full
compatibility. The empty S→C `0x03C6 MSG_RAID_READY_CHECK_FINISHED` body follows
the active-handler empty-body rule, corroborated by native/wowdecomp handling
and the pinned AzerothCore sender; it is not an evidence exception.

Before implementing a message:

1. Consult [KNOWN-ORACLE-BUGS.md](KNOWN-ORACLE-BUGS.md) for confirmed corrections,
   source discrepancies and mandatory named regressions. Record exact pinned
   revisions. Inspect native build-12340 disassembly first and trace complete
   sender/receiver control flow and helpers for each direction and branch.
2. Inspect pinned wowdecomp reconstruction as second-priority research evidence.
   Use address tags and reconstructed call paths to guide native searches, but
   verify relied-on wire behavior against original instructions; reconstruction
   alone does not satisfy the native trace requirement.
3. Inspect matching exercised AzerothCore registration and packet reader/writer,
   including shared structures and append helpers. Trace actual reads/writes and
   helpers, not just registration. Record source discrepancies adjudicated by
   native/wowdecomp evidence.
4. Inspect wow_messages declarations, generated/manual codec, size computation,
   helpers, and tests. Record absent or cross-build fixtures. This is fourth
   priority; do not prefer it over higher-ranked evidence.
5. Write a reviewed field table: order, widths, signedness, byte order, length
   coverage, selectors, optional tails, nested structures, reserved constants,
   permitted values, and preservation/rejection rules. Native disassembly must
   establish direction and body layout; captures and other sources may corroborate
   but cannot replace that trace. Do not choose by majority vote. Record exact
   revisions/functions, comparison findings, native trace, selected contract and
   rationale. Untraced material native paths block codec implementation; a
   hierarchy-resolved source discrepancy does not remain an unresolved protocol
   contract.
4. During research, save independently constructed literal bytes and lengths
   under `tests/fixtures/spec_NNN/`, following the
   [fixture convention](../tests/fixtures/README.md). Record build, direction,
   opcode, boundary, conditions, expected fields/errors, exact native and source
   functions and revisions, derivation, and trace limits. Cover every layout
   branch before handoff. Keep unresolved source comparisons under `unresolved/`,
   separate from accepted expectations; byte storage does not establish native
   wire behavior or imply implemented tests. Link fixture IDs from the owning plan.
5. Classify every row under the admission policy above. Resolve admitted message
   contracts; close catalog-only rows only with the bounded evidence record.
   No guessed empty payload, older-build layout reuse without evidence, or
   opaque-payload shortcut.
6. Before spec completion, manually verify each admitted message/direction's
   four-source comparison in priority order and independent fixture/regression
   IDs, plus every catalog-only disposition's evidence and limitations. Automated evidence-review
   enforcement does not yet exist; never describe this manual gate as automated.

Missing native direction or body-layout evidence blocks implementation of that
row's codec and full-coverage claims that depend on it. It does not block other
independently evidenced codecs or an evidence-supported implementation
delivery; mark qualifying no-op/missing-handler rows catalog-only without extra
tracing solely for that status. Run the independent catalog-only review once,
after all planned codec implementation and before full-coverage closure. Once
bounded review
requirements are met and the row is documented as reviewed
catalog-only/nonblocking, that row no longer blocks full feature coverage; this
does not assert absolute nonexistence or infer a body shape. Document research
gaps without encoding them as runtime availability states. An admitted message
still requires native trace evidence for direction and body layout.
Missing server handlers, `STATUS_NEVER`, `STATUS_UNHANDLED`, names containing
`OBSOLETE`/`UNUSED`, and absence from gtker do not establish a final reviewed
catalog-only disposition or prove body absence. They may support the
implementation-stage catalog-only status above when the body is unidentified.
Apply the bounded disposition criteria before closing rows for full protocol
coverage; implementation-stage catalog-only rows remain documented for the
post-implementation review.

Raw preservation APIs are useful for research and forward-facing tooling, but
raw byte forwarding does not count as typed codec coverage for a defined layout.
SPEC-058 specifically defines each Warden outer body as one `encrypted_data`
byte-remainder field. Its typed message codecs cover that field byte-for-byte;
they make no claim about the contents' inner Warden commands or cryptography.

## Shared architecture integration

- One standalone crate with canonical `codec`, `types`, `login`, `world`, `crypto`,
  and `compression` root families. Introduce only needed modules; no alternative
  architecture/ownership choices inside feature specs.
- Introduce private reader/writer primitives and typed errors in `codec` with
  their first actual approved uses, then reuse them. No local cursor, endian
  utility library, or public parser framework.
- Owned decoded messages by default, borrowed input/accessors, static directional
  dispatch. Explicit body/packet/frame length coverage; gameplay adapters outside.
- Frame preparation happens before irreversible cipher state; actual send-order
  header encryption remains separate from consumer queues/scheduling. Compressed
  output is prepared once before exposing exact size.
- Validate lengths/counts against the enclosing byte boundary before allocation
  or iteration. Nested codecs stay within that boundary. Caller queue/storage
  accounting and connection quotas remain outside the library.
- Update fields use a sparse raw-word core plus named views. Unknown representable
  indices and explicitly present zeros are preserved; no gameplay defaults.
- Architecture/Cargo/AST checks run with normal tests. Manual evidence, macro,
  invariant/resource and recovery review remains mandatory. Changes to these
  contracts require explicit approval and updated architecture/spec/guards.

## Public codec contract

- Use idiomatic Rust APIs and typed errors. Follow the authoritative Rust/API,
  module, lint and tooling conventions in `AGENTS.md`; do not weaken them.
  Our codecs must not panic on untrusted input; forbid production `unwrap`,
  `expect`, unchecked indexing/slicing, assertion macros, lossy casts, and unsafe
  code. The explicit trusted-wow_srp boundary below accepts documented dependency
  panics, not new panic paths in our code or weaker lint levels.
- Establish wire invariants at construction/decoding. Trusted validated values
  are not revalidated. Borrow for observation, avoid unnecessary allocations or
  hot-path clones, use standard conversion traits where appropriate, and keep
  public contracts narrow and documented.
- Message-body decoders consume exactly their supplied payload slice. Truncation,
  inconsistent lengths/counts, invalid selectors/constants, and trailing bytes
  are errors unless a documented field consumes the remainder.
- Pure framing APIs may return a consumed byte count and an incomplete-input
  result for concatenated frames. Incomplete input is distinct from a malformed
  complete packet. A body decoder does not silently consume a following packet.
- Derive encoded counts and lengths from validated content with checked
  arithmetic and conversions. Do not let callers supply mutually inconsistent
  count/content or flag/conditional-field pairs.
- Preserve unknown numeric IDs and uninterpreted metadata. Do not turn DBC
  catalogs into validity restrictions on otherwise representable wire values.
- True flags preserve unknown bits unless an evidenced contract requires
  rejection. Unknown bits that imply an unparseable extension return a typed
  unsupported-layout error with the raw bits, never silently drop bytes.
- Layout-discriminating enums need an explicit unknown-case rule per message.
  If the unknown case cannot be sized safely, reject it and retain its raw value.
  Non-layout numeric catalogs should remain lossless protocol newtypes.
- Boolean width and noncanonical-value behavior are field-specific. Do not
  assume every wire integer called a boolean is a one-byte `0`/`1` enum.
- Strings distinguish raw bytes, NUL termination, and byte-length prefixes.
  Preserve spelling and case. Do not normalize names, truncate at Unicode
  boundaries, or infer UTF-8 for all string-like fields. SPEC-001 explicitly
  requires UTF-8; other fields must state their own encoding contract.
- Preserve IEEE-754 wire bits where the wire contract does not prohibit them,
  including signed zero and non-finite values. Gameplay coordinate/speed policy
  is not a codec rule. Quantization rules require exact fixtures.
- Public encoded-length observations must agree with actual bytes, including
  conditional tails, nested lists, sentinels, packing, and framing overhead.

## Bounds and dependencies

- Check count × element size and all offsets against available bytes before
  allocation or iteration. Remainder arrays must make progress per element.
- The representable wire maximum follows field widths and framing limits, not
  hidden gameplay or server-policy caps. Additional limits need a concrete
  implemented use and justification in the owning spec.
- Compression must state zlib/raw-DEFLATE choice, compressed-region boundaries,
  declared output size, checksum handling, trailing-stream rules, admitted nesting,
  and an explicit output limit enforced during expansion. Check lengths before
  and after decompression. Caller-selected output-limit exhaustion is distinct
  from malformed wire input.
- SRP and Wrath header cryptography use crates.io `wow_srp` 0.7 with default
  features disabled and `srp-default-math` plus `wrath-header`. Never implement
  cryptography by hand. Additional crypto/compression libraries require a
  concrete feature contract and documented security/dependency review before
  being added. No spec pre-approves an unnamed primitive implementation.
- Trust wow_srp unless a concrete correctness/compatibility bug is established;
  report genuine bugs, but do not patch/fork it, replace its crypto, catch panics,
  or use private/test-only APIs. Test our protocol adaptation, not upstream
  cryptographic algorithms or RNG. Unavailable deterministic/fallible RNG APIs
  are not blockers. Document known panic cases on affected entry points and
  accept propagation, even through Result-returning methods; no rollback/recovery
  guarantee after a dependency panic. Normal-return errors/state effects remain
  our responsibility, as do safe diagnostics and public-API preconditions.
- Cryptographic authentication is distinct from structural packet validity.
  PIN/matrix/authenticator data can be represented without inventing their
  verification algorithms or account policy.
- Unknown opcodes, known-but-not-yet-implemented opcodes, wrong directions,
  malformed payloads, unsupported layouts, decompression output limits, allocation
  failures, decompression
  errors, and cryptographic verification failures remain distinguishable.

## Acceptance matrix for every admitted message/direction

1. Decode a literal independent expected-byte fixture and assert public fields.
2. Encode an independently constructed value and compare the same literal bytes.
3. Assert exact payload length, opcode width/value, frame length, and direction.
4. Test every conditional branch and relevant flag combination; independent
   presence bits are not mutually exclusive enum discriminants.
5. Test all strict prefixes of nonempty fixtures, count/length boundary errors,
   missing terminators/sentinels, wrong constants/selectors, and trailing data.
6. Test unknown-value/unknown-bit preservation or specified rejection, with raw
   offending values retained in errors. Test excessive encodable input too.
7. Named regressions cover every applicable defect/fixture ID in the known-bug
   ledger, oracle discrepancies, packing, high GUID bytes, byte-order asymmetry,
   extended server headers, and nontrivial signed values. Reviewed corrections
   take precedence over source candidates and differential oracle agreement.
8. Differential checks against each available oracle are secondary evidence;
   neither source-emitted bytes nor local round trips are independent fixtures.
9. Use labeled table-driven tests and proptest where relevant, with arbitrary
   and structured inputs, per AGENTS.md. Properties supplement independent bytes
   and named regressions, never replace them. Introduce dev dependency with first
   actual approved use; normal tests need no references or running game client/server.

Run focused public codec and architecture tests while iterating. The full shared
gate is `make check`: nightly formatting, Clippy, and tests including
architecture and doctests, using the installed compiler.
Before completion run
`cargo +nightly fmt --all --check`,
`cargo clippy --all-targets --all-features -- -D warnings`, and
`cargo test --all-features`.
Move only the completed active spec into `implemented/`, update coverage
statuses and index links, and leave higher-numbered specs unimplemented.

## Pinned research snapshots and observed discrepancies

- gtker definitions/codecs via the inspected matrizaev fork:
  `c649e09477528a36472f8c05baff60c0fc7db4d6`.
- AzerothCore local snapshot: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
- `wow_srp` reference checkout: `25ffab6433e1ee5eee629200cf42b592c1f36121`;
  published crate APIs must still be checked against the locked 0.7 release.

Confirmed corrections and independent regression bodies are maintained in
[KNOWN-ORACLE-BUGS.md](KNOWN-ORACLE-BUGS.md). The current reference fixes monster
movement, but still contains the reputation defects. Remaining discrepancies
below are not resolved by changing the checkout.

Research found issues that must not become local codec behavior:

- Previous monster-move codecs omitted the signed transport seat, gave STOP a
  movement tail, used ENTER_CYCLE and a four-byte animation ID, confused full
  and packed paths, and mishandled signed quarter-unit offsets. SPEC-021 uses
  the corrected `c649e09477` structure and independent regressions, not the older
  candidates. Native zero-count/cyclic behavior still needs evidence.
- Five reputation messages still use closed `Faction<u16>` instead of `u32`
  reputation-list indices. SPEC-050 overrides them, preserves watched-none
  `0xFFFFFFFF`, scalar nonzero toggle bytes and 32-bit standing words. Forced
  reactions separately need `u32` base faction IDs, not list indices or `u16`.
- gtker's world catalog covers 907 opcode values; AzerothCore names 1,310 slots
  through `0x051E`. The difference is an evidence backlog, not an unsupported
  packet list. Source-name discrepancies are evidence only; runtime metadata
  keeps one canonical name per numeric slot and exposes no opcode aliases.
- `MSG_MOVE_TELEPORT` (`0x00C5`) has a `_Server` name/comment but a `cmsg`
  declaration and client dispatch in pinned gtker. Native build-12340 client
  registration plus AzerothCore's sender establish S→C use, but do not disprove
  possible C→S use too. [Archived SPEC-022](implemented/SPEC-022-world-transfer-and-teleports.md)
  closes C→S through bounded outgoing-producer review and implements corrected
  S→C body; native exact-EOF behavior remains unknown. Its final review also
  corrects C6 to client-only, DC to client-only empty,0157 to two raw words and
 02EB to full GUID only.
- `CMSG_CALENDAR_GET_NUM_PENDING` (`0x0447`) is declared `msg` by gtker, giving
  it both dispatch directions. AzerothCore receives it and sends the distinct
  `SMSG_CALENDAR_SEND_NUM_PENDING`. Do not assume the disputed server direction.
- gtker movement declarations call `fall_time` an `f32` and name jump slots
  cosine before sine; AzerothCore uses `uint32 fallTime` and names sine before
  cosine. [SPEC-018](implemented/SPEC-018-movement-info.md) resolves native u32
  fall time and physical z/A/B/XY order through original reader/writer evidence.
  Implemented codec retains raw slots A/B, not unproved trig names. Independent
  asymmetric fixtures test bytes; no capture or semantic-label proof is claimed.
- Realm-list footer0 in gtker versus10 00 in AC is resolved: original native
  reader accepts/preserves raw u16. SPEC-005 imposes no constant, protects footer
  region and retains metadata/float words. [Native evidence](../docs/evidence/login-native-12340.md).
- Original native proof selectors correct generic reference failure padding;
  reconnect client supports58+30*K records. [Oracle ledger](KNOWN-ORACLE-BUGS.md)
  and SPEC-003/004 freeze result-specific boundaries, never EOF heuristics.
- The Wrath mini-movement declaration has a short opcode enum and older-build
  fixtures. Mini-message length exclusion, compression size fields, supported
  subopcodes, and compound boundaries need separate verification in SPEC-013.
- The AzerothCore snapshot contains `TC9_*` redirection extension labels at
  `0x051F`/`0x0520`; they are reference provenance only and must not appear in
  the build-12340 runtime catalog or API. `NULL_OPCODE` and `NUM_MSG_TYPES` are
  source sentinels, not packets or runtime catalog records.
- Login `CMD_SURVEY_RESULT` (`0x04`) is absent from gtker's protocol8 dispatch,
  but inspected original build12340 SendSurveyData/SendSurveyFailed prove C→S
  applicability and u32 survey/u8 error/u16 counted report layout. Owned by
  SPEC-003, included in16 login directional pairs. [Native evidence](../docs/evidence/login-native-12340.md)
  overrides protocol3-only catalog metadata; AC missing handler is not agreement.
