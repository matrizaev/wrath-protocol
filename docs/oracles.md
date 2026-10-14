# Protocol reference oracles

Reference projects are for research and comparison only. They are not
production dependencies unless a spec explicitly approves a narrow library
boundary. `wow_srp` 0.7 is the approved crypto dependency described below.

Use an ignored local `.upstream/` directory for optional read-only reference
checkouts or symlinks, not submodules or vendored copies. Local targets are setup
details; the reference repositories are:

| Local path | Reference repository |
| --- | --- |
| `.upstream/azerothcore-wotlk` | [azerothcore/azerothcore-wotlk](https://github.com/azerothcore/azerothcore-wotlk) |
| `.upstream/wow_messages` | [gtker/wow_messages](https://github.com/gtker/wow_messages), or the inspected [matrizaev fork](https://github.com/matrizaev/wow_messages) |
| `.upstream/wow_srp` | [gtker/wow_srp](https://github.com/gtker/wow_srp) |
| `.upstream/wrath-rs` | [Victov/wrath-rs](https://github.com/Victov/wrath-rs) |

No reference checkout is required to build or run normal tests. Never commit
these local references or edit them as part of work in this repository.
Record the actual checked-out Git revisions in each spec's evidence.

## Mandatory two-source implementation review

Before implementing or changing any login/world codec or framing rule, inspect
**both wow_messages and AzerothCore** for each message, admitted direction and
conditional layout. This applies from SPEC-001 onward, not only to disputed
packets or known defects.

- **AzerothCore is the primary operational wire oracle:** give its matching,
  exercised build-12340 packet readers/writers greater weight than wow_messages
  declarations or generated code. Trace actual serialization/parsing through
  packet classes, shared records and ByteBuffer helpers; comments and opcode
  registration alone are not enough.
- **wow_messages is the secondary declaration/catalog/codec oracle:** inspect
  definitions, generated/manual readers and writers, size calculations and tests.
  Review [known defects](../specs/KNOWN-ORACLE-BUGS.md) before adopting a layout.
- Verify direction, field order, widths/signedness, masks/selectors, conditional
  presence, length coverage and complete nested layouts. Record exact revisions,
  paths/functions, agreement/disagreement, chosen contract, rationale and
  independent byte fixture/regression IDs in the active spec.
- Native build-12340 captures or independently verified client evidence can
  override either source. AzerothCore's maturity is not an automatic conflict
  resolution: ambiguous or contradictory native behavior needs explicit evidence.
  Independent hand-constructed fixtures test a chosen contract; they do not by
  themselves prove that the assumptions used to construct it are native-correct.
- When either source lacks the relevant path, record that absence, supporting
  evidence and the contract decision; do not claim two-source agreement. If this
  leaves layout, direction or native applicability ambiguous, obtain independent
  native evidence rather than guessing from the available oracle. Missing
  handlers and unexercised paths do not prove a packet is non-native.
- Separate wire behavior from server gameplay policy, account restrictions,
  implementation resource caps and custom extensions. Never copy those as native
  validity rules. Material unresolved conflicts or missing evidence block the
  affected codec's implementation and the owning spec's completion.

This is a mandatory **manual evidence-review gate**. No automated oracle-review
checker is currently implemented. Normal builds/tests remain independent of
ignored reference checkouts; preserve evidence and literal fixtures locally.

## gtker / wow_messages

Use `.upstream/wow_messages`. Identify whether the checkout is upstream or a
fork and record its actual revision. Inspect `.wowm` definitions, generated Rust,
reader/writer/size implementations, tests, and Wrath server examples.

Current message reference is the matrizaev fork at exact commit
`c649e09477528a36472f8c05baff60c0fc7db4d6`, checked out detached. It includes
Wrath monster-move corrections; it does not fix all player movement or faction
codecs. [Known oracle defects](../specs/KNOWN-ORACLE-BUGS.md) records mandatory
corrections, independent fixture IDs and remaining disputes. Review this ledger
before adopting a declaration, helper or differential test expectation.

The crate is an oracle, not ground truth. Existing codec or codegen defects are
known to be possible. For disputed behavior, preserve the smallest reproducer,
compare all relevant implementation branches, and use independent expected-byte
fixtures or captures.

## wow_srp dependency

`Cargo.toml` uses crates.io `wow_srp` 0.7 with default features disabled and
`srp-default-math` plus `wrath-header` enabled. Use it for SRP and Wrath header
cryptography; do not copy or reimplement those algorithms. The local
`.upstream/wow_srp` checkout is source/API reference material. Record its actual
revision when used as evidence, and check APIs against the published version
pinned in `Cargo.lock` rather than assuming a local checkout matches it.

## AzerothCore

Use `.upstream/azerothcore-wotlk`. Its matching 3.3.5
packet handlers and `ByteBuffer` are the primary operational evidence for
server-side wire read/write order and semantics under the review rule above.
AzerothCore is not a complete machine-readable
protocol catalog and is not proof of client behavior for every path.

## Byte evidence

Every capture or golden fixture should record build, direction, opcode/message,
source, and any known conditions. Prefer client captures or independently
constructed byte fixtures for wire compatibility. Never count agreement between
oracle codecs and local round trips as independent proof; both can share the
same mistaken assumption.
