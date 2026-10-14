# SPEC-001–009 implementation handoff

## Research handoff snapshot

At this research handoff, SPEC-001 remained active and no protocol codecs had
been implemented. Subsequent implementation status is recorded in
[bootstrap](../bootstrap.md) and the owning spec.
SPEC-001–009 have reviewed protocol/API contracts and concrete implementation
plans. Wire fixtures cover codec layouts; SPEC-008's inputs cover adapter
boundaries, not upstream cryptographic algorithms. The user clarified that
wow_srp is trusted and documented dependency panics are accepted. The former
SPEC-008 approval/deterministic-RNG gate is removed. Numeric implementation order
and mandatory implementation review still apply; later plans do not bypass001.

“Contract reviewed” means field order, boundaries, branches, unknown handling,
resource checks, canonicalization and public API/error choices are recorded.
It does not mean implementation, executed native captures, passing codec tests,
compatibility coverage, or a guarantee about upstream crypto/RNG. Testing or
hardening wow_srp internals is outside scope.

| Spec | Handoff | Saved literal files | Main decisions |
| --- | --- | ---: | --- |
| [001](../../specs/implemented/SPEC-001-login-challenge-requests.md) | contract-ready / active | 9 | account UTF8 octets0..255; immutable metadata; exact packet/error priority |
| [002](../../specs/implemented/SPEC-002-login-logon-challenge-replies.md) | contract-reviewed / order-waiting | 35 | reserved00; raw results; independent security/high bits; G/P0..255; matrix count1..255 |
| [003](../../specs/implemented/SPEC-003-login-logon-proofs.md) | contract-reviewed / implemented after handoff | 34 | all proof tails; raw token/K records; result04-only flags; native survey04 |
| [004](../../specs/implemented/SPEC-004-login-reconnect-replies-and-proofs.md) | contract-reviewed / implemented | 18 | reconnect58+30*K; server success/failure-specific boundaries; 11 public codec tests |
| [005](../../specs/implemented/SPEC-005-login-realm-lists.md) | contract-reviewed / implemented after handoff | 18 | protected footer/body; field-specific255 strings; raw metadata; body/count maxima |
| [006](../../specs/implemented/SPEC-006-login-patch-transfer.md) | contract-reviewed / order-waiting at handoff | 15 | native transfer applicability; filename0..254; binary data and metadata |
| [007](../../specs/implemented/SPEC-007-login-framing-and-dispatch.md) | implemented | 6 | all16 message-direction pairs/11 opcodes; allocation-free boundary inspection |
| [008](../../specs/implemented/SPEC-008-srp-and-integrity-boundary.md) | contract-reviewed / order-waiting | 12 | trusted public crypto APIs; protocol adaptation tests; known dependency panics documented and accepted |
| [009](../../specs/implemented/SPEC-009-wire-primitives-and-bounds.md) | contract-reviewed at handoff; implemented afterward | 49 | raw GUID/float/calendar/packed words; distinct strings; no false NamedGuid/Bool abstraction |

These196 files belong to001–009; total corpus316 files across22 specs includes
later research, not later implementation. Each owner README explicitly links
its metadata, including native-cases.md where split. Tests must explicitly select
reviewed IDs; no unresolved-directory globbing or oracle-computed expectations.

## Evidence and decisions

- [Login native/source dossier](login-native-12340.md): per-message mandatory
  wow_messages/AC comparison, exact native routines/instructions, acquisition and
  verified SHA-256. Original executable inspected statically, never executed,
  patched or added to repository. Missing AC paths are recorded, not agreement.
- [Primitive dossier](wire-primitives-12340.md): corrected native calendar masks,
  context-owned chat names, string/Bool helpers, GUIDs/vectors/packed words.
- [Published crypto API dossier](srp-0.7-api.md): Cargo-locked0.7.0 versus checkout,
  actual public calls, secret-safe errors and state/failure effects.
- [Oracle defect ledger](../../specs/KNOWN-ORACLE-BUGS.md): named corrections and
  regression IDs; native proof-tail observations are now explicitly classified.

No padding heuristic: logon server01 has lengths32/4/2 for result0/4/other;
reconnect server03 has lengths4/2 for success/failure. Nonzero reconnect telemetry
uses the same30-byte record as logon. Native survey04 is client-originated;
missing protocol8 reference export does not remove an exercised native writer.

