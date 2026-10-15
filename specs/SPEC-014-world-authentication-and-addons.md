# SPEC-014: World authentication and addon negotiation

Status: unimplemented.

**Planning/evidence status:** two-source and native review recorded; 24 synthetic
literals drafted. Public regression/error matrix is required implementation
work and completion criteria, not a prerequisite to starting implementation.

Prerequisites: [SPEC-013](implemented/SPEC-013-compression-and-compound-envelopes.md). Numeric implementation order still applies.

## Goal

Cover the world auth exchange and addon wire records, separate from account lookup and access decisions.

## Scope

Own the following 4 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x01EC` | `SMSG_AUTH_CHALLENGE` | S→C | wowm + AC 40-byte form; native client reviewed; literal drafted, tests pending |
| `0x01ED` | `CMSG_AUTH_SESSION` | C→S | wowm + AC reader + native writer; literals drafted, tests pending |
| `0x01EE` | `SMSG_AUTH_RESPONSE` | S→C | native reader + AC writers; reference mismatch; literals drafted, tests pending |
| `0x02EF` | `SMSG_ADDON_INFO` | S→C | wowm mismatch; native reader + AC writer; contextual count; literals drafted, tests pending |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- SMSG_AUTH_CHALLENGE includes the Wrath challenge fields and seeds, not the shorter older-build packet. CMSG_AUTH_SESSION includes build, server IDs/type, NUL-terminated account, client seed, region/battlegroup/realm, u64 DoS response, proof[20], and the compressed addon tail.
- Reject a client-build field different from 12340 at the validated build boundary. Preserve other IDs, unknown fields, and account bytes according to the field contract; account normalization is only an explicit crypto operation.
- SMSG_AUTH_RESPONSE has result-specific success and queue layouts. Native selects queue fields only for AUTH_WAIT_QUEUE; AC's AUTH_SYSTEM_ERROR writer also emits a 15-byte ignored extension, preserved as observed output fields without assigning native semantics.
- Decode and encode contextual addon records (the response carries no addon count), raw selectors, optional public-key/ban-list data, and NUL-terminated byte strings without application UTF-8 conversion. The aggregate request tail is not counted as implemented when exposed only as uninterpreted compressed bytes.
- Use SPEC-012 for the world proof/header-crypto boundary and SPEC-013 for bounded compression. No addon trust policy, account database, or session orchestration.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Independent fixtures cover all auth-result layouts, raw unknown results, queued response with a nonzero position, AUTH_SYSTEM_ERROR extension, wrong build, and compressed addon-size boundaries. Header encryption cases belong to SPEC-012.
- Use zero and multiple addons with distinct names/CRC values; test key and URL selector branches, 255-byte URL boundary, banned records, truncated compressed tails, contextual/count mismatches, and caller-selected output limits.
- Check plaintext challenge/auth-session framing independently of encrypted response fixtures.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Reviewed reference locations; exact findings and native addresses follow in the source-review section:

- `src/server/game/Server/WorldSocket.cpp: Start, HandleAuthSession`
- `src/server/game/Handlers/AddonHandler.cpp`
- `src/server/game/Server/WorldSession.cpp: ReadAddonsInfo`

Two-source/native source review and field decisions are recorded below. The
[fixture dossier](../tests/fixtures/spec_014/README.md) contains 24 synthetic
literal candidates. Build and run public exact-byte/error regressions alongside
the codecs; all acceptance cases must pass before marking this spec complete.
Do not declare coverage from round trips or opaque forwarding.
Run all project quality gates, update coverage/fixture statuses, then move only
this completed active spec to `implemented/`.

## Reviewed source findings (override candidate layouts below)

This section records research closure, not codec implementation or packet-capture
claims. Pinned sources: wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`;
AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`. Native client image is
build 12340, SHA-256
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`, reviewed
with radare2 5.5.0. These observations are source/disassembly evidence, not
native execution or captures.

### Challenge and auth-session

