# SPEC-031 native send-candidate audit for `0x0010`

Pinned native client: WoW 3.3.5a build 12340, PE SHA-256
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.
The ignored exhaustive query
`.upstream/native-12340/spec-031/opcode-queries/0010-CMSG_LEARN_SPELL-all-literals.txt`
reports 10,762 instruction-literal hits, no direct handler-registration
matches, and 160 `ClientServices::Send` callsites in 150 distinct containing
functions. Function-level correlation is only a candidate generator. This audit
follows every candidate to its `ClientServices::Send` path and records first
`CDataStore::PutU32` value (or resolves its argument through callers). Values
shown are not `0x0010`; unrelated `0x10` immediates in those functions are not
message opcodes.

For ordinary packet builders, the first `PutU32` writes the opcode before body
fields. Dynamic channel-command writers receive their opcode in the first stack
argument; every direct caller was checked and is listed. Warden cached-module
query uses object field `+0x3c`; the constructor initializes it to zero and
module loading sets it to one. The Warden word therefore cannot be `0x0010`.
The audit establishes that these candidate sends do not implement
`CMSG_LEARN_SPELL`; it does not establish a universal client-emission policy or
capture behavior.

| `ClientServices::Send` callsite(s) | Containing function and range start | First `PutU32` value or caller-resolved values |
| --- | --- | --- |
| `0x004D8DEF` | `CGlueMgr__RenameCharacter` (`0x004D8D20`) | `0x02C7` |
| `0x004D9B6F` | `CGlueMgr__DeclineCharacter` (`0x004D9A40`) | `0x0419` |
| `0x004FE3F2` | `ChannelPlayerCommand` (`0x004FE330`) | Caller values: `0x009D`, `0x009F`–`0x00A4`, `0x03CC`–`0x03CF` |
| `0x004FE4FB` | `ChannelCommand` (`0x004FE460`) | Caller values: `0x009A`, `0x009E`, `0x00A7`, `0x03D6`–`0x03D7`, `0x03EF`, `0x0410` |
| `0x004FE5F1` | `ChannelDisplayCommand` (`0x004FE530`) | Caller values: `0x03D6`, `0x03D7` |
| `0x004FE7BC` | `Script_SetChannelPassword` (`0x004FE720`) | `0x009C` |
| `0x0050071F` | `Script_SendAddonMessage` (`0x00500560`) | `0x0095` |
| `0x00507CC1` | `InternalJoinChannel` (`0x00507A80`) | `0x0097` |
| `0x0050A718` | `CGChat__AddChatMessage` (`0x00509DD0`) | `0x0331` |
| `0x0050D870` | `Script_SendChatMessage` (`0x0050D170`) | `0x0095` |
| `0x0050DD8D` | `Script_SetSavedInstanceExtend` (`0x0050DC10`) | `0x0292` |
| `0x00519845` | `CGGameUI__DestroyTotem` (`0x005197D0`) | `0x0414` |
| `0x0051AE30` | `Script_UseSoulstone` (`0x0051ADD0`) | `0x02B3` |
| `0x0051B0F1` | `Script_ConfirmSummon` (`0x0051B050`) | `0x02AC` |
| `0x0051B873` | `Script_RetrieveCorpse` (`0x0051B800`) | `0x01D2` |
| `0x0051D67B`, `0x0051D6B6` | `Script_SetAllowLowLevelRaid` (`0x0051D600`) | `0x0051D67B` → `0x0508`; `0x0051D6B6` → `0x0509` |
| `0x0051D8C3` | `CGGameUI__StopCinematicInternal` (`0x0051D7C0`) | `0x00FC` |
| `0x00522420` | `Script_DeleteCursorItem` (`0x00522320`) | `0x0111` |
| `0x00522F32` | `Script_SetCurrentTitle` (`0x00522E30`) | `0x0374` |
| `0x005231E1` | `Script_GrantLevel` (`0x00523160`) | `0x040D` |
| `0x00523754` | `CGGameUI__CloseLoot` (`0x00523640`) | `0x015F` |
| `0x00524311` | `CGGameUI__ClearTarget` (`0x005241B0`) | `0x013D` |
| `0x00524AE1` | `CGGameUI__UpdateCorpseLocation` (`0x00524A30`) | `0x0216` |
| `0x00528306`, `0x0052848E` | `CGGameUI__EnterWorld` (`0x00528010`) | `0x00528306` → `0x013D`; `0x0052848E` → `0x03AF` |
| `0x0052D5C2` | `CGPartyInfo__AddMember` (`0x0052D410`) | `0x027F` |
| `0x0053E260` | `Script_CastSpellByID` (`0x0053E060`) | `0x0175` |
| `0x005404E6` | `Script_CastSpellByName` (`0x00540310`) | `0x0175` |
| `0x0054D55E` | `CGBattlefieldInfo__BattlefieldMgrEntryInviteResponse` (`0x0054D4F0`) | `0x04DF` |
| `0x0054D5F2` | `CGBattlefieldInfo__BattlefieldMgrQueueRequest` (`0x0054D590`) | `0x04E3` |
| `0x0054D69E` | `CGBattlefieldInfo__BattlefieldMgrQueueInviteResponse` (`0x0054D630`) | `0x04E2` |
| `0x0054D732` | `CGBattlefieldInfo__BattlefieldMgrExitRequest` (`0x0054D6D0`) | `0x04E7` |
| `0x0054DC27` | `Script_AcceptBattlefieldPort` (`0x0054DA10`) | `0x02D5` |
| `0x0054E6A0` | `CGBattlefieldInfo__RequestBattlegroundInstanceInfo` (`0x0054E5B0`) | `0x023C` |
| `0x00556D4D` | `Script_LFGTeleport` (`0x00556BC0`) | `0x0370` |
| `0x00569328` | `Script_CommentatorUpdatePlayerInfo` (`0x005692A0`) | `0x03B9` |
| `0x005693C7` | `Script_CommentatorUpdateMapInfo` (`0x00569340`) | `0x03B7` |
| `0x00569796` | `Script_CommentatorEnterInstance` (`0x005696E0`) | `0x03BC` |
| `0x00569806` | `Script_CommentatorExitInstance` (`0x005697B0`) | `0x03BD` |
| `0x0056A60B` | `Script_CommentatorStartInstance` (`0x0056A410`) | `0x03BE` |
| `0x0056A82D` | `Script_CommentatorAddPlayer` (`0x0056A640`) | `0x03BE` |
| `0x0056A9EB` | `Script_CommentatorRemovePlayer` (`0x0056A860`) | `0x03BE` |
| `0x0056AD71` | `Script_CommentatorSetSkirmishMatchmakingMode` (`0x0056AC90`) | `0x051B` |
| `0x0056AE2C` | `Script_CommentatorRequestSkirmishQueueData` (`0x0056ADA0`) | `0x051B` |
| `0x0056AEDC` | `Script_CommentatorRequestSkirmishMode` (`0x0056AE50`) | `0x051B` |
| `0x0056B1C3` | `Script_CommentatorStartSkirmishMatch` (`0x0056B0B0`) | `0x051B` |
| `0x0056F86D` | `CGMailInfo__RemoveMoney` (`0x0056F770`) | `0x0249` |
| `0x0056FA15` | `CGMailInfo__RemoveItem` (`0x0056F8D0`) | `0x0249` |
| `0x0056FC0F`, `0x0056FC53` | `CGMailInfo__Complain` (`0x0056FAF0`) | `0x03C7` on both paths |
| `0x0057036E` | `CGMailInfo__ProcessAutoLootAttachments` (`0x00570270`) | `0x0246` |
| `0x00570B85` | `Script_SendMail` (`0x00570910`) | `0x0238` |
| `0x00572079` | `CGMailInfo__OnMailListResult` (`0x00571C50`) | `0x0249` |
| `0x00573118` | `CGRaidInfo__EnableMember` (`0x00573070`) | `0x027F` |
| `0x00573C61` | `Script_SetRaidSubgroup` (`0x00573B50`) | `0x027E` |
| `0x00573DDB` | `Script_SwapRaidSubgroup` (`0x00573C90`) | `0x0280` |
| `0x00573EB0` | `Script_PromoteToLeader` (`0x00573E10`) | `0x0078` |
| `0x00573F9D` | `Script_PromoteToAssistant` (`0x00573EF0`) | `0x028F` |
| `0x0057407C` | `Script_DemoteAssistant` (`0x00573FD0`) | `0x028F` |
| `0x00574A90` | `Script_ConvertToRaid` (`0x00574A00`) | `0x028E` |
| `0x00574CC5` | `Script_SetRaidTarget` (`0x00574AB0`) | `0x0321` |
| `0x005755BC`, `0x0057565E` | `CGRaidInfo__UpdateRoster` (`0x00574F10`) | `0x027F` on both paths |
| `0x0057BC74` | `Script_PurchaseSlot` (`0x0057BBC0`) | `0x01B9` |
| `0x0057EF89` | `CGMinimapFrame_PingLocation` (`0x0057ED70`) | `0x01D5` |
| `0x005856A8` | `Script_BuybackItem` (`0x005855C0`) | `0x0290` |
| `0x00585F08` | `Script_RepairAllItems` (`0x00585C90`) | `0x02A8` |
| `0x0058CB1F` | `CGQuestInfo__QuestGiverFinished` (`0x0058CA70`) | `0x0276` |
| `0x0059BBD4` | `CGAuctionHouse__SellNextItem` (`0x0059BA80`) | `0x0256` |
| `0x0059FC66` | `Script_StartAuction` (`0x0059F990`) | `0x0256` |
| `0x005A01D5` | `CGAuctionHouse__OnAuctionCommandResult` (`0x0059FFB0`) | `0x0102` |
| `0x005A18C9` | `CGStableInfo__OnStableCommandResult` (`0x005A17F0`) | `0x026F` |
| `0x005A1A62` | `Script_StablePet` (`0x005A19C0`) | `0x0270` |
| `0x005A1BAB` | `Script_UnstablePet` (`0x005A1AC0`) | `0x0271` |
| `0x005A1C7C` | `Script_BuyStableSlot` (`0x005A1BD0`) | `0x0272` |
| `0x005A36B0` | `CGArenaTeamInfo__QueryRoster` (`0x005A3600`) | `0x034D` |
| `0x005A53CA` | `CGGuildBankInfo__SwapItems` (`0x005A50C0`) | `0x03E9` |
| `0x005A567F` | `CGGuildBankInfo__SwapBankItems` (`0x005A5410`) | `0x03E9` |
| `0x005A57D2` | `CGGuildBankInfo__EnterWorld` (`0x005A56F0`) | `0x03FE` |
| `0x005A5AC6` | `CGGuildBankInfo__SetTabInfo` (`0x005A5A00`) | `0x03EB` |
| `0x005A65B9` | `Script_AutoStoreGuildBankItem` (`0x005A63F0`) | `0x03E9` |
| `0x005ACB15` | `CGGMTicketInfo__CreateTicket` (`0x005AC8F0`) | `0x0205` |
| `0x005ACFE4` | `CGGMReportLag__Submit` (`0x005ACF30`) | `0x0502` |
| `0x005ADDD0` | `CGEquipmentManager__UseEquipmentSet` (`0x005ADA20`) | `0x04D5` |
| `0x005ADFE1` | `CGEquipmentManager__SaveSet` (`0x005ADE50`) | `0x04BD` |
| `0x005B7721` | `Script_RemoveGlyphFromSocket` (`0x005B7660`) | `0x048A` |
| `0x005B93A6` | `CGCalendar__GetEvent` (`0x005B9310`) | `0x042A` |
| `0x005B990D` | `CGCalendar__ContextMenuInviteRSVP` (`0x005B9860`) | `0x0432` |
| `0x005BAC88` | `Script_CalendarContextInviteAvailable` (`0x005BAB50`) | `0x0432` |
| `0x005BAE38` | `Script_CalendarContextInviteDecline` (`0x005BAD00`) | `0x0432` |
| `0x005BC217` | `CGCalendar__GuildFilter` (`0x005BC160`) | `0x042B` |
| `0x005BC2EB` | `CGCalendar__GetArenaTeam` (`0x005BC240`) | `0x042C` |
| `0x005BC58F` | `CGCalendar__ContextMenuInviteRemove` (`0x005BC4D0`) | `0x0433` |
| `0x005BC686` | `CGCalendar__ContextMenuEventSignUp` (`0x005BC5E0`) | `0x04BA` |
| `0x005BC776` | `CGCalendar__ContextMenuEventRemove` (`0x005BC6D0`) | `0x042F` |
| `0x005BCBAF` | `CGCalendar__Complain` (`0x005BCA50`) | `0x0433` |
| `0x005C6C23` | `Script_LearnPreviewTalents` (`0x005C6A10`) | `0x04C2` |
| `0x005C82D7` | `Script_LearnTalent` (`0x005C80E0`) | `0x047A` |
| `0x005CB2EE` | `Script_GuildControlSaveRank` (`0x005CB170`) | `0x0231` |
| `0x005CB3CB` | `Script_GuildControlAddRank` (`0x005CB330`) | `0x0232` |
| `0x005CB96D` | `CGGuildInfo__EnterWorld` (`0x005CB900`) | `0x03FD` |
| `0x005CC4D1` | `Script_QueryGuildEventLog` (`0x005CC470`) | `0x03FF` |
| `0x005CE849` | `Script_BuySkillTier` (`0x005CE6F0`) | `0x021F` |
| `0x005CF414` | `Script_OfferPetition` (`0x005CF220`) | `0x01C3` |
| `0x005CF4F6` | `Script_RenamePetition` (`0x005CF450`) | `0x02C1` |
| `0x005D0B58` | `CGReputationInfo__SetAtWar` (`0x005D0A10`) | `0x0125` |
| `0x005D0C3A` | `CGReputationInfo__SetWatchedFaction` (`0x005D0BA0`) | `0x0318` |
| `0x005D45C5` | `CGPetInfo__SendPetAction` (`0x005D4210`) | `0x0175` |
| `0x005D48BE` | `CGPetInfo__PetDismiss` (`0x005D46F0`) | `0x0175` |
| `0x005D6ED6` | `CGPetInfo__EnterWorld` (`0x005D6E60`) | `0x0279` |
| `0x005D81C8` | `Script_PickupContainerItem` (`0x005D7FF0`) | `0x02A8` |
| `0x005D8801` | `Script_UseContainerItem` (`0x005D8650`) | `0x02A8` |
| `0x005D92B3` | `Script_ContainerRefundItemPurchase` (`0x005D91B0`) | `0x04B4` |
| `0x005E6D23`, `0x005E6D9F` | `CGQuestLog__Update` (`0x005E6940`) | `0x01E3` on both paths |
| `0x005E871F`, `0x005E890D` | `CGCharacterInfo__PickupItem` (`0x005E85D0`) | `0x0268` on both paths |
| `0x005E8B93` | `CGCharacterInfo__UseItem` (`0x005E8A60`) | `0x02A8` |
| `0x005F1DDB` | `CGCalendarEvent__AddEvent` (`0x005F1B90`) | `0x042D` |
| `0x005F237A` | `CGCalendarEvent__RemoveInvite` (`0x005F2220`) | `0x0433` |
| `0x005F24F2` | `CGCalendarEvent__InviteRSVP` (`0x005F23F0`) | `0x0432` |
| `0x005F25F4` | `CGCalendarEvent__SignUp` (`0x005F2530`) | `0x04BA` |
| `0x00669261` | `DBCache__WardenCachedModule__SendSingleQuery` (`0x006691D0`) | `object+0x3C`, initialized to `0` in constructor and set to `1` on load |
| `0x006B5EBE`, `0x006B5F39` | `FriendList__AddOrDelIgnore` (`0x006B5DE0`) | `0x006B5EBE` → `0x006C`; `0x006B5F39` → `0x006D` |
| `0x006B6069` | `FriendList__AddIgnore` (`0x006B5F70`) | `0x006C` |
| `0x006B60F4` | `FriendList__DelIgnore` (`0x006B60B0`) | `0x006D` |
| `0x006B6211`, `0x006B628F` | `FriendList__AddOrDelVoiceIgnore` (`0x006B6130`) | `0x006B6211` → `0x03DB`; `0x006B628F` → `0x03DC` |
| `0x006B63BC` | `FriendList__AddVoiceIgnore` (`0x006B62C0`) | `0x03DB` |
| `0x006D2D0A` | `CGPlayer_C__PutLootInSlot` (`0x006D2CA0`) | `0x0109` |
| `0x006D472C` | `CGPlayer_C__SetLootMethod` (`0x006D46D0`) | `0x007A` |
| `0x006D63FF` | `CGPlayer_C__StartTaxi` (`0x006D63A0`) | `0x01AD` |
| `0x006D64A2` | `CGPlayer_C__StartTaxiExpress` (`0x006D6430`) | `0x0312` |
| `0x006D8736` | `OnSummonRequest` (`0x006D8680`) | `0x02AC` |
| `0x006D97A2`, `0x006D9820` | `OnGuildEvent` (`0x006D92D0`) | `0x03FE` on both paths |
| `0x006DBFD3` | `AreaTriggerCheck` (`0x006DBE30`) | `0x00B4` |
| `0x006DC604` | `CGPlayer_C__UpdateInteractStatusAll` (`0x006DC5A0`) | `0x0417` |
| `0x006DCEE8` | `CGPlayer_C__OpenWrappedItem` (`0x006DCE70`) | `0x00AC` |
| `0x006FBDAB` | `LootRoll` (`0x006FBC70`) | `0x02A0` |
| `0x006FD81C` | `CGUnit_C__SendFinalMissileTrajectoryUpdate` (`0x006FD6B0`) | `0x0462` |
| `0x0070416D` | `Trade_C_AddItem` (`0x007040B0`) | `0x011D` |
| `0x007042D8` | `CGTradeInfo__AddMoney` (`0x00704220`) | `0x011F` |
| `0x00704463` | `CGTradeInfo__SetMoney` (`0x007043C0`) | `0x011F` |
| `0x0070827B` | `CGItem_C__OnRightClick` (`0x00708200`) | `0x0107` |
| `0x0070F6FD` | `CGGameObject_C__Use` (`0x0070F680`) | `0x0481` |
| `0x00711985` | `CGGameObject_C_TypeBase__Use` (`0x007116C0`) | `0x00B1` |
| `0x00729157` | `CGUnit_C__SetActiveMover` (`0x00729010`) | `0x026A` |
| `0x007353EC`, `0x007354A7` | `CGUnit_C__Disable` (`0x00734FD0`) | `0x027F` on both paths |
| `0x0074C883` | `CGUnit_C__VehiclePassengerRequestExit` (`0x0074C7F0`) | `0x0476` |
| `0x0074C96F` | `CGUnit_C__VehiclePassengerRequestPrevSeat` (`0x0074C8B0`) | `0x0477` |
| `0x0074CA5C` | `CGUnit_C__VehiclePassengerRequestNextSeat` (`0x0074C9A0`) | `0x0478` |
| `0x007DF243` | `ComSatClient_SetCurrentSessionI` (`0x007DF150`) | `0x03D3` |
| `0x007DFE5B` | `ComSatClient_Init` (`0x007DFAF0`) | `0x03AF` |
| `0x00807599` | `Spell_C_CancelAutoRepeat` (`0x00807560`) | `0x026D` |
| `0x008082CC` | `Spell_C_SpellFailed` (`0x00808200`) | `0x012F` |
| `0x0080B4EE` | `SendCast` (`0x0080AC90`) | `0x00AB` |

The three caller-parameter channel families resolve only to the caller values
listed above. No other dynamic opcode candidates remain: remaining callsites
use direct constants except the Warden object field, whose constructor/load
dataflow restricts it to `0`/`1`. The 160 callsites and all 150 function ranges
therefore resolve to outgoing values other than `0x0010`.
AzerothCore revision `015976f5298ad374c4e6f8a8d22665946cb4ec32` marks
`CMSG_LEARN_SPELL` `STATUS_NEVER/Handle_NULL` (`Opcodes.cpp:147`); pinned
wow_messages revision `c649e09477528a36472f8c05baff60c0fc7db4d6` has no
matching declaration. No native endpoint or body contract was found. Final
disposition: reviewed catalog-only/nonblocking, not an empty-body codec.
