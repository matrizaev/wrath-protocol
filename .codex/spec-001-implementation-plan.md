# SPEC-001 implementation plan — Login challenge requests

Status: **implemented and archived; `make check` passes**.
Source: [SPEC-001](../specs/implemented/SPEC-001-login-challenge-requests.md).
Apply [implementation contract](IMPLEMENTATION-CONTRACT.md). No later feature
is implemented as part of this work. This plan fixes API and algorithm choices;
manual implementation review remains mandatory.

## 1. Deliverables and exact file changes

1. Add `thiserror = "2"` to production dependencies alongside unchanged wow_srp.
   In `tests/support/manifest/mod.rs`, admit thiserror with requirement `^2`,
   registry source, nonoptional/no rename/no target restriction, and include it
   in the exact normal dependency set. First actual decoder-property tests also
   add dev-only proptest = { version = "1.12", default-features = false,
   features = ["std"] }. Extend exact development set from cargo_metadata/syn/
   toml to include proptest; assert requirement^1.12, defaults-off, exact std
   feature in development branch. Production proptest remains rejected. Add
   guard regressions for wrong kind/version/features/defaults; relax no lints.
   Cached1.12 source/features/dependency review recorded in readiness dossier;
   no dependency is added until actual tests use it.
2. Add `pub mod codec; pub mod login;` to `src/lib.rs`; preserve guards and `types`.
3. Create `src/codec/mod.rs`: publicly re-export `ReadError` / `WriteError`,
   privately declare `error`, crate-privately declare `reader` and `writer`.
4. Create `src/codec/error/mod.rs` with the concrete thiserror types below.
5. Create `src/codec/reader/mod.rs` and `src/codec/writer/mod.rs`; expose only
   crate-visible methods exercised by this codec. No GUID/string framework yet.
6. Create `src/login/mod.rs`, `src/login/messages/mod.rs`, and
   `src/login/messages/challenge_request/mod.rs`. Publicly expose `login::messages::challenge_request`
   and its `ChallengeRequest`, `ChallengeData`, `ChallengeMetadata`, `ChallengeError`.
   Put errors in `src/login/messages/challenge_request/error/mod.rs` and re-export them.
7. Add `tests/spec_001.rs`. Use public API only. Preserve target/architecture tests.
8. Update bootstrap availability and SPEC-001's implementation evidence/fixtures;
   move the spec only after every acceptance item passes.

## 2. Frozen public model

`ChallengeMetadata` has five independent public fields:

```text
platform: [u8; 4]
operating_system: [u8; 4]
locale: [u8; 4]
utc_offset_minutes: i32
claimed_ip: std::net::Ipv4Addr
```

Do not add protocol, version, build, game tag, lengths, or a peer-address
validation field. Those are
fixed constants or derived values, not caller-selectable inputs.

`ChallengeData` privately owns metadata, account name `String`, checked name byte
length `u8`, and checked complete encoded packet length `usize`. The cached length
is calculated once when constructing/decoding; no public mutable access exists.
Its accessors are `metadata() -> &ChallengeMetadata`, `account_name() -> &str`,
and `account_byte_len() -> u8`. Derive Debug/Clone/PartialEq/Eq on message values;
no clone is used in decoding or encoding.

```text
ChallengeRequest::Logon(ChallengeData)
ChallengeRequest::Reconnect(ChallengeData)

ChallengeRequest::logon(metadata, account_name: String) -> Result<Self, ChallengeError>
ChallengeRequest::reconnect(metadata, account_name: String) -> Result<Self, ChallengeError>
ChallengeRequest::decode_packet(input: &[u8]) -> Result<Self, ChallengeError>
ChallengeRequest::encode_packet(&self) -> Result<Vec<u8>, ChallengeError>
ChallengeRequest::encoded_packet_len(&self) -> usize
ChallengeRequest::opcode(&self) -> u8
ChallengeRequest::data(&self) -> &ChallengeData
```

