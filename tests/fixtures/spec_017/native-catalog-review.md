# SPEC-017 bounded catalog endpoint review

Disposition for each row below: **reviewed catalog-only / nonblocking**.
No payload codec, guessed empty body or opaque typed variant. This is not codec
coverage, native execution or proof of universal nonexistence.

## Pins and scope

wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`; AzerothCore
`015976f5298ad374c4e6f8a8d22665946cb4ec32`. Searches of wowm declarations,
Wrath/shared codecs/helpers/tests and AC game sources find catalog metadata
only for these eight names; no matching body reader/writer/test. AC
`Server/Protocol/Opcodes.h` lines34–37,1214–1215,1298–1299 assign values;
`Opcodes.cpp` lines135–138,1315–1316,1399–1400 register NULL inbound or
server-only metadata. Those absences alone do not establish disposition.

Original Windows x86 build12340 SHA-256
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`;
LLVM18.1.3 full linear .text disassembly SHA-256
`cfb4c98f727135309b699f3a6ac7ffab7e6928a30a3df68b7e3195cf14f23e2a`;
Binana profile `722143ab4d4d007e05ca7e40b5403ceabd7f2cbf`.
Read native cache README/manifest; reran extractor for every SPEC-017 name
with `--all-literals --max-refs 100000`. Handler map, focused immediate/name
indexes, exhaustive literal index and send-call index remain navigation only.

| Opcode / name / catalog direction | Literal hits | Native endpoint decision |
| --- | ---: | --- |
| 0004 CMSG_QUERY_OBJECT_POSITION CS | 33919 | No matching receiver/name route; material word-writer hit is WDB record-kind4, below. |
| 0005 SMSG_QUERY_OBJECT_POSITION SC | 4839 | No receiver; material writer hit is WDB record-kind5, below. Native alias QUERY_OBJ_POSITION changes no endpoint. |
| 0006 CMSG_QUERY_OBJECT_ROTATION CS | 2583 | No receiver/name route or matching literal word-writer candidate. |
| 0007 SMSG_QUERY_OBJECT_ROTATION SC | 1902 | No receiver/name route or matching literal word-writer candidate. Alias QUERY_OBJ_ROTATION changes no endpoint. |
| 04A0 CMSG_SERVER_INFO_QUERY CS | 0 | No receiver/name/sender candidate after common routing review. |
| 04A1 SMSG_SERVER_INFO_RESPONSE SC | 0 | Generic Server symbol overlaps are not opcode dataflow; correlated mirror-image sender is0401. |
| 04F4 CMSG_SERVERINFO CS | 1 | 0091095B is allocator source-line argument, not opcode. |
| 04F5 SMSG_SERVERINFO SC | 1 | 0060CC89 is lookup diagnostic/source-line argument, not opcode. |

## Shared registration, dispatch and indirect routes

