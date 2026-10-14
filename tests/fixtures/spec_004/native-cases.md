# SPEC-004: reviewed native-derived additional literals

Build **12340**, login protocol **8**. All files below are **complete login packets**, except concatenated stream witnesses in SPEC-007. Synthetic, independently assembled from literal words/byte runs; no oracle encoder, client execution or capture used. Each row defines read fields/error and independent write expectation (accepted packets only), exact length, direction and branches. Reject cases must not construct a message.

## Provenance and contract

Mandatory wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6` definitions/codecs/read/write/size/tests and AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32` AuthSession.cpp/AuthCodes.h are compared in [native evidence](../../../docs/evidence/login-native-12340.md) and owning plan. Native executable SHA-256 `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`; original disassembly resolves differences, not supplemental reconstruction. That dossier identifies per-message functions/VAs, missing AC paths, guard defects and structural versus crypto decisions.

Fixed byte runs named in table: A/public key=00..1F; M/M1/M2=20..33; checksum=40..53; salt=20..3F; CRC salt=40..4F. T1 is `22 11 66 55 44 33 A0 A1 A2 A3` then80..93; T2 is `EF BE 04 03 02 01 D0 D1 D2 D3` thenA0..B3. Each key is exactly30 bytes; those are independent field expectations, not host-struct serialization. Native raw results retain all8 bits; catalog labels do not choose unknown tails.

## Explicit fixture selection

| Stable ID | File | Bytes | Boundary, fields / expected failure |
| --- | --- | ---: | --- |
| L004-CHALLENGE-SUCCESS | [challenge-success.hex](challenge-success.hex) | 34 | S→C02 success; challenge10..1F, checksum salt30..3F; complete34. |
| L004-CHALLENGE-FAIL-03 | [challenge-fail-03.hex](challenge-fail-03.hex) | 2 | S→C02 failure raw result03; complete2, no tail. |
| L004-CHALLENGE-FAIL-09 | [challenge-fail-09.hex](challenge-fail-09.hex) | 2 | S→C02 failure raw result09; complete2, no tail. |
| L004-CHALLENGE-FAIL-19 | [challenge-fail-19.hex](challenge-fail-19.hex) | 2 | S→C02 failure raw result19; complete2, no tail. |
| L004-CHALLENGE-FAIL-FF | [challenge-fail-ff.hex](challenge-fail-ff.hex) | 2 | S→C02 failure raw resultFF; complete2, no tail. |
| L004-PROOF-ZERO | [proof-zero.hex](proof-zero.hex) | 58 | C→S03; challenge10..1F, proof20..33, checksum40..53, K0; keysT1/T2 or T1 repeated for max; complete58+30*K. |
| L004-PROOF-TWO | [proof-two.hex](proof-two.hex) | 118 | C→S03; challenge10..1F, proof20..33, checksum40..53, K2; keysT1/T2 or T1 repeated for max; complete58+30*K. |
| L004-PROOF-MAX | [proof-max.hex](proof-max.hex) | 7708 | C→S03; challenge10..1F, proof20..33, checksum40..53, K255; keysT1/T2 or T1 repeated for max; complete58+30*K. |
| L004-PROOF-KEYS-SHORT | [proof-keys-short.hex](proof-keys-short.hex) | 88 | C→S03 K2, onlyone key; Truncated at58 needed60 remaining30 before allocate/iterate. |
| L004-SERVER-SUCCESS | [server-success.hex](server-success.hex) | 4 | S→C03 success flagsABCD; complete4; no M2. |
| L004-SERVER-FAIL-03 | [server-fail-03.hex](server-fail-03.hex) | 2 | S→C03 raw failure03; complete2, even result04; no flags. |
| L004-SERVER-FAIL-04 | [server-fail-04.hex](server-fail-04.hex) | 2 | S→C03 raw failure04; complete2, even result04; no flags. |
| L004-SERVER-FAIL-09 | [server-fail-09.hex](server-fail-09.hex) | 2 | S→C03 raw failure09; complete2, even result04; no flags. |
| L004-SERVER-FAIL-19 | [server-fail-19.hex](server-fail-19.hex) | 2 | S→C03 raw failure19; complete2, even result04; no flags. |
| L004-SERVER-FAIL-FF | [server-fail-ff.hex](server-fail-ff.hex) | 2 | S→C03 raw failureFF; complete2, even result04; no flags. |
| L004-SERVER-SUCCESS-SHORT | [server-success-short.hex](server-success-short.hex) | 2 | S→C03 success requires u16; Truncated at2 needed2 remaining0. |

## Required future public tests

Each accepted packet: read asserts every field; write constructs independent public values and compares this literal; length matches exact bytes. Every strict packet prefix truncates (prefix API reports Incomplete without consumption); appended bytes are trailing in exact mode and excluded from consumed prefix. SPEC-007 concatenations instead assert each documented complete boundary and every split/reinspection. Malformed lengths/constants may reject before full packet exists; never require Incomplete after malformed status is knowable. Constructor max-plus-one cases are constructed values, not invented overflowing wire count octets. Arbitrary bytes plus structured boundary mutations must never panic. Feasibility precedes allocation/loops. Tests choose listed paths explicitly. No loader/codec/test is implemented by these data files; fuzz infrastructure remains absent.