`ChallengeData` has no public unchecked constructor. The two constructors share
one private validated-data builder, taking ownership of the supplied String.
Convert `String::len()` with `u8::try_from` and compute `34.checked_add(len)` before
construction. Empty and embedded-NUL UTF-8 names are valid. No normalization,
16-character cap, character allowlist, account lookup, or cryptographic validation.
Metadata tags preserve all four bytes, including unknown values. Claimed IP is
wire metadata, not a socket identity. Reuse `types` fixed-target constants.

## 3. Exact packet contract

All offsets include opcode. Both variants have identical body layout.

| Offset | Width | Value |
| --- | --- | --- |
| 0 | 1 | `00` logon or `02` reconnect |
| 1 | 1 | `08` login protocol |
| 2 | 2 LE | `S = 30 + N` |
| 4 | 4 | `57 6f 57 00` game tag |
| 8 | 3 | `03 03 05` version |
| 11 | 2 LE | `34 30` build 12340 |
| 13 | 4 | raw platform tag |
| 17 | 4 | raw OS tag |
| 21 | 4 | raw locale tag |
| 25 | 4 LE | signed timezone minutes |
| 29 | 4 | IP octets in network order |
| 33 | 1 | UTF-8 byte length N |
| 34 | N | UTF-8 bytes, no appended terminator |

`0 <= N <= 255`; `30 <= S <= 285`; complete length `34 + N`, maximum 289.
No optional fields or alignment. Listed account maximum is structural, not a
claim that a native login UI creates such accounts or AzerothCore accepts them.

## 4. Required thiserror failures

`ReadError` variants:
- `Truncated { offset: usize, needed: usize, remaining: usize }`.
- `TrailingBytes { offset: usize, remaining: usize }`.
- `LengthOverflow { field: &'static str }` only for checked reader arithmetic.

`WriteError` variants:
- `LengthOverflow { field: &'static str }` for checked sizes/offsets.
- `Allocation { #[source] source: std::collections::TryReserveError }`.

`ChallengeError` variants:
- `Read(#[from] ReadError)` and `Write(#[from] WriteError)`.
- `UnexpectedOpcode { actual: u8 }` (including other defined login opcodes).
- `UnsupportedProtocol { actual: u8 }`.
- `InvalidBodyLength { actual: u16, minimum: u16, maximum: u16 }`.
- `InvalidGameTag { actual: [u8; 4] }`.
- `UnsupportedClient { version: [u8; 3], build: u16 }`.
- `InconsistentNameLength { body_length: u16, name_bytes: u8 }`.
- `InvalidAccountUtf8 { offset: usize, #[source] source: std::str::Utf8Error }`.
- `AccountNameTooLong { actual: usize, maximum: usize }`.
- `Allocation { #[source] source: TryReserveError }` for decoded owned String.
- `LengthOverflow { field: &'static str }` for construction size arithmetic.

Derive Debug and thiserror::Error, add clear messages and docs for every public
variant/field, and make public error enums non-exhaustive. Error strings do not
contain account-name content. Source variants use `#[source]`, not `#[from]` with
extra context. Do not add generic limit/depth/work errors.

## 5. Checked byte helpers

Reader stores borrowed slice and cursor offset. Implement `new`, `take`,
`read_array<const N: usize>`, `read_u8`, `read_u16_le`, `read_i32_le`, and `finish`
only as used below. `take` checks addition and uses `slice.get(start..end)`;
update cursor only after access succeeds. The fixed-array conversion is fallible
and mapped to a typed byte error; no indexing/unwrap. Borrow account bytes before
allocating. Finish nested body and outer packet separately.

Writer owns a fresh Vec. `with_capacity` starts empty and calls
`try_reserve_exact`; appends check length arithmetic and reserve before mutation.
Use `extend_from_slice` after reservation. Add only u8/u16-LE/raw-byte operations
actually called; i32 uses `to_le_bytes`. Finish returns owned bytes. There is no
public append-to-caller-buffer API or retry/partial-write contract in this spec.

