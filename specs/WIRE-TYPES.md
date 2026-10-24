# Wire-type research inventory

Companion to [COVERAGE.md](COVERAGE.md) and the feature source-layout appendices.
This is source-backed research, not generated Rust or a substitute for reviewed
wire tables. Constants, widths, selector predicates, inheritance and optional
presence rules must be independently checked before implementation; see
[CONTRACT.md](CONTRACT.md) and [KNOWN-ORACLE-BUGS.md](KNOWN-ORACLE-BUGS.md).
Reviewed movement, reputation and object-update corrections below override the
faulty oracle fields. SPEC-026's native selector-1 and create-POSITION corrections
override source candidates that reuse `MovementBlock` or understate POSITION
body width. Other structures remain candidates;
switching snapshots does not verify them.

All `.wowm` paths are relative to the pinned gtker fork
`c649e09477528a36472f8c05baff60c0fc7db4d6`. Research version selection matches
3.3.5/build 12340 or protocol 8; it does not add cross-version crate APIs.

## Specialized primitive obligations

| Reference type | Wire contract / owning feature |
| --- | --- |
| `Guid` / `PackedGuid` | u64 LE / presence mask plus low-to-high octets; SPEC-009 |
| `NamedGuid` | Defective gtker shared abstraction for Wrath chat; SPEC-044 owns context-selected Guid/u32-sized names. SPEC-009 adds no universal NamedGuid codec; [native evidence](../docs/evidence/wire-primitives-12340.md). |
| `CString` / `String` / `SizedCString` | NUL / byte-prefixed / explicit-size-NUL forms; exact prefix/terminator coverage per field; SPEC-009 |
| `Bool` / `Bool32` | explicit underlying width; noncanonical input handling per field; SPEC-009 |
| `DateTime` | packed u32 calendar bits, not Unix time/host timezone; SPEC-009 and calendar/presentation users |
| `Milliseconds` / `Seconds` | integer units, field-specific signedness/width; SPEC-009 and users |
| `Spell` / `Item` / `Gold` / level forms | fixed-width raw IDs/amounts, not DBC/gameplay validation; SPEC-009 and users |
| vectors / packed coordinates / rotation | preserve f32/raw words; signed packing/quantization requires independent vectors; SPEC-009/021/026 |
| `UpdateMask` | u8 count, at most 42 LE u32 mask words, then ascending raw values; raw indices 0..=1343, object-specific scan bounds remain separate; SPEC-025 |
| `MonsterMoveSpline` / `FullMonsterMoveSpline` | distinct destination-plus-packed-offset / full-vector count layouts, selected by any smooth bit; SPEC-021 |
| reputation list index / base faction ID | distinct lossless u32 concepts; do not copy the closed Faction<u16> fields; SPEC-050 |
| `AuraMask` | slot presence plus aura records, exact count/word width; SPEC-031/042 |
| `InspectTalentGearMask` / `EnchantMask` | gear/enchant slot masks with selected records; SPEC-033/034 |
| `CacheMask` | selected account timestamp entries; SPEC-056 |
| `AddonArray` | complete count/record/key/ban-list contracts and compression boundary; SPEC-014 |
| `AchievementDoneArray` / `AchievementInProgressArray` | record streams ending at any negative signed i32; exact terminator word retained; SPEC-054 |

Specialized helpers do not get an opaque-body exemption from complete support.
The feature using each helper must verify its public read/write bytes and errors.

## Nested structure candidates

### Login structures (3)

#### `Realm`

Definition: `wow_message_parser/wowm/login/cmd_realm/server.wowm:283–299`.

```text
realm_type: RealmType<u8; numeric catalog>
locked: Bool<u8>
flag: RealmFlag<u8; mask>
name: CString<NUL>
address: CString<NUL>
population: Population
number_of_characters_on_realm: u8
category: RealmCategory<u8; numeric catalog>
realm_id: u8
if mask predicate(flag; SPECIFY_BUILD):
    version: Version
```

#### `TelemetryKey`

Definition: `wow_message_parser/wowm/login/cmd_auth_logon/proof_client.wowm:2–10`.

```text
unknown1: u16
unknown2: u32
unknown3: u8[4]
cd_key_proof: u8[20]
```

#### `Version`

Definition: `wow_message_parser/wowm/login/challenge_client_commons.wowm:30–37`.

```text
major: u8
minor: u8
patch: u8
build: u16
```
### World structures (111)

#### `AchievementDone`

Definition: `wow_message_parser/wowm/world/achievement/smsg_respond_inspect_achievements.wowm:17–22`.

```text
achievement: u32
time: PackedCalendarTime<u32>
```

#### `AchievementInProgress`

Definition: `wow_message_parser/wowm/world/achievement/smsg_respond_inspect_achievements.wowm:25–35`.

```text
achievement: u32
counter: PackedGuid
player: PackedGuid
timed_criteria_failed: Bool<u32>
progress_date: PackedCalendarTime<u32>
time_since_progress: u32
time_since_progress2: u32
```

#### `ActionButton`

