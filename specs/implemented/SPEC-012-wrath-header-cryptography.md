# SPEC-012: Wrath header cryptography

Status: implemented.

Prerequisite: [SPEC-011](SPEC-011-world-framing.md).

## Goal and ownership

Supply validated client/server Wrath world-header proof and cipher boundaries,
plus framing integration. Socket/runtime/session orchestration, application
conversions, persistence, and gameplay policy remain caller-owned. SPEC-012 owns
no payload opcode slots; [COVERAGE.md](../COVERAGE.md) payload ownership/status
is unchanged.

## Implemented contract

- `crypto::header` uses public `wow_srp` 0.7 Wrath `ProofSeed` transitions and
  role-specific client/server crypto. Session keys are fixed `[u8; 40]`; live
  encryption/decryption halves are split once and are neither cloneable nor
  rejoined. Client proof and seed are returned together. Server seed remains
  owned through proof verification because no public seed-import API exists.
- Proof mismatch maps to redacted `HeaderCryptoError::ProofMismatch`; neither
  proof nor session key appears in its diagnostics. `ProofSeed::new` random
  failures may panic through approved dependency APIs; no panic catcher,
  deterministic RNG hook, rollback, or recovery guarantee is added.
- Only world header octets are transformed. Direction halves are independent;
  payload bytes, login packets, and caller-selected plaintext transitions are
  untouched. Caller decides when encryption starts. In particular, no opcode or
  authentication result autonomously changes cipher mode.
- `seal_client_frame` / `seal_server_frame` consume already validated
  `Prepared*Frame`s. All size, allocation, and serialization work precedes
  cipher advancement. Sealed outputs retain opcode, header/wire/body lengths,
  and owned bytes. On returned preparation/invariant errors cipher state is
  unchanged; after success callers retain the sealed frame for partial-write
  retry and must not encrypt it again. Dependency panics propagate without a
  rollback/recovery promise.
- `PendingEncryptedHeader` uses fixed storage and explicit directional methods.
  Client headers collect six encrypted octets and decrypt once. Server headers
  collect/decrypt four first, inspect the decrypted extended marker, and collect/
  decrypt exactly one more octet only when marked. Incomplete results report
  bytes consumed from that call and additional octets needed; already-decrypted
  ciphertext is never replayed. Completion consumes header only, leaving body
  bytes untouched. Header parsing reuses SPEC-011 checked header rules and
  accepts marked nonminimal extended sizes as established by its native
  evidence. A malformed complete encrypted header reports current and total
  header progress and enters terminal state; caller must discard stream and
  corresponding cipher state.

## Architecture integration

- Added `crypto::header` facade and typed error under canonical `crypto` family;
  no direct `wow_srp` use outside crypto.
- Added `world::framing::header` parsed metadata and
  `world::framing::encrypted` sealing/progress composition. Reused prepared
  frames, checked `Reader`, existing `FrameError`, and shared frame size/layout
  rules. No local byte engine, dependency, socket/session ownership, or payload
  codec was added.

## Two-source review and evidence

Pins reviewed: wow_messages fork
`c649e09477528a36472f8c05baff60c0fc7db4d6`; AzerothCore
`015976f5298ad374c4e6f8a8d22665946cb4ec32`; published locked wow_srp 0.7.0.
Detailed independent ciphertext provenance and source findings are recorded in
[the fixture dossier](../../tests/fixtures/spec_012/README.md).

- AzerothCore `AuthCrypt::Init`, `EncryptSend`, and `DecryptRecv` in
  `src/common/Cryptography/Authentication/AuthCrypt.cpp` establish the
  direction-specific HMAC-SHA1 seeds, full 40-byte key, RC4-drop1024, and
  advancement over supplied bytes. `WorldSocket::Update` encrypts selected
  server header bytes before copying unchanged queued payload;
  `ReadHandler`/`ReadHeaderHandler` accumulate and decrypt six-byte client
  headers before interpreting them.
- wow_messages `helper/wrath/expected.rs::{expect_server_message_encryption,
  expect_client_message_encryption}` establish the four-byte server prefix,
  optional one-byte extension, and fixed six-byte client header. `traits/wrath.rs`
  encrypted writers delegate to `util/trait_helpers/wrath.rs` and public
  wow_srp transforms. The writer's header encryption precedes body serialization;
  local preparation-first behavior protects normal-return cipher atomicity.
- AzerothCore has no client-side server-header reader. No two-source agreement
  is claimed for that receive path; wow_messages and published wow_srp public
  API define the adapter contract, while independent OpenSSL 3.0.13-derived
  `HEADER-CS-*` and `HEADER-SC-*` literals verify ciphertext. No dedicated
  encrypted-header fixture/test was found in the reviewed paths at either pin;
  that gap is recorded, not presented as source-test agreement. No original-client
  capture or native execution is claimed. No unresolved direction/layout
  conflict remains for this crypto/framing slice. AC queue/auth policy and
  wow_messages runtime abstractions are not copied.

## Acceptance evidence and tests

Saved independent vectors: `HEADER-KEY`, `HEADER-CS-PLAIN`, `HEADER-CS-CIPHER`,
`HEADER-SC-PLAIN`, and `HEADER-SC-CIPHER`; details and lengths in
[tests/fixtures/spec_012/README.md](../../tests/fixtures/spec_012/README.md).
Public tests in `tests/spec_012.rs` cover exact encrypt/decrypt bytes in both
roles; sequential client and server progress including small/large/small;
every client split and all extended-server header split positions; untouched
payload; prepared-frame metadata; oversize rejection before crypto advancement;
wrong-direction failure effects; stable sealed bytes across simulated partial
write retries; malformed terminal headers and consumed progress across split
client/extended-server headers; redacted proof mismatch; and arbitrary-input
progress properties.

No fuzz target/infrastructure exists. Arbitrary-input property tests are not
fuzz assurance. No native packet capture/execution is claimed. Run focused
acceptance with `cargo test --test spec_012`; project-wide completion gate is
`make check`.