## 6. Decode algorithm and error precedence

1. Read four-byte initial header. Short header is truncation. Parse opcode,
   protocol, S from that bounded header.
2. Validate opcode `00`/`02`, then protocol 8, then S range 30..=285. Reject invalid
   S before any name allocation. A header with valid S but missing declared body
   is truncation, not unknown metadata or a missing name error.
3. Borrow exactly S bytes into a body Reader. All body operations stay inside it.
4. Read/validate game tag, version triplet/build. Read raw platform/OS/locale tags,
   signed timezone via `i32::from_le_bytes`, then `Ipv4Addr::from([u8; 4])`.
5. Read N; require `S == 30 + u16::from(N)` using checked arithmetic. Reject
   mismatch before reading/allocating name content.
6. Borrow N bytes, use `str::from_utf8`, reserve String fallibly, and copy once.
   Preserve original bytes/case/embedded NUL. Error offset is absolute packet
   offset 34 plus the UTF-8 invalid position when reporting precise location.
7. Finish body, then outer packet. Extra bytes or a second packet are trailing
   data. Construct trusted ChallengeData and the opcode-specific enum variant.

Do not use world framing or prefix consumption here; SPEC-007 will compose
message-specific prefix framing. Multi-fault error priority follows this order.
Every strict prefix of a valid fixture reaches truncation because its stored
lengths/constants remain valid. Do not assert that malformed lengths always
produce truncation merely because input also happens to be short.

## 7. Encode algorithm

1. Read trusted data and cached size. Derive S from packet length minus four with
   checked arithmetic and u16 conversion. Derive N from validated byte-length
   field, not Unicode character count. No independent caller length exists.
2. Reserve complete output capacity before writing; no observable partial bytes.
3. Write opcode, fixed protocol, S, game tag, fixed client tuple, exact raw tags,
   signed timezone bytes, IP octets, N, original account UTF-8 bytes.
4. Return owned Vec. Public test asserts actual size equals cached complete size.
   No cipher/compression/SRP operation occurs and no application state changes.

## 8. Independent fixture constants

Durable inputs and per-file expectations:
[`tests/fixtures/spec_001/`](../tests/fixtures/spec_001/README.md).
Includes both positives plus bad protocol, contradictory name length, invalid
UTF-8 and trailing data. These are saved research fixtures, not implemented tests.
Inline literals below must stay byte-identical to their corresponding hex files.

Build 12340; C→S; complete packets; hand-constructed from field arithmetic.
These are not captures or oracle-encoder output.

`S001-LOGON-A`, 38 bytes; x86/Windows/enUS, UTC -300, 192.0.2.10, `TEST`:

```text
00 08 22 00 57 6f 57 00 03 03 05 34 30
36 38 78 00 6e 69 57 00 53 55 6e 65
 d4 fe ff ff c0 00 02 0a 04 54 45 53 54
```

`S001-RECONNECT-B`, 37 bytes; PowerPC/Mac/ruRU, UTC 180, 203.0.113.7, `ÉA`:

```text
02 08 21 00 57 6f 57 00 03 03 05 34 30
43 50 50 00 58 53 4f 00 55 52 75 72
b4 00 00 00 cb 00 71 07 03 c3 89 41
```

For each, independently construct the public value and check literal encoding;
separately decode and assert every field, variant, opcode and reported size.
Change only A's opcode to `02` and assert unchanged remaining bytes.

## 9. Complete test task list

- Every strict prefix of A/B fails with truncation; complete packets succeed.
- Both variants at N=0/1/16/255; exact S/complete lengths; N=256 rejects constructor.
  Include a valid multibyte name above sixteen bytes and a 255-byte valid name.
