# SPEC-003: reviewed native-derived additional literals

Build **12340**, login protocol **8**. All files below are **complete login packets**, except concatenated stream witnesses in SPEC-007. Synthetic, independently assembled from literal words/byte runs; no oracle encoder, client execution or capture used. Each row defines read fields/error and independent write expectation (accepted packets only), exact length, direction and branches. Reject cases must not construct a message.

## Provenance and contract

Mandatory wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6` definitions/codecs/read/write/size/tests and AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32` AuthSession.cpp/AuthCodes.h are compared in [native evidence](../../../docs/evidence/login-native-12340.md) and owning plan. Native executable SHA-256 `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`; original disassembly resolves differences, not supplemental reconstruction. That dossier identifies per-message functions/VAs, missing AC paths, guard defects and structural versus crypto decisions.

Fixed byte runs named in table: A/public key=00..1F; M/M1/M2=20..33; checksum=40..53; salt=20..3F; CRC salt=40..4F. T1 is `22 11 66 55 44 33 A0 A1 A2 A3` then80..93; T2 is `EF BE 04 03 02 01 D0 D1 D2 D3` thenA0..B3. Each key is exactly30 bytes; those are independent field expectations, not host-struct serialization. Native raw results retain all8 bits; catalog labels do not choose unknown tails.

## Explicit fixture selection

