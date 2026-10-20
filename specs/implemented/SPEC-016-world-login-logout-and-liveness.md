# SPEC-016: World login/logout and liveness

Status: implemented and archived. Local `make check` passes; hosted CI and
fuzz infrastructure remain unavailable.

Fourteen admitted messages have typed encode/decode body codecs in each
reviewed native direction under `world::messages::liveness`, with public
exact-byte/error/property tests in `tests/spec_016.rs`. BOOTME is closed as
reviewed catalog-only / nonblocking after the [bounded native endpoint review](../../tests/fixtures/spec_016/native-bootme.md).
All 15 inventory rows remain owned here; only the 14 admitted bodies count as
codec coverage. No guessed BOOTME body or opaque typed success is introduced.

Prerequisites: [SPEC-009](SPEC-009-wire-primitives-and-bounds.md), [SPEC-010](SPEC-010-world-opcode-catalogs.md), [SPEC-011](SPEC-011-world-framing.md). Numeric implementation order still applies.

## Goal

Cover world entry requests, logout results, ping/pong, keep-alive, and time synchronization packets.

## Scope

Own the following 15 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x0001` | `CMSG_BOOTME` | C→S catalog claim, no admitted endpoint | reviewed catalog-only / nonblocking; reference empty candidate retained |
| `0x0042` | `SMSG_LOGIN_SETTIMESPEED` | S→C | gt-layout |
| `0x004A` | `CMSG_PLAYER_LOGOUT` | C→S | gt-layout |
| `0x004B` | `CMSG_LOGOUT_REQUEST` | C→S | gt-layout |
| `0x004C` | `SMSG_LOGOUT_RESPONSE` | S→C | gt-layout |
| `0x004D` | `SMSG_LOGOUT_COMPLETE` | S→C | gt-layout |
| `0x004E` | `CMSG_LOGOUT_CANCEL` | C→S | gt-layout |
| `0x004F` | `SMSG_LOGOUT_CANCEL_ACK` | S→C | gt-layout |
| `0x01DC` | `CMSG_PING` | C→S | gt-layout |
| `0x01DD` | `SMSG_PONG` | S→C | gt-layout |
| `0x0390` | `SMSG_TIME_SYNC_REQ` | S→C | gt-layout |
| `0x0391` | `CMSG_TIME_SYNC_RESP` | C→S | gt-layout |
| `0x0407` | `CMSG_KEEP_ALIVE` | C→S | gt-layout; native writer sends opcode only |
| `0x0464` | `SMSG_TRIGGER_MOVIE` | S→C | gt-layout |
| `0x0465` | `CMSG_COMPLETE_MOVIE` | C→S | gt-layout |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](../CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Logout response is always result u32 plus raw instant u8, exactly five body bytes; result does not select any tail. Preserve both fields, including unknown non-layout result values and noncanonical instant octets. Explicitly reviewed opcode-only messages have empty payloads, not default-valued fields. CMSG_PLAYER_LOGIN and its full GUID belong to SPEC-015, not this family.
- `CmsgPing` sequence and latency, `SmsgPong` sequence, and `SmsgTimeSyncRequest`/`CmsgTimeSyncResponse` counter and timestamp retain independent integer values and widths. Do not match counters or calculate latency in codecs.
- Initial time/speed packets assigned to this feature retain packed time and floating wire bits. Connection state, idle policy, transfer authorization, and logout timing remain caller-owned.
- CMSG_BOOTME's empty gtker definition and console-command comment remain source candidates, not admitted wire contracts. Native console registration/dispatch, material sender literals and receiver registration review closes the row as catalog-only / nonblocking; STATUS_NEVER alone is not the rationale.
- CMSG_KEEP_ALIVE is opcode-only in the observed native client writer at `0x408520`; this establishes an empty body for that emitted message, not server policy or behavior for BOOTME.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](../CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Use independent empty-payload logout/ping-control fixtures and asymmetric ping sequence/latency words; validate framing lengths separately.
- Test all known logout result values, independent instant octets, raw result/instant preservation, time counter rollover, wrong directions, truncation, and trailing data. No logout result branch or player-login GUID is owned here.
- Inspect older shared fixtures for actual build applicability; zero-field messages still require exact opcode/frame fixtures.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](../COVERAGE.md); registration status is not a wire-validity rule.

Reviewed fixed-size contracts, exact offsets, source functions, comparison decisions,
and 41 independent body/frame/error/source-candidate files are recorded in
[the fixture dossier](../../tests/fixtures/spec_016/README.md). Fourteen messages
have reviewed field contracts. BOOTME's source candidate has a reviewed
catalog-only/nonblocking disposition; its historical synthetic frame is not a
native expectation or part of the codec denominator. Native writer disassembly
resolves KEEP_ALIVE as opcode-only, with exact source limits and synthetic body
and frame fixtures in the dossier. COMPLETE_MOVIE lacks an exercised AC reader;
the dossier records the applicable supplemental TrinityCore typed reader rather
than claiming AC agreement.
Fourteen reviewed codecs and executable compatibility tests are implemented.
`tests/spec_016.rs` explicitly selects all reviewed literal bodies/frames, never
BOOTME's historical source candidate. Tests cover independent read/write values, exact
sizes, every strict prefix and trailing byte, catalog direction resolution,
raw logout octets/results, rollover, scalar boundaries, float bits and arbitrary
and structured input. Static global typed dispatch remains SPEC-068-owned;
this slice tests directional catalog admission and separate raw framing, not a
new family dispatch framework.

Implementation review re-inspected the pinned definitions, generated
read/write/size/direction implementations and available test sections against
the AC functions in the dossier, plus TrinityCore's explicit COMPLETE_MOVIE
reader. KEEP_ALIVE native instructions `0x408520–0x408562` were re-inspected.
No new dependency, local byte engine, compression, crypto or runtime ownership
was introduced. Fixed sizes require no wire-derived allocation/count loop;
shared Writer reserves exact capacity, decoding borrows immutable input, and
returned failures expose neither partial values nor partial output.

[BOOTME's bounded native review](../../tests/fixtures/spec_016/native-bootme.md)
records image/disassembly hashes, all 42 console-registration callsites
(including both indirect-name sites), command-table contents, unknown-command
fallback and CVar paths, logout opcode calculation, all material literal-1
word-writer candidates, and native receiving routes. All eight initially
unresolved handler-registration operands and separate lower-level setters were
resolved; none registers 0001. The reference's asserted console endpoint is
absent from the reviewed target's resolved command routes, and no concrete
native 0001 reader/writer/capture admits another endpoint. This is a bounded
catalog-only disposition, not proof of universal nonexistence. New concrete
native evidence must reopen the row. The reviewed catalog-only disposition stays in this spec and the catalog
review fixture, distinct from mere absence of a gtker declaration. No runtime
evidence-maturity state is exposed; the row has no codec and remains
`Unimplemented`. Fuzz infrastructure and hosted CI remain unavailable;
properties are not fuzz assurance. Local quality-gate results are recorded in
the dossier.

Source-entry locations:

- `src/server/game/Handlers/CharacterHandler.cpp`
- `src/server/game/Handlers/MiscHandler.cpp`
- `src/server/game/Server/WorldSocket.cpp`

Manual review covers every admitted message and the catalog-only disposition.
The fixture dossier and native review retain the independent evidence and limits.
Completion verification uses `cargo test --test spec_016 --test architecture
--test target` and the shared `make check` gate. No reference checkout is needed
for normal tests; no new dependencies, tooling-policy changes or runtime
ownership were introduced.

## Source-layout candidate appendix

Field order below is a research baseline, not an unchecked adoption of oracle
behavior. Scalars are little-endian unless framing/field evidence says
otherwise. `mask predicate` retains the source selector names; review whether
it tests any/all bits and its branch precedence. Optional tails and self-size
coverage require field-specific review. Specialized types and nested records
are indexed in [WIRE-TYPES.md](../WIRE-TYPES.md). Source constants/ranges are
observations, not automatically valid input restrictions.

### `CMSG_BOOTME` (C→S declaration)

Definition: `wow_message_parser/wowm/world/login_logout/cmsg_bootme.wowm:2–4`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

Reference shared codec:
`wow_world_messages/src/world/shared/cmsg_bootme_vanilla_tbc_wrath.rs`.
Native review closes this candidate as catalog-only/nonblocking, not an empty
local message codec. See the bounded native review linked above.

```text
(empty payload in reference declaration only; no native body admitted)
```

### `SMSG_LOGIN_SETTIMESPEED` (S→C declaration)

Definition: `wow_message_parser/wowm/world/login_logout/smsg_login_settimespeed.wowm:28–39`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_login_settimespeed.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
datetime: PackedCalendarTime<u32>
timescale: f32 bits
unknown1: u32
```

