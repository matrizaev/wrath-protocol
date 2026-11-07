# SPEC-059 fixtures

Synthetic independent literal bodies for build-12340 SPEC-059 messages, not
packet captures. Hex files contain bodies only, without world frame headers.

| ID | File | Bytes | Expected observation |
| --- | --- | ---: | --- |
| `S059-01CA-CS-SIZED-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `bug-sized-strings.hex` | 16 | Suggestion `0x11223344`; two u32 lengths include final NUL; contents `i` and `x`. |
| `S059-TICKET-MINIMUM`, `S059-0205-CS-EMPTY-CHAT-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `ticket-create-minimum.hex` | 30 | Empty CString, native response value 17, false more-help, zero timestamps, zero expanded chat size and no compressed tail. Also used for exact prepared-body output. |
| `S059-0205-CS-HELP-OCTET-02-{READ,PREFIX,TRAIL}` | `ticket-create-help-octet-02.hex` | 30 | Synthetic noncanonical more-help octet `0x02` decodes as true. |
| `S059-0205-CS-HELP-TRUE-CANONICAL-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `ticket-create-help-true-canonical.hex` | 30 | Independently constructed true value encodes canonical more-help octet `0x01`. |
| `S059-TICKET-EMPTY-CHAT-MISMATCH` | `ticket-create-empty-chat.hex` | 47 | Synthetic malformed case: two timestamps but zero expanded chat size; decoder rejects count/chat mismatch. Not native-shaped. |
| `S059-TICKET-CHAT-WITHOUT-ROWS` | `ticket-create-chat-log-abc.hex` | 44 | Synthetic malformed case: count zero but compressed bytes expand to unterminated `abc`; decoder rejects count/chat mismatch before inflate. Not native-shaped. |
| `S059-TICKET-CHAT-ONE-ROW`, `S059-0205-CS-CHAT-ONE-ROW-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `ticket-create-chat-log-one-row.hex` | 49 | One timestamp (`0x11223344`), count 1, declared size 4, stored-block stream expands to `abc\0`; native-shaped synthetic body, not capture. Also used for exact level-None prepared-body output. |
| `S059-TICKET-CHAT-UNTERMINATED` | `ticket-create-chat-log-unterminated.hex` | 48 | Count 1 and one timestamp, but expansion is unterminated `abc`; malformed CString regression. |
| `S059-TICKET-CHAT-EMPTY-ROW` | `ticket-create-chat-log-empty-with-row.hex` | 46 | Count 1 with one timestamp, but expanded CString is empty; native-shape invariant regression. |
| `S059-TICKET-CHAT-TRAILING-DATA` | `ticket-create-chat-log-trailing-data.hex` | 50 | Count 1 and one timestamp; expansion is `abc\0X`, rejected for bytes after nested CString. |
| `S059-0206-SC-RESPONSE-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `ticket-create-response.hex` | 4 | Raw response `0x11223344`. |
| `S059-0206-SC-RESPONSE-UNKNOWN` | `ticket-create-response-unknown.hex` | 4 | Preserve unknown response `u32::MAX`. |
| `S059-0207-CS-UPDATE-TEXT-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `ticket-update-text.hex` | 2 | Raw CString `u`. |
| `S059-0208-SC-RESPONSE-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `ticket-update-response.hex` | 4 | Raw response `0x11223344`. |
| `S059-0208-SC-RESPONSE-UNKNOWN` | `ticket-update-response-unknown.hex` | 4 | Preserve unknown response `u32::MAX`. |
| `S059-0211-CS-EMPTY-{READ,WRITE,LENGTH,TRAIL}` | `ticket-get-empty.hex` | 0 | Native opcode-only get-ticket request. |
| `S059-0212-SC-DEFAULT-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `ticket-get-status-zero.hex` | 4 | Status zero, no status-selected tail. |
| `S059-0212-SC-UNKNOWN-STATUS-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `ticket-get-status-unknown.hex` | 4 | Preserve unknown status `0xAABBCCDD`; no tail. |
| `S059-0212-SC-HAS-TEXT-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `ticket-get-status-text.hex` | 25 | Status 6 selects id, CString, raw flag, three float words, escalation octet, and raw read-by-GM octet. |
| `S059-0217-CS-EMPTY-{READ,WRITE,LENGTH,TRAIL}` | `ticket-delete-empty.hex` | 0 | Native opcode-only delete-ticket request. |
| `S059-0218-SC-RESPONSE-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `ticket-delete-response.hex` | 4 | Raw response `9`. |
| `S059-0218-SC-RESPONSE-UNKNOWN` | `ticket-delete-response-unknown.hex` | 4 | Preserve unknown response `u32::MAX`. |
| `S059-021A-CS-EMPTY-{READ,WRITE,LENGTH,TRAIL}` | `ticket-system-status-empty.hex` | 0 | Native opcode-only system-status request. |
| `S059-021B-SC-STATUS-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `ticket-system-status-response.hex` | 4 | Raw status word `0x11223344`. |
| `S059-021B-SC-STATUS-UNKNOWN` | `ticket-system-status-unknown.hex` | 4 | Preserve unknown status `u32::MAX`. |
| `S059-0328-SC-STATUS-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `ticket-status-update.hex` | 4 | Raw status word `4`. |
| `S059-0328-SC-STATUS-UNKNOWN` | `ticket-status-update-unknown.hex` | 4 | Preserve unknown status `u32::MAX`. |
| `S059-032A-CS-ZERO-ANSWERS-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `survey-zero-answers.hex` | 10 | Survey ID, zero sentinel, final comment CString. |
| `S059-032A-CS-EARLY-SENTINEL-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `survey-one-answer.hex` | 17 | One question/answer/CString record, zero sentinel, final CString. |
| `S059-032A-CS-TEN-QUESTIONS-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `survey-ten-answers.hex` | 66 | Ten records terminate at native count limit without sentinel, followed by final CString. |
| `S059-03C7-CS-MAIL-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `complain-mail.hex` | 21 | Selector 0 mail complaint; full offender GUID and all mail-tail words. |
| `S059-03C7-CS-CHAT-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `complain-chat.hex` | 27 | Selector 1 chat complaint; raw fields and description CString. |
| `S059-03C8-SC-RESULT-REASON-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `complain-result.hex` | 2 | Preserve result `0x7F` and reason `0xFE` as separate raw octets. |
| `S059-0446-CS-THREE-U64-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `calendar-complain.hex` | 24 | Three full little-endian u64 values. |
| `S059-04EE-SC-EMPTY-{READ,WRITE,LENGTH,TRAIL}` | `gmresponse-db-error-empty.hex` | 0 | Active native DB-error handler has no body-field reads; EOF policy remains untraced. |
| `S059-04EF-SC-FIVE-STRINGS-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `gmresponse-received.hex` | 19 | Two raw u32 IDs and five CStrings. |
| `S059-04EF-SC-MESSAGE-MAX-PLUS-ONE-BOUNDARY` | generated test input | 2,009 | Two IDs followed by 2,000 `x` bytes and NUL; decoder reports missing terminator at message offset 8, enforcing 1,999-byte maximum. |
| `S059-04EF-SC-RESPONSE-0-MAX-PLUS-ONE-BOUNDARY` | generated test input | 4,011 | Valid IDs/message, then 4,000 `x` bytes and NUL; decoder reports missing terminator at response-0 offset 10. |
| `S059-04EF-SC-RESPONSE-1-MAX-PLUS-ONE-BOUNDARY` | generated test input | 4,012 | Valid IDs/message/response 0, then 4,000 `x` bytes and NUL; decoder reports missing terminator at response-1 offset 11. |
| `S059-04EF-SC-RESPONSE-2-MAX-PLUS-ONE-BOUNDARY` | generated test input | 4,013 | Valid IDs/message/responses 0–1, then 4,000 `x` bytes and NUL; decoder reports missing terminator at response-2 offset 12. |
| `S059-04EF-SC-RESPONSE-3-MAX-PLUS-ONE-BOUNDARY` | generated test input | 4,014 | Valid IDs/message/responses 0–2, then 4,000 `x` bytes and NUL; decoder reports missing terminator at response-3 offset 13. |
| `S059-04EF-SC-ALL-STRINGS-MAX-BOUNDARY` | generated test input | 18,008 | Message has 1,999 content bytes; each of four responses has 3,999; all five terminate and decode successfully. |
| `S059-04EF-SC-MESSAGE-MISSING-NUL-READ` | generated test input | 10 | Two IDs then `M x`, ending at message field; missing terminator at offset 8. |
| `S059-04EF-SC-RESPONSE-0-MISSING-NUL-READ` | generated test input | 12 | Valid IDs/message then `A B`, ending at response 0; missing terminator at offset 10. |
| `S059-04EF-SC-RESPONSE-1-MISSING-NUL-READ` | generated test input | 13 | Valid IDs/message/empty response 0 then `A B`, ending at response 1; missing terminator at offset 11. |
| `S059-04EF-SC-RESPONSE-2-MISSING-NUL-READ` | generated test input | 14 | Valid IDs/message/empty responses 0–1 then `A B`, ending at response 2; missing terminator at offset 12. |
| `S059-04EF-SC-RESPONSE-3-MISSING-NUL-READ` | generated test input | 15 | Valid IDs/message/empty responses 0–2 then `A B`, ending at response 3; missing terminator at offset 13. |
| `S059-04F0-CS-EMPTY-{READ,WRITE,LENGTH,TRAIL}` | `gmresponse-resolve-empty.hex` | 0 | Active native resolve handler consumes opcode only; EOF policy remains untraced. |
| `S059-04F1-SC-ZERO-BOUNDARY` | `gmresponse-status-zero.hex` | 1 | Preserve raw zero octet and encode exactly zero. |
| `S059-04F1-SC-ONE-BOUNDARY` | `gmresponse-status-one.hex` | 1 | Preserve raw one octet and encode exactly one. |
| `S059-04F1-SC-RAW-STATUS-{READ,WRITE,LENGTH,PREFIX,TRAIL}`, `S059-04F1-SC-NONCANONICAL-UNKNOWN` | `gmresponse-status-raw.hex` | 1 | Preserve raw noncanonical octet `0xFE`. |
| `S059-0502-CS-RAW-LAG-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `gm-report-lag.hex` | 20 | Two raw u32 words and three exact binary32 bit patterns, including NaN payload. |

