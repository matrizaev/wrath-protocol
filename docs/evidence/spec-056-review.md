# SPEC-056 account-cache and client-settings review

Status: all 19 owned opcode slots have native-evidenced directional body
contracts, public codecs, independent literals, and focused tests. No slot is
catalog-only. This dossier closes the prior missing `0x04AB` row and audits the
18 bodies delivered earlier under SPEC-070/SPEC-071. See the [archived owner
spec](../../specs/implemented/SPEC-056-account-cache-and-client-settings.md)
and [independent fixture index](../../tests/fixtures/spec_056/README.md).

## Pinned evidence

- Native target: unmodified WoW 3.3.5a Windows x86 build 12340, PE SHA-256
  `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`;
  cached `.text` SHA-256
  `cfb4c98f727135309b699f3a6ac7ffab7e6928a30a3df68b7e3195cf14f23e2a`.
- `wow_messages`: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
- AzerothCore: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
- `wowdecomp`: `b1c71b8bd108823bca952f16c6f83a7ad33b9648`.
- Reproduce cached native opcode/name queries from repository root with
  `python3 .upstream/native-12340/cache-spec-056-evidence.py`. Verify the cache
  with `sha256sum -c .upstream/native-12340/SHA256SUMS` and verify all SPEC-056
  reports with `(cd .upstream/native-12340 && sha256sum -c spec-056/SHA256SUMS)`.
  The script hashes and reuses the cached image, `.text` disassembly, and
  indexes; no execution or new disassembly. Report artifacts are search aids,
  not wire proof. Reviewed control flow below and earlier detailed dossiers
  control conclusions.

Native disassembly establishes actual client routes and field operations;
`wowdecomp` functions below have matching `// OFFSET` values and corroborate
those traces. Lower-priority source differences are recorded rather than
silently adopted. No packet captures, network framing, native EOF behavior, or
hosted-CI run is claimed.

## Per-row four-source disposition

