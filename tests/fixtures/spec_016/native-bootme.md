# BOOTME bounded native review — build 12340

Disposition: **reviewed catalog-only / nonblocking** for unmodified build 12340.
Retain opcode `0x0001 CMSG_BOOTME`, its C→S catalog claim and the reference's
empty candidate declaration. Admit no typed body codec. This closes SPEC-016's
last row; it is not codec coverage or proof of universal nonexistence.

This review supersedes the earlier incomplete research in README.md. It does
not infer an empty packet from absent server handlers or infer nonexistence
from a missing string. It traces the claimed console endpoint, its indirect
routes, native packet writing and native receiving separately.

## Sources and identity

- wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`:
  `wow_message_parser/wowm/world/login_logout/cmsg_bootme.wowm` is a real empty
  C→S declaration, with a comment claiming `bootme` console use in 3.3.5.
  `wow_world_messages/src/world/shared/cmsg_bootme_vanilla_tbc_wrath.rs`
  implements empty read/write/size and a Wrath client trait, but has no byte
  test, original capture or native command implementation. These are candidate
  layout/codecs, not an exercised original-client endpoint.
- AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`:
  `Opcodes.h` assigns 0001; `Opcodes.cpp:132` registers `STATUS_NEVER/Handle_NULL`.
  No BOOTME packet reader/writer or exercised body path exists. No two-source
  body agreement is claimed. Restrictions do not establish native validity.
- Supplemental TrinityCore 3.3.5
  `92127cd6252edb96fbfa36540db0eba17d0031fa` and CMaNGOS WotLK
  `a8321d4f948ac2431e1f920b09102995167f6be4` likewise register NULL handlers.
  Whoa `6923b07f6c6d3d923a20c9d866c7fcb3da443b17` and Binana contain catalog
  labels, not an inspected BOOTME send routine. None proves native absence.
