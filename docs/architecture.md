# Protocol architecture

This is the binding architecture for feature implementers, not a list of options.
Feature specs determine reviewed wire behavior; they do not independently choose
crate boundaries, runtime ownership, parser infrastructure, or resource policy.
An architectural deviation requires user approval, an owning numbered spec,
updates to this document, and corresponding guard changes. Do not weaken guards
or add a parallel implementation to bypass a decision.

Delivery status and missing infrastructure belong in [bootstrap.md](bootstrap.md)
and specs. Consumer-specific adoption belongs in [migration.md](migration.md).

## Decisions

| Decision | Contract | Reason |
| --- | --- | --- |
| A01 | One standalone crate, one fixed native build | Avoid coordinated packages and speculative version abstractions |
| A02 | Typed payloads, separate framing and crypto | Independently test fields, headers, and cipher progression |
| A03 | No socket, runtime, session, or application ownership | Reusable across servers, clients, captures, and tools |
| A04 | Owned messages by default; borrowed input and observations | Safe queue/thread ownership without pervasive lifetime APIs |
| A05 | Prepare plaintext before queueing; encrypt in actual send order | Scheduling must not desynchronize header crypto |
| A06 | Shared checked byte helpers introduced with actual codec use | Avoid duplicated cursors and endian utilities |
| A07 | Lossless wire types; gameplay interpretation outside | Native validity is not application eligibility |
| A08 | Sparse raw update fields with named views | Preserve unknown indices and explicitly present zero values |
| A09 | Hand-maintained types/codecs and static directional dispatch | No generators, plugins, or production reference dependency |
| A10 | Compatibility targets bytes and behavior, not oracle APIs | Corrected layouts must not inherit defective representations |

Prioritize wire correctness and explicit invariants, comprehensibility, the
smallest sufficient implementation, idiomatic Rust, and measured performance,
in that order. Do not create empty modules, unused methods, placeholder error
variants, packet DSLs, or speculative extension points to complete a diagram.

## Ownership

`wrath-protocol` owns the complete hand-maintained wire contract for unmodified
WoW 3.3.5a build 12340 and login protocol 8: representations, opcodes, codecs,
framing, protocol packing, and cryptographic/compression boundaries. Both
encoding and decoding are required in every evidenced native direction.
Support is not restricted to packets used by one application.

Callers own sockets, connections, buffering around codec entry points, queues,
backpressure, scheduling, session transitions, account lookup, persistence,
gameplay, and policy. The crypto facade may supply validated credential
normalization and verifier-provisioning primitives; callers decide whether and
when to provision, select accounts, retain verifier material, and apply policy.
Those primitives do not create an account service or move storage/workflow
ownership into this crate. Callers convert protocol values into their own trusted
application/domain types. No dependency on those models belongs here.

Library state is wire/algorithm state: partial frame progress and header-cipher
progress, for example. It is not login/session orchestration. A caller decides
when to activate encryption, which verified key to supply, and what to do after
an error. The library must not infer those decisions from a packet opcode.

## Canonical module boundaries

Introduce these modules only as their approved behavior becomes necessary:

```text
src/
├── lib.rs
├── codec/
│   ├── mod.rs              shared errors and private byte engine
│   ├── error/mod.rs        concrete byte-engine failures
│   ├── reader/mod.rs       crate-private checked byte cursor
│   └── writer/mod.rs       crate-private checked output buffer
├── types/mod.rs            cross-family wire primitives and representations
├── login/
│   ├── mod.rs
│   ├── messages/mod.rs     cohesive message-family children
│   └── framing/mod.rs      message-specific boundaries and directional dispatch
├── world/
│   ├── mod.rs
│   ├── opcode/mod.rs       numeric catalog, canonical names, direction metadata
│   ├── messages/mod.rs     cohesive message-family children
│   ├── movement/mod.rs     shared wire structures and packing, not route policy
│   ├── update/mod.rs       field catalog, sparse masks, named views
│   ├── envelope/mod.rs     compression/compound packet composition
│   └── framing/mod.rs      headers, incremental framing, crypto integration
├── crypto/mod.rs           wow_srp-backed algorithm boundary
└── compression/mod.rs      reviewed bounded primitive implementation
```

The six root families are fixed. Feature owners may add cohesive children in
the owning family; a new root family or package is an architecture change.
Reuse `types::{CLIENT_BUILD, CLIENT_VERSION, LOGIN_PROTOCOL_VERSION}` for fixed
target metadata; do not scatter alternative target constants through features.
Use Rust type naming and document native opcode names/values for traceability.
Do not add redundant `wrath` or `version_8` namespaces for the only supported build.

