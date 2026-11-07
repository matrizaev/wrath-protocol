# Protocol reference oracles

Reference projects are for research and comparison, not production dependencies.
The [shared contract](../specs/CONTRACT.md) owns wire validity and test acceptance;
this document owns evidence sources and review procedure. `wow_srp` 0.7 is the
approved cryptography dependency described below.

Use an ignored local `.upstream/` directory for optional read-only reference
checkouts or symlinks, not submodules or vendored copies. Local targets are setup
details; the reference repositories are:

| Local path | Reference repository |
| --- | --- |
| `.upstream/azerothcore-wotlk` | [azerothcore/azerothcore-wotlk](https://github.com/azerothcore/azerothcore-wotlk) |
| `.upstream/wow_messages` | [gtker/wow_messages](https://github.com/gtker/wow_messages), or the inspected [matrizaev fork](https://github.com/matrizaev/wow_messages) |
| `.upstream/wow_srp` | [gtker/wow_srp](https://github.com/gtker/wow_srp) |
| `.upstream/wrath-rs` | [Victov/wrath-rs](https://github.com/Victov/wrath-rs) |
| `.upstream/wowdecomp` | [SatyPardus/wowdecomp](https://github.com/SatyPardus/wowdecomp) |

Never commit these local references or edit them as part of work in this
repository. Record the exact checked-out revisions in the owning evidence record.

## Mandatory source hierarchy and comparison

Before implementing or changing any login/world codec or framing rule, inspect
**native build-12340 evidence, wowdecomp, AzerothCore, and wow_messages** for
each message, direction, and conditional layout. Compare all four sources and
apply this binding evidence hierarchy:

1. **Original-client build-12340 disassembly is highest authority.** Follow
   sender/receiver control flow and helper instructions when they establish
   field order, widths, selectors, branches, or direction. Independently verified
   native captures are direct evidence for bytes and boundaries actually
   observed, but do not establish unobserved variants. Record exact function
   ranges and instructions/helper calls. A symbol, opcode literal, registration,
   cached index, or unreviewed disassembly locator alone is not wire proof.
   Static disassembly does not prove captures, frame boundaries, EOF policy, or
   behavior outside observed paths.
2. **Pinned wowdecomp is second priority.** Its build-12340 reconstruction is a
   high-trust research source for locating and understanding client paths. When
   disassembly is silent, use it before server/source or generated codec
   evidence to guide the native trace. Reconstruction, offsets, names, and enums
   remain secondary to original instructions and do not alone satisfy the
   required native direction/body-layout gate.
3. **AzerothCore is third priority.** When higher-priority native and
   wowdecomp evidence does not establish a detail, prefer matching, exercised
   build-12340 packet readers/writers over wow_messages. Trace serialization and
   parsing through packet classes, shared records, and ByteBuffer helpers;
   comments and opcode registration alone are insufficient. AzerothCore can
   contain defects or server policy; never promote gameplay restrictions,
   resource caps, or custom extensions into native wire validity.
4. **wow_messages is fourth priority.** Use declarations, generated/manual
   readers and writers, size calculations, and tests for remaining comparison
   evidence. Review [known defects](../specs/KNOWN-ORACLE-BUGS.md) before adopting
   any candidate.

Native disassembly must establish each implemented codec's direction and body
layout, except for the empty-body rule below and explicit bounded evidence
exceptions recorded below. When sources disagree, apply the hierarchy and record
lower-priority source discrepancies; do not call an adjudicated disagreement
unresolved protocol truth. Independent hand-constructed fixtures test a chosen
contract, but do not prove its native correctness.

#### Empty-body handlers

A message-specific handler that performs the message's defined action and reads
no body fields establishes a valid empty-body layout. Trace native routing and
action; use pinned wowdecomp and matching AzerothCore handler/writer evidence as
available to corroborate. Absence of a matching AzerothCore sender does not
invalidate an active client handler. An AzerothCore sender that constructs and
sends the message without body writes, or a matching empty wow_messages
declaration, further confirms the zero-field contract. Do not classify an active empty-body message as
catalog-only merely because handler reads are absent. Missing, unsupported, or
genuinely no-op handlers do not establish an empty body. This establishes zero
fields, not native packet-boundary or EOF/trailing-byte behavior; a complete-body
codec may reject suffix bytes as local API policy without claiming native
rejection.

#### Catalog-only rows

See [CONTRACT.md](../specs/CONTRACT.md) for row dispositions. A catalog-only
classification does not relax evidence requirements for admitted codecs.

This is a mandatory **manual evidence-review gate**. No automated oracle-review
checker is currently implemented.

### Bounded evidence exceptions

Any bounded exception and its limits belong to the owning feature record and do
not generalize. See [SPEC-071](../specs/implemented/SPEC-071-rustshire-queued-feature-protocol-slice.md)
for its source-consensus body-layout exception. Empty-body messages follow the
general active-handler rule above, not a per-message evidence exception.

For other codecs, review cached build-12340 disassembly first, then pinned
wowdecomp, AzerothCore, and wow_messages in priority order. Record source
disagreements, exact functions, trace limits, and fixture derivations in the
relevant spec and canonical-owner dossier. Missing native evidence remains a
blocker unless an explicit bounded exception is approved; no runtime maturity
state. Apply shared wire validation and test requirements from
[CONTRACT.md](../specs/CONTRACT.md).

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

Trust that implementation unless a concrete correctness/compatibility bug is
established; report such bugs rather than silently claiming affected behavior is
correct. Do not patch/fork it, reimplement crypto, catch its panics, or reach into
private/test-only APIs. Tests cover our protocol adaptation and public API boundary, not upstream
crypto/RNG internals. Missing deterministic/fallible RNG APIs are not blockers.
Dependency panics may propagate, including through `Result`-returning methods;
document known cases on affected public methods and promise no rollback or
recovery after a panic. See [CONTRACT.md](../specs/CONTRACT.md) for returned-error
and normal-return state-effect requirements.

## Supplemental parser evidence

TrinityCore [WowPacketParser](https://github.com/TrinityCore/WowPacketParser),
reviewed revision `bdb1f22f134a7b324b689aa0462677d7b5125dea`, supplements but
never replaces the mandatory native > wowdecomp > AzerothCore > wow_messages comparison. The research
checkout is temporary and not needed for normal tests. Record its exact
build-12340 numeric opcode mapping and applicable parser version branch,
functions, differences and rationale beside any saved fixture.

A generic parser method can contain later-client layouts despite sharing a
Wrath opcode name. Commented-out handlers and read-to-end stubs are not reviewed
native layouts. Parser agreement is not a supplied original capture/disassembly,
and does not automatically close a material native ambiguity.

## Supplemental client and server research

Additional read-only research pins, not normal build dependencies or replacements
for mandatory four-source hierarchy review:

| Repository | Revision | Inspected evidence and limitations |
| --- | --- | --- |
| [TrinityCore, 3.3.5 branch](https://github.com/TrinityCore/TrinityCore/tree/3.3.5) | `92127cd6252edb96fbfa36540db0eba17d0031fa` | Applicable typed packet readers, including explicit empty `CompleteMovie::Read` where pinned AC has NULL. Later branches do not apply. |
| [CMaNGOS WotLK](https://github.com/cmangos/mangos-wotlk) | `a8321d4f948ac2431e1f920b09102995167f6be4` | Protocol registrations and early KEEP_ALIVE handling; NULL/ignored bodies do not establish native absence or exact empty shape. |
| [Whoa](https://github.com/whoahq/whoa) | `6923b07f6c6d3d923a20c9d866c7fcb3da443b17` | Build-12340 client reimplementation. `ClientLink::CmdAuthLogonChallenge` reads independent security blocks; `SRP6_Client::CalculateProof` separately checks parameter lengths. TODOs, incomplete readers and random-generation gaps prevent treating it as original native proof. |
| [binana](https://github.com/thunderbrewhq/binana) | `722143ab4d4d007e05ca7e40b5403ceabd7f2cbf` | `profile/3.3.5a-windows-386` symbol/type catalog. Addresses locate original functions; names/prototypes are not disassembly or wire layouts. |
| [REA](https://github.com/morluto/rea) | npm package `rea-agents@6.5.0`; registry integrity retained in the local manifest | Static GNU objdump observations, a Ghidra 12.1.4 dossier for the `0x00464830` auth-challenge candidate, and complete batch pseudocode for all 915 existing heuristic seed addresses (915 success, 0 errors). See the [local native-cache README](../.upstream/native-12340/README.md), [candidate pseudocode index](../.upstream/native-12340/rea/protocol-candidate-pseudocode.jsonl), [address-to-source index](../.upstream/native-12340/rea/protocol-candidate-origins.jsonl), and [complete Evidence bundle](../.upstream/native-12340/rea/protocol-candidate-evidence.json). The seed set is not exhaustive; no wire layout is inferred. The auth dossier still has an unresolved call target, unknown PDB load state, and partial call-relationship coverage. |
| [WoW335a reverse-engineering journey](https://github.com/Sylian1337/WoW335a-Reverse-Engineering-Journey) | `0bcd3981e1e08241971f4f3f43f66a3fa9019df7` | Progress notes name reversed compound/movement handlers, but inspected notes do not supply those function bodies. Do not count a “reversed” progress label as inspected code. |
| [wowdecomp](https://github.com/SatyPardus/wowdecomp) | `b1c71b8bd108823bca952f16c6f83a7ad33b9648` | Second-priority, high-trust address-tagged C++ reconstruction of build-12340 client, including networking and message paths. Reconstructed code may differ from original binary. Use it to guide tracing where disassembly is silent; verify relied-on behavior against native instructions. Source code, offsets, names and opcode enums alone do not establish wire layouts, packet boundaries, or EOF policy. |

## Reviewed evidence entry points

- The [native cache README](../.upstream/native-12340/README.md) owns executable identity, cached artifacts, manifests, and reproducible extraction instructions.
- [Native login evidence](evidence/login-native-12340.md) and [wire primitive evidence](evidence/wire-primitives-12340.md) record reviewed instruction-level findings.
- The [published `wow_srp` API review](evidence/srp-0.7-api.md) records dependency API and panic findings.
- Feature-specific native conclusions and fixture provenance belong in the owning evidence dossier; the [SPEC-016 dossier](../tests/fixtures/spec_016/native-bootme.md) is one example.

## Native artifact retention

Agents must preserve new native research artifacts for reuse, not leave required
evidence only in `/tmp`, transient tool output or session history.

1. Inspect `.upstream/native-12340/README.md`, its manifest, existing disassembly,
   indexes and supplemental excerpts first. Reuse them when sufficient; do not
   repeat client acquisition or disassembly merely because the original temporary
   path is absent. The cached `client-12340.pe` supports static extraction.
2. If missing evidence requires disassembling `wow.exe` again, including a new
   instruction-boundary decode, or extracting additional initialized tables,
   strings or other image data, verify the pinned build-12340 image SHA-256
   before using it. Do not execute the image.
3. Save the new reusable output under `.upstream/native-12340/`, preferably in a
   cohesive feature/research subdirectory. Preserve addresses/ranges and raw bytes
   where relevant; distinguish code, embedded data and inferred annotations.
   Temporary working files are allowed but are not the final evidence cache.
4. Update the cache README and `manifest.json` with artifact paths, image identity,
   tool/version, purpose and limitations. Record reproducible extraction commands
   or retain a focused research script using the cached image, without depending
   on ephemeral acquisition paths. Update `SHA256SUMS` and verify the checksums
   using the cache README's documented commands.
5. Update the owning tracked spec/fixture dossier or evidence document with
   findings, exact function/address and artifact locators, provenance and remaining
   gaps. Keep enough reviewed contract evidence in tracked docs that normal tests
   and evidence handoff do not depend on this ignored cache.

This rule applies to every new extraction, not only SPEC-022. Keep cached images,
disassembly and research scripts gitignored; do not vendor them, modify reference
checkouts, introduce a production generator, or add cache dependencies to normal
builds/tests. Artifact retention avoids repeated extraction; it does not certify
wire compatibility, close unreviewed indirect paths, or replace mandatory source
comparison and independent fixtures. Cached artifacts avoid repeated extraction;
they are research material, not proof of wire compatibility or interoperability.

## Byte evidence

Use the [fixture convention](../tests/fixtures/README.md) for byte storage,
provenance, accepted versus unresolved cases, and independent expected values.
Evidence review does not make synthetic fixtures native captures.
