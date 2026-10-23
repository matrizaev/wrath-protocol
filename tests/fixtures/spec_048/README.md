# SPEC-048 petition and tabard body fixtures

All 26 `.hex` files are independently specified synthetic build-12340 body literals, not captures or output from a reference/local codec. Scalar fields are little-endian; GUIDs are full 8-byte values. Field expectations, native traces, pinned-source comparisons, and limits are in [native-review.md](native-review.md). Tests use public codecs through `tests/spec_048.rs`.

| Fixture | Bytes | Opcode / direction | Stable assertion ID stem | Branch and purpose |
|---|---:|---|---|---|
| `cmsg-showlist.hex` | 8 | `0x01BB` C→S | `S048-01BB-CS-SHOWLIST` | One full NPC GUID. |
| `smsg-showlist-empty.hex` | 9 | `0x01BC` S→C | `S048-01BC-SC-SHOWLIST-EMPTY` | Full NPC GUID and zero `u8` entries. |
| `smsg-showlist-two.hex` | 57 | `0x01BC` S→C | `S048-01BC-SC-SHOWLIST-TWO` | Two unequal six-`u32` records. |
| `smsg-showlist-maximum-10.hex` | 249 | `0x01BC` S→C | `S048-01BC-SC-SHOWLIST-MAX-10` | Ten zero-valued records; maximum safely consumed by the native client's fixed array. |
| `smsg-showlist-count-11.hex` | 273 | `0x01BC` S→C | `S048-01BC-SC-SHOWLIST-COUNT-11` | Eleven complete records; `OutOfRange { actual: 11, maximum: 10 }` before native receiver could overrun its array. |
| `cmsg-petition-buy.hex` | 104 | `0x01BD` C→S | `S048-01BD-CS-BUY-RECORD` | NPC GUID and petition record with asymmetric numeric values and ten distinct-position C strings. |
| `cmsg-petition-buy-empty-record.hex` | 82 | `0x01BD` C→S | `S048-01BD-CS-BUY-EMPTY-STRINGS` | Minimum native record: all ten strings empty. |
| `cmsg-show-signatures.hex` | 8 | `0x01BE` C→S | `S048-01BE-CS-SHOW-SIGNATURES` | Full charter-item GUID. |
| `smsg-signatures-empty.hex` | 21 | `0x01BF` S→C | `S048-01BF-SC-SIGNATURES-EMPTY` | Full item/owner GUIDs, petition ID, zero `u8` count. |
| `smsg-signatures-two.hex` | 45 | `0x01BF` S→C | `S048-01BF-SC-SIGNATURES-TWO` | Two unequal full-GUID plus raw-`u32` records. |
| `smsg-signatures-maximum-255.hex` | 3,081 | `0x01BF` S→C | `S048-01BF-SC-SIGNATURES-MAX-255` | Maximum `u8` count; 255 independently specified GUID/word records with distinct low-byte values. |
| `cmsg-petition-sign.hex` | 9 | `0x01C0` C→S | `S048-01C0-CS-SIGN-RAW-SLOT` | Full charter GUID and noncanonical raw slot octet `0x7F`. |
| `smsg-sign-results.hex` | 20 | `0x01C1` S→C | `S048-01C1-SC-SIGN-UNKNOWN-RESULT` | Full charter/signer GUIDs and unrecognized raw result word. |
| `msg-petition-decline.hex` | 8 | `0x01C2` C↔S | `S048-01C2-MSG-DECLINE` | Same exact full-GUID layout in both directions. |
| `cmsg-offer-petition.hex` | 20 | `0x01C3` C→S | `S048-01C3-CS-OFFER-RAW-WORD` | Raw leading word and unequal petition/target GUIDs. |
| `cmsg-turn-in-guild.hex` | 8 | `0x01C4` C→S | `S048-01C4-CS-TURN-IN-GUID-ONLY` | Native GUID-only form. |
| `cmsg-turn-in-emblem.hex` | 28 | `0x01C4` C→S | `S048-01C4-CS-TURN-IN-EMBLEM` | GUID plus five unequal raw emblem words. |
| `cmsg-turn-in-sentinel.hex` | 28 | `0x01C4` C→S | `S048-01C4-CS-TURN-IN-SENTINELS` | GUID plus five ordinary `0xFFFFFFFF` words. |
| `smsg-turn-in-results.hex` | 4 | `0x01C5` S→C | `S048-01C5-SC-TURN-IN-UNKNOWN-RESULT` | Raw result word outside common enum set. |
| `cmsg-petition-query.hex` | 12 | `0x01C6` C→S | `S048-01C6-CS-QUERY-RAW-KEY` | Raw petition-cache key and full requester/item GUID. |
| `smsg-petition-query-response.hex` | 96 | `0x01C7` S→C | `S048-01C7-SC-QUERY-CHOICE-STRINGS` | Complete record, including nonempty separated choice strings and raw charter type. |
| `smsg-petition-query-response-empty-record.hex` | 74 | `0x01C7` S→C | `S048-01C7-SC-QUERY-MINIMUM` | Minimum native record with every CString empty. |
| `smsg-petition-query-response-max-strings.hex` | 5,054 | `0x01C7` S→C | `S048-01C7-SC-QUERY-CSTRING-CAPACITY-MAX` | Independently specified record with 255/4095/63-byte title/body/choice contents and all ten nonempty choices. |
| `msg-tabard-activate.hex` | 8 | `0x01F2` C↔S | `S048-01F2-MSG-TABARD-ACTIVATE` | Same full-vendor-GUID layout in both directions. |
| `msg-petition-rename.hex` | 19 | `0x02C1` C↔S | `S048-02C1-MSG-RENAME-RAW-BYTES` | Petition GUID plus NUL-terminated non-UTF-8 name bytes. |
| `smsg-offer-petition-error.hex` | 8 | `0x038F` S→C | `S048-038F-SC-OFFER-ERROR-GUID` | Native registered handler's full GUID body. |