### Message type names

Name public Rust payload types by their actual wire direction, not merely by the
native opcode mnemonic:

- A complete client-to-server payload uses the `Cmsg` prefix.
- A complete server-to-client payload uses the `Smsg` prefix.
- One payload type intentionally shared by the same-layout client-to-server and
  server-to-client forms uses the `Msg` prefix. This is for a genuinely
  bidirectional codec, not a direction inferred from an opcode named `MSG_*`.
- If directions share an opcode but have different payload layouts, define
  separate `Cmsg` and `Smsg` payload types.

Apply these cases in both login and world protocol families. Preserve the native
packet name, direction(s), and opcode in message documentation. Nested wire
records, shared wire values, field bundles, and other helpers are not complete
messages; name them for their semantic role without `Cmsg`, `Smsg`, or `Msg`
prefixes. There are no protocol-family or legacy-API exceptions.

Dependency direction:

- `codec` depends on standard library and its error helper, not protocol families.
- `types` depends on `codec` and focused wire-type dependencies.
- `crypto` and `compression` depend on `codec`/`types`, not message families.
- Login payloads depend on `login`, `types`, and `codec`. Algorithm operations
  stay in `crypto`; callers supply the validated wire ingredients.
- World payloads depend on `world` shared wire structures, `types`, and `codec`.
  They do not operate sockets, header ciphers, or frame headers. Compressed fields
  delegate to the reviewed `world::envelope` composition layer rather than
  scattering primitive implementations through message modules.
- World framing/envelopes compose payload codecs and focused algorithm boundaries.
  `wow_srp` access belongs only to `crypto`, never message or framing modules.
- Root/owning modules expose narrow facades. Readers, writers, dispatch internals,
  and implementation modules remain private or crate-visible.

Keep independent ownership even where an approved dependency internally formats
and encrypts headers together. Do not copy that dependency's framing arithmetic
into every payload codec.

## Shared codec kernel

All features reuse `codec`. No local byte cursor, endian helpers, or alternative
generic reader/writer abstraction inside a feature. Introduce the module and
needed primitives with their first actual codec use under the active spec, then
reuse them. Do not preimplement later native wire types to avoid numeric
implementation order.

### Byte engine

The private reader owns a borrowed input slice and checked cursor. It has no
socket, session, cipher, or application knowledge. It returns borrowed regions
or numeric values, using checked offsets and slice access. Failed reads do not
advance the cursor. No unchecked indexing, native-layout struct casts, `unsafe`,
or globally assumed string encoding.

The private writer builds output with checked lengths and fallible reservation.
Validate sizes/capacity before appending; a failed append
must not silently leave an undocumented prefix. Return owned bytes only after
successful completion. Any buffer-reuse API must separately document effects
on length, contents, capacity, and retry safety.

Both helpers live in `codec`; they are not public parser-building frameworks.
Only primitives required by implemented codecs are added. Integer/float/GUID
packing rules still require feature evidence and exact-byte fixtures.

### Errors

Introduce shared byte-engine errors in `codec` only for concrete implemented
failures. Feature/framing/algorithm errors belong to their owning modules and
preserve shared errors and dependency failures as typed sources.
Do not flatten failures into strings or invent one placeholder mega-enum.
Public extensible error/dispatch enums are non-exhaustive where future coverage
adds cases; layout selectors have their own explicit native unknown-case rule.

Keep these distinctions: truncation, trailing bytes, inconsistent lengths,
unknown opcode, known-but-unimplemented codec, wrong direction, malformed value,
unsupported layout, decompression output-limit exhaustion, allocation failure,
decompression failure, and cryptographic verification failure. Retain raw offending
values where appropriate. Library-unimplemented and application-unhandled are
different.

### Wire bounds and decompression

Each codec documents evidenced lengths, count widths, conditional fields, and
nested byte boundaries. Check offsets, count × element size, and encoded lengths
with checked arithmetic before allocation or iteration. Variable-sized elements
must fit their enclosing payload; remainder arrays must consume bytes per item.
Validate wire feasibility independently of allocation capacity.

Compression enforces an explicit output limit during expansion, not after
allocating the result. Check declared output length before expansion and actual
length afterward. A caller-selected output limit is distinct from native wire
validity; its exhaustion has a distinct typed error. Envelope specs establish
admitted nesting and inner packet boundaries from native evidence.

