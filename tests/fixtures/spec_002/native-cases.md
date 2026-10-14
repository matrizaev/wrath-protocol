# SPEC-002: reviewed native-derived additional literals

Build **12340**, login protocol **8**. All files below are **complete login packets**, except concatenated stream witnesses in SPEC-007. Synthetic, independently assembled from literal words/byte runs; no oracle encoder, client execution or capture used. Each row defines read fields/error and independent write expectation (accepted packets only), exact length, direction and branches. Reject cases must not construct a message.

## Provenance and contract

Mandatory wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6` definitions/codecs/read/write/size/tests and AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32` AuthSession.cpp/AuthCodes.h are compared in [native evidence](../../../docs/evidence/login-native-12340.md) and owning plan. Native executable SHA-256 `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`; original disassembly resolves differences, not supplemental reconstruction. That dossier identifies per-message functions/VAs, missing AC paths, guard defects and structural versus crypto decisions.

Fixed byte runs named in table: A/public key=00..1F; M/M1/M2=20..33; checksum=40..53; salt=20..3F; CRC salt=40..4F. T1 is `22 11 66 55 44 33 A0 A1 A2 A3` then80..93; T2 is `EF BE 04 03 02 01 D0 D1 D2 D3` thenA0..B3. Each key is exactly30 bytes; those are independent field expectations, not host-struct serialization. Native raw results retain all8 bits; catalog labels do not choose unknown tails.

## Explicit fixture selection

| Stable ID | File | Bytes | Boundary, fields / expected failure |
| --- | --- | ---: | --- |
| L002-PARAMS-EMPTY | [params-empty.hex](params-empty.hex) | 86 | S→C00 success; B00..1F, salt20..3F, CRC40..4F; G/P lengths0/0, byte patterns07/89 except standard prime; mask00; preserve upper bits/raw authenticator; tails follow mask-7 pattern. Wire accepted, fixed-target crypto parameter check separate. |
| L002-PARAMS-MAX | [params-max.hex](params-max.hex) | 596 | S→C00 success; B00..1F, salt20..3F, CRC40..4F; G/P lengths255/255, byte patterns07/89 except standard prime; mask00; preserve upper bits/raw authenticator; tails follow mask-7 pattern. Wire accepted, fixed-target crypto parameter check separate. |
| L002-PRIME-33 | [prime-33.hex](prime-33.hex) | 120 | S→C00 success; B00..1F, salt20..3F, CRC40..4F; G/P lengths1/33, byte patterns07/89 except standard prime; mask00; preserve upper bits/raw authenticator; tails follow mask-7 pattern. Wire accepted, fixed-target crypto parameter check separate. |
| L002-SECURITY-UPPER | [security-upper.hex](security-upper.hex) | 119 | S→C00 success; B00..1F, salt20..3F, CRC40..4F; G/P lengths1/32, byte patterns07/89 except standard prime; maskE0; preserve upper bits/raw authenticator; tails follow mask-7 pattern. Wire accepted, fixed-target crypto parameter check separate. |
| L002-SECURITY-ALL-UPPER | [security-all-upper.hex](security-all-upper.hex) | 152 | S→C00 success; B00..1F, salt20..3F, CRC40..4F; G/P lengths1/32, byte patterns07/89 except standard prime; maskFF; preserve upper bits/raw authenticator; tails follow mask-7 pattern. Wire accepted, fixed-target crypto parameter check separate. |
| L002-AUTH-RAW | [auth-raw.hex](auth-raw.hex) | 120 | S→C00 success; B00..1F, salt20..3F, CRC40..4F; G/P lengths1/32, byte patterns07/89 except standard prime; mask04; preserve upper bits/raw authenticator; tails follow mask-7 pattern. Wire accepted, fixed-target crypto parameter check separate. |
| L002-MATRIX-ZERO-COUNT | [matrix-zero-count.hex](matrix-zero-count.hex) | 131 | InvalidMatrixChallengeCount { actual: 0 } at count offset122; no construction |
| L002-MATRIX-MIN | [matrix-min.hex](matrix-min.hex) | 131 | S→C00, standard base as mask-2; matrix width/height/digits0, challenge_count1, seed0; accepted structural minimum count, no application dimension policy. |
| L002-MATRIX-MAX | [matrix-max.hex](matrix-max.hex) | 131 | S→C00, standard base as mask-2; matrix width/height/digits/count255, seedFFFFFFFFFFFFFFFF; accepted structural maximum count, no copied eligibility cap. |
| L002-RESERVED-NONZERO | [reserved-nonzero.hex](reserved-nonzero.hex) | 3 | S→C00/reserved01/result08; InvalidReserved { actual: 1 } at1, before result branch. |
| L002-FAILURE-01 | [failure-01.hex](failure-01.hex) | 3 | S→C00 failure raw result01; complete3; no conditional tail; catalog labels do not select another layout. |
| L002-FAILURE-11 | [failure-11.hex](failure-11.hex) | 3 | S→C00 failure raw result11; complete3; no conditional tail; catalog labels do not select another layout. |
| L002-FAILURE-12 | [failure-12.hex](failure-12.hex) | 3 | S→C00 failure raw result12; complete3; no conditional tail; catalog labels do not select another layout. |
| L002-FAILURE-16 | [failure-16.hex](failure-16.hex) | 3 | S→C00 failure raw result16; complete3; no conditional tail; catalog labels do not select another layout. |
| L002-FAILURE-17 | [failure-17.hex](failure-17.hex) | 3 | S→C00 failure raw result17; complete3; no conditional tail; catalog labels do not select another layout. |
| L002-FAILURE-18 | [failure-18.hex](failure-18.hex) | 3 | S→C00 failure raw result18; complete3; no conditional tail; catalog labels do not select another layout. |
| L002-FAILURE-20 | [failure-20.hex](failure-20.hex) | 3 | S→C00 failure raw result20; complete3; no conditional tail; catalog labels do not select another layout. |
| L002-FAILURE-21 | [failure-21.hex](failure-21.hex) | 3 | S→C00 failure raw result21; complete3; no conditional tail; catalog labels do not select another layout. |
| L002-FAILURE-FF | [failure-ff.hex](failure-ff.hex) | 3 | S→C00 failure raw resultFF; complete3; no conditional tail; catalog labels do not select another layout. |

## Required future public tests

Each accepted packet: read asserts every field; write constructs independent public values and compares this literal; length matches exact bytes. Every strict packet prefix truncates (prefix API reports Incomplete without consumption); appended bytes are trailing in exact mode and excluded from consumed prefix. SPEC-007 concatenations instead assert each documented complete boundary and every split/reinspection. Malformed lengths/constants may reject before full packet exists; never require Incomplete after malformed status is knowable. Constructor max-plus-one cases are constructed values, not invented overflowing wire count octets. Arbitrary bytes plus structured boundary mutations must never panic. Feasibility precedes allocation/loops. Tests choose listed paths explicitly. No loader/codec/test is implemented by these data files; fuzz infrastructure remains absent.