| Opcode / direction | Native build-12340 path and observed body | Matching `wowdecomp` reconstruction | Pinned `wow_messages` declaration | Pinned AzerothCore path | Frozen contract / fixture |
| --- | --- | --- | --- | --- | --- |
| `0x00FD` `SMSG_TUTORIAL_FLAGS` S→C | `WowClientInit` registration `0x0040418D..0x00404192` selects `0x00530920..0x005309B5`; receiver takes all remaining bytes via `GetDataInSitu` (`0x0047B6B0`), computes bits as `bytes × 8`, sizes storage to `ceil(bits / 32)`, and copies bytes into both bitfields. No fixed width or u32-alignment check. | `Ui/Tutorial.cpp::CGTutorial::OnTutorialFlags` and `Engine/Source/Storm/H/stpl.h::TSBitField::Load` (`0x00530920`, `0x0047B6B0`, reconstructed `Load`): variable remainder bitmap. | `character_screen/smsg_tutorial_flags.wowm`: conventional writer form is eight u32 words; generated `read_inner` rejects `body_size != 32`, and attached fixture only covers 32 bytes. | `Server/WorldSession.cpp::SendTutorialsData` writes eight u32 words (32 bytes). | Native body is an unprefixed variable-length tutorial-bitmap remainder; `S056-00FD-SC-TUTORIAL-EMPTY`, `S056-00FD-SC-TUTORIAL-ONE-BYTE`, `TUT-32`, and `S056-00FD-SC-TUTORIAL-33-BYTES`. The 32-byte source output is conventional, not a native validity bound. |
| `0x00FE` `CMSG_TUTORIAL_FLAG` C→S | `CGTutorial__FlagTutorial`, `0x00530450..0x00530503`, writes one raw u32. | `Ui/Tutorial.cpp::CGTutorial::FlagTutorial`, `0x00530450`, writes tutorial u32. | `login_logout/cmsg_tutorial_flag.wowm`: u32. | `CharacterHandler.cpp::HandleTutorialFlag` reads u32. | Raw u32; no tutorial policy. `S056-00FE-TUTORIAL-FLAG-ZERO/RAW/MAX`. |
| `0x00FF` `CMSG_TUTORIAL_CLEAR` C→S | `CGTutorial__ClearTutorials`, `0x00530510..0x00530622`, sends without body fields. | `Ui/Tutorial.cpp::CGTutorial::ClearTutorials`, `0x00530510`, sends empty body. | `login_logout/cmsg_tutorial_clear.wowm`: empty. | `CharacterHandler.cpp::HandleTutorialClear` ignores body. | Empty complete body. `S056-00FF-TUTORIAL-CLEAR-EMPTY`. |
| `0x0100` `CMSG_TUTORIAL_RESET` C→S | `CGTutorial__ResetTutorials`, `0x00530630..0x005306F3`, sends without body fields. | `Ui/Tutorial.cpp::CGTutorial::ResetTutorials`, `0x00530630`, sends empty body. | `login_logout/cmsg_tutorial_reset.wowm`: empty. | `CharacterHandler.cpp::HandleTutorialReset` ignores body. | Empty complete body. `S056-0100-TUTORIAL-RESET-EMPTY`. |
| `0x0128` `CMSG_SET_ACTION_BUTTON` C→S | `CGActionBar__SlotChanged`, `0x005AA390..0x005AA466`, writes u8 slot + u32 raw action word. | `Ui/ActionBarFrame.cpp::CGActionBar::SlotChanged`, `0x005AA390`, same writes. | `client_set/cmsg_set_action_button.wowm` splits the same four action bytes into u16/u8/u8. | `Handlers/MiscHandler.cpp::HandleSetActionButtonOpcode` reads u8 + u32. | Five bytes; retain packed u32. `S056-0128-ACTION-BUTTON-PACKED`. |
| `0x0129` `SMSG_ACTION_BUTTONS` S→C | Registered `OnActionButtons`, `0x006D8750..0x006D886F`: selector u8; 0/1 read 144 u32s; 2 and unknown selectors read none. | `Object/ObjectClient/Player_C.cpp::Packet_SMSG_ACTION_BUTTONS`, `0x006D8750`, same selector/read branches. | `character_screen/smsg_action_buttons.wowm` enum-converts behavior and its generated record helper splits packed words incorrectly. | `Entities/Player/Player.cpp::SendActionButtons` writes raw u32 words for known 0/1 and none for 2; generic unknown-value sender branch differs from native. | 0/1 => 577 bytes; 2/unknown => one byte. Preserve raw words and selector; complete decoder rejects suffix. `ORACLE-056-ACTION-BUTTONS-RAW-LAYOUT`; independent behavior-0/behavior-1 literals plus clear and unknown-selector fixtures. |
| `0x013D` `CMSG_SET_SELECTION` C→S | `CGGameUI__SendTarget`, `CGGameUI__ClearTarget`, and `CGGameUI__EnterWorld` send full u64 GUID. | `Ui/GameUI.cpp` sender paths at `0x00518DC0`, `0x005241B0`, and `0x00528010` write full GUID. | `client_set/cmsg_set_selection.wowm`: full Guid/u64. | `Handlers/MiscHandler.cpp::HandleSetSelectionOpcode` reads `ObjectGuid`. | Full little-endian u64 GUID. `SELECT-FULL-GUID`. |
| `0x013E` `CMSG_DELETEEQUIPMENT_SET` C→S | `CGEquipmentManager__DeleteEquipmentSet`, `0x005AE260..0x005AE37A`, emits packed GUID. | `Ui/EquipmentManager.cpp::CGEquipmentManager::DeleteEquipmentSet`, `0x005AE260`, uses `SmartGUID`. | `client_set/cmsg_deleteequipment_set.wowm`: PackedGuid. | `Handlers/CharacterHandler.cpp::HandleEquipmentSetDelete` reads packed GUID. | One packed GUID. `S056-013E-DELETE-GUID-ZERO/MIXED`. |
| `0x015A` `CMSG_REPOP_REQUEST` C→S | `CGPlayer_C__HandleRepopRequest`, `0x006D2950..0x006D29DF`, emits one boolean-normalized u8. | `Object/ObjectClient/Player_C.cpp::CGPlayer_C::HandleRepopRequest`, `0x006D2950`, writes `a2 != 0` as u8. | `client_set/cmsg_repop_request.wowm` and generated wrapper declare empty body; this conflicts with native and ACore. | `Handlers/MiscHandler.cpp::HandleRepopRequestOpcode` consumes one u8. | One raw u8; stock sender emits 0/1. `S056-015A-REPOP-ZERO/ONE/RAW`. |
| `0x01E0` `CMSG_SET_SHEATHED` C→S | `CGUnit_C__SetSheatheState`, `0x00736D30..0x007370CA`, writes one u32 state. | `Object/ObjectClient/Unit_C.cpp::CGUnit_C::SetSheatheState`, `0x00736D30`, writes state u32. | `client_set/cmsg_setsheathed.wowm`: u32 sheath state. | `Server/Packets/CombatPackets.cpp::SetSheathed::Read` reads u32. | Raw u32. `S056-01E0-SHEATH-ZERO/RAW`. |
| `0x01F4` `CMSG_ZONEUPDATE` C→S | `AreaListSendZoneUpdate`, `0x0078EE30..0x0078EEA2`, sends opcode + raw zone u32 for nonzero sender input. | `WorldClient/AreaList.cpp::AreaListSendZoneUpdate`, `0x0078EE30`, same conditional/write/send; caller traced at `0x0078EEB0`. | `client_set/cmsg_zoneupdate.wowm` declares an Area enum; attached examples are 1.12-only. | `Handlers/MiscHandler.cpp::HandleZoneUpdateOpcode` reads u32. | Raw u32; no catalog restriction. Sender-side zero suppression is not decoder validity. `S056-01F4-ZONE-ZERO/RAW/MAX`. |
| `0x0209` `SMSG_ACCOUNT_DATA_TIMES` S→C | Dynamic registration at `0x006B9927`; `ServerAccountDataTimes`, `0x006B94C0..0x006B9663`, reads u32/u8/u32 and exactly `popcount(mask & 0xFF)` timestamp u32s. | `WowSvcs/WowSvcsClient/AccountData.cpp::Packet_SMSG_ACCOUNT_DATA_TIMES`, `0x006B94C0`, same low-eight-bit mask semantics. | `login_logout/smsg_account_data_times.wowm` generated `CacheMask::read` selects all 32 bits; corrected by native/AC. | `Server/WorldSession.cpp::SendAccountDataTimes` selects only low eight bits. | Preserve raw mask; timestamp count is `popcount(mask & 0xFF)`. `ORACLE-056-ACCOUNT-DATA-MASK`; five aggregate timestamp fixtures plus
`S056-0209-SC-MASK-BIT-1` through `S056-0209-SC-MASK-BIT-7`. |
| `0x020A` `CMSG_REQUEST_ACCOUNT_DATA` C→S | `DownloadAccountData`, `0x006B92C0..0x006B933D`, sends one u32 type. | `WowSvcs/WowSvcsClient/AccountData.cpp::DownloadAccountData`, `0x006B92C0`, writes one u32 type. | `login_logout/cmsg_request_account_data.wowm`: u32. | `Handlers/MiscHandler.cpp::HandleRequestAccountData` reads one u32. | One raw u32. `REQUEST-TYPE-RAW`. |
| `0x020B` `CMSG_UPDATE_ACCOUNT_DATA` C→S | `UploadAccountData`, `0x006B9100..0x006B92B8`, writes three u32s then compressed remainder; zero size skips compression. | `WowSvcs/WowSvcsClient/AccountData.cpp::UploadAccountData`, `0x006B9100`, same ordered fields and zero-size branch. | `login_logout/cmsg_update_account_data.wowm` encodes declared size plus compressed remainder. | `Handlers/MiscHandler.cpp::HandleUpdateAccountData` reads type/time/size and remainder. | Type/time/declared-size u32 + zlib remainder when size > 0; retain opaque remainder for zero size. Caller-selected output cap is not wire validity. `UPLOAD-*` fixtures. |
| `0x020C` `SMSG_UPDATE_ACCOUNT_DATA` S→C | `UpdateAccountData`, `0x006B9730..0x006B98F6`, reads full u64 GUID, three u32s, then remaining compressed bytes. | `WowSvcs/WowSvcsClient/AccountData.cpp::Packet_SMSG_UPDATE_ACCOUNT_DATA`, `0x006B9730`, same field order/zero-size path. | `login_logout/smsg_update_account_data.wowm` and shared Wrath codec declare GUID + type/time/size + compressed remainder. | `Handlers/MiscHandler.cpp` account-data response writer emits same layout. | Full u64 owner GUID, type/time/declared-size u32 + conditional zlib/opaque remainder. `UPDATE-RESPONSE-*` fixtures. |
| `0x02BF` `CMSG_SET_ACTIONBAR_TOGGLES` C→S | `Script_SetActionBarToggles`, `0x005A8290..0x005A832F`, sends one u8; native UI helper constructs low four bits. | `Ui/ActionBarFrame_Scripts.cpp::Script_SetActionBarToggles`, `0x005A8290`, writes one u8. | `client_set/cmsg_set_actionbar_toggles.wowm`: u8. | `Handlers/MiscHandler.cpp::HandleSetActionBarToggles` reads/stores u8. | One raw u8; no codec bit restriction. `S056-02BF-ACTIONBAR-TOGGLES-ZERO/RAW`. |
| `0x0463` `SMSG_UPDATE_ACCOUNT_DATA_COMPLETE` S→C | Registered receiver `0x006B8FC0..0x006B8FE9` reads two u32s. | `WowSvcs/WowSvcsClient/AccountData.cpp::Packet_SMSG_UPDATE_ACCOUNT_DATA_COMPLETE`, `0x006B8FC0`, reads two u32s. | `login_logout/smsg_update_account_data_complete.wowm`: two u32s. | `Handlers/MiscHandler.cpp` writes type and a second raw/zero u32. | Two raw u32 words. `UPDATE-COMPLETE-RAW`. |
| `0x04AB` `SMSG_CLIENTCACHE_VERSION` S→C | Realm registration pushes `0x04AB` and `0x00464F50` at `0x004651F8`; dispatch compares opcode at `0x00465038` and calls `0x00464730`; `HandleClientCacheVersion` reads u32 through `0x0047B3C0`. | `WowServices/RealmConnection.cpp::RealmConnection::MessageHandler` routes `SMSG_CACHE_VERSION` to `HandleClientCacheVersion`, `0x00464730`; method reads u32 and sets cache version. | `login_logout/smsg_clientcache_version.wowm`: one u32 version; Wrath codec requires exactly four body bytes. | `Handlers/AuthHandler.cpp::SendClientCacheVersion` writes u32 into four-byte packet; `Opcodes.cpp:1326` catalog registration is not layout proof. | One raw little-endian u32. `S056-04AB-SC-VERSION-ZERO/MIXED/MAX`; native direction/layout blocker resolved. |
| `0x04FF` `CMSG_READY_FOR_ACCOUNT_DATA_TIMES` C→S | `Script_ReadyForAccountDataTimes`, `0x004DE390..0x004DE42F`, sends opcode with no body-field writes. | `Glue/GlueScriptEvents_Scripts.cpp::Script_ReadyForAccountDataTimes`, `0x004DE390`, constructs empty request. | `character_screen/cmsg_ready_for_account_data_times.wowm`: empty. | `Handlers/MiscHandler.cpp::HandleReadyForAccountDataTimes` ignores body. | Empty complete body. `READY-EMPTY`. |

