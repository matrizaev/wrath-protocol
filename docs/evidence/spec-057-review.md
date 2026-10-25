# SPEC-057 native and source review

Target: unmodified World of Warcraft 3.3.5a Windows x86 build 12340.

## Pinned inputs and limits

- Native PE SHA-256: `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.
- Cached `.text` disassembly SHA-256: `cfb4c98f727135309b699f3a6ac7ffab7e6928a30a3df68b7e3195cf14f23e2a`.
- wow_messages: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
- AzerothCore: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
- wowdecomp: `b1c71b8bd108823bca952f16c6f83a7ad33b9648`.

Native conclusions below come from reviewed registration/sender paths and
instructions in `.upstream/native-12340/client-12340.text.disassembly.txt`;
Binana symbols and generated candidate reports are locators only. The
identity-bound retained queries and dispatch-table extraction are under
`.upstream/native-12340/spec-057/`; extraction uses
`.upstream/native-12340/cache-spec-057-evidence.py`. None of these artifacts
represent client execution or packet captures. Static message code does not
establish transport framing or generic EOF behavior.

## Native instruction/control-flow trace index

Addresses are virtual addresses in the pinned PE. Cached Binana names and
source-reconstruction names are locators, not native proof; call targets,
operands, branch conditions and initialized dispatch bytes below are read from
the identity-pinned `.text` disassembly/PE. `0x0047B3C0` bounds-checks four
input bytes, loads one little-endian x86 dword and advances four; `0x0047B340`
reads one byte; `0x0047B380` reads two bytes; `0x0047B440` loads one four-byte
float; `0x0047B400` reads eight bytes. The matching output helper
`0x0047B0A0` writes one dword. These helper bodies are at their named VAs in
the same disassembly. `0x006B0B50` is the `ClientServices::Send` wrapper and
`0x006B0B80` is the message-handler registration wrapper; literal arguments
are not treated as endpoints without the surrounding call/control flow.

| Body row | Registration/sender route and decisive body instructions |
| --- | --- |
| `0x0043` S→C | `ClientInitializeGameTime` call at `0x007E2BF3` registers opcode `0x43` to `0x007E29C0`. Target calls the dword reader at `0x007E29D7` and `0x007E29E2`; `0x007E29E7–0x007E29F2` invokes/checks `IsRead`. |
| `0x0045` S→C | Same initializer registers opcode `0x45` to `0x007E2B40` at `0x007E2C08–0x007E2C0F`. Target reads dwords at `0x007E2B50` and `0x007E2B5B`, then checks `IsRead` at `0x007E2B60–0x007E2B69`. |
| `0x0047` S→C | Initializer registers opcode `0x47` to `0x007E2840` at `0x007E2BD3–0x007E2BDB`. Target calls float reader `0x0047B440` at `0x007E2853`, then checks `IsRead` at `0x007E2858–0x007E2863`. |
| `0x0049` S→C | Initializer registers opcode `0x49` to `0x007E2A50` at `0x007E2BFB–0x007E2C02`. Target reads dwords at `0x007E2A63` and `0x007E2A6E`, then checks `IsRead` at `0x007E2A73–0x007E2A7E`. |
| `0x00F9` C→S | `Script_OpeningCinematic` pushes opcode at `0x005166F9`, writes it with `0x0047B0A0` at `0x005166FE–0x0051671B`, and sends the datastore at `0x00516720–0x00516727`. No later body-field write occurs before return at `0x00516757`. |
| `0x00FA` S→C | Registration at `0x006E8997–0x006E89A3` maps opcode `0xFA` to target VA `0x006E2E90`. In that target, `cmp $0xFA` at `0x006E2EAC` and `je 0x006E2F3E` select the branch; `0x006E2F44` reads one dword and `0x006E2F5A` passes it to cinematic start. The Binana locator says `OnPlayerEvent`; wowdecomp labels the shared source routine `Player_C::Packet_Group_9`. Neither label substitutes for this instruction trace. |
| `0x00FB` C→S | `CGGameUI__StartCinematicCamera` (`0x00526370–0x005264ED`) writes opcode `0xFB` at `0x0052646C–0x00526474`, sends at `0x0052647E–0x00526482`, and performs no body-field write in that datastore path. |
| `0x00FC` C→S | `CGGameUI__StopCinematicInternal` (`0x0051D7C0–0x0051D95B`) writes opcode `0xFC` at `0x0051D89D–0x0051D8B7` and sends at `0x0051D8BC–0x0051D8C3`; no body-field write occurs on this path. |
| `0x01FD` C→S | Two native send paths. `CComand_SetDifficulty` at `0x0052D060` accepts its command parameter through `0x0052D070`, gates its caller-specific value at `0x0052D072–0x0052D075`, writes opcode at `0x0052D07F–0x0052D087`, writes one value dword at `0x0052D08C–0x0052D090`, and sends at `0x0052D095–0x0052D0A0`. `CGPartyInfo::ChangeRaidDifficulty` writes opcode at `0x0052D955–0x0052D95D`, caller value at `0x0052D962–0x0052D969`, then sends at `0x0052D971–0x0052D979`. Both paths use the dword writer `0x0047B0A0`. Other raw `0x01FD` hits are not all endpoints: `0x006D5537` passes a local error ID to `0x005216F0`; the two direct sends in that function serialize opcode `0x015F`, not `0x01FD`. |
| `0x020E` S→C | Initialization registers opcode `0x20E` to `0x0052C460` at `0x0052D1B0–0x0052D1BA`. Handler reads selector at `0x0052C473`, rejects selectors above 9 from the switch at `0x0052C478–0x0052C484`, then indexes ten initialized dword targets at `0x0052C654`. Targets 0/1/6/8 (`0x0052C48B`, `0x0052C4AA`, `0x0052C557`, `0x0052C600`) read respectively u8/u32/u32/u32; targets 2–5/7/9 (`0x0052C4FB`, `0x0052C512`, `0x0052C529`, `0x0052C540`, `0x0052C5E9`, `0x0052C58D`) read no tail. The >9 path returns at `0x0052C649`. The table target bytes and all branch bodies were reviewed, not inferred from round trips. |
| `0x0277` S→C | Initializer registers opcode `0x277` to common target `0x00526530` at `0x0052B5A3–0x0052B5AE`. Initialized dispatch row `0x61` selects branch 3/target `0x005267FC`; that branch calls the dword reader at `0x00526803`. |
| `0x02C2` S→C | Common target registration at `0x0052B607–0x0052B611`; initialized row `0xAC` selects branch 7/target `0x00526937`. Target reads three dwords at `0x00526940`, `0x0052694B`, `0x00526956`, then a u16 count at `0x00526977`. `cmpw` at `0x00526982` skips zero records; loop at `0x00526984–0x005269BB` reads two dwords per record at `0x0052698A`/`0x00526995`, invokes state handling, increments and compares against the u16 count. |
| `0x02C3` S→C | Common target registration at `0x0052B61A–0x0052B624`; initialized row `0xAD` selects branch 8/target `0x005269E5`. Two dword reads occur at `0x005269EE` and `0x005269F9`. |
| `0x02D2` S→C | Common target registration at `0x0052B5B7–0x0052B5C1`; initialized row `0xBC` selects branch 9/target `0x00526820`, whose dword read is at `0x00526827`. |
| `0x02F4` S→C | Common target registration at `0x0052B649–0x0052B654`; initialized row `0xDE` selects branch 11/target `0x00526A69`. Target reads dword at `0x00526A7B`, float at `0x00526A86`, and byte at `0x00526A91`. |
| `0x02F5` S→C | Registration at `0x006E8C92–0x006E8C9E` maps opcode `0x2F5` to `0x006CD270`. Target reads two dwords at `0x006CD280` and `0x006CD28B`; later signed arithmetic/flag handling uses those locals. No `IsRead` call is present in this handler. |
| `0x0329` C→S | `Script_SetDungeonDifficulty` (`0x00526050–0x0052619B`) writes opcode at `0x00526137–0x00526155`, then one input dword at `0x0052615A–0x0052615E`, then sends at `0x00526163–0x0052616A`. The incoming value is not narrowed to a gameplay enum. |
| `0x0329` S→C | Common target registration at `0x0052B67D–0x0052B687` maps `0x329` to `0x00526530`. Its compare at `0x0052666F–0x0052667A` branches to `0x00526B04`; that branch calls the dword reader at `0x00526B0D`, `0x00526B18`, and `0x00526B23` before applying three values. |
| `0x0403` S→C | Registration at `0x0074298E–0x00742999` maps opcode `0x403` to `0x00716CD0`. Target calls `SmartGUID` reader `0x0076DC20` at `0x00716CDE`; helper reads a mask byte then selected GUID octets (`0x0076DC38–0x0076DC74`). |
| `0x0412` S→C | Common target registration at `0x0052B65A–0x0052B664` maps opcode `0x412` to `0x00526530`. Compare/branch at `0x00526B48–0x00526B53` reaches `0x00526BE2`; three dword reads are at `0x00526BEB`, `0x00526BF6`, and `0x00526C01`. |
| `0x0424` S→C | Registration at `0x006E8C7E–0x006E8C8A` maps opcode `0x424` to `0x006CBCF0`. The handler calls the summon-cancel event action at `0x006CBCF0–0x006CBD04` and returns; it makes no datastore-reader call. This is the active message-specific empty-body action. |
| `0x050A` S→C | `Player_C::Packet_Group_9` dispatch row index `0x82` selects selector 3 and target `0x006E40F3` (reproducible initialized table row in `spec-057/group-dispatch.tsv`). Branch reads dwords at `0x006E40F9` and `0x006E4104`, then continues camera handling. |

For `0x0277`, `0x02C2`, `0x02C3`, `0x02D2`, and `0x02F4`, initialized
`CGGameUI::MessageHandler` rows are extracted from the pinned PE by
`.upstream/native-12340/cache-spec-057-evidence.py` and retained in
`.upstream/native-12340/spec-057/group-dispatch.tsv`; routing rows do not replace
the reviewed body branches above. The same limitation applies to the
`0x050A` `Player_C::Packet_Group_9` row.

### Pinned wowdecomp comparison for all owned rows

Inspected pinned wowdecomp revision `b1c71b8bd108823bca952f16c6f83a7ad33b9648` source paths below. `WoW/Source/Net/Types.h` names and enum values were treated as locators only; absence of a source handler/sender is not native proof. Native control-flow proof remains in the instruction trace and bounded literal review above. Combined with the native, AzerothCore, and wow_messages row findings below, this closes the previously undocumented second-priority comparison for every owned opcode/direction.

| Row / direction | wowdecomp source inspection and operational finding |
| --- | --- |
| `0x0043` S→C | `WoW/Source/Game/ClientGameTime.cpp::Packet_SMSG_GAMETIME_UPDATE` (`0x007E29C0`): two `uint32_t` reads, followed by `IsRead`. |
| `0x0044` C→S | No sender or message-specific body path found in pinned `WoW/Source`; enum name in `WoW/Source/Net/Types.h` is only metadata. This is an inspected absence, not proof of no traffic. |
| `0x0045` S→C | `ClientGameTime.cpp::Packet_SMSG_GAMETIME_SET` (`0x007E2B40`): two `uint32_t` reads, followed by `IsRead`. |
| `0x0046` C→S | No sender/body path found in pinned `WoW/Source`; enum name alone is not endpoint evidence. |
| `0x0047` S→C | `ClientGameTime.cpp::Packet_SMSG_GAMESPEED_SET` (`0x007E2840`): one float read, followed by `IsRead`. Codec preserves its raw binary32 word. |
| `0x0048` C→S | No sender/body path found in pinned `WoW/Source`; enum name alone is not endpoint evidence. |
| `0x0049` S→C | `ClientGameTime.cpp::Packet_SMSG_SERVERTIME` (`0x007E2A50`): two `uint32_t` reads, followed by `IsRead`. |
| `0x00F9` C→S | `WoW/Source/Ui/GameUI_Scripts.cpp::Script_OpeningCinematic` (`0x005166F0`): writes opcode, finalizes and sends without a body-field write. |
| `0x00FA` S→C | `WoW/Source/Object/ObjectClient/Player_C.cpp::Packet_Group_9` (`0x006E2E90`), `SMSG_TRIGGER_CINEMATIC` case: reads one `uint32_t`, then starts or defers that cinematic. |
| `0x00FB` C→S | `WoW/Source/Ui/GameUI.cpp::CGGameUI::StartCinematicCamera` (`0x00526370`): sends `CMSG_NEXT_CINEMATIC_CAMERA` with opcode only. |
| `0x00FC` C→S | `GameUI.cpp::CGGameUI::StopCinematicInternal` (`0x0051D7C0`): sends `CMSG_COMPLETE_CINEMATIC` with opcode only. |
| `0x01FD` C→S | `WoW/Source/Ui/PartyFrame.cpp::CGPartyInfo::ChangeRaidDifficulty` (`0x0052D8D0`) and `CCommand_SetDifficulty` (`0x0052D060`) each write opcode plus one `uint32_t`; caller checks are gameplay policy, not codec restrictions. |
| `0x020E` S→C | `PartyFrame.cpp::Packet_SMSG_PLAYER_DIFFICULTY_CHANGE` (`0x0052C460`), registered in `PartyFrame.cpp::Initialize`: selector `u32`; selectors 0→u8, 1/6/8→u32, 2–5/7/9→no tail. This corroborates the branch table; selector >9 takes the reconstruction's no-tail path, while native exits its selector path before tail dispatch. |
| `0x0277` S→C | `WoW/Source/Ui/GameUI.cpp::CGGameUI::MessageHandler`, `SMSG_PLAY_MUSIC` dispatch target: one `uint32_t` sound-kit ID. |
| `0x02C2` S→C | `GameUI.cpp::CGGameUI::MessageHandler`, `SMSG_INIT_WORLD_STATES` case: three `uint32_t` identifiers, `uint16_t` count, then count `{u32 state, u32 value}` records. `CGWorldStateInfo::InitWorldStates` in `WoW/Source/Ui/CGWorldStateInfo.cpp` stores second/third identifiers as area/sub-area state; no narrower ID validity is established. |
| `0x02C3` S→C | `GameUI.cpp::CGGameUI::MessageHandler`, `SMSG_UPDATE_WORLD_STATE` case: two `uint32_t` words, state then value. |
| `0x02D2` S→C | `GameUI.cpp::CGGameUI::MessageHandler`, `SMSG_PLAY_SOUND` case: one `uint32_t` sound-kit ID. |
| `0x02F4` S→C | `GameUI.cpp::CGGameUI::MessageHandler`, `SMSG_WEATHER` case: `u32 weatherId`, float intensity, `u8 abrupt`; weather lookup and `abrupt == 0` affect presentation only and do not narrow wire values. |
| `0x02F5` S→C | `WoW/Source/Object/ObjectClient/Player_C.cpp::Packet_SMSG_PLAY_TIME_WARNING` (`0x006CD270`): two dwords retained as signed `int32_t` locals and used for flag/time presentation. |
| `0x0314` S→C | No matching handler, sender, or body path found in pinned `WoW/Source`; `Types.h` name is catalog metadata only. |
| `0x0326` S→C | No matching handler, sender, or body path found in pinned `WoW/Source`; `Types.h` name is catalog metadata only. |
| `0x0329` C→S | `WoW/Source/Ui/GameUI_Scripts.cpp::Script_SetDungeonDifficulty` (`0x00526050`): opcode plus one `uint32_t` request field. |
| `0x0329` S→C | `GameUI.cpp::CGGameUI::MessageHandler` `MSG_SET_DUNGEON_DIFFICULTY` case: three `uint32_t` words, forwarded to difficulty state update. |
| `0x0403` S→C | `WoW/Source/Object/ObjectClient/Unit_C.cpp::Packet_SMSG_FORCE_DISPLAY_UPDATE` (`0x00716CD0`): reads `SmartGUID`; its `SmartGUID` helper (`0x0076DC20`) consumes mask-selected GUID octets. |
| `0x0412` S→C | `GameUI.cpp::CGGameUI::MessageHandler` `SMSG_OVERRIDE_LIGHT` case: three `uint32_t` values; zero/nonzero override changes action but not field layout. |
| `0x0424` S→C | `WoW/Source/Object/ObjectClient/Player_C.cpp::OnSummonCancel` (`0x006CBCF0`): performs the cancel-summon script event and reads no body fields. |
| `0x04D7` C→S | No matching sender or body path found in pinned `WoW/Source`; `Types.h` name is catalog metadata only. |
| `0x04D8` S→C | `Unit_C.cpp::Packet_SMSG_UNKNOWN_1240` (`0x00714B20`) is registered for this opcode and reads a full 8-byte GUID plus bounded string, then returns without consuming those values for a force-animation action. Under the no-op/unsupported-handler rule, this reconstruction does not establish a wire body; candidate fixtures stay quarantined. |
| `0x04F9` direction unresolved | No matching handler, sender, or body path found in pinned `WoW/Source`; no direction is inferred from `MSG_` spelling or `Types.h`. |
| `0x050A` S→C | `WoW/Source/Object/ObjectClient/Player_C.cpp::Packet_Group_9` (`0x006E2E90`), `SMSG_CAMERA_SHAKE` case: two `uint32_t` words; first selects a camera-shake record, second is used as sound-kit ID. |

#### Explicit adjudication for rows previously missing wowdecomp findings

- `0x02C2`: wowdecomp's handler agrees with native, AzerothCore `WorldStatePackets.cpp::{InitWorldStates::Write, UpdateWorldState::Write}` and `Player.cpp::Player::SendInitWorldStates` on three 4-byte IDs, u16 count, and 8-byte state/value records. AzerothCore stores these as signed `int32` but writes the same four bytes. The Wrath wowm declaration uses `Map`, `Area`, `Area` and `WorldState`; `world/world_common.wowm` and generated `world/shared/world_state_vanilla_tbc_wrath.rs` define each record as two u32s. Pinned `ember_output/smsg_init_world_states.json` omits `sub_area`; that projection matches the legacy 1.12 wowm field set, not its version-scoped 3.3.5 declaration, and has no target-build metadata. It is not evidence for this build. Generated `world/wrath/smsg_init_world_states.rs::{read_inner,write_into_vec,size}` uses closed ID conversions, `Vec::with_capacity` before count-feasibility validation, unchecked `as u16` count narrowing, and a body-size range ending in 524302. Native u16 count + 8-byte rows permits maximum body 524294; native trace controls. The generated codec's helper reads use `util::read_u32_le/read_u16_le`; its `size()` does not establish native validity.
- `0x02F4`: wowdecomp reads raw `u32/f32/u8`; AzerothCore `MiscPackets.cpp::Weather::Write` writes `uint32(WeatherID)`, `float(Intensity)`, and a `uint8(Abrupt)`; Wrath wowm `world/world/smsg_weather.wowm` declares `WeatherType, f32, WeatherChangeType`, and generated `world/wrath/smsg_weather.rs::{read_inner,write_into_vec}` uses those enums with exact 9-byte size. The generated enums reject values native reads; AzerothCore's bool constructor produces canonical 0/1 but does not prove receive-side rejection. Pinned `ember_output/smsg_weather.json` includes an additional `sound_id`, matching the legacy 1.12 wowm field set rather than the version-scoped 3.3.5 declaration; JSON has no target-build metadata and is not evidence for this build. No independent per-message wow_messages packet-vector test was found; generated testcase rendering is not independent byte evidence. Native raw field widths/order control.
- `0x0329` C→S and S→C: wowdecomp `GameUI_Scripts.cpp::Script_SetDungeonDifficulty` and `GameUI.cpp::MessageHandler` agree respectively with AzerothCore `InstancePackets.cpp::SetDungeonDifficultyClient::Read` (one u32) and `SetDungeonDifficulty::Write` (three u32), and the two Wrath wowm declarations. Generated shared codecs are `world/shared/msg_set_dungeon_difficulty_{client,server}_tbc_wrath.rs`; client reader narrows u32 through u8 before enum conversion, server `read_bool_u32` panics for values other than 0/1 and writer canonicalizes its last word. AzerothCore `HandleSetDungeonDifficultyOpcode` subsequently applies gameplay checks; those are not wire validation. Native layouts preserve raw words and are direction-specific.
- `0x0412`: wowdecomp reads three u32s and uses override-zero only to choose action. AzerothCore `Maps/Map.cpp` writes default-light, override-light and fade-time u32 words in both zone send paths; Wrath wowm declares the same three fields but types the last as `Seconds`, generated `world/wrath/smsg_override_light.rs` converts it to `Duration` and writes `as_secs() as u32`. Native only establishes three dwords; no unit or narrowing constraint is imported into this raw codec.
- `0x050A`: wowdecomp reads two u32s and uses them for DBC camera selection and sound playback. Wrath wowm `world/cinematic/smsg_camera_shake.wowm` and generated `world/wrath/smsg_camera_shake.rs` agree on two u32s. AzerothCore has only the opcode's catalog comment and `STATUS_NEVER` registration (`Opcodes.h/Opcodes.cpp`); no server writer was found. This source gap does not outweigh the native receiver.

For these generated codec paths, reviewed `wow_world_messages/src/util/functions/base.rs` scalar readers (`read_u8_le`, `read_u16_le`, `read_u32_le`, `read_f32_le`) and `read_bool_u32`; the latter panics outside 0/1. The generated `wow_world_messages` crate has no test tree, and these message declarations contain no packet-vector test cases; generated testcase-string helpers serialize proposed cases rather than provide independent byte evidence. AzerothCore's `src/test` tree has no matching message-specific tests. Reviewed shared `src/server/shared/Packets/ByteBuffer.h`: fundamental scalar `append/read` paths apply `EndianConvert`; bool writes canonical 0/1 while bool reads interpret positive signed-char values as true. AzerothCore's `WorldPacket` writers are the inspected reference implementation paths, not independent byte fixtures. `STATUS_NEVER`/opcode comments alone are catalog evidence, not body evidence. These comparisons do not adopt oracle gameplay limits or constructors as wire rules.

### Admitted-row numeric literal census and candidate adjudication

The pinned `.upstream/native-12340/opcode-literal-crossrefs.tsv` index contains
387 raw immediate hits for the 21 admitted numeric opcode values below. Counts
are literal occurrences, not endpoint evidence. The matching
`*-numeric-all-literals.txt` reports preserve each VA, containing function where
identified, instruction, handler/send-call correlations, and name-overlap
leads. Registration, sender, receiver, and body proof comes only from the
instruction traces above. The eight catalog-only values have 1,637 raw hits,
individually dispositioned in [`spec-057-literal-review.tsv`](spec-057-literal-review.tsv);
the 29 owned values therefore account for 2,024 exact-index hits in total.

| Opcode | Raw hits | Opcode-path evidence |
| --- | ---: | --- |
| `0x0043` | 43 | receiver registration; unrelated send-function/line-number candidates below |
| `0x0045` | 63 | receiver registration; `SendCast` candidate below is a failure selector |
| `0x0047` | 29 | receiver registration; character-delete/report values below are unrelated |
| `0x0049` | 38 | receiver registration |
| `0x00F9` | 9 | opcode-only sender; one `OnPlayerEvent` report-code hit below |
| `0x00FA` | 48 | registered receiver and `OnPlayerEvent` selector |
| `0x00FB` | 13 | opcode-only sender; shared-dispatch range-check hit below is for `0x020D` |
| `0x00FC` | 62 | opcode-only sender |
| `0x01FD` | 13 | two native senders; loot-response error-code candidate below |
| `0x020E` | 12 | registered receiver; arena/ComSat values below are not this world opcode |
| `0x0277` | 8 | registered receiver; equipment-set error-code candidates below |
| `0x02C2` | 8 | shared-handler registration; name overlaps are local initializers |
| `0x02C3` | 3 | shared-handler registration |
| `0x02D2` | 4 | shared-handler registration; play-sound script names are navigation only |
| `0x02F4` | 6 | shared-handler registration |
| `0x02F5` | 2 | registered receiver |
| `0x0329` | 7 | client sender, shared-handler registration, and result branch |
| `0x0403` | 5 | registered receiver |
| `0x0412` | 4 | shared-handler registration |
| `0x0424` | 8 | registered receiver; `Script_CancelSummon` name overlap below sends `0x02AC` |
| `0x050A` | 2 | player-event registration/teardown; camera-shake names are local assets/UI code |

All 387 admitted-value hits were inspected individually by exact instruction
and containing function; this was not a sample of the candidate reports. Their
instruction classes are 145 pushes, 100 comparisons, 70 moves, 67 arithmetic
operations, and five other immediates. The per-opcode reports produce 17
candidate direct `ClientServices::Send` correlations for admitted values: six
opcode writes are the send paths in the trace table; the other eleven are
false correlations adjudicated below. Handler registration/teardown and the
shared-dispatch branches are separately traced above. All remaining immediate
uses are local data, loop bounds, arithmetic/stack sizes, comparisons, I/O-port
or return-stack operands, or non-endpoint call arguments; exact VAs and
instructions remain in the pinned
`*-numeric-all-literals.txt` reports and raw index.

Potentially misleading cross-reference candidates were followed in the pinned
instructions:

- `0x0043` / `0x0049`: `0x005ADCE5` initializes the equipment-slot scan at
  `0x43`, and `0x005ADD17` compares its loop slot to `0x49`; neither value is
  the opcode written by that function's later send at `0x005ADDD0`. The other
  `0x0043` send-call correlation is `Spell_C_SpellFailed` at `0x008082CC`:
  `0x00808240` compares a failure reason and the error path writes opcode
  `0x012F` at `0x0080828A`. The `0x005C46CA` push is an argument in an
  object-manager lookup together with its file/string arguments, not a
  registration or send.
- `0x0045`: `SendCast` pushes `0x45` at `0x0080AEBD` only on its failed-cast
  branch, then calls `Spell_C_SpellFailed` at `0x0080AEC7`; this is an error
  selector, not the later `ClientServices::Send` opcode.
- `0x0047`: `ClientConnection::HandleCharacterDelete` compares its returned
  status byte to `0x47` at `0x006B1A36`; `ClientServices::Report` forms a local
  report code at `0x006B247E`. Neither instruction registers nor writes an
  opcode.
- `0x00F9`: `OnPlayerEvent` pushes `0xF9` at `0x006E32A4` to report helper
  `0x0081B530`; the independent client sender is traced at `0x005166F9`.
- `0x00FB`: `OnPlayerEvent` first subtracts `0x112` from the opcode at
  `0x006E2F93`, then compares the result with `0xFB` at `0x006E2F98`; that
  branch-range check is for original opcode `0x020D`, not a second `0x00FB`
  direction.
- `0x01FD`: `CGPlayer_C::OnLootResponse` passes `0x1FD` at `0x006D5537` to
  error resolver `0x005216F0`. Its two direct sends at `0x006D546C` and
  `0x006D5665` use packet opcode `0x015F` (writer input at `0x006D562F`);
  the `0x01FD` sender paths are the separate difficulty functions in the trace
  table.
- `0x020E`: `OnArenaTeamCommandResult` passes `0x20E` at `0x006CCC8E` to
  result mapper `0x005216F0`. The `ComSatClient_SetCurrentSessionId` hit at
  `0x007DF1AE` is passed to local helper `0x0060BF10`; its later world send at
  `0x007DF243` uses a separately prepared `0x03D3` message. The other ComSat
  hits occur in local session/event paths, not in the native `0x020E` handler
  registration or body branch.
- `0x0277`: `CGEquipmentManager::SaveSet` calls `ClientServices::Send` at
  `0x005ADFE1`, then pushes `0x277` at `0x005ADFE7` to report helper
  `0x0081B530`; `DeleteEquipmentSet` similarly sends at `0x005AE31E` before
  pushing the report value at `0x005AE324`. `ModifyEquipmentSet` passes it to
  the same report helper at `0x005AF446–0x005AF44B`. `0x00753DD7` is a local
  `CGBag_C::GetGameError` value, and `0x009221B4` / `0x0095E0EB` pass the same
  scalar to non-network helper calls. The sole message route is the registered
  music receiver above, not these error paths.
- `0x0329`: the unlabelled push at `0x004CA260` is part of a local object-table
  lookup/error path; `0x009C81B0` passes `0x329` with source metadata to crash
  reporter `0x0095D080`. Neither is a packet endpoint.
- `0x0424`: function-name overlap `Script_CancelSummon` sends opcode `0x02AC`
  (written at `0x0051B148`), not `0x0424`. The other send-call correlation is
  `CGPartyInfo::ChangeRaidDifficulty`; its `0x0424` match at `0x0052D8D3` is
  stack allocation. `0x0424` itself is only the active server receiver traced
  above.
- `0x0277` play-music and `0x050A` camera-shake name overlaps identify client
  script/data/UI routines; they are not substitutes for the registered native
  receiver traces. Likewise, the `0x02C2` `CGWorldStateInfo` name overlap is a
  local initializer, while network dispatch/body reads are the separately
  traced `CGGameUI::MessageHandler` path.

## Admitted body contracts

| Row / direction | Native path and observed body | Source comparison | Independent literal fixtures / tests |
| --- | --- | --- | --- |
| `0x0043` `SMSG_GAMETIME_UPDATE`, S→C | `Packet_SMSG_GAMETIME_UPDATE` at `0x007E29C0`, registered by `ClientInitializeGameTime` (`0x007E2BD0`): reads encoded-time u32 and timezone u32, then checks `IsRead`; exact 8-byte body. | wowdecomp `Game/ClientGameTime.cpp`; no matching wowm/AC writer. | `S057-0043-SC-GAME-TIME-UPDATE`; `raw_game_time_and_warning_fields_match_independent_bytes` |
| `0x0045` `SMSG_GAMETIME_SET`, S→C | `Packet_SMSG_GAMETIME_SET` at `0x007E2B40`: encoded-time u32 + timezone u32; `IsRead` check; 8 bytes. | Same source; no matching wowm/AC writer. | `S057-0045-SC-GAME-TIME-SET`; same test |
| `0x0047` `SMSG_GAMESPEED_SET`, S→C | `Packet_SMSG_GAMESPEED_SET` at `0x007E2840`: one binary32 word; `IsRead` check; 4 bytes. | Same source; no matching wowm/AC writer. | `S057-0047-SC-GAME-SPEED-SET`; same test |
| `0x0049` `SMSG_SERVERTIME`, S→C | `Packet_SMSG_SERVERTIME` at `0x007E2A50`: encoded-time u32 + last-tick u32; `IsRead` check; 8 bytes. | Same source; no matching wowm/AC writer. | `S057-0049-SC-SERVER-TIME`; same test |
| `0x00F9` `CMSG_OPENING_CINEMATIC`, C→S | `Script_OpeningCinematic` (`0x005166F0..0x00516758`) writes opcode then sends without body-field writes: empty body on this sender path. | wowm declaration absent; AzerothCore registers `STATUS_NEVER`/`Handle_NULL`. Native-only evidence; no cross-source agreement claimed. | `S057-00F9-CS-OPENING-CINEMATIC-EMPTY`; `cinematic_client_requests_are_distinct_empty_bodies`; detailed trace in [SPEC-071 cinematic review](spec-071-cinematic-review.md) |
| `0x00FA` `SMSG_TRIGGER_CINEMATIC`, S→C | Registered handler VA `0x006E2E90`; opcode branch reads one u32 through `0x0047B3C0` and passes it to cinematic start. Binana locator says `OnPlayerEvent`; wowdecomp labels the shared source routine `Player_C::Packet_Group_9`; neither label is native proof. | AzerothCore `Player::SendCinematicStart` writes u32; wowm declares `CinematicSequenceId<u32>`. Native accepts raw u32; generated closed enum does not. | `S057-00FA-SC-TRIGGER-CINEMATIC-{ZERO,U32,MAX}`; `trigger_cinematic_literal_preserves_raw_sequence_ids`; [cinematic review](spec-071-cinematic-review.md) |
| `0x00FB` `CMSG_NEXT_CINEMATIC_CAMERA`, C→S | `CGGameUI__StartCinematicCamera` (`0x00526370..0x005264ED`) sends opcode `0x00FB` with no payload write: empty body. | AzerothCore `HandleNextCinematicCamera` and wowm declare no fields. | `S057-00FB-CS-NEXT-CAMERA-EMPTY`; `cinematic_client_requests_are_distinct_empty_bodies`; [cinematic review](spec-071-cinematic-review.md) |
| `0x00FC` `CMSG_COMPLETE_CINEMATIC`, C→S | `CGGameUI__StopCinematicInternal` (`0x0051D7C0..0x0051D95B`) sends opcode `0x00FC` with no payload write: empty body. | AzerothCore `HandleCompleteCinematic` and wowm declare no fields. | `S057-00FC-CS-COMPLETE-CINEMATIC-EMPTY`; same test; [cinematic review](spec-071-cinematic-review.md) |
| `0x01FD` `CMSG_CHANGEPLAYER_DIFFICULTY`, C→S | Native senders `CComand_SetDifficulty` (`0x0052D060`) and `CGPartyInfo::ChangeRaidDifficulty` (`0x0052D8D0`) each write opcode plus one dword and send. The command helper's caller-specific range check does not narrow codec validity. | wowm declaration absent; AzerothCore has no active handler. Native senders establish this direction/layout; caller gameplay checks are not codec rules. | `S057-01FD-CS-CHANGE-PLAYER-DIFFICULTY`; `difficulty_requests_match_literal_bodies` |
| `0x020E` `SMSG_CHANGEPLAYER_DIFFICULTY_RESULT`, S→C | `Packet_SMSG_PLAYER_DIFFICULTY_CHANGE` at `0x0052C460` reads selector u32; selector 0 reads u8, 1/6/8 read u32, 2–5/7/9 read no tail, default reads no tail. | Native party handler registration at `PartyFrame.cpp` initialization; no matching wowm declaration or AzerothCore writer. No native suffix check. | `S057-020E-SC-DIFFICULTY-RESULT-0..9/UNKNOWN`; `difficulty_result_branches_match_literal_bodies`, `difficulty_result_unknown_variant_rejects_known_selectors` |
| `0x0277` `SMSG_PLAY_MUSIC`, S→C | `CGGameUI::MessageHandler` (`0x00526530`), dispatch table selector 3 target `0x005267FC`; one raw u32 read at `0x00526803`. | AzerothCore `PlayMusic::Write`, `MiscPackets.cpp:48–69`; wowm `world/world/smsg_play_music.wowm`; all agree on 4 bytes. | `S057-0277-SC-PLAY-MUSIC-{ZERO,RAW,MAX}`; `standalone_music_and_sound_preserve_raw_u32_ids`; [audio review](spec-071-audio-review.md) |
| `0x02C2` `SMSG_INIT_WORLD_STATES`, S→C | Shared `CGGameUI::MessageHandler` dispatch table selector 7 target `0x00526937`: map/zone/area u32s, u16 count, then count pairs of u32 state/value. Native count width limits body to `14 + 8*65535 = 524294` bytes. | AzerothCore `WorldStatePackets.cpp` and `Player.cpp`; wowm same field widths but generated Map/Area enums and size/count behavior are defective; see [ORACLE-057](../../specs/KNOWN-ORACLE-BUGS.md#oracle-057-raw-client-presentation-values-and-counted-world-state-bounds). | `S057-02C2-SC-INIT-STATES-{EMPTY,MULTI,ONE-MAX-IDS}` plus maximum-count byte test; `counted_world_state_bodies_check_boundaries_and_preserve_raw_words`, `world_state_count_maximum_and_maximum_plus_one_are_checked` |
| `0x02C3` `SMSG_UPDATE_WORLD_STATE`, S→C | Dispatch table selector 8 target `0x005269E5`: two raw u32 reads, state then value. | AzerothCore `WorldStatePackets` and wowm agree on pair widths. | `S057-02C3-SC-UPDATE-WORLD-STATE`; `counted_world_state_bodies_check_boundaries_and_preserve_raw_words` |
| `0x02D2` `SMSG_PLAY_SOUND`, S→C | Shared handler dispatch table selector 9 target `0x00526820`; one raw u32 read at `0x00526827`. | AzerothCore `Playsound::Write`, `MiscPackets.cpp:48–69`; wowm declares one u32. Distinct from object-sound packet. | `S057-02D2-SC-PLAY-SOUND-{ZERO,RAW,MAX}`; `standalone_music_and_sound_preserve_raw_u32_ids`; [audio review](spec-071-audio-review.md) |
| `0x02F4` `SMSG_WEATHER`, S→C | Shared handler dispatch table selector 11 target `0x00526A69`: raw weather-ID u32, float, abrupt u8; handler looks up ID and tests only `abrupt == 0`. | AzerothCore `Weather::Write` (`MiscPackets.cpp:20–35`) corroborates widths. wowm's closed `WeatherType`/`WeatherChangeType` enums reject raw values native consumes. | `S057-02F4-SC-WEATHER`; `weather_keeps_float_bits_and_noncanonical_change_octets` |
| `0x02F5` `SMSG_PLAY_TIME_WARNING`, S→C | `Packet_SMSG_PLAY_TIME_WARNING` at `0x006CD270` reads two 32-bit words as signed flags/seconds and applies flag tests; no explicit `IsRead` check. | AzerothCore `PlayTimeWarning::Write`, `MiscPackets.cpp:172`, writes u32 flag and i32 remaining seconds. No matching wowm declaration. | `S057-02F5-SC-PLAY-TIME-WARNING`; `raw_game_time_and_warning_fields_match_independent_bytes` |
| `0x0329` `MSG_SET_DUNGEON_DIFFICULTY`, C→S | `Script_SetDungeonDifficulty` (`0x00526050`) writes opcode and one raw u32. | wowm declares one `(u32)DungeonDifficulty`; AzerothCore `SetDungeonDifficultyClient::Read` reads u32. | `S057-0329-CS-SET-DUNGEON-DIFFICULTY`; `difficulty_requests_match_literal_bodies` |
| `0x0329` `MSG_SET_DUNGEON_DIFFICULTY`, S→C | Registered `CGGameUI::MessageHandler` (`0x00526530`) branch reads three u32 words, then applies the difficulty state. | AzerothCore `SetDungeonDifficulty::Write` writes three u32s. wowm's Bool32 conversion loses raw third-word values and may panic. | `S057-0329-SC-SET-DUNGEON-DIFFICULTY`; `difficulty_requests_match_literal_bodies` |
| `0x0403` `SMSG_FORCE_DISPLAY_UPDATE`, S→C | `Packet_SMSG_FORCE_DISPLAY_UPDATE` at `0x00716CD0` reads one packed `SmartGUID`, looks up a unit, and refreshes display info. | No matching wowm declaration or AzerothCore writer. Native `SmartGUID` read establishes mask-prefixed packed-GUID body. | `S057-0403-SC-FORCE-DISPLAY-UPDATE-{PACKED-GUID,SELECTED-ZERO}`; `lighting_camera_and_packed_guid_layouts_are_exact` |
| `0x0412` `SMSG_OVERRIDE_LIGHT`, S→C | Registered `CGGameUI::MessageHandler` (`0x00526530`) branch reads three u32 fields and applies light override. | AzerothCore `Map.cpp:3209,3308` writes three u32s; wowm declares matching fields. | `S057-0412-SC-OVERRIDE-LIGHT`; `lighting_camera_and_packed_guid_layouts_are_exact` |
| `0x0424` `SMSG_SUMMON_CANCEL`, S→C | Active `OnSummonCancel` handler at `0x006CBCF0` signals `SCRIPT_EVENT_CANCEL_SUMMON` without reading body fields. This establishes an empty-body message-specific action. | AzerothCore has no active handler/writer; wowm declaration absent. | `S057-0424-SC-SUMMON-CANCEL-EMPTY`; `summon_cancel_is_a_native_empty_presentation_signal` |
| `0x050A` `SMSG_CAMERA_SHAKE`, S→C | `Player_C::Packet_Group_9` table at `0x006E44F4/0x006E44E0`, row index `0x82`, selector 3 targets `0x006E40F3`; branch reads two u32 words at `0x006E40F9` and `0x006E4104`, then invokes camera action. | wowm declares two u32s. AzerothCore catalog marks server direction `STATUS_NEVER`; no writer was found. | `S057-050A-SC-CAMERA-SHAKE`; `lighting_camera_and_packed_guid_layouts_are_exact` |

For `0x0277`, `0x02C2`, `0x02C3`, `0x02D2`, and `0x02F4`, initialized
shared-handler table evidence is reproducibly extracted from the pinned PE by
`cache-spec-057-evidence.py`; `.upstream/native-12340/spec-057/group-dispatch.tsv`
records table indices, selectors, targets, and image hash. The table alone
proves routing only; body fields above come from reviewed handler branches.
The `0x050A` entry similarly has a separate Player_C table extraction.

## Catalog-only dispositions

These are reviewed catalog rows, not codec implementations and not claims of
universal nonexistence, malformed payloads, or impossibility of traffic.

| Row | Evidence and disposition |
| --- | --- |
| `0x0044` `CMSG_GAMETIME_SET` | No handler-map registration or sender association. AzerothCore `STATUS_NEVER`/`Handle_NULL`; wowm has no body. Its 977 raw immediate hits include 24 pushes; every hit is dispositioned in the ledger below. Three direct-send-function overlaps are stack cleanup/allocation (`0x0050AD87`, `0x0059BCF3`) or a flag mask (`0x0080B027`), not opcode writes. |
| `0x0046` `CMSG_GAMESPEED_SET` | No handler-map registration or direct-send-function overlap. AzerothCore `STATUS_NEVER`/`Handle_NULL`; no wowm body. All 51 hits, including 11 pushes, are dispositioned below; matching name candidates are navigation only. |
| `0x0048` `CMSG_SERVERTIME` | No handler-map registration or sender association. AzerothCore `STATUS_NEVER`/`Handle_NULL`; no wowm body. All 580 hits, including 56 pushes, are dispositioned below. Three direct-send-function overlaps are a comparison (`0x0050A62C`), stack allocation (`0x005E85D3`), and object-pointer arithmetic (`0x006E6D7F`), not opcode writes. |
| `0x0314` `SMSG_GAMETIMEBIAS_SET` | No active handler, sender, ACore writer, or wowm body. Of three hits, `0x0040D23C` passes `0x314` as `maxChars` to bounded string-copy helper `0x004127FB`; `0x0072B7F3` and `0x00770583` are stack-size immediates. |
| `0x0326` `SMSG_GHOSTEE_GONE` | No active handler, sender, ACore writer, or wowm body. Sole hit `0x007235C9` is a source-line argument to `ClntObjMgrObjectPtr` (`0x004D4DB0`), alongside file-string and unit-type arguments; not packet use. |
| `0x04D7` `CMSG_FORCE_ANIM` | No native handler-map registration or sender association; no active ACore handler/wowm declaration. Four pushes occur in animation, texture, effect-update and async-callback routines (`0x004A7F9E`, `0x004B96D2`, `0x006FA0D6`, `0x007C75F5`); none is a `Send` or registration argument. |
| `0x04D8` `SMSG_FORCE_ANIM` | Registration at `0x00742A4F` maps opcode to `0x00714B20`; teardown clears it at `0x007430C5`. The handler reads eight bytes via `0x0047B400` and calls the bounded string reader with a 512-byte destination at `0x00714B46`, then returns at `0x00714B54` without using fields or performing an animation action. This registered no-op stub does not establish a codec body. No paired native sender, ACore writer, or wowm declaration found. Candidate bytes remain quarantined under `tests/fixtures/spec_057/unresolved/`. |
| `0x04F9` `MSG_VIEW_PHASE_SHIFT` | Zero raw immediate hits and no handler-map registration or direct sender candidate; no matching wowm body or active ACore handler. Preserve unresolved MSG direction; no body contract inferred. |

### Exhaustive literal-hit dispositions

[`spec-057-literal-review.tsv`](spec-057-literal-review.tsv) records every row
from the pinned raw immediate cross-reference index for the eight catalog-only
values, including VA, containing symbol where available, instruction bytes and
individual disposition. Counts: `0x0044` 977, `0x0046` 51, `0x0048` 580,
`0x0314` 3, `0x0326` 1, `0x04D7` 4, `0x04D8` 21, `0x04F9` 0 (1,637 hits
across seven values). The retained native index is
`.upstream/native-12340/opcode-literal-crossrefs.tsv`; reports are reproducible
from the pinned PE/disassembly and cached index. Ledger SHA-256 is
`897e9cdb24e36bb2e6971cc0400e400067beae86f9de0efde7c3e9c2f8a23300`; raw
cross-reference index SHA-256 is
`9fc186a8c394ec80a9ad0befd777fa975ac27529cd31d200b86c3c09691f7791`.
The review also correlated all 462 indexed direct `ClientServices::Send` call
sites (index SHA-256
`e693f76362593f8e6a138f2d4b01e8a50a29f031830e858465d2799591f01b11`) and the
handler-map/set/clear indexes. Raw immediate matches are never treated as packet evidence by
numeric value alone. In particular, `0x04D8`'s two relevant hits prove
registration/teardown only; its other 19 hits are local arithmetic, data or
comparison operands. The TSV's per-row classifications and endpoint overlaps
are bounded to these static native paths; they do not claim universal absence
of indirect or runtime-generated traffic.

## Oracle differences and fixture status

`specs/KNOWN-ORACLE-BUGS.md#oracle-057-raw-client-presentation-values-and-counted-world-state-bounds`
records the pinned generated-code defects: closed enum validation for raw
cinematic/map/area/weather/difficulty IDs, wrong world-state maximum and
unchecked generated count narrowing, allocation before count feasibility, and
`Bool32` panic/loss for noncanonical group words. Local codecs preserve native
raw values and enforce checked count/bounds before allocation.

`tests/fixtures/spec_057/README.md` indexes independent synthetic body bytes.
They are hand-specified expected literals, not packet captures or output
harvested from source codecs. Public tests compare exact bytes and lengths,
cover fixed-layout truncations and suffix rejection, each difficulty-result
tail, known selectors rejected through the `Unknown` variant, both cinematic
direction shapes, world-state zero/one/multiple/max count and `u32::MAX`
identifiers, raw enum-like values, and arbitrary inputs. `proptest` is not fuzz
assurance; repository has no approved fuzz harness/smoke target. No hosted CI result,
client execution, native capture, or native EOF policy is claimed.