- AC `WorldSocket::HandleSendAuthSession` writes a 40-byte body: u32(1), u32
auth seed, then 32 bytes of random seed material. Wrath wowm declares the same
40-byte order. Native `RealmConnection__HandleAuthChallenge`
(`0x00464830–0x00464A3D`) responds with `CMSG_AUTH_SESSION` and uses a 40-byte
challenge region for proof preparation. Native evidence establishes applicability
and 40-byte consumption, not a general accepted range for `unknown1`.
- CMSG prefix order agrees across Wrath wowm and AC
`WorldSocket::HandleAuthSession`: build, login-server ID, NUL account, login
server type, client seed, region, battleground, realm, u64 DoS response, and
20-byte proof. Native handler writes opcode `0x01ED`, build `0x3034` (12340),
and 20-byte proof; it calls addon serializer `0x005F5440` after proof creation.
The compressed tail has u32 decompressed size followed by zlib bytes; AC preserves
the remaining compressed region before application parsing. Expanded stream size
is `8 + Σ(name_octets + 10)`; count feasibility reserves the final timestamp u32
and at least 10 bytes per addon. CMSG body size is
`60 + account_octets + 1 + zlib_octets`, with addon-size u32 included in fixed
60. AC reads account as
`std::string` and native writes its C-string bytes; the pinned generated Rust
codec converts account bytes to UTF-8, narrower than this wire path. In AC's
non-cluster path, `_authCrypt` initializes after account lookup and before post-account auth
errors; unknown-account error occurs before initialization. `WorldSocket` queues
responses based on `_authCrypt.IsInitialized()`, so error-frame plaintext versus
encrypted status is path-dependent and belongs to SPEC-012 framing, not this body
codec.
- Native addon serializer plus AC `WorldSession::ReadAddonsInfo` establish the
expanded request stream: u32 addon count; each record is NUL-terminated name,
u8 value, u32, u32; final u32 timestamp. This is the parsed form of the
compressed bytes, not the CMSG outer wire layout. AC's `0xFFFFF` decompression
cap is implementation policy, not a native validity bound. The 3.3.5 wowm
models this tail as compressed bytes, so older-version AddonInfo declarations
are not independent Wrath typed-schema evidence.

### Auth response

Native `RealmConnection__HandleAuthResponse` (`0x00464640–0x00464725`) reads a
u8 result. It recognizes AUTH_OK (`0x0C`) and AUTH_WAIT_QUEUE (`0x1B`) for
optional fields. It reads the 10-byte success sequence in 4/1/4/1 widths when
enough bytes remain; for WAIT_QUEUE it then reads queue-position u32 and
migration u8. Complete AC writer forms are AUTH_OK with no tail or 10 success bytes, and
WAIT_QUEUE with the 5-byte queue tail or 10-byte success sequence followed by
that 5-byte tail. Native reader's size threshold can skip incomplete success
bytes and it has no exact-EOF check; this permissiveness does not establish
partial or trailing bytes as valid wire forms. Local decoding uses the complete
reviewed forms and shared exact-boundary rules.

AzerothCore writers exercise those forms:

| Writer | Result/body bytes after result | Evidence |
| --- | --- | --- |
| `WorldSession::SendAuthWaitQueue(0)` | none (AUTH_OK result-only) | `WorldSession.cpp:946–963` |
| `WorldSession::SendAuthResponse(AUTH_OK,true)` | 10 success bytes | `AuthHandler.cpp:23–56`; called by `WorldSession.cpp:1580` |
| `WorldSession::SendAuthWaitQueue(position != 0)` | 5 queue bytes | `WorldSession.cpp:946–963` |
| `WorldSession::SendAuthResponse(AUTH_WAIT_QUEUE,false,position)` | 10 success + 5 queue bytes | `AuthHandler.cpp:23–56`; `WorldSessionMgr.cpp:253` |
| `WorldSession::SendAuthResponse(AUTH_SYSTEM_ERROR,false)` | 10 success + 5 queue-shaped bytes | `WorldSession.cpp:1561`; native result branch does not parse this tail |
| `WorldSocket::SendAuthResponseError(code)` | none | `WorldSocket.cpp:732–738` |

