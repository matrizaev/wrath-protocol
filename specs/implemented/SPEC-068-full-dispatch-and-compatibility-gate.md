# SPEC-068: Full directional dispatch and compatibility gate

Status: implemented for the reviewed, admitted inventory; universal native
protocol completeness is not claimed.

**Completion/evidence status:** typed `SMSG_MULTIPLE_PACKETS` (`0x04CD`) dispatch,
recursive envelope composition, and SPEC-013 compositions (`0x01F6`, `0x02FB`,
`0x051E`) are implemented for currently admitted payloads. Typed server dispatch
includes canonical SPEC-064 `SMSG_CHECK_FOR_BOTS` (`0x0015`), with an independent
synthetic fixture. The prepared-body API and one-layer typed mini-child dispatch
are implemented without changing SPEC-013 wire contracts. Six source-evidenced
SPEC-064 diagnostics now route through typed body codecs, including one shared
SPEC-017 item-record parser route. The hand-maintained dispatch manifest has
1,074 world rows matching current preliminary direction inventory, plus all 16
login rows (1,090 total; 474 C→S, 616 S→C). Added owner slices include
SPEC-026, SPEC-031 through SPEC-041, and SPEC-064; fixture dossier records every
row and witness. This reconciles the
current inventory, not universal protocol coverage. The 403-value gtker map gap
is reconciled row-by-row to owner-specific COVERAGE evidence; this does not
prove native runtime membership or universal absence. The bounded catalog review now has zero provisional runtime rows: 65 former
SPEC-064 `CatalogOnly` rows and SPEC-062 `0x0002` have codec-free
`ReviewedCatalogOnly` dispositions, with no body/empty-layout/traffic-absence
claim. Three former `DirectionReviewRequired` markers (`0x038E`, `0x03AE`,
`0x03DF`) now have bounded reverse-direction dispositions. No fuzz
infrastructure or reproducible fuzz smoke run exists. See `docs/bootstrap.md`
and `.codex/spec-068-implementation-plan.md`. Native short-input, suffix, and
EOF behavior remain unproven. Packet captures are not required by this spec.

Prerequisites: [SPEC-067](SPEC-067-umsg-and-catalog-boundaries.md). Numeric implementation order still applies.

## Goal

Complete typed world dispatch and login/world compatibility integration for the reviewed build-12340 inventory, with every admitted direction and evidence obligation resolved. This closes the implementation scope, not a universal protocol-coverage claim.

## Scope

This is a shared wire/crypto/catalog/integration feature. Packet ownership
remains with message features in [COVERAGE.md](../COVERAGE.md), except this spec
explicitly owns `SMSG_MULTIPLE_PACKETS` (`0x04CD`) because its unlength-delimited
children require full static typed server-message dispatch.

### Explicit packet-slot ownership

| Opcode | Message | Direction | Evidence |
| --- | --- | --- | --- |
| `0x04CD` | `SMSG_MULTIPLE_PACKETS` (`SMSG_MULTIPLE_PACKETS_2` in client profile) | S→C | build-12340 native client handler; no gtker codec or AzerothCore writer |

