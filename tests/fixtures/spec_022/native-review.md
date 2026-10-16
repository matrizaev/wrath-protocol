# SPEC-022 native research follow-up

Historical instruction/source research record, not capture evidence. Owning
[SPEC-022](../../../specs/implemented/SPEC-022-world-transfer-and-teleports.md) is
implemented. [Final contracts](contracts.md) supersede provisional gates and
statuses below, including catalog-only/opposite-direction and alternate ACK-path
closure. New concrete native endpoints reopen bounded dispositions.

## Identity and reproducibility

Rechecked both read-only checkouts:

- wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`.
- AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
- Original PE32 Windows x86 build12340 image, 7,704,216 bytes, SHA-256
  `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.
- Full LLVM18.1.3 text listing SHA-256
  `cfb4c98f727135309b699f3a6ac7ffab7e6928a30a3df68b7e3195cf14f23e2a`.
  Binana profile pin remains `722143ab4d4d007e05ca7e40b5403ceabd7f2cbf`.

Used `llvm-objdump -d --start-address=0xSTART --stop-address=0xEND IMAGE`
for the ranges below. Read jump tables as initialized PE bytes, mapping VA to
file offset through section headers; never interpret linear-decoded table data
as executable instructions. Existing ignored native indexes locate candidates,
not proof of endpoints or absence. No binary execution or original server proof.

## Confirmed corrections

### 00C6 has a native client sender

`msg_move_teleport_cheat.wowm:1–6` declares only S→C, four floats; shared
`msg_move_teleport_cheat_server_tbc_wrath.rs::{read_inner,write_into_vec,
size_without_header}` reads/writes/sizes16 bytes and has no source tests.
AC `Opcodes.h:228`, `Opcodes.cpp:329` has NULL inbound registration; game-source
search finds no body reader/writer. This is not body agreement or absence proof.

Original `port` callback004071D0 passes mode0 into00406F90; `charmport`
004071F0 passes mode1. At00407159..00407163, `NEG; SBB; AND 1A; ADD C6`
computes00C6 or00E0.00407187 writes the selected opcode,00407194 writes XYZ
through00406DA0,004071A5 writes orientation f32,004071B1 sends the store through
00406F40→00632B50. Four raw little-endian float words,16 body bytes; no GUID,
map, counter or MovementInfo. Local parsing/permission rules are not wire syntax.
The named-destination branch0040700B..00407042 instead writes0009 and a CString
through0047B300. These branches cannot be classified using literal C6 searches
alone. See also [SPEC-020 computed-opcode correction](../spec_020/native-computed-opcodes.md).

**C→S is admitted.** The old S→C declaration remains a direction candidate:
no matching direct native receiver registration was found. Opposite-direction
bounded review must finish before claiming S→C exclusion or admitting a codec.
Independent synthetic `S022-00C6-CS-NATIVE-PORT`: `teleport-cheat-client.hex`,16.

### 0157 is not a catalog-only exclusion

AC `Opcodes.h:373`, `Opcodes.cpp:474` supplies server registration only; no
operational game-source writer/reader. wow_messages has opcode metadata only,
no matching body declaration, Wrath/shared codec, size helper or fixture.
Neither missing path permits an empty packet or exclusion.

Original006E8855..006E885A registers0157 to006E2E90. That dispatcher loads
opcode at006E2EA9, subtracts0112 at006E2F93 and uses byte table006E41F4 then
pointer table006E4190. For0157 the byte is04 and target is006E308C.
006E308C..006E30AD calls0047B3C0 twice, then returns; no conditional tail.
Each helper reads one little-endian u32. Neither value is interpreted on this
path: use ordered raw words, not guessed area/map semantics. Complete body is
8 bytes; native exact EOF behavior is not established. **S→C admitted.**
Independent synthetic `S022-0157-SC-TWO-WORDS`: `bind-zone-reply.hex`,8, unequal
words11223344/89ABCDEF. Tests must reject four-byte guessed area-only replies.

### 02EB binder confirmation is eight, not twelve bytes

`item/smsg_binder_confirm.wowm:7–13` adds Area for Wrath, explicitly citing
arcemu. Wrath `smsg_binder_confirm.rs::{read_inner,write_into_vec,
size_without_header}` requires12 and serializes full GUID + area; no source test.
AC `Player::SetBindPoint`, Player.cpp9099..9104, emits full GUID alone (8).

Original006E8AE6 registers02EB to006E2E90. Its high-opcode dispatch subtracts
02AA at006E3C68; byte table006E444C entry for02EB is01, pointer table006E4438
selects006E3D9B.006E3D9B..006E3DC9 reads full GUID via0047B400, then invokes
006D2120 with that GUID. No area read. Null-player discard happens **after**
the GUID read and is application behavior. AC and native agree: eight-byte
full GUID only. No optional area extension; strict local decoding rejects it.
Independent synthetic `S022-02EB-SC-NO-AREA`: `binder-confirm.hex`,8, high GUID
bytes retained. This supersedes the planning appendix, not other bind messages.

