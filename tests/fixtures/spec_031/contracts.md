# SPEC-031 wire contracts and evidence

SPEC-031 owns 49 build-12340 world-opcode slots: 39 admitted message directions
with typed body codecs and 10 reviewed catalog-only/nonblocking dispositions.
Bodies exclude opcode, framing, encryption and session state. Successful decode
proves structural wire validity only. Synthetic fixtures are independent expected
bytes, not packet captures.

## Pinned evidence

- wow_messages source: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
- AzerothCore source: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
- Native client: WoW 3.3.5a build 12340, PE SHA-256
  `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.
- Native review used cached `.text` disassembly, the handler map, focused and
  exhaustive opcode-literal queries. No client execution, capture, new
  disassembly, or initialized-data extraction occurred. Regenerate the 98
  ignored query reports from the cached image and existing indexes:

  ```sh
  mkdir -p .upstream/native-12340/spec-031/opcode-queries
  while read -r opcode name; do
    stem="$(printf '%04X' "$((opcode))")-${name}"
    python3 .upstream/native-12340/extract-message-evidence.py "$name" \
      > ".upstream/native-12340/spec-031/opcode-queries/${stem}-focused.txt"
    python3 .upstream/native-12340/extract-message-evidence.py "$name" --all-literals \
      > ".upstream/native-12340/spec-031/opcode-queries/${stem}-all-literals.txt"
  done <<'EOF'
  0x0010 CMSG_LEARN_SPELL
  0x012D CMSG_NEW_SPELL_SLOT
  0x0134 SMSG_SPELL_COOLDOWN
  0x0135 SMSG_COOLDOWN_EVENT
  0x0136 CMSG_CANCEL_AURA
  0x014F SMSG_SPELLBREAKLOG
  0x0152 SMSG_BREAK_TARGET
  0x01C8 SMSG_FISH_NOT_HOOKED
  0x01C9 SMSG_FISH_ESCAPED
  0x01D1 SMSG_AURACASTLOG
  0x01D9 SMSG_START_MIRROR_TIMER
  0x01DA SMSG_PAUSE_MIRROR_TIMER
  0x01DB SMSG_STOP_MIRROR_TIMER
  0x01DE SMSG_CLEAR_COOLDOWN
  0x01F3 SMSG_PLAY_SPELL_VISUAL
  0x01F7 SMSG_PLAY_SPELL_IMPACT
  0x020D SMSG_CLEAR_FAR_SIGHT_IMMEDIATE
  0x0266 SMSG_SET_FLAT_SPELL_MODIFIER
  0x0267 SMSG_SET_PCT_SPELL_MODIFIER
  0x026D CMSG_CANCEL_AUTO_REPEAT_SPELL
  0x027A CMSG_FAR_SIGHT
  0x029B CMSG_CANCEL_GROWTH_AURA
  0x029C SMSG_CANCEL_AUTO_REPEAT
  0x02AB SMSG_SUMMON_REQUEST
  0x02AC CMSG_SUMMON_RESPONSE
  0x02B4 SMSG_FEIGN_DEATH_RESISTED
  0x02BC SMSG_PLAYER_SKINNED
  0x0379 CMSG_CANCEL_TEMP_ENCHANTMENT
  0x039D SMSG_UPDATE_COMBO_POINTS
  0x03A3 SMSG_INIT_EXTRA_AURA_INFO_OBSOLETE
  0x03A4 SMSG_SET_EXTRA_AURA_INFO_OBSOLETE
  0x03A5 SMSG_SET_EXTRA_AURA_INFO_NEED_UPDATE_OBSOLETE
  0x03A6 SMSG_CLEAR_EXTRA_AURA_INFO_OBSOLETE
  0x03BF SMSG_CLEAR_TARGET
  0x0401 CMSG_GET_MIRRORIMAGE_DATA
  0x0402 SMSG_MIRRORIMAGE_DATA
  0x0413 SMSG_TOTEM_CREATED
  0x0414 CMSG_TOTEM_DESTROYED
  0x0416 CMSG_NO_SPELL_VARIANCE
  0x0458 CMSG_SET_RUNE_COUNT
  0x0459 CMSG_SET_RUNE_COOLDOWN
  0x047F SMSG_HEALTH_UPDATE
  0x0480 SMSG_POWER_UPDATE
  0x0486 SMSG_CONVERT_RUNE
  0x0487 SMSG_RESYNC_RUNES
  0x0488 SMSG_ADD_RUNE_POWER
  0x0491 SMSG_MODIFY_COOLDOWN
  0x0495 SMSG_AURA_UPDATE_ALL
  0x0496 SMSG_AURA_UPDATE
  EOF
  ```

Query reports and cache files are ignored local research artifacts. The tracked
contracts below record reviewed findings; query hits, names and registrations
alone are not wire proof. Native static reads do not prove packet EOF policy,
network captures or general compatibility. AzerothCore `STATUS_NEVER` is not a
client validity rule. When native code is silent, the selected AzerothCore
reader/writer is preferred over wow_messages.

## Per-row contract, comparison and fixtures

`wowm:` names declaration in the pinned wow_messages tree; `none` means no
matching build-12340 declaration. `AC:` names the matching AzerothCore reader
or writer/path. `Native:` names reviewed build-12340 endpoint/control-flow
observations; absent endpoint is stated, not inferred from opcode literals
alone. IDs in `messages.hex` identify its rows; four retained SPEC-070 IDs bind
to separate files in the fixture inventory below.

| Opcode / direction | Body contract and disposition | Native 12340 | AzerothCore and wow_messages comparison | Codec / independent fixture |
| --- | --- | --- | --- | --- |
| `0010` C→S `CMSG_LEARN_SPELL` | Reviewed catalog-only/nonblocking; no admitted body contract. | No registered receiver. Full candidate audit resolves all 160 `ClientServices::Send` callsites across 150 functions to other first-word values; see [native send audit](native-0010-send-audit.md). | AC `Opcodes.cpp:147` is `STATUS_NEVER/Handle_NULL`; wowm: none. | No codec or body fixture. |
| `012D` C→S `CMSG_NEW_SPELL_SLOT` | Reviewed catalog-only/nonblocking; no admitted body contract. | No registered receiver or native sender found. All nine literal hits are classified in the native catalog audit below; none is a transport endpoint. | AC `Opcodes.cpp:432` is `STATUS_NEVER/Handle_NULL`; wowm: none. | No codec or body fixture. |
| `0134` S→C `SMSG_SPELL_COOLDOWN` | Full `u64` GUID, raw `u8` flags, then body remainder of zero or more `(u32 spell, u32 cooldown)` pairs; 9 + 8n bytes. No count prefix. | `SpellCooldownHandler`, `0x00806DD0..0x00807057`, reads full GUID, flags and repeated pairs. Does not establish local EOF policy or an application cap. | AC `Unit::BuildCooldownPacket`, `Unit.cpp:17035–17053`, and wowm `smsg_spell_cooldown.wowm:15–21` agree. Preserve all flag bits. | `cooldown.rs`; `S031-0134-SC-EMPTY-READ`, `S031-0134-SC-MULTI-READ`; tests `cooldown_empty_and_multiple_entries_match_independent_literals`, `cooldown_remainder_must_be_whole_entry_and_lists_have_no_count_cap`. |
| `0135` S→C `SMSG_COOLDOWN_EVENT` | `u32 spell`, full `u64` GUID; 12 bytes. | `CooldownEvent`, `0x00804010`, opcode-specific read branch. | AC `Player::SendCooldownEvent`, `Player.cpp:11288`; wowm `smsg_cooldown_event.wowm:3–8`; field order agrees. | `smsg_cooldown_event`; `S031-0135-SC-BASE-READ`. |
| `0136` C→S `CMSG_CANCEL_AURA` | `u32 spell`; 4 bytes. | `Spell_C_CancelActiveSpell` (`0x00803424..0x00803458`) writes opcode `0x0136`, one u32 spell ID, then sends. | AC `HandleCancelAuraOpcode`, `SpellHandler.cpp:566`, reads spell ID; wowm `cmsg_cancel_aura.wowm:3–7` agrees. | `cmsg_cancel_aura`; `S031-0136-CS-BASE-READ`. |
| `014F` S→C `SMSG_SPELLBREAKLOG` | Two packed GUIDs, raw `u32` word, raw `u8` byte, `u32` record count, then count `(u32,u8)` records. Count feasibility checked before reserve. | `OnSpellDispelLog`, `0x006CE3B0`, delegates to `0x006CE2B0`. Helper reads two packed GUIDs, raw prefix pair, count and five-byte records. The `0x014F` branch is opcode-specific; do not copy `0x027B`/`0x0333` semantics. | No matching AC writer or wowm declaration. AC catalog is server-only; native layout controls. Field names remain neutral where no source establishes semantics. | `smsg_spell_break_log`; `S031-014F-SC-BASE-READ`; test `mirrorimage_rune_and_spell_break_literals_match`; `declared_record_counts_are_checked_before_allocation`. |
| `0152` S→C `SMSG_BREAK_TARGET` | One packed GUID; length 1–9 bytes. | Shared registered receiver `0x00526530`; selected branch consumes packed target GUID. | AC `Unit::SendClearTarget`, `Unit.cpp:16261`, writes packed GUID; `Vehicle.cpp:434` calls it. wowm `smsg_break_target.wowm:1–5` declares `PackedGuid`; agreement. | `smsg_break_target`; `S031-0152-SC-BASE-READ`. |
| `01C8` S→C `SMSG_FISH_NOT_HOOKED` | Empty body. | `OnPlayerEvent`, `0x006E2E90`, registered case has no packet-field read. | AC `GameObject.cpp:1801` sends empty packet; wowm `smsg_fish_not_hooked.wowm:3–5` is empty. | `smsg_fish_not_hooked`; `S031-01C8-SC-EMPTY-READ` (empty). |
| `01C9` S→C `SMSG_FISH_ESCAPED` | Empty body. | `OnPlayerEvent`, `0x006E2E90`, registered case has no packet-field read. | AC `GameObject.cpp:634` sends empty packet; wowm `smsg_fish_escaped.wowm:3–5` is empty. | `smsg_fish_escaped`; `S031-01C9-SC-EMPTY-READ` (empty). |
| `01D1` S→C `SMSG_AURACASTLOG` | Reviewed catalog-only/nonblocking; no admitted body contract. | No registered handler or sender. All eight exhaustive literal hits were inspected and classified in the native catalog audit below; none is a transport path. | AC catalog is server-only with no writer; wowm: none. | No codec or body fixture. |
| `01D9` S→C `SMSG_START_MIRROR_TIMER` | `u32` timer, `u32` remaining, `u32` duration, 32-bit scale, raw `u8` frozen byte, `u32` spell; 21 bytes. Scale represented as `i32`. | `CGGameUI__OnMirrorTimerEvent`, `0x00519A50..0x00519C94`, reads five 32-bit words and one byte. | AC `StartMirrorTimer` in `MiscPackets.h:146–148` writes signed `int32` scale; wowm `smsg_start_mirror_timer.wowm:3–12` says `u32`. Native proves four wire bytes, not signed arithmetic; AC preferred for semantic type. | `smsg_start_mirror_timer`; `S031-01D9-SC-BASE-READ`. |
| `01DA` S→C `SMSG_PAUSE_MIRROR_TIMER` | `u32` timer, raw `u8` frozen byte; 5 bytes. | `CGGameUI__OnMirrorTimerEvent`, `0x00519A50..0x00519C94`, pause branch reads one word and one byte. | AC `PauseMirrorTimer`, `MiscPackets.h:163–164`; wowm `smsg_pause_mirror_timer.wowm:4–9`; fields agree. | `smsg_pause_mirror_timer`; `S031-01DA-SC-BASE-READ`. |
| `01DB` S→C `SMSG_STOP_MIRROR_TIMER` | `u32` timer; 4 bytes. | `CGGameUI__OnMirrorTimerEvent`, `0x00519A50..0x00519C94`, stop branch reads one word. | AC `StopMirrorTimer`, `MiscPackets.h:175–176`; wowm `smsg_stop_mirror_timer.wowm:3–7`; fields agree. | `smsg_stop_mirror_timer`; `S031-01DB-SC-BASE-READ`. |
| `01DE` S→C `SMSG_CLEAR_COOLDOWN` | `u32` spell, full `u64` GUID; 12 bytes. | `CooldownEvent`, `0x00804010`, opcode-specific branch. | AC `Pet::ClearCooldown`, `Pet.cpp:2435`, and `Player::SendClearCooldown`, `Player.cpp:15064`; wowm `smsg_clear_cooldown.wowm:3–8`; field order agrees. | `smsg_clear_cooldown`; `S031-01DE-SC-BASE-READ`. |
| `01F3` S→C `SMSG_PLAY_SPELL_VISUAL` | Full `u64` GUID, `u32` visual kit; 12 bytes. | `PlaySpellVisualKit`, `0x00800610..0x008006BC`, reads full GUID and visual word. | AC `Unit::SendPlaySpellVisualKit`, `Unit.cpp:15183`; wowm `smsg_play_spell_visual.wowm:3–9`; agrees. | `smsg_play_spell_visual`; `S031-01F3-SC-BASE-READ`. |
| `01F7` S→C `SMSG_PLAY_SPELL_IMPACT` | Full `u64` GUID, `u32` impact kit; 12 bytes. | Registered handler at `0x008006C0`, reviewed raw body reads. | AC `Unit::SendPlaySpellImpact`, `Unit.cpp:15191`; wowm `smsg_play_spell_impact.wowm:3–9`; agrees. | `smsg_play_spell_impact`; `S031-01F7-SC-BASE-READ`. |
| `020D` S→C `SMSG_CLEAR_FAR_SIGHT_IMMEDIATE` | Source-intended empty body; 0 bytes. Complete-body codec rejects suffix bytes under crate policy. | `PlayerInitializeMessageHandlers` registers `OnPlayerEvent` at `0x006E8A56`; its `0x020D` branch reaches `0x006E38D4`, calls player-state helpers without reading event `CDataStore`, then returns success. `NetClient__ProcessMessage` (`0x00631FE0..0x00632045`) dispatches callback and returns without checking datastore cursor against body end. Native proves no fields are consumed, not strict body length or suffix policy. | AC `Player::CreateViewpoint`, `Player.cpp:13510–13511`, comments construction plus send with no intervening writes. `WorldPacket(opcode, 0)`'s second argument is reserve capacity (`WorldPacket.h:31–32`; `ByteBuffer.h:80–83`), not body length; write cursor starts at zero, so the commented sequence expresses an intended empty body if enabled, but is not an exercised sender. wowm has no matching declaration/codec/test. No claim that this source proves emitted traffic. | `clear_far_sight_immediate`; `S031-020D-SC-EMPTY-READ`, `S031-020D-SC-EMPTY-TRAIL`. |
| `0266` S→C `SMSG_SET_FLAT_SPELL_MODIFIER` | Raw `u8` effect, `u8` operation, `u32` value; 6 bytes. | Registered handler `0x007FDC60`, reviewed modifier reads. | AC modifier initialization `CharacterHandler.cpp:1224–1226`, `Player.cpp:10083`; wowm `smsg_set_flat_spell_modifier.wowm:1–7`; widths/order agree. Preserve numeric selectors. | `smsg_set_flat_spell_modifier`; `S031-0266-SC-BASE-READ`. |
| `0267` S→C `SMSG_SET_PCT_SPELL_MODIFIER` | Raw `u8` effect, `u8` operation, `u32` value; 6 bytes. | Registered handler `0x007FDC60`, reviewed modifier reads. | AC `CharacterHandler.cpp:1224`, `Player.cpp:10083`, `Player.cpp:11772`; wowm `smsg_set_pct_spell_modifier.wowm:3–11`; widths/order agree. | `smsg_set_pct_spell_modifier`; `S031-0267-SC-BASE-READ`. |
| `026D` C→S `CMSG_CANCEL_AUTO_REPEAT_SPELL` | Empty body. | `Spell_C_CancelAutoRepeat`, `0x00807560..0x00807645`, constructs opcode `0x026D` and sends without writing body fields. | AC `HandleCancelAutoRepeatSpellOpcode`, `SpellHandler.cpp:644`, reads nothing; wowm `cmsg_cancel_auto_repeat_spell.wowm:3–5` is empty. | `cmsg_cancel_auto_repeat_spell`; `S031-026D-CS-EMPTY-READ` (empty). |
| `027A` C→S `CMSG_FAR_SIGHT` | Raw operation `u8`; 1 byte. | `CGPlayer_C__ToggleFarSight`, `0x006E2880..0x006E2AFF`, sends opcode `0x027A` with one operation byte (both values 0/1 observed). | AC `HandleFarSightOpcode`, `MiscHandler.cpp:1187–1188`, reads bool; wowm `cmsg_far_sight.wowm:8–12` defines u8 enum 0/1. Codec preserves raw values instead of normalizing. | `cmsg_far_sight`; `S031-027A-CS-REMOVE-READ`, `S031-027A-CS-ADD-READ`, `S031-027A-CS-UNKNOWN-READ`. |
| `029B` C→S `CMSG_CANCEL_GROWTH_AURA` | Empty body. | `CGUnit_C__HandleScaleUpdate` (`0x0072A560..0x0072A63C`) writes opcode `0x029B` at `0x0072A614` and sends at `0x0072A636` without body writes. | AC `HandleCancelGrowthAuraOpcode`, `SpellHandler.cpp:640`, consumes no fields; wowm `cmsg_cancel_growth_aura.wowm:3–5` is empty. | `cmsg_cancel_growth_aura`; `S031-029B-CS-EMPTY-READ` (empty). |
| `029C` S→C `SMSG_CANCEL_AUTO_REPEAT` | One packed GUID; length 1–9 bytes. | `OnCancelAutoRepeat`, `0x0072D130..0x0072D1A4`, reads packed GUID. | AC `Player::SendCancelAutoRepeat`, `PlayerMisc.cpp:156`, writes packed GUID; wowm `smsg_cancel_auto_repeat.wowm:5–9` Wrath declaration agrees. | `smsg_cancel_auto_repeat`; `S031-029C-SC-BASE-READ`. |
| `02AB` S→C `SMSG_SUMMON_REQUEST` | Full `u64` summoner GUID, `u32` area, `u32` auto-decline time; 16 bytes. | `OnSummonRequest`, `0x006D8680..0x006D874C`, reads full GUID and two words. | AC `Battleground.cpp:640`, `SpellEffects.cpp:4246,6371`; wowm `smsg_summon_request.wowm:3–9`; agrees. | `smsg_summon_request`; `S031-02AB-SC-BASE-READ`. |
| `02AC` C→S `CMSG_SUMMON_RESPONSE` | Full `u64` summoner GUID, raw `u8` agreement; 9 bytes. | `Script_ConfirmSummon` (`0x0051B050..0x0051B106`) writes opcode `0x02AC`, full GUID through u64 writer at `0x0051B0D4`, agreement byte, then sends at `0x0051B0F1`. | AC `HandleSummonResponseOpcode`, `MovementHandler.cpp:870`, reads GUID and bool; wowm `cmsg_summon_response.wowm:7–12` agrees. Preserve raw byte. | `cmsg_summon_response`; `S031-02AC-CS-BASE-READ`. |
| `02B4` S→C `SMSG_FEIGN_DEATH_RESISTED` | Empty body. | Registered handler `0x007FD950` reads no packet fields; UI event code is not body data. | wowm `smsg_feign_death_resisted.wowm:3–5` is empty. AC `SpellAuraEffects.cpp:2949,3034` contains commented legacy full-GUID + byte packet only; no active writer. Native and applicable declaration control. | `smsg_feign_death_resisted`; `S031-02B4-SC-EMPTY-READ` (empty). |
| `02BC` S→C `SMSG_PLAYER_SKINNED` | Raw `u8` released byte; 1 byte. | `OnPlayerSkinned`, `0x006CDF00..0x006CDF29`, reads one byte. | No active AC writer found; wowm `smsg_player_skinned.wowm:3–7` calls byte boolean. Preserve raw byte. | `smsg_player_skinned`; `S031-02BC-SC-BASE-READ`. |
| `0379` C→S `CMSG_CANCEL_TEMP_ENCHANTMENT` | Raw `u32` slot; 4 bytes. | `CGPlayer_C__RemoveTempEnchantment` (`0x006D7120..0x006D718E`) writes opcode `0x0379`, one u32 argument, then sends at `0x006D7163`. | AC `HandleCancelTempEnchantmentOpcode`, `ItemHandler.cpp:1404`, typed packet field `ItemPackets.h:243`; wowm `cmsg_cancel_temp_enchantment.wowm:1–5`; widths agree. | `cmsg_cancel_temp_enchantment`; `S031-0379-CS-BASE-READ`. |
| `039D` S→C `SMSG_UPDATE_COMBO_POINTS` | Packed GUID plus raw `u8` combo points; variable GUID prefix + 1 byte. | Native registration maps to shared handler `0x00526530`; branch-specific reads were not used to establish this layout. | AC `Unit.cpp:13291`; wowm `smsg_update_combo_points.wowm:1–6`; agrees; AC is selected where native field evidence is silent. | `smsg_update_combo_points`; `S031-039D-SC-BASE-READ`. |
| `03A3` S→C `SMSG_INIT_EXTRA_AURA_INFO_OBSOLETE` | Reviewed catalog-only/nonblocking; no admitted body contract. | No registered handler or sender path found. | AC server-only catalog entry, no body writer; wowm: none. | No codec or body fixture. |
| `03A4` S→C `SMSG_SET_EXTRA_AURA_INFO_OBSOLETE` | Reviewed catalog-only/nonblocking; no build-12340 body contract. | No registered handler or sender path found. | AC server-only catalog entry, no body writer; wowm `smsg_set_extra_aura_info.wowm` is explicitly `versions = "2.4.3"`, not Wrath. | No codec or body fixture. |
| `03A5` S→C `SMSG_SET_EXTRA_AURA_INFO_NEED_UPDATE_OBSOLETE` | Reviewed catalog-only/nonblocking; no build-12340 body contract. | No registered handler or sender path found. | AC server-only catalog entry, no body writer; matching wowm declaration is explicitly `versions = "2.4.3"`. | No codec or body fixture. |
| `03A6` S→C `SMSG_CLEAR_EXTRA_AURA_INFO_OBSOLETE` | Reviewed catalog-only/nonblocking; no build-12340 body contract. | No registered handler or sender path found. | AC server-only catalog entry, no body writer; matching wowm declaration is explicitly `versions = "2.4.3"`. | No codec or body fixture. |
| `03BF` S→C `SMSG_CLEAR_TARGET` | Full `u64` target GUID; exactly 8 bytes, not packed. | `OnUnitCombatEvent`, `0x00756800..0x00756BA3`, reads full GUID. | AC `Spell::EffectForceDeselect`, `SpellEffects.cpp:4786–4788`; wowm `smsg_clear_target.wowm:6–10` Wrath declaration uses full `Guid`; agrees. | `target_clear.rs`; `S031-03BF-SC-FULL-GUID-READ`; test `clear_target_uses_exact_full_guid_body`. |
| `0401` C→S `CMSG_GET_MIRRORIMAGE_DATA` | Full `u64` target GUID; exactly 8 bytes. | `CGUnit_C__RequestMirrorImageDataFromServer` writes opcode `0x0401` at `0x00716F26`, target GUID through u64 writer, then sends at `0x00716F66`. | AC `HandleMirrorImageDataRequest`, `SpellHandler.cpp:739`; wowm `cmsg_get_mirrorimage_data.wowm:7–11`; full GUID. | `cmsg_get_mirrorimage_data`; `S031-0401-CS-BASE-READ`. |
| `0402` S→C `SMSG_MIRRORIMAGE_DATA` | Full GUID, display `u32`, race/gender/class bytes, five customization bytes, guild `u32`, eleven display `u32`s; 68 bytes. | Registered `OnReceiveMirrorImageDataFromServer`, `0x007324B0..0x007324F7`, reviewed fixed fields. | AC `HandleMirrorImageDataRequest`/writer, `SpellHandler.cpp:758`; wowm `smsg_mirrorimage_data.wowm:18–34`; 68-byte field contract agrees. | `smsg_mirrorimage_data`; `S031-0402-SC-BASE-READ`. |
| `0413` S→C `SMSG_TOTEM_CREATED` | `u8` slot, full GUID, `u32` duration, `u32` spell; 17 bytes. | Native registration maps to shared handler `0x00526530`; branch-specific field widths were not used to establish this layout. | AC `Totem.cpp:57`, `TotemPackets.h:41`; wowm `smsg_totem_created.wowm:10–17`; agrees; AC is selected where native field evidence is silent. | `smsg_totem_created`; `S031-0413-SC-BASE-READ`. |
| `0414` C→S `CMSG_TOTEM_DESTROYED` | Raw `u8` slot; 1 byte. | `CGGameUI__DestroyTotem` writes opcode `0x0414` at `0x0051980E`, one slot byte through u8 writer, then sends at `0x00519845`. | AC `HandleTotemDestroyed`, `SpellHandler.cpp:684`, typed slot `TotemPackets.h:31`; wowm `cmsg_totem_destroyed.wowm:7–11`; agrees. | `cmsg_totem_destroyed`; `S031-0414-CS-BASE-READ`. |
| `0416` C→S `CMSG_NO_SPELL_VARIANCE` | Reviewed catalog-only/nonblocking; no admitted body contract. | No registered receiver or sender path; exhaustive literal hits are not endpoint use. | AC `Opcodes.cpp:1177` is `STATUS_NEVER/Handle_NULL`; wowm: none. | No codec or body fixture. |
| `0458` C→S `CMSG_SET_RUNE_COUNT` | Reviewed catalog-only/nonblocking; no admitted body contract. | No registered receiver or sender path. | AC `Opcodes.cpp:1243` is `STATUS_NEVER/Handle_NULL`; wowm: none. | No codec or body fixture. |
| `0459` C→S `CMSG_SET_RUNE_COOLDOWN` | Reviewed catalog-only/nonblocking; no admitted body contract. | No registered receiver or sender path; numeric literal references reviewed as unrelated code. | AC `Opcodes.cpp:1244` is `STATUS_NEVER/Handle_NULL`; wowm: none. | No codec or body fixture. |
| `047F` S→C `SMSG_HEALTH_UPDATE` | Packed GUID plus `u32` health; packed prefix + 4 bytes. | Registered handler `0x00716D20` reads packed GUID (`0x0076DC20`) then `u32`. | No matching active AC writer or wowm declaration; native body establishes contract. | `smsg_health_update`; `S031-047F-SC-BASE-READ`. |
| `0480` S→C `SMSG_POWER_UPDATE` | Packed GUID, raw `u8` power type, `u32` amount. | `OnUnitPowerUpdate`, `0x007236C0..0x00723727`, reads packed GUID, byte and word. | AC `Player.cpp:11804`, `Unit.cpp:12459`; wowm `smsg_power_update.wowm:1–7`; agrees. | `smsg_power_update`; `S031-0480-SC-BASE-READ`. |
| `0486` S→C `SMSG_CONVERT_RUNE` | Two raw bytes: index and new type. | Registered `OnPlayerEvent` case `0x0486`; reads two bytes. | AC `Player.cpp:13732`; wowm `smsg_convert_rune.wowm:1–6`; agrees. | `smsg_convert_rune`; `S031-0486-SC-BASE-READ`. |
| `0487` S→C `SMSG_RESYNC_RUNES` | `u32` record count followed by count `(u8 rune type, u8 passed cooldown)` records; count feasibility before reserve. | Registered `OnPlayerEvent` case `0x0487`; reads count and two-byte records. | AC `Player.cpp:13740`; wowm `smsg_resync_runes.wowm:8–13`; count and order agree. | `smsg_resync_runes`; `S031-0487-SC-BASE-READ`; `declared_record_counts_are_checked_before_allocation`. |
| `0488` S→C `SMSG_ADD_RUNE_POWER` | Raw `u32` rune power; 4 bytes. | Registered `OnPlayerEvent` case `0x0488`; reads one word. | AC `Player.cpp:13752`; wowm `smsg_add_rune_power.wowm:1–7`; agrees. | `smsg_add_rune_power`; `S031-0488-SC-BASE-READ`. |
| `0491` S→C `SMSG_MODIFY_COOLDOWN` | `u32` spell, full GUID, signed `i32` cooldown delta; 16 bytes. | `CooldownEvent`, `0x00804010`, reads spell, GUID and 32-bit cooldown field. | AC `Player.cpp:11274`, `SpellAuras.cpp:1733` writes signed `int32`; wowm `smsg_modify_cooldown.wowm:1–7` names milliseconds. Field width/order agree. | `smsg_modify_cooldown`; `S031-0491-SC-BASE-READ`. |
| `0495` S→C `SMSG_AURA_UPDATE_ALL` | Packed unit GUID, then records until body end. Removal: `u8 slot + u32 zero`. Active: `u8 slot + u32 nonzero spell + flags/level/stack bytes`; packed caster present iff bit `0x08` is clear; two duration `u32`s iff bit `0x20` set. Unknown flag bits retained. | `OnAuraUpdate`, `0x007300A0..0x007300FE`, and `CGUnit_C__OnAuraUpdate`, `0x0072F5D0..0x0072FDFF`, establish removal and conditionals. | AC `AuraApplication::BuildUpdatePacket`, `SpellAuras.cpp:187–222`, agrees. wowm `smsg_aura_update_all.wowm:17–36` reverses caster selector and lacks removal branch; see `ORACLE-031-AURA-UPDATE`. | `aura_update.rs`; `S031-0495-SC-MIXED-READ`; tests `aura_update_mixed_records_match_native_removal_and_flag_contract`, `aura_update_constructors_enforce_removal_and_conditional_invariants`. |
| `0496` S→C `SMSG_AURA_UPDATE` | Packed unit GUID + exactly one aura record using same removal/active layout as `0495`. | Same native handlers as `0495`; single-record route reviewed. | AC `SpellAuras.cpp:229`; wowm `smsg_aura_update.wowm:1–6`; source record shape compared against native correction above. | `smsg_aura_update`; `S031-0496-SC-REMOVED-READ`, `S031-0496-SC-ACTIVE-READ`. |

## `0x020D` native path and full literal-hit review

Native build-12340 registers `SMSG_CLEAR_FAR_SIGHT_IMMEDIATE` at
`PlayerInitializeMessageHandlers` callsite `0x006E8A56` to `OnPlayerEvent`
(`0x006E2E90`). Its dispatch subtracts `0x0112` from opcode, selects table slot
`0x17`, and branches to `0x006E38D4`. That branch calls `0x004038F0` and, when
player state exists, `0x006E2B00`; it does not read the event `CDataStore` or
call a datastore read helper, then returns success. This proves the native
handler consumes no fields. `NetClient__ProcessMessage`
(`0x00631FE0..0x00632045`) reads the opcode, invokes the registered callback,
and returns without checking whether the callback consumed the full body. Thus
native code does not prove exact accepted body length or trailing-byte policy.

Pinned AzerothCore `Player::CreateViewpoint` at
`src/server/game/Entities/Player/Player.cpp:13510–13511` comments a
`WorldPacket(SMSG_CLEAR_FAR_SIGHT_IMMEDIATE, 0)` construction followed by a send,
with no field writes between them. The constructor argument is reserve capacity,
not body length: `WorldPacket.h:31–32` forwards it to `ByteBuffer`, whose
`ByteBuffer.h:80–83` initializes read/write cursors to zero and reserves storage.
If uncommented as written, the sequence would therefore send an empty body. It
is source-intent evidence, not an exercised sender or proof of emitted packets.
wow_messages revision `c649e09477528a36472f8c05baff60c0fc7db4d6` has no matching
declaration, codec or test. Native evidence establishes no field reads but does
not enforce EOF. Selected body schema is zero bytes; strict suffix rejection is
our complete-body API contract, not native behavior. No native capture or
native suffix-policy claim is made.

Supplemental decompilation at [`SatyPardus/wowdecomp` commit
`b1c71b8bd108823bca952f16c6f83a7ad33b9648`](https://github.com/SatyPardus/wowdecomp/blob/b1c71b8bd108823bca952f16c6f83a7ad33b9648/WoW/Source/Object/ObjectClient/Player_C.cpp#L9448-L9455),
`WoW/Source/Object/ObjectClient/Player_C.cpp:9448–9455`, shows the matching
case calling `ClearFarSight` without a `msg->Get` field read. This corroborates
the no-field handler only; it is not an independent native execution trace and
does not establish body length or EOF policy.

Supplemental search at pinned CMaNGOS WotLK revision
`a8321d4f948ac2431e1f920b09102995167f6be4` checked `src/game/Entities/Player.cpp`,
`src/game/Server/WorldSession.cpp` and `src/game/Entities/Unit.cpp`; no matching
sender/layout occurrence was found. This negative search is not evidence for a
body size. Pinned TrinityCore 3.3.5 revision
`92127cd6252edb96fbfa36540db0eba17d0031fa` retains the same commented code, so
it is corroborating source intent, not an independent exercised writer.

All 11 immediate-literal references from the exhaustive query were reviewed;
only registration and teardown hits are direct message-handler operations.
Other hits are unrelated dataflow:

- `0x0050FE10` (`Script_SetConsoleKey`) returns `0x020D` as a command/helper
  value in a neighboring sequence of account/GMTicket IDs; no transport call.
- `0x006CCC78` (`OnArenaTeamCommandResult`) passes the value to
  `CGGameUI__DisplayError`; UI error key, not packet data.
- `0x006CE84C` (`CGPlayer_C__PlayerShutdownMessageHandlers`) clears the
  registration; teardown, not a payload operation.
- `0x006E8A56` registers `OnPlayerEvent`; the dispatch route above is the
  positive native endpoint evidence.
- `0x007DBF91` returns the value from a string/status lookup sequence; this
  function contains no message-body writer or transport call.
- `0x007DE506` and `0x007DE640` (`ComSatClient_PopulateSessionDataWithoutJoin`
  and `ComSatClient_OnRosterUpdate`), plus `0x007DF5AA` and `0x007DF6A9`
  (`ComSatClient` paths), pass the value through `Script_SendUnitSignal` as
  event data. Their event submission uses distinct outer opcode `0x022E`; these
  are not standalone `SMSG_CLEAR_FAR_SIGHT_IMMEDIATE` packets.
- `0x00868F4E` is one of consecutive opcode-value accessors that writes a
  returned constant to an output slot; no packet serialization or send.
- `0x0090D1EF` passes the value into an `AssertAndCrash` diagnostic/report path;
  no network operation.

These classifications are linked to the cached full disassembly and the
ignored focused/exhaustive reports under
`.upstream/native-12340/spec-031/opcode-queries/020D-SMSG_CLEAR_FAR_SIGHT_IMMEDIATE-*`.

## Native catalog-disposition audit

The ignored focused/all-literal reports are navigation aids. For catalog-only
rows, reviewed native handler registrations, candidate send-call paths, and the
full literal-hit contexts; opcode-number coincidences do not establish message
semantics.

- `0x0010 CMSG_LEARN_SPELL`: handler-registration query found zero matches.
  The exhaustive literal query has 10,762 hits; the full candidate audit at
  [`native-0010-send-audit.md`](native-0010-send-audit.md) resolves all 160
  `ClientServices::Send` callsites across 150 functions. Each direct first
  `CDataStore::PutU32` value is another opcode; caller-supplied channel opcodes
  were resolved at every caller, and the Warden cached-module field is limited
  to `0`/`1` by constructor/load paths. The spell-learning-specific paths
  `Script_LearnTalent` (`0x005C80E0`) and `Script_LearnPreviewTalents`
  (`0x005C6A10`) construct `0x0251`/`0x047A` and `0x04C1`/`0x04C2`,
  respectively. No candidate emits `0x0010`. This closes candidate-path
  disambiguation, not capture behavior or a universal client-emission claim.
- `0x012D CMSG_NEW_SPELL_SLOT`: zero handler registrations and zero
  function-correlated send calls; all nine hits were reviewed: allocator/helper
  argument (`0x0046A100`), component-data values (`0x004DFDE3`, `0x004EF20A`),
  trade-skill UI/message helper arguments (`0x005DA5DA`, `0x005DA8EA`),
  `StaticDBLoadAll` table key (`0x00633C32`), returned bag error code
  (`0x00753CF7`), map initialization helper argument (`0x0079EEB6`), and an
  internal value comparison (`0x0091FED7`). None is a transport path.
- `0x01D1 SMSG_AURACASTLOG`: zero handler registrations and zero correlated send
  calls; all eight hits were reviewed. They occur in an allocation/helper call
  (`0x0046A456`), the varargs string/message helper path (`0x00524B4F` → `0x81B530`),
  `StaticDBLoadAll` (`0x00634716`), a MeetingStone UI helper call
  (`0x00712300` → `0x005216F0`), internal helper calls
  (`0x00741E3B` → `0x4D5BA0`, `0x007420E5` → `0x4D5C40`), and object/string helper paths
  (`0x008C268D`, `0x008F88FE`). No hit is a handler registration or transport
  send.
- `0x03A3`–`0x03A6`: no handler registrations or correlated send calls. The
  one `0x03A3` hit (`0x00586D55`) is a helper argument in
  `Script_GetTradePlayerItemLink`; the four `0x03A4` hits comprise one internal
  helper argument (`0x008CFE42`) and stack-size arithmetic, not opcode use.
  `0x03A5` and `0x03A6` have no literal hits. AzerothCore has catalog rows but
  no writer; wow_messages has no applicable Wrath declarations (`0x03A4`–`0x03A6`
  declarations are 2.4.3-only).
- `0x0416` and `0x0458`: no literal hits, handler registrations, or correlated
  send calls. `0x0459` has one hit, a comparison in
  `CGUnit_C__ProcessLocalMoveEvent` at `0x00741474`; it is not a send/receive
  path. AzerothCore marks all three `STATUS_NEVER/Handle_NULL`; wow_messages has
  no applicable body declaration.

## Fixture and test inventory

- `tests/fixtures/spec_031/messages.hex`: 39 independently authored valid
  bodies plus the named `0x020D` trailing-byte rejection input; includes all new
  admitted layouts and alternate branch values.
- [`native-0010-send-audit.md`](native-0010-send-audit.md): all 160 native
  send-call candidates across 150 functions, resolved to non-`0x0010` first
  message words or caller-resolved values.
- `S031-0134-SC-EMPTY-READ` (`spell-cooldown-empty.hex`),
  `S031-0134-SC-MULTI-READ` (`spell-cooldown-two.hex`),
  `S031-0495-SC-MIXED-READ` (`aura-update-all-mixed.hex`), and
  `S031-03BF-SC-FULL-GUID-READ` (`clear-target.hex`): four additional
  independent bodies retained from SPEC-070 provisional delivery.
- Total: 43 valid exact-body literals across 39 codecs plus the named one-byte
  `S031-020D-SC-EMPTY-TRAIL` rejection input. Fixtures contain no frame headers
  and are synthetic, not captures.
- Public tests: 16 in `tests/spec_031.rs`. They cover every codec's exact bytes,
  encoded size, round trip, strict fixed-layout prefixes and trailing bytes;
  cooldown/aura remainder boundaries; aura removal and conditional fields;
  raw unknown values; declared-count feasibility before allocation; and
  arbitrary input for every admitted decoder with successful-decode
  re-encoding checks. A dedicated `0x020D` regression reads the empty body,
  checks zero encoded length/output, and rejects the named `EE` suffix fixture as
  `TrailingBytes`; this verifies crate policy, not native suffix behavior.
- Fuzz target/infrastructure and reproducible fuzz smoke command do not exist;
  no fuzz assurance is claimed.

## Validation record

Final local validation passed: `make check` (nightly format, all-target/all-feature
Clippy with warnings denied, all-feature tests/doctests, warning-denied rustdoc),
`cargo test --test architecture` (13 tests), and `cargo test --test spec_031`
(16 tests). Independent review remains pending. Fuzz targets and a reproducible
fuzz smoke command remain unavailable; no fuzz or hosted-CI assurance is claimed.
