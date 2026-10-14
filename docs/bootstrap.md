# Architecture bootstrap and implementer entry point

The architecture in [architecture.md](architecture.md) is binding. This page
records what exists, what remains to implement, and how feature work reuses it.
The bootstrap is the user-approved prerequisite phase of
[SPEC-001](../specs/SPEC-001-login-challenge-requests.md), not a new implementation
order or completed protocol feature. SPEC-001 remains active and unimplemented.

## Available foundations

| Foundation | Location | Implemented contract |
| --- | --- | --- |
| Fixed target | `types::{CLIENT_BUILD, CLIENT_VERSION, LOGIN_PROTOCOL_VERSION}` | Build 12340, version 3.3.5, login 8; no version negotiation |
| Shared errors | `src/codec/error/mod.rs` | Typed size overflow and resource exhaustion; raw amounts retained |
| Explicit limits | `codec::Limits` | Allocation bytes, work units, nesting; no default policy caps |
| Shared ledger | `codec::Budget` | Atomic multi-resource charges, checked element arithmetic, shared child credit, depth restoration |
| Public API tests | `tests/budget.rs`, `tests/target.rs` | Ten ledger tests plus one target check; 8,100 small charge combinations, overflow/maxima, failure effects and typed sources |
| Structural guards | `tests/architecture.rs`, `tests/support/` | Twelve tests: real repository checks and adversarial guard fixtures |
| Completion command | `scripts/check.sh` | Nightly formatting, Clippy, tests/doctests, rustdoc, independent declared-MSRV check |
| Hosted CI definition | `.github/workflows/check.yml` | Separate `quality` and `msrv` jobs for push and pull requests |

No native packet, opcode catalog, byte cursor/writer, header framer/cipher wrapper,
compression backend, or update mask is implemented by this bootstrap. Do not
report foundation tests as native compatibility coverage.

The ledger is implemented accounting, not automatic enforcement of an absent
codec. Each future codec must prove wire feasibility and actually charge its
allocation/work paths. Cumulative allocation requests deliberately differ from
retained queue storage and total process memory.

## Implementer checklist

1. Read `AGENTS.md`, [architecture.md](architecture.md), the active spec,
   [shared contract](../specs/CONTRACT.md), and
   [known-oracle defects](../specs/KNOWN-ORACLE-BUGS.md).