## Native/source comparison

Native image: build 12340 PE SHA-256
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.
Cached complete `.text` disassembly at
`.upstream/native-12340/client-12340.text.disassembly.txt`, generated by LLVM
objdump 18.1.3, SHA-256
`cfb4c98f727135309b699f3a6ac7ffab7e6928a30a3df68b7e3195cf14f23e2a`.

Instruction review of `CGGMTicketInfo__CreateTicket`
(`0x005AC8F0–0x005ACB49`): pinned Binana profile revision
`722143ab4d4d007e05ca7e40b5403ceabd7f2cbf`,
`binana-profile/symbol/datastore/func.sym`, names `0x0047B0A0` as `Put(u32)`,
`0x0047AFE0` as `Put(u8)`, and `0x0047B160` as `Put(f32)`. Native calls
`Put(f32)` for the three position values; after message, callsite `0x005AC9DE`
uses `Put(u32)` for response value `1` or `17`, then `0x005AC9ED` uses `Put(u8)`
for more-help. `0x005ACA50` writes timestamp count. The same nonempty chat rows determine
that count, timestamp entries, and appended log text. For nonempty chat, sender
compresses `strlen + 1`, including final NUL. Empty chat text takes
`0x005ACA9F–0x005ACAAA`, writes expanded size zero through `Put(u32)` at
`0x005ACAA5`, then jumps past compression/data to send at `0x005ACB15`. This
proves zero-size/no-stream sender output, not arbitrary tail acceptance. The
empty-message, zero-count body minimum is 30 bytes. Native sender function
contains no overall 10,240-byte body check; that does not establish client-side
limits or server acceptance.

