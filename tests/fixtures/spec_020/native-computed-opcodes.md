# SPEC-020 computed-opcode correction and exclusion recheck

Owner: [SPEC-020](../../../specs/implemented/SPEC-020-movement-control-and-acknowledgements.md).
This supersedes the former 00E0 catalog-only disposition. Exact-literal searches
missed a real sender because its opcode is computed, not present as an E0
immediate. The previous claim that the resolved console routes supplied no
movement-cheat producer was incorrect.

## Identity and mandatory source comparison

- Original Windows x86 build12340 executable SHA-256:
  `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.
  Rehashed original image and inspected physical instruction bytes and initialized
  strings. Full LLVM18.1.3 text listing SHA-256:
  `cfb4c98f727135309b699f3a6ac7ffab7e6928a30a3df68b7e3195cf14f23e2a`.
- wow_messages fork `c649e09477528a36472f8c05baff60c0fc7db4d6`:
  no `CMSG_MOVE_CHARM_PORT_CHEAT` body declaration, Wrath/shared codec, size
  implementation, helper or fixture. Catalog presence is not a body contract.
- AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`:
  `src/server/game/Server/Protocol/Opcodes.h:254` assigns00E0;
  `Opcodes.cpp:355` registers `STATUS_NEVER/Handle_NULL`. Game-source search
  finds no operational body reader/writer. No two-source body agreement claimed.
- Native instructions supply the positive missing endpoint and complete body.
  Shared primitive vector/float writers agree with already reviewed SPEC-009
  helpers; neither server handler absence nor console/gameplay eligibility
  restricts syntax. No native execution, capture or exact-EOF assurance claimed.

## Positive C→S00E0 path

1. `00407883..00407891` registers callback004071F0 with command-name pointer
   009E2B2C. Original image at that VA contains `charmport\0`.
   Sibling `port`004071D0 passes zero; `charmport`004071F0 passes one in EAX
   at004071F7, then calls shared builder00406F90 at004071FC.
2. Builder00406F90 stores mode in ESI at00406FB0. Input parsing and player/
   coordinate checks precede packet creation; they are local policy, not alternate
   wire layouts. A named-destination branch writes distinct opcode0009 at
   0040702A with CString at00407036; it is not00E0 and belongs to its own spec.
3. Numeric-coordinate branch00407159..00407163 performs:

   ```text
   NEG ESI
   SBB ESI, ESI
   AND ESI, 0x1A
   ADD ESI, 0xC6
   ```

   Mode0 produces00C6; mode1 produces00E0. This is actual dataflow into the
   first packet word, not a name-based association or unrelated arithmetic hit.
   `00407169` pushes ESI; `00407187` calls word writer0047B0A0 on a fresh store.
4. `00407194` calls XYZ writer00406DA0 on the same store. That helper writes
   three float words through0047B160. `004071A5` writes one orientation float.
   No GUID, map ID, counter, movement flags or conditional suffix appears.
5. `004071B1` calls00406F40 with that store. Both forwarding branches
   00406F72/00406F87 call NetClient sender00632B50. Its00632BC1..00632BC8 path
   sends the existing store to connection API004675F0;
   its queued branch copies the same bytes. Connection-state gating does not
   change opcode/body or establish a different wire representation.

**Admitted contract:** C→S `CMSG_MOVE_CHARM_PORT_CHEAT`00E0, exactly16 body
bytes: x:f32, y:f32, z:f32, orientation:f32, all little-endian raw words.
Local complete decoder rejects every prefix and trailing bytes. All float bits
survive; UI coordinate checks/angle conversion do not become codec validation.
Opposite S→C body is not admitted: no matching original registration/reader,
source declaration or operational writer was found in the bounded route review.

## Remaining18 exclusions and opposite directions: targeted recheck

Retained per-row source/registration/literal findings:
[catalog-review.md](catalog-review.md). Rechecked material producers rather than
rerunning the same literal screen and assuming it closed computed paths:

