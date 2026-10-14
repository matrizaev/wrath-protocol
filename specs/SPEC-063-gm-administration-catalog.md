# SPEC-063: GM administration catalog families

Status: unimplemented.

**Planning/evidence status:** source-backed candidate contracts and explicit
blocking research obligations; not a claim of completed compatibility.

Prerequisites: [SPEC-062](SPEC-062-console-and-developer-catalog.md). Numeric implementation order still applies.

## Goal

Resolve privileged GM/admin packet layouts separately from support-ticket traffic and chat.

## Scope

Own the following 33 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x01E6` | `CMSG_GM_INVIS` | C→S | catalog-only |
| `0x01E8` | `MSG_GM_BIND_OTHER` | unresolved MSG | catalog-only |
| `0x01E9` | `MSG_GM_SUMMON` | unresolved MSG | catalog-only |
| `0x01EF` | `MSG_GM_SHOWLABEL` | unresolved MSG | catalog-only |
| `0x01F9` | `CMSG_GM_SET_SECURITY_GROUP` | C→S | catalog-only |
| `0x01FA` | `CMSG_GM_NUKE` | C→S | catalog-only |
| `0x020F` | `CMSG_GM_TEACH` | C→S | catalog-only |
| `0x0210` | `CMSG_GM_CREATE_ITEM_TARGET` | C→S | catalog-only |
| `0x0226` | `CMSG_GM_VISION` | C→S | catalog-only |
| `0x0228` | `CMSG_GM_SILENCE` | C→S | catalog-only |
| `0x0229` | `CMSG_GM_REVEALTO` | C→S | catalog-only |
| `0x022A` | `CMSG_GM_RESURRECT` | C→S | catalog-only |
| `0x022B` | `CMSG_GM_SUMMONMOB` | C→S | catalog-only |
| `0x022C` | `CMSG_GM_MOVECORPSE` | C→S | catalog-only |
| `0x022D` | `CMSG_GM_FREEZE` | C→S | catalog-only |
| `0x022E` | `CMSG_GM_UBERINVIS` | C→S | catalog-only |
| `0x022F` | `CMSG_GM_REQUEST_PLAYER_INFO` | C→S | catalog-only |
| `0x0230` | `SMSG_GM_PLAYER_INFO` | S→C | catalog-only |
| `0x026E` | `MSG_GM_ACCOUNT_ONLINE` | unresolved MSG | catalog-only |
| `0x02AD` | `MSG_DEV_SHOWLABEL` | unresolved MSG | catalog-only |
| `0x02E5` | `CMSG_GM_UNTEACH` | C→S | catalog-only |
| `0x030F` | `CMSG_GM_NUKE_ACCOUNT` | C→S | catalog-only |
| `0x0310` | `MSG_GM_DESTROY_CORPSE` | unresolved MSG | catalog-only |
| `0x0311` | `CMSG_GM_DESTROY_ONLINE_CORPSE` | C→S | catalog-only |
| `0x033C` | `MSG_GM_RESETINSTANCELIMIT` | unresolved MSG | catalog-only |
| `0x03B4` | `MSG_GM_GEARRATING` | unresolved MSG | catalog-only |
| `0x03CB` | `CMSG_GM_UNSQUELCH` | C→S | catalog-only |
| `0x03FA` | `CMSG_GM_CHARACTER_RESTORE` | C→S | catalog-only |
| `0x03FB` | `CMSG_GM_CHARACTER_SAVE` | C→S | catalog-only |
| `0x040F` | `MSG_GM_CHANGE_ARENA_RATING` | unresolved MSG | catalog-only |
| `0x04C4` | `CMSG_GM_GRANT_ACHIEVEMENT` | C→S | catalog-only |
| `0x04C6` | `CMSG_GM_SET_CRITERIA_FOR_PLAYER` | C→S | catalog-only |
| `0x0507` | `CMSG_GM_NUKE_CHARACTER` | C→S | catalog-only |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Cover GM summon/bind/vision/teach/freeze/invisibility/account/corpse/character/achievement/rating administration forms assigned here, including direction-specific MSG versions.
- Verify operand, target identity, string and conditional reply fields independently. Privileged/unused server registration does not establish a packet's native-client absence.
- No administrative action, privilege escalation, server command evaluation, account mutation or gameplay policy. Codecs only preserve and validate the evidenced wire structure.
- Every unresolved MSG direction and catalog-only admin body is a blocking evidence item, not permission to reuse another GM command format.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- For each admitted message, freeze native direction/opcode evidence and complete body fixtures with multiple nonzero operands.
- Test unknown flag/identifier preservation, string terminators, result tails and wrong-direction dispatch.
- Maintain explicit reviewed non-native classifications for any excluded slot; absence of an emulator handler is insufficient.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `src/server/game/Server/Protocol/Opcodes.h`
- `src/server/game/Server/Protocol/Opcodes.cpp`

Blocking rows (33):

- `0x01E6` `CMSG_GM_INVIS` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x01E8` `MSG_GM_BIND_OTHER` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x01E9` `MSG_GM_SUMMON` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x01EF` `MSG_GM_SHOWLABEL` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x01F9` `CMSG_GM_SET_SECURITY_GROUP` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x01FA` `CMSG_GM_NUKE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x020F` `CMSG_GM_TEACH` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0210` `CMSG_GM_CREATE_ITEM_TARGET` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0226` `CMSG_GM_VISION` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0228` `CMSG_GM_SILENCE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0229` `CMSG_GM_REVEALTO` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x022A` `CMSG_GM_RESURRECT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x022B` `CMSG_GM_SUMMONMOB` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x022C` `CMSG_GM_MOVECORPSE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x022D` `CMSG_GM_FREEZE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x022E` `CMSG_GM_UBERINVIS` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x022F` `CMSG_GM_REQUEST_PLAYER_INFO` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0230` `SMSG_GM_PLAYER_INFO` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x026E` `MSG_GM_ACCOUNT_ONLINE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x02AD` `MSG_DEV_SHOWLABEL` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x02E5` `CMSG_GM_UNTEACH` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x030F` `CMSG_GM_NUKE_ACCOUNT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0310` `MSG_GM_DESTROY_CORPSE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0311` `CMSG_GM_DESTROY_ONLINE_CORPSE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x033C` `MSG_GM_RESETINSTANCELIMIT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03B4` `MSG_GM_GEARRATING` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03CB` `CMSG_GM_UNSQUELCH` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03FA` `CMSG_GM_CHARACTER_RESTORE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03FB` `CMSG_GM_CHARACTER_SAVE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x040F` `MSG_GM_CHANGE_ARENA_RATING` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x04C4` `CMSG_GM_GRANT_ACHIEVEMENT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x04C6` `CMSG_GM_SET_CRITERIA_FOR_PLAYER` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0507` `CMSG_GM_NUKE_CHARACTER` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.

Before implementation, inspect matching source declarations, Rust codecs/manual
helpers and tests plus AzerothCore readers/writers; freeze reviewed field
tables and independent expected bytes. Resolve every blocker and native-build
discrepancy. Do not declare coverage from round trips or opaque forwarding.
Run all project quality gates, update coverage/fixture statuses, then move only
this completed active spec to `implemented/`.