## Native literal-candidate audit

The identity-pinned numeric reports under `.upstream/native-12340/spec-056/`
were checked for each of the 19 owned opcode values. Counts below are distinct
instruction hits from each numeric report; name-query reports are alternate
navigation views, not additional hits. Counts include ordinary immediates,
stack sizes, masks, sentinels, and UI values, so they are not packet evidence.
Candidate function names and `ClientServices::Send` proximity were treated as
leads. Message-shaped paths were checked through opcode selection, body writes,
and branch exits; matching numeric values in unrelated paths were not accepted
as packet evidence. Report files remain retained query output, not standalone
proof.

| Opcode | Numeric-hit count | Native path selected after instruction trace; plausible collisions rejected |
| --- | ---: | --- |
| `0x00FD` | 11 | `WowClientInit` registration at `0x0040418D` selects the tutorial-flags receiver. `CGGameUI__EnterWorld` hit `0x00528188` is `PLAYER_LOGIN` UI event ID 253; remaining candidates are timer, attribute, database, font/CVar, error, or allocator metadata. See exhaustive dispositions below. |
| `0x00FE` | 24 | Sender opcode at `0x0053049C`; body write and send are `0x005304C7` and `0x005304D3`. `CGGameUI__Shutdown` hit `0x00529025` is `PLAYER_LOGOUT` event ID 254; `Script_SendChatMessage` hit `0x0050D67F` is `ERR_CHAT_WHILE_DEAD` (254) passed to `DisplayError`, not a packet. |
| `0x00FF` | 652 | Sender opcode at `0x005305D0`, send at `0x005305F6`. `CGGameUI__EnterWorld` uses 255 as `PLAYER_ENTERING_WORLD`. Send-correlated false positives include `ReadItem`'s bag-index sentinel (selector `CMSG_READ_ITEM`, `0x00AD`); invalid bag/slot sentinels in `SplitItem` (`CMSG_SPLIT_ITEM`), `AutoStoreItemInBag` (`CMSG_AUTO_STORE_BAG_ITEM`), and `SwapItems` (`CMSG_SWAP_INV_ITEM`/`CMSG_SWAP_ITEM`); vehicle/movement seat arguments; and `CGRaidInfo::UpdateRoster` writing byte `255` in `MSG_RAID_TARGET_UPDATE`. These are not opcode selectors. |
| `0x0100` | 1,123 | Sender opcode at `0x00530696`, send at `0x005306C4`. `CGGameUI__LeaveWorld` hit `0x00528ED7` is `PLAYER_LEAVING_WORLD` event ID 256. Send-correlated alternatives use 256-byte local string buffers, area/record flags, or `RegisterScript(256)` event IDs (`CGPartyInfo::AddMember`, `CGRaidInfo::UpdateRoster`); their datastore selectors differ. |
| `0x0128` | 88 | `CGActionBar__SlotChanged` selects opcode at `0x005AA3D4`, writes slot/u32 at `0x005AA3FF`/`0x005AA40F`, and sends at `0x005AA41B`. Same-value hit `UploadAccountData` at `0x006B91F5` is allocator line metadata passed to `SMemAlloc`, whose actual packet selector is `0x020B`. |
| `0x0129` | 9 | `PlayerInitializeMessageHandlers` registers `OnActionButtons` at `0x006E853B`; shutdown clears same handler. `CSimpleButton__SetClickAction` is a name-only collision. No outbound send candidate establishes another use. |
| `0x013D` | 7 | `CGGameUI__SendTarget`, `CGGameUI__ClearTarget`, and `CGGameUI__EnterWorld` select this opcode and send full GUIDs. `PetNameChangeHandler` hit `0x0072CFCD` is `LOCALPLAYER_PET_RENAMED` event ID 317; EnterWorld's second send at `0x0052848E` selects `0x03AF`, not `0x013D`. |
| `0x013E` | 9 | `CGEquipmentManager__DeleteEquipmentSet` selects opcode at `0x005AE2F4` and sends at `0x005AE31E`. `CGPlayer_C__SaveTabard` hit `0x006DB4EC` is error ID `ERR_GUILDEMBLEM_INVALID_TABARD_COLORS`; its message sends `MSG_SAVE_GUILD_EMBLEM`, not `0x013E`. |
| `0x015A` | 6 | `CGPlayer_C__HandleRepopRequest` selects opcode at `0x006D2978`, writes the normalized byte at `0x006D299B..0x006D29A5`, and sends at `0x006D29B1`. Other hits are unrelated UI, cooldown, database, signed-result, or allocator values. |
| `0x01E0` | 51 | `CGUnit_C__SetSheatheState` selects opcode at `0x0073704A`, writes u32, and sends at `0x00737087`. `CGItemSocketInfo__SetItem` hit `0x005C476B` is `SOCKET_INFO_CLOSE` event ID 480 passed to `FrameScript_SignalEvent`. |
| `0x01F4` | 40 | `AreaListSendZoneUpdate` selects opcode at `0x0078EE3D`, writes raw zone u32, and sends at `0x0078EE74`. `CGRaidInfo__SendReadyCheck` hit `0x0057331F` is `ERR_READY_CHECK_IN_PROGRESS` (500); its actual send uses `MSG_RAID_READY_CHECK` (`0x0322`). `WowConnectionNet__RunWorker` uses 500 as wait timeout. |
| `0x0209` | 12 | Dynamic registration at `0x006B9927` binds receiver `ServerAccountDataTimes` (`0x006B94C0`). The account/time-named `Script_ReadyForAccountDataTimes` candidate sends empty `CMSG_READY_FOR_ACCOUNT_DATA_TIMES` (`0x04FF`), not `0x0209`. |
| `0x020A` | 13 | `DownloadAccountData` selects `0x020A` at `0x006B92CA` and sends at `0x006B9303`. `UploadAccountData` sends distinct `0x020B`; ready-for-times sends `0x04FF`. Mail-path hits use `0x020A` as a mail-flag mask, while associated sends select mail opcodes. |
| `0x020B` | 10 | `UploadAccountData` selects and sends `0x020B` (`0x006B9100..0x006B92B8`); this is the only matching outbound account-update path. Other numeric hits are unrelated `0x20B` values. |
| `0x020C` | 31 | `AccountDataInitializeBasicSystem` registers `UpdateAccountData` at `0x006B9942`; handler `0x006B9730..0x006B98F6` is inbound. Most other hits are stack-frame sizes or offsets, not routing. |
| `0x02BF` | 4 | `Script_SetActionBarToggles` selects opcode at `0x005A82CF`, writes one u8 at `0x005A82F5`, and sends at `0x005A8301`; no competing message path. |
| `0x0463` | 2 | `AccountDataInitializeBasicSystem` registers receiver `0x006B8FC0` at `0x006B994E`; `0x006B9004` is its matching clear-handler operation. |
| `0x04AB` | 3 | Registration, dispatch, and lifecycle-clear references are consistent: constructor (`0x004651F8`), RealmConnection dispatch comparison (`0x00465038`), and ClientConnection destructor clear (`0x004653C7`). Handler `0x00464730` reads the u32 version. |
| `0x04FF` | 3 | `Script_ReadyForAccountDataTimes` selects opcode at `0x004DE3C8` and sends empty request at `0x004DE3DC`. `CGUnit_C__ClientMoveSkipTimeHandler` hit `0x0071CACB` is `TYPEMASK_UNIT` passed to `ClntObjMgrObjectPtr`, not a packet. |

