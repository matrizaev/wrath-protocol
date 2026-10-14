# SPEC-008: reviewed crypto-boundary input literals

Build12340. **Constructor input byte arrays/UTF8 credential bytes, not login packets; no opcode/direction/header.** Each input applies to either role where relevant. Independent synthetic values, no credentials/captures or oracle encoder. [Published API review](../../../docs/evidence/srp-0.7-api.md) identifies exact versions/functions and mandatory oracle comparison. Empty input is a genuine empty file.

| Stable ID | File | Bytes | Expected public boundary behavior |
| --- | --- | ---: | --- |
| C008-GENERATOR | [generator.hex](generator.hex) | 1 | Crypto parameter generator[1]=07 accepted for fixed target; not a packet. |
| C008-PRIME | [prime.hex](prime.hex) | 32 | Fixed-target prime little-endian32; byte equality to published constant. Not a SRP calculation. |
| C008-PUBLIC-ZERO | [public-zero.hex](public-zero.hex) | 32 | PublicKey::from_le_bytes rejects zero via typed InvalidPublicKeyError; no SRP constructor invoked. |
| C008-PUBLIC-PRIME | [public-prime.hex](public-prime.hex) | 32 | PublicKey::from_le_bytes rejects exactlyN via typed InvalidPublicKeyError. |
| C008-PUBLIC-ONE | [public-one.hex](public-one.hex) | 32 | PublicKey::from_le_bytes accepts raw32 bytes, value1; no proof/authentication success claim. |
| C008-PUBLIC-PRIME-PLUS-ONE | [public-prime-plus-one.hex](public-prime-plus-one.hex) | 32 | PublicKey::from_le_bytes accepts N+1; preserves32 raw bytes; do not incorrectly require integer<N. |
| C008-CREDENTIAL-MIXED | [credential-mixed.hex](credential-mixed.hex) | 4 | NormalizedString input ASCII4; expected TEST/54 45 53 54. Explicit crypto normalization, never codec mutation. |
| C008-CREDENTIAL-EMPTY | [credential-empty.hex](credential-empty.hex) | 0 | NormalizedString rejects empty; wrapper InvalidCredential Length for selected field, no raw secret-bearing source. |
| C008-CREDENTIAL-MAX | [credential-max.hex](credential-max.hex) | 16 | NormalizedString accepts16 ASCII bytes61, returns sixteen41 bytes. |
| C008-CREDENTIAL-TOO-LONG | [credential-too-long.hex](credential-too-long.hex) | 17 | NormalizedString rejects17; explicit crypto bound, still structurally valid request name. |
| C008-CREDENTIAL-NUL | [credential-nul.hex](credential-nul.hex) | 3 | NormalizedString rejects controlNUL; same three bytes remain valid UTF8 account in SPEC-001. |
| C008-CREDENTIAL-UTF8 | [credential-utf8.hex](credential-utf8.hex) | 3 | NormalizedString rejects nonASCII ÉA; same bytes remain valid SPEC-001 reconnect account. |

These inputs cover our parameter/public-key/normalization adaptation, not
independent tests of upstream SRP/reconnect algorithms or RNG. User policy trusts
published wow_srp unchanged and accepts documented dependency panics; unavailable
deterministic/fallible RNG hooks are not blockers. Do not patch, hand-write crypto,
catch panics, inject entropy or use private/test-only APIs. Public adapter tests
also cover role flows, proof-error mapping, consuming errors, current reconnect
challenge use after true/false and redacted diagnostics. Do not require random
bytes never repeat or dependency no-panic assurance. Independent wire fixtures
still govern packet/header adaptation. No codecs/tests are implemented by these
files; wire validity and crypto eligibility remain separate.
