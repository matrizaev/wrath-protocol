# SPEC-065: Legacy services and reserved-looking slots

Status: unimplemented.

**Planning/evidence status:** source-backed candidate contracts and explicit
blocking research obligations; not a claim of completed compatibility.

Prerequisites: [SPEC-064](SPEC-064-cheat-debug-and-profiling-catalog.md). Numeric implementation order still applies.

## Goal

Resolve remaining cataloged exploration/action/license/breath/trigger and unused-looking service packets.

## Scope

Own the following 17 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x0110` | `CMSG_UNCLAIM_LICENSE` | C→S | catalog-only |
| `0x014C` | `CMSG_PERFORM_ACTION_SET` | C→S | catalog-only |
| `0x0153` | `CMSG_SAVE_PLAYER` | C→S | catalog-only |
| `0x0204` | `CMSG_DECHARGE` | C→S | catalog-only |
| `0x0237` | `CMSG_CLEAR_EXPLORATION` | C→S | catalog-only |
| `0x027D` | `CMSG_ENABLE_DAMAGE_LOG` | C→S | catalog-only |
| `0x02BE` | `CMSG_SET_EXPLORATION` | C→S | catalog-only |
| `0x031B` | `CMSG_SET_EXPLORATION_ALL` | C→S | catalog-only |
| `0x0392` | `CMSG_SEND_LOCAL_EVENT` | C→S | catalog-only |
| `0x0393` | `CMSG_SEND_GENERAL_TRIGGER` | C→S | catalog-only |
| `0x0394` | `CMSG_SEND_COMBAT_TRIGGER` | C→S | catalog-only |
| `0x03F5` | `SMSG_GOGOGO_OBSOLETE` | S→C | catalog-only |
| `0x04A4` | `CMSG_SET_BREATH` | C→S | catalog-only |
| `0x04B8` | `CMSG_UNUSED5` | C→S | catalog-only |
| `0x04B9` | `CMSG_UNUSED6` | C→S | catalog-only |
| `0x0508` | `CMSG_SET_ALLOW_LOW_LEVEL_RAID1` | C→S | catalog-only |
| `0x0509` | `CMSG_SET_ALLOW_LOW_LEVEL_RAID2` | C→S | catalog-only |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- The explicit message table defines this feature's finite scope; it is not a wildcard for unnamed future messages. Recover exact native field order/width/selector/length evidence for each row.
- CMSG_UNUSED5/CMSG_UNUSED6 and similarly named historical forms retain numeric metadata while their wire applicability is researched. An UNUSED name is not sufficient evidence for either an empty body or exclusion.
- For admitted build-12340 wire messages, implement both evidenced encode/decode directions and full layouts. For reviewed catalog-only/nonblocking rows, apply `CONTRACT.md`, retain catalog metadata, and omit payload codecs without claiming universal nonexistence.
- No exploration unlocks, licensing, trigger execution, player saving, breathing simulation or low-level raid permission rules in codecs.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Native literal fixtures cover every admitted service form, including nontrivial values that expose truncation/sign/order mistakes.
- Negative tests distinguish a proven reserved slot from unknown numeric opcodes and from malformed known messages.
- No feature completion while any assigned row remains direction-unresolved, body-unresolved or supported only by raw forwarding.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `src/server/game/Server/Protocol/Opcodes.h`
- `src/server/game/Server/Protocol/Opcodes.cpp`

Blocking rows (17):

- `0x0110` `CMSG_UNCLAIM_LICENSE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x014C` `CMSG_PERFORM_ACTION_SET` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0153` `CMSG_SAVE_PLAYER` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0204` `CMSG_DECHARGE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0237` `CMSG_CLEAR_EXPLORATION` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x027D` `CMSG_ENABLE_DAMAGE_LOG` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x02BE` `CMSG_SET_EXPLORATION` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x031B` `CMSG_SET_EXPLORATION_ALL` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0392` `CMSG_SEND_LOCAL_EVENT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0393` `CMSG_SEND_GENERAL_TRIGGER` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0394` `CMSG_SEND_COMBAT_TRIGGER` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03F5` `SMSG_GOGOGO_OBSOLETE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x04A4` `CMSG_SET_BREATH` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x04B8` `CMSG_UNUSED5` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x04B9` `CMSG_UNUSED6` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0508` `CMSG_SET_ALLOW_LOW_LEVEL_RAID1` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0509` `CMSG_SET_ALLOW_LOW_LEVEL_RAID2` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.

Before implementation, inspect matching source declarations, Rust codecs/manual
helpers and tests plus AzerothCore readers/writers; freeze reviewed field
tables and independent expected bytes. Resolve every blocker and native-build
discrepancy. Do not declare coverage from round trips or opaque forwarding.
Run all project quality gates, update coverage/fixture statuses, then move only
this completed active spec to `implemented/`.
