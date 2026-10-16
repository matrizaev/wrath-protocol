# SPEC-023: Taxi and mount messages

Status: implemented and archived.

**Completion status:** 16 admitted directional bodies have codecs and independent
fixtures. Five historical command rows are reviewed catalog-only/nonblocking.
Final wire contracts, source comparisons, native endpoints, and fixture IDs are
recorded in [the reviewed contract dossier](../../tests/fixtures/spec_023/contracts.md)
and [native review](../../tests/fixtures/spec_023/native-review.md).

Prerequisite: [SPEC-022](../implemented/SPEC-022-world-transfer-and-teleports.md) is complete.

## Goal

Cover taxi queries, node masks, activation paths, benchmark controls and mount/dismount notifications.

## Scope

Own the following 21 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x016E` | `SMSG_MOUNTRESULT` | S→C | gt-layout |
| `0x016F` | `SMSG_DISMOUNTRESULT` | S→C | native-admitted; Wrath source layout absent |
| `0x0171` | `CMSG_MOUNTSPECIAL_ANIM` | C→S | gt-layout |
| `0x0172` | `SMSG_MOUNTSPECIAL_ANIM` | S→C | gt-layout |
| `0x01A6` | `CMSG_TAXICLEARALLNODES` | C→S | reviewed catalog-only/nonblocking |
| `0x01A7` | `CMSG_TAXIENABLEALLNODES` | C→S | reviewed catalog-only/nonblocking |
| `0x01A8` | `CMSG_TAXISHOWNODES` | C→S | reviewed catalog-only/nonblocking |
| `0x01A9` | `SMSG_SHOWTAXINODES` | S→C | gt-layout |
| `0x01AA` | `CMSG_TAXINODE_STATUS_QUERY` | C→S | gt-layout |
| `0x01AB` | `SMSG_TAXINODE_STATUS` | S→C | gt-layout |
| `0x01AC` | `CMSG_TAXIQUERYAVAILABLENODES` | C→S | gt-layout |
| `0x01AD` | `CMSG_ACTIVATETAXI` | C→S | gt-layout |
| `0x01AE` | `SMSG_ACTIVATETAXIREPLY` | S→C | gt-layout |
| `0x01AF` | `SMSG_NEW_TAXI_PATH` | S→C | gt-layout |
| `0x0241` | `CMSG_TAXICLEARNODE` | C→S | reviewed catalog-only/nonblocking |
| `0x0242` | `CMSG_TAXIENABLENODE` | C→S | reviewed catalog-only/nonblocking |
| `0x0312` | `CMSG_ACTIVATETAXIEXPRESS` | C→S | gt-layout |
| `0x0375` | `CMSG_CANCEL_MOUNT_AURA` | C→S | gt-layout |
| `0x0389` | `CMSG_SET_TAXI_BENCHMARK_MODE` | C→S | gt-layout |
| `0x03AC` | `SMSG_DISMOUNT` | S→C | gt-layout |
| `0x0493` | `CMSG_ENABLETAXI` | C→S | gt-layout |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](../CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Taxi path requests distinguish single-hop from counted express node arrays; responses retain node masks, source GUID/node and result-specific metadata.
- Taxi mask is exactly14 u32 words in wire order; packed/full GUID boundaries follow their distinct wire forms. Node IDs and mount results are raw protocol values, not graph or eligibility checks.
- Mount-special and dismount/result bodies retain separate empty/GUID/result layouts. Empty cancel-aura requests are not mount-state notifications.
- Native review admits `SMSG_DISMOUNTRESULT` (`0x016F`) as a four-byte result despite missing Wrath-source support; five historical taxi commands remain reviewed catalog-only/nonblocking. See the linked dossier.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](../CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Use a nontrivial taxi node mask with bits in distant words and an express path of three unequal node IDs; assert exact count and frame lengths.
- Test empty/maximal express counts, wrong counts, truncated masks, activation failure results, and mount opcode-only versus GUID-bearing directions.
- No tests should require a taxi route database or gameplay mount permission.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](../COVERAGE.md); registration status is not a wire-validity rule.

Reference comparison paths inspected in the pinned revisions:

- `src/server/game/Handlers/TaxiHandler.cpp`
- `src/server/game/Handlers/MiscHandler.cpp`

Resolved row dispositions: 16 codecs and five bounded reviewed catalog-only/nonblocking rows; no blocker remains.

- `0x016F` `SMSG_DISMOUNTRESULT` — native review admits four-byte result; Wrath source declaration absent.
- `0x01A6` `CMSG_TAXICLEARALLNODES` — reviewed catalog-only/nonblocking; no codec.
- `0x01A7` `CMSG_TAXIENABLEALLNODES` — reviewed catalog-only/nonblocking; no codec.
- `0x01A8` `CMSG_TAXISHOWNODES` — reviewed catalog-only/nonblocking; no codec.
- `0x0241` `CMSG_TAXICLEARNODE` — reviewed catalog-only/nonblocking; no codec.
- `0x0242` `CMSG_TAXIENABLENODE` — reviewed catalog-only/nonblocking; no codec.

The mandatory two-source review and native endpoint review are complete.
Pinned source declarations, codecs, helpers, tests, AzerothCore packet paths, and native registration/sender/reader chains appear in linked dossiers.
Contract decisions and independent expected-byte fixtures are recorded there. No protocol-evidence blocker remains.
All 21 rows have final dispositions: 16 codecs and five bounded reviewed catalog-only/nonblocking rows.
The bounded exclusions are not universal nonexistence claims.

## Source-layout candidate appendix

This appendix preserves original source candidates for research traceability;
it is not the final codec contract. The reviewed field table and corrections in
[the contract dossier](../../tests/fixtures/spec_023/contracts.md) supersede
candidate labels and source-only assumptions. Per-entry source-lookup prompts
are historical; completed source comparisons are recorded in that dossier.
Scalars are little-endian unless
framing/field evidence says otherwise. Specialized types and nested records are
indexed in [WIRE-TYPES.md](../WIRE-TYPES.md). Source constants/ranges are
observations, not automatically valid input restrictions.

### `SMSG_MOUNTRESULT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/mount/smsg_mountresult.wowm:29–33`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
result: MountResult<u32; numeric catalog>
```

