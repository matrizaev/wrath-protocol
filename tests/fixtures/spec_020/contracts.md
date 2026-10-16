# SPEC-020 final wire contract review

Build12340 Windows x86, static instruction review, not execution/capture.
Source pins: wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`,
AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Native SHA256 `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`,
full text disassembly SHA256
`cfb4c98f727135309b699f3a6ac7ffab7e6928a30a3df68b7e3195cf14f23e2a`,
LLVM18.1.3, Binana `722143ab4d4d007e05ca7e40b5403ceabd7f2cbf`.

This review supersedes source-layout candidates in the owning spec. Every opcode
below is hexadecimal. P = packed mover GUID (1–9 canonical bytes); M = corrected
SPEC-018 MovementInfo (30–88 bytes). Every word is little-endian. All float words,
GUIDs, counters, masks and uninterpreted scalar bits survive. No eligibility,
physical plausibility, counter matching or opcode/flag consistency policy.
Complete local body decoders reject strict prefixes and tails; native EOF policy
unknown. Packed GUIDs accept selected zero octets and encode canonically. No
input-driven count/allocation/loop exists beyond bounded GUID8 and M conditionals.

## Admitted row/direction and field table

Each listed opcode independently admits its group's direction/layout; grouping
is implementation reuse after review, not inference from similar names.
Stable independent fixture IDs: `S020-{OPCODE}-{CS|SC}-{shape}-{READ|WRITE|LENGTH|PREFIX|TRAIL|UNKNOWN|BOUNDARY|DIRECTION}`.
Literal primitive/record shapes are specified below and in SPEC-018 shapes.tsv.

| Group | Direction / opcode rows | Exact field order | Canonical body length |
| --- | --- | --- | --- |
| counter commands | SC DE DF E8 EA F2 F3 F4 F5 033E 033F 0343 0344 04CE 04D0 | P, counter:u32 |5–13|
| rate commands | SC E4 E6 02DA 02DC 02DE 0381 0383 045C 0516 | P, counter:u32, parameter:f32 bits |9–17|
| run command | SC E2 | P, counter:u32, raw metadata:u8, speed:f32 bits |10–18|
| movement updates | SC B6 D9 EC ED F7 02B0 02B1 0341 0342 03AD 04D2 | P, M |31–97|
| rate updates | SC CD CF D1 D3 D5 D8 037E 0380 045B 0518 | P, M, parameter:f32 bits |35–101|
| movement events | CS B6 02CA 02D1 0346 038D | P, M |31–97|
| counter ACKs | CS E9 EB F0 04CF 04D1 | P, counter:u32, M |35–101|
| scalar ACKs | CS E3 E5 E7 F6 02CF 02D0 02DB 02DD 02DF 0340 0345 0382 0384 045D 0517 | P, counter:u32, M, parameter:f32 bits |39–105|
| knockback command | SC EF | P, counter:u32, four f32 slots |21–29|
| knockback update | SC F1 | P, M, four f32 slots |47–113|
| client control | SC 0159 | P, raw zero/nonzero octet |2–10|
| time skipped | CS 02CE; SC 0319 | P, duration:u32 |5–13|
| charm-port / raw position | CS E0 / E1 | four f32 coordinate/orientation slots |16|
| assigned fixed requests | CS 0194 0257 026A 048A | initial dossier's slot/full GUID/ID layouts |1/12/8/4|

80 admitted opcode rows /81 directions (only B6 bidirectional). Eighteen other
rows are reviewed catalog-only/nonblocking in catalog-review.md. Names in the
owning scope table and opcode catalog remain authoritative aliases, not scalar
validity rules. No opposite MSG direction is inferred from its spelling.

## Mandatory wow_messages comparison

Inspected owning .wowm declarations under wow_message_parser/wowm/world/movement/
{cmsg,msg,smsg}/{lowercase_opcode_name}.wowm (exact locators in ORACLE-LOCATORS.md), Wrath
runtime modules, shared re-exports resolved through world/wrath/mod.rs, first
`read_inner`, `write_into_vec`, and `Message::size`/fixed-size implementations.
Shared files are world/shared/{name}_{vanilla_tbc_wrath,tbc_wrath}.rs for counter/
rate commands, control, time-skipped and raw position. Other movement and ACK
codecs are world/wrath/{name}.rs (MSG single-direction files end `_server`).
Inspected source fixtures: B6/E2/E3/time-skipped/active-mover examples are tagged
1.12, not independent Wrath captures; most remaining bodies have no attached
source fixtures. None is used as an independent byte oracle. Helpers for packed
GUID/vector/scalars and corrected M are reviewed under SPEC-009/018/019.

Agreements: counter/rate commands including E2's extra octet, most speed ACKs,
gravity ACKs, 0340 widths, SC F1 four-word tail, SC movement/rate updates where
declared, time-skipped and raw position. All M-bearing bodies need SPEC-018's
integer fall-time/four-byte pitch sizing and physical jump slots A/B corrections.

Corrections and gaps, resolved by native instructions below:
- EC/ED omit outer P in Wrath gtker. Native/AC require it.
- F0/F6/02CF/02D0/02D1/0345/0382/0384 use full GUID in gtker. Native/AC use P.
- 02CA/0346/038D omit P in gtker; native shared sender and AC parsing require P.
- 0345 gtker Bool32 is wrong: native appends float0/1, not integer0/1. Retain
  raw parameter bits, including3F800000, without boolean normalization.
  F6/02CF/02D0/0340 raw words are also native scalar float-tail slots; preserving
  their u32 bits is compatible, but numeric float/integer conversion is not.
- 0159 gtker closed Bool loses noncanonical nonzero octets. Native reads one
  octet and tests zero/nonzero; preserve raw octet.
- CD/CF/D1/D3/D5/D8/D9/0341/0342 have no gtker body. Native receivers establish
  the admitted SC bodies. Native evidence, not catalog names, decides layout.
- 033E/033F/045D/0518 gaps already resolved in native-controls.md.
- E0 has no gtker body; original computed console sender admits C→S four-float
  body. Former catalog-only exclusion is corrected in native-computed-opcodes.md.
- F7/02B1/0380 gtker `msg` implies CS too. No operational CS reader in AC;
  bounded original sender/receiver review admits SC only (catalog-review.md).

## Mandatory AzerothCore comparison

All paths relative to src/server/game. Reviewed opcode registrations in
Server/Protocol/Opcodes.cpp per owned row and actual bodies, not STATUS alone.
- Entities/Unit/Unit.cpp::SendSpeedToController (11354–11370) reads PC table,
  writes P/counter, extra u8 only MOVE_RUN, float. Unit.h::SetSpeed2Opc_table
  explicitly maps all nine speeds/rates and their ACK_RESPONSE update opcodes.
- Handlers/MovementHandler.cpp::HandleForceSpeedChangeAck (678–778) reads
  P/counter/M/float. Switch explicitly covers all9 speed/rate ACKs;0517 branch
  emits0518 via WriteMovementInfo plus float. Regular update writers use table
  ACK_RESPONSE, not forced-command layout.
- Unit.cpp::SetRooted (14505–14530), SetDisableGravity (16526), SetCanFly
  (16587), SetFeatherFall (16622), SetHover (16678), SetWaterWalking (16716)
  write P/counter in each enabled/disabled branch. No policy becomes validity.
- MovementHandler.cpp::HandleForceRootAck (1000 onward) reads P/counter/M,
  emits EC/ED through WorldSession::WriteMovementInfo (1192), including P.
- Handlers/MiscHandler.cpp::HandleMoveFlagChangeOpcode (1496–1560) reads P,
  counter, M; scalar word except gravity. Emits F7/02B0/02B1/03AD/04D2 via
  WriteMovementInfo. 0340 lacks AC handler; native sender establishes it.
- MovementHandler.cpp::HandleMoveKnockBackAck (824–869) reads P/counter/M,
  broadcasts F1 as P/M + sin/cos/XY/Z words. Unit.cpp::KnockbackFrom
  (15405–15416) emits EF as P/counter + cos/sin/XY/Z. Local APIs use ordered
  four-slot arrays, avoiding falsely equating the two semantic orders or M's
  unknown A/B labels. No sign inversion in byte codec.
- MovementHandler.cpp::HandleMovementOpcodes reads P then ReadMovementInfo;
  opcode dispatch covers B6/02CA/0346/038D. HandleMoveNotActiveMover (795)
  independently reads P then M. Eligibility/discard exits are not short layouts.
- HandleMoveTimeSkippedOpcode (894–925) reads P/u32 then broadcasts0319 same
  fields. Player/Player.cpp::SetClientControl (13155) writes P/u8 (0/1 exercised).
- E0/E1 have no exercised AC reader; source/receiver gaps retained. Native original
  console writer proves16-byte CS body. D9/0341/0342 lack operational AC body;
  native receiver supplies independent contract, not two-source agreement.

ByteBuffer and ObjectGuid checked reads/writes delegate to LE primitive widths;
WorldSession::{ReadMovementInfo,WriteMovementInfo} supplies all M branches.
The latter writes outer mover P before M; the former starts at flags after P.

## Original native paths and selector review

Re-read packed helpers0076DC20/0076DD00, word/float writers0047B0A0/0047B160,
readers0047B3C0/0047B440 and byte reader0047B340. Shared M reader004F4D40 and
writer004F4ED0 retain SPEC-018 reviewed conditionals. No new nested layout.

### Commands

Every SC forced-command row registers to00732450 in00742220..00742BA3;
callback reads P then delegates007307A0 (native-controls.md). It reads counter
at007307C2 before switching. Reviewed byte/dword switch maps00730C1C/00730C54
and00730C84/00730CA0 using physical instruction bytes, not linear-decoded table
mnemonics. E2 selects007307F7 and reads one u8 at007307FD then float00730808.
E4/E6 select0073083E/0073086E;02DA007309D4;02DC00730A31;
02DE00730A61;0381/0383/045C00730B11/00730B8C/00730B5C;
0516 explicitly selects00730BCC: one float, no extra octet.
Counter-only command cases E8/EA/DE/DF/F2/F3/F4/F5/0343/0344/033E/033F/
04CE/04D0 pass parsed counter plus opcode-selected local boolean to movement
state; none reads another byte/float. EF delegates0072D1B0, which consumes four
floats from remaining store; ordering stays four physical slots.

### Client events and ACKs

CMovement_C::UpdatePlayerMovement006EF860..006F0A99 and FlushMoveEvent
006ED0F0..006ED72F independently select specific outgoing opcodes and pass
queued counter/scalar through007413F0 →0071F0C0 →0071EF80. Full builder
0071EF80..0071F05E writes opcode then P; AckMessageNeedsIndex00990370..00990420
explicitly selects all counter ACKs; IsAckMessage00990420 selects ACK admission.
007164B0 then calls M writer004F4ED0. Tail selector007151F0..00715261 admits
only scalar ACK set listed above. Gravity/root/knockback ACKs append no scalar.
Flag ACK parameters are written by float writer0047B160 at0071F010. There is
no full-GUID alternate, no conditional apply-word based on remaining length.

Representative literal operands: B6 at006EFAE0; E3/E5/E7 at006ED1E7/
006ED218/006ED27A;02DB/02DD/02DF at006ED249/006ED2AB/006ED33E;
0382/0384/045D at006ED2DC/006ED30D/006ED36F. F0 at006ED19A;
F6 at006ED406/006ED450; E9/EB at006ED5BD/006ED605;0340 at006F072A/
006F074F;0517 at006F077D;04CF/04D1 at006F00A5/006F006F;
02CA at0071F2E6 (direct0071F0C0 call),0346 at006F043A. Other source-index
locations recorded in the row evidence extract; shared selectors independently
close each branch. 038D sender006EB2A6 invokes movement event callback;
006F0CCB queues transport event; AC shared receiver agrees on P/M.
02D1 is selected at007290F6 and delegated00724E70 →0071F0C0 →0071EF80;
not full-GUID026A's separate writer at0072914B.

### Updates

All SC ordinary/rate-update rows have explicit original registration to
00741B60/00741B00 in00742220..00742BA3. Both callbacks consume P before
shared handler.007406A0 reads M then one float unconditionally, then dispatches
CD/CF/D1/D3/D5/D8/037E/0380/045B/0518 (native-controls.md).
00740D30 reads M then byte/dword switch maps00741118/007410AC and
00741170/0074115C. B6/D9/EC/ED/F7/02B0/02B1/0341/0342/03AD/04D2 cases
consume no extra bytes. F1 selects00740F3F and calls007187F0..0071885E, reading
exactly four floats0047B440 at0071880B/16/21/2C, after M irrespective of M
FALLING bits. D9 maps to case19/0074109B: it parses M, then returns without
an additional collision toggle action or tail read. It is still a positive native
body-reader endpoint, not grounds for catalog-only exclusion.
0341/0342 use parsed M for swimming updates; their names do not imply empty
cheat packets or boolean suffixes.

### Metadata and raw position

0159 registers0072D0B0..0072D12C, reads P0072D0BF then octet0072D0CD;
0072CCA0 tests argument+10 against zero at0072CCA3 and normalizes only local
state. Raw representation retains input octet.0319 registers0071CAB0..0071CB21,
reads P0071CAC0 then u32 at0071CAF4 before local update.02CE original
SendTimeSkip00717D90..00717E47 writes opcode00717DF2, P00717DFC, u32
00717E0A, sends00717E16.
E1 console function00407520..00407704 parses coordinates/orientation, writes
opcode004076A6, XYZ via00406DA0 at004076B3, orientation float004076C4,
sends00406F40 at004076D4. No GUID/map/counter; policy/UI exits precede writer.
E0's registered `charmport`004071F0 passes1 into00406F90;00407159..00407163
computes00E0 as00C6+001A,00407187 writes it,00407194/004071A5 write XYZ/
orientation,004071B1 sends through00406F40→00632B50. Both are exact16-byte
coordinate bodies; named-destination branch writes distinct0009, not00E0.
[Computed-opcode correction](native-computed-opcodes.md) records original bytes,
source gaps, remaining-exclusion recheck and independent fixture/regressions.

## Failure, fixtures and verification

Only independently reviewed shared wire helpers are reused; no new byte engine,
crypto, framing ownership, dependencies, macros or hidden caps. Each owning codec
must reserve exact checked length before serialization; no partial output on
returned error. Immutable input/caller state unchanged. No crypto advancement.

Literal shape fixtures distinguish full/sparse/zero/noncanonical GUIDs, counter
87654321, metadataFE, signed zero, NaNs, unequal knockback slots, and raw0159 FE.
All M-bearing rows pair these with all130 independent SPEC-018 record literals;
separate maximum P+M shapes reach length113 for F1 and105 for scalar ACKs.
Every admitted direction has read, independent construction/write, exact
length, all representative prefixes, trailing rejection, raw bits, framing and
arbitrary/structured properties in the public test matrix. No fuzz infrastructure exists; arbitrary tests
are not fuzz assurance. Final local gates pass and are recorded in archived spec.