## Teleport ACK applicability investigation

Normal C→S ACK remains packed GUID + u32 counter + u32 timestamp (9..17
canonical bytes). AC `HandleMoveTeleportAck`, MovementHandler.cpp292..306,
reads that order. Shared gtker `msg_move_teleport_ack_client_vanilla_tbc_wrath.rs`
reads/writes/sizes the same shape. Its attached `.wowm` fixture is tagged1.12;
generated Wrath test duplication does not change that provenance.

Native server ACK receiver007307A0 first reads counter at007307C2; opcode C7
subtractsC7 and selects byte00 at00730C54, pointer007309B9 at00730C1C.
007309C1 calls0072D2D0, which reads MovementInfo through004F4D40. The enclosing
unit dispatch supplies outer packed GUID. AC `Player::SendTeleportAckPacket`,
Player.cpp1391..1398, agrees: packed GUID, counter, shared MovementInfo.
Wrath `msg_move_teleport_ack_server.rs::{read_inner,write_into_vec,size}` agrees
on outer shape, with SPEC-018 corrections still mandatory for nested bytes.

There are **two different native outgoing paths**, not interchangeable GUID
helpers:

- Standard queued path:0072D2D0→006ED890→006ECA00 enqueues event2C;
 006ED635..006ED686 selects C7;006ED70A→007413F0→0071F0C0→0071EF80.
 0071EFAC writes packed GUID using0076DD00. Counter is conditionally appended
 through00990370 at0071EFB2..0071EFC4. Shared007164B0 explicitly special-cases
 C7 at007164BB..007164D6: only timestamp u32 is written, not MovementInfo.
- Alternate branch0072D35F..0072D3B9 writes C7, **full** GUID through0047B100,
 counter, timestamp.0047B100..0047B157 plainly advances by8, not packed output.
 Branch selector is `ClntObjMgrGetPlayerType`004D37C0, tested0072D2F7..0072D2F9.
 This cannot be dismissed as an unrelated numeric hit.

Applicability progress:004D37C0 reads current object manager+c8. Constructor
004D6170 stores its argument at+c8 (004D625F..004D6262). Standard initializer
004D7750 passes literal zero at004D778C..004D7790; exhaustive direct-call search
of cached text finds only that constructor caller, and initialized-image search
finds no absolute pointer to004D6170. This supports the standard packed path,
but alternate manager creation/type mutation and the special ACK predicate
still need a bounded explicit review before treating the full-GUID path as
inapplicable. Subsequently inspected00990370..009904DB: C7 matches explicit
comparison0099038C and returns1 at00990419 (counter present); it also matches
0099043C and returns1 at009904D4 (shared movement eligibility). The special
007164BB branch above still writes timestamp only, not MovementInfo. Do not add length-based packed/full heuristics: those bodies can
overlap. Saved `unresolved/teleport-ack-full-guid.hex` is a synthetic16-byte
candidate for that path, **not** accepted/rejected native input.

## Other reviewed field/branch findings

All scalar widths below are little-endian; catalogs do not restrict raw IDs or
IEEE-754 values. Complete local decoders must reject tails even where native EOF
policy is unknown. Reference readers' UTF-8/DBC closure/caps are not adopted.