### `CMSG_MOUNTSPECIAL_ANIM` (C→S declaration)

Definition: `wow_message_parser/wowm/world/mount/cmsg_mountspecial_anim.wowm:3–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `SMSG_MOUNTSPECIAL_ANIM` (S→C declaration)

Definition: `wow_message_parser/wowm/world/mount/smsg_mountspecial_anim.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
```

### `SMSG_SHOWTAXINODES` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_showtaxinodes.wowm:3–11`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
unknown1: u32
guid: Guid<u64>
nearest_node: u32
nodes: u32[*payload remainder]
```

### `CMSG_TAXINODE_STATUS_QUERY` (C→S declaration)

Definition: `wow_message_parser/wowm/world/queries/cmsg_taxinode_status_query.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
```

### `SMSG_TAXINODE_STATUS` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_taxinode_status.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
taxi_mask_node_known: Bool<u8>
```

### `CMSG_TAXIQUERYAVAILABLENODES` (C→S declaration)

Definition: `wow_message_parser/wowm/world/queries/cmsg_taxiqueryavailableenodes.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
```

### `CMSG_ACTIVATETAXI` (C→S declaration)

Definition: `wow_message_parser/wowm/world/movement/cmsg/cmsg_activatetaxi.wowm:3–9`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
source_node: u32
destination_node: u32
```

### `SMSG_ACTIVATETAXIREPLY` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_activatetaxireply.wowm:19–23`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
reply: ActivateTaxiReply<u32; numeric catalog>
```

### `SMSG_NEW_TAXI_PATH` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_new_taxi_path.wowm:3–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `CMSG_ACTIVATETAXIEXPRESS` (C→S declaration)

Definition: `wow_message_parser/wowm/world/movement/cmsg/cmsg_activatetaxiexpress.wowm:11–17`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_activatetaxiexpress.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
node_count: u32; count/length for nodes
nodes: u32[node_count]
```

### `CMSG_CANCEL_MOUNT_AURA` (C→S declaration)

Definition: `wow_message_parser/wowm/world/movement/cmsg/cmsg_cancel_mount_aura.wowm:1–3`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `CMSG_SET_TAXI_BENCHMARK_MODE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/movement/cmsg/cmsg_set_taxi_benchmark_mode.wowm:2–6`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
mode: u8
```

### `SMSG_DISMOUNT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_dismount.wowm:1–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
player: PackedGuid
```

### `CMSG_ENABLETAXI` (C→S declaration)

Definition: `wow_message_parser/wowm/world/movement/cmsg/cmsg_enabletaxi.wowm:1–5`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_enabletaxi.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
```
