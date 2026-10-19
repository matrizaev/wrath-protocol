# wrath-protocol agent instructions

## Scope

- Support the complete login and world protocol for unmodified WoW 3.3.5a client build 12340: both directions, all defined messages, opcodes, and wire layouts. Do not narrow support to packets currently used by any particular application.
- Own wire representations, message codecs, framing, and opcode catalogs. Sockets, connection/session orchestration, server runtime, and infrastructure are caller-owned.
- Remain a standalone protocol layer, independent of application models and server implementations. Conversions to application types belong in caller-owned adapters.
- Hand-maintain Rust declarations and codecs. Do not add an ongoing code generator or generated source.
- Use `wow_srp` 0.7 with default features disabled and `srp-default-math` plus `wrath-header` for SRP and Wrath header crypto. Trust its implementation unless a concrete correctness/compatibility bug is established; report such bugs rather than silently claiming correct behavior. Do not patch/fork it, hand-write replacement crypto, catch its panics, or access private/test-only APIs.
- Own protocol adaptation, documented public-API preconditions, byte representations, safe error mapping, and normal-return state effects—not testing or hardening `wow_srp` itself. Missing deterministic randomness injection or fallible entropy APIs are not blockers. Document known dependency panic cases and accept propagation; no dependency no-panic assurance or panic recovery is required. Keep our own codec validation, forbidden-construct rules, and lint levels unchanged.
- Keep other third-party dependencies minimal; require a concrete spec and security review for additional crypto/compression dependencies.

## Wire correctness

- Treat build 12340 as the only supported client version. Do not add cross-version abstractions without a spec.
- Preserve bitmask semantics and raw bits. Flags are not mutually exclusive enum discriminants.
- Validate untrusted bytes at the protocol boundary. Reject malformed input before constructing validated messages; successful decoding establishes wire validity, not application eligibility or authorization.
- Make invalid wire states unrepresentable where type invariants allow.
- Do not silently discard unknown values or bits when the wire contract requires preservation or explicit rejection.
- Keep gameplay rules and application policy out of codecs. Do not reject valid wire representations solely because an application would reject their meaning.
- Bound every length, count, and allocation read from the wire before allocating or looping. Use checked arithmetic and `TryFrom` for lengths, offsets, and narrowing conversions; no `as` casts that can truncate, wrap, or change sign.
- Decoders never read past the input or trust declared lengths. Truncation, overlong, and trailing-byte cases return typed errors. Prefix/stream decoders explicitly return consumed length or remainder and distinguish incomplete input from malformed input; complete-message decoders reject trailing bytes.
- Each codec spec states evidenced input/output lengths, count widths, and conditional/nested boundaries. Validate count/length feasibility against remaining bytes before allocating or iterating; remainder arrays must make progress. Compression enforces an explicit output limit during expansion and checks declared versus actual lengths.
- Separate native wire constraints from caller-selected application limits. A caller's decompression output limit is not a native validity rule; report its exhaustion distinctly from malformed input. Do not impose arbitrary limits that silently narrow valid build-12340 representations.
- Document failure effects for readers, writers, output buffers, and stateful header crypto. Prepare fallible validation, size arithmetic, and capacity checks before committing coupled state changes. A returned failure must either leave affected state unchanged or report its documented consumed/written progress and recovery requirement. Never imply retry safety after irreversible crypto-state advancement. Accepted `wow_srp` panics are not returned errors: document propagation without promising rollback or recovery.
- Round trips alone do not prove compatibility. Test exact bytes, lengths, conditional layouts, truncation/error cases, and message directions. Differential tests against an oracle are useful but need independent expected-byte fixtures for tricky behavior.

## Rust style and quality conventions

### Design priorities

