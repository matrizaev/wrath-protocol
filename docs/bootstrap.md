# Architecture bootstrap and implementer entry point

The architecture in [architecture.md](architecture.md) is binding. This page
records what exists, what remains to implement, and how feature work reuses it.
The bootstrap is the prerequisite phase of
[SPEC-001](../specs/SPEC-001-login-challenge-requests.md), not a new implementation
order or completed protocol feature. SPEC-001 remains active and unimplemented.

[Current SPEC-001–009 handoff](evidence/spec-001-009-readiness.md) separates
reviewed research contracts/fixtures from absent codecs. SPEC-008 now follows
user-approved wow_srp trust policy: document/accept dependency panics, without
patches, panic catching or deterministic RNG test gates. Numeric order remains. New test guidance calls for labeled tables/proptest at
first actual decoder-test use, not speculative dependencies in this bootstrap.

## Available foundations

| Foundation | Location | Implemented contract |
| --- | --- | --- |
| Fixed target | `types::{CLIENT_BUILD, CLIENT_VERSION, LOGIN_PROTOCOL_VERSION}` | Build 12340, version 3.3.5, login 8; no version negotiation |
| Public API test | `tests/target.rs` | Fixed build, client version, and login protocol constants |
| Structural guards | `tests/architecture.rs`, `tests/support/` | Twelve tests: real repository checks and adversarial guard fixtures |
| Completion command | `Makefile`: `make check` | Sole gate definition: nightly formatting, Clippy, tests/doctests and rustdoc |
| Hosted CI definition | `.github/workflows/check.yml` | One quality job running `make check` on push and pull requests |

No native packet, opcode catalog, byte cursor/writer, header framer/cipher wrapper,
compression backend, or update mask is implemented by this bootstrap. Do not
report foundation tests as native compatibility coverage.

## Implementer checklist

1. Read `AGENTS.md`, [architecture.md](architecture.md), the active spec,
   [shared contract](../specs/CONTRACT.md), and
   [known-oracle defects](../specs/KNOWN-ORACLE-BUGS.md).
2. Apply mandatory [two-source review](oracles.md#mandatory-two-source-implementation-review)
   before native codec/framing work. Record revisions/functions, comparisons,
   decisions, independent bytes, and material unresolved gaps in the owning spec.
3. Place code in its canonical family. Feature-private helper files are allowed;
   alternative generic cursors, endian utilities, framing, crypto, and compression
   implementations are not.
4. Reuse fixed-target constants from `types`. Document evidenced lengths, count
   widths, and conditional/nested boundaries. Check count and length feasibility
   against available bytes before allocation or iteration. Enforce decompression
   output limits during expansion where relevant.
5. Introduce private `codec::reader`/`codec::writer` helpers with their first
   approved codec use, then extend them as needed. Add no unused primitive methods,
   public parser framework, or stub functions. Introduce shared errors only for
   implemented failures; feature errors retain typed shared/dependency sources.
6. Define owned validated packet types and direction-explicit entry points.
   Encode body/packet/frame length coverage explicitly. Protect coupled
   flag/content/count invariants; leave application interpretation outside.
7. Add independent public-codec fixtures, truncation/unknown/boundary and arbitrary
   input tests. Test preparation/cipher progression where relevant. Introduce
   fuzz targets and reproducible smoke commands through approved decoder scope;
   record any absent fuzz infrastructure explicitly.
8. Run focused tests, then the full completion command. Review macro expansions,
   visibility/re-exports, wire bounds, evidence, and failure effects manually.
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
Two-source review, native completeness, invariant protection, and wire bounds
remain manual gates. Architecture tests do not prove those properties.

## Dependencies and review

The production dependency is `wow_srp` 0.7, with default features disabled and
`srp-default-math` plus `wrath-header`. No crypto wrapper is implemented yet.
Trust its implementation; test our protocol adaptation, not upstream algorithms/
RNG. [Known panic cases](evidence/srp-0.7-api.md) are documented and accepted,
without recovery/rollback guarantees. No patch/private API/panic catcher needed.

- Development-only `cargo_metadata` 0.23 reads Cargo's actual package/target/
  dependency model. It invokes local Cargo offline after test dependencies have
  been built; no oracle checkout or remote service is used by tests.
- Development-only `syn` 2 with `full`, `parsing`, and `visit` parses Rust ASTs.
  `toml` 0.8 with `parse` reads lint/formatter configuration structurally.
  Their serde/parser transitive dependencies are tooling only, not wire parsing.

Development dependencies serve structural checks, not protocol behavior. Introduce
`thiserror` 2.x with the first implemented typed errors; other dependencies require
a concrete owning spec and review.

## Running checks

From the repository root:

```sh
make check          # Default target; full gate
make quality        # Format, Clippy, tests/doctests, rustdoc
make architecture   # Focused structural tests
make fmt
make clippy
make test
make doc
cargo test --test target
```

From elsewhere use `make -C /path/to/wrath-protocol check`. GNU Make, a POSIX
shell, the installed Rust toolchain with Clippy, and nightly rustfmt are required.
Targets contain the single gate definition. `check`/`quality` prerequisites are
serial and fail-fast even with `make -j`.

Architecture tests run under normal `cargo test`, including CI's quality job.
There are currently no crate features; adding one requires a documented
supported feature matrix and corresponding commands in the gate.

CI uses read-only permissions and a revision-pinned checkout action. It installs
stable for building and nightly for formatting, then runs `make check`. Maintainers
must require the quality job in branch protection. A checked-in workflow does not
prove a hosted run passed or that branch protection is set.

## Verification results and gaps

The local completion gate covers thirteen integration tests: twelve architecture
checks and one fixed-target metadata test. No doctests exist yet.

Latest trust-policy check: fmt/Clippy pass; rustdoc and fixed-target test pass
separately. Full make check currently fails two manifest architecture tests under
concurrent Cargo.toml dev-dependency updates to syn3.0.9/toml1.1.8, reporting
"unexpected content, expected nothing". These dependency edits remain untouched;
the policy update changes no guards, lints or runtime code. Dependency review
versions listed above describe the earlier bootstrap baseline, not certification
of those concurrent upgrades.

Foundation and structural tests are not native codec compatibility coverage.
Hosted CI has not been run from this working tree. Fuzz infrastructure and native
protocol codecs remain absent; no fuzz or native compatibility assurance is claimed.
