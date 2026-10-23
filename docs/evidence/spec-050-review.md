# SPEC-050 native and four-source review

Target: unmodified WoW 3.3.5a build 12340, Windows x86. Native client SHA-256
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`; retained
`.text` disassembly SHA-256 `cfb4c98f727135309b699f3a6ac7ffab7e6928a30a3df68b7e3195cf14f23e2a`.
Pinned secondary sources: wowdecomp
`b1c71b8bd108823bca952f16c6f83a7ad33b9648`, AzerothCore
`015976f5298ad374c4e6f8a8d22665946cb4ec32`, wow_messages
`c649e09477528a36472f8c05baff60c0fc7db4d6`.

The 14 owned slots are resolved below. Native instructions control codec
admission and layouts; reconstructed C++, packet writers/readers, and wowm
provide the stated corroboration or discrepancy. No capture, client execution,
frame-boundary, or native EOF claim is made. Strict suffix rejection is local
complete-body API policy.

## Admitted message contracts

| Opcode / direction | Native build-12340 path and contract | wowdecomp reconstruction | AzerothCore packet path | wow_messages comparison |
| --- | --- | --- | --- | --- |
| `0x0122` `SMSG_INITIALIZE_FACTIONS` S→C | `CGReputationInfo__InitializeGame` registers the receiver (`0x005D2EB0..0x005D2F86`). `CGReputationInfo__OnInitializeFactions` (`0x005D2E30..0x005D2EA3`) reads u32 count then count × (u8 flags, u32 standing); no fixed parser count is present. | `WoW/Source/Ui/ReputationInfo.cpp`: `InitializeGame` (`0x005D2EB0`) registers `Packet_SMSG_INITIALIZE_FACTIONS`; handler (`0x005D2E30`) reads count and loops reading u8/u32. Its application storage is not a wire cap. | `src/server/game/Reputation/ReputationMgr.cpp::SendInitialReputations` (`211–243`) writes u32 count and five-byte records; usual 128 count is output policy, not validity. | `world/faction/smsg_initialize_factions.wowm` and Wrath codec declare counted `FactionInitializer`; width/order agree. Source test vectors are not local independent fixtures. |
| `0x0123` `SMSG_SET_FACTION_VISIBLE` S→C | `CGReputationInfo__OnSetFactionVisible` (`0x005D2050..0x005D209D`) reads one u32 reputation-list index. | `Ui/ReputationInfo.cpp::Packet_SMSG_SET_FACTION_VISIBLE` (`0x005D2050`) reads u32 then updates visibility. | `ReputationMgr.cpp::SendVisible` (`252–262`) writes u32 list index. | `smsg_set_faction_visible.wowm` and generated Wrath type incorrectly use closed `Faction<u16>`; native and AC override. Fixture `REP-VISIBLE-32` independently freezes 257 as four bytes. |
| `0x0124` `SMSG_SET_FACTION_STANDING` S→C | `CGReputationInfo__OnSetFactionStanding` (`0x005D20A0..0x005D2355`) reads f32 bits, u8 indicator, u32 count, then count × (u32 list index, u32 standing bits). Indicator is later tested zero/nonzero. | `Ui/ReputationInfo.cpp::Packet_SMSG_SET_FACTION_STANDING` (`0x005D20A0`) reads those fields and two u32s per entry; UI indexing/gameplay checks do not constrain codec values. | `ReputationMgr.cpp::SendState` (`178–208`) writes f32, canonical u8, u32 count, u32/u32 records. | `smsg_set_faction_standing.wowm` uses strict Bool and `Faction<u16>` plus six-byte entry; native layout wins. Preserve every rank octet and use eight-byte records (`ORACLE-050`, `ORACLE-050-STANDING-RANK-RAW-OCTET`). |
| `0x0125` `CMSG_SET_FACTION_ATWAR` C→S | `CGReputationInfo__SetAtWar` (`0x005D0A10..0x005D0B96`) puts opcode u32, then u32 list index and u8 canonical client boolean, then calls `ClientServices::Send` (`0x005D0B58`). Opcode selector is not body. | `Ui/ReputationInfo.cpp::SetAtWar` (`0x005D0A10`), client sender; its native client emits 0/1, which does not narrow server decoding. | `src/server/game/Handlers/CharacterHandler.cpp::HandleSetFactionAtWar` (`1292–1301`) reads u32 and u8, then passes scalar to `ReputationMgr`; nonzero semantics. | `cmsg_set_faction_atwar.wowm` has faulty `Faction<u16>`; native/AC establish u32 index plus raw u8 scalar. |
| `0x01D0` `SMSG_LOG_XPGAIN` S→C | Registered `CGChat__OnLogXPGain` (`0x0050C720..0x0050C803`) reads u64 GUID, u32 total XP, u8 selector; selector zero reads u32 and f32, nonzero skips them; both branches read a final u8. At `0x0050C7D0..0x0050C7E0` native tests that final byte for nonzero before application use. | `WoW/Source/Ui/ChatFrame.cpp::CGChat::OnLogXPGain` reads the same fields; `referAFriend != 0` application semantics. | `src/server/game/Entities/Player/Player.cpp::SendLogXPGain` (`2385–2397`) writes 22-byte KILL / 14-byte NON_KILL bodies and canonical final 0/1. | `world/exp/smsg_log_xpgain.wowm` agrees on branches and widths but models final byte as strict Bool; native permits and observes any u8. Preserve it as `RawToggle` (`ORACLE-050-XP-REFERRAL-RAW-OCTET`). |
| `0x01D4` `SMSG_LEVELUP_INFO` S→C | Registered `OnPlayerEvent` table (`0x006E4190..0x006E42EF`): `0x01D4 - 0x0112 = 0xC2` selects `0x006E3571`, which reads 14 u32 words. | `WoW/Source/Object/ObjectClient/Player_C.cpp::Packet_Group_9`, case `SMSG_LEVEL_UP_INFO` (around line 9318), reads level, health, seven power words and five stat words. | `src/server/game/Server/Packets/MiscPackets.cpp::LevelUpInfo::Write` (`34–47`) writes same order, 56 bytes. | `smsg_levelup_info.wowm` declares same semantic sequence; generated codec narrows level to u8. Preserve all fourteen raw u32s. |
| `0x01F8` `SMSG_EXPLORATION_EXPERIENCE` S→C | Registered `OnPlayerEvent`; index `0xE6` selects byte `0x15` at `0x006E42DA`, target `0x006E36EA`; body reads two u32s at `0x006E36F0/0x006E36FB`. | `WoW/Source/Object/ObjectClient/Player_C.cpp::Packet_Group_9`, case at line 9387, reads area u32 then experience u32. | `src/server/game/Entities/Player/PlayerMisc.cpp::SendExplorationExperience` (`161–168`) writes two u32s. | `world/exp/smsg_exploration_experience.wowm` and generated codec agree on two words/eight bytes. No DBC check or EOF claim. See the SPEC-071 progression note for original trace locator. |
| `0x02A5` `SMSG_SET_FORCED_REACTIONS` S→C | `CGReputationInfo__OnSetForcedReactions` (`0x005D15D0..0x005D16A2`) reads u32 count then two u32s per record. | `Ui/ReputationInfo.cpp::Packet_SMSG_SET_FORCED_REACTIONS` (`0x005D15D0`) reads count, base faction ID and reaction word. | `ReputationMgr.cpp::SendForceReactions` (`165–175`) writes u32 count and u32/u32 entries. | `smsg_set_forced_reactions.wowm`/generated record use faulty two-byte closed faction and six-byte entry. Native/AC establish base Faction.dbc u32 plus u32 rank (`ORACLE-050-FORCED`). |
| `0x0313` `SMSG_SET_FACTION_ATWAR` S→C | `CGReputationInfo__OnSetFactionAtWar` (`0x005D0850..0x005D08CE`), registered in `InitializeGame` at `0x005D2ECD`, reads u32 index then u8 state and tests bit `0x02`. | `Ui/ReputationInfo.cpp::Packet_SMSG_SET_FACTION_ATWAR` (`0x005D0850`) corroborates the same reads and bit update. | Catalog is `STATUS_NEVER/server`; no operational writer/body path found in pinned game sources. | No Wrath body declaration or codec. Native receiver alone establishes direction/body. Preserve state octet, distinct from request-side nonzero toggle. |
| `0x0317` `CMSG_SET_FACTION_INACTIVE` C→S | `CGReputationInfo__SetFactionInactive` (`0x005D1C10..0x005D1D1D`) sends u32 index then u8 canonical client boolean. | `Ui/ReputationInfo.cpp::SetFactionInactive` (`0x005D1C10`), client sender. | `CharacterHandler.cpp::HandleSetFactionInactiveOpcode` (`1345–1353`) reads u32 index and u8 scalar. | `cmsg_set_faction_inactive.wowm` has faulty `Faction<u16>`; native/AC establish four-byte index plus raw scalar byte. |
| `0x0318` `CMSG_SET_WATCHED_FACTION` C→S | `CGReputationInfo__SetWatchedFaction` (`0x005D0BA0..0x005D0C6A`) sends one u32 index; native no-watched value is `0xFFFFFFFF`. | `Ui/ReputationInfo.cpp::SetWatchedFaction` (`0x005D0BA0`) sends the chosen index or native `-1` sentinel. | `CharacterHandler.cpp::HandleSetWatchedFactionOpcode` (`1338–1344`) reads u32. | `cmsg_set_watched_faction.wowm` has faulty `Faction<u16>`; native/AC establish raw u32 including sentinel. |
| `0x04ED` `SMSG_TOGGLE_XP_GAIN` S→C | Registered to `OnPlayerEvent` (`0x006E2E90..0x006E418F`) at `0x006E8E75`. Opcode path: compare `0x378` at `0x006E393D`, compare `0x487` at `0x006E3E5E`, subtract `0x488` at `0x006E4075`; selector byte at `0x006E4559` is `2`, target-table entry 2 at `0x006E44E8` points to `0x006E40D0`. That case calls `0x00401140`; helper `0x00401140` invokes the one-byte reader `0x0047B340` and zero-extends into the local. Native compares it with zero at `0x006E40DB` and performs enabled/disabled console action. The `0x006CEAAD` hit is shutdown-handler removal paired with initialization registration; `0x00910923` is an unrelated same-helper argument adjacent to sequential IDs `0x4E7`/`0x4F4`, with no message send. Body is one raw u8; any nonzero is enabled. | `WoW/Source/Object/ObjectClient/Player_C.cpp`: `PlayerInitializeMessageHandlers` registers `Packet_Group_9` (`4578`); case (`9779–9783`) reads `uint8_t enabled` and writes enabled/disabled console message. Reconstruction matches native body/action. | Opcode catalog says `STATUS_NEVER`; no operational sender found. Catalog status does not override the active native client handler. | `smsg_toggle_xp_gain.wowm` and generated Wrath codec require empty body; incorrect. Native handler proves one byte, so local codec preserves all octets. Fixtures `XP-TOGGLE-0/1/2/FF`. |

Native dispatcher references above resolve from the retained identity-checked full disassembly and
`.upstream/native-12340/message-handler-excerpts/0x006E2E90_OnPlayerEvent.asm`;
that excerpt labels registration and is a locator, not the body proof by itself.
Faction native function traces are also indexed in
[`spec-070-native-review.md`](spec-070-native-review.md#spec-050-canonical-owner-follow-up)
and `specs/KNOWN-ORACLE-BUGS.md`.

## Native numeric-literal census and false-positive adjudication

The pinned native cache has 56 reproducible focused/all-literal reports for the
14 opcode values and names. Each numeric all-literal report lists every
instruction-level immediate hit; `manifest.json` records report hashes, target
image/disassembly identity, pinned source revisions, and query count. The table
below gives exact numeric hit counts and the decision from instruction/control-
flow review. No literal match alone was treated as message evidence.

| Opcode | Numeric literal hits | Reviewed positive evidence and material false-positive dispositions |
| --- | ---: | --- |
| `0x0122` | 9 | Receiver registration at `0x005D2EB7` routes to `CGReputationInfo__OnInitializeFactions`; shutdown removes it. Remaining immediates are outside message read/write paths. |
| `0x0123` | 12 | Receiver registration at `0x005D2ED9` routes to `CGReputationInfo__OnSetFactionVisible`; shutdown removes it. Remaining hits are unrelated UI/data immediates. |
| `0x0124` | 39 | Receiver registration at `0x005D2EEA` routes to `CGReputationInfo__OnSetFactionStanding`. `InternalJoinChannel` hit `0x00507A83` is stack allocation; its actual send uses `0x0097`. `CGStableInfo__OnStableCommandResult` passes `0x0124` to helper `0x005A1120`; its constructed outgoing message uses `0x026F` at `0x005A1886`. Other hits are stack, arithmetic, and item/UI constants. |
| `0x0125` | 22 | `CGReputationInfo__SetAtWar` pushes opcode at `0x005D0B0F` and sends at `0x005D0B58`. `CGQuestLog__Update` pushes `0x0125` to `Script_SendUniqueSignal` (`0x00615020`), not network send; its separate `ClientServices::Send` calls at `0x005E6D23`/`0x005E6D9F` use constructed `0x01E3`/`0x01CE` messages. Other hits are unrelated UI/query/error values. |
| `0x01D0` | 19 | `CGChat__OnLogXPGain` registration at `0x0050F323`, with shutdown removal. Remaining literals are unrelated arithmetic/UI/helper values; no outgoing message path is correlated. |
| `0x01D4` | 13 | `OnPlayerEvent` registration at `0x006E897C` selects the level-up case. Four send-call correlations in the extractor arise only from function-name matches (`level`); those functions construct `0x0508`, `0x0509`, `0x0420`, and `0x040D`, not `0x01D4`. Numeric hits otherwise are registration/removal, comparisons, arithmetic, or unrelated constants. |
| `0x01F8` | 41 | `OnPlayerEvent` registration at `0x006E88BE` selects the exploration-XP case. Other references are helper/status values (including LFG/trade error paths), arithmetic/layout immediates, and unrelated application constants; no sender is correlated. |
| `0x02A5` | 6 | Receiver registration at `0x005D2EFB` routes to `CGReputationInfo__OnSetForcedReactions`; shutdown removes it. The `CGPetInfo__SendPetAction` hit at `0x005D42D1` precedes object lookup, not packet construction; its later send at `0x005D45C5` uses opcode `0x0175` initialized at `0x005D455E`. |
| `0x0313` | 8 | `InitializeGame` registers `CGReputationInfo__OnSetFactionAtWar` at `0x005D2EC8`; shutdown removes it. Remaining hits are unrelated key/UI or rendering constants; no client sender is correlated. |
| `0x0317` | 3 | `CGReputationInfo__SetFactionInactive` pushes opcode at `0x005D1CA2` and sends at `0x005D1CE7`. Other hits are scheduler/data immediates, not another message path. |
| `0x0318` | 7 | `CGReputationInfo__SetWatchedFaction` pushes opcode at `0x005D0C03` and sends at `0x005D0C3A`. `WowConnection__CheckAccept` hit `0x0046860C` is an argument to connection helper `0x0076E540`, not `ClientServices::Send`; remaining hits are arithmetic/helper constants. |
| `0x03F7` | 0 | No literal, registration, handler-map row, or client send path. See bounded catalog-only review below. |
| `0x04EC` | 3 | All hits are unrelated: `0x0048562E` passes `0x4EC` as destruction/allocator size to `0x0076E5A0`; `0x0051C153` and `0x007E5643` reserve stack frames in item/UI rendering. See bounded catalog-only review below. |
| `0x04ED` | 3 | `PlayerInitializeMessageHandlers` registers the active `OnPlayerEvent` handler at `0x006E8E70`; shutdown removes it. The remaining `0x00910923` occurrence is an unrelated helper argument among adjacent internal IDs, not a send. |

These findings are reproducible with `python3
.upstream/native-12340/cache-spec-050-evidence.py`; script verifies cached artifact
identity and performs no new disassembly or client execution. The complete raw
hit listings remain under `.upstream/native-12340/spec-050/`; exact body and
source findings remain in the admitted-contract table above. Native static
review establishes the client paths and body fields claimed here, not packet
capture, framing, runtime reachability in every client state, or EOF policy.

## Final bounded catalog-only dispositions

These are final reviewed, build-12340-bounded catalog-only rows, not empty-body
messages and not assertions that no custom/later build can use the IDs.

### `0x03F7` `CMSG_SET_TITLE_SUFFIX` (catalog direction C→S only)

- **Native:** pinned binary has no `ClientServices::SetMessageHandler` call,
  runtime handler-map row, or instruction literal cross-reference for `0x03F7`;
  the all-literals scan is zero. No native client sender/control-flow path is
  identified. `CMSG` name/opcode metadata is not wire proof.
- **wowdecomp:** `WoW/Source/Net/Types.h` has enum name/value only; no matching
  sender or receiver body path. The numeric `0x03F7` occurrence inside
  `Object/Player.cpp::CGPlayer::s_localMirrorFields` is a player-field index
  table value, not a network opcode use.
- **AzerothCore:** `Opcodes.h:1045`, `Opcodes.cpp:1146` catalog it as
  `STATUS_NEVER` with `Handle_NULL`; no matching operational reader/writer.
- **wow_messages:** no Wrath `CMSG_SET_TITLE_SUFFIX` declaration/codec. TBC
  `cmsg_spellclick.wowm` uses `0x03F7`, but build-12340 Wrath spellclick is
  `0x03F8`; that cross-version collision is not evidence for this row.
- **Disposition:** no native direction or payload contract admitted; keep opcode
  metadata visible, implement no codec, and do not infer empty body.

### `0x04EC` `CMSG_TOGGLE_XP_GAIN` (catalog direction C→S only)

- **Native:** no client handler registration/map row or matching sender found.
  The all-instruction scan has exactly three material hits, all unrelated:
  `0x0048562E` in the `CSimpleFontString` destruction path pushes `0x4EC` as
  allocator/free size to `0x0076E5A0`, then clears the object field;
  `0x0051C153` is `sub esp, 0x4EC`, reserving the stack frame for
  `Script_GetItemGem`; `0x007E5643` is `sub esp, 0x4EC`, reserving the stack
  frame for `PLAYERNAMEDESC::Render`. The latter two functions are UI/item and
  nameplate rendering, not packet paths. No candidate function has a native send
  call correlated to this opcode.
- **wowdecomp:** `WoW/Source/Net/Types.h` has enum name/value only; no matching
  sender or receiver body path. Other `0x04EC` hits are Tooltip member offsets
  or function/stack offsets, not message dispatch.
- **AzerothCore:** `Opcodes.h:1290`, `Opcodes.cpp:1391` catalog it as
  `STATUS_NEVER` with `Handle_NULL`; no operational reader/writer found.
- **wow_messages:** no Wrath declaration, codec, or body test for this CMSG.
- **Disposition:** no native direction/body contract admitted; retain metadata,
  implement no codec, and do not infer empty body.

The reusable native reports are `.upstream/native-12340/spec-050/03F7-numeric-all-literals.txt`,
`03F7-name-focused.txt`, `04EC-numeric-all-literals.txt`, and
`04EC-name-focused.txt`; identity, source pins, and report hashes are in
`.upstream/native-12340/spec-050/manifest.json`. Reports are search aids; full
function/control-flow inspection above adjudicates their hits. This bounded
review does not claim exhaustive proof of absence outside the identified paths.

## Independent fixtures and codec paths

All accepted bodies are hand-authored, synthetic literals, not source-emitted
bytes or captures. The `0x04ED` S→C codec is marked implemented in the runtime
catalog and resolves through `resolve_server_opcode`; `0x04EC` remains
catalog-only. The complete index, exact bytes, and public tests are in
[`tests/fixtures/spec_050/README.md`](../../tests/fixtures/spec_050/README.md)
and [`tests/spec_050.rs`](../../tests/spec_050.rs). Admitted rows have separate
read and constructed-write expectations, lengths, strict-prefix and trailing
checks, conditional branches, raw toggle/selector preservation, and bounded
count tests. New named regressions for this review are
`XP-LOG-REFER-A-FRIEND-RAW-02/FF` and `XP-TOGGLE-0/1/2/FF`. Arbitrary-input
properties are not fuzz assurance.
