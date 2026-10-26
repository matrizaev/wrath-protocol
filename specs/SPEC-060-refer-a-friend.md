# SPEC-060: Refer-a-friend and level grants

Status: unimplemented.

**Planning/evidence status:** source-backed candidate contracts and explicit
blocking research obligations; not a claim of completed compatibility.

Prerequisites: [SPEC-059](implemented/SPEC-059-support-tickets-and-surveys.md). Numeric implementation order still applies.

## Goal

Cover refer-a-friend link/failure/expiry and proposed/granted/accepted level metadata packets.

## Scope

Own the following 7 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x001E` | `SMSG_REFER_A_FRIEND_EXPIRED` | S→C | catalog-only |
| `0x040C` | `CMSG_SET_GRANTABLE_LEVELS` | C→S | catalog-only |
| `0x040D` | `CMSG_GRANT_LEVEL` | C→S | gt-layout |
| `0x040E` | `CMSG_REFER_A_FRIEND` | C→S | catalog-only |
| `0x041F` | `SMSG_PROPOSE_LEVEL_GRANT` | S→C | gt-layout |
| `0x0420` | `CMSG_ACCEPT_LEVEL_GRANT` | C→S | gt-layout |
| `0x0421` | `SMSG_REFER_A_FRIEND_FAILURE` | S→C | gt-layout |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Level-grant and proposed-grant messages preserve message-specific packed/full GUIDs. Do not require or add level fields unless message-specific wire evidence establishes them.
- Link/failure/expiry catalog slots require their exact native packet shapes, not a guessed GUID-only relationship record.
- Reviewed 0421 result is u32 LE, with target CString only for result 9. Validate all 32 bits before selecting a known variant; never narrow to the reference's u8 catalog first. Unsupported selector error retains full raw value. [Saved cases and exact findings](../tests/fixtures/spec_060/README.md) expose 00000109 incorrectly aliasing to 9. Other referral contracts remain unreviewed.
- No referral lookup, level range, account relationship, cooldown or entitlement checks. Structural validity is not authority to grant a level.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Independent proposal/request/accept fixtures use different high GUID bytes and any result-dependent names/IDs.
- Test failure/expiry tails, packed versus full GUID lengths and maximum scalar representations without applying gameplay level caps.
- Mark missing link/expiry layouts explicitly and obtain native-client evidence before completion.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `src/server/game/Handlers/ReferAFriendHandler.cpp`

Blocking rows (3):

- `0x001E` `SMSG_REFER_A_FRIEND_EXPIRED` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x040C` `CMSG_SET_GRANTABLE_LEVELS` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x040E` `CMSG_REFER_A_FRIEND` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.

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

### `CMSG_GRANT_LEVEL` (C→S declaration)

Definition: `wow_message_parser/wowm/world/gamemaster/cmsg_grant_level.wowm:7–11`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_grant_level.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
player: PackedGuid
```

### `SMSG_PROPOSE_LEVEL_GRANT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/social/smsg_propose_level_grant.wowm:7–11`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_propose_level_grant.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
player: PackedGuid
```

### `CMSG_ACCEPT_LEVEL_GRANT` (C→S declaration)

Definition: `wow_message_parser/wowm/world/gamemaster/cmsg_accept_level_grant.wowm:7–11`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_accept_level_grant.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
```

### `SMSG_REFER_A_FRIEND_FAILURE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/social/smsg_refer_a_friend_failure.wowm:30–37`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_refer_a_friend_failure.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
error: ReferAFriendError<u32; numeric catalog>
if selector(error; NOT_IN_GROUP):
    target_name: CString<NUL>
```