- Optimize in order for wire correctness and explicit invariants, comprehensibility, the smallest sufficient implementation, idiomatic Rust, and measured performance. More lints, types, or layers do not by themselves improve quality.
- Before implementation, identify protocol concepts, wire invariants, ownership, resource bounds, state transitions, and failure modes in the active spec. Resolve materially ambiguous wire contracts through oracle evidence; do not guess.
- Add no speculative features, extension points, traits, generics, typestates, or dependencies. Use iterator transforms when clear and loops/local mutation when stateful work is clearer.
- Read `docs/architecture.md` and `docs/bootstrap.md` before feature implementation. Architecture decisions are binding: one standalone crate, fixed canonical root families, typed payloads separate from framing/crypto, owned messages by default, prepared plaintext frames, shared checked byte helpers, and caller-owned application adapters. Feature specs may not choose alternate general architecture. Deviations require user approval, an owning spec, updated architecture and guards.
- Add needed private reader/writer primitives and typed errors to `codec` with their first actual approved use, then reuse them. Never create feature-local byte engines, endian utilities, hidden caps, or generic parser frameworks. SPEC-009 extends the same helpers in normal order, not replaces them.
- Keep `docs/architecture.md` authoritative for enduring contracts and ownership boundaries. Track delivery status, spec numbers, and evidence gaps in specs and `docs/bootstrap.md`, not architecture.

### Types and APIs

- Model wire protocol concepts with semantic newtypes, enums, private fields, and state-specific types when they protect wire invariants or prevent misinterpretation.
- Establish invariants at construction or decoding with constructors, `TryFrom` / `TryInto`, `FromStr`, or dedicated parse methods. Trusted/validated values are not revalidated.
- Use standard vocabulary when semantics fit: `From` / `Into`, `AsRef` / `Borrow`, `Display`, `Error`, `Iterator` / `IntoIterator`, `Option`, `Result`, and `?`. Do not add ad-hoc conversion helpers when a standard trait fits.
- Borrow for observation (`&[u8]`, `&str`). Own data that must outlive the caller. Clone only when an independent owned value is truly needed; never clone in hot packet parsing/serialization paths. Use explicit lifetimes for real borrowing relationships. Avoid unneeded allocations and lossy conversions in codecs.
- Keep public APIs narrow and cohesive. Expose behavior and validated types, not representation. Use concrete types until polymorphism is required; do not add traits, generics, or typestates speculatively.
- Mark public functions and types whose results must not be ignored with `#[must_use]`. Derive standard traits (`Debug`, `Clone`, `PartialEq`, `Eq`, and `Hash` where appropriate) on protocol types.
- Typed errors with useful context and preserved sources. Use `thiserror` 2.x once error types exist (not before); use `From` plus `?` when conversion is natural; never erase failure distinctions.
- Document public contracts, wire layouts, invariants, and non-obvious protocol quirks with doc comments and examples; examples run as doctests. Comments must not compensate for weak types or unclear names.

### Forbidden in production code

- `unwrap`, `expect`, unchecked indexing or slicing, `panic!`, `todo!`, `unimplemented!`, `dbg!`, `print!`/`eprintln!`-style output, assertion macros (`assert!`, `assert_eq!`, `assert_ne!`, `debug_assert!`, `debug_assert_eq!`, `debug_assert_ne!`), and `unsafe`. Wire invariants return typed errors.
- These bans apply to our production source and macro expansions. They do not require patching/catching accepted `wow_srp` panics or granting new local lint exceptions.
- Tests may use `unwrap`, `expect`, indexing, and assertions when readable.
- `#[cfg(test)]` only gates test modules and test helpers. Never add test-only branches or backdoors to production code.
- `#[allow(...)]` needs a justification. Prefer `#[expect(lint, reason = "...")]` scoped to the narrowest item so stale suppressions fail the build. No blanket crate-level `allow`.
- Do not lower lint levels, hide failing code behind feature/test configuration, or add exemptions to make checks pass. A necessary lint exception needs a specific reason and review; exceptions to a forbidden construct or authoritative tooling policy require explicit user approval. Review lint attributes and macro expansions, not only Clippy output.
- Production behavior has one path. Test predicates in `cfg`, `cfg_attr`, and `cfg!` must not change production imports, items, fields, variants, or execution. Only external test-module/test-support declarations and crate-root conditional lint policy are exceptions; test helpers belong inside test modules.

### Tooling configuration (authoritative)