The 255-signature fixture has prefix item GUID `0x0102030405060708`, owner GUID `0x1112131415161718`, petition ID `0x21222324`, and count `0xFF`; for entry index `i` from 0 through 254, signer GUID is `0x3132333435363700 | i` and raw word is `0xA1B2C300 | i`. Its checked-in bytes are literal hex, and test-side values are constructed independently from these field values, never from decoder output. For every valid nonempty fixture, tests compare independent public-field expectations, separately constructed write values, exact body lengths, every strict prefix, and a forbidden trailing byte. The count-11 showlist fixture is an independent malformed regression: its declared count exceeds the native client's ten-record destination before body feasibility is considered. The 8-byte GUID-only prefix of the 28-byte turn-in form is separately tested as another valid native layout. Both empty and populated counted bodies reject suffixes. Showlist tests accept ten entries (249-byte body), reject count 11 during construction and decoding, and reject the over-limit count before checking available entry bytes; signature tests use an independent 3,081-byte maximum-count literal for exact decode, separately constructed encode, and length checks, cover every strict prefix/suffix, and reject construction at 256. Both count maxima are covered without allocation proportional to an invalid showlist count. Petition record boundary tests use independent empty, populated, and 5,054-byte maximum-capacity query-response literals; they cover native NUL-inclusive title/body/choice capacities (256/4096/64) and maximum-plus-one cases. Separate exact-byte rename boundary regressions (`S048-02C1-RENAME-95`, `S048-02C1-RENAME-96`) cover 95-byte names fitting the native 96-byte local buffer and 96-byte names retained by the codec despite native no-action behavior. Arbitrary-input `proptest` checks all 16 payload types; every success re-encodes byte-identically and reports full input length.

The 26 literals are not native captures, server-produced packets, or proof of native EOF behavior. Complete-body APIs reject trailing bytes as library policy.