# Native trace completion ledger: partial codec review

Audit baseline: commit `98c65a1` (`Remove runtime evidence status and document native codec gate`). This ledger is a historical snapshot; its runtime paths and unresolved states are superseded for SPEC-040 rows by the current [SPEC-040 evidence checkpoint](spec-040-review.md). Native addresses refer to the pinned [build-12340 disassembly](../../.upstream/native-12340/client-12340.text.disassembly.txt); image SHA-256 `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.

## Trace rule

A codec's native direction and body layout require a complete trace through the
relevant sender/receiver path. Partial searches, handler-map entries, isolated
read instructions, and no-read excerpts remain **untraced** until control flow
and the full body contract are followed. Untraced is a work state, not evidence
that a sender, receiver, or body does not exist. This ledger makes no native absence conclusions. Runtime changes require an
approved numbered spec and canonical-owner scheduling; approved `0x0191` and
`0x02C6` corrections are recorded below.

## Build-12340 world-opcode census status

No exact native world-opcode catalog count or complete bidirectional census is
established here. The 597 cached `ClientServices__SetMessageHandler` callsites
are a direct receiver-registration inventory only; they do not enumerate client
senders, all dispatch mechanisms, opcode aliases, or server catalog membership.
Immediate-literal indexes and the pinned wowdecomp enum are research aids, not a
native census. Counts such as 1,310 catalog slots, 571 public rows, or 562
implemented coverage rows remain unverified and must not be reported as native
counts. Census work is separate from the SPEC-071 per-row audit.

## SPEC-071 deferrals at audit checkpoint and adjacent trace gaps

The separate `0x01B3 SMSG_TRAINER_BUY_SUCCEEDED` row below is SPEC-035 work,
not part of SPEC-071's amended 64 codec-work rows.

At this ledger's checkpoint, four quest rows were deferred from SPEC-071 by
explicit user-approved scope amendment; those deferrals were not absence findings.
Canonical SPEC-040 has since resolved them as reviewed catalog-only/nonblocking
for build 12340; see the [final SPEC-040 dossier](spec-040-review.md). The table
preserves checkpoint-era runtime paths, including provisional codecs later
removed. The `0x01B3` row remains a separate SPEC-035 trace gap.

| Opcode | Direction / message | Runtime codec | Trace state |
| --- | --- | --- | --- |
| `0x0187` | C→S `CMSG_QUESTGIVER_QUEST_AUTOLAUNCH` | `src/world/messages/quest/autolaunch.rs` | Deferred from SPEC-071; sender/body trace untraced; no absence claim. |
| `0x0190` | C→S `CMSG_QUESTGIVER_CANCEL` | `src/world/messages/quest/cancel.rs` | Deferred from SPEC-071; sender/body trace untraced; no absence claim. |
| `0x0193` | C→S `CMSG_QUESTLOG_SWAP_QUEST` | `src/world/messages/quest/swap.rs` | Deferred from SPEC-071; sender/body trace untraced; no absence claim. |
| `0x019A` | S→C `SMSG_QUESTUPDATE_ADD_ITEM` | `src/world/messages/quest/update_add_item.rs` | Deferred from SPEC-071; receiver/body trace untraced; no absence claim. |
| `0x01B3` | S→C `SMSG_TRAINER_BUY_SUCCEEDED` | `src/world/messages/vendor/trainer_purchase.rs` | Receiver/body trace untraced. See [SPEC-035 dossier](../../tests/fixtures/spec_035/README.md). |

## SPEC-071 quest source-consensus exception and native routing discrepancies

The four deferred quest rows above remain canonical-owner follow-ups and are
not absence findings. Registered `0x018B`, reused `0x018D`, `0x018F`, and
`0x0192` routes return 0 without datastore reads; this is not evidence of empty
bodies. wowdecomp and matching AzerothCore 3.3.5 writers agree on the existing
body layouts. User approved a bounded SPEC-071 exception accepting those source
layouts while retaining native opcode/body routing as discrepant. Native-driven
corrections for reused SPEC-040 `0x0191` and SPEC-049 `0x02C6` remain in force.

| Opcode | Native route/body evidence | Status at this ledger checkpoint |
| --- | --- | --- |
| `0x018B` `SMSG_QUESTGIVER_REQUEST_ITEMS` | Registered callback returns 0 without reads; body reader `0x006D08F0` is selected by unregistered table slot `0x018A`; wowdecomp switch and ACore writer associate its layout with `0x018B`. | Existing body accepted by bounded source-consensus exception; native association remains discrepant. |
| `0x018D` `SMSG_QUESTGIVER_OFFER_REWARD` (existing owner row) | Registered callback returns 0 without reads; offer-reward reader `0x006D0AB0` is selected by unregistered table slot `0x018C`; wowdecomp switch and ACore writer associate its layout with `0x018D`. | Existing body accepted by bounded source-consensus exception; native association remains discrepant. |
| `0x018F` `SMSG_QUESTGIVER_QUEST_INVALID` | Registered callback returns 0 without reads; wowdecomp's one-u32 leaf is selected by unregistered slot `0x018E`; ACore writer agrees. | One-u32 body accepted by bounded source-consensus exception; native association remains discrepant. |
| `0x0191` `SMSG_QUESTGIVER_QUEST_COMPLETE` (existing reuse) | Registered route selects `0x006CDA70`, which reads quest ID and raw failure-reason u32; wowdecomp body at that address agrees but reconstructed switch assigns it to `0x0192`. | Codec corrected to native 8-byte body; ACore/wowm six-u32 reward shape remains discrepant. |
| `0x0192` `SMSG_QUESTGIVER_QUEST_FAILED` | Registered callback returns 0 without reads; wowdecomp's two-u32 leaf is selected by native table for `0x0191`; ACore writer agrees with the `0x0192` source layout. | Two-u32 body accepted by bounded source-consensus exception; native association remains discrepant. |
| `0x02C6` `SMSG_PET_ACTION_FEEDBACK` | Receiver reads u8, then u32 iff feedback is 2 or 3, through handled return; wowdecomp at same address agrees. | Codec corrected to raw feedback byte plus selector-matched optional u32. |

At this ledger checkpoint, `0x019A` remained a SPEC-040 follow-up outside
amended SPEC-071 scope; its reviewed handler census and literal hits did not
prove absence, and its runtime API was provisional. Canonical SPEC-040 later
removed that codec and fixture: native body remains unestablished, and the
AzerothCore empty writer conflicts with wowm's two-u32 body. See the [final
SPEC-040 dossier](spec-040-review.md).

SPEC-071 is implemented under its bounded user-approved scope and source-
consensus exception. This ledger remains a partial native-trace record; exact
opcode census and exhaustive row audit are outside SPEC-071, not proven complete.
General source priority remains native disassembly, pinned wowdecomp, AzerothCore,
then wow_messages, except the four explicitly approved quest layouts above.
Source silence never establishes native absence.

The `0x0325 SMSG_PET_DISMISS_SOUND` registration, u32/three-f32 reads, and
handler path through return are traced in [pet review](spec-071-pet-review.md).

## SPEC-071 native route/body trace findings

These findings record observed native routing and fields consumed. A handler
return without reads does not establish empty-body validity. Traces do not
establish packet captures, transport EOF policy, or trailing-byte rejection.
The `0x0191` and `0x02C6` runtime codecs now follow reviewed native routes;
other provisional codecs remain unchanged until their evidence and owner gates
close.

| Opcode | Native trace result | Evidence |
| --- | --- | --- |
| `0x0096` `SMSG_MESSAGECHAT` | Registered receiver branches followed through return; common prefix, conditional GUID/name routes, counted text, tag, and raw-type `0x30`/`0x31` trailing u32 read traced. | [emote review](spec-071-emote-review.md); `0x0050BE70..0x0050C3BE` |
| `0x01B6` `SMSG_PLAYERBINDERROR` | Registered `OnPlayerEvent` dispatch-table route followed through return; local event path consumes no datastore fields. | `0x006E2E90..0x006E418F`, tables `0x006E4190..0x006E42EF`; [source map](spec-071-source-binding-map.md) |
| `0x02AF` `SMSG_PET_BROKEN` | Registered handler followed through handled return; local event path consumes no datastore fields. | `0x005D3120..0x005D3133`; [pet review](spec-071-pet-review.md) |
| `0x0475` `SMSG_PET_RENAMEABLE` | Registered handler followed through handled return; local event path consumes no datastore fields. | `0x005D3140..0x005D3155`; [pet review](spec-071-pet-review.md) |
| `0x018F` `SMSG_QUESTGIVER_QUEST_INVALID` | Registered callback selects default return without datastore reads; native body not established. | [quest review](spec-071-quest-review.md) |
| `0x0191` `SMSG_QUESTGIVER_QUEST_COMPLETE` (SPEC-040 reuse) | Dispatcher and leaf followed through return; two u32 reads and no further datastore reads. | [quest review](spec-071-quest-review.md) |
| `0x0192` `SMSG_QUESTGIVER_QUEST_FAILED` | Registered callback selects default return without datastore reads; native body not established. | [quest review](spec-071-quest-review.md) |
| `0x0195` `SMSG_QUESTLOG_FULL` | Dispatcher selects local event `0xA6` and returns handled without datastore reads; valid empty body under active-handler rule, EOF untraced. | [quest review](spec-071-quest-review.md) |
| `0x018B` `SMSG_QUESTGIVER_REQUEST_ITEMS` | Registered callback selects default return without reads; request-items reader `0x006D08F0` is selected by unregistered table slot `0x018A`. Native opcode/body association unresolved. | [quest review](spec-071-quest-review.md); `0x006D7F10..0x006D7FED`, `0x006D08F0..0x006D0AA2` |
| `0x0196` `SMSG_QUESTUPDATE_FAILED` | Registered `OnQuestUpdate`; one common u32 read, opcode branch through handled return without further reads. | [quest review](spec-071-quest-review.md); `0x006D8030..0x006D8353` |
| `0x0197` `SMSG_QUESTUPDATE_FAILEDTIMER` | Registered `OnQuestUpdate`; one common u32 read, timer branch through handled return without further reads. | [quest review](spec-071-quest-review.md); `0x006D8030..0x006D8353` |
| `0x0198` `SMSG_QUESTUPDATE_COMPLETE` (existing owner row) | Registered `OnQuestUpdate`; one common u32 read, completion branch through handled return without further reads. | [quest review](spec-071-quest-review.md); `0x006D8030..0x006D8353` |
| `0x0199` `SMSG_QUESTUPDATE_ADD_KILL` (existing owner row) | Registered `OnQuestUpdate`; common quest u32 plus three u32 words and u64 GUID, branch paths through handled returns. | [quest review](spec-071-quest-review.md); `0x006D8030..0x006D8353` |
| `0x0418` `SMSG_QUESTGIVER_STATUS_MULTIPLE` | Explicit dispatcher branch and counted u64/u8 record loop followed through handled return. | [quest review](spec-071-quest-review.md) |
| `0x0179` `SMSG_PET_SPELLS` | Registered receiver's zero-GUID removal and active counted-array paths both reach handled return; all conditional fields read before return, no later datastore reads. | [pet review](spec-071-pet-review.md); `0x005D6B90..0x005D6D8F`, registration `0x005D6DCE` |
| `0x04AA` `SMSG_PET_GUIDS` | Registered receiver reads u32 count, consumes exactly count full u64 GUIDs, and returns handled on both zero/nonzero count paths; no later datastore reads. | [pet review](spec-071-pet-review.md); `0x005D6550..0x005D65BD` |
| `0x02C6` `SMSG_PET_ACTION_FEEDBACK` | Registered receiver reads u8, conditionally reads u32 spell ID for values 2/3, and returns handled on every branch. Corrected codec matches native; ACore's located sender covers value 1 only and wowm omits the tail. | [pet review](spec-071-pet-review.md); `0x005D4DA0..0x005D4EAB`; [ORACLE-049](../../specs/KNOWN-ORACLE-BUGS.md#oracle-049-pet-action-feedback-tail-native-conditional-spell-id) |
| `0x017A` `SMSG_PET_MODE` | Registered receiver reads u64 GUID and u32 state word; matching/nonmatching paths return handled with no later datastore reads. | [pet review](spec-071-pet-review.md); `0x005D3630..0x005D3699`, registration `0x005D6DFE` |
| `0x0053` `SMSG_PET_NAME_QUERY_RESPONSE` | Registered `ReceivePetName` reader consumes u32/CString/u32/u8, then five CStrings for nonzero selector; all cache-handling branches return handled with no later reads. | [pet review](spec-071-pet-review.md); reader `0x006352C0..0x00635389`, registration `0x00635BD7` |
| `0x0178` `SMSG_PET_NAME_INVALID` | Shared `OnPlayerEvent` dispatch reaches u32/CString/selector reader; zero and nonzero conditional-name paths both return handled with no later reads. | [pet review](spec-071-pet-review.md); `0x006E2E90..0x006E418F`, table `0x006E4190..0x006E42EF` |
| `0x0499/0x049A` `SMSG_PET_LEARNED_SPELL` / `SMSG_PET_UNLEARNED_SPELL` | Shared registered handler consumes one u32 on each opcode branch, completes local handling, and returns handled with no later reads. | [pet review](spec-071-pet-review.md); `0x005D4C30..0x005D4D9A`, registrations `0x005D6DDE/0x005D6DEE` |
| `0x0324` `SMSG_PET_ACTION_SOUND` | Registered `OnUnitPetActionSound` reads u64 plus u32; local branches return handled at both exits with no further datastore reads. | [pet review](spec-071-pet-review.md); `0x00716B90..0x00716BFE` |
| `0x0325` `SMSG_PET_DISMISS_SOUND` | Registration and full reader path followed through handled return; u32 plus three f32 words (16 bytes). | [pet review](spec-071-pet-review.md) |
| `0x0129` `SMSG_ACTION_BUTTONS` | Registered receiver reads selector; behavior 2 returns without array reads, 0/1 consume 144 u32 words then return, other selectors return without array reads. | [client-settings review](spec-071-client-settings-review.md); `0x006D8750..0x006D886E` |

## Other empty-codec rows awaiting complete trace

These 21 rows appeared in an earlier empty-body audit. Each remains untraced
for a complete body contract; isolated no-read observations are not used as
exact zero-byte conclusions.

| Opcode | Message | Runtime codec | Trace state |
| --- | --- | --- | --- |
| `0x01C8` | `SMSG_FISH_NOT_HOOKED` | `src/world/messages/spell_state/fish_not_hooked/mod.rs` | Complete receiver/body trace untraced. |
| `0x01C9` | `SMSG_FISH_ESCAPED` | `src/world/messages/spell_state/fish_escaped/mod.rs` | Complete receiver/body trace untraced. |
| `0x01E7` | `SMSG_INVALID_PROMOTION_CODE` | `src/world/messages/character/invalid_promotion_code.rs` | Complete receiver/body trace untraced. |
| `0x020D` | `SMSG_CLEAR_FAR_SIGHT_IMMEDIATE` | `src/world/messages/spell_state/clear_far_sight_immediate/mod.rs` | Complete receiver/body trace untraced. |
| `0x02B4` | `SMSG_FEIGN_DEATH_RESISTED` | `src/world/messages/spell_state/feign_death_resisted/mod.rs` | Complete receiver/body trace untraced. |
| `0x017E` | `SMSG_GOSSIP_COMPLETE` | `src/world/messages/gossip/close_notification.rs` | Complete receiver/body trace untraced. |
| `0x0427` | `SMSG_ENABLE_BARBER_SHOP` | `src/world/messages/character/barber_shop_enable.rs` | Complete receiver/body trace untraced. |
| `0x0165` | `SMSG_LOOT_CLEAR_MONEY` | `src/world/messages/loot/clear_money.rs` | Complete receiver/body trace untraced. |
| `0x01AF` | `SMSG_NEW_TAXI_PATH` | `src/world/messages/taxi/mount/mod.rs` | Complete receiver/body trace untraced. |
| `0x037A` | `SMSG_FORCED_DEATH_UPDATE` | `src/world/messages/death/forced_update.rs` | Complete receiver/body trace untraced. |
| `0x049D` | `SMSG_ON_CANCEL_EXPECTED_RIDE_VEHICLE_AURA` | `src/world/messages/vehicle/cancel_expected_ride_aura/mod.rs` | Complete receiver/body trace untraced. |
| `0x0145` | `SMSG_ATTACKSWING_NOTINRANGE` | `src/world/messages/combat_control/attack/mod.rs` | Complete receiver/body trace untraced. |
| `0x0146` | `SMSG_ATTACKSWING_BADFACING` | `src/world/messages/combat_control/attack/mod.rs` | Complete receiver/body trace untraced. |
| `0x0148` | `SMSG_ATTACKSWING_DEADTARGET` | `src/world/messages/combat_control/attack/mod.rs` | Complete receiver/body trace untraced. |
| `0x0149` | `SMSG_ATTACKSWING_CANT_ATTACK` | `src/world/messages/combat_control/attack/mod.rs` | Complete receiver/body trace untraced. |
| `0x014E` | `SMSG_CANCEL_COMBAT` | `src/world/messages/combat_control/attack/mod.rs` | Complete receiver/body trace untraced. |
| `0x0168` | `SMSG_DUEL_OUTOFBOUNDS` | `src/world/messages/combat_control/duel/mod.rs` | Complete receiver/body trace untraced. |
| `0x0169` | `SMSG_DUEL_INBOUNDS` | `src/world/messages/combat_control/duel/mod.rs` | Complete receiver/body trace untraced. |
| `0x02BD` | `SMSG_DURABILITY_DAMAGE_DEATH` | `src/world/messages/combat_control/combat_log/mod.rs` | Complete receiver/body trace untraced. |
| `0x004D` | `SMSG_LOGOUT_COMPLETE` | `src/world/messages/liveness/logout_complete.rs` | Dispatcher/body-boundary trace untraced. See [SPEC-016 native review](../../tests/fixtures/spec_016/native-bootme.md). |
| `0x004F` | `SMSG_LOGOUT_CANCEL_ACK` | `src/world/messages/liveness/logout_cancel_ack.rs` | Dispatcher/body-boundary trace untraced. See [SPEC-016 native review](../../tests/fixtures/spec_016/native-bootme.md). |

## Native-positive client sender traces

These cached instruction traces directly correlate opcode writes, body writes,
and sends. They document client sender behavior only; they do not imply a
server receive path or packet capture.

| Opcode | Native trace and observed body | Trace locator |
| --- | --- | --- |
| `0x01E3` | `CGQuestLog__Update` writes opcode, u32 count, then counted u32 quest IDs before send. | `0x005E6940..0x005E6DD7`, writes `0x005E6CD1`, `0x005E6CF4..0x005E6D1A`, send `0x005E6D23`. |
| `0x0417` | Two client methods write opcode and send without body-field writes. | `CGPlayer_C__UpdateQuestStatusAll` `0x006D50C0..0x006D5125`; `CGPlayer_C__UpdateInteractStatusAll` `0x006DC5A0..0x006DC633`. |
| `0x0500` | `Script_QueryQuestsCompleted` writes opcode and sends without body-field writes. | `0x005B1BB0..0x005B1C17`, opcode `0x005B1BB9`, send `0x005B1BE7`. |
| `0x0279` | `CGPetInfo__EnterWorld` sends opcode-only body on nonzero-pet-GUID branch; subsequent local work returns at `0x005D6F09` without another `0x0279` construction. | `0x005D6E60..0x005D6F09`, opcode `0x005D6EA8`, send `0x005D6ED6`. |
| `0x0052` | Initialized pet-name cache writes pet number and full GUID, sends, completes local callback handling, and returns without more body writes. | `DBCache__PetNameCache__SendSingleQuery` `0x00668FB0..0x00669056`, send `0x00669022`; constructor/flag evidence in [pet review](spec-071-pet-review.md). |
| `0x0174` | `CGPetInfo__SetAction` sends one or two slot/data pairs after GUID; `CGPetInfo__SetAutocast` independently sends one pair; both sender paths return after send. | `0x005D5AD0..0x005D5D19`; `0x005D5D20..0x005D5E0F`; see [pet review](spec-071-pet-review.md). |
| `0x0175` | `SendPetAction`, `PetDismiss`, `Script_CastSpellByID`, and `Script_CastSpellByName` send GUID/u32/GUID bodies and return after send. | `0x005D4210..0x005D45F0`; `0x005D46F0..0x005D48FD`; `0x0053E060..0x0053E283`; `0x00540310..0x00540509`; see [pet review](spec-071-pet-review.md). |
| `0x026B` | `Spell_C_CancelActiveSpell` sends u64 GUID/u32 spell ID on its cancel-aura branch, then returns without more body writes. | `0x00802F80..0x008034F6`, sender `0x00803488..0x008034F6`; see [pet review](spec-071-pet-review.md). |
| `0x0176` | `CGPetInfo__PetAbandon` sends one full GUID, may send a separate `0x026F`, and returns without further `0x0176` writes. | `0x005D4900..0x005D49F5`; send `0x005D4959`; see [pet review](spec-071-pet-review.md). |
| `0x02EA` | `CGPetInfo__PetClearTarget` conditionally sends one full GUID, clears local state, and returns without further body writes. | `0x005D4650..0x005D46EA`; send `0x005D46B6`; see [pet review](spec-071-pet-review.md). |
| `0x0102` | `CGAuctionHouse__OnAuctionCommandResult` writes one u32 value `3` then sends; body width agrees with ACore/wowm. | Opcode `0x005A019D`, u32 `0x005A01C4..0x005A01C9`, send `0x005A01D5`, return `0x005A01F0`. |
| `0x01F4` | `AreaListSendZoneUpdate` writes opcode and one raw u32 zone ID, sends when ID is nonzero; `AreaListUpdateReverbForLocation` calls it and returns. | Sender `0x0078EE30..0x0078EEA2`; writes via `0x0047B0A0` at `0x0078EE5F`/`0x0078EE68`, send `0x0078EE74`; caller call `0x0078F00F`, return `0x0078F01C`. See [client-settings review](spec-071-client-settings-review.md). |
| `0x0136` | `Spell_C_CancelActiveSpell` writes one u32 then sends. | Opcode `0x00803424`, u32 `0x00803443..0x0080344C`, send `0x00803458`. |
| `0x029B` | `CGUnit_C__HandleScaleUpdate` writes opcode and sends without body-field writes. | Opcode `0x0072A614`, send `0x0072A636`. |
| `0x02AC` | `Script_ConfirmSummon` writes full GUID and agreement byte, then sends. | Opcode `0x0051B0BA`, GUID `0x0051B0D4`, byte `0x0051B0DC`, send `0x0051B0F1`. |
| `0x0379` | `CGPlayer_C__RemoveTempEnchantment` writes one u32 then sends. | Opcode `0x006D7129`, u32 `0x006D7150..0x006D7157`, send `0x006D7163`. |
| `0x0401` | `CGUnit_C__RequestMirrorImageDataFromServer` writes full GUID then sends. | Opcode `0x00716F26`, GUID `0x00716F4D..0x00716F5A`, send `0x00716F66`. |
| `0x0414` | `CGGameUI__DestroyTotem` writes one byte then sends. | Opcode `0x0051980E`, byte `0x00519835..0x00519839`, send `0x00519845`. |
| `0x015A` | `CGPlayer_C__HandleRepopRequest` writes one normalized u8, sends, cleans up, and returns without further body writes. | `0x006D2950..0x006D29DF`; send `0x006D29B1`; see [client-settings review](spec-071-client-settings-review.md). |
| `0x013E` | `CGEquipmentManager__DeleteEquipmentSet` writes one packed GUID, sends, performs local event/cleanup, and returns without further body writes. | `0x005AE260..0x005AE37A`; send `0x005AE31E`; see [client-settings review](spec-071-client-settings-review.md). |
| `0x01E0` | `CGUnit_C__SetSheatheState` writes one u32, sends, performs local updates, and returns on either exit without further body writes. | `0x00736D30..0x007370C8`; send `0x00737087`; see [client-settings review](spec-071-client-settings-review.md). |
| `0x0128` | `CGActionBar__SlotChanged` writes u8 slot/u32 word, sends, notifies locally, and returns without further body writes. | `0x005AA390..0x005AA465`; send `0x005AA41B`; see [client-settings review](spec-071-client-settings-review.md). |
| `0x02BF` | `Script_SetActionBarToggles` writes one u8, sends, cleans up, and returns without further body writes. | `0x005A8290..0x005A832E`; send `0x005A8301`; see [client-settings review](spec-071-client-settings-review.md). |
| `0x00FE` | `CGTutorial__FlagTutorial` conditionally writes one u32 and sends; already-flagged branch skips send; sent branch returns without further body writes. | `0x00530450..0x00530502`; send `0x005304D3`; see [client-settings review](spec-071-client-settings-review.md). |
| `0x00FF` | `CGTutorial__ClearTutorials` sends with no body-field writes, cleans up, and returns. | `0x00530510..0x00530621`; send `0x005305F6`; see [client-settings review](spec-071-client-settings-review.md). |
| `0x0100` | `CGTutorial__ResetTutorials` sends with no body-field writes, cleans up, and returns. | `0x00530630..0x005306F2`; send `0x005306C4`; see [client-settings review](spec-071-client-settings-review.md). |

These are native sender traces, not a complete opcode census or server-side
catalog. Full 3.3.5a message coverage and remaining SPEC-071 direction/body
traces remain open. No runtime codec/catalog reconciliation was performed.
