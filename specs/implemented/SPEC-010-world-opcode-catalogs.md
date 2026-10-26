# SPEC-010: World opcode catalogs and direction metadata

Status: implemented as a legacy source-derived inventory; native-catalog
audit remains required. The current implementation does not meet the
native-membership/count rule. The
1,310-row snapshot came from reference catalogs and is not a native disassembly
count. Rows lacking native evidence may remain in research documentation only;
they must not appear in runtime code.

Prerequisites: [SPEC-009](SPEC-009-wire-primitives-and-bounds.md).

## Goal

Own the exact build-12340 runtime catalog established from native disassembly.
AzerothCore and wow_messages are candidate-discovery aids only. The final count
and every row's existence, direction, and body layout require direct native
trace evidence.

## Scope

This is a shared protocol catalog feature; packet ownership remains with the
message features in [COVERAGE.md](../COVERAGE.md).

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](../CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- The legacy review fixture contains 1,310 reference-catalog slots from
  `0x0001` through `0x051E`; this is not the native catalog count. The current
  runtime table must be replaced by the sparse set established through native
  disassembly. Unproven candidates stay in specs/dossiers only, not runtime rows.
- CMSG/SMSG catalog class is direction metadata, not native admission. MSG and
  UMSG candidates retain unresolved claims until message-specific review. For a
  one-sided MSG candidate, the unclaimed direction remains `Unresolved`, not
  `NotIndicated`/`WrongDirection`. Disputed claims remain distinct from both.
- Runtime catalog records expose exactly one canonical name. Do not retain
  alternate spellings from gtker/wow_messages or native internal labels as
  opcode aliases. Record source-name discrepancies only in evidence documents;
  they do not drive runtime naming, membership, direction, or codec decisions.
- Client header opcodes remain raw `u32`; server header opcodes remain raw
  `u16`. Unknown client values above `0xFFFF` are not narrowed.
- Runtime metadata contains only opcode records in the build-12340 catalog.
  `NULL_OPCODE` (`0x0000`), `NUM_MSG_TYPES` (`0x0521`), and the AzerothCore
  `TC9_*` extension values (`0x051F`/`0x0520`) are source references, not runtime
  records or public opcode constants. Lookups return `None` / `UnknownOpcode`
  for these values; the handler-array bound does not define client opcode width.
- `CodecStatus` has only `Implemented` and `Unimplemented`. Directional
  resolution distinguishes unknown, known-unimplemented, unresolved, disputed,
  and wrong-direction states. It does not implement full payload dispatch;
  SPEC-068 owns that integration.

## Protocol boundary

Use strong protocol-specific values and typed errors. Catalog metadata establishes
neither payload validity nor identity, authorization, game-content validity, or
eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

`tests/spec_010.rs` currently checks the legacy reference-catalog snapshot; this
is not acceptance evidence for the native catalog. Completion requires an
independent disassembly-backed fixture enumerating every admitted runtime row,
with exact direction/layout trace locators. Research-only candidates remain in
documentation, never in runtime code.

- `complete_catalog_matches_independent_metadata_fixture` checks all 1,310
  values and canonical names, uniqueness, codec availability counts, and the
  fixture's research-only findings. The public catalog exposes no alternate-name
  metadata.
- `client_and_server_opcodes_keep_distinct_wire_widths` checks full-width
  unknown client values including `0x0001_0000` and `u32::MAX`, plus unknown
  server `u16::MAX`, without narrowing.
- `asymmetric_direction_lookups_preserve_known_unimplemented_and_wrong_direction`
  checks client/server asymmetry and raw-width preservation.
- `unresolved_message_directions_remain_distinct` freezes unresolved
  `0x00C4` and unresolved MSG claims; SPEC-055 resolves calendar `0x0447`.
- `native_teleport_server_direction_preserves_client_candidate` records native
  S→C evidence for `0x00C5` without ruling out gtker's C→S candidate.
- `one_sided_msg_candidates_keep_opposite_direction_unresolved` checks all 15
  one-sided candidates: neither side resolves as wrong-direction without review.
- `source_only_values_are_unknown_to_runtime_catalog` checks that NULL,
  NUM_MSG_TYPES, and both TC9 values have no metadata and resolve as unknown in
  either direction.
- `catalog_boundary_and_fixture_evidence_are_explicit` checks first/last
  slots, retained research findings, and bidirectional MSG direction claims.

These legacy metadata tests do not establish native catalog membership or
count. SPEC-010 remains incomplete until the exact runtime catalog is rebuilt
from reviewed disassembly evidence and unsupported reference-only rows are absent
from code.

## Evidence and completion

Pinned gtker fork revision:
`c649e09477528a36472f8c05baff60c0fc7db4d6`. Pinned AzerothCore revision:
`015976f5298ad374c4e6f8a8d22665946cb4ec32`.

Catalog comparison reviewed:

- gtker `wow_world_messages/src/helper/wrath/opcode_to_name.rs::opcode_to_name`
  and `wow_world_messages/src/world/wrath/opcodes.rs::ClientOpcodeMessage` /
  `ServerOpcodeMessage` declarations, `read_body`, and unencrypted writer
  dispatch;
- AzerothCore `src/server/game/Server/Protocol/Opcodes.h::Opcodes` and
  `OpcodeMisc`, plus `src/server/game/Server/Protocol/Opcodes.cpp` client/server
  handler tables and `OpcodeTable::ValidateAndSetClientOpcode` /
  `ValidateAndSetServerOpcode` bounds.

At the pinned revisions, AzerothCore names every slot `0x0001..=0x051E`;
all 1,310 values and canonical names match the coverage snapshot. gtker maps
907 slots: 903 names match exactly; four source spellings differ. The native
internal `SMSG_QUERY_NPC_TEXT_RESPONSE` name for `0x0180` is another source-name
difference. These names remain evidence only and are not runtime aliases. The
other 403 slots remain catalog-only, not excluded. Source-only boundary
values are omitted from runtime metadata: wowdecomp's
`WoW/Source/Net/Types.h:1319` names `0x051F` `NUM_MSG_TYPES`, while pinned
AzerothCore names `0x051F`/`0x0520` as TC9 redirection extensions and sets its
handler bound to `0x0521`; `NULL_OPCODE` is a separate AzerothCore sentinel.
These reference-specific labels do not define build-12340 runtime opcodes or
client header width.

Named direction evidence does not mark payload codecs implemented:

- `MSG_MOVE_TELEPORT` `0x00C5`: native build-12340 client registers an inbound
  callback that reads packed GUID then `MovementInfo`; AzerothCore's
  `Unit::SendTeleportPacket` writes and sends the same order. This establishes
  S→C, but does not disprove a C→S use too; gtker's `cmsg` claim remains an
  unreviewed candidate. Full body branches remain subject to SPEC-018 review.
  See [ORACLE-022](../KNOWN-ORACLE-BUGS.md).
- `CMSG_CALENDAR_GET_NUM_PENDING` `0x0447`: gtker declares `msg` and generated
  Wrath dispatch exposes both roles; AzerothCore receives the request in
  `HandleCalendarGetNumPending` and sends distinct
  `SMSG_CALENDAR_SEND_NUM_PENDING`. The native sender is reviewed in
  [SPEC-055](SPEC-055-archived.md): it emits the empty C→S request; no S→C
  direction is admitted. Generic `msg` traits do not establish reverse traffic.

No native capture is claimed. Native disassembly confirms S→C use of `0x00C5`
but leaves possible C→S use. Calendar `0x0447` direction/body are resolved by
[SPEC-055](SPEC-055-archived.md). Per-message payload review remains owned by
message specs; this catalog records codec availability only.

A later SPEC-057 review follow-up synchronized codec status for its 15
codec-bearing catalog slots, changed `0x0329` from unreviewed to reviewed
C→S/S→C direction claims, and added resolver coverage for all 22 owned
message directions. The metadata fixture now records 949 implemented and 361
unimplemented codec slots. This does not reconcile the legacy 1,310-candidate
table with the native runtime-catalog count, nor close SPEC-010's broader
native-membership audit.

Local verification: `cargo test --test spec_010`,
`cargo test --test architecture --test target`,
`cargo clippy --all-targets --all-features -- -D warnings`, and `make check`.
See [bootstrap](../../docs/bootstrap.md) for complete gate results and remaining
manual-evidence limitations.