- Original Windows x86 executable SHA-256:
  `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.
  Binana profile `3.3.5a-windows-386`, revision
  `722143ab4d4d007e05ca7e40b5403ceabd7f2cbf` supplies navigation labels.
  Inspected original instructions come from
  `.upstream/native-12340/client-12340.text.disassembly.txt`, LLVM objdump
  18.1.3 linear `.text` listing, SHA-256
  `cfb4c98f727135309b699f3a6ac7ffab7e6928a30a3df68b7e3195cf14f23e2a`.
  Both hashes were rechecked. PE data addresses below were read from the same
  identity-verified image, mapping section RVA to raw-file offset. No execution
  or packet capture is claimed.

## Claimed console endpoint and indirect paths

`ConsoleCommandRegister` at `0x769100–0x7691B2` takes name, callback, category,
help; `0x76919E` stores the original name pointer at node +14 and `0x7691A4`
stores the callback at +18. It does not synthesize opcode-based command names.
All 42 direct calls in the full `.text` listing were inspected, including the
two non-literal sites. No raw address-of reference to 769100 appears in the
image, hence no material address-taken registration route was found.

Forty direct literal-name registrations:

| Register call VA | Name | Callback VA |
| --- | --- | --- |
| 401B74 | reloadUI | 401B00 |
| 401B87 | perf | 8C8DE0 |
| 406A66 | timingInfo | 4032A0 |
| 40787E | port | 4071D0 |
| 407891 | charmport | 4071F0 |
| 4078A4 | worldport | 407210 |
| 4078B7 | setrawpos | 407520 |
| 4078CD | showplayer | 406EC0 |
| 4078E0 | togglehelm | 407710 |
| 4078F3 | togglecloak | 4077C0 |
| 4D2A3E | HeapUsage | 4D27E0 |
| 4D2A51 | MemUsage | 8C8DE0 |
| 4D2A64 | HeapUsage2 | 8C8DE0 |
| 4D4B18 | ObjUsage | 4D49E0 |
| 52D1CC | changePlayerDifficulty | 52D060 |
| 5E7297 | UpdatePOI | 5E7170 |
| 606F3B | pitchLimit | 5FE400 |
| 6B2297 | logout | 6B2030 |
| 6B8A20 | whois | 6B3FE0 |
| 7683A4 | set | 7681F0 |
| 7683BA | cvar_reset | 767840 |
| 7683D0 | cvar_default | 7678F0 |
| 7683E9 | cvarlist | 767220 |
| 7691D1 | help | 768660 |
| 7691E4 | quit | 768410 |
| 7691F7 | ver | 768420 |
| 76920A | setmap | 8C8DE0 |
| 76AC3A | gxRestart | 769FF0 |
| 781363 | showDetailDoodads | 77F5B0 |
| 781375 | maxLOD | 77F600 |
| 781387 | showCull | 77F650 |
| 781399 | setShadow | 780E20 |
| 7813AE | waterRipples | 77F690 |
| 7813C0 | waterParticulates | 77F6B0 |
| 7813D2 | showShadow | 77F7E0 |
| 7813E4 | showLowDetail | 77F820 |
| 7813F9 | showSimpleDoodads | 77F870 |
| 78140B | detailDoodadAlpha | 77F700 |
| 78141D | characterAmbient | 77F750 |
| 7F2A0B | SkySunGlare | 7ECE40 |

The table-driven call `0x766257` loads name pointers from `0xADBAE8`, callbacks
from `0xA38308`, help pointers from `0xADBB20`; loop `0x76625C–0x766265` advances
4 until 0x38, exactly 14 entries. Inspected all entries:

| Name | Callback VA |
| --- | --- |
| fontcolor | 7654A0 |
| bgcolor | 765700 |
| highlightcolor | 7657C0 |
| fontsize | 7650A0 |
| font | 765170 |
| consolelines | 765670 |
| clear | 764E80 |
| proportionaltext | 764EA0 |
| spacing | 764EE0 |
| settings | 765400 |
| default | 764F30 |
| closeconsole | 763C10 |
| repeat | 763CB0 |
| AppendLogToFile | 765880 |

The other non-literal registration, `0x7681D0`, is CVar registration: callback
is always `0x767680 CvarCommandHandler`, name is the CVar's name at +14. The
handler (`0x767680–0x767839`) looks up the CVar and prints/updates its value,
with its own selected CVar-change callback; it is not an arbitrary command or
numeric-world-opcode sender. No `bootme` name exists in the original image's
ASCII or UTF-16LE strings. This string finding corroborates the fully resolved
command-registration paths; it is not the sole exclusion evidence.

`ParseCommand` (`0x768900–0x7689D5`) parses a name and looks it up in the registered
command hash table at CABA30. `ConsoleCommandExecute` (`0x7658A0–0x7659BE`)
uses that node's +18 callback. Missing-name branch `0x765935–0x765953` checks
an optional fallback callback at CABA2C. That address lies in zero-initialized
virtual `.data` beyond raw initialized bytes. The **only** raw absolute
reference to CABA2C anywhere in this image is its read at `0x765939`
(file offset 364D3A); no installed fallback sender was found. Its null branch
looks up `run` (string A3853C) at `0x765985–0x7659BD`, prints `Unknown command`
(string A3852C) if absent, or invokes that registered handler with the original
line. The resolved registrations above contain neither `run`, `bootme` nor a
generic packet-send command. There is no
remaining material indirect console fallback supporting the reference comment.

The nearby positively applicable command is **logout**, not BOOTME:
registration `0x6B2288–0x6B2297` names `logout` and callback 6B2030. That
callback passes `(0,1)` to `ClientConnection::CharacterLogout` at 6B1930.
Instructions `0x6B198F–0x6B19B4` compute `0x4B + (0 or -1)`, write 004B/004A
as the first u32, then send at 6B19C2. The command's `push 1` is an argument
controlling this choice, not opcode 0001. `CharacterForceLogout` at 6B21F0
uses the same `(0,1)` route. No synthetic BOOTME alias is established.

## Packet literal and sender review

`ClientServices::Send` (`0x6B0B50–0x6B0B79`) forwards an existing store to
`NetClient::Send` (`0x632B50–0x632BFF`); the latter queues or sends existing
bytes and never fabricates a first opcode word. This distinguishes send-mode,
connection and worker flags equal to 1 from packet opcode 0001.

The full-text scan, not restricted to Binana-named functions, found **20**
direct calls of word writer 47B0A0 whose last pushed argument is literal 1
without an intervening call/return (30-instruction backwards window). All
were inspected in store context. The material hits resolve as follows:

| Word-writer call VA(s) | Why 1 is not a BOOTME opcode |
| --- | --- |
| 56A7E2 | Same store already contains words and three preceding GUID writes at 56A7B2/56A7C3/56A7D8; 1 is a payload word. |
| 56ADF0, 56ADFA, 56AEAA, 56B18D | Opcode 051B was written first at 56ADE6/56AE96/56B179; 1 is a subsequent payload word. |
| 571FF9 | Opcode 0249 written at 571FCE, then GUID and another word before 1. |
| 59FC1C | Opcode 0256 written at 59FC02, then GUID before 1. |
| 5BAC7C | Opcode 0432 written at 5BAC4D, then two GUIDs before 1. |
| 66A176, 66A479, 66A776, 66AD69, 66B379, 66B976, 66BC66, 66BF59, 66C259, 66C876, 66CAF9 | DBCache `Save` routines, not packet senders. Cache-file prefix contains a type word, build 3034, another word and record-kind word before 1. Representative 66A090 formats a cache path, calls file creation at 66A0F7 (error string A298E4: `OsCreateFile failed for cache file: %s`), and writes stored bytes through 461B90 at 66A25C before closing the file at 66A2B0. These hits are not world messages at all. |
| 6B4522 | Opcode 0066 written at 6B4518; 1 is a following payload word. |

Also inspected conditional word-1 path at 569116/56911B, missed by a strict
last-push scan because its alternative pushes ESI: opcode 03B5 was already
written at 569109. This is the commentator-mode payload, not BOOTME.

The focused index's 440 `0x0001` hits were screened as navigation candidates,
not treated as 440 opcode references: they include status returns, socket/
worker flags, reference counts, bounds and unrelated glyph/item sockets,
weather rendering `Packet` names, voice and LCD connections. No BOOTME
first-word writer or endpoint was found. The source comment supplies no
original bytes contradicting the native command-route review.

## Receiver registration and dispatch

No opcode 0001 registration exists among the 589 statically paired direct
`ClientServices::SetMessageHandler` registrations. All eight initially unresolved
callsite operands were traced through original instructions, not left assumed:

| Registration call VA | Resolved opcode | Callback VA |
| --- | --- | --- |
| 50F212 | 0099 (pushed at 50F1DF) | 50E120 |
| 52D1AA | 02CB (pushed at 52D0EB; intervening instructions initialize globals) | 52BB10 |
| 55D598 | 0360 | 55B770 |
| 5C426D | 0436 | 5C3FE0 |
| 6B9931 | 0209 | 6B94C0 |
| 7048F6 | 0120 | 7044A0 |
| 75390B | 024E | 753710 |
| 7DA917 | 02E6 | 7DA850 |

Separate lower-level `NetClient::SetMessageHandler` calls were inspected:
`0x465160–0x4651FF` register 01EC, 01EE, 02EF, 003B, 003A, 0041, 004D, 004F,
004C, 003C, 04AB to 464F50; `0x4D7708/0x4D7725/0x4D7742` register 00A9,
01F6, 00AA. The remaining lower-level call 6B0B9D is the forwarding wrapper
already covered by the 597-call review. No lower-level 0001 registration.

`NetClient` initialization zeroes the 0x147C-byte handler array at +53C
(`0x631D89–0x631D9D`). `ProcessMessage` (`0x631FE0–0x632048`) reads a u16 opcode,
checks callback presence and dispatches through that array. Absent callbacks
consume/finish the store, not a guessed BOOTME body. Connection callback
464F50's explicit switch admits only the above character/auth/logout opcodes;
0001 takes its default route, not a body reader. Thus no opposite-direction
native BOOTME body contract is admitted either. Generic raw framing capability
is not native message support.

## Decision, limits and reopening

The reference's asserted console endpoint is not present in the reviewed
unmodified build's resolved console registration/dispatch routes. No matching
packet sender, receiver, body reader, original fixture or capture establishes
another native 0001 endpoint. The reference declaration stays recorded as a
candidate, but its comment is not sufficient to invent a codec after these
native checks. Classify this row **reviewed catalog-only / nonblocking**, under
CONTRACT.md, rather than pretending it has 0 body bytes or keeping a completed
bounded review permanently blocking.

This is not a whole-program formal proof, native execution, universal data-flow
analysis or a claim about debug/custom/other-build clients. Literal-window
searches alone cannot rule out computed opcodes; the resolution rests on the
separately reviewed claimed console endpoint, registration/dispatch, forwarding
and material packet candidates together. No concrete unexamined indirect route
supporting BOOTME remains in this bounded review. New native send/receive bytes,
a concrete computed-opcode route or a known-build capture must reopen the row.

`unresolved/frame-bootme.hex` remains a historical synthetic source candidate,
not an accepted/rejected native expectation. No BOOTME payload test or public
message type is added. Public catalog tests retain the numeric/name identity,
C→S catalog claim, deliberate reviewed disposition and lack of codec support.
