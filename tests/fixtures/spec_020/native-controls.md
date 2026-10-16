# SPEC-020 additional positive native endpoints

Research targets unmodified Windows x86 build12340. Static instruction review,
not execution/captures. Native SHA256
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`;
LLVM18.1.3 full `.text` disassembly in ignored cache; Binana revision
`722143ab4d4d007e05ca7e40b5403ceabd7f2cbf`.
Verified checkout HEADs: wow_messages
`c649e09477528a36472f8c05baff60c0fc7db4d6`, AzerothCore
`015976f5298ad374c4e6f8a8d22665946cb4ec32`.

## Frozen contracts

Bodies exclude opcode/header. All words little-endian. Packed GUID is one
mask plus its selected octets; noncanonical selected-zero octets decode and
canonical output omits them. MovementInfo reuses corrected SPEC-018 contracts:
30–88 bytes, raw u32 fall time, physical jump slots A/B, independent conditional
transport/pitch/jump/spline fields. Scalars preserve all raw bits; no speed,
height, authorization, counter matching or movement eligibility policy.

| Opcode | Admitted direction | Body field order | Canonical length | Independent fixture base |
| --- | --- | --- | --- | --- |
|033E SMSG_MOVE_SET_CAN_TRANSITION_BETWEEN_SWIM_AND_FLY|S→C|packed mover GUID; counter:u32|5–13|S020-033E-SC|
|033F SMSG_MOVE_UNSET_CAN_TRANSITION_BETWEEN_SWIM_AND_FLY|S→C|packed mover GUID; counter:u32|5–13|S020-033F-SC|
|045D CMSG_FORCE_PITCH_RATE_CHANGE_ACK|C→S|packed mover GUID; counter:u32; MovementInfo; rate:f32 bits|39–105|S020-045D-CS|
|0518 MSG_MOVE_SET_COLLISION_HGT|S→C|packed mover GUID; MovementInfo; height:f32 bits|35–101|S020-0518-SC|

Complete local decoders reject every strict prefix and trailing byte. Native
exact-EOF policy unknown. No count, remainder array or input-driven allocation.
Owned output reserved before writes; returned errors expose no partial output
and change no caller state. No server045D or client0518 body admitted.

## Required source comparison

Searched pinned wow_messages declarations, generated Wrath/shared Rust, helpers,
tests and opcode catalogs for exact names and transition enable/disable aliases.
None supplies a body declaration, codec, size implementation or fixture for
033E/033F/045D/0518. Neighboring0516/0517 are different messages, not evidence
of identical bodies. No two-source agreement on these four bodies is claimed.

AC `src/server/game/Server/Protocol/Opcodes.cpp` registers033E/033F as server
opcodes (lines961–962),045D to `HandleForceSpeedChangeAck` (1248),0518 to
`Handle_NULL` (1435). No operational AC033E/033F writer found; native receiver
is positive independent evidence, not an inferred empty body.

AC `Handlers/MovementHandler.cpp::HandleForceSpeedChangeAck` (678 onward)
reads packed GUID, u32 counter, `ReadMovementInfo`, float before policy checks.
Switch explicitly admits045D as MOVE_PITCH_RATE. Its0517 collision ACK branch
constructs0518 and calls `WriteMovementInfo`, then writes float height.
`Server/WorldSession.cpp::WriteMovementInfo` (1192 onward) starts with packed
mover GUID, then flags:u32/flags2:u16/time:u32/position and the SPEC-018 tails.
`ReadMovementInfo` (1078 onward) starts at flags: its caller already read GUID.
AC packed GUID/ByteBuffer and MovementInfo helpers were reviewed under SPEC-009/
018/019; no gameplay flag removal or float plausibility check becomes validity.

## Native033E/033F receiver

`CGUnit_C__Initialize` registers033E at0074269C/007426A1 and033F at
007426AC/007426B1 to `OnForceMoveChange`00732450..007324A3. Callback reads
packed GUID through0076DC20 at0073245F, resolves unit and calls007307A0.
Unknown-unit return is discard policy, not an alternate short body.

007307A0 reads u32 via0047B3C0 at007307C2 before opcode switch.
For033E/033F, first switch routes through00730A04; subtract02DC, read byte
map00730CA0 and dword table00730C84. Physical map bytes at00730D02/00730D03
are02/03; corresponding dwords at00730C8C/00730C90 are00730AD1/00730AF1.
These cases pass boolean1/0 and the already parsed counter to006EF150,
then return without more wire reads.006EF150..006EF1AF queues local movement
event and preserves counter; it does not read CDataStore. Thus no boolean,
MovementInfo or float follows the counter on these server commands.

## Native045D sender

`CMovement_C__FlushMoveEvent`006ED0F0 has pitch case006ED348..006ED374,
loading pitch float, queued counter and scalar metadata, selecting045D at
006ED36F, joining006ED703 and calling007413F0 at006ED70A.
007413F0 routes ACKs through `IsAckMessage`00990420, then forwards scalar
and counter at00741529..00741544 to0071F0C0. That function calls outer builder
0071EF80 at0071F134. Builder0071EF80 writes opcode at0071EF94, packed mover GUID through0076DD00 at
0071EFAC, calls `AckMessageNeedsIndex`00990370 at0071EFB2, then writes u32
counter at0071EFC4.009903CF explicitly selects045D. It then calls007164B0
at0071EFF7, which obtains shared movement state and calls004F4ED0 (SPEC-018
writer) at007164F9. Tail selector007151F0 explicitly selects045D at00715228;
0071F007..0071F010 appends one f32 through0047B160. No full GUID substitution,
apply boolean or additional pitch word. Native and exercised AC reader agree.

## Native0518 receiver

Registration0074243A/0074243F selects callback00741B00..00741B56. Callback
reads packed mover GUID via0076DC20 at00741B0F and calls
`CGUnit_C__OnSpeedChangeEvent`007406A0 at00741B3F. Handler reads MovementInfo
via004F4D40 at007406BB, then exactly one float via0047B440 at007406D0,
before local-mover branch. Both branches explicitly select0518 at00740813/
00740981, applying parsed height through006EE7B0/006EE810; no further reads.
This agrees with AC's exercised0517→0518 broadcast writer. Native C→S0518
is not inferred from MSG name. No missing-handler exclusion used.

## Independent fixture derivation and obligations

Synthetic bodies, not oracle encoder output. Sparse mover A100000000000023
encodes `81 23 a1`; counter87654321 encodes `21 43 65 87`, distinctly different
from transport GUID/time words. `transition-control.hex` is seven bytes.
Base MovementInfo literal is30 zero bytes. `pitch-rate-ack.hex` appends raw
negative-zero rate `00 00 00 80` after prefix+MovementInfo (41 bytes total).
`collision-height-update.hex` appends raw NaN `45 23 c1 7f` after mover+
MovementInfo (37 bytes). Shared SPEC-018 `shapes.tsv` independently specifies
130 conditional records; test adapters prefix/suffix those literal records for
both nested codecs, not bytes produced by their encoders. Stable IDs append
`-{READ,WRITE,LENGTH,PREFIX,TRAIL,UNKNOWN,BOUNDARY,DIRECTION}` to table bases.
All mask combinations, raw float words, GUID0/full/noncanonical, counter0/max,
exact lengths, all prefixes, forbidden tails and arbitrary/structured properties
are exercised by seventeen codec tests across both delivered increments;
one additional named fixture-reader regression covers compact-versus-spaced
hex (retained minimized proptest seed). Local `make check` passes nightly
format, all-target/all-feature Clippy, all tests including architecture/doctests
and warning-denied rustdoc. Fuzz infrastructure absent; no fuzz assurance claimed.

These four positive admissions are supplemented by [final contracts](contracts.md)
and [bounded catalog review](catalog-review.md), closing the other90 rows.
This document itself makes no catalog-only exclusion or exhaustive absence claim.