This review resolves the conspicuous function-name and `Send`-call correlations,
including the build-12340 `CMSG_REPOP_REQUEST` conflict: native emits one
boolean-normalized u8, AzerothCore consumes one u8, and wow_messages' empty-body
declaration is rejected. It does not claim every ordinary arithmetic/immediate
hit is a message candidate or infer body semantics from raw value equality.

## Native tutorial-literal audit

The identity-pinned exhaustive `0x00FD` query returns eleven immediate hits.
Only `0x0040418D` is the opcode argument to `ClientServices__SetMessageHandler`
in `WowClientInit`, pairing opcode `0x00FD` with receiver `0x00530920`; its
neighboring `0x004066EA` hit is the corresponding `ClearMessageHandler` during
`DestroyEngineCallback`. Remaining hits are unrelated to message routing/body
construction:

| Address | Function / use | Disposition |
| --- | --- | --- |
| `0x00481422` | `IEvtTimerSet` | Timer/error helper argument in event-timer allocation path; no message reader/writer or `ClientServices::Send`. |
| `0x0049F4FE`, `0x0049F506` | `CSimpleFrame_GetAttribute` | Attribute value is compared/clamped to `0xFD`; frame/UI attribute handling, not opcode dispatch. |
| `0x00528188` | `CGGameUI__EnterWorld` | `0xFD` is passed to `FrameScript_SignalEvent` as UI event ID; not a datastore opcode. |
| `0x00633902` | `StaticDBLoadAll` | Immediate in DB record/table initialization call sequence; no network path. |
| `0x0076518D` | `ConsoleCommand_Font` | Font-name packing limit associated with local string buffer. |
| `0x0076673D` | `CVarIntListWrapper__AddNextValue` | Local CVar string-buffer position capacity check. |
| `0x0080042B` | `Spell_C_PetTameFailure` | `0xFD` is `ERR_TAME_FAILED` display-error code passed to UI error handling. |
| `0x008EFCEE` | Pinned wowdecomp `Engine/Source/SoundEngine/fmodex/src/fmod_dsp_flange.cpp::DSPFlange::releaseCallback` (`OFFSET 0x008EFCD0`) | Its `FMOD_Memory_Free` path passes `$0xFD` as allocator line metadata (253) to `MemPool::free` (`OFFSET 0x008CFF30`); the disassembly's nearest-symbol `AssertAndCrash` label is misleading. Not packet construction, routing, or `ClientServices::Send`. |

