# SPEC-067: UMSG and catalog boundary audit

Status: unimplemented.

**Planning/evidence status:** source-backed candidate contracts and explicit
blocking research obligations; not a claim of completed compatibility.

Prerequisites: [SPEC-066](SPEC-066-legacy-world-auth-and-redirection.md). Numeric implementation order still applies.

## Goal

Resolve all four UMSG slots and finalize native versus internal/reserved catalog classification.

## Scope

Own the following 4 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x0080` | `UMSG_UPDATE_GROUP_MEMBERS` | unresolved/internal candidate | catalog-only |
| `0x0094` | `UMSG_UPDATE_GUILD` | unresolved/internal candidate | catalog-only |
| `0x02C0` | `UMSG_DELETE_GUILD_CHARTER` | unresolved/internal candidate | catalog-only |
| `0x04FE` | `UMSG_UPDATE_GROUP_INFO` | unresolved/internal candidate | catalog-only |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- UMSG_UPDATE_GROUP_MEMBERS, UMSG_UPDATE_GUILD, UMSG_DELETE_GUILD_CHARTER and UMSG_UPDATE_GROUP_INFO have neither gtker build-matching wire layouts nor established packet directions in this audit.
- Determine whether each is a native wire message, internal catalog artifact or reserved slot using client/reference evidence. Do not infer both directions from UMSG or implement a zero-byte body because its handler is null.
- If a native message is evidenced, add its complete typed codecs, selectors and both actual directions here. Otherwise document the exact reviewed non-wire evidence while retaining its numeric/name metadata.
- Preserve reviewed native login CMD_SURVEY_RESULT04 C→S classification owned by SPEC-003; original instructions resolve gtker's missing protocol8 export. Reconcile its coverage/dispatch, not re-open applicability from older catalog metadata. TC9 labels remain AzerothCore provenance only; `0x051F`/`0x0520` must have no build-12340 runtime metadata, constants, or extension-specific status.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Each native-admitted UMSG direction requires independent opcode/body/build fixtures and malformed/truncated tests.
- Each non-wire classification needs reproducible references plus catalog lookup tests; prove it is not accidentally included in typed message dispatch.
- Assert four UMSG rows and native-reviewed survey04 correction remain visible in COVERAGE.md. Keep NULL/NUM/TC9 provenance there only as source documentation; assert `opcode_info` returns `None` and directional resolution returns `UnknownOpcode` for those world values.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `src/server/game/Server/Protocol/Opcodes.h`
- `src/server/game/Server/Protocol/Opcodes.cpp`
- `wow_message_parser/wowm/login/survey_result.wowm`
- `wow_login_messages/src/logon/version_8/opcodes.rs`

Blocking rows (4):

- `0x0080` `UMSG_UPDATE_GROUP_MEMBERS` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0094` `UMSG_UPDATE_GUILD` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x02C0` `UMSG_DELETE_GUILD_CHARTER` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x04FE` `UMSG_UPDATE_GROUP_INFO` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.

Before implementation, inspect matching source declarations, Rust codecs/manual
helpers and tests plus AzerothCore readers/writers; freeze reviewed field
tables and independent expected bytes. Resolve every blocker and native-build
discrepancy. Do not declare coverage from round trips or opaque forwarding.
Run all project quality gates, update coverage/fixture statuses, then move only
this completed active spec to `implemented/`.
