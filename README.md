# wrath-protocol

`wrath-protocol` is a hand-maintained Rust library for the complete login and
world client/server protocol used by unmodified WoW 3.3.5a, client build 12340.
Its target is complete version coverage, not only packets currently exercised
by a particular application.

This standalone crate owns packet/message representations, opcode catalogs,
wire codecs, and framing. Use idiomatic Rust APIs, strong protocol-specific types,
and typed errors. Malformed wire input must fail before validated message
construction. Successful decoding establishes wire validity, not application
eligibility or authorization.

The crate is independent of application models and server implementations.
Callers own sockets, connection/session orchestration, runtime infrastructure,
gameplay rules, and adapters between protocol values and application types.

Rust source is the maintained source of truth; there is no ongoing code
generator. Production dependencies include crates.io `wow_srp` 0.7 with default
features disabled and `srp-default-math` plus `wrath-header`, and `thiserror` 2
for typed protocol errors. Never hand-roll cryptography. Add other compression or
crypto dependencies only for a concrete spec and security review.

## Architecture and current status

One standalone, runtime-neutral crate. Typed payloads are separate from framing,
header crypto and compression boundaries. Owned messages, checked byte helpers,
prepared plaintext frames and static directional dispatch are binding choices—not
decisions for each feature implementer to make again.

Fixed-target constants, architecture guards, and the completion/CI gate are in
place. SPEC-001 challenge requests, SPEC-002 challenge replies, SPEC-003
logon proofs/results/survey, SPEC-004 reconnect replies/proofs, SPEC-005
realm lists, and SPEC-006 transfer messages have independent public byte tests.
SPEC-007 adds pure directional login framing and dispatch; SPEC-008 adds
wow_srp-backed login adapters without owning packet codecs; SPEC-009 adds
shared, publicly tested wire primitives. SPEC-010 adds the static world opcode
catalog and preserves unresolved direction evidence; SPEC-011 adds world framing,
SPEC-012 adds header crypto, SPEC-013 adds bounded zlib/envelope codecs, and
SPEC-014 adds typed world authentication/addon payloads; SPEC-001–018 are archived.
SPEC-015 adds per-message character-screen codecs with independent fixtures and
passing local quality gates. SPEC-016 adds 14 reviewed liveness/login/logout
body codecs; native endpoint review closes BOOTME as catalog-only/nonblocking,
not codec-supported. SPEC-017 adds query/template and inspect bodies;
SPEC-018 adds shared movement information with raw integer fall time and ordered
jump slots A/B. SPEC-019 is next. Movement packets and typed object-update
payloads remain owned by later specs. Local gate results appear in `docs/bootstrap.md`.
See [`docs/bootstrap.md`](docs/bootstrap.md) for reuse/status and
[`docs/migration.md`](docs/migration.md) for Rustshire-owned migration adapters.
[SPEC-001–009 research handoff](docs/evidence/spec-001-009-readiness.md) records
reviewed contracts/fixtures and trusted-wow_srp policy, including accepted,
documented dependency panics. Missing deterministic RNG hooks are not blockers.

## Quality contract

Correctness and explicit wire invariants come first, followed by clarity,
minimal design, idiomatic Rust, and measured performance. Public APIs expose
validated protocol types and contextual typed errors. Codec contracts include
checked lengths/counts, bounded decompression and explicit failure effects,
including stateful header crypto. Application limits remain caller-owned.

Independent exact-byte fixtures, malformed/truncated-input cases, arbitrary-input
tests, and stateful regressions are required as codecs are introduced. Lints and
round trips alone do not prove compatibility. Production behavior must not
change under test configuration; exceptions to lint policy require narrow,
justified review, and forbidden constructs require explicit approval.

[`AGENTS.md`](AGENTS.md) defines mandatory development rules;
[`docs/architecture.md`](docs/architecture.md) defines enduring contracts.
Structural checks and CI definitions exist; normal tests run architecture guards.
Guards do not prove native wire evidence, invariant/resource correctness, macro
expansions or hosted CI execution. Manual review remains mandatory. Fuzz
infrastructure is not yet implemented; no fuzz assurance is claimed.

## Development

No sibling repositories or local reference checkouts are required to build or
run tests. Read [`AGENTS.md`](AGENTS.md), [`docs/architecture.md`](docs/architecture.md), and
[`docs/oracles.md`](docs/oracles.md) before implementation. Every behavior
change starts in a numbered spec under `specs/`. The full feature roadmap is
[`specs/PLAN.md`](specs/PLAN.md); message ownership and evidence gaps are tracked
in [`specs/COVERAGE.md`](specs/COVERAGE.md). Known reference defects and required
independent byte regressions are tracked in
[`specs/KNOWN-ORACLE-BUGS.md`](specs/KNOWN-ORACLE-BUGS.md); reviewed corrections
override source-layout candidates.

The root `Makefile` is the sole completion-gate definition:

```sh
make check          # Full gate; also the default `make` target
make quality        # Nightly format check, Clippy, tests/doctests, rustdoc
make architecture   # Focused structural checks
```

Focused `fmt`, `clippy`, `test`, and `doc` targets are also available. Checks use
the installed Rust toolchain, plus nightly rustfmt for import grouping. GNU Make
and a POSIX shell are required for the Make targets.

Run supported feature combinations separately when features exist. Architecture
tests run with normal tests; add reproducible fuzz smoke runs once infrastructure
exists. CI runs the same `make check` target; require its quality job in branch
protection.
Report unavailable checks and unresolved evidence gaps explicitly. All required
checks must pass before completion; passing tooling does not replace review of
wire correctness, resource bounds, failure effects, and API contracts.
