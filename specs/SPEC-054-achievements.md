# SPEC-054: Achievement messages

Status: unimplemented.

**Planning/evidence status:** source-backed candidate contracts and explicit
blocking research obligations; not a claim of completed compatibility.

Prerequisites: [SPEC-053](implemented/SPEC-053-lfg-and-meetingstone.md). Numeric implementation order still applies.

## Goal

Cover achievement earned/deleted/inspect and criteria progress/full-data forms.

## Scope

Own the following 9 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x0468` | `SMSG_ACHIEVEMENT_EARNED` | S→C | gt-layout |
| `0x046A` | `SMSG_CRITERIA_UPDATE` | S→C | gt-layout |
| `0x046B` | `CMSG_QUERY_INSPECT_ACHIEVEMENTS` | C→S | gt-layout |
| `0x046C` | `SMSG_RESPOND_INSPECT_ACHIEVEMENTS` | S→C | gt-layout |
| `0x047D` | `SMSG_ALL_ACHIEVEMENT_DATA` | S→C | gt-layout |
| `0x0498` | `SMSG_SERVER_FIRST_ACHIEVEMENT` | S→C | gt-layout |
| `0x049E` | `SMSG_CRITERIA_DELETED` | S→C | gt-layout |
| `0x049F` | `SMSG_ACHIEVEMENT_DELETED` | S→C | gt-layout |
| `0x04A2` | `CMSG_CHECK_LOGIN_CRITERIA` | C→S | catalog-only |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Completed and in-progress arrays use specialized sentinel and packed-GUID/counter/calendar-time representations; they are not ordinary u32-count lists.
- Inspect/full-achievement data distinguishes two record streams and their terminators. Keep achievement/criteria IDs and progress bits lossless.
- No achievement eligibility, criteria evaluation, progress accumulation or timestamp policy. Catalog-only achievement forms require real layout evidence.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Independent empty, one and multiple completed/progress streams use different achievement/criteria IDs and a high packed progress counter.
- Test missing/misplaced sentinels, nonempty data after terminator, truncated packed counters/time fields and packed-time boundaries.
- Add named regression for zero counter versus terminator and complete/inspect stream ordering.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `src/server/game/Achievements`
- `wow_world_messages/src/util/functions/wrath.rs`

Blocking rows (1):

- `0x04A2` `CMSG_CHECK_LOGIN_CRITERIA` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.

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

### `SMSG_ACHIEVEMENT_EARNED` (S→C declaration)

Definition: `wow_message_parser/wowm/world/achievement/smsg_achievement_earned.wowm:1–9`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_achievement_earned.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
player: PackedGuid
achievement: u32
earn_time: PackedCalendarTime<u32>
unknown: u32
```

### `SMSG_CRITERIA_UPDATE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/achievement/smsg_criteria_update.wowm:1–13`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_criteria_update.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
achievement: u32
progress_counter: PackedGuid
player: PackedGuid
flags: u32
time: PackedCalendarTime<u32>
time_elapsed: Seconds
unknown: u32
```

### `CMSG_QUERY_INSPECT_ACHIEVEMENTS` (C→S declaration)

Definition: `wow_message_parser/wowm/world/achievement/cmsg_query_inspect_achievements.wowm:1–5`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_query_inspect_achievements.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
player: PackedGuid
```

### `SMSG_RESPOND_INSPECT_ACHIEVEMENTS` (S→C declaration)

Definition: `wow_message_parser/wowm/world/achievement/smsg_respond_inspect_achievements.wowm:1–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_respond_inspect_achievements.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
player: PackedGuid
done: AchievementDoneArray
in_progress: AchievementInProgressArray
```

### `SMSG_ALL_ACHIEVEMENT_DATA` (S→C declaration)

Definition: `wow_message_parser/wowm/world/achievement/smsg_respond_inspect_achievements.wowm:9–14`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_all_achievement_data.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
done: AchievementDoneArray
in_progress: AchievementInProgressArray
```

### `SMSG_SERVER_FIRST_ACHIEVEMENT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/achievement/smsg_server_first_achievement.wowm:8–15`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_server_first_achievement.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
name: CString<NUL>
player: Guid<u64>
achievement: u32
link_type: AchievementNameLinkType<u8; numeric catalog>
```

### `SMSG_CRITERIA_DELETED` (S→C declaration)

Definition: `wow_message_parser/wowm/world/achievement/smsg_criteria_deleted.wowm:1–5`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_criteria_deleted.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
criteria_id: u32
```

### `SMSG_ACHIEVEMENT_DELETED` (S→C declaration)

Definition: `wow_message_parser/wowm/world/achievement/smsg_achievement_deleted.wowm:1–5`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_achievement_deleted.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
achievement: u32
```
