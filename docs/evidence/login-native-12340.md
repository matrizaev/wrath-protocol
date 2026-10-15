# Build-12340 native login evidence

## Artifact identity and reproducibility

Original Windows x86 `WoW.exe`, **7,704,216 bytes**, SHA-256:

```text
aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8
```

Locally hashed bytes exactly match binana sample ID at revision
`722143ab4d4d007e05ca7e40b5403ceabd7f2cbf`, profile
`3.3.5a-windows-386`. PE32/i386, image base 00400000; .text VA00401000,
file offset00000400. No executable was run, patched or added to this repository.

Retrieved only ZIP member `WoW.exe` from Internet Archive item
[`WoW_3.3.5-12340`](https://archive.org/details/WoW_3.3.5-12340),
`3.3.5-12340_Common.zip` (15,084,499,971 bytes). HTTP Range reads retrieved
ZIP64 directory and member, not the complete archive. Member local header at
15080903061, compressed data at15080903098, compressed length3575339. ZIP CRC
was verified by Python zipfile; SHA-256 matched independently afterward.
Earlier IPFS failures are not current artifact blockers.

Reproduce static inspection with GNU objdump, for example:

```sh
sha256sum /path/to/WoW.exe
objdump -d -Mintel --start-address=0x8cc7a0 --stop-address=0x8cc978 /path/to/WoW.exe
```

Normal builds/tests do not need executable, disassembler, archive service or
reference repositories. Addresses below are **inspected instructions**, not
merely symbol locators. Symbol names come from pinned binana; instruction bytes
come from identity-verified original executable. No capture/native execution
claim is made. Independent protocol fixtures remain synthetic.

## Full local disassembly cache

Searchable build-12340 `.text` disassembly and protocol-message extraction
indexes are cached locally under `.upstream/native-12340/` (gitignored; not
shipped or tracked). Start at its [README](../../.upstream/native-12340/README.md)
and [manifest](../../.upstream/native-12340/manifest.json). Cache includes
plain and compressed full `.text`, handler/send callsite indexes, a focused
transport-symbol opcode index (2,246 rows/142 opcodes), exact-token function-name
candidates, and exhaustive literal fallback (299,996 rows). Default query helper
uses focused indexes; raw fallback is opt-in. Verify local artifacts with
`sha256sum -c .upstream/native-12340/SHA256SUMS`. The
original executable is not copied into this cache; its SHA-256 remains recorded
above. Index matches are candidate references, not wire-contract proof.

Mandatory comparison pins remain wow_messages
`c649e09477528a36472f8c05baff60c0fc7db4d6` and AzerothCore
`015976f5298ad374c4e6f8a8d22665946cb4ec32`.

## Shared native scalar/region helpers

Inspected CDataStore functions used by these native login paths:

| VA | Effect |
| --- | --- |
| 0047B340 | reads u8, increments position1 |
| 0047B380 | reads little-endian u16, increments position2 |
| 0047B3C0 | reads little-endian u32, increments position4 |
| 0047B400 | reads little-endian u64, increments position8 |
| 0047B440 | reads f32 word, increments position4 |
| 0047B480 | NUL string, caller-supplied destination capacity; reaching capacity without NUL invalidates position |
| 0047B560 | copies exactly specified byte count, advances that count |
| 0047B6B0 | obtains in-situ byte span, advances specified count |
| 0047AFE0 | writes u8 |
| 0047B040 | writes u16 |
| 0047B0A0 | writes u32 |
| 0047B100 | writes u64 |
| 0047B1C0 / 0047B280 | writes specified raw byte count |
| 008CBBF0 | remaining-byte feasibility, no length-field interpretation |

E.g. B340 instructions B346..B366 request one byte and increment position1;
B380 uses two-byte mov and position+2; B6B0 adds requested count to position.
Never infer field widths merely from reconstructed source variable types.

## Challenge requests — SPEC-001

`PackLogon` 008CCE00..008CCEDB writes placeholder u16 body size, game u32,
three version octets, build u16, platform/OS/locale/timezone/IP u32 words,
u8 account byte count, then exactly that many bytes; backfills size at
008CCEBB..008CCECD. Native new/stored-session wrappers prepend opcode and
protocol byte; account UI normalization is not decoder behavior.

The reviewed structural request contract remains body30+N, complete34+N.
Fixed target/version validation and UTF-8 account ownership follow SPEC-001;
raw platform/OS/locale/timezone/IP and account case are not rewritten.

## Server logon challenge — SPEC-002

`CmdAuthLogonChallenge` **008CC3E0..008CC794**:

- C411 reads reserved octet; C416..C426 rejects nonzero immediately.
- C430 reads result; C435 branches on zero. Nonzero branch C725..C791
  reads no further wire field. Values >=21h are mapped to FF for callback
  reporting, **not** given another wire layout. Preserve raw result octet.
- C458..C4DC reads B[32], u8 G length/G bytes, u8 P length/P bytes,
  salt[32], version/CRC challenge[16]. Parsing uses unsigned byte lengths.
- C4FB reads security mask. Independent tests `a8 01` atC505,
  `a8 02` atC53E, `a8 04` atC5B0 establish all eight combinations.
- Bit01: u32 grid seed +16 salt bytes (C523..C536), total20.
- Bit02: four u8 fields then u64 seed (C568..C59A), total12.
  C5A6..C5AA returns corrupt for selected challenge count0. This is a native
  packet-reader validity check, not an account eligibility rule.
- Bit04: one raw required octet (C5D3..C5D9). Other mask bits are not tested
  and select no bytes. Preserve all high bits; do not invent unknown tails.
- Native SRP calculation is a **later** call atC644. Its 009A8476..009A84D2
  checks nonnull parameters, G/P/salt lengths1..32, public key minimum32;
  those crypto preconditions do not change packet prefix widths/boundaries.
  SPEC-008 accepts reviewed fixed g=7/N[32], separately from raw wire arrays.

Complete failure length3; success86+G+P+20*PIN+12*MATRIX+AUTH. Native operational
result19h is therefore an ordinary three-byte failure, omitted by gtker's
closed result enum. Raw results0..FF have a fully determined layout.

## Client proofs — SPEC-003 and SPEC-004

`ProveVersion` **008CE720..008CED10**, inspected both branches:

- Logon branch E7AE..E843: opcode01, A[32], M1[20], checksum[20], u8 key count.
- E850..E90C: for each key, u16, u32, four raw bytes, 20 proof bytes.
  Native in-memory stride32 is **not** wire length; emitted record is30.
- E914..EA12: derive independent security bits from PIN/matrix/token choices;
  write mask, selected PIN16+20, matrix20, token u8 byte length + raw bytes.
  Token length comes from strlen of UI buffer; no terminator is emitted.
  Native UI token storage16 is not an extra byte-prefix width restriction
  on structural representations. Fixed byte count does not require UTF-8.
- Reconnect branch EA6F..EB65: opcode03, challenge[16], proof[20], checksum[20],
  u8 key count. **EB77..EC30 emits the same 30-byte key records**.
  Therefore reconnect complete length is **58+30*K**, not universally58.
  AC's fixed zero-key reader and gtker's constant-zero declaration omit that
  native nonzero branch; never discard a nonzero count or invent another tail.

## Server logon proof — SPEC-003

`CmdAuthLogonProof` **008CC7A0..008CC978** settles result-specific boundaries:

- C7CF reads result. Result0 reads M2[20], account flags u32, survey ID u32,
  logon flags u16 (C7FA..C842): complete32 bytes including opcode/result.
- Nonzero branch C8D9 has **`cmp al,04; jne C90A`** (`3c 04 75 2d`).
  **Only result04** reads an additional u16 atC902.
- Every other nonzero result reaches completion without reading another field,
  including result09. Values>=21h are callback-normalized only.

Frozen complete lengths: success32; result04 **4**; other nonzero results **2**.
Thus `01 09` is complete; `01 09 00 00` has two trailing bytes in exact decoding.
Prefix scanning consumes2 even when subsequent bytes exist. This is not an
optional-tail, buffer-length, EOF or transport-close heuristic.

AC's two padded `HandleLogonProof` failures both use unknown-account result04;
its version failure09 is unpadded. These exercised branches agree with native;
no padded non-04 branch appears in the reviewed handler. Gtker's universal
nonzero failure padding is defective. Native evidence closes unexercised results;
preserve selected result04 u16 flags rather than asserting zero.

## Reconnect replies — SPEC-004

`CmdAuthReconnectChallenge` **008CC980..008CCA4A** reads result then, only on
zero,16 challenge and16 checksum-salt bytes. Its initial remaining>=17 guard
is overly conservative for failure and insufficient for full success; do not
copy that streaming bug. Shapes: failure2, success34, including opcode.

`CmdAuthReconnectProof` **008CCA50..008CCB3B** reads result atCCA7C;
CCA98 branches. Nonzero path returns complete atCCADF **without u16**.
Zero path CCAEC..CCB04 reads u16 flags. Shapes: success4, every failure2.
`03 09` is complete; extra00 00 belongs to following data or is trailing in
exact mode. Gtker's unconditional padding is defective. No M2 is present.

## Realm list — SPEC-005

`CmdRealmList` **008CC250..008CC3D2**:

- C280 reads u16 size; C28F..C297 requires complete advertised region.
- C2A4 reads raw header u32; C2B2 reads count u16.
- C2C3..C331 reads type/locked/flags u8, NUL name, NUL address, f32 population,
  character count/category/realm ID u8, in exactly that order.
- C336 tests **only bit04** for three build-version octets +u16 build.
  Other flag bits select no extension. Preserve type/locked/category/raw mask;
  content categorization/lock meaning is not parser validation.
- Name/address destination capacity is256 atC2E4/C2F7. B480 invalidates without
  NUL inside that capacity. Native field maximum is255 bytes excluding NUL;
  this is native reader boundary evidence, not AC account/server policy.
- C385 reads u16 footer. C392..C39D requires consumed region exactly equals
  size. Header/footer words are not compared to constants. Preserve all bits,
  including footer0000/0010 and unknown footer values.

Complete length11+sum(records); record12+name+address+5*build. Validate all
count/string/selected-build feasibility inside declared body, not stream rest.

## Transfer — SPEC-006

`CmdXferInitiate` **008CCB40..008CCC1F** reads u8 filename length, raw bytes,
u64 file size,16 digest bytes; complete26+N. It clamps filename copy length
atFE in CCB9B..CCBA8. CountFF would be preflighted as255 but consumed as254,
misaligning file size/digest and leaving one byte. Native-compatible filename
range is therefore **0..254**; reject255 explicitly rather than silently
clamping/truncating. This is inspected native parser behavior, not invented
filesystem policy. NUL/non-UTF8 bytes remain representable inside this bound.

`CmdXferData` **008CCC20..008CCCA9** reads u16 length then exactly that many
bytes; complete3+N, N0..65535. `FileStatus` **008CDE60..008CDFB5** writes:

- CDED3: opcode32 only (accept);
- CDED7..CDEE9: opcode33 +u64 offset (resume), complete9;
- CDEF0..CDEF2: opcode34 only (cancel).

No transfer command encrypts a header. MD5 is16 raw advertised bytes, not an
algorithm implemented by this library. AC lists opcodes but has no transfer
handlers; native code closes that missing-path applicability evidence.

## Survey result — native coverage correction

Native **SendSurveyData 008CDB90..008CDCFB** emits opcode04, survey IDu32,
erroru8=0, lengthu16, exactly that many report bytes. **SendSurveyFailed
008CDD00..008CDE54** emits the same prefix with error1 and length0.
This proves build-12340 applicability missing from gtker's protocol-8 exports;
its protocol-3 declaration has the same outer layout but is not the native proof.
AC has no04 handler; record absence, not agreement. The data parameter is an
explicit counted binary report, like transfer content; protocol codec does not
invent hardware-report generation, XML parsing or filesystem behavior.

Full login coverage must include C→S04, **16 directional pairs/11 opcodes**,
not silently retain the earlier fifteen-pair inventory. Owning spec assignment
and dispatch/fixtures must be updated before claiming SPEC-001–009 ready.

## Review status

This document closes specific native layout/applicability conflicts. It does
not itself certify completed plans, complete fixture matrices, safe dependency
wrappers, full primitive-helper review or implemented codecs. Those remaining
work items must be closed individually; do not infer readiness from acquiring
an executable or from number of inspected instructions.

## World-message framing — SPEC-011

The same identity-verified WoW.exe (SHA-256 above) resolves whether the native
build-12340 client accepts marked extended server headers, including the
smallest structurally valid declared size (`2`):

- Pinned binana profile revision `722143ab4d4d007e05ca7e40b5403ceabd7f2cbf`,
  `profile/3.3.5a-windows-386/symbol/wowconnection/func.sym`, names
  `WowConnection__DoMessageReads` at **00467BA0..004680CA** and
  `WowConnection__DoReads` at **00468A90..00468B23**. Native `DoReads` dispatches
  message-type connections to `DoMessageReads` (call at 00468ADD); stream-type
  connections go to a different reader.
- In `DoMessageReads`, instructions 00467DA9..00467DD5 inspect the high bit of
  the first size octet. If set, they select a three-octet size prefix, mask the
  marker with `& 0x7F`, assemble the remaining 23 bits in big-endian order, and
  add three prefix bytes. The clear-marker path instead decodes two size octets
  and adds two. The common receive path reads until that computed total and
  passes bytes after the size prefix to the message callback (00467EE2..00467F8F).
  There is no extended-form minimum-size/canonicality comparison against
  `0x8000`; marker alone selects the extended branch.
- Therefore the complete frame `80 00 02 4D 00` (marked extended header,
  declared message size2, `SMSG_LOGOUT_COMPLETE` opcode) reaches the native
  message callback as a complete frame. Its canonical small form is
  `00 02 4D 00`. Opcode `0x004D` is `SMSG_LOGOUT_COMPLETE` in the pinned profile
  message catalog; the profile also identifies the native logout-complete
  handler. This is static disassembly evidence for framing acceptance, not a
  runtime injection/capture or a claim about unrelated opcode/application policy.
- Reproduce the inspected range with:

  ```sh
  sha256sum /path/to/WoW.exe
  objdump -D -Mintel --start-address=0x467d90 --stop-address=0x467ef0 /path/to/WoW.exe
  objdump -D -Mintel --start-address=0x468a90 --stop-address=0x468ae5 /path/to/WoW.exe
  ```

The independent `SERVER-EXTENDED-NONMINIMAL` fixture records this exact
zero-body known-opcode case. It remains a synthetic expected-byte fixture, not a
native capture. This evidence closes SPEC-011's native nonminimal-header
acceptance question; it does not validate server output policy or unrelated
frame semantics.
