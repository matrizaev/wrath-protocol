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
generator. Production dependencies are crates.io `wow_srp` 0.7 with default
features disabled and `srp-default-math` plus `wrath-header`, and `thiserror` 2.x
for implemented typed errors. Never hand-roll cryptography. Add other compression
or crypto dependencies only for a concrete spec and security review.

## Architecture and current status

One standalone, runtime-neutral crate. Typed payloads are separate from framing,
header crypto and compression boundaries. Owned messages, caller-selected shared
budgets, prepared plaintext frames and static directional dispatch are binding
choices—not decisions for each feature implementer to make again.

Shared `codec::{Budget, Limits, CodecError, Resource}`, public accounting tests,
Cargo/Rust-AST architecture guards and a completion/CI gate are bootstrapped.
Native packet codecs remain unimplemented; SPEC-001 stays active. Foundations
do not establish native compatibility or completion of later primitive specs.
See [`docs/bootstrap.md`](docs/bootstrap.md) for reuse/status and
[`docs/migration.md`](docs/migration.md) for Rustshire-owned migration adapters.

## Quality contract

Correctness and explicit wire invariants come first, followed by clarity,
minimal design, idiomatic Rust, and measured performance. Public APIs expose
validated protocol types and contextual typed errors. Codec contracts include
aggregate resource bounds and explicit failure effects, including stateful
header crypto. Caller resource budgets remain distinct from wire validity.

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

Shared full gate: `bash scripts/check.sh` (Python 3.11+ required). Equivalent
individual commands:

```sh
cargo +nightly fmt --all --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features
cargo +1.99 check --all-targets --all-features --locked
```

Nightly rustfmt and the declared MSRV toolchain (currently 1.99) are needed for
verification. Run supported feature combinations separately when features
exist. Architecture tests already run with normal tests; add reproducible fuzz
smoke runs once infrastructure exists. CI defines quality and MSRV jobs; require
both in branch protection. Local named `1.99` toolchain is currently unavailable,
so independent MSRV verification remains blocked.
Report unavailable checks and unresolved evidence gaps explicitly. All required
checks must pass before completion; passing tooling does not replace review of
wire correctness, resource bounds, failure effects, and API contracts.