- Original console table includes actual `port`, `charmport`, `worldport` and
  `setrawpos` callbacks. Traced both callers of00406F90 and both numeric/name
  branches: possible opcodes are00C6/00E0/0009. None is one of the remaining18.
  `setrawpos`00407520 writes00E1; `worldport`00407210 writes0008. Other resolved
  command registrations and missing-name fallback retain the bounded
  [console review](../spec_016/native-bootme.md#claimed-console-endpoint-and-indirect-paths).
  It establishes command routing, not absence of packet creation inside callbacks.
- Re-read complete FlushMoveEvent006ED0F0..006ED72C and UpdatePlayerMovement
  006EF860..006F0857, separating physical byte/dword jump-table entries from
  linear-decoded data. Outgoing opcode operands are explicit constants except
  computed pitch/turn pairs:006EFDA4..006EFDB5 selects00BC/00BD;
  006EFFDD..006EFFEB selects00BF/00C0. No remaining exclusion or omitted MSG
  direction follows from these arithmetic selections. Queued event numbers
  are not transmitted as opcodes.
- Enumerated all direct calls to builders007413F0/0071F0C0/0071EF80 in full
  text, including calls outside those two producers. Material register-fed
  cases:006EBB40 forwards its opcode argument; sole direct caller006F0406
  supplies0346 at006F03FE.006EB30C obtains opcode from006E9870:
  006E9870..006E9919 returns00B5/00B6/00B7/00B8/00B9/00BA/00BB/00CA/00CB,
  including arithmetic `(0x16C | masked_bit) >> 1`, `0xBA + (0 or -1)` and
  `0xCA | bit`. None manufactures D7/02D8/02D9 or any other retained exclusion.
- Deferred turning/pitch forwarders00721B90/00721C20 resend saved opcodes from
  007219F0/00721AC0. These are00BC/00BD and00BF/00C0; stop branches explicitly
  send00DA/00BE or00DB/00C1. They do not synthesize excluded opcodes from their
  stored fields.00724E70 forwards caller-selected02D1;0071F210 uses02C9;
  0071F2C0 uses02CA;006F0CD7 uses038D;0073D4F5 uses00C9.
- Native local swim producers006EE940/006EEA50 use00CA/00CB, including their
  immediate-send branches006EE9D7/006EEB09 and queued15/16 event branches.
  Their remote0341/0342 receivers do not establish client02D8/02D9 senders.
  009904E0's allowance for02D8/02D9 is still only a predicate.007413F0's
  D7..DA and045A..045B comparisons likewise do not originate packets.
- Native StopAllLogging006EC000..006EC084 closes local handles through0041B511
  and unlinks local records; no store creation/opcode writer/network send.
  Existing literal contexts for C4/C8 resolve local state/buffer/UI/callback
  registration, not logging packets. Source names do not create endpoints.
- Reviewed exclusions000D/000E/00CC/00CE/00D0/00D2/00D4/00D6/00D7/037D/
  037F/03AB/045A retain their individual non-wire literal findings and no matching
  registration/body.04C5's Script_RemoveTrackedAchievement005B48D0..005B4909
  calls005B24D0 for local tracked-list removal; its allocator literal is not send.
- Opposite MSG directions, especially gtker F7/02B1/0380 candidates, do not
  emerge from the above concrete outgoing operand domains or deferred routes.
  Original server callbacks still prove their admitted server bodies separately.

Bounded manual instruction/dataflow review, not whole-program formal proof.
No further concrete unresolved producer was identified in these reviewed routes;
all18 remaining rows retain reviewed catalog-only/nonblocking status, with no
payload codec. New concrete paths/captures reopen them. Literal screens and
numeric counts are navigation only and do not certify this manual gate.

## Independent fixtures and regressions

`charm-port.hex`: synthetic16-byte00E0 C→S body, chosen independently of
native/oracle output: x1.25 (`3FA00000`), y-2.5 (`C0200000`), z3.75
(`40700000`), orientation negative zero (`80000000`). No capture claim.
Stable base `S020-00E0-CS-COMPUTED-CONSOLE`, with READ/WRITE/LENGTH/PREFIX/
TRAIL/BOUNDARY/DIRECTION suffixes. Named public regression
`computed_native_charmport_opcode_has_typed_four_float_body_regression` verifies
fields, independent encoding,16-byte body, correct frame/opcode/direction, all
prefixes/tail, zero/max and nonfinite words, no guessed movement envelope and
successful operations after failures. Existing arbitrary/structured properties
now include00E0 and independent four-word construction.

`vector_primitive_errors_do_not_claim_a_guid_failed_regression` covers00E0 and
00E1 vector failures: neutral primitive diagnostic, preserved typed source,
truncation/trailing errors and subsequent success. This corrects the former
misleading `movement-control GUID failed` label; error variant/source unchanged.