Native `SMSG_TUTORIAL_FLAGS` layout follows the actual reader: body is all
remaining tutorial bitmap bytes, with no count prefix and no word-alignment
requirement. wowdecomp `TSBitField::Load` at
`Engine/Source/Storm/H/stpl.h:1590` computes `bytes * 8`, allocates
`ceil(bits / 32)` words, and copies exactly `bytes`; native instructions at
`0x00530928..0x005309A9` show the remainder calculation, both bitfield sizes,
and both copies. Pinned AzerothCore `WorldSession::SendTutorialsData` and
wow_messages still corroborate the conventional 8 × u32 / 32-byte output. They
cannot narrow native accepted input lengths. The codec owns the typed bitmap
remainder rather than an opaque forward-only field.

## Wire decisions, tests, and limits

- Native tutorial receiver consumes arbitrary remainder bytes into dynamically
  sized bitfields. The pinned generated wow_messages reader's `body_size != 32`
  check is stricter than native. Standard AzerothCore/wow_messages output is
  eight u32 words, but no 32-byte native validity bound is established.
  Independent fixtures cover empty, one-byte, 32-byte conventional output, and
  33-byte unaligned data; every strict prefix is itself a valid complete
  remainder body.
- Action-bar records remain raw u32s because native reads/writes raw packed
  words and AzerothCore serializes `packedData`; the generated wow_messages
  field split disagrees. Native unknown-selector receiver returns without
  reading records; AzerothCore's generic sender branch is not promoted to
  unknown-selector protocol semantics.