Preserve AUTH_SYSTEM_ERROR's known 15-byte AC writer extension as
`billing_time:u32, billing_flags:u8, billing_rested:u32, expansion:u8,
queue_position:u32, migration:u8`, so bytes are not lost. Native result handling
does not parse these fields; do not generalize extension to other results. Preserve
result as raw u8; native callback behavior does not prove unknown-result
eligibility. The wow_messages generated reader's mandatory AUTH_OK tail and
maximum 11-byte body reject observed result-only AUTH_OK and 16-byte
WAIT_QUEUE/AuthSystemError bodies; details in
[ORACLE-014](KNOWN-ORACLE-BUGS.md#oracle-014-auth-response-shapes-and-addon-records).

### Addon response

Native `ClientConnection__HandleAddonInfo` (`0x00464410–0x00464457`) delegates
to reader `0x005F79A0`. That reader iterates local addon records: addon count is
contextual and absent before response records. Record size is `3 + (uses_key_or_crc
!= 0 ? 5 + (key_selector != 0 ? 256 : 0) : 0) + (url_selector != 0 ?
url_octets + 1 : 0)`. Fields are state u8, raw public-key/CRC selector u8; when
nonzero, key selector u8, optional 256-byte public key, and u32 update flag;
then raw URL selector u8 and optional NUL-terminated URL. Native helper
`0x0047B480` is called with a 256-byte destination; a well-formed URL that
leaves its NUL in that capacity has at most 255 URL octets. This does not claim
native explicitly rejects longer strings. AC sets URL selector to zero for
enabled addons and one for disabled addons; the nonzero branch writes an empty
CString. Nonempty URL values are evidenced by native reader, not AC output. A
u32 banned count follows. Each banned item consumes u32 ID, 16-byte name hash,
16-byte version hash, u32 timestamp and u32 status (44 bytes). Before looping
the caller-supplied addon count, require at least three bytes per record plus
the banned-count u32 to fit. Validate banned count against remaining bytes
divided by 44 before allocating or iterating; do not add an unrelated local
cap.

AC `WorldSession::SendAddonsInfo` writes matching records and banned-item widths;
its addon list has no names on the response and follows the previously parsed
addon request. Native parser does not establish strict trailing-byte rejection.
The local complete decoder must still use the shared exact-boundary contract.
The pinned wow_messages Wrath writer emits fixed 8-byte addon elements and
constant-zero banned count; its reader panics for `AddonArray`. Those are known
oracle defects, not wire constraints. Keep all selector octets and u32 ban status
raw; AC's usual 0/1/2 values do not establish exhaustive validity.

Pinned `wow_world_messages` contains no matching runtime-codec test suite or
packet-byte fixtures for these messages; parser/code-generation tests do not
validate runtime message bytes. A first set of 24 synthetic literals is recorded
in the [SPEC-014 fixture dossier](../tests/fixtures/spec_014/README.md); none is
a capture or public codec regression yet. Implementation remains blocked until
public independent read/write/error tests cover every observed branch and
count/string/compression boundary. Preserve raw selectors/result values; strict
local complete decoders reject unconsumed bytes without claiming native
trailing-byte rejection.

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
addon_info:
    expanded_size: u32
    compressed_bytes: zlib-stream(u8[*remaining payload])
```

### `SMSG_AUTH_RESPONSE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/character_screen/smsg_auth_response.wowm:110–124`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_auth_response.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
result: raw u8
AUTH_OK tail: absent OR {
    billing_time: u32
    billing_flags: raw u8
    billing_rested: u32
    expansion: raw u8
}
AUTH_WAIT_QUEUE tail: {
    queue_position: u32
    migration: raw u8
} OR { AUTH_OK success block; then queue_position:u32, migration:u8 }
AUTH_SYSTEM_ERROR tail: absent OR observed AC-only output extension {
    billing_time:u32, billing_flags:u8, billing_rested:u32, expansion:u8,
    queue_position:u32, migration:u8
} # native does not parse this extension
Other result values: preserve raw result; no native admission/tail contract
```

### `SMSG_ADDON_INFO` (S→C declaration)

Definition: `wow_message_parser/wowm/world/login_logout/smsg_addon_info.wowm:81–87`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_addon_info.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
addons: contextual AddonRecord[expected_addon_count]  # no wire count
AddonRecord:
    state: raw u8
    uses_key_or_crc: raw u8
    if uses_key_or_crc != 0:
        key_selector: raw u8
        if key_selector != 0: public_key: u8[256]
        update_flag: u32
    url_selector: raw u8
    if url_selector != 0: url: CString<raw bytes>
banned_count: u32
banned_records: BannedAddon[banned_count]  # each 44 bytes
```