### `CMSG_PLAYER_LOGOUT` (C→S declaration)

Definition: `wow_message_parser/wowm/world/login_logout/cmsg_player_logout.wowm:3–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 1; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `CMSG_LOGOUT_REQUEST` (C→S declaration)

Definition: `wow_message_parser/wowm/world/login_logout/cmsg_logout_request.wowm:6–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 1; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `SMSG_LOGOUT_RESPONSE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/login_logout/smsg_logout_response.wowm:18–23`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 1; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
result: lossless LogoutResult<u32>; known labels 0..3 do not select layout
instant: raw u8; known 0/1, retain other octets
(exactly 5 bytes for every result; no optional tail)
```

### `SMSG_LOGOUT_COMPLETE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/login_logout/smsg_logout_complete.wowm:7–9`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 1; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `CMSG_LOGOUT_CANCEL` (C→S declaration)

Definition: `wow_message_parser/wowm/world/login_logout/cmsg_logout_cancel.wowm:3–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `SMSG_LOGOUT_CANCEL_ACK` (S→C declaration)

Definition: `wow_message_parser/wowm/world/login_logout/smsg_logout_cancel_ack.wowm:3–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `CMSG_PING` (C→S declaration)

Definition: `wow_message_parser/wowm/world/ping_pong/cmsg_ping.wowm:7–12`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 1; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
sequence_id: u32
round_time_in_ms: u32
```

### `SMSG_PONG` (S→C declaration)

Definition: `wow_message_parser/wowm/world/ping_pong/smsg_pong.wowm:2–6`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 1; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
sequence_id: u32
```

### `SMSG_TIME_SYNC_REQ` (S→C declaration)

Definition: `wow_message_parser/wowm/world/login_logout/smsg_time_sync_req.wowm:3–6`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
time_sync: u32
```

### `CMSG_TIME_SYNC_RESP` (C→S declaration)

Definition: `wow_message_parser/wowm/world/login_logout/cmsg_time_sync_resp.wowm:3–11`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
time_sync: u32
client_ticks: u32
```

### `CMSG_KEEP_ALIVE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/login_logout/cmsg_keep_alive.wowm:5–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_keep_alive.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in reference declaration; native client writer confirms emitted body is empty)
```

### `SMSG_TRIGGER_MOVIE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/login_logout/smsg_trigger_movie.wowm:1–5`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_trigger_movie.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
movie_id: u32
```

### `CMSG_COMPLETE_MOVIE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/login_logout/cmsg_complete_movie.wowm:1–3`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_complete_movie.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```