Shared byte helpers appear only with actual implementation users:001 establishes
reader/writer/errors;002..004 extend needed scalar operations;005 adds NUL read
and protected bounded subreaders with absolute offsets;009 extends those same
helpers, never a second byte engine. Login public codecs use complete packet
APIs, not redundant public body APIs. No manifest/lint/tooling changes here.

## SPEC-008 trust boundary — policy resolved

Use approved published wow_srp as-is. Trust implementation unless a concrete
correctness/compatibility bug is established; report genuine bugs without silently
claiming affected behavior is correct. No patch/fork, handwritten crypto, panic
catcher, private/test-only import or deterministic RNG injection. Testing/hardening
upstream algorithms or entropy paths is outside protocol-layer scope.

[Known dependency panic cases](srp-0.7-api.md) include RNG failures, invalid
randomly generated public keys and an all-zero intermediate scan. Document
transitive cases under affected public methods' Panics contracts and accept
propagation. Result covers actual returned errors, not a dependency no-panic
promise. No post-panic rollback, retry or recovery guarantee. Missing deterministic
or fallible RNG APIs no longer block handoff; no runtime probe is needed.

Test our credential/parameter/public-key adaptation, exact byte representations,
role flows, error redaction and normal-return state effects through supported
public APIs. Server reconnect refreshes challenge on both true/false; read current
challenge each time, without promising random bytes never repeat. Integrity/2FA
verification remains caller-owned where APIs are absent. Our codec validation,
forbidden constructs and lint policy are unchanged. No dependency change required.

## Property-test dependency at first actual use

Current AGENTS.md requires labeled table-driven tests and proptest where relevant.
First decoder properties in001 are concrete use: arbitrary byte vectors plus
structured variants/raw tags/i32/IP/UTF8 names and targeted S/N/constant mutations.
Proposed dev-only proptest1.12 uses defaults-off/std-only. Cached published1.12.0
Cargo.toml and test_runner/config.rs reviewed: established MIT/Apache-2.0 test
library; std brings rand0.10/system entropy, regex-syntax, num-traits, with test
RNG/support bitflags/chacha20/core_detect/rand_xorshift/unarray. Disabling defaults
omits fork/timeout/bit-set and associated rusty-fork/tempfile/bit-vec dependencies.
These are test generation dependencies, not approved protocol cryptography.
Context7 unavailable; review uses installed published source, not remote freshness
claims. No dependency was added at handoff; SPEC-001 implementation later adds
reviewed thiserror 2 and defaults-off/std-only proptest 1.12.

001 plan specifies exact dev guard/version/feature changes and negative guard
regressions; production proptest remains forbidden. Preserve independent bytes,
all prefixes, labeled boundaries and named regressions. Replay recorded u64 seeds
through PROPTEST_RNG_SEED; retain minimized failures as explicit literal regression
cases. Property tests do not substitute for fuzz infrastructure or byte evidence.

## Required implementation work and validation

Each approved implementation still needs production codec paths; public exact
READ, independently constructed WRITE, LENGTH, every relevant strict prefix,
trailing/error precedence, all conditional forms and max/max-plus-one tests;
plus arbitrary/structured input, allocation feasibility and failure-effects tests.
Source/fixture audits do not substitute for these tests. Fuzz infrastructure is
absent; gap is explicit and no fuzz assurance is claimed.

Research audits check literals, metadata lengths/fields, native corrections,
counts, links/anchors, locator paths and plan ownership. The normal completion
gate remains make check (nightly fmt, Clippy, tests and rustdoc); existing baseline
has12 architecture tests and one target test, zero native codec tests. Hosted CI
and branch protection are unverified. Fixture/field audits (315 total/195 early-
scope), plan/spec/link/locator audits, git diff --check and reference-cleanliness
checks pass. Original native SHA-256 was previously reconfirmed.

Latest trust-policy validation: fmt/Clippy pass; rustdoc/target test pass
separately. make check fails two manifest architecture tests with current
toml1.1.8: "unexpected content, expected nothing". Concurrent dev-dependency
edits in Cargo.toml were left untouched; no tooling/guard/lint change belongs
to this policy update. Earlier full baseline gate passed, but current full gate
must not be reported as green. None of these checks implements codec tests or
constitutes SRP runtime testing.

Implementation plans under .codex/ are Git-ignored and remain local. Tracked
specifications, these evidence dossiers and fixture metadata carry durable
research contracts; preserving ignored plans in version control requires an
explicit user decision. No commits, reference edits or consumer changes made.