Callers own queue/storage accounting, connection quotas, scheduling, and timeouts.
Never copy an oracle server's resource cap into native validity. Add further
limits only for concrete implemented behavior justified in its owning spec.

## Payload and dispatch APIs

Concrete packet types carry validated wire representations. Private fields,
constructors, semantic newtypes, and state-specific variants protect coupled
invariants. Harmless independent scalars need no elaborate builder hierarchy.
Counts and lengths derive from content; callers cannot independently supply
contradictory count/content or flag/tail pairs.

- Decode borrowed byte slices into owned messages by default. Borrow accessors;
  move retained buffers rather than cloning in parsing/serialization hot paths.
- Complete world body decoders consume exactly their supplied body, without
  opcode/header. Complete login packet codecs include their native opcode and
  message-specific fields. Name entry points and length observations explicitly
  (`body`, `packet`, or `frame`); never leave length coverage ambiguous.
- Complete decoding rejects trailing bytes. Prefix/frame decoding reports
  consumed bytes or remainder and separates incomplete input from malformed
  complete input. Incomplete header handling must not decrypt a prefix twice.
- Directional login/world client/server enums use static dispatch. Client means
  client-originated, not locally received. A bidirectional name does not prove
  identical layouts or actual admission in both directions.
- Catalogs may know opcodes whose codecs have not landed. Do not turn those into
  guessed empty messages, opaque typed successes, or application-specific
  unsupported lists. A reviewed catalog-only/nonblocking disposition remains
  opcode metadata, not a typed message or codec coverage; it may leave feature
  codec scope only under the bounded evidence policy in `specs/CONTRACT.md`.
  Raw framing/tooling access is not completed native coverage.
- Do not use dynamic message registries, boxed trait-object pipelines, plugins,
  role-specific coverage features, or a packet schema framework. A small sealed
  direction-specific encoding capability may be added only for a concrete
  generic caller boundary established in its owning spec.
- Borrowed message views, enum boxing, alternate buffer storage, and crate/feature
  splits require measured need and approved changes, not speculative performance.

## Outbound preparation and header crypto

The transport-facing result is a validated prepared plaintext frame with owned
storage and metadata: opcode, header length, exact wire length, and documented
storage-accounting observations. Consumers do not recover opcodes by indexing
serialized headers or duplicating short/extended-header parsing.

Preparation validates representation, performs checked size/capacity work, and
serializes before irreversible cipher advancement. A caller applies its admission
policy and queues the prepared plaintext frame by ownership. One writer seals
headers in actual send order immediately before socket transmission. Do not
pre-encrypt scheduled frames, share/clone stream cipher progress, or maintain
two independent framing/crypto owners on one stream.

Partial socket writes remain caller-owned. Retry the remaining bytes of the
already sealed frame, never re-encrypt its header. Crypto failure/consumption
contracts must state recovery requirements, not imply retry safety after state
advancement. Successive packets and short/extended headers need independent tests.

Ordinary payload size calculations must agree with serialization. Exact compressed
length generally requires compression: prepare once, then expose measured size.
Do not compress twice merely to satisfy a universal size trait, or label an upper
bound as exact. Queue admission may reserve a reviewed
upper bound or supply available credit before preparation; the library does not
own the reservation, queue, or scheduler.

Use published `wow_srp` 0.7 with default features disabled and `srp-default-math`
plus `wrath-header`. Secret/key/cipher wrappers provide redacted `Debug`, never
secret-bearing diagnostics or derived duplication of live cipher state.
Trust `wow_srp`'s implementation unless a concrete correctness/compatibility bug
is established. Report such bugs; do not silently advertise affected behavior as
correct. Do not patch/fork the dependency, hand-write crypto, catch its panics,
or use private/test-only APIs. Our boundary owns protocol adaptation, public-API
preconditions, byte widths/order, safe errors, and normal-return state effects.
Testing or hardening dependency internals is outside scope. Missing deterministic
randomness injection or fallible entropy APIs do not block implementation.
Known dependency panic cases must be documented on affected public methods and
may propagate, including through Result-returning methods. No rollback, retry
safety, or recovery is promised after a dependency panic. Our own codec validation
and forbidden-construct/lint policy remain unchanged.

Additional primitives require an implemented spec and security/dependency review.
Compression must specify
format, boundaries, checksum/trailing rules, admitted nesting, and enforced output
limits before adding a backend. Representation is not authentication verification.

## Wire values and update fields

Successful decoding establishes wire validity, not account existence, identity,
authorization, gameplay eligibility, or valid game content. Preserve unknown
numeric IDs and metadata where their values do not determine an unknown layout.
Separate distinct namespaces even when both use `u32`.

