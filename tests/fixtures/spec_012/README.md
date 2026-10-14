# SPEC-012: independent sequential header-cipher vectors

Status: **independent primitive vectors and public wrapper/framing regressions implemented**.
Build 12340, header bytes only, no payload, login packet or proof. Synthetic
public test key, never an account session. Each direction starts from fresh
state; headers within one direction share continuous cipher progress.

| ID | File | Bytes | Role |
| --- | --- | --- | --- |
| HEADER-KEY | [session-key.hex](session-key.hex) | 40 | public session-key octets 00 through 27, in that byte order |
| HEADER-CS-PLAIN | [client-plain.hex](client-plain.hex) | 18 | three six-byte client headers |
| HEADER-CS-CIPHER | [client-cipher.hex](client-cipher.hex) | 18 | independent expected C→S ciphertext |
| HEADER-SC-PLAIN | [server-plain.hex](server-plain.hex) | 13 | four-/five-/four-byte server headers |
| HEADER-SC-CIPHER | [server-cipher.hex](server-cipher.hex) | 13 | independent expected S→C ciphertext |

Expected raw headers (size includes opcode, not the size field):

| Direction | Header offset | Header bytes | Size | Opcode |
| --- | --- | --- | --- | --- |
| C→S | 0 | 6 | 8 | 000001DC |
| C→S | 6 | 6 | 65535 | 12345678 |
| C→S | 12 | 6 | 4 | FFFFFFFF |
| S→C | 0 | 4 | 4 | 00DD |
| S→C | 4 | 5 | 32768 | 01F4 |
| S→C | 9 | 4 | 2 | 02EE |

These are header-transform vectors, **not typed payload fixtures or complete
native packets**. The client middle case exercises its maximum u16 size; the
server sequence exercises small/extended/small progression. No body octets are
supplied or encrypted. Framing tests must separately supply/validate bodies.

## Independent derivation and reproducibility

A one-time C probe used OpenSSL **3.0.13** public primitives, not wow_srp output:
`HMAC(EVP_sha1(), seed, 16, session_key, 40, ...)`,
`EVP_EncryptInit_ex(..., EVP_rc4(), ...)`,
`EVP_CIPHER_CTX_set_key_length(..., 20)`, key initialization,
`EVP_EncryptUpdate` on 1024 zero octets (discard output), then consecutive
plaintext headers. Both default and legacy OpenSSL providers were loaded.
Compile used `cc -Wall -Wextra -Werror ... -lcrypto`. This is independent fixture
derivation, not a production crypto implementation/dependency or normal gate.

C→S HMAC key seed:
`c2 b3 72 3c c6 ae d9 b5 34 3c 53 ee 2f 43 67 ce`.
Derived 20-byte RC4 key:
`71 9a 8b f1 29 db c2 92 44 79 b6 6c 84 17 3a 29 ef 9b d3 43`.

S→C HMAC key seed:
`cc 98 ae 04 e8 97 ea ca 12 dd c0 93 42 91 53 57`.
Derived 20-byte RC4 key:
`31 6e cb 67 5e 32 6f 11 c2 f4 70 35 f7 56 a7 92 63 81 7b 4a`.

Use all 20 derived bytes: OpenSSL CLI RC4 defaults may otherwise truncate to a
16-byte key. Payload bytes must not advance either stream.

## Published public API closure

A separate temporary Rust probe compiled against crates.io wow_srp **0.7.0**,
default features disabled, `srp-default-math` plus `wrath-header`. It matched
both independent ciphertext sequences, decrypted them, and checked all 14 split
positions of the server sequence. No reference checkout or private constructor
was used. This validates published dependency behavior, not local codec coverage.

Known-key crypto does NOT require a fixed-seed constructor. The public sequence is:

```rust
use wow_srp::normalized_string::NormalizedString;
use wow_srp::wrath_header::ProofSeed;

// Test code; key is HEADER-KEY decoded into [u8; 40].
let username = NormalizedString::new("TEST").unwrap();
let server_seed = ProofSeed::new();
let client_seed = ProofSeed::new();
let client_seed_value = client_seed.seed();
let (proof, client) = client_seed.into_client_header_crypto(
    &username, key, server_seed.seed(),
);
let server = server_seed.into_server_header_crypto(
    &username, key, proof, client_seed_value,
).unwrap();
let (client_encrypt, client_decrypt) = client.split();
let (server_encrypt, server_decrypt) = server.split();
```

Random seeds affect world proof, **not** header keys or ciphertext. Raw public
half `encrypt`/`decrypt` methods accept slices; use them rather than combined
header parsers. Private `from_specific_seed` is still unavailable for fixed
world-proof replay or externally restored seed state. Do not claim state import,
seed selection, arbitrary cipher-state restoration, or deterministic SRP support
from this result. Move existing live halves to transfer ownership; never reset
an established cipher to migrate a connection.