- `CMSG_REPOP_REQUEST` is one u8 despite the empty wow_messages declaration.
  `SMSG_ACCOUNT_DATA_TIMES` uses the low-eight-bit mask count despite the
  generated all-32-bit loop. `CMSG_ZONEUPDATE` remains raw u32 despite enum
  conversion in generated Wrath code. These corrections have independent
  fixtures and named source notes.
- `tests/fixtures/spec_056/README.md` indexes 54 independent expected bodies,
  including variable tutorial remainders, all eight singleton timestamp-mask
  bits, zero/max/fixed-boundary, conditional account-data, selector, and
  malformed compression cases. Behavior-0 and
  behavior-1 action-button arrays each have independent literals and exact
  decode/encode checks. `tests/spec_056.rs` has 15 public integration tests,
  including a bounded arbitrary-input proptest
  case covering all 19 decoders; the tutorial property re-encodes every arbitrary
  body and verifies exact byte preservation.
  Compressed-body limits are explicit caller policy and zlib size must match
  declared native size. No fuzz target infrastructure or fuzz run is claimed.
- Native static code and `wowdecomp` do not establish network captures, packet
  boundaries, strict native EOF policy, or hosted CI. Complete-body codecs
  reject trailing bytes as API policy. These remain explicit evidence gaps,
  not blockers to the evidenced body contracts.

## Local verification

Current local verification: `cargo test --test spec_056` passes (15 tests),
`make check` passes, and the top-level plus SPEC-056 checksum lists verify
retained native report artifacts. `make check` covers nightly format,
all-target/all-feature Clippy with warnings denied, all-feature tests/doctests,
and warning-denied rustdoc. The public tests check all 13 client opcode
constants as `u32` and six server constants as `u16`, matching frame widths.
No native re-disassembly, cache regeneration, hosted-CI run, or fuzz assurance
is claimed.
