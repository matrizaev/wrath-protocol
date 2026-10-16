# SPEC-022 final contracts and bounded admission review

Supersedes provisional gates in [native-review.md](native-review.md). Pins,
identity, physical dispatch tables, exact functions and source gaps remain there
and in [README.md](README.md). Static manual review, not capture/execution or
whole-program absence proof. No native exact-EOF assurance. All local complete
codecs reject tails, preserve raw catalogs/float words, and leave caller state
unchanged on returned errors; no partial output escapes.

## Final admission

16 admitted slots /17 directions;3 reviewed catalog-only/nonblocking slots.
Directions omitted below are not guessed codecs. New concrete native evidence
reopens bounded exclusions. All integers/float words little-endian. Lengths
exclude opcode/header. P=canonical packed GUID1..9; M=SPEC-018 MovementInfo30..88.

| Opcode | Direction | Fields in wire order | Bytes | Independent fixture base |
| --- | --- | --- | ---: | --- |
|0008|C→S|time:u32,map:u32,unknown:u64,XYZO:f32×4|32|WORLD-TELEPORT-NATIVE-WRITER|
|0009|C→S|raw CString, including NUL|1+name bytes|S022-0009-CS|
|003E|S→C|map:u32,XYZO:f32×4|20|S022-003E-SC|
|003F|S→C|map:u32, optional transport-entry:u32 + transport-map:u32|4 or12|S022-003F-SC-{ABSENT,PRESENT}|
|0040|S→C|map:u32,reason:u8, argument:u8 iff reason7/8/9|5 or6|S022-0040-SC-{PLAIN,EXPANSION,DIFFICULTY,UNIQUE}|
|00C5|S→C|P,movement:M|31..97|MOVE-TELEPORT-SERVER-TO-CLIENT-BASE|
|00C6|C→S|XYZO:f32×4|16|S022-00C6-CS-NATIVE-PORT|
|00C7|C→S|P,counter:u32,time:u32|9..17|S022-00C7-CS|
|00C7|S→C|P,counter:u32,movement:M|35..101|S022-00C7-SC|
|00DC|C→S|empty|0|S022-00DC-CS|
|0155|S→C|XYZ:f32×3,map:u32,area:u32|20|S022-0155-SC|
|0157|S→C|first:u32,second:u32 (semantics not established)|8|S022-0157-SC-TWO-WORDS|
|0158|S→C|full GUID:u64,area:u32|12|S022-0158-SC|
|01B5|C→S|full GUID:u64|8|S022-01B5-CS|
|0200|S→C|error:u32|4|S022-0200-SC|
|02EB|S→C|full GUID:u64, no area|8|S022-02EB-SC-NO-AREA|
|0370|C→S|raw control octet|1|S022-0370-CS|

Literal inputs and separately constructed writes exercise READ/WRITE/LENGTH/
PREFIX/TRAIL/UNKNOWN/BOUNDARY/DIRECTION suffixes for each base. Nested C5/C7
server bodies also exercise all130 independent SPEC-018 shapes, not merely base
round trips. Native GUID decoding accepts selected-zero octets; output omits them
canonically. P/M lengths describe canonical output, not rejection of noncanonical
packed encodings.

003F has no boolean/presence byte: nonempty remainder after map selects exactly
two words. Four-byte prefix of a12-byte body is independently valid. Reject
partial selected tails and bytes beyond12.0040 branch arguments are raw octets,
not DungeonDifficulty for all three cases. Native switch/default and AC default
write no tail for all other reason values, so preserve unknown reasons with no
argument; constructor rejects mismatched reason/argument presence. No hidden DBC,
string255 or coordinate cap.0370 retains every octet without claiming a universal
boolean interpretation: AC ByteBuffer::operator>>(bool&) uses signed-char `>0`,
not `!=0`. Its bool conversion is application interpretation; no tail varies by
control value.0200 has no layout-selected suffix, so preserve full u32 errors.

## Mandatory source/helper comparison

Per-message definitions, generated read/write/size and fixture applicability were
inspected at the pins in native-review. Relevant source codec paths are Wrath
`{cmsg_world_teleport,smsg_new_world,smsg_transfer_pending,smsg_transfer_aborted,
msg_move_teleport_server,msg_move_teleport_ack_server,smsg_bindpointupdate,
smsg_playerbound,smsg_lfg_teleport_denied,smsg_binder_confirm,cmsg_lfg_teleport}.rs`
and shared `{cmsg_teleport_to_unit,msg_move_teleport_ack_client,
msg_move_worldport_ack,cmsg_binder_activate}_vanilla_tbc_wrath.rs`, plus shared
`msg_move_teleport_cheat_server_tbc_wrath.rs`. No0157 body exists in gtker.
Native-review records source test gaps and older-build examples separately.

