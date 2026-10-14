# SPEC-016: World login/logout and liveness

Status: unimplemented.

**Planning/evidence status:** source-backed candidate contracts and explicit
blocking research obligations; not a claim of completed compatibility.

Prerequisites: [SPEC-009](SPEC-009-wire-primitives-and-bounds.md), [SPEC-010](SPEC-010-world-opcode-catalogs.md), [SPEC-011](SPEC-011-world-framing.md). Numeric implementation order still applies.

## Goal

Cover world entry requests, logout results, ping/pong, keep-alive, and time synchronization packets.

## Scope

Own the following 15 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x0001` | `CMSG_BOOTME` | C→S | gt-layout |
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
| `0x0407` | `CMSG_KEEP_ALIVE` | C→S | gt-layout |
| `0x0464` | `SMSG_TRIGGER_MOVIE` | S→C | gt-layout |
| `0x0465` | `CMSG_COMPLETE_MOVIE` | C→S | gt-layout |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Retain full character GUIDs and result-selected logout tails; explicitly verified opcode-only messages have empty payloads, not default-valued fields.
- Ping sequence and latency, pong sequence, and time-sync counter/timestamp retain independent integer values and widths. Do not match counters or calculate latency in codecs.
- Initial time/speed packets assigned to this feature retain packed time and floating wire bits. Connection state, idle policy, transfer authorization, and logout timing remain caller-owned.
- CMSG_BOOTME has an empty gtker definition and a console-command comment; verify its build/direction evidence rather than copying the server's STATUS_NEVER restriction.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Use independent empty-payload logout/ping-control fixtures and asymmetric ping sequence/latency words; validate framing lengths separately.
- Test all logout result branches, high player GUID bytes, time counter rollover, wrong directions, truncation, and trailing data.
- Inspect older shared fixtures for actual build applicability; zero-field messages still require exact opcode/frame fixtures.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `src/server/game/Handlers/CharacterHandler.cpp`
- `src/server/game/Handlers/MiscHandler.cpp`
- `src/server/game/Server/WorldSocket.cpp`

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

### `CMSG_BOOTME` (C→S declaration)

Definition: `wow_message_parser/wowm/world/login_logout/cmsg_bootme.wowm:2–4`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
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
result: LogoutResult<u32; numeric catalog>
speed: LogoutSpeed<u8; numeric catalog>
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
(empty payload in this reference declaration; verify native applicability)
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
