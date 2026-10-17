# Consumer migration: Rustshire

This is an adoption plan, not library ownership or permission to implement
out of numbered feature order. The binding library architecture is
[architecture.md](architecture.md). No Rustshire changes are made by documenting
this plan.

## Decision

Use the same standalone typed core for general consumers and Rustshire.
Keep migration adapters/facades in Rustshire, not in `wrath-protocol`.
Compatibility targets native bytes, intended session behavior, and application
projections—not exact generated gtker types, methods, or defective layouts.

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

1. Define consumer readiness separately from library completeness. Reuse
   implemented/reviewed slices; SPEC-070 is the narrowly approved exception for
   provisional Rustshire-used codecs. Its use does not reorder any other feature
   work or reduce full-protocol coverage.
2. Migrate the complete used login boundary first, preserving version/proof/error
   responses, realm results, and session sequencing. Keep caller SRP orchestration.
3. Integrate world framing/crypto once ready. Use one framing/cipher owner per
   stream; preserve explicit plaintext → encrypted activation and cipher halves.
4. Replace incoming message adapters family by family and outgoing projections
   against new packet/update APIs. Test semantic outcomes and wire bytes at their
   respective owners; fix wire defects in this library, not consumer packet hacks.
5. Remove legacy packet dependencies only after all used packets, conditional
   branches, projections, and negative paths have migrated. Unused native-message
   library coverage still follows the full roadmap and final compatibility gate.

Prefer coarse login/world cutovers where practical. If a temporary mixed body-codec
bridge is necessary, own it in Rustshire and select the implementation explicitly
by opcode before body decoding. Do not decrypt/consume headers twice or fall back
to an old decoder after a new decoder reports malformed input. Legacy paths retain
their existing limitations and do not count as new library coverage. No full dual-provider framework belongs in the library.

## Transport contract

Preserve Rustshire's existing plaintext queue and single actual-send-order writer.
Use prepared-frame opcode/header/wire/storage metadata instead of reparsing bytes
or relying on ambiguous `server_size()` arithmetic.

Rustshire admission credit must cover preparation/storage before allocation.
Ordinary packets can preflight exact sizes. Compression needs a reviewed upper
bound for admission, single preparation, then exact size; do not compress twice.
Decoding enforces an explicit decompression output limit during expansion, not
after receiving a decoded value. Retained queue/storage accounting stays in
Rustshire.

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

Before code migration, update Rustshire's own protocol instructions and architecture
guards. They currently mandate gtker codecs and direct wire fixes to its owned
reference fork. New policy must delegate wire ownership/testing to `wrath-protocol`
and keep application projections/session tests in Rustshire.

Add `wrath_protocol` to forbidden wire dependencies for domain, application, and
infrastructure modules in `crates/rustshire/tests/architecture.rs`. Preserve
inward adapter dependencies. Update dependency/source provenance documents and
run Rustshire's spec-driven completion gate. Those are consumer changes requiring
consumer specs; this bootstrap neither implements nor claims them.