Local acceptance now covers literal encrypt/decrypt in both directions,
sequential progress, every encrypted-header split, unchanged payload, invalid
size before cipher advancement, terminal invalid decrypted headers, stable
sealed bytes across simulated partial-write retries, and redacted proof mismatch.
The independent vectors remain expectations, not round-trip-derived fixtures.

## Source comparison and implementation review

Pins were checked locally before implementation:

- AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`:
  `src/common/Cryptography/Authentication/AuthCrypt.cpp`,
  `AuthCrypt::Init` uses the two listed HMAC-SHA1 seeds and complete session key,
  drops 1024 bytes independently for server-encrypt/client-decrypt; `EncryptSend`
  and `DecryptRecv` advance only supplied header octets.
  `src/server/game/Server/WorldSocket.cpp`, `WorldSocket::Update` creates the
  server header, encrypts exactly its selected four/five-byte width, then copies
  unchanged queued payload; `ReadHandler` accumulates a fixed client header and
  `ReadHeaderHandler` decrypts all six bytes before interpreting size/opcode.
  AC provides no client-side server-header reader; no two-source agreement is
  claimed for that receive path. No dedicated AuthCrypt/WorldSocket unit fixture
  was found in the inspected server paths.
- wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`:
  `wow_world_messages/src/helper/wrath/expected.rs`,
  `expect_server_message_encryption` reads/decrypts four bytes, requests one
  extra byte only for marked extended header, and
  `expect_client_message_encryption` decrypts six bytes. In
  `wow_world_messages/src/traits/wrath.rs`, encrypted client/server writers
  delegate to `src/util/trait_helpers/wrath.rs::{wrath_get_encrypted_client,
  wrath_get_encrypted_server}`, which hand header bytes to published wow_srp
  and leave body writing separate. The trait writer encrypts before its body
  serializer runs; local API instead requires fully prepared frames first so
  any validation/allocation failure precedes irreversible cipher progress. No
  encrypted Wrath wrapper fixture/test was found in the reviewed helper/codec
  tests; checked-in per-message tests cover unencrypted codec paths, not
  ciphertext expectations.
- Published wow_srp 0.7.0, Cargo-locked and verified against registry source:
  `src/wrath_header/mod.rs`, `ProofSeed::{into_client_header_crypto,
  into_server_header_crypto}`, role `split`; `encrypt.rs`/`decrypt.rs` public raw
  transforms and incremental large-server-header API;
  `inner_crypto/mod.rs` HMAC-SHA1 and 1024-byte discard. Fixed 16-byte HMAC
  input key and 40-byte session key satisfy public API contracts. Dependency
  transforms own cipher implementation; local framing owns byte progress,
  safe proof-error mapping, and exact header widths.

Comparison finding: reviewed operational byte order, header-only crypto, role
separation, and 4/5-byte server branch match. AC server code does not establish
client receive behavior; wow_messages and public wow_srp APIs establish the
matching client-side sequence, with independent OpenSSL bytes as acceptance
expectations. AC queue/auth policy and wow_messages async/runtime abstractions
are not copied. No layout/direction dispute remains in this crypto/framing
slice. The missing encrypted tests in reviewed source paths are covered locally
by independent OpenSSL literals and named public adapter regressions, not by
claiming source-test agreement.

## Local implementation and public regressions

`tests/spec_012.rs` exercises public APIs and saved independent bytes:

- `public_crypto_halves_match_independent_client_and_server_vectors` checks
  both literal encrypt/decrypt streams and continuous state.
- `sealing_encrypts_only_prepared_headers_and_preserves_metadata_and_payload`
  checks both roles, small/extended server headers, metadata and untouched body;
  `sealed_frame_bytes_remain_stable_for_partial_write_retries` checks retained
  bytes at simulated partial-write boundaries.
- `preparation_errors_happen_before_header_cipher_progress` proves maximum-plus-one
  rejection leaves both cipher streams at first-vector position.
- `client_header_incremental_splits_consume_no_body_and_decrypt_once` and
  `server_small_and_extended_header_splits_preserve_cipher_progress` cover every
  client split and all six boundaries of extended server header, including
  prefix-then-extension progress.
- `wrong_direction_calls_leave_pending_parser_and_cipher_usable` checks wrong
  API direction leaves both parser and supplied cipher usable;
  `server_cipher_small_large_small_sequence_uses_continuous_state` checks
  small/extended/small parsing; `malformed_decrypted_headers_are_terminal_and_report_consumed_progress`
  checks malformed errors, consumed counts and terminal state across split
  client and extended-server headers.
- `proof_mismatch_is_typed_and_redacted` checks proof error mapping and safe
  diagnostics; `arbitrary_ciphertext_header_input_has_bounded_progress` checks
  arbitrary bytes and consumed-length properties in both directions.

No fuzz target/infrastructure exists. Arbitrary-input property coverage is not
fuzz assurance. No native packet capture or native executable run is claimed.

[Owning plan](../../../.codex/spec-012-implementation-plan.md).
