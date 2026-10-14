# SPEC-005: reviewed native-derived additional literals

Build **12340**, login protocol **8**. All files below are **complete login packets**, except concatenated stream witnesses in SPEC-007. Synthetic, independently assembled from literal words/byte runs; no oracle encoder, client execution or capture used. Each row defines read fields/error and independent write expectation (accepted packets only), exact length, direction and branches. Reject cases must not construct a message.

## Provenance and contract

Mandatory wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6` definitions/codecs/read/write/size/tests and AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32` AuthSession.cpp/AuthCodes.h are compared in [native evidence](../../../docs/evidence/login-native-12340.md) and owning plan. Native executable SHA-256 `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`; original disassembly resolves differences, not supplemental reconstruction. That dossier identifies per-message functions/VAs, missing AC paths, guard defects and structural versus crypto decisions.

Fixed byte runs named in table: A/public key=00..1F; M/M1/M2=20..33; checksum=40..53; salt=20..3F; CRC salt=40..4F. T1 is `22 11 66 55 44 33 A0 A1 A2 A3` then80..93; T2 is `EF BE 04 03 02 01 D0 D1 D2 D3` thenA0..B3. Each key is exactly30 bytes; those are independent field expectations, not host-struct serialization. Native raw results retain all8 bits; catalog labels do not choose unknown tails.

## Explicit fixture selection

| Stable ID | File | Bytes | Boundary, fields / expected failure |
| --- | --- | ---: | --- |
| L005-UNEQUAL-RAW | [unequal-raw.hex](unequal-raw.hex) | 48 | S→C10; header11223344/footerBEEF; R1 typeFE/lockedFE/flagsFB, nameFF41,address31FF, population7FC12345,countFF/categoryFD/IDFC,no build; R2 type0/locked1/flags04,name41,address313A32,population7F800000,count1/category2/ID3,build3.3.5/12340; order preserved. |
| L005-COUNT-MAX | [count-max.hex](count-max.hex) | 65531 | S→C10; header/footer0, body65528, count5460, each record12 allzero bytes: kind/locked/flags0, empty name/address, population bits0, chars/category/ID0, no build. Maximum feasible count floor((65535-8)/12)=5460. |
| L005-COUNT-OVER-FEASIBLE | [count-over-feasible.hex](count-over-feasible.hex) | 65531 | S→C10; otherwise COUNT-MAX but count5461. InfeasibleCount { count:5461, minimum_bytes:65532, remaining:65520 }, before reserve/loop. Constructor5461 empty records instead rejects BodyTooLong actual65540;65536 records rejects TooManyRealms first. |
| L005-COUNT-IMPOSSIBLE | [count-impossible.hex](count-impossible.hex) | 11 | S→C10; count65535/body8 implies insufficient minimum12*count+footer; infeasible before allocating or looping. |
| L005-STRING-MAX | [string-max.hex](string-max.hex) | 533 | S→C10; one realm, name255 bytes41/address255 bytes42; population3F800000, allother scalar0; accepted native string max255 excludingNUL. |
| L005-STRING-TOO-LONG | [string-too-long.hex](string-too-long.hex) | 279 | S→C10; name256 bytes41 beforeNUL; RealmStringTooLong actual256 maximum255; shared WireCString has no global255 cap. |
| L005-STRING-UNTERMINATED | [string-unterminated.hex](string-unterminated.hex) | 17 | S→C10; count1/body14 leaves too few bytes for one minimum12-byte record+footer; infeasible count before string read. |
| L005-BUILD-SHORT | [build-short.hex](build-short.hex) | 31 | S→C10; selected build lacks lastbuild byte inside record; protected footer must not be borrowed as missing build byte; shared Truncated offset25 needed5 remaining4, checking selected build region before reading its components. |
| L005-REQUEST-RAW | [request-raw.hex](request-raw.hex) | 5 | C→S10; raw request11223344 retained; complete5. |
| L005-BODY-TOO-SMALL | [body-too-small.hex](body-too-small.hex) | 10 | S→C10; InvalidBodyLength actual7 minimum8, not incomplete. |
| L005-NAME-UNTERMINATED | [name-unterminated.hex](name-unterminated.hex) | 44 | S→C10; one realm, allscalar header0; selected name/address lacks NUL inside record region excluding footer. MissingTerminator, no borrowing footer as string bytes; sufficient minimum-count feasibility. |
| L005-ADDRESS-UNTERMINATED | [address-unterminated.hex](address-unterminated.hex) | 45 | S→C10; one realm, allscalar header0; selected name/address lacks NUL inside record region excluding footer. MissingTerminator, no borrowing footer as string bytes; sufficient minimum-count feasibility. |
| L005-BODY-MAX | [body-max.hex](body-max.hex) | 65538 | S→C10; body65535/count129; 128 realms{name41*255,address42*241} then one{address42*236}, otherfields0 except population3F800000; footer0010. Total65538. Increasing finaladdress to237 rejects constructor body65536, not string boundary. |
| L005-SIGNED-ZERO | [signed-zero.hex](signed-zero.hex) | 23 | S→C10; one empty-name/address realm with population word80000000; exact read/write retains negative-zero bits. |

## Public test coverage

`tests/spec_005.rs` reads accepted literals into public fields, independently constructs values for exact writes, and checks exact lengths. Every strict prefix of accepted packets is rejected by complete decoders with typed truncation or already-determinable malformed-length errors; SPEC-005 exposes no prefix API. Appended bytes are trailing in exact mode. SPEC-007 concatenations separately assert each documented complete boundary. Constructor max-plus-one cases use constructed values, not overflowing wire count octets. Arbitrary bytes plus structured boundary mutations are covered by property tests; count feasibility precedes allocation/loops. Tests select reviewed fixture paths explicitly. Fuzz infrastructure remains absent.