2. Apply mandatory [two-source review](oracles.md#mandatory-two-source-implementation-review)
   before native codec/framing work. Record revisions/functions, comparisons,
   decisions, independent bytes, and material unresolved gaps in the owning spec.
3. Place code in its canonical family. Feature-private helper files are allowed;
   alternative generic cursors, endian utilities, budgets, framing, crypto,
   and compression implementations are not.
4. Reuse fixed-target constants from `types` and
   `codec::{Budget, Limits, CodecError, Resource}`. Document one top-level
   cost model and forward the same budget through every child. Check count
   feasibility separately; `charge_elements` does not inspect wire bytes.
5. Add missing byte primitives to private `codec::reader`/`codec::writer` when
   the first approved codec uses them. Add no unused primitive methods, public
   parser framework, or stub functions. Extend common errors for actual needs;
   feature-specific errors retain typed common/dependency sources.
6. Define owned validated packet types and direction-explicit entry points.
   Encode body/packet/frame length coverage explicitly. Protect coupled
   flag/content/count invariants; leave application interpretation outside.
7. Add independent public-codec fixtures, truncation/unknown/boundary and arbitrary
   input tests. Test preparation/cipher progression where relevant. Introduce
   fuzz targets and reproducible smoke commands through approved decoder scope;
   record any absent fuzz infrastructure explicitly.
8. Run focused tests, then the full completion command. Review macro expansions,
   visibility/re-exports, cost models, wire evidence, and failure effects manually.
   Do not change guards or architectural defaults merely to make a feature pass.

## Structural enforcement scope

`cargo test --test architecture` inspects real Cargo metadata, parsed manifests,
and parsed Rust source ASTs. It checks:

- One standalone library, approved registry dependencies, crypto features, no
  build scripts, and enabled/default-visible test/documentation targets.
- The fixed six root families, declared file graph, no orphan Rust sources,
  inline modules, `#[path]`, source symlinks, or opaque local/include source macros.
- Import → module declaration → definition order and directory-module layout.
- Production test predicates on items, fields, variants, expressions, and
  expression-list macro inputs; external test-module/root lint exceptions only.
- Runtime/reference/model imports, straightforward aliases and relative paths,
  low-level dependency direction, crypto isolation, and private byte-engine
  implementation modules/re-exports. Pure IP address value types remain allowed.
- Cargo rustc/Clippy lint levels/priorities, assertion macro policy, root lint
  guards, justified narrow expectations, and nightly formatter settings.

The approved dependency set is intentionally closed. A concrete owning spec and
review must update the set when a real dependency, target, or feature is added.
That is not permission to weaken ownership or forbidden-construct checks.

Compiler visibility and Clippy remain part of enforcement. AST guards are not a
full name resolver or macro-expansion/type-system proof. They conservatively
inspect ordinary imports/aliases; review shadowing, transitive public re-exports,
non-expression macro token grammars, and proc-macro output manually. Local macros
need explicit reviewed guard approval; no packet DSL or code generator is approved.
Two-source review, native completeness, invariant protection, and resource cost
models remain manual gates. Architecture tests do not prove those properties.

## Dependencies and review

The existing `wow_srp` 0.7 configuration is unchanged. The bootstrap does not
exercise crypto or replace its algorithms.

- Production `thiserror` 2.x serves the implemented typed error and source chain.
  It is an established derive-only error helper, not a crypto/compression backend;
  errors use standard `std::error::Error` contracts. Its proc-macro dependencies
  run at build time and remain supply-chain review considerations.
- Development-only `cargo_metadata` 0.23 reads Cargo's actual package/target/
  dependency model. It invokes local Cargo offline after test dependencies have
  been built; no oracle checkout or remote service is used by tests.
- Development-only `syn` 2 with `full`, `parsing`, and `visit` parses Rust ASTs.
  `toml` 0.8 with `parse` reads lint/formatter configuration structurally.
  Their serde/parser transitive dependencies are tooling only, not wire parsing.

All added dependencies serve implemented behavior. No compression, extra crypto,
logging, production serde, runtime, generator, or speculative property-test
framework is added. Source/API review used locally cached published crate docs;
Context7 tools were unavailable in this session.

## Running checks

From any working directory, invoke the repository script by its path:

```sh
bash scripts/check.sh
```

Requires nightly with rustfmt, stable/current toolchain with Clippy, Python 3.11+
(for TOML reading), and the exact declared MSRV toolchain. The script reads
`package.rust-version`; it never substitutes current stable or installs tools.

Focused/diagnostic commands:

```sh
cargo test --test budget
cargo test --test architecture
bash scripts/check.sh quality
bash scripts/check.sh msrv
```

Only the default/`all` mode, or both split jobs, represents the full gate.
Architecture tests run under normal `cargo test`, including CI's quality job.
There are currently no crate features; adding one requires a documented
supported feature matrix and corresponding commands in the gate.

CI uses read-only permissions and a revision-pinned checkout action. Toolchains
are installed through rustup, with MSRV read from the manifest. Both jobs must
be required in repository branch protection by its maintainers. A checked-in
workflow does not prove a hosted run passed or that branch protection is set.
The ignored lockfile is resolved before CI's locked MSRV check; this does not
claim reproducible dependency selection across runs.

## Verification results and gaps

The local quality gate passed nightly formatting, warning-denied Clippy,
23 integration tests plus one doctest, and warning-denied rustdoc. These are
foundation/structural tests, not native codec compatibility tests. The full gate
still exits with failure at independent MSRV verification below.

The local environment has stable reporting `rustc 1.99.0` and nightly, but lacks
named `1.99-x86_64-unknown-linux-gnu` toolchain. Independent MSRV checking fails:

```text
error: toolchain '1.99-x86_64-unknown-linux-gnu' is not installed
```

Do not mark this unavailable check as passed or bootstrap/full feature completion
as all-green. Declared `rust-version` and lint/formatter policy are unchanged.
Hosted CI has not been run from this working tree. Fuzz infrastructure and native
protocol codecs remain absent; no fuzz or native compatibility assurance is claimed.