Pinned AzerothCore revision `015976f5298ad374c4e6f8a8d22665946cb4ec32`,
`src/server/game/Handlers/TicketHandler.cpp::HandleGMTicketCreateOpcode:51–75`,
reads `uint32 needResponse`, `bool needMoreHelp`, u32 count/timestamps and u32
expanded size, without an overall 10,240-byte body guard. It inflates only when
count and size are both nonzero, then reads expanded chat as CString. Its
conditional `< 0xFFFF` check applies only to declared decompressed chat size.
This is fallback server-source evidence, not native-client proof, and agrees
with native widths. Pinned wow_messages revision
`c649e09477528a36472f8c05baff60c0fc7db4d6` declares both response fields as
`Bool<u8>`; its first field is contradicted by native and AzerothCore.

The caller-selected decompression output limit is resource policy, not a native
wire-size limit. `CmsgGmTicketCreate` requires timestamp/chat presence to agree
and parses expanded bytes as exactly one nonempty raw CString. Public tests cover
independent exact read/write bytes, level-None compression output, every strict
prefix of the valid minimum, one-row, noncanonical-boolean, and canonical-true
bodies (plus the malformed count/chat fixture), malformed string/zlib cases,
output-limit exhaustion, constructor invariants, nonzero boolean decoding, and
canonical boolean encoding. Static disassembly establishes sender output shape, not server acceptance of arbitrary
tails or packet captures. All 21 admitted SPEC-059 directions now have typed
codecs, with independent bodies and focused public tests indexed above. The five catalog-only rows remain codec-free and have bounded
`ReviewedCatalogOnly` dispositions in SPEC-068. All fixture bytes are synthetic; no packet capture or fuzz
assurance is claimed. Per-row source decisions and trace limits are recorded in
[the approved implementation plan, §3](../../../.codex/spec-059-implementation-plan.md#3-frozen-wire-contracts-and-source-adjudication).