- `Cargo.toml` `[lints]` is the source of truth for rustc and Clippy lint levels: `clippy::all` and `clippy::pedantic` denied, plus explicit denies for `unwrap_used`, `expect_used`, `panic`, `indexing_slicing`, `arithmetic_side_effects`, lossy casts, `wildcard_imports`, `self_named_module_files`, `missing_docs`, `unreachable_pub`, and `unused_*`. Do not weaken or bypass them to make a change pass; fix the code.
- `clippy.toml` bans assertion macros via `disallowed-macros` and relaxes the panic-family lints only inside tests. `Cargo.toml` allows `disallowed_macros` so tests can assert, and `src/lib.rs` re-denies it for non-test builds.
- `rustfmt.toml` sets `group_imports = "StdExternalCrate"`, an unstable option that stable `cargo fmt` silently ignores. Always format with nightly: `cargo +nightly fmt --all`.
- Do not change these files without explicit user approval.

### Module layout

- Every module has its own file. A directory module is `mod.rs` plus one file per child (`self_named_module_files` is forbidden). Never use `#[path]`, including as a file-size workaround.
- Lead each file with its imports, then `mod name;` declarations, then definitions. Prefer module-scope `use` over repeated long paths. Name sibling modules explicitly (`use self::child::Item`) so an import cannot read as an external crate. No wildcard imports. A `macro_rules!` that a submodule expands stays above the declarations.
- Unit tests live in `tests.rs` inside the module directory they cover: not inline, not beside the module as `x_tests.rs`, not in a `tests/` directory named after a production module. Shared fixtures stay crate-visible in a test-support module. Integration tests in `tests/` use only the public API.
- Keep files cohesive: aim for production files under 1,500 lines and test files under 2,000. If larger, split into cohesive modules; never trim whitespace, docs, or tests to fit.

### Dependencies

- Every dependency must serve implemented behavior; do not add conventional crates speculatively. Prefer the standard library or focused, established crates. Check maintenance, transitive cost, and supply-chain risk before adding one.
- `bitflags` 2.x only for true bit sets; preserve unknown bits when the wire contract requires it.
- `proptest` may be a dev dependency for codec invariants. Exact-byte fixtures, malformed/truncated-input tests, and named regressions remain required.
- Do not add `serde` or logging to shape codec behavior; use explicit wire readers/writers and return errors for callers to handle.

### Tests

- Test observable behavior and invariants at the narrowest useful layer; never private implementation details. Tests must use production codec paths and run without sockets, external services, or local oracle checkouts.
- Use table-driven tests with labeled cases where relevant, especially when multiple inputs exercise the same behavior. Use `proptest` where relevant to check invariants across arbitrary and structured inputs. These complement, never replace, exact-byte fixtures and named regressions. Add a named regression test for every fixed bug.
- Every decoder needs independent exact-byte fixtures plus every truncation point of representative layouts, invalid values, count/length overflow, trailing bytes where forbidden, and unknown-bit/value handling. Exercise both directions and each conditional layout. Boundary cases include zero, maximum, and maximum-plus-one where representable.
- Add arbitrary-input/property tests when introducing a decoder: no panic, correct consumed lengths, valid successful results, and count/length checks before allocation or iteration. Test decompression output limits during expansion where relevant. Use structured inputs as well as arbitrary bytes to reach nested paths. Round trips supplement, never replace, independent fixtures.
- Decoder and compression surfaces require fuzz targets and a reproducible smoke-run command through an approved spec. Until fuzz infrastructure exists, require arbitrary-input tests and record the fuzz gap explicitly; do not claim fuzz assurance. Retain minimized failures as named regression fixtures.
- Stateful codec tests cover successive operations, failure effects, output/size agreement, and documented retry or recovery behavior. Failed operations must not silently corrupt subsequent packets.

### Mechanical enforcement

- `tests/architecture.rs` provides Cargo metadata, parsed TOML and Rust-AST checks for canonical layout, family-relative message-module names, selected visibility/dependency boundaries, production test backdoors and lint guards. Run `cargo test --test architecture` during structural changes; normal tests also include it. Never weaken guards to make a feature pass. Check coverage/residual manual obligations in `docs/bootstrap.md`; guards are not a full resolver, macro-expansion proof, resource-bound proof or wire-evidence review.
- `Makefile` is the sole gate definition; `make check` runs format, Clippy, tests and rustdoc. CI runs that same target on push/pull requests. Workflow configuration is not proof of hosted runs or branch protection. Document implemented checks, local results and unavailable gates distinctly.
- When features exist, test default, no-default, and supported feature combinations separately; `--all-features` alone does not establish feature compatibility.