| Stable ID | File | Bytes | Boundary, fields / expected failure |
| --- | --- | ---: | --- |
| L003-PROOF-MASK-0 | [proof-mask-0.hex](proof-mask-0.hex) | 135 | C→S01; A00..1F/M1=20..33/checksum40..53; K2 keysT1/T2; mask0; PIN salt60..6F/hash80..93, matrixA0..B3, token41 00 FF length3 when selected; exact135+selected tails. |
| L003-PROOF-MASK-1 | [proof-mask-1.hex](proof-mask-1.hex) | 171 | C→S01; A00..1F/M1=20..33/checksum40..53; K2 keysT1/T2; mask1; PIN salt60..6F/hash80..93, matrixA0..B3, token41 00 FF length3 when selected; exact135+selected tails. |
| L003-PROOF-MASK-2 | [proof-mask-2.hex](proof-mask-2.hex) | 155 | C→S01; A00..1F/M1=20..33/checksum40..53; K2 keysT1/T2; mask2; PIN salt60..6F/hash80..93, matrixA0..B3, token41 00 FF length3 when selected; exact135+selected tails. |
| L003-PROOF-MASK-3 | [proof-mask-3.hex](proof-mask-3.hex) | 191 | C→S01; A00..1F/M1=20..33/checksum40..53; K2 keysT1/T2; mask3; PIN salt60..6F/hash80..93, matrixA0..B3, token41 00 FF length3 when selected; exact135+selected tails. |
| L003-PROOF-MASK-4 | [proof-mask-4.hex](proof-mask-4.hex) | 139 | C→S01; A00..1F/M1=20..33/checksum40..53; K2 keysT1/T2; mask4; PIN salt60..6F/hash80..93, matrixA0..B3, token41 00 FF length3 when selected; exact135+selected tails. |
| L003-PROOF-MASK-5 | [proof-mask-5.hex](proof-mask-5.hex) | 175 | C→S01; A00..1F/M1=20..33/checksum40..53; K2 keysT1/T2; mask5; PIN salt60..6F/hash80..93, matrixA0..B3, token41 00 FF length3 when selected; exact135+selected tails. |
| L003-PROOF-MASK-6 | [proof-mask-6.hex](proof-mask-6.hex) | 159 | C→S01; A00..1F/M1=20..33/checksum40..53; K2 keysT1/T2; mask6; PIN salt60..6F/hash80..93, matrixA0..B3, token41 00 FF length3 when selected; exact135+selected tails. |
| L003-PROOF-MASK-7 | [proof-mask-7.hex](proof-mask-7.hex) | 195 | C→S01; A00..1F/M1=20..33/checksum40..53; K2 keysT1/T2; mask7; PIN salt60..6F/hash80..93, matrixA0..B3, token41 00 FF length3 when selected; exact135+selected tails. |
| L003-PROOF-MIN | [proof-min.hex](proof-min.hex) | 75 | C→S01; same fixed arrays; K0/security0; complete75. |
| L003-PROOF-MAX | [proof-max.hex](proof-max.hex) | 8037 | C→S01; K255/T1 repeated; mask7; standard PIN/matrix; raw token255 bytesFF; complete8037; constructor K256 or token256 fails before mutation. |
| L003-TOKEN-EMPTY | [token-empty.hex](token-empty.hex) | 76 | C→S01; K0,mask4, raw tokenempty; count is octets, not UTF-8 characters; no added NUL. |
| L003-TOKEN-UTF8 | [token-utf8.hex](token-utf8.hex) | 79 | C→S01; K0,mask4, raw tokenc38941; count is octets, not UTF-8 characters; no added NUL. |
| L003-PROOF-UPPER | [proof-upper.hex](proof-upper.hex) | 75 | C→S01; K0, raw extra bitsE0, no known blocks; complete75; preserve mask. |
| L003-KEYS-SHORT | [keys-short.hex](keys-short.hex) | 104 | C→S01; K2 but only30 key bytes available; shared Truncated at74 needed at least61 incl mask, remaining30; reject before key allocation/iteration. |
| L003-TOKEN-SHORT | [token-short.hex](token-short.hex) | 77 | C→S01; token declares3, available1; Truncated at76 needed3 remaining1. |
| L003-SERVER-SUCCESS | [server-success.hex](server-success.hex) | 32 | S→C01 success; M2=20..33; account flags11223344, survey55667788, logon flags99AA; complete32. |
| L003-SERVER-FAIL-01 | [server-fail-01.hex](server-fail-01.hex) | 2 | S→C01; raw result01; no flags/tail; complete2. |
| L003-SERVER-FAIL-03 | [server-fail-03.hex](server-fail-03.hex) | 2 | S→C01; raw result03; no flags/tail; complete2. |
| L003-SERVER-FAIL-04 | [server-fail-04.hex](server-fail-04.hex) | 4 | S→C01; raw result04; selected login flags1234; complete4. |
| L003-SERVER-FAIL-05 | [server-fail-05.hex](server-fail-05.hex) | 2 | S→C01; raw result05; no flags/tail; complete2. |
| L003-SERVER-FAIL-08 | [server-fail-08.hex](server-fail-08.hex) | 2 | S→C01; raw result08; no flags/tail; complete2. |
| L003-SERVER-FAIL-09 | [server-fail-09.hex](server-fail-09.hex) | 2 | S→C01; raw result09; no flags/tail; complete2. |
| L003-SERVER-FAIL-19 | [server-fail-19.hex](server-fail-19.hex) | 2 | S→C01; raw result19; no flags/tail; complete2. |
| L003-SERVER-FAIL-20 | [server-fail-20.hex](server-fail-20.hex) | 2 | S→C01; raw result20; no flags/tail; complete2. |
| L003-SERVER-FAIL-21 | [server-fail-21.hex](server-fail-21.hex) | 2 | S→C01; raw result21; no flags/tail; complete2. |
| L003-SERVER-FAIL-FF | [server-fail-ff.hex](server-fail-ff.hex) | 2 | S→C01; raw resultFF; no flags/tail; complete2. |
| L003-SERVER-FOUR-SHORT | [server-four-short.hex](server-four-short.hex) | 2 | S→C01 result04 selected u16 missing; Truncated at2 needed2 remaining0, unlike other failures. |
| L003-SURVEY-DATA | [survey-data.hex](survey-data.hex) | 12 | C→S04; survey11223344, raw error00, u16 report length4; report bytes00ff4100; complete8+N; no decompression/report interpretation. |
| L003-SURVEY-FAILED | [survey-failed.hex](survey-failed.hex) | 8 | C→S04; survey11223344, raw error01, u16 report length0; report bytes; complete8+N; no decompression/report interpretation. |
| L003-SURVEY-RAW | [survey-raw.hex](survey-raw.hex) | 10 | C→S04; survey11223344, raw errorFE, u16 report length2; report bytesc389; complete8+N; no decompression/report interpretation. |
| L003-SURVEY-MAX | [survey-max.hex](survey-max.hex) | 65543 | C→S04; survey11223344, raw error00, u16 report length65535; report bytesA5 repeated65535; complete8+N; no decompression/report interpretation. |
| L003-SURVEY-SHORT | [survey-short.hex](survey-short.hex) | 9 | C→S04 count2, available1; Truncated at8 needed2 remaining1. |

## Required future public tests

Each accepted packet: read asserts every field; write constructs independent public values and compares this literal; length matches exact bytes. Every strict packet prefix truncates (prefix API reports Incomplete without consumption); appended bytes are trailing in exact mode and excluded from consumed prefix. SPEC-007 concatenations instead assert each documented complete boundary and every split/reinspection. Malformed lengths/constants may reject before full packet exists; never require Incomplete after malformed status is knowable. Constructor max-plus-one cases are constructed values, not invented overflowing wire count octets. Arbitrary bytes plus structured boundary mutations must never panic. Feasibility precedes allocation/loops. Tests choose listed paths explicitly. No loader/codec/test is implemented by these data files; fuzz infrastructure remains absent.