Operational AC paths: MiscHandler::HandleWorldTeleportOpcode; Player::TeleportTo
both transport branches; Player::SendTransferAborted; Unit::SendTeleportPacket;
Player::SendTeleportAckPacket; MovementHandler::HandleMoveTeleportAck and
HandleMoveWorldportAckOpcode; Player::SendInitialPacketsBeforeAddToMap;
Spell::EffectBind; NPC::Hello::Read and HandleBinderActivateOpcode;
WorldSession::SendLfgTeleportError/HandleLfgTeleportOpcode; Player::SetBindPoint.
Missing0009/C6/0157 paths are explicitly supplied by original-client instructions,
not claimed two-source body agreement. Native tables confirm0157/02EB corrections.
AC PositionXYZOStream writes four floats; ByteBuffer numeric and ObjectGuid helpers
use LE/full8 or explicit packed-mask serialization as already reviewed by
SPEC-009/018. Shared movement branches retain SPEC-018 integer fall-time/physical
jump slots and no gameplay filtering.

## ACK alternate-path closure

Reviewed standard object-manager initialization004D7750..004D77DC, constructor
004D6170..004D628C and getter004D37C0..004D37DB. Constructor+c8 gets its argument;
standard sole direct constructor caller passes0 at004D778C. Full-text constructor
call search has one direct caller; initialized-image absolute-pointer search has
none. Relevant ClntObjMgr routines show no second player-type setter/initializer.
Thus standard unmodified connection uses packed queued ACK. Alternate full-GUID
0072D35F branch requires nonzero manager type not provided by reviewed native
initialization; it is not admitted as a second ordinary wire form. This is bounded
target applicability review, not a claim of unreachable code in every environment.
New concrete alternate initializer/type-write evidence reopens it. Keep candidate
literal under unresolved as historical research, not accepted/rejected packet.

Predicates00990370/00990420 explicitly include C7 and return1;0071EF80 therefore
writes counter after P, and007164B0's C7 special case writes only timestamp.
No MovementInfo is written for this client ACK. Server C7 still contains M.

## Opposite directions and three catalog-only rows

Bounded receiver/console review reuses [SPEC-020](../spec_020/catalog-review.md)
and its [computed-producer recheck](../spec_020/native-computed-opcodes.md), with
SPEC-022-specific physical paths/literals in native-review. In particular review
includes lower registration006B0B80→00631FA0, dispatch00631FE0, connection
switch00464F50, eight nonstatic registration callsites (unrelated selectors),
complete unit/player registrations and object-mirror versus network handlers.
Console command dispatch/CVar/fallback do not manufacture arbitrary wire opcodes;
actual callbacks are reviewed separately (port/charmport/worldport/setrawpos).
Forwarders006B0B50/00632B50 send existing stores, not opcode names.

Outgoing movement producers006ED0F0 and006EF860, GetMoveEvent opcode helper
006E9870, queued/deferred builders007413F0/0071F0C0/0071EF80 and their callers
have the concrete operand domains reviewed in SPEC-020. None producesC5.
C5 literal hits are original receiver registration/shutdown, InvUpdate object
lookup source-lineC5, texture allocation source-lineC5, console formatting size,
codec arithmetic or embedded table bytes; no client endpoint. Original C5
receiver/AC sender remain positive S→C evidence. Close gtker C→S candidate as
reviewed nonblocking opposite direction, not a guessed client echo.

C6 S→C and DC S→C have no matching receiver in reviewed network registrations,
lower connection dispatch or operational AC writers. C6's positive native port
sender overrides gtker direction annotation. DC LoadNewWorld writes opcode alone
and sends; its741DD4/742096 hits are object mirror-field callbacks, not network
receivers. Other DC corpus hits are stack/stride/local-format/constants, not
packet parsing. Close both opposite-direction candidates as reviewed nonblocking.

0154 CMSG_SETDEATHBINDPOINT,0156 CMSG_GETDEATHBINDZONE,032E
MSG_DELAY_GHOST_TELEPORT: exact source occurrences are catalog metadata/NULL
registrations only, no bodies/codecs/tests. Native exhaustive literal findings
are enumerated individually in native-review; none is an opcode producer. Adjacent
bind senders use01B5; server bind receivers use0155/0157/0158/02EB. Full original
player/unit registration and reviewed lower/indirect routes have no matching
0154/0156/032E endpoint. Ghost032E sole hit is ObjectMgrClient.cpp free-call
source line. Reviewed console callbacks do not originate these values. No further
concrete unresolved indirect producer was identified. **All three are reviewed
catalog-only/nonblocking**, not codec-supported and not universal absence proof.
Retain their opcode metadata without typed messages, guessed empty bodies or
opaque successes. New concrete build-specific endpoints reopen each row.

## Resource/failure and assurance limits

Fixed forms allocate only bounded output; CString checks terminator/EOF before
owned allocation; nested M/P reuse checked shared codecs. No counts/compression,
runtime state machine, new dependency, byte helper or generator is introduced.
No caller buffer mutation or irreversible state advancement. Truncation, trailing,
invalid selected argument presence, primitive/nested movement and allocation
failures retain typed sources. Property tests supplement independent literals;
fuzz infrastructure/hosted CI remain unavailable. Gates and implementation status
are recorded by the owning spec, not inferred from this research record.
