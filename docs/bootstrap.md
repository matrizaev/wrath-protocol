# Architecture bootstrap and implementer entry point

[architecture.md](architecture.md) is binding. This page documents shared
foundations, implementation conventions, and common tooling. See
[specs/README.md](../specs/README.md) for lifecycle and numeric work order.
Owning specs freeze feature contracts before implementation; fixture dossiers
hold byte evidence and verification results. This page keeps no per-spec rollup.

## Available shared foundations

| Foundation | Location | Contract |
| --- | --- | --- |
| Fixed target | `types::{CLIENT_BUILD, CLIENT_VERSION, LOGIN_PROTOCOL_VERSION}` | Build 12340, version 3.3.5, login 8; no version negotiation |
| Structural guards | `tests/architecture.rs`, `tests/support/` | Cargo metadata, TOML/Rust AST, layout, visibility, dependency, test-backdoor, and lint-policy checks |
| Completion command | `Makefile`: `make check` | Sole shared gate: nightly formatting, Clippy, tests, architecture tests, and doctests |
| Hosted CI definition | `.github/workflows/check.yml` | Runs `make check` on push and pull requests; workflow presence does not prove a hosted run or branch protection |
| Login payloads | `login::messages::*` | Protocol-8 challenge, proof, reconnect, realm-list, transfer, and survey wire codecs; see owner specs 001–006 |
| Login framing | `login::framing` | Pure directional prefix/exact decoders and static dispatch for admitted login message pairs |
| Login SRP boundary | `crypto::login` | Public `wow_srp` role adapters; no local replacement crypto or upstream panic recovery |
| Shared codec kernel | `codec::{reader, writer}` | Checked bounded byte primitives reused by payload codecs; add primitives only with first approved use |
| Shared wire types | `types::{guid, calendar, vector, packed, u48, string}` | Lossless protocol values, validated strings, and checked conversions; see SPEC-009 |
| World opcode catalog | `world::opcode` | Directional raw opcode wrappers and codec availability; catalog availability is not native packet proof |
| Dance and minigame payloads | `world::messages::dance_minigame` | Thirteen native-evidenced codecs; ten assigned rows remain implementation-stage catalog-only, with no typed body claims |
| World framing | `world::framing` | Client/server header parsing, prepared plaintext frames, checked length limits, and directional dispatch boundaries |
| Header cryptography | `crypto::header`, `world::framing::encrypted` | `wow_srp` Wrath header crypto with documented state/progress effects |
| Compression/envelopes | `compression`, `world::envelope` | Bounded pure-Rust zlib and typed outer envelope boundaries; nested payloads remain with owning message specs |
| Authentication/addons | `world::messages::authentication` | Typed auth challenge/session/response and compressed addon records |
| Legacy redirection/control | `world::messages::redirection` | Six native-evidenced bodies; five provisional catalog candidates remain codec-free. SPEC-066 fixtures cover two phase-mapped encrypted sequences plus pre-encryption `0512` plaintext; custom-seed post-activation ciphertext is not claimed. See fixture dossier. |

For message-family ownership and body contracts, use the numbered spec and
[COVERAGE.md](../specs/COVERAGE.md). For implementation order, use numbered
filenames and [specs/README.md](../specs/README.md); no status table is maintained
here.

## Implementer checklist

1. Read `AGENTS.md`, [architecture.md](architecture.md), the selected spec,
   [shared contract](../specs/CONTRACT.md), and
   [known-oracle defects](../specs/KNOWN-ORACLE-BUGS.md).
2. Follow [source comparison](oracles.md#mandatory-source-hierarchy-and-comparison)
   and [row admission](../specs/CONTRACT.md#row-admission-and-nonblocking-catalog-only-dispositions).
   Record row-specific evidence and fixtures in the owning spec; continue work
   on independently evidenced codecs when a row is catalog-only.
3. Place code in its canonical family. Feature-private helper files are allowed;
   alternative generic cursors, endian utilities, framing, crypto, and compression
   implementations are not.
4. Reuse fixed-target constants from `types`. Document evidenced lengths,
   count widths, and conditional/nested boundaries. Check count and length
   feasibility against available bytes before allocation or iteration. Enforce
   decompression output limits during expansion where relevant.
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

`cargo test --test architecture` inspects Cargo metadata, parsed manifests, and
parsed Rust source ASTs. It checks:

- One standalone library, approved registry dependencies, crypto features, no
  build scripts, and enabled/default-visible test/documentation targets.
- Fixed root families, declared file graph, no orphan Rust sources, inline
  modules, `#[path]`, source symlinks, or opaque local/include source macros.
- Import/module/definition order and directory-module layout.
- Production test predicates on items, fields, variants, expressions, and
  expression-list macro inputs; external test-module/root lint exceptions only.
- Runtime/reference/model imports, straightforward aliases and relative paths,
  low-level dependency direction, crypto isolation, and private byte-engine
  implementation modules/re-exports.
- Cargo rustc/Clippy lint levels/priorities, assertion macro policy, root lint
  guards, justified narrow expectations, and nightly formatter settings.

Compiler visibility and Clippy remain part of enforcement. AST guards are not a
full name resolver or macro-expansion/type-system proof. Review shadowing,
transitive public re-exports, non-expression macro token grammars, and
proc-macro output manually. Two-source review, native completeness, invariant
protection, and wire bounds remain manual gates.

## Dependencies and review

Production dependencies are `wow_srp` 0.7, with default features disabled and
`srp-default-math` plus `wrath-header`; `thiserror` 2 for typed protocol errors;
and `flate2` 1 with default features disabled and the pure-Rust `rust_backend`
for bounded zlib streams. No native zlib FFI is enabled. `crypto::login`
delegates SRP and reconnect work to public wow_srp APIs; no upstream
crypto/RNG hardening is claimed. Trust its implementation. Known dependency
panic cases are documented and accepted without recovery or rollback guarantees.

Development-only dependencies support architecture checks and property tests;
none is a wire-format parser or protocol crypto. Further dependencies require a
concrete owning spec and review.

## Running checks

From the repository root:

```sh
make check          # Default target; full gate
make quality        # Format, Clippy, tests/doctests
make architecture   # Focused structural tests
make fmt
make clippy
make test
```

Before completion, also run the required direct checks from `AGENTS.md`:

```sh
cargo +nightly fmt --all --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
```

GNU Make, a POSIX shell, the installed Rust toolchain with Clippy, and nightly
rustfmt are required. There are currently no crate features; adding one requires
a documented supported feature matrix and corresponding gate commands.

## Verification and infrastructure limits

Per-feature local results and evidence gaps belong in the owning spec/dossier;
this page does not roll them up. CI is configured to run `make check`, but a
checked-in workflow does not prove hosted execution or branch protection. Fuzz
infrastructure/smoke runs and live-client captures are not established by
ordinary tests or source comparison. Report unavailable checks and assurance
gaps explicitly for each change.
