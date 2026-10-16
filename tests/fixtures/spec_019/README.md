# SPEC-019 player movement evidence and fixtures

Target: unmodified Windows x86 WoW 3.3.5a build12340. Payload bytes only,
except independently assembled framing expectations in `tests/spec_019.rs`.
All fixtures are synthetic, not captures or oracle encoder output.

## Reviewed sources and native identity

- wow_messages/matrizaev fork actual HEAD:
  `c649e09477528a36472f8c05baff60c0fc7db4d6`.
- AzerothCore actual HEAD: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
- Native image SHA-256:
  `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.
  Read local `.upstream/native-12340/README.md` and `manifest.json`: LLVM18.1.3
  complete `.text`, VMA00401000/size005DD3B3, disassembly SHA-256
  `cfb4c98f727135309b699f3a6ac7ffab7e6928a30a3df68b7e3195cf14f23e2a`;
  Binana profile
  `722143ab4d4d007e05ca7e40b5403ceabd7f2cbf`. Static instruction review only.

For each of the 23 ordinary names below, inspected its
`wow_message_parser/wowm/world/movement/msg/<lowercase-name>.wowm` Wrath
`msg` declaration and
`wow_world_messages/src/world/wrath/<lowercase-name>.rs`.
Every generated runtime file is87 lines and its `read_inner`, `write_into_vec`,
`size`, `ClientMessage` and `ServerMessage` implementations are identical after
normalizing message name/opcode/error context/doc locator. They read packed GUID
then MovementInfo; range31..97; size is packed-GUID size plus nested size.
No Wrath runtime test module is attached. Source fixtures in older declarations
are1.12, not Wrath evidence. Full field review, rather than older client layouts,
establishes GUID in **both** directions.

Shared helpers reviewed: `util/functions/shared.rs::{read_packed_guid,
write_packed_guid,packed_guid_size}`, Wrath `transport_info.rs::{read,
write_into_vec,size}`, `movement_info.rs::{read,write_into_vec,size}` and
mask presence/size helpers; `manual/wrath/movement_info.rs` is an update-block
conversion, not an alternate packet codec. `common_movement_3_3_5.wowm`
defines the six physical mask bytes and all tails. Reuse corrected SPEC-018:
fall time u32, physical jump slots z/A/B/XY, pitch four bytes, no reverse-bits
clearing helpers. Do not copy reference nested-size bug or trig labels.

AC `Server/Protocol/Opcodes.cpp` registers all23 ordinary names to
`WorldSession::HandleMovementOpcodes`. In `Handlers/MovementHandler.cpp:362–415`,
that function reads packed GUID, then calls `ReadMovementInfo`, and later
constructs an output packet with **the received opcode**, `WriteMovementInfo`,
and `SendMessageToSet`. This operational shared path applies to each registered
row; direct spelling of a separate sender for each name is unnecessary.
`Server/WorldSession.cpp::ReadMovementInfo:1078–1114` and
`WriteMovementInfo:1192–1230` show that writer includes mover GUID and reader
expects caller to have consumed it. Their mask predicates/widths match corrected
SPEC-018. AC's identity/teleport/position/speed/anti-cheat tests and flag removal
are application policy, not syntax. ObjectGuid packed operators and ByteBuffer
packing use mask + low-to-high selected octets; PositionXYZOStream is four f32s.

034A is different: neither a Wrath wow_messages declaration/runtime codec nor
an AC body reader/writer was found. AC `Opcodes.h:872` names it;
`Opcodes.cpp:973` is STATUS_NEVER/Handle_NULL. These facts do not establish
absence. Original receiver below supplies positive native contract; **no
AC/gtker agreement is claimed for this row**.

## Per-row native admission

All addresses below hexadecimal VAs. Native `CGUnit_C::Initialize` registers
all24 at listed SetMessageHandler calls with callback00741B60. Its range
00742220–00742BA2 was inspected alongside matching Shutdown00742BB0
unregistrations. Callback00741B60–00741BB5 reads packed GUID at00741B6F,
resolves unit, then calls00740D30 at00741B9F. Missing-unit branch moves cursor
to packet end and returns zero: discard policy, not an empty-body alternative.

`CGUnit_C::OnMoveEvent`00740D30–007410A6 always calls shared reader004F4D40
at00740D4B **before** opcode dispatch. Listed case addresses below are decoded
from byte map00741118 and target table007410AC;034A uses map00741170 and
table0074115C. Owned cases pass timestamp and parsed state to motion handlers,
not a trailing-wire reader. Ascend/descend cases are explicit comparisons.
All owned paths finish at00741084–007410A6; no owned case adds a wire tail.

| Opcode | Native name (MSG_MOVE_ prefix) | Register call | Receive case | Client sender opcode operand | Final admission / fixture base |
| --- | --- | --- | --- | --- | --- |
| 00B5 | START_FORWARD | 00742230 | 00740D8A | 006EFA9B | C↔S / S019-00B5-{CS,SC} |
| 00B7 | STOP | 00742250 | 00740DB8 | 006EFB12 | C↔S / S019-00B7-{CS,SC} |
| 00B8 | START_STRAFE_LEFT | 00742260 | 00740DCD | 006EFB49 | C↔S / S019-00B8-{CS,SC} |
| 00B9 | START_STRAFE_RIGHT | 00742270 | 00740DE4 | 006EFB7B | C↔S / S019-00B9-{CS,SC} |
| 00BA | STOP_STRAFE | 00742280 | 00740DFB | 006EFBAD | C↔S / S019-00BA-{CS,SC} |
| 00BB | JUMP | 007422C3 | 00740E10 | 006EFCF5 | C↔S / S019-00BB-{CS,SC} |
| 00BC | START_TURN_LEFT | 007422D3 | 00740E25 | 006EFD2C | C↔S / S019-00BC-{CS,SC} |
| 00BD | START_TURN_RIGHT | 007422E3 | 00740E38 | 006EFD5E | C↔S / S019-00BD-{CS,SC} |
| 00BE | STOP_TURN | 007422F6 | 00740E4B | 006EFDE3 | C↔S / S019-00BE-{CS,SC} |
| 00BF | START_PITCH_UP | 00742306 | 00740EEF | 006EFF60 | C↔S / S019-00BF-{CS,SC} |
| 00C0 | START_PITCH_DOWN | 00742316 | 00740F02 | 006EFF94 | C↔S / S019-00C0-{CS,SC} |
| 00C1 | STOP_PITCH | 00742326 | 00740F15 | 006F0025 | C↔S / S019-00C1-{CS,SC} |
| 00C2 | SET_RUN_MODE | 00742336 | 00740E60 | 006EFE31 | C↔S / S019-00C2-{CS,SC} |
| 00C3 | SET_WALK_MODE | 00742346 | 00740E77 | 006EFE6E | C↔S / S019-00C3-{CS,SC} |
| 00C9 | FALL_LAND | 007424C2 | 00740F2A | 0073D4ED | C↔S / S019-00C9-{CS,SC} |
| 00CA | START_SWIM | 0074246F | 00740FA9 | 006EFEF9 | C↔S / S019-00CA-{CS,SC} |
| 00CB | STOP_SWIM | 00742482 | 00740FBE | 006EFF2E | C↔S / S019-00CB-{CS,SC} |
| 00DA | SET_FACING | 00742369 | 00740E9F | 006EFEA7 | C↔S / S019-00DA-{CS,SC} |
| 00DB | SET_PITCH | 00742379 | 00740EB4 | 006E93B3 | C↔S / S019-00DB-{CS,SC} |
| 00EE | HEARTBEAT | 007424B2 | 00740F2A | 006EFCB6 | C↔S / S019-00EE-{CS,SC} |
| 034A | UPDATE_CAN_TRANSITION_BETWEEN_SWIM_AND_FLY | 007424E5 | 00740FE8 | none admitted | S→C / S019-034A-SC |
| 0359 | START_ASCEND | 00742293 | 00740FFD | 006EFBEC | C↔S / S019-0359-{CS,SC} |
| 035A | STOP_ASCEND | 007422B3 | 0074103D | 006EFC60 | C↔S / S019-035A-{CS,SC} |
| 03A7 | START_DESCEND | 007422A3 | 0074102A | 006EFC26 | C↔S / S019-03A7-{CS,SC} |

Native C→S review is independent of server echo: sender operands in
`CMovement_C::UpdatePlayerMovement`006EF860 through006F003E route through
`CGUnit_C::ProcessLocalMoveEvent`007413F0–007416A4 or directly0071F0C0.
Pitch006E9380–006E9436 supplies00DB; fall callback0073D4A0–0073D529 supplies00C9.
ProcessLocalMoveEvent eventually calls0071F0C0 at00741544; queuing/coalescing
branches are caller runtime policy, not alternate body schemas.
Builder0071F0C0–0071F209 invokes0071EF80, then sends at0071F1C8 via
ClientServices::Send006B0B50–006B0B79 (forwards CDataStore to00632B50).
Builder0071EF80–0071F05D writes opcode u32 at0071EF94, mover packed GUID at
0071EFAC, and record through007164B0 at0071EFF7. ACK selector00990370–0099041F
selects no owned opcode, so **no counter** is inserted. Speed-tail selector
007151F0–00715261 also selects no owned opcode, so **no speed** is appended.
0071F16A–0071F19B adds vehicle fields only for049B, not owned rows.
007164B0–00716506 has an00C7 ACK special case, otherwise invokes GetMoveStatus
006E90E0–006E9101 and writer004F4ED0–004F504A. Local-mover eligibility helper
0071EF20–0071EF70 contains no serialization; rejected sends do not imply a
shorter wire form. Packed GUID helpers0076DC20–0076DD14 iterate exactly eight
bits; selected zero octets are accepted and canonical writer omits zeroes.

### 034A positive receiver, not catalog-only

Map byte00741209 is03; target table00741168 is00740FE8. This case passes parsed
state to006EF1C0 at00740FF3. Function006EF1C0–006EF220 reads extra mask at
state+14, bit4000; calls006ED990–006EDA5D with timestamp/state, then sets or
clears in-memory extra bit4000. It reads **no separate wire boolean, counter or
speed**. Common record was already consumed before this call. Remaining helper
work schedules/applies parsed motion state; no CDataStore cursor is passed.
Therefore body is packed GUID + MovementInfo, S→C. There is positive receiver
proof even though AC has no sender and gtker has no layout. No C→S candidate
is admitted: name prefix alone is not direction evidence. Two exhaustive
literal hits are007424E0 registration operand and00742D69 clear registration;
neither is a client sender. Do not label entire row catalog-only or invent a
client codec. New concrete C→S evidence would require reopening that direction.

## Frozen body contract and boundaries

Let G be outer packed GUID length1..9; movement starts at offset G.
All multibyte scalars little-endian. Independent optional sections, in order:

| Offset relative to G | Field | Width / predicate |
| --- | --- | --- |
| 0 | primary mask | u32 |
| 4 | extra mask | u16 |
| 6 | timestamp | u32 |
| 10 | x/y/z/orientation | four raw f32 words,16 bytes |
| 26 | transport | only primary0200; packed GUID +16 XYZO +u32 time +u8 seat; extra0400 adds u32 time2 **inside** transport |
| after transport | pitch | one raw f32 if primary intersects02200000 OR extra0020 |
| after pitch | fall time | always u32 |
| after fall | jump | four raw f32 z/A/B/XY only primary1000 |
| after jump | spline elevation | one raw f32 only primary04000000 |

Native reader004F4D40–004F4ECC and writer004F4ED0–004F504A were rechecked for
all predicates and widths; integer fall calls004F4E74/004F4FE3; interpolation
bit clearing004F4E11 is native in-memory behavior, not a wire canonicalization.
Formula: G +30 +transport(0 or innerG+21+[0/4]) +pitch(0/4)
+jump(0/16)+spline(0/4), maximum97. Both GUID loops bounded8; no wire count,
variable allocation or remainder loop. All masks/raw scalar bits survive.
Exact native EOF rejection remains unknown; local complete-body contract
rejects trailing bytes. Native unit lookup, position/mover restrictions and
sender runtime availability never become codec validation.

## Extractor/index and literal review

Ran `extract-message-evidence.py <each full name>` both normally and with
`--all-literals --max-refs 10000`, covering all24 table rows. Reviewed handler
map, function-name overlaps, focused immediates, send-call correlations and full
`.text` addresses, not only saved excerpts. Ordinary movement's send path falls
outside focused transport-name heuristic: almost every focused query is empty.
Single focused00B8 hit0046740D is destructor allocation/free diagnostic, not a
packet writer. This demonstrates why index misses cannot establish absence.

Exhaustive literal counts per opcode (including unrelated constants):
00B5=32;00B7=21;00B8=29;00B9=8;00BA=14;00BB=31;00BC=40;00BD=16;
00BE=11;00BF=12;00C0=133;00C1=27;00C2=9;00C3=8;00C9=16;00CA=14;
00CB=8;00DA=8;00DB=14;00EE=37;034A=2;0359=4;035A=5;03A7=4.
These503 hits are not503 endpoints. Material owned registration, unregister,
selector, sender and receive-dispatch hits are covered above. Other plausible
hits divide into these reviewed dataflows, not guessed codecs:

- Shared event IDs in006E9870 GetMoveEventMsgId,006E9980 Halt,
  006EB0B0 CallMoveEventHandlers,006E96C0 OnJumpSpline,
  006E9C30 PlotUnitSplineMovement,006EE940 swim-local state,
  0073B9xx/0073Dxxx/0073ED10 motion notifications,007219F0/00721AC0
  turn/pitch coalescing and0072BDB0 attack-icon processing feed local motion
  state/common builder, not different wire prefixes.00BF/00C0/00C1 animation
  comparisons and00BB event-cache words are local event/animation state.
-00B7 in006FD80A trajectory and0080B466 SendCast calls0071F060; that wrapper
  writes optional-presence octet and delegates packed mover/record emission to
 0071EF80 for an embedded cast/trajectory movement block. It does not establish
  an extra octet in standalone00B7. These parent codecs remain later-spec work.
-00EE in006DBF8E AreaTriggerCheck and0071176B/007117FA/00711816 gameobject
  use invokes movement scheduling/common builder before unrelated message
  construction.00CA/00CB in009904F8/009904FF are the send-policy selector,
  not a body writer. No034A client operand appears in any of these paths.
- UI/event dispatch, not network:00B5 at0052C444/0052D880/00572D7E/
 006CC38D/006D8DB7;00B7/00B8 at0052C840/0052C82C;
 00B9 at0052BE6E/0052BEB6/00591524;00BA at005915A7;
 00C1 at005914F6 and005D2F0D/14/23;00CA/00CB at0058749C/005876D4.
  Calls615020 or5216F0 are event/error dispatch. Adjacent ClientServices::Send
  in the function belongs to a different opcode, not the literal UI ID.
- Formatted Lua/UI errors pass format/source pointers through0081B530:
 00521885/5E (00BB/00BC),005ADAD2/005ADBEB/005ADD77/005AF7B1 (00BB),
 0052691E/0059156D (00BC),004FECB1/0050218E/00502219/
 00508C70/00508CF8/005092FE/00509389 (00BD),0050A0F5 (00BE),
 0050391D (00C9). Equipment packet send correlation is unrelated to these
  formatted-error arguments.
- Diagnostic source-line/object-lookup operands: connection support
 0046C216/0046D02F/0047278A/0046740D/0046D046/0046E4C8/
 00469E34/0046D0F0/00472805/00470BC8/0046D1C7/0046ABB1;
 007FA5B4 is line035A with source-file pointer and object lookup004D4DB0.
 Allocation/free source-line arguments call0076E540/0076E5A0 (e.g.
 005017AC,0049A4B6,004A8024,00466593,00572345,005A3F12,
 008149B6,005620F2,0083D75B/7E,004CDFAB,0079EF1A,00871BE3,
 004F3DF8,00887C8D). Object lookup source lines use004D4DB0
 (0057440E,0074BA8C,0060AAF8,005D9B4A,007593A1,0058AE61,
 005EF74E,005EED7C,0076350B,005C50EC,00572F22,005C497C,
 005EF84C). The literal does not reach a CDataStore word writer.
- Platform/network-system support errors at00455266/00455391/0077123F/
 008E4E94 compare OS error183, not opcode;0086A2C8 is window-message routing.
  Runtime support debug operands in008Exxxx/0090xxxx/0091xxxx/009451F0
  call008CFF30/008CFFF0 with source pointers. Not game packet builders.
-00BB spell error sentinel007FE190/008102EF and comparisons007FEDAA/
 007FEEB0,0080D0B3/0080D217/0080E74F are cast-result/error handling;
 00CA/00C1 at008FEBxx are runtime character classification, not movement.
- Rendering/catalog/helper numeric constants: JPEG DCT multiplier181 in
 004B3942–004B3F3B; JPEG markers004AD487/004AD0AB/004AD7B3 and
 004ADA61/7D/92/99; shader/capacity/GPU state in006Axxxx;
  model/terrain/record strides and stack allocations throughout0078xxxx–
 007Cxxxx/0081xxxx–0083xxxx/008Axxxx–008Bxxxx/009Cxxxx;
  PCRE/UTF8 masks192 in0083F190–0084783F; zlib code-length tests191 in
 00778331/75/0077841D/4D; Unicode tables007E131D; SIMD shuffle238 in
 00891CAA–00894694. Other arithmetic-only hits are stack/record offsets,
  compare constants or shift masks, not serializer operands. `out`/`int`
  immediates in linear disassembly and jump-table byte interpretations are
  not native call/control-flow evidence.

Native function-name overlaps (19 for00B5/00B7) include frame resize and camera
view functions as well as actual movement script/local handlers. They do not
supply competing body contracts. Script_MoveForwardStart/Stop are UI entry
points, not alternate serializers; actual outgoing builder is traced above.
No universal search-completeness or native execution claim is made. Static
linear decode can mistake embedded data for instructions. Positive instruction
paths, not symbol names or absent emulator handlers, establish all24 admissions.

## Independent fixture matrix and test obligations

`base.hex` is33 bytes: mover A100000000000023 (`81 23 a1`), primary80000003
(opposing motion plus high bit), extra8000, timestamp11223344, XYZO words
80000000/7FC12345/7FA54321/FF800000, integer fall time01020304.
It is an independent literal, not a roundtrip result.

For every per-row fixture base above, concatenate literal mover prefix
`81 23 a1` with each explicitly selected row of
[shared literal shapes](../spec_018/shapes.tsv). Stable IDs:
`S019-OPCODE-DIRECTION-S018-MI-SHAPE-{READ,WRITE,LENGTH,PREFIX,TRAIL,UNKNOWN}`.
This compositional corpus is fixed literal data; no production/oracle encoder
constructs expectations. It covers130 shapes per body,47 directions, with
independently constructed public expected fields. Transport and mover GUIDs
are deliberately different; pitch triggers include all eight combinations;
transport/interpolation/jump/spline are independent. All strict prefixes fail
with typed truncation; full extra byte fails with exact-boundary error.

Named regressions in `tests/spec_019.rs`: each ordinary row has its own
`*_both_directions` public test;034A has
`transition_native_server_receiver_admission_and_no_guessed_client_direction`
(all130 shapes,4000 bit on/off, no boolean tail, wrong client direction).
`independent_outer_guid_minimum_maximum_noncanonical_and_nested_error_context`
checks outer zero/full/selected-zero GUID, integer fall and typed opcode context.
Every message also independently constructs full outer GUID + literal88-byte
nested maximum, checks exact97 bytes/all prefixes and rejects trailing byte98.
`consecutive_plaintext_frames_keep_child_boundaries_and_opcode_identity`
checks successive client/server frames and swapping only opcodes without body
changes. Arbitrary-input property exercises all24 public decoders; structured
property varies both GUIDs, timestamp and raw float words through nested tails.
No wire count or scalar maximum-plus-one representation exists here; byte98
is trailing input, not a supported extra branch. Fuzz infrastructure remains
absent; properties are not fuzz assurance. Hosted CI unavailable.

Owning spec: [SPEC-019](../../../specs/implemented/SPEC-019-player-movement.md).
