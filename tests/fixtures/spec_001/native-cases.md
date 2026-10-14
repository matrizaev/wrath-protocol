# SPEC-001: reviewed native-derived additional literals

Build **12340**, login protocol **8**. All files below are **complete login packets**, except concatenated stream witnesses in SPEC-007. Synthetic, independently assembled from literal words/byte runs; no oracle encoder, client execution or capture used. Each row defines read fields/error and independent write expectation (accepted packets only), exact length, direction and branches. Reject cases must not construct a message.

## Provenance and contract

Mandatory wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6` definitions/codecs/read/write/size/tests and AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32` AuthSession.cpp/AuthCodes.h are compared in [native evidence](../../../docs/evidence/login-native-12340.md) and owning plan. Native executable SHA-256 `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`; original disassembly resolves differences, not supplemental reconstruction. That dossier identifies per-message functions/VAs, missing AC paths, guard defects and structural versus crypto decisions.

Fixed byte runs named in table: A/public key=00..1F; M/M1/M2=20..33; checksum=40..53; salt=20..3F; CRC salt=40..4F. T1 is `22 11 66 55 44 33 A0 A1 A2 A3` then80..93; T2 is `EF BE 04 03 02 01 D0 D1 D2 D3` thenA0..B3. Each key is exactly30 bytes; those are independent field expectations, not host-struct serialization. Native raw results retain all8 bits; catalog labels do not choose unknown tails.

## Explicit fixture selection

| Stable ID | File | Bytes | Boundary, fields / expected failure |
| --- | --- | ---: | --- |
| L001-LOGON-EMPTY | [logon-empty.hex](logon-empty.hex) | 34 | C→S opcode00; account bytes ; metadata same as S001-LOGON-A; complete length34+N. |
| L001-RECONNECT-NUL | [reconnect-nul.hex](reconnect-nul.hex) | 37 | C→S opcode02; account bytes 410042; metadata same as S001-LOGON-A; complete length34+N. |
| L001-LOGON-MAX | [logon-max.hex](logon-max.hex) | 289 | C→S opcode00; account bytes 41 repeated255; metadata same as S001-LOGON-A; complete length34+N. |

## Required future public tests

Each accepted packet: read asserts every field; write constructs independent public values and compares this literal; length matches exact bytes. Every strict packet prefix truncates (prefix API reports Incomplete without consumption); appended bytes are trailing in exact mode and excluded from consumed prefix. SPEC-007 concatenations instead assert each documented complete boundary and every split/reinspection. Malformed lengths/constants may reject before full packet exists; never require Incomplete after malformed status is knowable. Constructor max-plus-one cases are constructed values, not invented overflowing wire count octets. Arbitrary bytes plus structured boundary mutations must never panic. Feasibility precedes allocation/loops. Tests choose listed paths explicitly. No loader/codec/test is implemented by these data files; fuzz infrastructure remains absent.
