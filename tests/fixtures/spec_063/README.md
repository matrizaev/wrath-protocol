# SPEC-063 GM-administration catalog-only review

Build-12340 bounded source review for 33 GM-administration opcode slots. All
remain catalog entries with no payload codec; this dossier does not claim that
packets never occur, infer unresolved `MSG` directions, or treat no-op routes as
empty bodies.

## Pins and retained native evidence

- Original client: build 12340, SHA-256
  `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.
- wowdecomp: `b1c71b8bd108823bca952f16c6f83a7ad33b9648`.
- wow_messages: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
- AzerothCore: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
- [Native cache README](../../../.upstream/native-12340/README.md).
- Frozen [exhaustive literal cross-reference](../../../.upstream/native-12340/opcode-literal-crossrefs.tsv), SHA-256
  `9fc186a8c394ec80a9ad0befd777fa975ac27529cd31d200b86c3c09691f7791`.
- Frozen [focused immediate-reference index](../../../.upstream/native-12340/opcode-immediate-reference-index.tsv), SHA-256
  `51f810ad10e217c72af18c280015a710c7567009d9c64989441cbb7c6f51cfa0`.
- Tracked [308-hit adjudication ledger](native-literal-review.tsv); one row per
  immediate hit, with exact cached instruction, neighboring disassembly and
  row-specific interpretation. Zero-hit rows `0x03FB` and `0x04C6` are explicit.

The native cache records 597 direct `ClientServices::SetMessageHandler` calls
(589 statically mapped and eight callsites manually resolved) and 462 direct
`ClientServices::Send` callsites. The eight previously unresolved registration
operands are `0x0099`, `0x02CB`, `0x0360`, `0x0436`, `0x0209`, `0x0120`, `0x024E`,
and `0x02E6`; none is a SPEC-063 value. Neither cached send-site index gives a
target opcode operand for these rows. See the ledger and the frozen source review
in [SPEC-063's approved plan](../../../.codex/spec-063-implementation-plan.md)
for detailed per-hit rationale; the selected spec and plan remain unchanged.

### Native endpoint observations

Only `0x022F` (`CMSG_GM_REQUEST_PLAYER_INFO`) and `0x0230`
(`SMSG_GM_PLAYER_INFO`) appear among statically mapped target registrations.
Their immediates are at `0x0052B599` and `0x0052B589`; registration calls are at
`0x0052B59E` and `0x0052B58E`. Both route to `CGGameUI::MessageHandler`
(`0x00526530`). In the handler, subtraction at `0x00526680`, selector bytes at
`0x00526F3D–0x00526F3E`, and dispatch at `0x00526EF4` reach block
`0x0052664A–0x00526655`. That block returns success without body reads or a
message-specific action. This is a no-op route, not an active empty-body
handler, and establishes no body or EOF contract.

`CGlueMgr::Shutdown` clears only `0x03FA` at `0x004DBC20`; clearing a callback is
not a receive or send path. The 308 raw literal coincidences comprise 116 pushes,
108 arithmetic immediates, 44 comparisons and 40 moves. They are fully enumerated
in the ledger and none establishes an opcode body or network send. Notable
adjudications: `0x01E9`'s `OnSummonRequest` is registered to `0x02AB`; `0x01EF`
is passed to `DisplayError`; `0x0226` overlaps a visible-object/aura callback;
`0x0228`'s player silence path sends `0x03DD`/`0x03DE`; `0x022A` overlaps a
`SetGem` error and resurrection uses `0x015B`/`0x015C`; `0x02AD` is an internal
`BattlenetUI::SendScriptEvent`; `0x03FA` cleanup and allocator metadata are not
packet paths; `0x03FB` has no numeric hit and its name candidate is UI saved-
variable registration; `0x040F` is an animation-flag mask. `0x01FA` animation /
vehicle-ID uses and `0x0310` party/raid/voice record-stride uses are separately
labeled from same-value local arguments, sizes, and allocator metadata.

## Four-source adjudication

The row source map below keeps each source role explicit. Source revisions are
pinned above; wowdecomp paths are relative to
`.upstream/wowdecomp/WoW/Source/`, AzerothCore paths to
`.upstream/azerothcore-wotlk/src/server/game/Server/Protocol/` unless a fuller
path is shown. Opcode enums and server tables establish catalog metadata only.

| Opcode / name | wowdecomp | AzerothCore | wow_messages | Native build-12340 result |
| --- | --- | --- | --- | --- |
| `0x01E6 CMSG_GM_INVIS` | `Net/Types.h:494`, enum only | `Opcodes.h:516`, `Opcodes.cpp:617`; `STATUS_NEVER/Handle_NULL` | No matching Wrath opcode/body | No target route; five coincidences adjudicated in ledger. |
| `0x01E8 MSG_GM_BIND_OTHER` | `Net/Types.h:496`, enum only | `Opcodes.h:518`, `Opcodes.cpp:619`; `STATUS_NEVER/Handle_NULL` | No matching Wrath opcode/body | No target route; nine coincidences adjudicated; direction remains unresolved. |
| `0x01E9 MSG_GM_SUMMON` | `Net/Types.h:497`, enum only | `Opcodes.h:519`, `Opcodes.cpp:620`; `STATUS_NEVER/Handle_NULL` | No matching Wrath opcode/body | `OnSummonRequest` is `0x02AB`, not this row; five coincidences adjudicated. |
| `0x01EF MSG_GM_SHOWLABEL` | `Net/Types.h:503`, enum only | `Opcodes.h:525`, `Opcodes.cpp:626`; `STATUS_NEVER/Handle_NULL` | No matching Wrath opcode/body | `OnPlayerEvent` uses literal as `DisplayError`; seven coincidences adjudicated. |
| `0x01F9 CMSG_GM_SET_SECURITY_GROUP` | `Net/Types.h:513`, enum only | `Opcodes.h:535`, `Opcodes.cpp:636`; `STATUS_NEVER/Handle_NULL` | No matching Wrath opcode/body | Free-site metadata, local status values and vehicle-animation uses; 12 hits adjudicated. |
| `0x01FA CMSG_GM_NUKE` | `Net/Types.h:514`, enum only | `Opcodes.h:536`, `Opcodes.cpp:637`; `STATUS_NEVER/Handle_NULL` | No matching Wrath opcode/body | Animation/vehicle IDs and local LFG/error/assertion arguments; 53 hits separated in ledger. |
| `0x020F CMSG_GM_TEACH` | `Net/Types.h:535`, enum only | `Opcodes.h:557`, `Opcodes.cpp:658`; `STATUS_NEVER/Handle_NULL` | No matching Wrath opcode/body | Console, OS-queue, ComSat/LFG and allocator/assertion contexts; nine hits adjudicated. |
| `0x0210 CMSG_GM_CREATE_ITEM_TARGET` | `Net/Types.h:536`, enum only | `Opcodes.h:558`, `Opcodes.cpp:659`; `STATUS_NEVER/Handle_NULL` | No matching Wrath opcode/body | Record/stack arithmetic and local arena/ComSat/diagnostic values; 36 hits adjudicated. |
| `0x0226 CMSG_GM_VISION` | `Net/Types.h:558`, enum only | `Opcodes.h:580`, `Opcodes.cpp:681`; `STATUS_NEVER/Handle_NULL` | No matching Wrath opcode/body | Visible-object callback and allocator metadata; four hits adjudicated. |
| `0x0228 CMSG_GM_SILENCE` | `Net/Types.h:560`, enum only | `Opcodes.h:582`, `Opcodes.cpp:683`; `STATUS_NEVER/Handle_NULL` | No matching Wrath opcode/body | `SilencePlayer` sends `0x03DD`/`0x03DE`; other hits are local; 17 adjudicated. |
| `0x0229 CMSG_GM_REVEALTO` | `Net/Types.h:561`, enum only | `Opcodes.h:583`, `Opcodes.cpp:684`; `STATUS_NEVER/Handle_NULL` | No matching Wrath opcode/body | Item/ComSat local values and allocator metadata; eight hits adjudicated. |
| `0x022A CMSG_GM_RESURRECT` | `Net/Types.h:562`, enum only | `Opcodes.h:584`, `Opcodes.cpp:685`; `STATUS_NEVER/Handle_NULL` | No matching Wrath opcode/body | `SetGem` error value; actual resurrect opcodes are `0x015B`/`0x015C`; four hits adjudicated. |
| `0x022B CMSG_GM_SUMMONMOB` | `Net/Types.h:563`, enum only | `Opcodes.h:585`, `Opcodes.cpp:686`; `STATUS_NEVER/Handle_NULL` | No matching Wrath opcode/body | `SetGem`, file-helper and ComSat local contexts; four hits adjudicated. |
| `0x022C CMSG_GM_MOVECORPSE` | `Net/Types.h:564`, enum only | `Opcodes.h:586`, `Opcodes.cpp:687`; `STATUS_NEVER/Handle_NULL` | No matching Wrath opcode/body | Stack/offset arithmetic and local bag errors; 11 hits adjudicated. |
| `0x022D CMSG_GM_FREEZE` | `Net/Types.h:565`, enum only | `Opcodes.h:587`, `Opcodes.cpp:688`; `STATUS_NEVER/Handle_NULL` | No matching Wrath opcode/body | LFG/voice values and vehicle-record allocator metadata; four hits adjudicated. |
| `0x022E CMSG_GM_UBERINVIS` | `Net/Types.h:566`, enum only | `Opcodes.h:588`, `Opcodes.cpp:689`; `STATUS_NEVER/Handle_NULL` | No matching Wrath opcode/body | UI/ComSat values and allocation metadata; 10 hits adjudicated. |
| `0x022F CMSG_GM_REQUEST_PLAYER_INFO` | `Net/Types.h:567`, enum only; registration has no-op route | `Opcodes.h:589`, `Opcodes.cpp:690`; `STATUS_NEVER/Handle_NULL` | No matching Wrath opcode/body | Registered to no-op block `0x0052664A`; no body read/action; 10 raw hits adjudicated. |
| `0x0230 SMSG_GM_PLAYER_INFO` | `Net/Types.h:568`, enum only; registration has no-op route | `Opcodes.h:590`, `Opcodes.cpp:691`; `STATUS_NEVER/server` | No matching Wrath opcode/body | Same no-op block; no body read/action; 17 raw hits are local data/allocator values. |
| `0x026E MSG_GM_ACCOUNT_ONLINE` | `Net/Types.h:630`, enum only | `Opcodes.h:652`, `Opcodes.cpp:753`; `STATUS_NEVER/Handle_NULL` | No matching Wrath opcode/body | Battlefield/UI and allocator values; four hits adjudicated; direction unresolved. |
| `0x02AD MSG_DEV_SHOWLABEL` | `Net/Types.h:693`, enum only | `Opcodes.h:715`, `Opcodes.cpp:816`; `STATUS_NEVER/Handle_NULL` | No matching Wrath opcode/body | Internal `BattlenetUI::SendScriptEvent`, not network send; two hits adjudicated. |
| `0x02E5 CMSG_GM_UNTEACH` | `Net/Types.h:749`, enum only | `Opcodes.h:771`, `Opcodes.cpp:872`; `STATUS_NEVER/Handle_NULL` | No matching Wrath opcode/body | Allocator source-line argument; one hit adjudicated. |
| `0x030F CMSG_GM_NUKE_ACCOUNT` | `Net/Types.h:791`, enum only | `Opcodes.h:813`, `Opcodes.cpp:914`; `STATUS_NEVER/Handle_NULL` | No matching Wrath opcode/body | Local float-array loop bound; one hit adjudicated. |
| `0x0310 MSG_GM_DESTROY_CORPSE` | `Net/Types.h:792`, enum only | `Opcodes.h:814`, `Opcodes.cpp:915`; `STATUS_NEVER/Handle_NULL` | No matching Wrath opcode/body | 56 party/raid/voice record-stride/arithmetic uses and six local push arguments; all 62 separated in ledger. |
| `0x0311 CMSG_GM_DESTROY_ONLINE_CORPSE` | `Net/Types.h:793`, enum only | `Opcodes.h:815`, `Opcodes.cpp:916`; `STATUS_NEVER/Handle_NULL` | No matching Wrath opcode/body | `ClientServices::Initialize` allocator line argument; one hit adjudicated. |
| `0x033C MSG_GM_RESETINSTANCELIMIT` | `Net/Types.h:836`, enum only | `Opcodes.h:858`, `Opcodes.cpp:959`; `STATUS_NEVER/Handle_NULL` | No matching Wrath opcode/body | `CFormula::Evaluate` stack-frame size; one hit adjudicated; direction unresolved. |
| `0x03B4 MSG_GM_GEARRATING` | `Net/Types.h:956`, enum only | `Opcodes.h:978`, `Opcodes.cpp:1079`; `STATUS_NEVER/Handle_NULL` | Only TBC `CMSG_COMMENTATOR_ENABLE` collision in `social/cmsg_commentator_enable.wowm`; no Wrath body | UI-binding and local stack values; two hits adjudicated; direction unresolved. |
| `0x03CB CMSG_GM_UNSQUELCH` | `Net/Types.h:979`, enum only | `Opcodes.h:1001`, `Opcodes.cpp:1102`; `STATUS_NEVER/Handle_NULL` | No matching Wrath opcode/body | Allocator line metadata; one hit adjudicated. |
| `0x03FA CMSG_GM_CHARACTER_RESTORE` | `Net/Types.h:1026`, enum only | `Opcodes.h:1048`, `Opcodes.cpp:1149`; `STATUS_NEVER/Handle_NULL` | No matching Wrath opcode/body | Shutdown clears handler at `0x004DBC20`; cleanup/realloc values, not packet path; three hits adjudicated. |
| `0x03FB CMSG_GM_CHARACTER_SAVE` | `Net/Types.h:1027`, enum only | `Opcodes.h:1049`, `Opcodes.cpp:1150`; `STATUS_NEVER/Handle_NULL` | No matching Wrath opcode/body | Zero literal hits; `Script_RegisterForSavePerCharacter` is UI saved-variable registration only. |
| `0x040F MSG_GM_CHANGE_ARENA_RATING` | `Net/Types.h:1047`, enum only | `Opcodes.h:1069`, `Opcodes.cpp:1170`; `STATUS_NEVER/Handle_NULL` | No matching Wrath opcode/body | Animation flag-mask comparison; one hit adjudicated; direction unresolved. |
| `0x04C4 CMSG_GM_GRANT_ACHIEVEMENT` | `Net/Types.h:1228`, enum only | `Opcodes.h:1250`, `Opcodes.cpp:1351`; `STATUS_NEVER/Handle_NULL` | No matching Wrath opcode/body | Stack-frame arithmetic only; two hits adjudicated. |
| `0x04C6 CMSG_GM_SET_CRITERIA_FOR_PLAYER` | `Net/Types.h:1230`, enum only | `Opcodes.h:1252`, `Opcodes.cpp:1353`; `STATUS_NEVER/Handle_NULL` | No matching Wrath opcode/body | No numeric hit or matching native sender/receiver path found. |
| `0x0507 CMSG_GM_NUKE_CHARACTER` | `Net/Types.h:1295`, enum only | `Opcodes.h:1317`, `Opcodes.cpp:1418`; `STATUS_NEVER/Handle_NULL` | No matching Wrath opcode/body | Allocator/assertion source-line metadata; two hits adjudicated. |

For every row, the native send-call candidates and all matching literal hits
were adjudicated, but the bounded static indexes cannot exclude computed or
indirect paths. AzerothCore's shared `WorldSession.cpp:922` handler logs an
unhandled opcode and reads no body; `STATUS_NEVER`, `Handle_NULL`, and this
absence are not native wire proof. The `0x022F`/`0x0230` no-op handler and
`0x03FA` shutdown clear do not establish an empty body or direction. The six
non-Wrath `wow_messages` GM examples are distinct messages, including
`CMSG_GM_REPORT_LAG` (`0x0502`) and `SMSG_GM_MESSAGECHAT` (`0x03B3`); they do not
supply these rows' layouts. All nine `MSG` directions remain unresolved.

## Scope and limitations

This review covers the pinned, unmodified build-12340 client and bounded cached
static sources. It is not client execution, capture evidence, or proof of
server-side behavior. Numeric literal indexes cover immediate coincidences, not
computed/indirect paths or every possible dataflow; function labels may be
absent. No reviewed absence establishes universal nonexistence, packet framing,
or EOF/trailing-byte behavior. Reopen a row if concrete body evidence appears.
The dossier records reviewed catalog-only/nonblocking dispositions only; it
claims neither typed codec support nor full protocol coverage.
