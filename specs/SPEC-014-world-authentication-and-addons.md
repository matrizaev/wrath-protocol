# SPEC-014: World authentication and addon negotiation

Status: unimplemented.

**Planning/evidence status:** source-backed candidate contracts and explicit
blocking research obligations; not a claim of completed compatibility.

Prerequisites: [SPEC-013](implemented/SPEC-013-compression-and-compound-envelopes.md). Numeric implementation order still applies.

## Goal

Cover the world auth exchange and addon wire records, separate from account lookup and access decisions.

## Scope

Own the following 4 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x01EC` | `SMSG_AUTH_CHALLENGE` | S→C | gt-layout |
| `0x01ED` | `CMSG_AUTH_SESSION` | C→S | gt-layout |
| `0x01EE` | `SMSG_AUTH_RESPONSE` | S→C | gt-layout |
| `0x02EF` | `SMSG_ADDON_INFO` | S→C | gt-layout |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- SMSG_AUTH_CHALLENGE includes the Wrath challenge fields and seeds, not the shorter older-build packet. CMSG_AUTH_SESSION includes build, server IDs/type, NUL-terminated account, client seed, region/battlegroup/realm, u64 DoS response, proof[20], and the compressed addon tail.
- Reject a client-build field different from 12340 at the validated build boundary. Preserve other IDs, unknown fields, and account bytes according to the field contract; account normalization is only an explicit crypto operation.
- SMSG_AUTH_RESPONSE has result-specific success, queue, and failure layouts. Queue-related fields are selected by the actual result, not appended to every response.
- Decode and encode addon count/records, their flags/CRC fields and optional public-key/ban-list data as required by Wrath. The aggregate addon tail is not counted as implemented when exposed only as uninterpreted compressed bytes.
- Use SPEC-012 for the world proof/header-crypto boundary and SPEC-013 for bounded compression. No addon trust policy, account database, or session orchestration.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Independent fixtures cover all auth-result layout shapes, queued response with a nonzero position, wrong build, and auth errors after crypto activation.
- Use zero and multiple addons with distinct names/CRC values; test conditional addon-key blocks, a truncated compressed tail, count mismatches, and output limits.
- Check plaintext challenge/auth-session framing independently of encrypted response fixtures.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `src/server/game/Server/WorldSocket.cpp: Start, HandleAuthSession`
- `src/server/game/Handlers/AddonHandler.cpp`
- `src/server/game/Server/WorldSession.cpp: ReadAddonsInfo`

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

### `SMSG_AUTH_CHALLENGE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/character_screen/smsg_auth_challenge.wowm:21–30`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_auth_challenge.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
unknown1: u32
server_seed: u32
seed: u8[32]
```

### `CMSG_AUTH_SESSION` (C→S declaration)

Definition: `wow_message_parser/wowm/world/character_screen/cmsg_auth_session.wowm:144–162`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_auth_session.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
client_build: u32
login_server_id: u32
username: CString<NUL>
login_server_type: u32
client_seed: u32
region_id: u32
battleground_id: u32
realm_id: u32
dos_response: u64
client_proof: u8[20]
addon_info: compressed-region(u8[*payload remainder])
```

### `SMSG_AUTH_RESPONSE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/character_screen/smsg_auth_response.wowm:110–124`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_auth_response.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
result: WorldResult<u8; numeric catalog>
if selector(result; AUTH_OK):
    billing_time: u32
    billing_flags: BillingPlanFlags<u8; mask>
    billing_rested: u32
    expansion: Expansion<u8; numeric catalog>
else if selector(result; AUTH_WAIT_QUEUE):
    queue_position: u32
    realm_has_free_character_migration: Bool<u8>
```

### `SMSG_ADDON_INFO` (S→C declaration)

Definition: `wow_message_parser/wowm/world/login_logout/smsg_addon_info.wowm:81–87`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_addon_info.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
addons: AddonArray
number_of_banned_addons: u32; reference constant 0
```
