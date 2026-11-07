# Consumer migration: Rustshire

This document covers Rustshire-specific adoption. Library architecture is in
[architecture.md](architecture.md); shared wire validity and codec acceptance are
in [CONTRACT.md](../specs/CONTRACT.md). No Rustshire changes are made by
documenting this plan.

## Decision

Keep migration adapters and application facades in Rustshire, not in
`wrath-protocol`. Compatibility targets native bytes and application projections,
not exact generated gtker APIs or defective layouts.

Do not add a production wrapper/dependency on `wow_messages`, a full API clone,
application conversions in this library, or a networking/session framework.
A small consumer-local import facade can reduce churn where representations
are genuinely equivalent; incompatible wire corrections require explicit changes.

## Existing boundary to preserve

Assessment locations are relative to `/home/matrizaev/rustshire/`:

| Location | Migration responsibility |
| --- | --- |
| `crates/rustshire/src/test_support/login.rs` | Replace legacy client-side fixture codecs; preserve consumer SRP/session integration tests |
| `crates/rustshire/src/protocol/login/mod.rs` | Replace login codecs; retain account/authentication/session orchestration |
| `crates/rustshire/src/protocol/world/auth/mod.rs` | Replace auth packets/header setup; retain application calls and phase decisions |
| `crates/rustshire/src/protocol/world/transport/mod.rs` | Consume new frame metadata and prepared frames; retain sockets, workers, queue credits and scheduling |
| `crates/rustshire/src/protocol/world/messages/mod.rs` | Map new typed incoming packets into existing local `WorldClientMessage` intents |
| `crates/rustshire/src/protocol/world/messages/player/mod.rs` | Project application facts into new named update-field views |
| `crates/rustshire/src/protocol/world/messages/ground_movement/mod.rs` | Retain route/presentation decisions; use reviewed library wire packing/types |
| `crates/rustshire/src/protocol/world/guid/mod.rs` | Keep application identity ↔ wire GUID conversion at the adapter |

Packet builders, update-field APIs, movement shapes, and error translation are
larger migration concerns than socket ownership. Preserve the existing thin
wire-to-intent/application boundary rather than leaking packets into handlers.

`wow_world_base` appears outside Rustshire's protocol layer as domain vocabulary.
Replacing packet codecs is separate from eliminating that dependency. Keep it
where justified and convert at adapters; do not replace domain fields with
`wrath_protocol` types as a migration shortcut. Direct `wow_srp` use for caller
account/authentication concerns also need not be removed merely to replace codecs.

## Incremental adoption

1. Select only codecs whose availability and evidence are recorded in
   [COVERAGE.md](../specs/COVERAGE.md); consumer readiness is distinct from full
   library coverage.
2. Migrate the used login boundary, preserving version/proof/error responses,
   realm results, and session sequencing. Keep caller SRP orchestration.
3. Integrate world framing and crypto using the ownership boundaries in
   [architecture.md](architecture.md).
4. Replace incoming message adapters family by family and outgoing projections
   against packet/update APIs. Keep application behavior in Rustshire and fix
   wire defects in this library rather than in consumer packet hacks.
5. Remove legacy packet dependencies only after all used packets, conditional
   branches, projections, and negative paths have migrated.

Prefer coarse login/world cutovers where practical. If a temporary mixed body-codec
bridge is necessary, own it in Rustshire and select the implementation explicitly
by opcode before body decoding. Do not decrypt/consume headers twice or fall back
to an old decoder after a new decoder reports malformed input. Legacy paths retain
their existing limitations and do not count as new library coverage. No full dual-provider framework belongs in the library.

## Rustshire transport responsibilities

Keep queues, admission credits, storage accounting, and scheduling in Rustshire.
Consume prepared-frame metadata and follow the frame/cipher ownership in
[architecture.md](architecture.md). For compression, reserve against a suitable
bound, prepare once, and then use measured size; enforce caller-selected output
limits during expansion as required by [CONTRACT.md](../specs/CONTRACT.md).

Required migration regressions include:

- Fragmented and concatenated frames, EOF truncation, invalid opcodes and sizes.
- Short/extended server headers and successive cipher progression.
- FIFO/backpressure, bounded pending storage, reservations, and release on failure.
- Ping prioritization without cipher reordering.
- Logout/ack barriers, phase gating, and terminal output fences.
- Compressed-input expansion and retained-storage bounds.
- Known movement, reputation namespace/width, and create-object timing corrections.

The current transport tests explicitly work around an upstream large-server-header
decoder defect. Use independent expected bytes for replacement tests, not old API
agreement as the acceptance criterion.

## Consumer governance changes

Before migration, update Rustshire's own protocol guidance to delegate wire
ownership and codec tests to `wrath-protocol`, while keeping application
projections and session tests in Rustshire. Its dependency rules should prevent
`wrath_protocol` from leaking into domain, application, or infrastructure layers,
while allowing inward adapter dependencies. Update Rustshire's provenance records
and verify these consumer-owned boundaries in that repository.