| Opcode | Evidence inspected | Finding |
| --- | --- | --- |
|0008|Wrath `cmsg_world_teleport.rs::{read_inner,write_into_vec,size_without_header}`, both source cases; AC MiscHandler1051..1078; prior native writer dossier|32 bytes, u32 time/map, raw u64, XYZO; AC24-byte divergence retained|
|0009|`cmsg_teleport_to_unit.wowm`; shared `_vanilla_tbc_wrath.rs` read/write/size and duplicated tests; AC NULL/no body; native0040700B..00407042|raw NUL-terminated string; source fixture is1.12; source UTF-8/256-byte cap not native syntax|
|003E|Wrath `smsg_new_world.rs` read/write/constant20; AC Player.cpp1629..1636; native00403D10..00403D53|map:u32 + four f32; both AC transport/no-transport paths write identical widths|
|003F|Wrath `smsg_transfer_pending.rs` read/write/size; AC Player.cpp1609..1613; native00401480..004014CE|map:u32; optional transport:u32,map:u32 selected by remaining bytes, **not a boolean/mask**; valid lengths4/12; prefix4 of form12 is independently valid|
|0040|Wrath `smsg_transfer_aborted.rs` read/write/both size helpers and `.wowm`; AC `SendTransferAborted`,11946..11965; native00403910..00403B29 plus jump table00403B2C|map:u32,reason:u8, one raw argument:u8 only for7/8/9; no DungeonDifficulty closure for expansion or unique-message arguments|
|00DC|shared `msg_move_worldport_ack_vanilla_tbc_wrath.rs` read/write/size, no tests; AC `HandleMoveWorldportAckOpcode`45..49; native `LoadNewWorld`00403CA6..00403CD0|C→S opcode-only confirmed; gtker S→C remains candidate pending opposite-direction review|
|0155|Wrath `smsg_bindpointupdate.rs` read/write/constant20; AC Player11765..11769 and SpellEffects6334..6340; native006E3077→006CEEC0..006CEF0F|XYZ floats, map:u32, area:u32; no orientation|
|0158|Wrath `smsg_playerbound.rs` read/write/constant12; AC `Spell::EffectBind`6345..6348; native006E34AB..006E34C1|full GUID:u64 then area:u32,12 bytes|
|01B5|shared `cmsg_binder_activate_vanilla_tbc_wrath.rs` read/write/constant8; AC NPCPackets.cpp `Hello::Read` and NPCHandler293; native006D221C..006D2257|full GUID:u64,8 bytes|
|0200|Wrath `smsg_lfg_teleport_denied.rs` read/write/constant4; AC `SendLfgTeleportError`636..642|u32 error, no selected tail; source enum closure is not wire validity|
|0370|Wrath `cmsg_lfg_teleport.rs` read/write/constant1; AC `HandleLfgTeleportOpcode`143..150|one raw octet; preserve raw bits, do not copy source enum0/1 closure or server-specific bool conversion|

No attached Wrath source tests exist for003E/003F/0040/C5/C7-server/0155/0158/
01B5/0200/02EB/0370. Old-version declaration examples do not establish Wrath
fixture coverage. Vector/GUID/MovementInfo helper reviews remain owned by
SPEC-009/018; no new byte engine or dependency is needed.

Native abort jump-table targets for reasons1..16:
`40397B 403989 403997 4039A5 403B0D 4039B3 4039C1 403A18 403A6F 403AA7
4039FC 403997 403997 403997 403A0A 403AB2`.
Only7/8/9 read an extra octet. Map lookup can discard before those reads;
that is game-content policy, not permission to accept a truncated selected tail.
Source/server do not prove all unknown reasons are valid native syntax; freeze
unknown-reason policy separately before implementing this layout selector.

## Catalog-only research progress — not final dispositions

0154/0156/032E have no matching wow_messages bodies/codecs/helpers/tests.
AC occurrences are catalog/NULL registration only (`Opcodes.cpp`471/473/945).
No direct original receiver registrations were found for these three values.
The exhaustive literal index was checked, not just transport-symbol heuristics:

-0154: stack sizes at00425856/0074DA75/0077A566/0089C6F6; geometry offsets
005CC87D/00798955/00799AE2/00799CDA/007A51A7/007B57B1/007C1539;
004A9005 is a local signed-word table;0056656A frees UIMacros storage with
source-line0154;0057B8E1 emits a UI event;005CF428 emits a petition UI event;
00633EC9 is DBClient source-line metadata.008E7E99/008EB019/009221BE are
FMOD allocation/free/debug-source arguments (original source strings checked);
0095E43E is a local format comparison;009C1F0B reports `Bad address from Creep`
with `CreepTendril.cpp` line0154, not a packet.
-0156:0052663D,006B3DB9/006B559A/006B78E3/006B7AB3/006B81D8 call UI event
emitter0081B530;005CF7F3 calls UI event helper005216F0;00633EEB is DBClient
source-line metadata;0095E437 is the same local format comparison as0154.
-032E: sole immediate004D4101 is source line032E accompanying original string
`.\\ObjectMgrClient.cpp` in free call0076E5A0; no opcode writer/network send.

Relevant adjacent bind paths are operational, but use01B5/0155/0157/0158/02EB;
0157's positive reader above prevents blanket exclusion of the cluster.
These screens do **not** yet close unexamined material indirect/computed sender
paths. Retain provisional rows until bounded console/bind producer and receiver
registration review is explicitly closed; no empty codecs or success forwarding.

## Historical remaining gate — superseded by final contracts

Additional DC literals00741DD4/00742096 were inspected: they register/unregister
object **mirror-field** handlers via004D5BA0/004D5C40, not network opcode
handlers. Their local field indexDC does not establish S→C worldport ACK.
These and ACK-predicate excerpts are also cached beside the original ranges.

Complete bounded direction review for C5 C→S, C6 S→C and DC S→C; finalize the
three catalog-only rows above; finish ACK alternate-manager/predicate review;
freeze unknown-selector policy and independent full branch fixtures. Then
implement typed codecs, catalog corrections and public acceptance/property tests.
This historical research update did not itself claim a codec/gate pass. Final
contracts and archived spec now record implemented17 bodies and passing local
`make check`; hosted execution/fuzz assurance remain unavailable.
