# SPEC-023: Taxi and mount messages

Status: unimplemented.

**Planning/evidence status:** source-backed candidate contracts and explicit
blocking research obligations; not a claim of completed compatibility.

Prerequisites: [SPEC-022](implemented/SPEC-022-world-transfer-and-teleports.md). Numeric implementation order still applies.

## Goal

Cover taxi queries, node masks, activation paths, benchmark controls and mount/dismount notifications.

## Scope

Own the following 21 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x016E` | `SMSG_MOUNTRESULT` | S→C | gt-layout |
| `0x016F` | `SMSG_DISMOUNTRESULT` | S→C | catalog-only |
| `0x0171` | `CMSG_MOUNTSPECIAL_ANIM` | C→S | gt-layout |
| `0x0172` | `SMSG_MOUNTSPECIAL_ANIM` | S→C | gt-layout |
| `0x01A6` | `CMSG_TAXICLEARALLNODES` | C→S | catalog-only |
| `0x01A7` | `CMSG_TAXIENABLEALLNODES` | C→S | catalog-only |
| `0x01A8` | `CMSG_TAXISHOWNODES` | C→S | catalog-only |
| `0x01A9` | `SMSG_SHOWTAXINODES` | S→C | gt-layout |
| `0x01AA` | `CMSG_TAXINODE_STATUS_QUERY` | C→S | gt-layout |
| `0x01AB` | `SMSG_TAXINODE_STATUS` | S→C | gt-layout |
| `0x01AC` | `CMSG_TAXIQUERYAVAILABLENODES` | C→S | gt-layout |
| `0x01AD` | `CMSG_ACTIVATETAXI` | C→S | gt-layout |
| `0x01AE` | `SMSG_ACTIVATETAXIREPLY` | S→C | gt-layout |
| `0x01AF` | `SMSG_NEW_TAXI_PATH` | S→C | gt-layout |
| `0x0241` | `CMSG_TAXICLEARNODE` | C→S | catalog-only |
| `0x0242` | `CMSG_TAXIENABLENODE` | C→S | catalog-only |
| `0x0312` | `CMSG_ACTIVATETAXIEXPRESS` | C→S | gt-layout |
| `0x0375` | `CMSG_CANCEL_MOUNT_AURA` | C→S | gt-layout |
| `0x0389` | `CMSG_SET_TAXI_BENCHMARK_MODE` | C→S | gt-layout |
| `0x03AC` | `SMSG_DISMOUNT` | S→C | gt-layout |
| `0x0493` | `CMSG_ENABLETAXI` | C→S | gt-layout |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Taxi path requests distinguish single-hop from counted express node arrays; responses retain node masks, source GUID/node and result-specific metadata.
- Verify the exact Wrath taxi-mask width/word order and every packed/full GUID boundary. Node IDs and mount results are protocol values, not a graph or eligibility check.
- Mount-special and dismount/result packets require their own empty/GUID/result layouts; do not equate cancel-aura requests with mount state notifications.
- Historical taxi enable/clear commands and catalog-only dismount results need native evidence before typed implementation or exclusion.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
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
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `src/server/game/Handlers/TaxiHandler.cpp`
- `src/server/game/Handlers/MiscHandler.cpp`

Blocking rows (6):

- `0x016F` `SMSG_DISMOUNTRESULT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x01A6` `CMSG_TAXICLEARALLNODES` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x01A7` `CMSG_TAXIENABLEALLNODES` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x01A8` `CMSG_TAXISHOWNODES` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0241` `CMSG_TAXICLEARNODE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0242` `CMSG_TAXIENABLENODE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.

Before implementation, inspect matching source declarations, Rust codecs/manual
helpers and tests plus AzerothCore readers/writers; freeze reviewed field
tables and independent expected bytes. Resolve every blocker and native-build
discrepancy. Do not declare coverage from round trips or opaque forwarding.
Run all project quality gates, update coverage/fixture statuses, then move only
this completed active spec to `implemented/`.

## Source-layout candidate appendix

Field order below is a research baseline, not an unchecked adoption of oracle
behavior. Scalars are little-endian unless framing/field evidence says
otherwise. `mask predicate` retains the source selector names; review whether
it tests any/all bits and its branch precedence. Optional tails and self-size
coverage require field-specific review. Specialized types and nested records
are indexed in [WIRE-TYPES.md](WIRE-TYPES.md). Source constants/ranges are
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