Re-read `ClientServices::SetMessageHandler` 006B0B80..006B0BB5: forwards
explicit opcode/callback/context to 00631FA0, no name-based opcode synthesis.
None of these eight has a statically paired registration. Eight initially
unresolved callsites were already instruction-resolved in
[BOOTME review](../spec_016/native-bootme.md#receiver-registration-and-dispatch):
0099,02CB,0360,0436,0209,0120,024E,02E6, not any row here. Re-read lower
registrations 00465153..004651FF and 004D76E0..004D7748: auth/character/
logout and spell opcodes, not these values. `NetClient` zeroes handler array
00631D89..00631D9D; 00631FE0..00632045 reads opcode, dispatches registered
callback or finishes unhandled store. Connection switch00464F50..004650B0
has no branch for these eight. No guessed opposite-direction body follows.

No numeric-opcode command resolver exists in
`ConsoleCommandRegister` 00769100..007691B2: stores supplied name at+14,
callback at+18. `ParseCommand`00768900..007689D5 hashes supplied name;
`ConsoleCommandExecute`007658A0..007659BD invokes that callback. Missing-name
fallback CABA2C and `run` path are resolved in BOOTME dossier, including all42
registration callsites, fourteen-entry table and CVar registration. None is a
query-position/query-rotation/serverinfo or generic packet command. Re-read
CVar handler00767680..00767839: reads/updates CVar and invokes its registered
change callback; does not translate command names into arbitrary world opcodes.
No concrete indirect command route supporting these eight remains identified.

`ClientServices::Send`006B0B50..006B0B79 forwards existing store;
`NetClient::Send`00632B50..00632BFF queues/copies existing bytes or passes
them to connection send. It never synthesizes opcode from mode/state integers.
For example its comparison to5 at00632B56 is connection-state gating, not
SMSG_QUERY_OBJECT_POSITION construction. This resolves transport-context
small-constant hits without treating every size/status/stack operand as opcode.

## Material literal dataflow

Small-integer exhaustive corpus was screened by operand role and proximity to
actual word writer0047B0A0, not by truncating extractor output. Counts by
operand category (arithmetic/other/push/compare/move):
0004=17800/7380/5360/2119/1260;
0005=1242/0/509/2638/450;
0006=1127/17/469/542/428;
0007=747/2/368/483/302. Stack adjustments, strides, shift counts and comparison
thresholds are not first opcode words merely because numerically equal.
A full-text scan of direct0047B0A0 calls, checking last pushed immediate
within30 instructions without intervening call/return, yields exactly two
4..7 candidates. A supplementary scan follows last-pushed registers back to
literal4..7 assignments within60 instructions; no additional candidate.
These are bounded navigation screens, not whole-program constant propagation.

- 0066AA64 → writer0066AA69 writes5 after cache kind/build3034/word/0204.
  0066A9B0..0066AA13 formats path and creates file via00461FA0;
  0066AA7A..0066AA9A extracts store bytes and calls file writer00461B90.
  Remaining loop0066AAA2..0066AB7F packs cached item records through0098DDB0
  into file. Not packet send, not response opcode0005.
- 0066B061 → writer0066B066 writes4 after kind/build3034/word/0150.
  0066AFAD..0066B010 creates file, 0066B077..0066B097 writes header to file;
  0066B09C..0066B17F iterates local records, packer007F7400, file00461B90.
  Not network query0004. No6/7 immediate word-writer candidate.
- 00910941..0091096B passes04F4, source pointer00A97A44, object and zero
  to008CFF30. Full target008CFF30..008CFFE9 decrements allocator accounting,
  frees via configured allocator callback or008CFC10, releases lock, optionally
  repeats on parent allocator. Literal/source-line argument(+10) is not used
  to build bytes or forwarded as opcode; callback gets block and argument+14
  (zero), not04F4. Prior truncated target excerpt was insufficient; full return
  and loop now inspected.
- 0060CC61..0060CCA9 passes04F5 with source pointer00A22CD4 and GUID words
  to004D4DB0..004D4E01. Target uses thread-local object map, calls
  004D4BB0..004D4C1C to find hash-chain record by GUID, tests object-type flag,
  returns object/null. Source-line argument is not a wire field; nested lookup
  has no writer/send/callback. Not server-info message.
- 04A1's36 symbol overlaps contain generic Server token: streaming manifests,
  login/Grunt/SRP server proof, DBC records, UI getters, achievement/chat,
  quest-POI, account-data, bind, mirror-image and server-time functions. Only
  indexed correlated send is00716F66. Full00716F10..00716F96 writes0401
  at00716F26/00716F48, full GUID at00716F5A, sends00716F66. It is not04A1;
  no operand uses04A0/04A1. Names alone are not additional packet endpoints.

## Bounded conclusion and limits

No positive native sender/receiver/body contract for these eight remains after
catalog comparison, registration/dispatch, common indirect command routes,
transport forwarding and material literal-writer review. This satisfies bounded
catalog-only disposition; absence of AC/wowm handlers is corroboration, not sole
reason. Retain catalog directions as metadata, not native packet claims. Exclude
these rows from codec/fixture denominator. 0115 is expressly **not** excluded:
its positive receiver is implemented separately.

Linear disassembly can decode embedded data as instructions. Immediate windows,
register-backtracking screens and symbol indexes cannot prove universal absence
of every computed opcode; this is not a formal whole-program analysis or claim
about debug/custom/other-build clients. No capture is supplied. Reopen any row
on concrete original sender/receiver/body/capture or material computed-opcode
route. No payload fixture is invented for these dispositions.