Flags are real bit sets; preserve required unknown bits. Unknown bits that select
an unsizeable extension require a typed unsupported-layout error retaining bits.
Do not treat masks as exclusive discriminants. Strings distinguish raw bytes,
NUL termination, and byte-length prefixes; UTF-8 is field-specific. Do not trim,
uppercase, normalize, or add application account rules. Preserve IEEE-754 bits,
including non-finite values/signed zero where allowed; gameplay coordinate rules
stay outside codecs. IP address value types are metadata, not socket ownership.

Update fields have a lossless sparse index → raw-word core plus named Object,
Unit, Player, Item, Container, and other views. Explicitly present zero remains
present. Unknown structurally representable indices survive. Named helpers encode
field widths, component words, and sentinel representations, never gameplay
stats, default equipment, content lookups, or application object construction.

Native packing/quantization belongs here; route selection, elapsed simulation,
presentation choices, and domain-object interpretation belong to caller adapters.
Create-object spline state and monster movement remain separate native contracts,
sharing only proven wire primitives.

## Evidence, quality, and enforcement

Every codec/framing change requires manual comparison per message, direction,
branch, and helper across native build-12340 disassembly, pinned wowdecomp,
AzerothCore, and wow_messages. Binding priority: native disassembly first,
wowdecomp second, matching exercised AzerothCore third, wow_messages fourth.
Native disassembly must directly establish each codec's existence, direction,
and body layout, and back exact runtime-catalog membership/count. Lower sources
guide research and corroborate, but cannot substitute for required native proof.
When sources differ, record discrepancy and higher-priority selection; do not
call the selected contract unresolved. Rows without native proof belong in
documentation only; omit their codec, message type, opcode constant, and catalog
record from code. Record revisions, exact function ranges and instructions,
findings, decisions, independent fixture IDs, and missing paths.
Symbol names, opcode literals, registrations, and unreviewed cache locators are
not wire proof; static disassembly alone does not prove captures, packet
boundaries, or EOF policy. Missing native layout/direction evidence blocks
implementation. Hand-constructed fixtures do not settle native disputes. Never
adopt server policy/extensions as native wire validity. See
[oracles.md](oracles.md#mandatory-source-hierarchy-and-comparison).

SPEC-070 is a bounded scheduling exception only. SPEC-071 has one
user-approved bounded source-consensus exception for body layouts of `0x018B`,
`0x018D`, `0x018F`, and `0x0192`; pinned wowdecomp and matching AzerothCore
3.3.5 agree despite native opcode-routing discrepancies. This accepts those
layouts only, not native opcode association or full compatibility, and does not
generalize. SPEC-042 separately has explicit user approval to accept the empty
S→C `0x03C6` body emitted by pinned AzerothCore; native disassembly establishes
direction only, not S→C body length, empty-body validity, or EOF behavior. This
exception is limited to that body and does not generalize. Codec availability
and numeric resolver behavior remain direction-specific; successful resolution
requires a public codec for that direction. Runtime exposes no source-maturity
state. Keep source findings and gaps in owning specs and dossiers, not as
availability metadata.

Exact-byte fixtures, sizes, conditions, every representative truncation point,
unknown values/bits, boundary arithmetic, arbitrary input, and successive
stateful operations are required. Round trips and same-bug oracle agreement do
not prove compatibility. Normal tests require no socket/services/reference
checkouts. Fuzz targets/smoke commands accompany decoder/compression work through
approved scope; absent fuzzing must be reported, not claimed.

`AGENTS.md` and Cargo lint policy remain authoritative. Nightly formatting,
all-target Clippy with warnings denied, tests/doctests and warning-free rustdoc
form the completion gate. The root `Makefile` is its sole definition:
`make check`, also used by CI. Checks use the installed compiler.
Supported feature combinations require explicit matrix checks when approved
features exist.
Production behavior has one path; test predicates may gate only external test
modules/support and the root lint-policy exception. No unapproved lint weakening.

Structural guards use Cargo metadata, parsed TOML, and Rust ASTs, not source-line
or documentation matching. Compiler visibility/lints complement them. They are
not a full Rust name resolver, macro-expansion proof, evidence-review system, or
proof of resource bounds. Review re-exported capabilities, aliases/shadowing,
non-expression macro grammars/expansions, wire bounds, and invariant protection
manually. CI definitions do not prove hosted runs or branch protection; maintainers
must require the configured quality job before merging.
