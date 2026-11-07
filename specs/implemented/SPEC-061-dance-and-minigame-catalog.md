# SPEC-061: Dance, minigame and lottery catalog families

Status: implemented.

**Planning/evidence status:** thirteen native-evidenced directions have codecs;
the ten other assigned rows remain codec-free with bounded
`ReviewedCatalogOnly` dispositions from SPEC-068. This is not a claim of
completed compatibility.

Prerequisites: [SPEC-060](SPEC-060-refer-a-friend.md). Numeric implementation order still applies.

## Goal

Resolve and cover retained dance/minigame/lottery opcode families without guessing inactive feature layouts.

## Scope

Own the following 23 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x02F6` | `SMSG_MINIGAME_SETUP` | S→C | catalog-only |
| `0x02F7` | `SMSG_MINIGAME_STATE` | S→C | catalog-only |
| `0x02F8` | `CMSG_MINIGAME_MOVE` | C→S | catalog-only |
| `0x02F9` | `SMSG_MINIGAME_MOVE_FAILED` | S→C | catalog-only |
| `0x0334` | `CMSG_LOTTERY_QUERY_OBSOLETE` | C→S | catalog-only |
| `0x0335` | `SMSG_LOTTERY_QUERY_RESULT_OBSOLETE` | S→C | catalog-only |
| `0x0336` | `CMSG_BUY_LOTTERY_TICKET_OBSOLETE` | C→S | catalog-only |
| `0x0337` | `SMSG_LOTTERY_RESULT_OBSOLETE` | S→C | catalog-only |
| `0x0449` | `CMSG_SAVE_DANCE` | C→S | catalog-only |
| `0x044A` | `SMSG_NOTIFY_DANCE` | S→C | catalog-only |
| `0x044B` | `CMSG_PLAY_DANCE` | C→S | catalog-only |
| `0x044C` | `SMSG_PLAY_DANCE` | S→C | catalog-only |
| `0x044D` | `CMSG_LOAD_DANCES` | C→S | catalog-only |
| `0x044E` | `CMSG_STOP_DANCE` | C→S | catalog-only |
| `0x044F` | `SMSG_STOP_DANCE` | S→C | catalog-only |
| `0x0450` | `CMSG_SYNC_DANCE` | C→S | catalog-only |
| `0x0451` | `CMSG_DANCE_QUERY` | C→S | catalog-only |
| `0x0452` | `SMSG_DANCE_QUERY_RESPONSE` | S→C | catalog-only |
| `0x0453` | `SMSG_INVALIDATE_DANCE` | S→C | catalog-only |
| `0x0454` | `CMSG_DELETE_DANCE` | C→S | catalog-only |
| `0x0455` | `SMSG_LEARNED_DANCE_MOVES` | S→C | catalog-only |
| `0x0456` | `CMSG_LEARN_DANCE_MOVE` | C→S | catalog-only |
| `0x0457` | `CMSG_UNLEARN_DANCE_MOVE` | C→S | catalog-only |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Inventory every assigned dance-save/play/load/stop/sync/query/delete/learn and minigame/lottery message. Native applicability, directions, string/count/record shapes and conditional fields require independent evidence.
- These slots are mostly absent from gtker's build-matching layouts and may describe unreleased or retired client features. Names and STATUS_NEVER do not establish either empty packets or safe exclusion.
- Where native build 12340 defines a message, provide full typed codecs and exact fixtures. Where a slot is demonstrably not a native message, record the reviewed proof and keep catalog metadata rather than claiming codec support.
- No dance execution, minigame rules, lottery logic or external service behavior. Raw bytes can support investigation but cannot discharge this evidence obligation.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Each admitted message gets independent native/capture-based opcode/direction and payload fixtures covering every selector/count branch.
- Check that all assigned slots reach either evidenced codec coverage or a reviewed non-wire classification; none may disappear from COVERAGE.md.
- Negative cases distinguish reserved catalog slots from unknown opcodes without inventing a zero-byte body.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `src/server/game/Server/Protocol/Opcodes.h`
- `src/server/game/Server/Protocol/Opcodes.cpp`

Original pre-implementation blocker inventory (23 rows; current dispositions are recorded above):

- `0x02F6` `SMSG_MINIGAME_SETUP` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x02F7` `SMSG_MINIGAME_STATE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x02F8` `CMSG_MINIGAME_MOVE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x02F9` `SMSG_MINIGAME_MOVE_FAILED` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0334` `CMSG_LOTTERY_QUERY_OBSOLETE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0335` `SMSG_LOTTERY_QUERY_RESULT_OBSOLETE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0336` `CMSG_BUY_LOTTERY_TICKET_OBSOLETE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0337` `SMSG_LOTTERY_RESULT_OBSOLETE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0449` `CMSG_SAVE_DANCE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x044A` `SMSG_NOTIFY_DANCE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x044B` `CMSG_PLAY_DANCE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x044C` `SMSG_PLAY_DANCE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x044D` `CMSG_LOAD_DANCES` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x044E` `CMSG_STOP_DANCE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x044F` `SMSG_STOP_DANCE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0450` `CMSG_SYNC_DANCE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0451` `CMSG_DANCE_QUERY` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0452` `SMSG_DANCE_QUERY_RESPONSE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0453` `SMSG_INVALIDATE_DANCE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0454` `CMSG_DELETE_DANCE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0455` `SMSG_LEARNED_DANCE_MOVES` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0456` `CMSG_LEARN_DANCE_MOVE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0457` `CMSG_UNLEARN_DANCE_MOVE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.

Before implementation, inspect matching source declarations, Rust codecs/manual
helpers and tests plus AzerothCore readers/writers; freeze reviewed field
tables and independent expected bytes. Resolve every blocker and native-build
discrepancy. Do not declare coverage from round trips or opaque forwarding.
Run all project quality gates, update coverage/fixture statuses, then move only
this completed active spec to `implemented/`.
