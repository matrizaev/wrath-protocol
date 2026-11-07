# Protocol architecture

This is the binding architecture for crate boundaries, ownership, and enduring implementation decisions. Feature contracts define message-specific wire behavior. The [shared contract](../specs/CONTRACT.md) defines cross-feature wire validity and acceptance; [oracles](oracles.md) defines evidence review. Shared-foundation status belongs in [bootstrap.md](bootstrap.md); per-message status belongs in [COVERAGE.md](../specs/COVERAGE.md).

## Decisions

| Decision | Contract | Reason |
| --- | --- | --- |
| A01 | One standalone crate for one native client build | Avoid coordinated packages and speculative version abstractions |
| A02 | Typed payloads, framing, and crypto are separate layers | Let fields, headers, and cipher progression be tested independently |
| A03 | No socket, runtime, session, or application ownership | Keep the library reusable across servers, clients, captures, and tools |
| A04 | Owned messages by default; borrow inputs and observations | Avoid pervasive lifetimes while preserving efficient observation |
| A05 | Prepare plaintext before queueing; encrypt in actual send order | Scheduling must not desynchronize header crypto |
| A06 | Shared checked byte helpers introduced with actual codec use | Avoid duplicated cursors and endian utilities |
| A07 | Lossless wire types; gameplay interpretation outside | Native validity is not application eligibility |
| A08 | Sparse raw update fields with named views | Preserve unknown indices and explicitly present zero values |
| A09 | Hand-maintained types/codecs and static directional dispatch | Avoid generators, plugins, and production reference dependencies |
| A10 | Compatibility targets bytes and behavior, not oracle APIs | Corrected layouts must not inherit defective representations |

Prioritize wire correctness and explicit invariants, comprehensibility, the smallest sufficient implementation, idiomatic Rust, and measured performance. Do not create empty modules, unused methods, placeholder error variants, packet DSLs, or speculative extension points.

## Ownership

`wrath-protocol` owns hand-maintained wire representations, opcodes, codecs, framing, and protocol crypto/compression boundaries for the supported build. Callers own sockets, connections, buffering around codec entry points, queues, backpressure, scheduling, session transitions, account lookup, persistence, gameplay, and policy. Callers convert protocol values into their application/domain types.

Library state is wire/algorithm state, such as partial frame progress and header-cipher progress. It is not login/session orchestration. Callers decide when to activate encryption, which verified key to supply, and what to do after an error; the library does not infer those decisions from an opcode.

## Canonical module boundaries

Introduce modules only as their approved behavior becomes necessary:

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
├── crypto/mod.rs           algorithm boundary
└── compression/mod.rs      reviewed bounded primitive implementation
```

The six root families are fixed. Add cohesive children only within their owning family; a new root family or package is an architecture change. Reuse `types::{CLIENT_BUILD, CLIENT_VERSION, LOGIN_PROTOCOL_VERSION}` for target metadata. Use Rust type naming and document native opcode names/values for traceability.

### Message type names

Name complete payload types by actual wire direction:

- C→S payloads use `Cmsg`.
- S→C payloads use `Smsg`.
- `Msg` is reserved for one payload type intentionally shared by same-layout C→S and S→C forms.
- Shared opcodes with different layouts use separate `Cmsg` and `Smsg` types.

Apply these rules to login and world messages. Nested records and helpers use semantic names without message prefixes. Message documentation records native name, direction, and opcode. See [source guidance](../src/AGENTS.md) for family-local naming details.

### Dependency direction

- `codec` depends on the standard library and its error helper, not protocol families.
- `types` depends on `codec` and focused wire-type dependencies.
- `crypto` and `compression` depend on `codec`/`types`, not message families.
- Login payloads depend on `login`, `types`, and `codec`. Algorithm operations stay in `crypto`.
- World payloads depend on world shared structures, `types`, and `codec`; they do not operate sockets, header ciphers, or frame headers. Compressed fields delegate to `world::envelope`.
- World framing/envelopes compose payload codecs and algorithm boundaries. Access to `wow_srp` belongs only to `crypto`.
- Root/owning modules expose narrow facades. Readers, writers, dispatch internals, and implementation modules remain private or crate-visible.
- Additional crypto/compression dependencies require a concrete implemented need and security review.

## Shared codec kernel

All features reuse `codec`; feature-local cursors, endian utilities, and alternative generic readers/writers are not allowed. Add private primitives with their first actual codec use, then reuse them. Do not preimplement future wire types.

Shared byte-engine errors live in `codec` and describe concrete common operations. Feature, framing, and algorithm errors live with their owners and preserve relevant typed sources. Use `thiserror` 2 for concrete typed errors; wire-level distinctions and failure effects are specified in the [shared contract](../specs/CONTRACT.md).

## Payload, framing, and dispatch boundaries

Payload message modules own typed fields and payload codecs; framing modules own packet/frame boundaries and directional dispatch. Complete login packet APIs include their native opcode and message-specific fields. World body APIs exclude opcode/header. Entry-point names make the covered boundary explicit.

Directional login/world enums use static dispatch. “Client” means client-originated, not locally received. A bidirectional opcode does not establish matching layouts or admission in both directions. Catalog metadata may exist without a corresponding codec; codec availability and row disposition follow [COVERAGE.md](../specs/COVERAGE.md) and [CONTRACT.md](../specs/CONTRACT.md).

Do not add dynamic message registries, boxed trait-object pipelines, plugins, role-specific coverage features, or packet schema frameworks. Borrowed message views, enum boxing, alternate storage, and crate/feature splits require measured need and approved architectural change.

## Outbound preparation and header crypto

The transport-facing result is an owned prepared plaintext frame with opcode, header length, exact wire length, and documented storage observations. Consumers do not recover opcode/length by indexing serialized headers or duplicating header parsing.

One caller-owned writer seals headers in actual send order immediately before transmission. Do not pre-encrypt scheduled frames, clone live cipher progress, or create a second framing/crypto owner for one stream. Partial socket writes remain caller-owned; retry remaining bytes of an already sealed frame, never re-encrypt its header. The [shared contract](../specs/CONTRACT.md) defines failure and recovery requirements.

Ordinary payload size calculations agree with serialization. Exact compressed length generally requires compression: prepare once, then expose measured size. Queue admission, reservation, and scheduling remain caller-owned.

Secret, key, and cipher wrappers redact `Debug` output and do not expose cloning or duplication of live cipher state.

## Sparse update fields

Update fields use a lossless sparse index → raw-word core plus named Object, Unit, Player, Item, Container, and other views. Explicitly present zero remains present; unknown structurally representable indices survive. Named helpers describe field widths, component words, and sentinel representations, not gameplay stats, defaults, content lookups, or application object construction.

Native packing and quantization belong in this protocol layer; route selection, elapsed simulation, presentation, and domain-object interpretation belong in caller adapters. Create-object spline state and monster movement remain separate wire contracts, sharing only proven primitives.

## External evidence and dependency policy

Source hierarchy, pinned references, native-artifact retention, and the approved `wow_srp` API boundary are documented in [oracles.md](oracles.md). Shared validity, resource bounds, and test acceptance are in the [shared contract](../specs/CONTRACT.md). Do not restate feature status or evidence gaps here.
