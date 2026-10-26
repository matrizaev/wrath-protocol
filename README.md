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

## Architecture and documentation

One standalone, runtime-neutral crate. Typed payloads are separate from framing,
header crypto and compression boundaries. Owned messages, checked byte helpers,
prepared plaintext frames and static directional dispatch are binding choices—not
decisions for each feature implementer to make again.

The documentation has distinct roles: [`docs/architecture.md`](docs/architecture.md)
holds binding design decisions; [`specs/README.md`](specs/README.md) explains the
spec lifecycle and documentation authority; [`specs/PLAN.md`](specs/PLAN.md)
tracks feature ownership and order; and [`specs/COVERAGE.md`](specs/COVERAGE.md)
tracks per-message and per-direction disposition. [`docs/bootstrap.md`](docs/bootstrap.md)
records implemented foundations, local verification and known infrastructure
gaps. The README intentionally avoids rolling spec numbers and coverage counts.
See [`docs/migration.md`](docs/migration.md) for consumer-owned migration adapters
and the [SPEC-001–009 research handoff](docs/evidence/spec-001-009-readiness.md)
for reviewed contracts and fixtures.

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
change starts in a numbered spec under `specs/`. Protocol-wide acceptance scope is in
[`specs/PLAN.md`](specs/PLAN.md); numbered specs define feature scope, while
message ownership and evidence gaps are tracked in
[`specs/COVERAGE.md`](specs/COVERAGE.md). Known reference defects and required
independent byte regressions are tracked in
[`specs/KNOWN-ORACLE-BUGS.md`](specs/KNOWN-ORACLE-BUGS.md); reviewed corrections
override source-layout candidates.

Spec lifecycle state and numeric work order derive from numbered spec files:
files under `specs/implemented/` are archived, and the next in-order spec is
first numbered file directly under `specs/`. No README maintains a separate
next-spec number. See [`specs/README.md`](specs/README.md) for lifecycle rules.

The root `Makefile` is the sole completion-gate definition:

```sh
make check          # Full gate; also the default `make` target
make quality        # Nightly format check, Clippy, tests/doctests
make architecture   # Focused structural checks
```

Focused `fmt`, `clippy`, and `test` targets are also available. Checks use
the installed Rust toolchain, plus nightly rustfmt for import grouping. GNU Make
and a POSIX shell are required for the Make targets.

Run supported feature combinations separately when features exist. Architecture
tests run with normal tests; add reproducible fuzz smoke runs once infrastructure
exists. CI runs the same `make check` target; require its quality job in branch
protection.
Report unavailable checks and unresolved evidence gaps explicitly. All required
checks must pass before completion; passing tooling does not replace review of
wire correctness, resource bounds, failure effects, and API contracts.