SPEC-068 owns dispatch integration, not message-body ownership, for all other
admitted rows. This includes `0x0015`, whose `SmsgCheckForBots` body codec is
owned by SPEC-064 and must be reached through typed S→C dispatch; do not move
that codec into SPEC-068 or treat it as catalog-only.

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](../CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Expose complete client/server world message dispatch, with codecs for every admitted opcode/direction and layouts shared only where independently demonstrated identical. Known enum/catalog entries cannot fall through to an opaque supported packet.
- Decode and encode `SMSG_MULTIPLE_PACKETS` as a concatenation of ordinary server messages: each child starts with little-endian `u16` opcode, has no generic child length/count, and ends where that typed opcode codec ends. Unknown or known-but-unimplemented children cannot be skipped because no generic length exists; return a typed error at child opcode.
- A nested `SMSG_MULTIPLE_PACKETS` consumes all remaining child-stream bytes, so it is terminal within its containing packet sequence; its descendants form nested child sequences. Support this native recursion without an arbitrary depth cap. Use explicit heap-backed traversal/state rather than call-stack recursion; ensure representation teardown is also stack-safe. Do not use opaque child forwarding.
- Reconcile every COVERAGE.md row and every nested/specialized structure, update field, flag/discriminant, compressed inner form and Warden subcommand with its owning implemented spec and fixture IDs, or a reviewed catalog-only/nonblocking disposition. Dispositioned rows stay visible but require no codec/fixture.
- Resolve all catalog-only and direction-conflict states to evidenced typed support or a bounded, reviewed catalog-only/nonblocking disposition under CONTRACT.md. Confirm the 403-slot gtker gap was investigated row-by-row, not excluded as a batch.
- Confirm login framing, plaintext/encrypted world framing, SRP/header crypto and reviewed compression operate in both roles with exact byte/length/direction compatibility. No sockets or application dependency is needed.
- If reviewed native evidence or optional corroborating evidence reveals an additional build-12340 opcode/message missing from both references, extend the hand-maintained inventory and write its numbered spec before claiming completion. The present catalog is an audit baseline, not proof of universal completeness.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](../CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Check one-to-one feature ownership and complete per-direction fixture matrix for every admitted login/world message; no unresolved or opaque-only support row may remain. The `0x0015` dispatch arm must use the SPEC-064 codec and `S064-0015-SC-RAW-16` independent fixture. Its exact-16-byte complete-body policy is local API policy; do not claim native short-input, suffix, or EOF behavior. Reviewed catalog-only/nonblocking rows remain listed and are excluded from codec coverage counts.
- Packet captures are not an acceptance criterion. Establish codec and framing behavior through the reviewed native evidence, independent exact-byte fixtures, and public codec/framing tests required by CONTRACT.md. Do not claim capture-derived behavior that evidence does not establish.
- Add independent exact-byte fixtures for empty, single-child, multi-child and nested `SMSG_MULTIPLE_PACKETS` bodies; verify terminal-child nesting, exact consumed boundaries, unknown-opcode and known-but-unimplemented errors, truncation, and stack-safe deep nesting within native frame bounds.
- Malformed-input/property regression suite covers all selectors, masks, counts, decompression output limits, encrypted extended headers and concatenated frames. Normal tests need no ignored checkouts.
- Run all project quality gates and retain reproducible audit counts, exclusions, and fixture provenance before declaring implementation complete for the reviewed inventory; do not claim universal build-12340 support.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.

Packet captures are not required for implementation or final closure. The evidence
basis is the reviewed build-12340 native traces, pinned-source comparison, and
independent literal fixtures/tests required by CONTRACT.md. Optional captures may
corroborate that evidence, but their absence is not an evidence gap or blocker.
Do not claim capture-derived interoperability, framing, or EOF behavior unless
separately established.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](../COVERAGE.md); registration status is not a wire-validity rule.

Native evidence for the explicitly owned `0x04CD` row:

- Client: `/tmp/wrath-protocol-research/native-fetch/archive-wow-0.exe`, SHA-256 `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`, identified as build 12340; Binana profile `3.3.5a-windows-386`.
- Binana `include/net/message.h` names opcode `0x04CD` `SMSG_MULTIPLE_PACKETS_2`. `CGUnit_C__Initialize` at `0x742220` registers it with handler `0x714AD0` (`0x742A32–0x742A3C`). Handler repeatedly processes a child datastore until input end (`0x714AE8–0x714AEE`) and calls `NetClient__ProcessMessage` per child (`0x714AF4–0x714AFB`). `NetClient__ProcessMessage` reads a `u16` opcode at `0x631FFD` and selects registered handler at `0x632001–0x632009`. This establishes S→C direction and no child length/count. Dispatch can re-enter `0x04CD`; no explicit depth guard found. Because nested handler receives and consumes remaining child-stream bytes, nested `0x04CD` owns that suffix.
- Mandatory source-gap decision: pinned gtker revision `c649e09477528a36472f8c05baff60c0fc7db4d6` has no `SMSG_MULTIPLE_PACKETS` declaration or codec. Pinned AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32` marks `0x04CD` `STATUS_NEVER` and has no body writer. Neither establishes layout; direct native-client disassembly overrides this gap. Supplementary WowPacketParser `MiscellaneousHandler.cs:126–141` independently describes the pre-Cataclysm repeated-opcode path, but is not the primary contract source.

Additional reference locations (comparison aids, not exhaustive evidence):

- `wow_world_messages/src/world/wrath/opcodes.rs`
- `wow_login_messages/src/logon/version_8/opcodes.rs`
- `src/server/game/Server/Protocol/Opcodes.h`
- `src/server/game/Server/Protocol/Opcodes.cpp`

Implementation review compared matching source declarations, codecs, helper
paths, tests, and AzerothCore readers/writers; admitted layouts have independent
expected bytes and no unresolved blocker remains in this scope. Round trips and
opaque forwarding are not coverage evidence.

Closure record: `make check` and `cargo test --no-default-features` pass;
Cargo.toml defines no package features, and no fuzz infrastructure or smoke
command exists. Fuzz assurance is not claimed; the documented gap satisfies the
plan's bounded completion gate. Packet captures are optional. Native short-input,
suffix, and EOF behavior remain unproven. The current inventory is reconciled,
not proof of universal native completeness. This completed spec is archived in
`specs/implemented/`.
