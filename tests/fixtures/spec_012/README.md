# SPEC-012: independent sequential header-cipher vectors

Status: **reviewed primitive vectors; wrapper/framing tests not implemented**.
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

Required local tests: literal encrypt/decrypt both directions, sequential
progress, every encrypted-header split, unchanged payload, invalid size before
cipher advancement, terminal invalid decrypted header, retained sealed retries,
proof mismatch with redacted error. Only dependency-vector checks ran here.

## Source comparison

- AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`:
  `src/common/Cryptography/Authentication/AuthCrypt.cpp`,
  `AuthCrypt::{Init,EncryptSend,DecryptRecv}`: HMAC-SHA1 seeds above,
  full session-key bytes, RC4-drop1024, independent directions.
  `src/server/game/Server/WorldSocket.cpp`: header-only encryption/decryption.
- wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`:
  `wow_world_messages/src/traits/wrath.rs`, encrypted read/write entry points;
  delegates crypto to wow_srp and separates bodies. No independent expected
  ciphertext is derived from those methods.
- Published wow_srp 0.7.0:
  `src/wrath_header/mod.rs`, ProofSeed public transitions, R/S constants, split;
  `encrypt.rs`, `decrypt.rs`, public raw transforms;
  `inner_crypto/mod.rs`, HMAC-SHA1 and 1024-byte discard.
  Fixed 16-byte HMAC input key satisfies library key-length acceptance;
  arbitrary malformed wire parameters do not enter those constructors.

[Owning plan](../../../.codex/spec-012-implementation-plan.md).