Native `OnActionButtons` and AzerothCore `Player::SendActionButtons` carry
one raw packed u32 per record. This overrides the pinned wow_messages field
split; see [ORACLE-056-ACTION-BUTTONS-RAW-LAYOUT](KNOWN-ORACLE-BUGS.md#oracle-056-action-buttons-raw-layout).

```text
packed_data: u32
```

#### `Addon`

Definition: `wow_message_parser/wowm/world/login_logout/smsg_addon_info.wowm:64–78`.

```text
addon_type: u8
uses_crc: u8
uses_diffent_public_key: Bool<u8>
unknown1: u32
unknown2: u8
```

#### `ArenaTeamMember`

Definition: `wow_message_parser/wowm/world/arena/smsg_arena_team_roster.wowm:17–30`.

```text
guid: Guid<u64>
online: Bool<u8>
name: CString<NUL>
level: Level
class: Class<u8; numeric catalog>
games_played_this_week: u32
wins_this_week: u32
games_played_this_season: u32
wins_this_season: u32
personal_rating: u32
```

#### `AuctionEnchantment`

Definition: `wow_message_parser/wowm/world/auction/auction_common.wowm:20–26`.

```text
enchant_id: u32
enchant_duration: u32
enchant_charges: u32
```

#### `AuctionListItem`

Definition: `wow_message_parser/wowm/world/auction/auction_common.wowm:49–68`.

```text
id: u32
item: Item
enchantments: AuctionEnchantment[7]
item_random_property_id: u32
item_suffix_factor: u32
item_count: u32
item_charges: u32
item_flags: u32
item_owner: Guid<u64>
start_bid: u32
minimum_bid: u32
buyout_amount: u32
time_left: Milliseconds
highest_bidder: Guid<u64>
highest_bid: u32
```

#### `AuctionSort`

Definition: `wow_message_parser/wowm/world/auction/cmsg/cmsg_auction_list_items.wowm:16–21`.

```text
column: u8
reversed: u8
```

#### `Aura`

Definition: `wow_message_parser/wowm/world/social/smsg_party_member_stats.wowm:219–225`.

```text
aura: u32
unknown: u8
```

#### `AuraLog`

Definition: `wow_message_parser/wowm/world/spell/smsg_periodicauralog.wowm:956–992`.

```text
aura_type: AuraType<u32; numeric catalog>
if selector(aura_type; PERIODIC_DAMAGE, PERIODIC_DAMAGE_PERCENT):
    damage1: u32
    overkill_damage: u32
    school: SpellSchool<u8; numeric catalog>
    absorb1: u32
    resisted: u32
    critical1: Bool<u8>
else if selector(aura_type; PERIODIC_HEAL, OBS_MOD_HEALTH):
    damage2: u32
    over_damage: u32
    absorb2: u32
    critical2: Bool<u8>
else if selector(aura_type; OBS_MOD_POWER, PERIODIC_ENERGIZE):
    misc_value1: u32
    damage3: u32
else if selector(aura_type; PERIODIC_MANA_LEECH):
    misc_value2: u32
    damage4: u32
    gain_multiplier: f32 bits
```

#### `AuraUpdate`

Definition: `wow_message_parser/wowm/world/spell/smsg_aura_update_all.wowm:17–32`.

```text
visual_slot: u8
spell: Spell
flags: AuraFlag<u8; mask>
level: Level
aura_stack_count: u8
if mask predicate(flags; NOT_CASTER):
    caster: PackedGuid
if mask predicate(flags; DURATION):
    duration: u32
    time_left: u32
```

#### `BankTab`

Definition: `wow_message_parser/wowm/world/guild/msg_guild_permissions.wowm:9–14`.

```text
flags: u32
stacks_per_day: u32
```

#### `BattlegroundPlayerPosition`

Definition: `wow_message_parser/wowm/world/battleground/msg_battleground_player_positions.wowm:5–11`.

```text
player: Guid<u64>
position_x: f32 bits
position_y: f32 bits
```

#### `CalendarInvitee`

Definition: `wow_message_parser/wowm/world/calendar/cmsg_calendar_add_event.wowm:1–7`.

```text
guid: PackedGuid
status: u8
rank: u8
```

#### `CalendarMember`

Definition: `wow_message_parser/wowm/world/calendar/smsg_calendar_filter_guild.wowm:1–6`.

```text
member: PackedGuid
level: Level
```

#### `CalendarSendInvitee`

Definition: `wow_message_parser/wowm/world/calendar/smsg_calendar_send_event.wowm:1–12`.

```text
invitee: PackedGuid
level: Level
status: u8
rank: u8
guild_member: u8
invite_id: Guid<u64>
status_time: PackedCalendarTime<u32>
text: CString<NUL>
```

#### `ChannelMember`

Definition: `wow_message_parser/wowm/world/chat/smsg_channel_list.wowm:24–29`.

```text
guid: Guid<u64>
member_flags: ChannelMemberFlags<u8; mask>
```

#### `Character`

Definition: `wow_message_parser/wowm/world/character_screen/smsg_char_enum_3_3_5.wowm:8–33`.

```text
guid: Guid<u64>
name: CString<NUL>
race: Race<u8; numeric catalog>
class: Class<u8; numeric catalog>
gender: Gender<u8; numeric catalog>
skin: u8
face: u8
hair_style: u8
hair_color: u8
facial_hair: u8
level: Level
area: Area<u32; numeric catalog>
map: Map<u32; numeric catalog>
position: Vector3d
guild_id: u32
flags: u32
recustomization_flags: u32
first_login: Bool<u8>
pet_display_id: u32
pet_level: Level32
pet_family: CreatureFamily<u32; numeric catalog>
equipment: CharacterGear[23]
```

#### `CharacterGear`

Definition: `wow_message_parser/wowm/world/character_screen/smsg_char_enum_3_3_5.wowm:33–39`.

```text
equipment_display_id: u32
inventory_type: InventoryType<u8; numeric catalog>
enchantment: u32
```

#### `CooldownSpell`

Definition: `wow_message_parser/wowm/world/spell/smsg_initial_spells.wowm:12–21`.

```text
spell_id: u32
item_id: u16
spell_category: u16
cooldown: Milliseconds
category_cooldown: Milliseconds
```

#### `DamageInfo`

Definition: `wow_message_parser/wowm/world/combat/smsg_attackerstateupdate_3_3_5.wowm:41–49`.

```text
spell_school_mask: u32
damage_float: f32 bits
damage_uint: u32
```

#### `DispelledSpell`

Definition: `wow_message_parser/wowm/world/spell/smsg_spelldispellog.wowm:29–34`.

```text
spell: Spell
method: DispelMethod<u8; numeric catalog>
```

#### `EquipmentSet`

Definition: `wow_message_parser/wowm/world/item/cmsg_equipment_set_use.wowm:1–7`.

```text
item: Guid<u64>
source_bag: u8
source_slot: u8
```

#### `EquipmentSetListItem`

Definition: `wow_message_parser/wowm/world/item/smsg_equipment_set_list.wowm:1–8`.

```text
guid: Guid<u64>
name: CString<NUL>
icon_name: CString<NUL>
equipment: Guid<u64>[19]
```

#### `FactionInitializer`

Definition: `wow_message_parser/wowm/world/faction/smsg_initialize_factions.wowm:18–24`.

```text
flag: FactionFlag<u8; mask>
standing: u32
```

#### `FactionStanding`

Faulty reference definition: `wow_message_parser/wowm/world/faction/smsg_set_faction_standing.wowm:1–7`.
Reviewed correction: SPEC-050 and ORACLE-050 in KNOWN-ORACLE-BUGS.md.
Eight bytes per record, not six; list index is not a base faction ID.

```text
reputation_list_id: u32
standing_bits: u32; signed two's-complement earned offset, preserve all bits
```

#### `ForcedReaction`

Faulty reference definition: `wow_message_parser/wowm/world/faction/smsg_set_forced_reactions.wowm:1–6`.
Reviewed correction: SPEC-050 and ORACLE-050-FORCED in KNOWN-ORACLE-BUGS.md.
Eight bytes per record; identifier is a base Faction.dbc ID, not a list index.

```text
faction_id: u32
reputation_rank: u32
```

#### `GmSurveyQuestion`

Definition: `wow_message_parser/wowm/world/gamemaster/cmsg_gmsurvey_submit.wowm:3–14`.

```text
question_id: u32
answer: u8
comment: CString<NUL>
```

#### `GossipItem`

Definition: `wow_message_parser/wowm/world/gossip/smsg_gossip_message.wowm:27–40`.

```text
id: u32
item_icon: u8
coded: Bool<u8>
money_required: Gold
message: CString<NUL>
accept_text: CString<NUL>
```

#### `GroupListMember`

Definition: `wow_message_parser/wowm/world/social/smsg_group_list.wowm:67–77`.

```text
name: CString<NUL>
guid: Guid<u64>
is_online: Bool<u8>
group_id: u8
flags: u8
lfg_roles: u8
```

#### `GuildBankRights`

Definition: `wow_message_parser/wowm/world/guild/cmsg_guild_rank.wowm:9–14`.

```text
rights: u32
slots_per_day: u32
```

#### `GuildBankSlot`

Definition: `wow_message_parser/wowm/world/guild_bank/smsg_guild_bank_list.wowm:57–70`.

```text
slot: u8
item: Item
unknown1: u32
item_random_property_id: VariableItemRandomProperty
amount_of_items: u32
unknown2: u32
unknown3: u8
amount_of_sockets: u8; count/length for sockets
sockets: GuildBankSocket[amount_of_sockets]
```

#### `GuildBankSocket`

Definition: `wow_message_parser/wowm/world/guild_bank/smsg_guild_bank_list.wowm:22–27`.

```text
socket_index: u8
gem: u32
```

#### `GuildBankTab`

Definition: `wow_message_parser/wowm/world/guild_bank/smsg_guild_bank_list.wowm:15–20`.

```text
tab_name: CString<NUL>
tab_icon: CString<NUL>
```

#### `GuildLogEvent`

Definition: `wow_message_parser/wowm/world/queries/msg_guild_event_log_query.wowm:9–25`.

```text
event: GuildEvent<u8; numeric catalog>
player1: Guid<u64>
if selector(event; JOINED, LEFT):
    player2: Guid<u64>
else if selector(event; PROMOTION, DEMOTION):
    new_rank: u8
unix_time: u32
```

#### `GuildMember`

Definition: `wow_message_parser/wowm/world/guild/smsg_guild_roster.wowm:55–73`.

```text
guid: Guid<u64>
unknown: u32
status: GuildMemberStatus<u8; numeric catalog>
name: CString<NUL>
rank: u32
level: Level
class: Class<u8; numeric catalog>
gender: Gender<u8; numeric catalog>
area: Area<u32; numeric catalog>
if selector(status; OFFLINE):
    time_offline: f32 bits
public_note: CString<NUL>
officer_note: CString<NUL>
```

#### `GuildRights`

Definition: `wow_message_parser/wowm/world/guild/smsg_guild_roster.wowm:75–81`.

```text
rights: u32
money_per_day: Gold
bank_tab_rights: GuildBankRights[6]
```

#### `InitialSpell`

Definition: `wow_message_parser/wowm/world/spell/smsg_initial_spells.wowm:44–52`.

```text
spell_id: u32
unknown1: u16
```

#### `InspectTalent`

Definition: `wow_message_parser/wowm/world/spell/smsg_inspect_talent.wowm:16–21`.

```text
talent: Talent<u32; numeric catalog>
max_rank: u8
```

#### `InspectTalentGear`

Definition: `wow_message_parser/wowm/world/spell/smsg_inspect_talent.wowm:23–31`.

```text
item: Item
enchant_mask: EnchantMask
unknown1: u16
creator: PackedGuid
unknown2: u32
```

#### `InspectTalentSpec`

Definition: `wow_message_parser/wowm/world/spell/smsg_inspect_talent.wowm:9–14`.

```text
amount_of_talents: u8; count/length for talents
talents: InspectTalent[amount_of_talents]
```

#### `ItemDamageType`

Definition: `wow_message_parser/wowm/world/queries/smsg_item_query_single_response.wowm:82–89`.

```text
damage_minimum: f32 bits
damage_maximum: f32 bits
school: SpellSchool<u32; numeric catalog>
```

#### `ItemRefundExtra`

Definition: `wow_message_parser/wowm/world/item/smsg_item_refund_info_response.wowm:1–6`.

```text
item: Item
amount: u32
```

#### `ItemSocket`

Definition: `wow_message_parser/wowm/world/queries/smsg_item_query_single_response.wowm:582–588`.

```text
color: u32
content: u32
```

#### `ItemSpells`

Definition: `wow_message_parser/wowm/world/queries/smsg_item_query_single_response.wowm:69–80`.

```text
spell: Spell
spell_trigger: SpellTriggerType<u32; numeric catalog>
spell_charges: i32
spell_cooldown: i32
spell_category: u32
spell_category_cooldown: i32
```

#### `ItemStat`

Definition: `wow_message_parser/wowm/world/queries/smsg_item_query_single_response.wowm:574–580`.

```text
stat_type: u32
value: i32
```

#### `LfgAvailableDungeon`

Definition: `wow_message_parser/wowm/world/lfg/smsg_lfg_player_info.wowm:9–20`.

```text
dungeon_entry: u32
done: Bool<u8>
quest_reward: u32
xp_reward: u32
unknown1: u32
unknown2: u32
amount_of_rewards: u8; count/length for rewards
rewards: LfgQuestReward[amount_of_rewards]
```

#### `LfgJoinLockedDungeon`

Definition: `wow_message_parser/wowm/world/lfg/smsg_lfg_join_result.wowm:17–22`.

```text
dungeon_entry: u32
reason: u32
```

#### `LfgJoinPlayer`

Definition: `wow_message_parser/wowm/world/lfg/smsg_lfg_join_result.wowm:9–15`.

```text
player: Guid<u64>
amount_of_locked_dungeons: u32; count/length for locked_dungeons
locked_dungeons: LfgJoinLockedDungeon[amount_of_locked_dungeons]
```

#### `LfgListGroup`

Definition: `wow_message_parser/wowm/world/lfg/smsg_update_lfg_list.wowm:33–47`.

```text
group: Guid<u64>
flags: LfgUpdateFlag<u32; mask>
if mask predicate(flags; COMMENT):
    comment: CString<NUL>
if mask predicate(flags; ROLES):
    roles: u8[3]
instance: Guid<u64>
encounter_mask: u32
```

#### `LfgListPlayer`

Definition: `wow_message_parser/wowm/world/lfg/smsg_update_lfg_list.wowm:49–105`.

```text
player: Guid<u64>
flags: LfgUpdateFlag<u32; mask>
if mask predicate(flags; CHARACTER_INFO):
    level: Level
    class: Class<u8; numeric catalog>
    race: Race<u8; numeric catalog>
    talents0: u8
    talents1: u8
    talents2: u8
    armor: u32
    spell_damage: u32
    spell_heal: u32
    crit_rating_melee: u32
    crit_rating_ranged: u32
    crit_rating_spell: u32
    mana_per_5_seconds: f32 bits
    mana_per_5_seconds_combat: f32 bits
    attack_power: u32
    agility: u32
    health: u32
    mana: u32
    online: Bool<u32>
    average_item_level: u32
    defense_skill: u32
    dodge_rating: u32
    block_rating: u32
    parry_rating: u32
    haste_rating: u32
    expertise_rating: u32
if mask predicate(flags; COMMENT):
    comment: CString<NUL>
if mask predicate(flags; GROUP_LEADER):
    is_looking_for_more: Bool<u8>
if mask predicate(flags; GROUP_GUID):
    group: Guid<u64>
if mask predicate(flags; ROLES):
    roles: u8
if mask predicate(flags; AREA):
    area: Area<u32; numeric catalog>
if mask predicate(flags; STATUS):
    unknown1: u8
instance: Guid<u64>
encounter_mask: u32
```

#### `LfgPartyInfo`

Definition: `wow_message_parser/wowm/world/lfg/smsg_lfg_party_info.wowm:1–7`.

```text
player: Guid<u64>
amount_of_dungeons: u32; count/length for dungeons
dungeons: LfgJoinLockedDungeon[amount_of_dungeons]
```

#### `LfgProposal`

Definition: `wow_message_parser/wowm/world/lfg/smsg_lfg_proposal_update.wowm:13–22`.

```text
role_mask: u32
is_current_player: u8
in_dungeon: u8
in_same_group: u8
has_answered: u8
has_accepted: u8
```

#### `LfgQuestReward`

Definition: `wow_message_parser/wowm/world/lfg/smsg_lfg_player_info.wowm:1–7`.

```text
item: Item
display_id: u32
amount_of_rewards: u32
```

#### `LfgRole`

Definition: `wow_message_parser/wowm/world/lfg/smsg_lfg_role_check_update.wowm:13–20`.

```text
guid: Guid<u64>
ready: Bool<u8>
roles: u32
level: Level
```

#### `ListInventoryItem`

Definition: `wow_message_parser/wowm/world/item/smsg_list_inventory.wowm:14–26`.

```text
item_stack_count: u32
item: Item
item_display_id: u32
max_items: u32
price: Gold
max_durability: u32
durability: u32
extended_cost: u32
```

#### `LootItem`

Definition: `wow_message_parser/wowm/world/loot/smsg_loot_response.wowm:73–83`.

```text
index: u8
item: Item
count: u32
display_id: u32
random_suffix: u32
random_property: i32
ty: LootSlotType<u8; numeric catalog>
```

#### `Mail`

Definition: `wow_message_parser/wowm/world/mail/smsg_mail_list_result.wowm:117–149`.

```text
size: u16; self-size coverage requires review
message_id: u32
message_type: MailType<u8; numeric catalog>
if selector(message_type; NORMAL):
    sender: Guid<u64>
else if selector(message_type; CREATURE, GAMEOBJECT):
    sender_id: u32
else if selector(message_type; AUCTION):
    auction_id: u32
else if selector(message_type; ITEM):
    item: Item
cash_on_delivery: Gold
unknown: u32
stationery: u32
money: Gold
flags: u32
expiration_time: f32 bits
mail_template_id: u32
subject: CString<NUL>
message: CString<NUL>
amount_of_items: u8; count/length for items
items: MailListItem[amount_of_items]
```

#### `MailItem`

Definition: `wow_message_parser/wowm/world/mail/cmsg_send_mail.wowm:21–26`.

```text
item: Guid<u64>
slot: u8
```

#### `MailListItem`

Definition: `wow_message_parser/wowm/world/mail/smsg_mail_list_result.wowm:151–165`.

```text
item_index: u8
low_guid: u32
item: Item
enchants: MailListItemEnchant[7]
item_random_property_id: u32
item_suffix_factor: u32
item_amount: u8
charges: u32
max_durability: u32
durability: u32
unknown: u8
```

#### `MailListItemEnchant`

Definition: `wow_message_parser/wowm/world/mail/smsg_mail_list_result.wowm:102–108`.

```text
charges: u32
duration: u32
enchant_id: u32
```

#### `MiniMoveMessage`

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_multiple_moves.wowm:11–18`.

```text
size: u8; self-size coverage requires review
opcode: MiniMoveOpcode<u16; numeric catalog>
guid: PackedGuid
movement_counter: u32
```

#### `MoneyLogItem`

Definition: `wow_message_parser/wowm/world/queries/msg_guild_bank_log_query.wowm:22–29`.

```text
action: u8
player: Guid<u64>
entry: u32
timestamp: u32
```

#### `MonsterMoveData`

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_monster_move.wowm:31–49`.
Corrected in the pinned fork; SPEC-021 owns independent byte/regression evidence.
Only non-STOP monster moves carry this record. Flag tests below are explicit
any-bit tests, not the generator's expanded else-enumerator lists.

```text
spline_flags: u32; preserve raw mask
if (spline_flags & 0x00200000) != 0: # ANIMATION, not ENTER_CYCLE
    animation_id: u8
    animation_start_time: u32
duration: u32
if (spline_flags & 0x00000800) != 0: # PARABOLIC, independent of animation
    vertical_acceleration: f32 bits
    effect_start_time: u32
if (spline_flags & (0x00002000 | 0x00040000)) != 0: # FLYING or CATMULLROM
    count: u32
    nodes: Vector3d[count] # FullMonsterMoveSpline
else:
    count: u32
    if count != 0:
        destination: Vector3d
        midpoint_offsets: signed-quarter-unit-packed-u32[count - 1]
    # native zero-count packed-path behavior unresolved; not admitted by this candidate
```

#### `MovementBlock`

Definition: `wow_message_parser/wowm/world/gameobject/smsg_update_object_3_3_5.wowm:72–172`.

```text
update_flag: UpdateFlag<u16; mask>
if mask predicate(update_flag; LIVING):
    flags: MovementFlags<u48; mask>
    timestamp: u32
    position: Vector4d
    if mask predicate(flags; ON_TRANSPORT_AND_INTERPOLATED_MOVEMENT):
        transport_info: TransportInfo
        transport_time: u32
    else if mask predicate(flags; ON_TRANSPORT):
        transport: TransportInfo
    if mask predicate(flags; SWIMMING):
        pitch1: f32 bits
    else if mask predicate(flags; FLYING):
        pitch2: f32 bits
    else if mask predicate(flags; ALWAYS_ALLOW_PITCHING):
        pitch3: f32 bits
    fall_time: f32 bits
    if mask predicate(flags; FALLING):
        z_speed: f32 bits
        cos_angle: f32 bits
        sin_angle: f32 bits
        xy_speed: f32 bits
    if mask predicate(flags; SPLINE_ELEVATION):
        spline_elevation: f32 bits
    walking_speed: f32 bits
    running_speed: f32 bits
    backwards_running_speed: f32 bits
    swimming_speed: f32 bits
    backwards_swimming_speed: f32 bits
    flight_speed: f32 bits
    backwards_flight_speed: f32 bits
    turn_rate: f32 bits
    pitch_rate: f32 bits
    if mask predicate(flags; SPLINE_ENABLED):
        spline_flags: SplineFlag<u32; mask>
        if mask predicate(spline_flags; FINAL_ANGLE):
            angle: f32 bits
        else if mask predicate(spline_flags; FINAL_TARGET):
            target: u64
        else if mask predicate(spline_flags; FINAL_POINT):
            spline_final_point: Vector3d
        time_passed: u32
        duration: u32
        id: u32
        duration_mod: f32 bits
        duration_mod_next: f32 bits
        vertical_acceleration: f32 bits
        effect_start_time_bits: u32; corrected raw integer word, AzerothCore i32 milliseconds; ORACLE-026-EFFECT-TIME
        amount_of_nodes: u32; count/length for nodes
        nodes: Vector3d[amount_of_nodes]
        mode: u8
        final_node: Vector3d
else if mask predicate(update_flag; POSITION):
    transport_guid: PackedGuid
    position1: Vector3d
    transport_offset: Vector4d
else if mask predicate(update_flag; HAS_POSITION):
    position2: Vector4d
if mask predicate(update_flag; HIGH_GUID):
    unknown0: u32
if mask predicate(update_flag; LOW_GUID):
    unknown1: u32
if mask predicate(update_flag; HAS_ATTACKING_TARGET):
    guid: PackedGuid
if mask predicate(update_flag; TRANSPORT):
    transport_progress_in_ms: u32
if mask predicate(update_flag; VEHICLE):
    vehicle_id: u32
    vehicle_orientation: f32 bits
if mask predicate(update_flag; ROTATION):
    packed_local_rotation: u64
```

#### `MovementInfo`

Implemented corrected contract: [SPEC-018](implemented/SPEC-018-movement-info.md),
`world::movement::info`. Reference definition
`wow_message_parser/wowm/world/movement/common_movement_3_3_5.wowm:78–110`
is superseded by native physical masks, integer fall time and unnamed jump slots.

```text
flags: u32 mask
extra_flags: u16 mask
timestamp: u32
position: Vector4 (F32Bits)
if flags ON_TRANSPORT:
    transport_guid: packed Guid
    transport_position: Vector4 (F32Bits)
    transport_time: u32
    seat: raw u8
    if extra_flags INTERPOLATED_MOVEMENT:
        transport_time2: u32
if flags SWIMMING or flags FLYING or extra_flags ALWAYS_ALLOW_PITCHING:
    pitch: F32Bits (exactly one)
fall_time: raw u32
if flags FALLING:
    z_speed: F32Bits
    slot_a: F32Bits (no sine/cosine claim)
    slot_b: F32Bits (no sine/cosine claim)
    xy_speed: F32Bits
if flags SPLINE_ELEVATION:
    spline_elevation: F32Bits
```

#### `NpcTextUpdate`

Definition: `wow_message_parser/wowm/world/gossip/smsg_npc_text_update.wowm:1–8`.

```text
probability: f32 bits
texts: CString<NUL>[2]
language: Language<u8; numeric catalog>
emotes: NpcTextUpdateEmote[3]
```

#### `NpcTextUpdateEmote`

Definition: `wow_message_parser/wowm/world/common.wowm:825–830`.

```text
delay: u32
emote: u32
```

#### `Object`

Definition: `wow_message_parser/wowm/world/gameobject/smsg_update_object_3_3_5.wowm:172–195`.

```text
update_type: UpdateType<u8; numeric catalog>
if selector(update_type; VALUES):
    guid1: PackedGuid
    mask1: UpdateMask
else if selector(update_type; MOVEMENT):
    guid2: PackedGuid
    movement_status: MovementUpdateStatus
else if selector(update_type; CREATE_OBJECT, CREATE_OBJECT2):
    guid3: PackedGuid
    object_type: ObjectType<u8; numeric catalog>
    movement2: MovementBlock
    mask2: UpdateMask
else if selector(update_type; OUT_OF_RANGE_OBJECTS, NEAR_OBJECTS):
    count: u32; count/length for guids
    guids: PackedGuid[count]
```

`MovementUpdateStatus` is specific to selector 1: `MovementInfo`, the nine
speed/rate f32-bit words, and create-spline state when MovementFlags contains
SPLINE_ENABLED. It does not begin with `UpdateFlag` and has no create-record
UpdateFlag tails. The source `MovementBlock` remains the selector-2/3 create
layout. Its POSITION branch is also corrected by native evidence: packed GUID +
eight f32-bit words (32 bytes after GUID), not the candidate Vector3+Vector4
(28 bytes) in wowm. For create records, keep bits 0x0008 and 0x0010 and their
conditional u32 words raw; the pinned wowm and AzerothCore labels conflict.
See [SPEC-026 native evidence](../tests/fixtures/spec_026/native-cases.md) and
[ORACLE-026-POSITION](KNOWN-ORACLE-BUGS.md#oracle-026-position-create-object-position-body-is-eight-float-words).

#### `PendingAuctionSale`

Definition: `wow_message_parser/wowm/world/auction/smsg/smsg_auction_list_pending_sales.wowm:1–13`.

```text
string1: CString<NUL>
string2: CString<NUL>
unknown1: u32
unknown2: u32
time_left: f32 bits
```

#### `PetAction`

For `CMSG_PET_ACTION` (`0x0175`), preserve complete u32. AzerothCore
`Entities/Unit/CharmInfo.h:31–33` extracts low 24 action bits and high 8
state bits; native client sender writes the entire word unchanged. Accessors
expose both portions without enum/catalog validation or discarding unknown bits.

```text
raw_bits: u32
  action_id: raw bits 0..23
  state_bits: raw bits 24..31
```

#### `PetSpellCooldown`

Native/Wrath record for `SMSG_PET_SPELLS` is 14 bytes. Preserve duration and
sentinel bits without interpreting gameplay meaning; see the
[build-12340 pet review](../docs/evidence/spec-049-review.md#direction-contracts-and-source-comparison).

```text
spell_id: raw u32
category: raw u16
cooldown: raw u32
category_cooldown: raw u32
```

#### `PetitionShowlist`

Definition: `wow_message_parser/wowm/world/guild/smsg_petition_showlist.wowm:1–15`.

```text
index: u32
charter_entry: u32
charter_display_id: u32
guild_charter_cost: u32
unknown1: u32
signatures_required: u32
```

#### `PetitionSignature`

Definition: `wow_message_parser/wowm/world/guild/smsg_petition_show_signatures.wowm:3–8`.

```text
signer: Guid<u64>
unknown1: u32
```

#### `PreviewTalent`

Definition: `wow_message_parser/wowm/world/spell/cmsg_learn_preview_talents.wowm:1–6`.

```text
talent: Talent<u32; numeric catalog>
rank: u32
```

#### `QuestDetailsEmote`

Definition: `wow_message_parser/wowm/world/quest/smsg_questgiver_quest_details.wowm:1–6`.

```text
emote: u32
emote_delay: Milliseconds
```

#### `QuestGiverReward`

Definition: `wow_message_parser/wowm/world/quest/smsg_questgiver_quest_details.wowm:52–58`.

```text
item: Item
item_count: u32
display_id: u32
```

#### `QuestGiverStatusReport`

Definition: `wow_message_parser/wowm/world/quest/smsg_questgiver_status_multiple.wowm:1–6`.

```text
npc: Guid<u64>
dialog_status: QuestGiverStatus<u8; numeric catalog>
```

#### `QuestItem`

Definition: `wow_message_parser/wowm/world/common.wowm:813–823`.

```text
quest_id: u32
quest_icon: u32
level: Level32
flags: u32
repeatable: Bool<u8>
title: CString<NUL>
```

#### `QuestItemRequirement`

Definition: `wow_message_parser/wowm/world/quest/smsg_questgiver_request_item.wowm:1–7`.

```text
item: Item
item_count: u32
item_display_id: u32
```

#### `QuestItemReward`

Definition: `wow_message_parser/wowm/world/quest/quest_common.wowm:134–139`.

```text
item: Item
item_count: u32
```

#### `QuestObjective`

Definition: `wow_message_parser/wowm/world/quest/smsg_quest_query_response.wowm:1–9`.

```text
creature_id: u32
kill_count: u32
required_item_id: u32
required_item_count: u32
```

#### `QuestPoi`

Definition: `wow_message_parser/wowm/world/quest/smsg_quest_poi_query_response.wowm:16–28`.

```text
id: u32
objective_id: u32
map: Map<u32; numeric catalog>
area: Area<u32; numeric catalog>
floor_id: u32
unknown1: u32
unknown2: u32
amount_of_points: u32; count/length for points
points: Vector2dUnsigned[amount_of_points]
```

#### `QuestPoiList`

Definition: `wow_message_parser/wowm/world/quest/smsg_quest_poi_query_response.wowm:1–7`.

```text
quest_id: u32
amount_of_pois: u32; count/length for pois
pois: QuestPoi[amount_of_pois]
```

#### `RaidInfo`

Definition: `wow_message_parser/wowm/world/raid/smsg_raid_instance_info.wowm:26–36`.

```text
map: Map<u32; numeric catalog>
difficulty: DungeonDifficulty<u32; numeric catalog>
instance_id: u64
expired: Bool<u8>
extended: Bool<u8>
time_until_reset: u32
```

#### `RaidTargetUpdate`

Definition: `wow_message_parser/wowm/world/raid/raid_target.wowm:21–26`.

```text
index: RaidTargetIndex<u8; numeric catalog>
guid: Guid<u64>
```

#### `ReceivedMail`

Definition: `wow_message_parser/wowm/world/queries/msg_query_next_mail_time_server.wowm:25–35`.

```text
sender: Guid<u64>
auction_house: AuctionHouse<u32; numeric catalog>
message_type: MailMessageType<u32; numeric catalog>
stationery: u32
time: f32 bits
```

#### `Relation`

Definition: `wow_message_parser/wowm/world/social/smsg_contact_list.wowm:21–36`.

```text
guid: Guid<u64>
relation_mask: RelationType<u32; mask>
note: CString<NUL>
if mask predicate(relation_mask; FRIEND):
    status: FriendStatus<u8; numeric catalog>
    if selector(status; ONLINE):
        area: Area<u32; numeric catalog>
        level: Level32
        class: Class<u32; numeric catalog>
```

#### `ResyncRune`

Definition: `wow_message_parser/wowm/world/spell/smsg_resync_runes.wowm:1–6`.

```text
current_rune: u8
rune_cooldown: u8
```

#### `SendCalendarEvent`

Definition: `wow_message_parser/wowm/world/calendar/smsg_calendar_send_calendar.wowm:12–22`.

```text
event_id: Guid<u64>
title: CString<NUL>
event_type: u32
event_time: PackedCalendarTime<u32>
flags: u32
dungeon_id: u32
creator: PackedGuid
```

#### `SendCalendarHoliday`

Definition: `wow_message_parser/wowm/world/calendar/smsg_calendar_send_calendar.wowm:41–53`.

```text
holiday_id: u32
region: u32
looping: u32
priority: u32
calendar_filter_type: u32
holiday_days: u32[26]
durations: u32[10]
flags: u32[10]
texture_file_name: CString<NUL>
```

#### `SendCalendarInstance`

Definition: `wow_message_parser/wowm/world/calendar/smsg_calendar_send_calendar.wowm:24–31`.

```text
map: Map<u32; numeric catalog>
difficulty: u32
reset_time: u32
instance_id: Guid<u64>
```

#### `SendCalendarInvite`

Definition: `wow_message_parser/wowm/world/calendar/smsg_calendar_send_calendar.wowm:1–10`.

```text
event_id: Guid<u64>
invite_id: Guid<u64>
status: u8
rank: u8
is_guild_event: Bool<u8>
creator: PackedGuid
```

#### `SendCalendarResetTime`

Definition: `wow_message_parser/wowm/world/calendar/smsg_calendar_send_calendar.wowm:33–39`.

```text
map: Map<u32; numeric catalog>
period: u32
time_offset: u32
```

#### `SpellCastTargets`

Definition: `wow_message_parser/wowm/world/common.wowm:206–242`.

```text
target_flags: SpellCastTargetFlags<u32; mask>
if mask predicate(target_flags; UNIT):
    unit_target: PackedGuid
else if mask predicate(target_flags; UNIT_MINIPET):
    minipet_target: PackedGuid
else if mask predicate(target_flags; GAMEOBJECT):
    gameobject_target: PackedGuid
else if mask predicate(target_flags; CORPSE_ENEMY):
    enemy_corpse_target: PackedGuid
else if mask predicate(target_flags; CORPSE_ALLY):
    ally_corpse_target: PackedGuid
if mask predicate(target_flags; ITEM):
    item_target: PackedGuid
else if mask predicate(target_flags; TRADE_ITEM):
    trade_item_target: PackedGuid
if mask predicate(target_flags; SOURCE_LOCATION):
    source: Vector3d
if mask predicate(target_flags; DEST_LOCATION):
    destination: Vector3d
if mask predicate(target_flags; STRING):
    target_string: CString<NUL>
```

#### `SpellCooldownStatus`

Definition: `wow_message_parser/wowm/world/spell/smsg_spell_cooldown.wowm:1–6`.

```text
id: Spell
cooldown_time: Milliseconds
```

#### `SpellLog`

Definition: `wow_message_parser/wowm/world/spell/smsg_spelllogexecute.wowm:602–651`.

```text
effect: SpellEffect<u32; numeric catalog>
amount_of_logs: u32; reference constant 1
if selector(effect; POWER_DRAIN):
    target1: PackedGuid
    amount: u32
    power: Power<u32; numeric catalog>
    multiplier: f32 bits
else if selector(effect; ADD_EXTRA_ATTACKS):
    target4: PackedGuid
    extra_attacks: u32
else if selector(effect; INTERRUPT_CAST):
    target5: PackedGuid
    interrupted_spell: Spell
else if selector(effect; DURABILITY_DAMAGE):
    target6: PackedGuid
    item_to_damage: Item
    unknown5: u32
else if selector(effect; OPEN_LOCK, OPEN_LOCK_ITEM):
    lock_target: PackedGuid
else if selector(effect; CREATE_ITEM, CREATE_ITEM2):
    item: Item
else if selector(effect; SUMMON, TRANS_DOOR, SUMMON_PET, SUMMON_OBJECT_WILD, CREATE_HOUSE, DUEL, SUMMON_OBJECT_SLOT1, SUMMON_OBJECT_SLOT2, SUMMON_OBJECT_SLOT3, SUMMON_OBJECT_SLOT4):
    summon_target: PackedGuid
else if selector(effect; FEED_PET):
    pet_feed_guid: PackedGuid
else if selector(effect; DISMISS_PET):
    pet_dismiss_guid: PackedGuid
else if selector(effect; RESURRECT, RESURRECT_NEW):
    resurrect_guid: PackedGuid
```

#### `SpellLogMiss`

Definition: `wow_message_parser/wowm/world/spell/smsg_spelllogmiss.wowm:1–6`.

```text
target: Guid<u64>
miss_info: SpellMissInfo<u8; numeric catalog>
```

#### `SpellMiss`

Definition: `wow_message_parser/wowm/world/spell/spell_common_3_3_5.wowm:44–52`.

```text
target: Guid<u64>
miss_info: SpellMissInfo<u8; numeric catalog>
if selector(miss_info; REFLECT):
    reflect_result: u8
```

#### `SpellSteal`

Definition: `wow_message_parser/wowm/world/spell/smsg_spellsteallog.wowm:8–13`.

```text
spell: Spell
action: SpellStealAction<u8; numeric catalog>
```

#### `StabledPet`

Native build-12340 reader: `CGStableInfo__OnStableList` at
`0x005A11A0..0x005A132D`; matching AzerothCore writer:
`Handlers/NPCHandler.cpp:355–415`. Pinned wowm declaration
`world/pet/msg_list_stabled_pets_server.wowm:3–13` contains an extra
`loyalty: u32` not read by native or written by AzerothCore; see
[ORACLE-049-STABLED-PET-LOYALTY](KNOWN-ORACLE-BUGS.md#oracle-049-stabled-pet-loyalty-wowm-inserts-non-native-u32).

```text
pet_number: u32
entry: u32
level: u32
name: StablePetName = CString; raw bytes; no codec-local length cap; body and required suffix bound scan
slot: u8
```

The public `StabledPet` fields are independently public; `StablePetName` keeps
raw CString bytes without a codec-local length cap. Native
`CGStableInfo__OnStableList` has an 80-byte destination; when filled, its helper
skips the next byte without checking NUL and continues to the state field. An
80-byte name followed by NUL is therefore consumed. Behavior beyond that
buffer is not claimed as CString-equivalent. See
[ORACLE-049-STABLED-PET-NAME-CAPACITY](KNOWN-ORACLE-BUGS.md#oracle-049-stabled-pet-name-capacity-full-native-name-buffer-does-not-validate-skipped-byte).

#### `TalentInfoSpec`

Definition: `wow_message_parser/wowm/world/spell/smsg_talents_info.wowm:8–15`.

```text
amount_of_talents: u8; count/length for talents
talents: InspectTalent[amount_of_talents]
amount_of_glyphs: u8; count/length for glyphs
glyphs: u16[amount_of_glyphs]
```

#### `ThreatUpdateUnit`

Definition: `wow_message_parser/wowm/world/threat/smsg_highest_threat_update.wowm:1–6`.

```text
unit: PackedGuid
threat: u32
```

#### `TradeSlot`

Definition: `wow_message_parser/wowm/world/trade/smsg_trade_status_extended.wowm:40–59`.

```text
trade_slot_number: u8
item: Item
display_id: u32
stack_count: u32
wrapped: Bool<u32>
gift_wrapper: Guid<u64>
enchantment: u32
enchantments_slots: u32[3]
item_creator: Guid<u64>
spell_charges: u32
item_suffix_factor: u32
item_random_properties_id: u32
lock_id: u32
max_durability: u32
durability: u32
```

#### `TrainerSpell`

Definition: `wow_message_parser/wowm/world/spell/smsg_trainer_list.wowm:9–26`.

```text
spell: Spell
state: TrainerSpellState<u8; numeric catalog>
spell_cost: u32
talent_point_cost: u32
first_rank: u32
required_level: u8
required_skill: Skill<u32; numeric catalog>
required_skill_value: u32
required_spells: u32[3]
```

#### `TransportInfo`

Definition: `wow_message_parser/wowm/world/movement/common_movement_3_3_5.wowm:3–10`.

```text
guid: PackedGuid
position: Vector4d
timestamp: u32
seat: u8
```

#### `Vector2d`

Definition: `wow_message_parser/wowm/world/vector.wowm:17–21`.

```text
x: f32 bits
y: f32 bits
```

#### `Vector2dUnsigned`

Definition: `wow_message_parser/wowm/world/quest/smsg_quest_poi_query_response.wowm:9–14`.

```text
x: u32
y: u32
```

#### `Vector3d`

Definition: `wow_message_parser/wowm/world/vector.wowm:11–17`.

```text
x: f32 bits
y: f32 bits
z: f32 bits
```

#### `Vector4d`

Definition: `wow_message_parser/wowm/world/vector.wowm:4–11`.

```text
x: f32 bits
y: f32 bits
z: f32 bits
orientation: f32 bits
```

#### `WhoPlayer`

Definition: `wow_message_parser/wowm/world/social/smsg_who.wowm:12–22`.

```text
name: CString<NUL>
guild: CString<NUL>
level: Level32
class: Class<u8; numeric catalog>
race: Race<u8; numeric catalog>
gender: Gender<u8; numeric catalog>
area: Area<u32; numeric catalog>
```

#### `WorldState`

Definition: `wow_message_parser/wowm/world/world/world_common.wowm:3–8`.

```text
state: u32
value: u32
```

## Login enum and flag catalogs

Integer width is the declaration baseline; a message may explicitly widen it.
Catalog values that do not select layout must not become closed validity
checks. Flags preserve raw unknown bits; layout selectors need an explicit
unknown-case rule. Table counts are reference enumerators, not completeness
proof for DBC-driven identifiers. Definitions and names stay hand-maintained.

| Type | Kind | Declared word | Reference entries | Definition locator |
| --- | --- | --- | --- | --- |
| `AccountFlag` | Flag | `u32` | 3 | `wow_message_parser/wowm/login/cmd_auth_logon/proof_server.wowm:26–32` |
| `Locale` | Enum | `u32` | 14 | `wow_message_parser/wowm/login/challenge_client_commons.wowm:13–30` |
| `LoginResult` | Enum | `u8` | 17 | `wow_message_parser/wowm/login/common.wowm:50–70` |
| `Os` | Enum | `u32` | 2 | `wow_message_parser/wowm/login/challenge_client_commons.wowm:3–8` |
| `Platform` | Enum | `u32` | 2 | `wow_message_parser/wowm/login/challenge_client_commons.wowm:8–13` |
| `ProtocolVersion` | Enum | `u8` | 6 | `wow_message_parser/wowm/login/cmd_auth_logon/challenge_client.wowm:3–19` |
| `RealmCategory` | Enum | `u8` | 5 | `wow_message_parser/wowm/login/cmd_realm/server.wowm:34–42` |
| `RealmFlag` | Flag | `u8` | 7 | `wow_message_parser/wowm/login/cmd_realm/server.wowm:22–32` |
| `RealmType` | Enum | `u8` | 4 | `wow_message_parser/wowm/login/cmd_realm/server.wowm:2–9` |
| `SecurityFlag` | Flag | `u8` | 4 | `wow_message_parser/wowm/login/common.wowm:18–27` |

### Named flag-bit candidates

- `AccountFlag`: `GM=0x000001; TRIAL=0x000008; PROPASS=0x800000`.
- `RealmFlag`: `NONE=0x00; INVALID=0x01; OFFLINE=0x02; SPECIFY_BUILD=0x04; FORCE_BLUE_RECOMMENDED=0x20; FORCE_GREEN_RECOMMENDED=0x40; FORCE_RED_FULL=0x80`.
- `SecurityFlag`: `NONE=0x00; PIN=0x01; MATRIX_CARD=0x02; AUTHENTICATOR=0x04`.

## World enum and flag catalogs

Integer width is the declaration baseline; a message may explicitly widen it.
Catalog values that do not select layout must not become closed validity
checks. Flags preserve raw unknown bits; layout selectors need an explicit
unknown-case rule. Table counts are reference enumerators, not completeness
proof for DBC-driven identifiers. Definitions and names stay hand-maintained.

| Type | Kind | Declared word | Reference entries | Definition locator |
| --- | --- | --- | --- | --- |
| `AchievementNameLinkType` | Enum | `u8` | 2 | `wow_message_parser/wowm/world/achievement/smsg_server_first_achievement.wowm:1–6` |
| `ActionBarBehavior` | Enum | `u8` | 3 | `wow_message_parser/wowm/world/login_logout/smsg_action_buttons.wowm:21–27` |
| `ActivateTaxiReply` | Enum | `u32` | 13 | `wow_message_parser/wowm/world/movement/smsg/smsg_activatetaxireply.wowm:3–19` |
| `AiReaction` | Enum | `u32` | 5 | `wow_message_parser/wowm/world/combat/smsg_ai_reaction.wowm:3–16` |
| `AllowedClass` | Flag | `u32` | 11 | `wow_message_parser/wowm/world/enums/allowed_races.wowm:88–103` |
| `AllowedRace` | Flag | `u32` | 22 | `wow_message_parser/wowm/world/enums/allowed_races.wowm:44–70` |
| `Area` | Enum | `u32` | 2308 | `wow_message_parser/wowm/world/enums/area.wowm:8187–15113` |
| `ArenaFaction` | Enum | `u8` | 2 | `wow_message_parser/wowm/world/battleground/smsg_battlefield_status.wowm:80–85` |
| `ArenaTeamCommand` | Enum | `u32` | 4 | `wow_message_parser/wowm/world/arena/smsg_arena_team_command_result.wowm:22–29` |
| `ArenaTeamCommandError` | Enum | `u32` | 15 | `wow_message_parser/wowm/world/arena/smsg_arena_team_command_result.wowm:1–20` |
| `ArenaTeamEvent` | Enum | `u8` | 6 | `wow_message_parser/wowm/world/arena/smsg_arena_team_event.wowm:1–16` |
| `ArenaTeamRole` | Enum | `u8` | 2 | `wow_message_parser/wowm/world/arena/smsg_arena_team_roster.wowm:10–15` |
| `ArenaType` | Enum | `u8` | 4 | `wow_message_parser/wowm/world/battleground/smsg_battlefield_status.wowm:71–78` |
| `AuctionCommandAction` | Enum | `u32` | 3 | `wow_message_parser/wowm/world/auction/smsg/smsg_auction_command_result.wowm:1–10` |
| `AuctionCommandResult` | Enum | `u32` | 9 | `wow_message_parser/wowm/world/auction/smsg/smsg_auction_command_result.wowm:12–33` |
| `AuctionCommandResultTwo` | Enum | `u32` | 9 | `wow_message_parser/wowm/world/auction/smsg/smsg_auction_command_result.wowm:64–85` |
| `AuctionHouse` | Enum | `u32` | 7 | `wow_message_parser/wowm/world/auction/smsg/smsg_auction_bidder_notification.wowm:1–11` |
| `AuraFlag` | Flag | `u8` | 10 | `wow_message_parser/wowm/world/spell/smsg_aura_update_all.wowm:1–15` |
| `AuraMod` | Enum | `u32` | 317 | `wow_message_parser/wowm/world/external/external_spell_3_3_5.wowm:3–323` |
| `AuraType` | Enum | `u32` | 317 | `wow_message_parser/wowm/world/spell/smsg_periodicauralog.wowm:610–954` |
| `BagFamily` | Flag | `u32` | 16 | `wow_message_parser/wowm/world/queries/smsg_item_query_single_response.wowm:590–610` |
| `BankSwapSource` | Enum | `u8` | 2 | `wow_message_parser/wowm/world/guild_bank/cmsg_guild_bank_swap_items.wowm:1–6` |
| `BankSwapStoreMode` | Enum | `u8` | 2 | `wow_message_parser/wowm/world/guild_bank/cmsg_guild_bank_swap_items.wowm:8–13` |
| `BarberShopResult` | Enum | `u8` | 4 | `wow_message_parser/wowm/world/character_screen/smsg_barber_shop_result.wowm:1–8` |
| `BattlefieldListLocation` | Enum | `u8` | 2 | `wow_message_parser/wowm/world/battleground/cmsg_battlefield_list.wowm:7–14` |
| `BattlefieldPortAction` | Enum | `u8` | 2 | `wow_message_parser/wowm/world/battleground/cmsg_battlefield_port.wowm:1–6` |
| `BattlegroundType` | Enum | `u32` | 14 | `wow_message_parser/wowm/world/battleground/smsg_battlefield_list.wowm:51–68` |
| `BgTypeId` | Enum | `u32` | 14 | `wow_message_parser/wowm/world/social/smsg_group_joined_battleground.wowm:54–76` |
| `BillingPlanFlags` | Flag | `u8` | 9 | `wow_message_parser/wowm/world/character_screen/smsg_auth_response.wowm:66–79` |
| `Bonding` | Enum | `u8` | 6 | `wow_message_parser/wowm/world/enums/bonding.wowm:1–22` |
| `BuyBankSlotResult` | Enum | `u32` | 4 | `wow_message_parser/wowm/world/item/smsg_buy_bank_slot_result.wowm:3–10` |
| `BuyResult` | Enum | `u8` | 9 | `wow_message_parser/wowm/world/item/smsg_buy_failed.wowm:3–15` |
| `BuybackSlot` | Enum | `u32` | 12 | `wow_message_parser/wowm/world/item/cmsg_buyback_item.wowm:19–34` |
| `CalendarModeratorRank` | Enum | `u8` | 3 | `wow_message_parser/wowm/world/calendar/cmsg_calendar_event_moderator_status.wowm:1–7` |
| `CalendarStatus` | Enum | `u8` | 10 | `wow_message_parser/wowm/world/calendar/cmsg_calendar_event_rsvp.wowm:1–14` |
| `CalendarStatusTime` | Enum | `u8` | 2 | `wow_message_parser/wowm/world/calendar/smsg_calendar_event_invite.wowm:1–6` |
| `CastFlags` | Flag | `u32` | 33 | `wow_message_parser/wowm/world/spell/spell_common_3_3_5.wowm:1–42` |
| `ChannelFlags` | Flag | `u8` | 8 | `wow_message_parser/wowm/world/chat/smsg_channel_list.wowm:3–14` |
| `ChannelMemberFlags` | Flag | `u8` | 7 | `wow_message_parser/wowm/world/chat/smsg_channel_list.wowm:14–24` |
| `CharterType` | Enum | `u8` | 2 | `wow_message_parser/wowm/world/queries/smsg_petition_query_response.wowm:39–44` |
| `ChatNotify` | Enum | `u8` | 36 | `wow_message_parser/wowm/world/chat/smsg_channel_notify.wowm:76–150` |
| `ChatRestrictionType` | Enum | `u8` | 4 | `wow_message_parser/wowm/world/chat/smsg_chat_restricted.wowm:13–20` |
| `ChatType` | Enum | `u8` | 52 | `wow_message_parser/wowm/world/social/social_common_3_3_5.wowm:436–491` |
| `CinematicSequenceId` | Enum | `u32` | 15 | `wow_message_parser/wowm/world/cinematic/smsg_trigger_cinematic.wowm:46–64` |
| `Class` | Enum | `u8` | 10 | `wow_message_parser/wowm/world/enums/class.wowm:16–30` |
| `ClientCastFlags` | Enum | `u8` | 2 | `wow_message_parser/wowm/world/item/cmsg_use_item.wowm:22–27` |
| `ClientMovementData` | Enum | `u8` | 2 | `wow_message_parser/wowm/world/item/cmsg_use_item.wowm:29–34` |
| `CommentatorEnableOption` | Enum | `u32` | 3 | `wow_message_parser/wowm/world/social/cmsg_commentator_enable.wowm:1–7` |
| `ComplainResultWindow` | Enum | `u8` | 2 | `wow_message_parser/wowm/world/social/smsg_complain_result.wowm:1–6` |
| `ComplaintStatus` | Enum | `u8` | 3 | `wow_message_parser/wowm/world/social/smsg_feature_system_status.wowm:1–7` |
| `ContainerSlot` | Enum | `u8` | 36 | `wow_message_parser/wowm/world/item/container_slot.wowm:2–41` |
| `CorpseQueryResult` | Enum | `u8` | 2 | `wow_message_parser/wowm/world/queries/msg_corpse_query_server.wowm:1–6` |
| `CreatureFamily` | Enum | `u8` | 41 | `wow_message_parser/wowm/world/pet/pet_common.wowm:86–131` |
| `DeclinedNames` | Enum | `u8` | 2 | `wow_message_parser/wowm/world/queries/smsg_name_query_response.wowm:14–19` |
| `DeclinedPetNameIncluded` | Enum | `u8` | 2 | `wow_message_parser/wowm/world/pet/smsg_pet_name_invalid.wowm:24–29` |
| `DispelMethod` | Enum | `u8` | 2 | `wow_message_parser/wowm/world/spell/smsg_spelldispellog.wowm:22–27` |
| `DuelWinnerReason` | Enum | `u8` | 2 | `wow_message_parser/wowm/world/duel/smsg_duel_winner.wowm:3–8` |
| `DungeonDifficulty` | Enum | `u8` | 2 | `wow_message_parser/wowm/world/movement/smsg/smsg_transfer_aborted.wowm:37–42` |
| `Emote` | Enum | `u32` | 175 | `wow_message_parser/wowm/world/social/social_common_3_3_5.wowm:3–181` |
| `EncounterFrame` | Enum | `u32` | 8 | `wow_message_parser/wowm/world/raid/smsg_update_instance_encounter_unit.wowm:1–13` |
| `EnvironmentalDamageType` | Enum | `u8` | 6 | `wow_message_parser/wowm/world/combat/smsg_environmentaldamagelog.wowm:3–12` |
| `Expansion` | Enum | `u8` | 3 | `wow_message_parser/wowm/world/character_screen/smsg_auth_response.wowm:99–105` |
| `ExperienceAwardType` | Enum | `u8` | 2 | `wow_message_parser/wowm/world/exp/smsg_log_xpgain.wowm:1–6` |
| `Faction` | Enum | `u16` | 402 | `wow_message_parser/wowm/world/faction/faction.wowm:919–1603` |
| `FactionFlag` | Flag | `u8` | 8 | `wow_message_parser/wowm/world/faction/cmsg_set_faction_atwar.wowm:28–48` |
| `FarSightOperation` | Enum | `u8` | 2 | `wow_message_parser/wowm/world/spell/cmsg_far_sight.wowm:3–8` |
| `FriendResult` | Enum | `u8` | 17 | `wow_message_parser/wowm/world/social/smsg_friend_status.wowm:40–60` |
| `FriendStatus` | Enum | `u8` | 5 | `wow_message_parser/wowm/world/social/smsg_contact_list.wowm:11–19` |
| `GameobjectCastFlags` | Flag | `u32` | 19 | `wow_message_parser/wowm/world/spell/spell_common_3_3_5.wowm:54–87` |
| `Gender` | Enum | `u8` | 3 | `wow_message_parser/wowm/world/enums/gender.wowm:3–10` |
| `GmTicketEscalationStatus` | Enum | `u8` | 3 | `wow_message_parser/wowm/world/gamemaster/smsg_gmticket_getticket.wowm:1–10` |
| `GmTicketQueueStatus` | Enum | `u32` | 2 | `wow_message_parser/wowm/world/gamemaster/smsg_gmticket_systemstatus.wowm:3–8` |
| `GmTicketResponse` | Enum | `u32` | 7 | `wow_message_parser/wowm/world/gamemaster/gamemaster_common.wowm:1–11` |
| `GmTicketStatus` | Enum | `u32` | 3 | `wow_message_parser/wowm/world/gamemaster/gamemaster_common.wowm:73–79` |
| `GmTicketStatusResponse` | Enum | `u32` | 3 | `wow_message_parser/wowm/world/gamemaster/smsg_gm_ticket_status_update.wowm:3–9` |
| `GroupLootSetting` | Enum | `u8` | 5 | `wow_message_parser/wowm/world/social/social_common.wowm:1–9` |
| `GroupMemberOnlineStatus` | Flag | `u8` | 9 | `wow_message_parser/wowm/world/social/social_common.wowm:431–451` |
| `GroupUpdateFlags` | Flag | `u32` | 21 | `wow_message_parser/wowm/world/social/social_common_3_3_5.wowm:504–549` |
| `GuildBankContentResult` | Enum | `u8` | 2 | `wow_message_parser/wowm/world/guild_bank/smsg_guild_bank_list.wowm:1–6` |
| `GuildBankTabResult` | Enum | `u8` | 2 | `wow_message_parser/wowm/world/guild_bank/smsg_guild_bank_list.wowm:8–13` |
| `GuildCommand` | Enum | `u8` | 8 | `wow_message_parser/wowm/world/guild/smsg_guild_command_result.wowm:14–25` |
| `GuildCommandResult` | Enum | `u8` | 23 | `wow_message_parser/wowm/world/guild/smsg_guild_command_result.wowm:77–104` |
| `GuildEmblemResult` | Enum | `u32` | 6 | `wow_message_parser/wowm/world/guild/msg_save_guild_emblem_server.wowm:17–26` |
| `GuildEvent` | Enum | `u8` | 20 | `wow_message_parser/wowm/world/guild/smsg_guild_event.wowm:20–53` |
| `GuildMemberStatus` | Enum | `u8` | 2 | `wow_message_parser/wowm/world/guild/smsg_guild_roster.wowm:1–6` |
| `HitInfo` | Flag | `u32` | 28 | `wow_message_parser/wowm/world/combat/smsg_attackerstateupdate_3_3_5.wowm:3–41` |
| `InstanceResetFailedReason` | Enum | `u8` | 4 | `wow_message_parser/wowm/world/raid/smsg_instance_reset_failed.wowm:1–11` |
| `InventoryResult` | Enum | `u8` | 88 | `wow_message_parser/wowm/world/trade/smsg_trade_status.wowm:88–179` |
| `InventoryType` | Enum | `u8` | 29 | `wow_message_parser/wowm/world/enums/inventory_type.wowm:3–35` |
| `ItemClass` | Enum | `u8` | 17 | `wow_message_parser/wowm/world/common.wowm:266–287` |
| `ItemClassAndSubClass` | Enum | `u64` | 119 | `wow_message_parser/wowm/world/enums/item_class_and_sub_class.wowm:197–320` |
| `ItemFlag` | Flag | `u32` | 32 | `wow_message_parser/wowm/world/queries/smsg_item_query_single_response.wowm:737–795` |
| `ItemFlag2` | Flag | `u32` | 32 | `wow_message_parser/wowm/world/queries/smsg_item_query_single_response.wowm:797–834` |
| `ItemQuality` | Enum | `u8` | 8 | `wow_message_parser/wowm/world/social/social_common_3_3_5.wowm:491–502` |
| `ItemRefundResult` | Enum | `u8` | 2 | `wow_message_parser/wowm/world/item/smsg_item_refund_result.wowm:1–6` |
| `ItemSet` | Enum | `u16` | 510 | `wow_message_parser/wowm/world/item/item_sets.wowm:1102–2130` |
| `ItemSlot` | Enum | `u8` | 150 | `wow_message_parser/wowm/world/item/cmsg_swap_inv_item.wowm:281–434` |
| `ItemTextQuery` | Enum | `u8` | 2 | `wow_message_parser/wowm/world/queries/smsg_item_text_query_response.wowm:9–14` |
| `JoinArenaType` | Enum | `u8` | 3 | `wow_message_parser/wowm/world/battleground/cmsg_battlemaster_join_arena.wowm:1–7` |
| `Language` | Enum | `u8` | 18 | `wow_message_parser/wowm/world/social/social_common_2_4_3.wowm:359–381` |
| `LfgJoinStatus` | Enum | `u8` | 2 | `wow_message_parser/wowm/world/lfg/smsg_lfg_update_player.wowm:20–25` |
| `LfgListUpdateType` | Enum | `u8` | 2 | `wow_message_parser/wowm/world/lfg/smsg_update_lfg_list.wowm:12–17` |
| `LfgTeleportError` | Enum | `u32` | 6 | `wow_message_parser/wowm/world/lfg/smsg_lfg_teleport_denied.wowm:1–11` |
| `LfgTeleportLocation` | Enum | `u8` | 2 | `wow_message_parser/wowm/world/lfg/cmsg_lfg_teleport.wowm:1–6` |
| `LfgType` | Enum | `u8` | 6 | `wow_message_parser/wowm/world/lfg/smsg_update_lfg_list.wowm:1–10` |
| `LfgUpdateFlag` | Flag | `u32` | 9 | `wow_message_parser/wowm/world/lfg/smsg_update_lfg_list.wowm:19–31` |
| `LfgUpdateType` | Enum | `u8` | 14 | `wow_message_parser/wowm/world/lfg/smsg_lfg_update_player.wowm:1–18` |
| `LogFormat` | Enum | `u8` | 2 | `wow_message_parser/wowm/world/combat/smsg_procresist.wowm:3–8` |
| `LogoutResult` | Enum | `u32` | 4 | `wow_message_parser/wowm/world/login_logout/smsg_logout_response.wowm:3–11` |
| `LogoutSpeed` | Enum | `u8` | 2 | `wow_message_parser/wowm/world/login_logout/smsg_logout_response.wowm:11–16` |
| `LootMethod` | Enum | `u8` | 9 | `wow_message_parser/wowm/world/loot/smsg_loot_response.wowm:1–17` |
| `LootMethodError` | Enum | `u8` | 13 | `wow_message_parser/wowm/world/loot/smsg_loot_response.wowm:19–48` |
| `LootSlotType` | Enum | `u8` | 5 | `wow_message_parser/wowm/world/loot/smsg_loot_response.wowm:50–63` |
| `MailAction` | Enum | `u32` | 6 | `wow_message_parser/wowm/world/mail/smsg_send_mail_result.wowm:40–49` |
| `MailMessageType` | Enum | `u32` | 5 | `wow_message_parser/wowm/world/queries/msg_query_next_mail_time_server.wowm:12–23` |
| `MailResult` | Enum | `u32` | 14 | `wow_message_parser/wowm/world/mail/smsg_send_mail_result.wowm:21–38` |
| `MailResultTwo` | Enum | `u32` | 14 | `wow_message_parser/wowm/world/mail/smsg_send_mail_result.wowm:95–112` |
| `MailType` | Enum | `u8` | 5 | `wow_message_parser/wowm/world/mail/smsg_mail_list_result.wowm:1–12` |
| `Map` | Enum | `u32` | 135 | `wow_message_parser/wowm/world/enums/map.wowm:397–808` |
| `MiniMoveOpcode` | Enum | `u16` | 4 | `wow_message_parser/wowm/world/movement/smsg/smsg_multiple_moves.wowm:1–9` |
| `MonsterMoveType` | Enum | `u8` | 5 | `wow_message_parser/wowm/world/movement/smsg/smsg_monster_move.wowm:1–9` |
| `MountResult` | Enum | `u32` | 11 | `wow_message_parser/wowm/world/mount/smsg_mountresult.wowm:3–28` |
| `MovementFlags` | Flag | `u48` | 49 | `wow_message_parser/wowm/world/movement/common_movement_3_3_5.wowm:10–78` |
| `NewItemChatAlert` | Enum | `u32` | 2 | `wow_message_parser/wowm/world/item/smsg_item_push_result.wowm:15–20` |
| `NewItemCreationType` | Enum | `u32` | 2 | `wow_message_parser/wowm/world/item/smsg_item_push_result.wowm:8–13` |
| `NewItemSource` | Enum | `u32` | 2 | `wow_message_parser/wowm/world/item/smsg_item_push_result.wowm:1–6` |
| `ObjectType` | Enum | `u8` | 8 | `wow_message_parser/wowm/world/gameobject/smsg_update_object_3_3_5.wowm:61–72` |
| `PageTextMaterial` | Enum | `u8` | 8 | `wow_message_parser/wowm/world/queries/smsg_item_query_single_response.wowm:158–170` |
| `PartyOperation` | Enum | `u8` | 2 | `wow_message_parser/wowm/world/social/smsg_party_command_result.wowm:32–37` |
| `PartyResult` | Enum | `u8` | 12 | `wow_message_parser/wowm/world/social/smsg_party_command_result.wowm:15–30` |
| `PartyRole` | Enum | `u8` | 2 | `wow_message_parser/wowm/world/social/msg_party_assignment.wowm:1–6` |
| `PetCommandState` | Enum | `u8` | 4 | `wow_message_parser/wowm/world/pet/pet_common.wowm:9–16` |
| `PetEnabled` | Enum | `u8` | 2 | `wow_message_parser/wowm/world/pet/smsg_pet_mode.wowm:3–8` |
| `PetFeedback` | Enum | `u8` | 4 | `wow_message_parser/wowm/world/pet/smsg_pet_action_feedback.wowm:3–10` |
| `PetNameInvalidReason` | Enum | `u8` | 13 | `wow_message_parser/wowm/world/pet/smsg_pet_name_invalid.wowm:6–22` |
| `PetQueryDisabledNames` | Enum | `u8` | 2 | `wow_message_parser/wowm/world/queries/smsg_pet_name_query_response.wowm:23–28` |
| `PetReactState` | Enum | `u8` | 3 | `wow_message_parser/wowm/world/pet/pet_common.wowm:1–7` |
| `PetTalkReason` | Enum | `u32` | 2 | `wow_message_parser/wowm/world/pet/smsg_pet_action_sound.wowm:3–8` |
| `PetTameFailureReason` | Enum | `u8` | 13 | `wow_message_parser/wowm/world/pet/smsg_pet_tame_failure.wowm:27–46` |
| `PetitionResult` | Enum | `u32` | 5 | `wow_message_parser/wowm/world/guild/smsg_petition_sign_results.wowm:12–20` |
| `PlayerChatTag` | Enum | `u8` | 6 | `wow_message_parser/wowm/world/chat/smsg_messagechat.wowm:73–82` |
| `PlayerInviteStatus` | Enum | `u8` | 2 | `wow_message_parser/wowm/world/social/smsg_group_invite.wowm:7–12` |
| `Power` | Enum | `u8` | 8 | `wow_message_parser/wowm/world/enums/power.wowm:20–32` |
| `PvpRank` | Enum | `u8` | 20 | `wow_message_parser/wowm/world/pvp/pvp_common.wowm:3–54` |
| `QuestCompletable` | Enum | `u32` | 2 | `wow_message_parser/wowm/world/quest/smsg_questgiver_request_item.wowm:9–14` |
| `QuestFailedReason` | Enum | `u32` | 13 | `wow_message_parser/wowm/world/quest/quest_common.wowm:55–83` |
| `QuestGiverStatus` | Enum | `u8` | 11 | `wow_message_parser/wowm/world/quest/quest_common.wowm:116–132` |
| `QuestPartyMessage` | Enum | `u8` | 12 | `wow_message_parser/wowm/world/quest/msg_quest_push_result.wowm:32–47` |
| `Race` | Enum | `u8` | 21 | `wow_message_parser/wowm/world/enums/race.wowm:54–79` |
| `RaidDifficulty` | Enum | `u8` | 4 | `wow_message_parser/wowm/world/social/smsg_group_list.wowm:79–86` |
| `RaidGroupError` | Enum | `u32` | 2 | `wow_message_parser/wowm/world/social/smsg_raid_group_only.wowm:3–8` |
| `RaidInstanceMessage` | Enum | `u32` | 5 | `wow_message_parser/wowm/world/raid/smsg_raid_instance_message.wowm:23–35` |
| `RaidTargetIndex` | Enum | `u8` | 10 | `wow_message_parser/wowm/world/raid/raid_target.wowm:8–21` |
| `RaidTargetUpdateType` | Enum | `u8` | 2 | `wow_message_parser/wowm/world/raid/raid_target.wowm:3–8` |
| `RandomBg` | Enum | `u8` | 2 | `wow_message_parser/wowm/world/battleground/smsg_battlefield_list.wowm:70–75` |
| `RealmSplitState` | Enum | `u32` | 3 | `wow_message_parser/wowm/world/character_screen/smsg_realm_split.wowm:3–9` |
| `ReferAFriendError` | Enum | `u8` | 14 | `wow_message_parser/wowm/world/social/smsg_refer_a_friend_failure.wowm:1–19` |
| `RelationType` | Flag | `u32` | 5 | `wow_message_parser/wowm/world/social/smsg_contact_list.wowm:1–9` |
| `RollFlags` | Flag | `u8` | 4 | `wow_message_parser/wowm/world/loot/smsg_loot_start_roll.wowm:13–20` |
| `RollVote` | Enum | `u8` | 4 | `wow_message_parser/wowm/world/loot/loot_common.wowm:9–16` |
| `SellItemResult` | Enum | `u8` | 9 | `wow_message_parser/wowm/world/item/smsg_sell_item.wowm:25–46` |
| `ServerMessageType` | Enum | `u32` | 9 | `wow_message_parser/wowm/world/chat/smsg_server_message.wowm:18–30` |
| `SheathState` | Enum | `u8` | 3 | `wow_message_parser/wowm/world/client_set/cmsg_setsheathed.wowm:2–8` |
| `SheatheType` | Enum | `u8` | 8 | `wow_message_parser/wowm/world/queries/smsg_item_query_single_response.wowm:1–13` |
| `SizeClass` | Enum | `i8` | 6 | `wow_message_parser/wowm/world/external/size_class.wowm:2–12` |
| `Skill` | Enum | `u16` | 151 | `wow_message_parser/wowm/world/enums/skill.wowm:273–428` |
| `SkillCategory` | Enum | `u8` | 8 | `wow_message_parser/wowm/world/external/skill_category.wowm:3–15` |
| `SpamType` | Enum | `u8` | 2 | `wow_message_parser/wowm/world/social/cmsg_complain.wowm:1–6` |
| `SpellCastResult` | Enum | `u8` | 188 | `wow_message_parser/wowm/world/common.wowm:610–801` |
| `SpellCastTargetFlags` | Flag | `u32` | 22 | `wow_message_parser/wowm/world/common.wowm:70–116` |
| `SpellEffect` | Enum | `u32` | 165 | `wow_message_parser/wowm/world/spell/smsg_spelllogexecute.wowm:431–600` |
| `SpellMissInfo` | Enum | `u8` | 12 | `wow_message_parser/wowm/world/spell/spell_common.wowm:11–26` |
| `SpellSchool` | Enum | `u8` | 7 | `wow_message_parser/wowm/world/spell/spell_common.wowm:35–47` |
| `SpellStealAction` | Enum | `u8` | 2 | `wow_message_parser/wowm/world/spell/smsg_spellsteallog.wowm:1–6` |
| `SpellTriggerType` | Enum | `u8` | 7 | `wow_message_parser/wowm/world/queries/smsg_item_query_single_response.wowm:54–67` |
| `SplineFlag` | Flag | `u32` | 25 | `wow_message_parser/wowm/world/gameobject/smsg_update_object_3_3_5.wowm:26–61` |
| `StableResult` | Enum | `u8` | 6 | `wow_message_parser/wowm/world/pet/smsg_stable_result.wowm:22–37` |
| `StatusId` | Enum | `u8` | 5 | `wow_message_parser/wowm/world/battleground/smsg_battlefield_status.wowm:1–14` |
| `Talent` | Enum | `u32` | 892 | `wow_message_parser/wowm/world/spell/cmsg_learn_talent.wowm:1089–2038` |
| `TalentInfoType` | Enum | `u8` | 2 | `wow_message_parser/wowm/world/spell/smsg_talents_info.wowm:1–6` |
| `TextEmote` | Enum | `u32` | 252 | `wow_message_parser/wowm/world/social/social_common_3_3_5.wowm:181–436` |
| `TimerType` | Enum | `u32` | 4 | `wow_message_parser/wowm/world/spell/spell_common.wowm:1–9` |
| `TitleEarnStatus` | Enum | `u32` | 2 | `wow_message_parser/wowm/world/social/smsg_title_earned.wowm:1–6` |
| `TradeStatus` | Enum | `u32` | 24 | `wow_message_parser/wowm/world/trade/smsg_trade_status.wowm:254–281` |
| `TrainerSpellState` | Enum | `u8` | 3 | `wow_message_parser/wowm/world/spell/smsg_trainer_list.wowm:1–7` |
| `TrainingFailureReason` | Enum | `u32` | 3 | `wow_message_parser/wowm/world/spell/smsg_trainer_buy_failed.wowm:4–14` |
| `TransferAbortReason` | Enum | `u8` | 16 | `wow_message_parser/wowm/world/movement/smsg/smsg_transfer_aborted.wowm:56–89` |
| `UnitStandState` | Enum | `u8` | 10 | `wow_message_parser/wowm/world/social/social_common.wowm:453–468` |
| `UpdateFlag` | Flag | `u16` | 11 | `wow_message_parser/wowm/world/gameobject/smsg_update_object_3_3_5.wowm:12–26` |
| `UpdateType` | Enum | `u8` | 6 | `wow_message_parser/wowm/world/gameobject/smsg_update_object_3_3_5.wowm:3–12` |
| `VictimState` | Flag | `u8` | 9 | `wow_message_parser/wowm/world/combat/smsg_attackerstateupdate_3_3_5.wowm:49–64` |
| `WeatherChangeType` | Enum | `u8` | 2 | `wow_message_parser/wowm/world/world/smsg_weather.wowm:10–15` |
| `WeatherType` | Enum | `u32` | 13 | `wow_message_parser/wowm/world/world/smsg_weather.wowm:52–68` |
| `WorldResult` | Enum | `u8` | 104 | `wow_message_parser/wowm/world/enums/world_result.wowm:269–385` |

### Named flag-bit candidates

- `AllowedClass`: `ALL=0; WARRIOR=1; PALADIN=2; HUNTER=4; ROGUE=8; PRIEST=16; DEATH_KNIGHT=32; SHAMAN=64; MAGE=128; WARLOCK=256; DRUID=1024`.
- `AllowedRace`: `ALL=0; HUMAN=1; ORC=2; DWARF=4; NIGHT_ELF=8; UNDEAD=16; TAUREN=32; GNOME=64; TROLL=128; GOBLIN=256; BLOODELF=512; DRAENEI=1024; FEL_ORC=2048; NAGA=4096; BROKEN=8192; SKELETON=16384; VRYKUL=32768; TUSKARR=65536; FOREST_TROLL=131072; TAUNKA=262144; NORTHREND_SKELETON=524288; ICE_TROLL=1048576`.
- `AuraFlag`: `EMPTY=0x0; EFFECT_1=0x1; EFFECT_2=0x2; EFFECT_3=0x4; NOT_CASTER=0x8; SET=0x9; CANCELLABLE=0x10; DURATION=0x20; HIDE=0x40; NEGATIVE=0x80`.
- `BagFamily`: `NONE=0x00000000; ARROWS=0x00000001; BULLETS=0x00000002; SOUL_SHARDS=0x00000004; LEATHERWORKING_SUPPLIES=0x00000008; INSCRIPTION_SUPPLIES=0x00000010; HERBS=0x00000020; ENCHANTING_SUPPLIES=0x00000040; ENGINEERING_SUPPLIES=0x00000080; KEYS=0x00000100; GEMS=0x00000200; MINING_SUPPLIES=0x00000400; SOULBOUND_EQUIPMENT=0x00000800; VANITY_PETS=0x00001000; CURRENCY_TOKENS=0x00002000; QUEST_ITEMS=0x00004000`.
- `BillingPlanFlags`: `NONE=0x00; UNUSED=0x01; RECURRING_BILL=0x02; FREE_TRIAL=0x04; IGR=0x08; USAGE=0x10; TIME_MIXTURE=0x20; RESTRICTED=0x40; ENABLE_CAIS=0x80`.
- `CastFlags`: `NONE=0x00000000; PENDING=0x00000001; HAS_TRAJECTORY=0x00000002; UNKNOWN_3=0x00000004; UNKNOWN_4=0x00000008; UNKNOWN_5=0x00000010; AMMO=0x00000020; UNKNOWN_7=0x00000040; UNKNOWN_8=0x00000080; UNKNOWN_9=0x00000100; UNKNOWN_10=0x00000200; UNKNOWN_11=0x00000400; POWER_LEFT_SELF=0x00000800; UNKNOWN_13=0x00001000; UNKNOWN_14=0x00002000; UNKNOWN_15=0x00004000; UNKNOWN_16=0x00008000; UNKNOWN_17=0x00010000; ADJUST_MISSILE=0x00020000; NO_GCD=0x00040000; VISUAL_CHAIN=0x00080000; UNKNOWN_21=0x00100000; RUNE_LIST=0x00200000; UNKNOWN_23=0x00400000; UNKNOWN_24=0x00800000; UNKNOWN_25=0x01000000; UNKNOWN_26=0x02000000; IMMUNITY=0x04000000; UNKNOWN_28=0x08000000; UNKNOWN_29=0x10000000; UNKNOWN_30=0x20000000; HEAL_PREDICTION=0x40000000; UNKNOWN_32=0x80000000`.
- `ChannelFlags`: `NONE=0x00; CUSTOM=0x01; TRADE=0x04; NOT_LFG=0x08; GENERAL=0x10; CITY=0x20; LFG=0x40; VOICE=0x80`.
- `ChannelMemberFlags`: `NONE=0x00; OWNER=0x01; MODERATOR=0x04; VOICED=0x08; MUTED=0x10; CUSTOM=0x20; MICROPHONE_MUTE=0x40`.
- `FactionFlag`: `VISIBLE=0x01; AT_WAR=0x02; HIDDEN=0x04; INVISIBLE_FORCED=0x08; PEACE_FORCED=0x10; INACTIVE=0x20; RIVAL=0x40; SPECIAL=0x80`.
- `GameobjectCastFlags`: `LOCK_PLAYER_CAST_ANIM=0x01; UNKNOWN2=0x02; UNKNOWN4=0x04; UNKNOWN8=0x08; UNKNOWN16=0x10; AMMO=0x20; DEST_LOCATION=0x040; ITEM_CASTER=0x100; UNK200=0x200; EXTRA_MESSAGE=0x400; POWER_UPDATE=0x800; UNK2000=0x2000; UNK1000=0x1000; UNK8000=0x8000; ADJUST_MISSILE=0x20000; UNK40000=0x40000; VISUAL_CHAIN=0x80000; RUNE_UPDATE=0x200000; UNK400000=0x400000`.
- `GroupMemberOnlineStatus`: `OFFLINE=0x0000; ONLINE=0x0001; PVP=0x0002; DEAD=0x0004; GHOST=0x0008; PVP_FFA=0x0010; ZONE_OUT=0x0020; AFK=0x0040; DND=0x0080`.
- `GroupUpdateFlags`: `NONE=0x00000000; STATUS=0x00000001; CUR_HP=0x00000002; MAX_HP=0x00000004; POWER_TYPE=0x00000008; CUR_POWER=0x00000010; MAX_POWER=0x00000020; LEVEL=0x00000040; ZONE=0x00000080; POSITION=0x00000100; AURAS=0x00000200; PET_GUID=0x00000400; PET_NAME=0x00000800; PET_MODEL_ID=0x00001000; PET_CUR_HP=0x00002000; PET_MAX_HP=0x00004000; PET_POWER_TYPE=0x00008000; PET_CUR_POWER=0x00010000; PET_MAX_POWER=0x00020000; PET_AURAS=0x00040000; VEHICLE_SEAT=0x00080000`.
- `HitInfo`: `NORMALSWING=0x00000000; UNK1=0x00000001; AFFECTS_VICTIM=0x00000002; OFFHAND=0x00000004; UNK2=0x00000008; MISS=0x00000010; FULL_ABSORB=0x00000020; PARTIAL_ABSORB=0x00000040; ALL_ABSORB=0x00000060; FULL_RESIST=0x00000080; PARTIAL_RESIST=0x00000100; ALL_RESIST=0x00000180; CRITICALHIT=0x00000200; UNK10=0x00000400; UNK11=0x00000800; UNK12=0x00001000; BLOCK=0x00002000; UNK14=0x00004000; UNK15=0x00008000; GLANCING=0x00010000; CRUSHING=0x00020000; NO_ANIMATION=0x00040000; UNK19=0x00080000; UNK20=0x00100000; SWINGNOHITSOUND=0x00200000; UNK22=0x00400000; RAGE_GAIN=0x00800000; FAKE_DAMAGE=0x01000000`.
- `ItemFlag`: `NO_PICKUP=0x00000001; CONJURED=0x00000002; LOOTABLE=0x00000004; HEROIC_TOOLTIP=0x00000008; DEPRECATED=0x00000010; INDESTRUCTIBLE=0x00000020; PLAYER_CAST=0x00000040; NO_EQUIP_COOLDOWN=0x00000080; MULTI_LOOT_QUEST=0x00000100; WRAPPER=0x00000200; USES_RESOURCES=0x00000400; MULTI_DROP=0x00000800; ITEM_PURCHASE_RECORD=0x00001000; CHARTER=0x00002000; HAS_TEXT=0x00004000; NO_DISENCHANT=0x00008000; REAL_DURATION=0x00010000; NO_CREATOR=0x00020000; IS_PROSPECTABLE=0x00040000; UNIQUE_EQUIPPED=0x00080000; IGNORE_FOR_AURAS=0x00100000; IGNORE_DEFAULT_ARENA_RESTRICTIONS=0x00200000; NO_DURABILITY_LOSS=0x00400000; USE_WHEN_SHAPESHIFTED=0x00800000; HAS_QUEST_GLOW=0x01000000; HIDE_UNUSABLE_RECIPE=0x02000000; NOT_USEABLE_IN_ARENA=0x04000000; IS_BOUND_TO_ACCOUNT=0x08000000; NO_REAGENT_COST=0x10000000; IS_MILLABLE=0x20000000; REPORT_TO_GUILD_CHAT=0x40000000; NO_PROGRESSIVE_LOOT=0x80000000`.
- `ItemFlag2`: `FACTION_HORDE=0x00000001; FACTION_ALLIANCE=0x00000002; DONT_IGNORE_BUY_PRICE=0x00000004; CLASSIFY_AS_CASTER=0x00000008; CLASSIFY_AS_PHYSICAL=0x00000010; EVERYONE_CAN_ROLL_NEED=0x00000020; NO_TRADE_BIND_ON_ACQUIRE=0x00000040; CAN_TRADE_BIND_ON_ACQUIRE=0x00000080; CAN_ONLY_ROLL_GREED=0x00000100; CASTER_WEAPON=0x00000200; DELETE_ON_LOGIN=0x00000400; INTERNAL_ITEM=0x00000800; NO_VENDOR_VALUE=0x00001000; SHOW_BEFORE_DISCOVERED=0x00002000; OVERRIDE_GOLD_COST=0x00004000; IGNORE_DEFAULT_RATED_BG_RESTRICTIONS=0x00008000; NOT_USABLE_IN_RATED_BG=0x00010000; BNET_ACCOUNT_TRADE_OK=0x00020000; CONFIRM_BEFORE_USE=0x00040000; REEVALUATE_BONDING_ON_TRANSFORM=0x00080000; NO_TRANSFORM_ON_CHARGE_DEPLETION=0x00100000; NO_ALTER_ITEM_VISUAL=0x00200000; NO_SOURCE_FOR_ITEM_VISUAL=0x00400000; IGNORE_QUALITY_FOR_ITEM_VISUAL_SOURCE=0x00800000; NO_DURABILITY=0x01000000; ROLE_TANK=0x02000000; ROLE_HEALER=0x04000000; ROLE_DAMAGE=0x08000000; CAN_DROP_IN_CHALLENGE_MODE=0x10000000; NEVER_STACK_IN_LOOT_UI=0x20000000; DISENCHANT_TO_LOOT_TABLE=0x40000000; USED_IN_A_TRADESKILL=0x80000000`.
- `LfgUpdateFlag`: `NONE=0x00; CHARACTER_INFO=0x01; COMMENT=0x02; GROUP_LEADER=0x04; GROUP_GUID=0x08; ROLES=0x10; AREA=0x20; STATUS=0x40; BOUND=0x80`.
- `MovementFlags`: `NONE=0x00000000; FORWARD=0x00000001; BACKWARD=0x00000002; STRAFE_LEFT=0x00000004; STRAFE_RIGHT=0x00000008; LEFT=0x00000010; RIGHT=0x00000020; PITCH_UP=0x00000040; PITCH_DOWN=0x00000080; WALKING=0x00000100; ON_TRANSPORT=0x00000200; DISABLE_GRAVITY=0x00000400; ROOT=0x00000800; FALLING=0x00001000; FALLING_FAR=0x00002000; PENDING_STOP=0x00004000; PENDING_STRAFE_STOP=0x00008000; PENDING_FORWARD=0x00010000; PENDING_BACKWARD=0x00020000; PENDING_STRAFE_LEFT=0x00040000; PENDING_STRAFE_RIGHT=0x00080000; PENDING_ROOT=0x00100000; SWIMMING=0x00200000; ASCENDING=0x00400000; DESCENDING=0x00800000; CAN_FLY=0x01000000; FLYING=0x02000000; SPLINE_ELEVATION=0x04000000; SPLINE_ENABLED=0x08000000; WATERWALKING=0x10000000; FALLING_SLOW=0x20000000; HOVER=0x40000000; NO_STRAFE=0x0000000100000000; NO_JUMPING=0x0000000200000000; UNK3=0x0000000400000000; FULL_SPEED_TURNING=0x0000000800000000; FULL_SPEED_PITCHING=0x0000001000000000; ALWAYS_ALLOW_PITCHING=0x0000002000000000; UNK7=0x0000004000000000; UNK8=0x0000008000000000; UNK9=0x0000010000000000; UNK10=0x0000020000000000; INTERPOLATED_MOVEMENT=0x0000040000000000; INTERPOLATED_TURNING=0x0000080000000000; INTERPOLATED_PITCHING=0x0000100000000000; UNK14=0x0000200000000000; UNK15=0x0000400000000000; UNK16=0x0000800000000000; ON_TRANSPORT_AND_INTERPOLATED_MOVEMENT=0x0000040000000200`.
- `RelationType`: `NONE=0x00; FRIEND=0x01; IGNORED=0x02; MUTED=0x04; RECRUITAFRIEND=0x08`.
- `RollFlags`: `PASS=0x01; NEED=0x02; GREED=0x04; DISENCHANT=0x08`.
- `SpellCastTargetFlags`: `SELF=0x00000000; UNUSED1=0x00000001; UNIT=0x00000002; UNIT_RAID=0x00000004; UNIT_PARTY=0x00000008; ITEM=0x00000010; SOURCE_LOCATION=0x00000020; DEST_LOCATION=0x00000040; UNIT_ENEMY=0x00000080; UNIT_ALLY=0x00000100; CORPSE_ENEMY=0x00000200; UNIT_DEAD=0x00000400; GAMEOBJECT=0x00000800; TRADE_ITEM=0x00001000; STRING=0x00002000; LOCKED=0x00004000; CORPSE_ALLY=0x00008000; UNIT_MINIPET=0x00010000; GLYPH_SLOT=0x00020000; DEST_TARGET=0x00040000; UNUSED20=0x00080000; UNIT_PASSENGER=0x00100000`.
- `SplineFlag`: `NONE=0x00000000; DONE=0x00000100; FALLING=0x00000200; NO_SPLINE=0x00000400; PARABOLIC=0x00000800; WALK_MODE=0x00001000; FLYING=0x00002000; ORIENTATION_FIXED=0x00004000; FINAL_POINT=0x00008000; FINAL_TARGET=0x00010000; FINAL_ANGLE=0x00020000; CATMULLROM=0x00040000; CYCLIC=0x00080000; ENTER_CYCLE=0x00100000; ANIMATION=0x00200000; FROZEN=0x00400000; TRANSPORT_ENTER=0x00800000; TRANSPORT_EXIT=0x01000000; UNKNOWN7=0x02000000; UNKNOWN8=0x04000000; ORIENTATION_INVERSED=0x08000000; UNKNOWN10=0x10000000; UNKNOWN11=0x20000000; UNKNOWN12=0x40000000; UNKNOWN13=0x80000000`.
- `UpdateFlag`: `NONE=0x0000; SELF=0x0001; TRANSPORT=0x0002; HAS_ATTACKING_TARGET=0x0004; LOW_GUID=0x0008; HIGH_GUID=0x0010; LIVING=0x0020; HAS_POSITION=0x0040; VEHICLE=0x0080; POSITION=0x0100; ROTATION=0x0200`.
- `VictimState`: `INTACT=0; HIT=1; DODGE=2; PARRY=3; INTERRUPT=4; BLOCKS=5; EVADES=6; IS_IMMUNE=7; DEFLECTS=8`.

## Wrath update-field group inventory

Owner: [SPEC-025](implemented/SPEC-025-update-field-catalog-and-masks.md). The reference
contains 324 named field groups over eight object kinds. Offsets and spans below
are reference word indices/spans, not bytes. All listed intervals have been
checked against pinned AzerothCore `UpdateFields.h` declarations, including
inheritance endpoints and grouped arrays; this range audit is not independent
native evidence or proof of gameplay semantics. See the
[SPEC-025 source/native review](../tests/fixtures/spec_025/source-review.md).
Raw u32 word preservation is required even when a named view combines GUIDs,
float words, two shorts, packed bytes or arrays. `PLAYER_FIELD_BYTES2` has
numeric type metadata (`6`) in AzerothCore's generated header, while its
operational code uses byte/word accessors and wow_messages exposes four bytes.
The public view therefore exposes only reversible little-endian octets, without
claiming semantic byte labels; raw u32 remains available. `VISIBLE_ITEM` is 19
records of entry-id u32 plus packed two-u16 enchantments. `SKILL_INFO` is 128
records of three words/six u16 values; skill identifiers stay raw u16.

| Object kind | Named field group | Reference word offset | Word span | Reference view |
| --- | --- | --- | --- | --- |
| Object | `GUID` | 0 | 2 | Guid |
| Object | `TYPE` | 2 | 1 | Int |
| Object | `ENTRY` | 3 | 1 | Int |
| Object | `SCALE_X` | 4 | 1 | Float |
| Item | `OWNER` | 6 | 2 | Guid |
| Item | `CONTAINED` | 8 | 2 | Guid |
| Item | `CREATOR` | 10 | 2 | Guid |
| Item | `GIFTCREATOR` | 12 | 2 | Guid |
| Item | `STACK_COUNT` | 14 | 1 | Int |
| Item | `DURATION` | 15 | 1 | Int |
| Item | `SPELL_CHARGES` | 16 | 5 | Int |
| Item | `FLAGS` | 21 | 1 | Int |
| Item | `ENCHANTMENT_1_1` | 22 | 2 | Int |
| Item | `ENCHANTMENT_1_3` | 24 | 1 | TwoShort |
| Item | `ENCHANTMENT_2_1` | 25 | 2 | Int |
| Item | `ENCHANTMENT_2_3` | 27 | 1 | TwoShort |
| Item | `ENCHANTMENT_3_1` | 28 | 2 | Int |
| Item | `ENCHANTMENT_3_3` | 30 | 1 | TwoShort |
| Item | `ENCHANTMENT_4_1` | 31 | 2 | Int |
| Item | `ENCHANTMENT_4_3` | 33 | 1 | TwoShort |
| Item | `ENCHANTMENT_5_1` | 34 | 2 | Int |
| Item | `ENCHANTMENT_5_3` | 36 | 1 | TwoShort |
| Item | `ENCHANTMENT_6_1` | 37 | 2 | Int |
| Item | `ENCHANTMENT_6_3` | 39 | 1 | TwoShort |
| Item | `ENCHANTMENT_7_1` | 40 | 2 | Int |
| Item | `ENCHANTMENT_7_3` | 42 | 1 | TwoShort |
| Item | `ENCHANTMENT_8_1` | 43 | 2 | Int |
| Item | `ENCHANTMENT_8_3` | 45 | 1 | TwoShort |
| Item | `ENCHANTMENT_9_1` | 46 | 2 | Int |
| Item | `ENCHANTMENT_9_3` | 48 | 1 | TwoShort |
| Item | `ENCHANTMENT_10_1` | 49 | 2 | Int |
| Item | `ENCHANTMENT_10_3` | 51 | 1 | TwoShort |
| Item | `ENCHANTMENT_11_1` | 52 | 2 | Int |
| Item | `ENCHANTMENT_11_3` | 54 | 1 | TwoShort |
| Item | `ENCHANTMENT_12_1` | 55 | 2 | Int |
| Item | `ENCHANTMENT_12_3` | 57 | 1 | TwoShort |
| Item | `PROPERTY_SEED` | 58 | 1 | Int |
| Item | `RANDOM_PROPERTIES_ID` | 59 | 1 | Int |
| Item | `DURABILITY` | 60 | 1 | Int |
| Item | `MAXDURABILITY` | 61 | 1 | Int |
| Item | `CREATE_PLAYED_TIME` | 62 | 1 | Int |
| Container | `NUM_SLOTS` | 64 | 1 | Int |
| Container | `SLOT` | 66 | 72 | GuidArrayUsingEnum |
| Unit | `CHARM` | 6 | 2 | Guid |
| Unit | `SUMMON` | 8 | 2 | Guid |
| Unit | `CRITTER` | 10 | 2 | Guid |
| Unit | `CHARMEDBY` | 12 | 2 | Guid |
| Unit | `SUMMONEDBY` | 14 | 2 | Guid |
| Unit | `CREATEDBY` | 16 | 2 | Guid |
| Unit | `TARGET` | 18 | 2 | Guid |
| Unit | `CHANNEL_OBJECT` | 20 | 2 | Guid |
| Unit | `CHANNEL_SPELL` | 22 | 1 | Int |
| Unit | `BYTES_0` | 23 | 1 | Bytes |
| Unit | `HEALTH` | 24 | 1 | Int |
| Unit | `POWER1` | 25 | 1 | Int |
| Unit | `POWER2` | 26 | 1 | Int |
| Unit | `POWER3` | 27 | 1 | Int |
| Unit | `POWER4` | 28 | 1 | Int |
| Unit | `POWER5` | 29 | 1 | Int |
| Unit | `POWER6` | 30 | 1 | Int |
| Unit | `POWER7` | 31 | 1 | Int |
| Unit | `MAXHEALTH` | 32 | 1 | Int |
| Unit | `MAXPOWER1` | 33 | 1 | Int |
| Unit | `MAXPOWER2` | 34 | 1 | Int |
| Unit | `MAXPOWER3` | 35 | 1 | Int |
| Unit | `MAXPOWER4` | 36 | 1 | Int |
| Unit | `MAXPOWER5` | 37 | 1 | Int |
| Unit | `MAXPOWER6` | 38 | 1 | Int |
| Unit | `MAXPOWER7` | 39 | 1 | Int |
| Unit | `POWER_REGEN_FLAT_MODIFIER` | 40 | 7 | Float |
| Unit | `POWER_REGEN_INTERRUPTED_FLAT_MODIFIER` | 47 | 7 | Float |
| Unit | `LEVEL` | 54 | 1 | Int |
| Unit | `FACTIONTEMPLATE` | 55 | 1 | Int |
| Unit | `VIRTUAL_ITEM_SLOT_ID` | 56 | 3 | Int |
| Unit | `FLAGS` | 59 | 1 | Int |
| Unit | `FLAGS_2` | 60 | 1 | Int |
| Unit | `AURASTATE` | 61 | 1 | Int |
| Unit | `BASEATTACKTIME` | 62 | 2 | Int |
| Unit | `RANGEDATTACKTIME` | 64 | 1 | Int |
| Unit | `BOUNDINGRADIUS` | 65 | 1 | Float |
| Unit | `COMBATREACH` | 66 | 1 | Float |
| Unit | `DISPLAYID` | 67 | 1 | Int |
| Unit | `NATIVEDISPLAYID` | 68 | 1 | Int |
| Unit | `MOUNTDISPLAYID` | 69 | 1 | Int |
| Unit | `MINDAMAGE` | 70 | 1 | Float |
| Unit | `MAXDAMAGE` | 71 | 1 | Float |
| Unit | `MINOFFHANDDAMAGE` | 72 | 1 | Float |
| Unit | `MAXOFFHANDDAMAGE` | 73 | 1 | Float |
| Unit | `BYTES_1` | 74 | 1 | Bytes |
| Unit | `PETNUMBER` | 75 | 1 | Int |
| Unit | `PET_NAME_TIMESTAMP` | 76 | 1 | Int |
| Unit | `PETEXPERIENCE` | 77 | 1 | Int |
| Unit | `PETNEXTLEVELEXP` | 78 | 1 | Int |
| Unit | `DYNAMIC_FLAGS` | 79 | 1 | Int |
| Unit | `MOD_CAST_SPEED` | 80 | 1 | Float |
| Unit | `CREATED_BY_SPELL` | 81 | 1 | Int |
| Unit | `NPC_FLAGS` | 82 | 1 | Int |
| Unit | `NPC_EMOTESTATE` | 83 | 1 | Int |
| Unit | `STRENGTH` | 84 | 1 | Int |
| Unit | `AGILITY` | 85 | 1 | Int |
| Unit | `STAMINA` | 86 | 1 | Int |
| Unit | `INTELLECT` | 87 | 1 | Int |
| Unit | `SPIRIT` | 88 | 1 | Int |
| Unit | `POSSTAT0` | 89 | 1 | Int |
| Unit | `POSSTAT1` | 90 | 1 | Int |
| Unit | `POSSTAT2` | 91 | 1 | Int |
| Unit | `POSSTAT3` | 92 | 1 | Int |
| Unit | `POSSTAT4` | 93 | 1 | Int |
| Unit | `NEGSTAT0` | 94 | 1 | Int |
| Unit | `NEGSTAT1` | 95 | 1 | Int |
| Unit | `NEGSTAT2` | 96 | 1 | Int |
| Unit | `NEGSTAT3` | 97 | 1 | Int |
| Unit | `NEGSTAT4` | 98 | 1 | Int |
| Unit | `RESISTANCES` | 99 | 7 | Int |
| Unit | `RESISTANCEBUFFMODSPOSITIVE` | 106 | 7 | Int |
| Unit | `RESISTANCEBUFFMODSNEGATIVE` | 113 | 7 | Int |
| Unit | `BASE_MANA` | 120 | 1 | Int |
| Unit | `BASE_HEALTH` | 121 | 1 | Int |
| Unit | `BYTES_2` | 122 | 1 | Bytes |
| Unit | `ATTACK_POWER` | 123 | 1 | Int |
| Unit | `ATTACK_POWER_MODS` | 124 | 1 | TwoShort |
| Unit | `ATTACK_POWER_MULTIPLIER` | 125 | 1 | Float |
| Unit | `RANGED_ATTACK_POWER` | 126 | 1 | Int |
| Unit | `RANGED_ATTACK_POWER_MODS` | 127 | 1 | TwoShort |
| Unit | `RANGED_ATTACK_POWER_MULTIPLIER` | 128 | 1 | Float |
| Unit | `MINRANGEDDAMAGE` | 129 | 1 | Float |
| Unit | `MAXRANGEDDAMAGE` | 130 | 1 | Float |
| Unit | `POWER_COST_MODIFIER` | 131 | 7 | Int |
| Unit | `POWER_COST_MULTIPLIER` | 138 | 7 | Float |
| Unit | `MAXHEALTHMODIFIER` | 145 | 1 | Float |
| Unit | `HOVERHEIGHT` | 146 | 1 | Float |
| Player | `DUEL_ARBITER` | 148 | 2 | Guid |
| Player | `FLAGS` | 150 | 1 | Int |
| Player | `GUILDID` | 151 | 1 | Int |
| Player | `GUILDRANK` | 152 | 1 | Int |
| Player | `FIELD_BYTES` | 153 | 1 | Bytes |
| Player | `BYTES_2` | 154 | 1 | Bytes |
| Player | `BYTES_3` | 155 | 1 | Bytes |
| Player | `DUEL_TEAM` | 156 | 1 | Int |
| Player | `GUILD_TIMESTAMP` | 157 | 1 | Int |
| Player | `QUEST_LOG_1_1` | 158 | 1 | Int |
| Player | `QUEST_LOG_1_2` | 159 | 1 | Int |
| Player | `QUEST_LOG_1_3` | 160 | 2 | TwoShort |
| Player | `QUEST_LOG_1_4` | 162 | 1 | Int |
| Player | `QUEST_LOG_2_1` | 163 | 1 | Int |
| Player | `QUEST_LOG_2_2` | 164 | 1 | Int |
| Player | `QUEST_LOG_2_3` | 165 | 2 | TwoShort |
| Player | `QUEST_LOG_2_5` | 167 | 1 | Int |
| Player | `QUEST_LOG_3_1` | 168 | 1 | Int |
| Player | `QUEST_LOG_3_2` | 169 | 1 | Int |
| Player | `QUEST_LOG_3_3` | 170 | 2 | TwoShort |
| Player | `QUEST_LOG_3_5` | 172 | 1 | Int |
| Player | `QUEST_LOG_4_1` | 173 | 1 | Int |
| Player | `QUEST_LOG_4_2` | 174 | 1 | Int |
| Player | `QUEST_LOG_4_3` | 175 | 2 | TwoShort |
| Player | `QUEST_LOG_4_5` | 177 | 1 | Int |
| Player | `QUEST_LOG_5_1` | 178 | 1 | Int |
| Player | `QUEST_LOG_5_2` | 179 | 1 | Int |
| Player | `QUEST_LOG_5_3` | 180 | 2 | TwoShort |
| Player | `QUEST_LOG_5_5` | 182 | 1 | Int |
| Player | `QUEST_LOG_6_1` | 183 | 1 | Int |
| Player | `QUEST_LOG_6_2` | 184 | 1 | Int |
| Player | `QUEST_LOG_6_3` | 185 | 2 | TwoShort |
| Player | `QUEST_LOG_6_5` | 187 | 1 | Int |
| Player | `QUEST_LOG_7_1` | 188 | 1 | Int |
| Player | `QUEST_LOG_7_2` | 189 | 1 | Int |
| Player | `QUEST_LOG_7_3` | 190 | 2 | TwoShort |
| Player | `QUEST_LOG_7_5` | 192 | 1 | Int |
| Player | `QUEST_LOG_8_1` | 193 | 1 | Int |
| Player | `QUEST_LOG_8_2` | 194 | 1 | Int |
| Player | `QUEST_LOG_8_3` | 195 | 2 | TwoShort |
| Player | `QUEST_LOG_8_5` | 197 | 1 | Int |
| Player | `QUEST_LOG_9_1` | 198 | 1 | Int |
| Player | `QUEST_LOG_9_2` | 199 | 1 | Int |
| Player | `QUEST_LOG_9_3` | 200 | 2 | TwoShort |
| Player | `QUEST_LOG_9_5` | 202 | 1 | Int |
| Player | `QUEST_LOG_10_1` | 203 | 1 | Int |
| Player | `QUEST_LOG_10_2` | 204 | 1 | Int |
| Player | `QUEST_LOG_10_3` | 205 | 2 | TwoShort |
| Player | `QUEST_LOG_10_5` | 207 | 1 | Int |
| Player | `QUEST_LOG_11_1` | 208 | 1 | Int |
| Player | `QUEST_LOG_11_2` | 209 | 1 | Int |
| Player | `QUEST_LOG_11_3` | 210 | 2 | TwoShort |
| Player | `QUEST_LOG_11_5` | 212 | 1 | Int |
| Player | `QUEST_LOG_12_1` | 213 | 1 | Int |
| Player | `QUEST_LOG_12_2` | 214 | 1 | Int |
| Player | `QUEST_LOG_12_3` | 215 | 2 | TwoShort |
| Player | `QUEST_LOG_12_5` | 217 | 1 | Int |
| Player | `QUEST_LOG_13_1` | 218 | 1 | Int |
| Player | `QUEST_LOG_13_2` | 219 | 1 | Int |
| Player | `QUEST_LOG_13_3` | 220 | 2 | TwoShort |
| Player | `QUEST_LOG_13_5` | 222 | 1 | Int |
| Player | `QUEST_LOG_14_1` | 223 | 1 | Int |
| Player | `QUEST_LOG_14_2` | 224 | 1 | Int |
| Player | `QUEST_LOG_14_3` | 225 | 2 | TwoShort |
| Player | `QUEST_LOG_14_5` | 227 | 1 | Int |
| Player | `QUEST_LOG_15_1` | 228 | 1 | Int |
| Player | `QUEST_LOG_15_2` | 229 | 1 | Int |
| Player | `QUEST_LOG_15_3` | 230 | 2 | TwoShort |
| Player | `QUEST_LOG_15_5` | 232 | 1 | Int |
| Player | `QUEST_LOG_16_1` | 233 | 1 | Int |
| Player | `QUEST_LOG_16_2` | 234 | 1 | Int |
| Player | `QUEST_LOG_16_3` | 235 | 2 | TwoShort |
| Player | `QUEST_LOG_16_5` | 237 | 1 | Int |
| Player | `QUEST_LOG_17_1` | 238 | 1 | Int |
| Player | `QUEST_LOG_17_2` | 239 | 1 | Int |
| Player | `QUEST_LOG_17_3` | 240 | 2 | TwoShort |
| Player | `QUEST_LOG_17_5` | 242 | 1 | Int |
| Player | `QUEST_LOG_18_1` | 243 | 1 | Int |
| Player | `QUEST_LOG_18_2` | 244 | 1 | Int |
| Player | `QUEST_LOG_18_3` | 245 | 2 | TwoShort |
| Player | `QUEST_LOG_18_5` | 247 | 1 | Int |
| Player | `QUEST_LOG_19_1` | 248 | 1 | Int |
| Player | `QUEST_LOG_19_2` | 249 | 1 | Int |
| Player | `QUEST_LOG_19_3` | 250 | 2 | TwoShort |
| Player | `QUEST_LOG_19_5` | 252 | 1 | Int |
| Player | `QUEST_LOG_20_1` | 253 | 1 | Int |
| Player | `QUEST_LOG_20_2` | 254 | 1 | Int |
| Player | `QUEST_LOG_20_3` | 255 | 2 | TwoShort |
| Player | `QUEST_LOG_20_5` | 257 | 1 | Int |
| Player | `QUEST_LOG_21_1` | 258 | 1 | Int |
| Player | `QUEST_LOG_21_2` | 259 | 1 | Int |
| Player | `QUEST_LOG_21_3` | 260 | 2 | TwoShort |
| Player | `QUEST_LOG_21_5` | 262 | 1 | Int |
| Player | `QUEST_LOG_22_1` | 263 | 1 | Int |
| Player | `QUEST_LOG_22_2` | 264 | 1 | Int |
| Player | `QUEST_LOG_22_3` | 265 | 2 | TwoShort |
| Player | `QUEST_LOG_22_5` | 267 | 1 | Int |
| Player | `QUEST_LOG_23_1` | 268 | 1 | Int |
| Player | `QUEST_LOG_23_2` | 269 | 1 | Int |
| Player | `QUEST_LOG_23_3` | 270 | 2 | TwoShort |
| Player | `QUEST_LOG_23_5` | 272 | 1 | Int |
| Player | `QUEST_LOG_24_1` | 273 | 1 | Int |
| Player | `QUEST_LOG_24_2` | 274 | 1 | Int |
| Player | `QUEST_LOG_24_3` | 275 | 2 | TwoShort |
| Player | `QUEST_LOG_24_5` | 277 | 1 | Int |
| Player | `QUEST_LOG_25_1` | 278 | 1 | Int |
| Player | `QUEST_LOG_25_2` | 279 | 1 | Int |
| Player | `QUEST_LOG_25_3` | 280 | 2 | TwoShort |
| Player | `QUEST_LOG_25_5` | 282 | 1 | Int |
| Player | `VISIBLE_ITEM` | 283 | 38 | ArrayOfStruct |
| Player | `CHOSEN_TITLE` | 321 | 1 | Int |
| Player | `FAKE_INEBRIATION` | 322 | 1 | Int |
| Player | `FIELD_INV` | 324 | 300 | GuidArrayUsingEnum |
| Player | `FARSIGHT` | 624 | 2 | Guid |
| Player | `KNOWN_TITLES` | 626 | 2 | Guid |
| Player | `KNOWN_TITLES1` | 628 | 2 | Guid |
| Player | `KNOWN_TITLES2` | 630 | 2 | Guid |
| Player | `KNOWN_CURRENCIES` | 632 | 2 | Guid |
| Player | `XP` | 634 | 1 | Int |
| Player | `NEXT_LEVEL_XP` | 635 | 1 | Int |
| Player | `SKILL_INFO` | 636 | 384 | ArrayOfStruct |
| Player | `CHARACTER_POINTS1` | 1020 | 1 | Int |
| Player | `CHARACTER_POINTS2` | 1021 | 1 | Int |
| Player | `TRACK_CREATURES` | 1022 | 1 | Int |
| Player | `TRACK_RESOURCES` | 1023 | 1 | Int |
| Player | `BLOCK_PERCENTAGE` | 1024 | 1 | Float |
| Player | `DODGE_PERCENTAGE` | 1025 | 1 | Float |
| Player | `PARRY_PERCENTAGE` | 1026 | 1 | Float |
| Player | `EXPERTISE` | 1027 | 1 | Int |
| Player | `OFFHAND_EXPERTISE` | 1028 | 1 | Int |
| Player | `CRIT_PERCENTAGE` | 1029 | 1 | Float |
| Player | `RANGED_CRIT_PERCENTAGE` | 1030 | 1 | Float |
| Player | `OFFHAND_CRIT_PERCENTAGE` | 1031 | 1 | Float |
| Player | `SPELL_CRIT_PERCENTAGE1` | 1032 | 7 | Float |
| Player | `SHIELD_BLOCK` | 1039 | 1 | Int |
| Player | `SHIELD_BLOCK_CRIT_PERCENTAGE` | 1040 | 1 | Float |
| Player | `EXPLORED_ZONES_1` | 1041 | 128 | Bytes |
| Player | `REST_STATE_EXPERIENCE` | 1169 | 1 | Int |
| Player | `COINAGE` | 1170 | 1 | Int |
| Player | `MOD_DAMAGE_DONE_POS` | 1171 | 7 | Int |
| Player | `MOD_DAMAGE_DONE_NEG` | 1178 | 7 | Int |
| Player | `MOD_DAMAGE_DONE_PCT` | 1185 | 7 | Int |
| Player | `MOD_HEALING_DONE_POS` | 1192 | 1 | Int |
| Player | `MOD_HEALING_PCT` | 1193 | 1 | Float |
| Player | `MOD_HEALING_DONE_PCT` | 1194 | 1 | Float |
| Player | `MOD_TARGET_RESISTANCE` | 1195 | 1 | Int |
| Player | `MOD_TARGET_PHYSICAL_RESISTANCE` | 1196 | 1 | Int |
| Player | `FEATURES` | 1197 | 1 | Bytes |
| Player | `AMMO_ID` | 1198 | 1 | Int |
| Player | `SELF_RES_SPELL` | 1199 | 1 | Int |
| Player | `PVP_MEDALS` | 1200 | 1 | Int |
| Player | `BUYBACK_PRICE` | 1201 | 12 | ArrayOfInteger |
| Player | `BUYBACK_TIMESTAMP` | 1213 | 12 | ArrayOfInteger |
| Player | `KILLS` | 1225 | 1 | TwoShort |
| Player | `TODAY_CONTRIBUTION` | 1226 | 1 | Int |
| Player | `YESTERDAY_CONTRIBUTION` | 1227 | 1 | Int |
| Player | `LIFETIME_HONORABLE_KILLS` | 1228 | 1 | Int |
| Player | `FIELD_BYTES2` | 1229 | 1 | Bytes |
| Player | `WATCHED_FACTION_INDEX` | 1230 | 1 | Int |
| Player | `COMBAT_RATING_1` | 1231 | 25 | Int |
| Player | `ARENA_TEAM_INFO_1_1` | 1256 | 21 | Int |
| Player | `HONOR_CURRENCY` | 1277 | 1 | Int |
| Player | `ARENA_CURRENCY` | 1278 | 1 | Int |
| Player | `MAX_LEVEL` | 1279 | 1 | Int |
| Player | `DAILY_QUESTS_1` | 1280 | 25 | Int |
| Player | `RUNE_REGEN_1` | 1305 | 4 | Float |
| Player | `NO_REAGENT_COST_1` | 1309 | 3 | Int |
| Player | `GLYPH_SLOTS_1` | 1312 | 6 | Int |
| Player | `GLYPHS_1` | 1318 | 6 | Int |
| Player | `GLYPHS_ENABLED` | 1324 | 1 | Int |
| Player | `PET_SPELL_POWER` | 1325 | 1 | Int |
| GameObject | `CREATED_BY` | 6 | 2 | Guid |
| GameObject | `DISPLAYID` | 8 | 1 | Int |
| GameObject | `FLAGS` | 9 | 1 | Int |
| GameObject | `PARENTROTATION` | 10 | 4 | Float |
| GameObject | `DYNAMIC` | 14 | 1 | TwoShort |
| GameObject | `FACTION` | 15 | 1 | Int |
| GameObject | `LEVEL` | 16 | 1 | Int |
| GameObject | `BYTES_1` | 17 | 1 | Bytes |
| DynamicObject | `CASTER` | 6 | 2 | Guid |
| DynamicObject | `BYTES` | 8 | 1 | Bytes |
| DynamicObject | `SPELLID` | 9 | 1 | Int |
| DynamicObject | `RADIUS` | 10 | 1 | Float |
| DynamicObject | `CASTTIME` | 11 | 1 | Int |
| Corpse | `OWNER` | 6 | 2 | Guid |
| Corpse | `PARTY` | 8 | 2 | Guid |
| Corpse | `DISPLAY_ID` | 10 | 1 | Int |
| Corpse | `ITEM` | 11 | 19 | Int |
| Corpse | `BYTES_1` | 30 | 1 | Bytes |
| Corpse | `BYTES_2` | 31 | 1 | Bytes |
| Corpse | `GUILD` | 32 | 1 | Int |
| Corpse | `FLAGS` | 33 | 1 | Int |
| Corpse | `DYNAMIC_FLAGS` | 34 | 1 | Int |