## Development process

- Every behavior change requires a numbered spec under `specs/`. Implement only the lowest-numbered unimplemented spec, except for explicitly approved out-of-order specs. SPEC-070's bounded provisional slice is delivered; SPEC-071 is approved but unimplemented and covers the full audited protocol-message union for queued Rustshire SPEC-096–117. Each exception remains limited to its own listed scope. Read `specs/README.md` for current numeric order.
- Mandatory source comparison before implementing or changing any login/world codec or framing rule: inspect both wow_messages definitions/codecs/helpers/tests and matching AzerothCore packet readers/writers/helpers per message, direction and conditional layout, including SPEC-001; see `docs/oracles.md`. **Evidence priority is binding: applicable native build-12340 evidence (especially instruction-level disassembly of original client paths) first; matching, exercised AzerothCore packet code second; wow_messages declarations/codecs third.** Native observations control over contradictory sources. If native does not establish a detail, prefer AzerothCore over wow_messages. Do not ask the user to reaffirm this hierarchy. SPEC-070 and SPEC-071 have approved provisional evidence exceptions only for their exact listed rows: inspect reviewed cached native evidence first, then use AzerothCore where native evidence is silent, then wow_messages for remaining gaps; record missing comparisons and do not claim native/two-source review. These exceptions do not relax codec safety, fixtures, lints, or test gates.
- Native evidence is not inferred from symbol names, opcode literals, registrations, or unreviewed cache locators. Record what disassembly directly proves and its limits; static code alone does not prove captures, packet boundaries, or EOF policy. AzerothCore is not infallible: do not copy its gameplay policy, resource caps, custom extensions or handler availability into native wire validity.
- Record exact revisions/functions, comparison findings, contract decisions and independent fixture/regression IDs in the active spec. Review `specs/KNOWN-ORACLE-BUGS.md`. If a source lacks the relevant path, record the gap, supporting evidence and decision; do not claim two-source agreement. Where material layout, direction or native-applicability ambiguity remains after applying this hierarchy, obtain independent native evidence instead of guessing. Unresolved material conflicts or evidence gaps block affected codec implementation and spec completion, except SPEC-070/071's explicitly provisional rows when a complete selected-source layout exists; retain their lower evidence status and promote only after later review. Treat unresolved rows as provisional research states, not final coverage dispositions; continue tracing until each row is an admitted wire message/direction or a reviewed catalog-only/nonblocking disposition. This is a mandatory manual review gate until approved automation exists.
- Reuse `.upstream/native-12340/` before disassembling the native client again. If missing evidence requires new `wow.exe` disassembly or initialized-data extraction, save the new reusable artifacts there, not only under `/tmp` or in tool output. Update the cache README, manifest, reproducible extraction commands/scripts and checksums; link findings and artifact locators from tracked spec/evidence docs so the next agent need not repeat acquisition or extraction. Verify the pinned image identity, keep research artifacts ignored and independent of normal builds/tests, and never treat cached disassembly as reviewed wire proof by itself. Follow `docs/oracles.md#native-artifact-retention`.
- Add focused byte-level tests for observable behavior. Do not test private implementation details.
- While iterating, run focused tests (`cargo test module::`). Before completion run, all green with no new warnings:
  1. `cargo +nightly fmt --all --check`
  2. `cargo clippy --all-targets --all-features -- -D warnings`
  3. `cargo test --all-features` (includes doctests)
  4. `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features`
- Run `make check` for the shared full gate (includes architecture tests). Run the documented fuzz smoke run once available; include supported feature-matrix checks when features exist. A required unavailable tool/check or unresolved evidence gap must be reported, never described as passing.
- Before completion, review invariant protection, resource bounds, failure atomicity/progress, public API/docs, dependency necessity, and independent fixture evidence. Passing lints is necessary, not proof of correctness or compatibility.
- Scope discipline: if the active spec requires substantial unrelated work or missing enforcement infrastructure, report the dependency and obtain approval rather than silently expanding scope or implementing a later spec.
- Never commit, rewrite history, or push without explicit user approval.
