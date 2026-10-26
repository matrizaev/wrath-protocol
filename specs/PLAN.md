# Complete protocol feature plan

Target: unmodified WoW 3.3.5a, client build 12340, login protocol 8, both roles, and every admitted message direction. This plan states protocol-wide ownership and acceptance rules; numbered specs define feature scope, wire contracts, and evidence.

## Ownership and order

- Each numbered spec owns its stated feature scope. `COVERAGE.md` is authoritative for ownership and disposition of every observed opcode/message-direction row.
- Work proceeds by ascending spec number. The next in-order item is derived from the first numbered spec outside `implemented/`; do not duplicate a rolling active/next number here or elsewhere.
- Approved out-of-order slices are limited to SPEC-069–071 and documented in their owning specs. They do not transfer canonical message ownership or reorder the remaining numbered queue.
- `specs/implemented/` records archived specs. Lifecycle state is defined in [README.md](README.md); this plan is not a second status ledger.

## Target and evidence limits

The target is complete native build-12340 login/world protocol support, not only packets used by a particular application. The reference catalog is an audit baseline, not proof that every slot is a native packet. Catalog-only rows, unresolved native membership, and evidence gaps remain explicit; none may be hidden by opaque forwarding or guessed layouts.

Mandatory source comparison applies to every codec/framing implementation or change, including shared primitives when they encode protocol behavior. Follow [CONTRACT.md](CONTRACT.md) and [docs/oracles.md](../docs/oracles.md#mandatory-source-hierarchy-and-comparison): native disassembly first, then pinned wowdecomp, matching AzerothCore, and wow_messages. Native evidence must establish direction and body layout for admitted codecs, subject only to the general active-handler empty-body rule and narrowly approved exceptions. Record revisions, locators, trace limits, disagreements, contract decisions, and independent fixture IDs in the owner spec or evidence dossier.

Missing native direction/layout evidence blocks only affected codecs and full-coverage claims. Defer no-lead gaps and continue independently evidenced work. Do not promote server gameplay policy, arbitrary caps, or source-only declarations into native wire validity. The complete compatibility gate is SPEC-068.

## Coverage acceptance

- Own each native-established world message/direction and all 16 protocol-8 login message/direction pairs exactly once. Shared framing, crypto, compression, catalog, types, and final dispatch do not duplicate payload ownership. SPEC-068 uniquely owns `0x04CD` because its child boundaries require full typed server dispatch.
- Keep the legacy observed catalog inventory visible without treating its size as the native runtime count. Source-only rows remain documentation, not runtime metadata.
- Resolve every inventory row as an admitted message/direction with typed codecs for each evidenced direction/conditional branch, or as a reviewed catalog-only/nonblocking disposition. Catalog-only is not codec support and does not establish absence or an empty body.
- Before implementation, freeze reviewed field contracts and independent exact-byte cases. Decoder requirements include truncation/error boundaries, lengths/counts, unknown values/bits, and resource bounds as applicable. Round trips and oracle output do not replace independent fixtures.
- New native messages outside the current inventory require an inventory update and an owning numbered spec before full coverage can be claimed.
- No optional family, opaque-only fallback, guessed empty packet, or blanket exclusion of obsolete/debug/GM/voice/dance/Warden traffic may satisfy full native coverage. Reviewed non-native/internal slots remain visible.

Read [COVERAGE.md](COVERAGE.md), [WIRE-TYPES.md](WIRE-TYPES.md), and [KNOWN-ORACLE-BUGS.md](KNOWN-ORACLE-BUGS.md) alongside the owning specs. [docs/architecture.md](../docs/architecture.md) and [docs/bootstrap.md](../docs/bootstrap.md) define binding architecture and shared foundations. Maintain these Markdown contracts directly; do not add a source generator or production dependency for roadmap maintenance.