- Mutate S to 0/29/286/65535; in-range off-by-one sizes; contradictory N within
  a complete body. Assert the intended length error and no untrusted allocation.
- Append one byte or another request: trailing-data error.
- Mutate opcode, protocol, each version byte/build, and each game-tag byte alone.
  Include known opcode 01 to prove unexpected is not synonymous with undefined.
- Invalid UTF-8 with otherwise consistent lengths; lowercase, multibyte and
  embedded-NUL valid names remain unchanged.
- Timezone 0/180/-300/i32::MIN/i32::MAX; asymmetric IP octets; independently check
  signed byte order and no IP reversal.
- Unknown tag values in all three metadata positions survive encoding/decoding.
- Public thiserror source-chain tests for UTF-8 and safe shared errors; do not
  attempt to force process OOM or inspect private cursor fields.
- Use labeled table-driven cases for related fixtures/errors and proptest for
  arbitrary byte vectors0..=320 plus structured variant/tag/i32/IP/UTF8 inputs.
  Construct strings from arbitrary chars, explicitly branch at byte length255:
  valid constructors preserve all fields/encode/decode; overlong inputs return
  AccountNameTooLong. Arbitrary successful decodes re-encode exactly, with valid
  constants/lengths and no trailing bytes. Mutation strategies target S/N/UTF8/
  constants/concatenation, not only random bytes that miss deep paths. Preserve
  deterministic prefix/boundary tables and named literal regressions. Record
  failing seed; replay PROPTEST_RNG_SEED=<u64> cargo test --test spec_001 and
  promote minimized bytes to named regression, never a private cursor test.
- Architecture/target tests stay green; no `cfg(test)` behavior in production.
- Record absent fuzz infrastructure explicitly, as current project policy allows.

## 10. Two-source findings available for handoff

Pinned revisions are in IMPLEMENTATION-CONTRACT.md. Sources read for this plan:

| Source | Exact locations | Finding / chosen contract |
| --- | --- | --- |
| wow_messages | `wow_message_parser/wowm/login/cmd_auth_logon/challenge_client.wowm:1–39`; reconnect definition `:5–23` | Protocol EIGHT explicitly includes 12340; both request layouts identical except opcode |
| wow_messages | `wow_login_messages/src/logon/all/cmd_auth_logon_challenge_client.rs` and reconnect counterpart, `write_into_vec`, `read_inner`, `size`, `test` | Correct field arithmetic/IP order; reader ignores declared size/game tag, closed metadata enums lose unknown tags, writer narrows account length unchecked; reject those defects |
| AzerothCore | `src/server/apps/authserver/Server/AuthSession.cpp:53–71`, packed `AUTH_LOGON_CHALLENGE_C` | Same fixed field offsets; raw tags corroborated |
| AzerothCore | same file `AuthSession::ReadHandler:219–274` | Add four header bytes to declared body size; its acceptance cap is server policy, not u8 wire maximum |
| AzerothCore | same file `HandleLogonChallenge:284–316`, `HandleReconnectChallenge:621–653` | N equals S minus 30 in both handlers; OS/locale reversal is interpretation, not wire rewriting |
| Source tests | logon `RAW0`, reconnect `RAW0`/`RAW1` | Build 5875 / older protocols, not 12340 captures; comments contain wrong reconnect size labels |

Synthetic long/empty names, unknown tags, strict constants, and UTF-8 preservation
follow the explicit standalone wire contract, not claims of server authentication
acceptance. No native packet code is changed by writing this plan.

## 11. Completion

Implementation is complete and archived. All 19 public SPEC-001 codec tests,
the target test, and all 13 architecture tests pass. `make check` passes nightly
formatting, all-target/all-feature Clippy, tests/doctests, and warning-denied
rustdoc. Manifest guards parse complete TOML documents via `toml::from_str`;
no guard or lint policy was weakened. Hosted CI and fuzz infrastructure remain
unverified/unavailable. No reply, SRP, framing, or world types were added.
