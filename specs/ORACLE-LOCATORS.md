# Exact oracle codec and receiver locators

Research companion to [COVERAGE.md](COVERAGE.md), [CONTRACT.md](CONTRACT.md),
and feature source-layout appendices. Use this index when an appendix asks to
locate a matching Wrath re-export/manual codec. All paths are relative to their
reference checkout. These are source locators, not independent byte evidence.

Pinned gtker fork: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.

A codec stored under a shared or historical-version-named module is listed
only if the Wrath/protocol-8 module actually re-exports it. This does not admit
another client version. Inspect the codec's reader, writer, size computation,
manual helpers and attached tests; shared test provenance still needs review.
Opcode-only declarations also have payload codec locators, plus unit dispatch
in the appropriate `opcodes.rs`. Neither an empty reference declaration nor a
source occurrence settles native applicability or disputed directions.

## Login protocol-8 codec locators

| Message | Exact protocol-8 codec/re-export | Source fixture cases |
| --- | --- | --- |
| `CMD_AUTH_LOGON_CHALLENGE_Client` | `wow_login_messages/src/logon/all/cmd_auth_logon_challenge_client.rs` | 1; review build provenance |
| `CMD_AUTH_LOGON_CHALLENGE_Server` | `wow_login_messages/src/logon/version_8/cmd_auth_logon_challenge_server.rs` | 7; review build provenance |
| `CMD_AUTH_LOGON_PROOF_Client` | `wow_login_messages/src/logon/version_8/cmd_auth_logon_proof_client.rs` | 4; review build provenance |
| `CMD_AUTH_LOGON_PROOF_Server` | `wow_login_messages/src/logon/version_8/cmd_auth_logon_proof_server.rs` | 2; review build provenance |
| `CMD_AUTH_RECONNECT_CHALLENGE_Client` | `wow_login_messages/src/logon/all/cmd_auth_reconnect_challenge_client.rs` | 2; review build provenance |
| `CMD_AUTH_RECONNECT_CHALLENGE_Server` | `wow_login_messages/src/logon/version_8/cmd_auth_reconnect_challenge_server.rs` | 2; review build provenance |
| `CMD_AUTH_RECONNECT_PROOF_Client` | `wow_login_messages/src/logon/version_2/cmd_auth_reconnect_proof_client.rs` | 1; review build provenance |
| `CMD_AUTH_RECONNECT_PROOF_Server` | `wow_login_messages/src/logon/version_8/cmd_auth_reconnect_proof_server.rs` | 2; review build provenance |
| `CMD_REALM_LIST_Client` | `wow_login_messages/src/logon/version_2/cmd_realm_list_client.rs` | 1; review build provenance |
| `CMD_REALM_LIST_Server` | `wow_login_messages/src/logon/version_8/cmd_realm_list_server.rs` | 2; review build provenance |
| `CMD_XFER_INITIATE` | `wow_login_messages/src/logon/version_2/cmd_xfer_initiate.rs` | 1; review build provenance |
| `CMD_XFER_DATA` | `wow_login_messages/src/logon/version_2/cmd_xfer_data.rs` | 1; review build provenance |
| `CMD_XFER_ACCEPT` | `wow_login_messages/src/logon/version_2/cmd_xfer_accept.rs` | 1; review build provenance |
| `CMD_XFER_RESUME` | `wow_login_messages/src/logon/version_2/cmd_xfer_resume.rs` | 1; review build provenance |
| `CMD_XFER_CANCEL` | `wow_login_messages/src/logon/version_2/cmd_xfer_cancel.rs` | 1; review build provenance |

Native correction: CMD_SURVEY_RESULT04 C→S has no protocol8 reference export
and no AC handler. Original SendSurveyData008CDB90/SendSurveyFailed008CDD00
establish8+u16 report bytes, owned by SPEC-003. Reviewed login inventory is16
pairs, not only15 rows of exported candidate codecs above. [Native source/
function comparisons](../docs/evidence/login-native-12340.md) and [published
crypto API limitations](../docs/evidence/srp-0.7-api.md) govern these exceptions.

## World build-matching payload codec locators

929 declaration rows cover 907 opcode values and candidate direction variants.
Direction conflicts remain governed by COVERAGE.md and their owning feature,
not the class assigned by a generated codec.

| Declaration | Opcode | Exact Wrath codec/re-export | Source fixture cases |
| --- | --- | --- | --- |
| `CMSG_BOOTME` | `0x0001` | `wow_world_messages/src/world/shared/cmsg_bootme_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_DBLOOKUP` | `0x0002` | `wow_world_messages/src/world/shared/cmsg_dblookup_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_WORLD_TELEPORT` | `0x0008` | `wow_world_messages/src/world/wrath/cmsg_world_teleport.rs` | 2; review build provenance |
| `CMSG_TELEPORT_TO_UNIT` | `0x0009` | `wow_world_messages/src/world/shared/cmsg_teleport_to_unit_vanilla_tbc_wrath.rs` | 1; review build provenance |
| `CMSG_CHAR_CREATE` | `0x0036` | `wow_world_messages/src/world/wrath/cmsg_char_create.rs` | 0; review build provenance |
| `CMSG_CHAR_ENUM` | `0x0037` | `wow_world_messages/src/world/shared/cmsg_char_enum_vanilla_tbc_wrath.rs` | 1; review build provenance |
| `CMSG_CHAR_DELETE` | `0x0038` | `wow_world_messages/src/world/shared/cmsg_char_delete_vanilla_tbc_wrath.rs` | 1; review build provenance |
| `SMSG_CHAR_CREATE` | `0x003A` | `wow_world_messages/src/world/wrath/smsg_char_create.rs` | 0; review build provenance |
| `SMSG_CHAR_ENUM` | `0x003B` | `wow_world_messages/src/world/wrath/smsg_char_enum.rs` | 0; review build provenance |
| `SMSG_CHAR_DELETE` | `0x003C` | `wow_world_messages/src/world/wrath/smsg_char_delete.rs` | 0; review build provenance |
| `CMSG_PLAYER_LOGIN` | `0x003D` | `wow_world_messages/src/world/shared/cmsg_player_login_vanilla_tbc_wrath.rs` | 1; review build provenance |
| `SMSG_NEW_WORLD` | `0x003E` | `wow_world_messages/src/world/wrath/smsg_new_world.rs` | 0; review build provenance |
| `SMSG_TRANSFER_PENDING` | `0x003F` | `wow_world_messages/src/world/wrath/smsg_transfer_pending.rs` | 0; review build provenance |
| `SMSG_TRANSFER_ABORTED` | `0x0040` | `wow_world_messages/src/world/wrath/smsg_transfer_aborted.rs` | 0; review build provenance |
| `SMSG_CHARACTER_LOGIN_FAILED` | `0x0041` | `wow_world_messages/src/world/wrath/smsg_character_login_failed.rs` | 0; review build provenance |
| `SMSG_LOGIN_SETTIMESPEED` | `0x0042` | `wow_world_messages/src/world/wrath/smsg_login_settimespeed.rs` | 0; review build provenance |
| `CMSG_PLAYER_LOGOUT` | `0x004A` | `wow_world_messages/src/world/shared/cmsg_player_logout_vanilla_tbc_wrath.rs` | 1; review build provenance |
| `CMSG_LOGOUT_REQUEST` | `0x004B` | `wow_world_messages/src/world/shared/cmsg_logout_request_vanilla_tbc_wrath.rs` | 1; review build provenance |
| `SMSG_LOGOUT_RESPONSE` | `0x004C` | `wow_world_messages/src/world/shared/smsg_logout_response_vanilla_tbc_wrath.rs` | 1; review build provenance |
| `SMSG_LOGOUT_COMPLETE` | `0x004D` | `wow_world_messages/src/world/shared/smsg_logout_complete_vanilla_tbc_wrath.rs` | 1; review build provenance |
| `CMSG_LOGOUT_CANCEL` | `0x004E` | `wow_world_messages/src/world/shared/cmsg_logout_cancel_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_LOGOUT_CANCEL_ACK` | `0x004F` | `wow_world_messages/src/world/shared/smsg_logout_cancel_ack_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_NAME_QUERY` | `0x0050` | `wow_world_messages/src/world/shared/cmsg_name_query_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_NAME_QUERY_RESPONSE` | `0x0051` | `wow_world_messages/src/world/wrath/smsg_name_query_response.rs` | 0; review build provenance |
| `CMSG_PET_NAME_QUERY` | `0x0052` | `wow_world_messages/src/world/shared/cmsg_pet_name_query_vanilla_tbc_wrath.rs` | 1; review build provenance |
| `SMSG_PET_NAME_QUERY_RESPONSE` | `0x0053` | `wow_world_messages/src/world/shared/smsg_pet_name_query_response_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_GUILD_QUERY` | `0x0054` | `wow_world_messages/src/world/shared/cmsg_guild_query_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_GUILD_QUERY_RESPONSE` | `0x0055` | `wow_world_messages/src/world/shared/smsg_guild_query_response_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_ITEM_QUERY_SINGLE` | `0x0056` | `wow_world_messages/src/world/shared/cmsg_item_query_single_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_ITEM_QUERY_SINGLE_RESPONSE` | `0x0058` | `wow_world_messages/src/world/wrath/smsg_item_query_single_response.rs` | 0; review build provenance |
| `CMSG_PAGE_TEXT_QUERY` | `0x005A` | `wow_world_messages/src/world/shared/cmsg_page_text_query_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_PAGE_TEXT_QUERY_RESPONSE` | `0x005B` | `wow_world_messages/src/world/shared/smsg_page_text_query_response_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_QUEST_QUERY` | `0x005C` | `wow_world_messages/src/world/shared/cmsg_quest_query_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_QUEST_QUERY_RESPONSE` | `0x005D` | `wow_world_messages/src/world/wrath/smsg_quest_query_response.rs` | 0; review build provenance |
| `CMSG_GAMEOBJECT_QUERY` | `0x005E` | `wow_world_messages/src/world/shared/cmsg_gameobject_query_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_GAMEOBJECT_QUERY_RESPONSE` | `0x005F` | `wow_world_messages/src/world/wrath/smsg_gameobject_query_response.rs` | 0; review build provenance |
| `CMSG_CREATURE_QUERY` | `0x0060` | `wow_world_messages/src/world/shared/cmsg_creature_query_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_CREATURE_QUERY_RESPONSE` | `0x0061` | `wow_world_messages/src/world/wrath/smsg_creature_query_response.rs` | 0; review build provenance |
| `CMSG_WHO` | `0x0062` | `wow_world_messages/src/world/shared/cmsg_who_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_WHO` | `0x0063` | `wow_world_messages/src/world/wrath/smsg_who.rs` | 0; review build provenance |
| `CMSG_WHOIS` | `0x0064` | `wow_world_messages/src/world/shared/cmsg_whois_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_WHOIS` | `0x0065` | `wow_world_messages/src/world/shared/smsg_whois_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_CONTACT_LIST` | `0x0066` | `wow_world_messages/src/world/shared/cmsg_contact_list_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_CONTACT_LIST` | `0x0067` | `wow_world_messages/src/world/wrath/smsg_contact_list.rs` | 0; review build provenance |
| `SMSG_FRIEND_STATUS` | `0x0068` | `wow_world_messages/src/world/wrath/smsg_friend_status.rs` | 0; review build provenance |
| `CMSG_ADD_FRIEND` | `0x0069` | `wow_world_messages/src/world/shared/cmsg_add_friend_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_DEL_FRIEND` | `0x006A` | `wow_world_messages/src/world/shared/cmsg_del_friend_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_SET_CONTACT_NOTES` | `0x006B` | `wow_world_messages/src/world/shared/cmsg_set_contact_notes_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_ADD_IGNORE` | `0x006C` | `wow_world_messages/src/world/shared/cmsg_add_ignore_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_DEL_IGNORE` | `0x006D` | `wow_world_messages/src/world/shared/cmsg_del_ignore_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_GROUP_INVITE` | `0x006E` | `wow_world_messages/src/world/wrath/cmsg_group_invite.rs` | 0; review build provenance |
| `SMSG_GROUP_INVITE` | `0x006F` | `wow_world_messages/src/world/wrath/smsg_group_invite.rs` | 0; review build provenance |
| `CMSG_GROUP_CANCEL` | `0x0070` | `wow_world_messages/src/world/shared/cmsg_group_cancel_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_GROUP_ACCEPT` | `0x0072` | `wow_world_messages/src/world/wrath/cmsg_group_accept.rs` | 0; review build provenance |
| `CMSG_GROUP_DECLINE` | `0x0073` | `wow_world_messages/src/world/shared/cmsg_group_decline_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_GROUP_DECLINE` | `0x0074` | `wow_world_messages/src/world/shared/smsg_group_decline_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_GROUP_UNINVITE` | `0x0075` | `wow_world_messages/src/world/shared/cmsg_group_uninvite_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_GROUP_UNINVITE_GUID` | `0x0076` | `wow_world_messages/src/world/wrath/cmsg_group_uninvite_guid.rs` | 0; review build provenance |
| `SMSG_GROUP_UNINVITE` | `0x0077` | `wow_world_messages/src/world/shared/smsg_group_uninvite_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_GROUP_SET_LEADER` | `0x0078` | `wow_world_messages/src/world/shared/cmsg_group_set_leader_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_GROUP_SET_LEADER` | `0x0079` | `wow_world_messages/src/world/shared/smsg_group_set_leader_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_LOOT_METHOD` | `0x007A` | `wow_world_messages/src/world/wrath/cmsg_loot_method.rs` | 0; review build provenance |
| `CMSG_GROUP_DISBAND` | `0x007B` | `wow_world_messages/src/world/shared/cmsg_group_disband_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_GROUP_DESTROYED` | `0x007C` | `wow_world_messages/src/world/shared/smsg_group_destroyed_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_GROUP_LIST` | `0x007D` | `wow_world_messages/src/world/wrath/smsg_group_list.rs` | 0; review build provenance |
| `SMSG_PARTY_MEMBER_STATS` | `0x007E` | `wow_world_messages/src/world/wrath/smsg_party_member_stats.rs` | 0; review build provenance |
| `SMSG_PARTY_COMMAND_RESULT` | `0x007F` | `wow_world_messages/src/world/wrath/smsg_party_command_result.rs` | 0; review build provenance |
| `CMSG_GUILD_CREATE` | `0x0081` | `wow_world_messages/src/world/shared/cmsg_guild_create_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_GUILD_INVITE` | `0x0082` | `wow_world_messages/src/world/shared/cmsg_guild_invite_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_GUILD_INVITE` | `0x0083` | `wow_world_messages/src/world/shared/smsg_guild_invite_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_GUILD_ACCEPT` | `0x0084` | `wow_world_messages/src/world/shared/cmsg_guild_accept_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_GUILD_DECLINE` | `0x0085` | `wow_world_messages/src/world/shared/cmsg_guild_decline_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_GUILD_DECLINE` | `0x0086` | `wow_world_messages/src/world/shared/smsg_guild_decline_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_GUILD_INFO` | `0x0087` | `wow_world_messages/src/world/shared/cmsg_guild_info_vanilla_tbc_wrath.rs`, `wow_world_messages/src/world/shared/cmsg_guild_info_text_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_GUILD_INFO` | `0x0088` | `wow_world_messages/src/world/wrath/smsg_guild_info.rs` | 0; review build provenance |
| `CMSG_GUILD_ROSTER` | `0x0089` | `wow_world_messages/src/world/shared/cmsg_guild_roster_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_GUILD_ROSTER` | `0x008A` | `wow_world_messages/src/world/wrath/smsg_guild_roster.rs` | 0; review build provenance |
| `CMSG_GUILD_PROMOTE` | `0x008B` | `wow_world_messages/src/world/shared/cmsg_guild_promote_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_GUILD_DEMOTE` | `0x008C` | `wow_world_messages/src/world/shared/cmsg_guild_demote_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_GUILD_LEAVE` | `0x008D` | `wow_world_messages/src/world/shared/cmsg_guild_leave_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_GUILD_REMOVE` | `0x008E` | `wow_world_messages/src/world/shared/cmsg_guild_remove_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_GUILD_DISBAND` | `0x008F` | `wow_world_messages/src/world/shared/cmsg_guild_disband_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_GUILD_LEADER` | `0x0090` | `wow_world_messages/src/world/shared/cmsg_guild_leader_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_GUILD_MOTD` | `0x0091` | `wow_world_messages/src/world/shared/cmsg_guild_motd_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_GUILD_EVENT` | `0x0092` | `wow_world_messages/src/world/shared/smsg_guild_event_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_GUILD_COMMAND_RESULT` | `0x0093` | `wow_world_messages/src/world/wrath/smsg_guild_command_result.rs` | 0; review build provenance |
| `CMSG_MESSAGECHAT` | `0x0095` | `wow_world_messages/src/world/wrath/cmsg_messagechat.rs` | 0; review build provenance |
| `SMSG_MESSAGECHAT` | `0x0096` | `wow_world_messages/src/world/wrath/smsg_messagechat.rs` | 0; review build provenance |
| `CMSG_JOIN_CHANNEL` | `0x0097` | `wow_world_messages/src/world/shared/cmsg_join_channel_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_LEAVE_CHANNEL` | `0x0098` | `wow_world_messages/src/world/shared/cmsg_leave_channel_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_CHANNEL_NOTIFY` | `0x0099` | `wow_world_messages/src/world/shared/smsg_channel_notify_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_CHANNEL_LIST` | `0x009A` | `wow_world_messages/src/world/shared/cmsg_channel_list_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_CHANNEL_LIST` | `0x009B` | `wow_world_messages/src/world/shared/smsg_channel_list_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_CHANNEL_PASSWORD` | `0x009C` | `wow_world_messages/src/world/shared/cmsg_channel_password_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_CHANNEL_SET_OWNER` | `0x009D` | `wow_world_messages/src/world/shared/cmsg_channel_set_owner_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_CHANNEL_OWNER` | `0x009E` | `wow_world_messages/src/world/shared/cmsg_channel_owner_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_CHANNEL_MODERATOR` | `0x009F` | `wow_world_messages/src/world/shared/cmsg_channel_moderator_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_CHANNEL_UNMODERATOR` | `0x00A0` | `wow_world_messages/src/world/shared/cmsg_channel_unmoderator_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_CHANNEL_MUTE` | `0x00A1` | `wow_world_messages/src/world/shared/cmsg_channel_mute_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_CHANNEL_UNMUTE` | `0x00A2` | `wow_world_messages/src/world/shared/cmsg_channel_unmute_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_CHANNEL_INVITE` | `0x00A3` | `wow_world_messages/src/world/shared/cmsg_channel_invite_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_CHANNEL_KICK` | `0x00A4` | `wow_world_messages/src/world/shared/cmsg_channel_kick_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_CHANNEL_BAN` | `0x00A5` | `wow_world_messages/src/world/shared/cmsg_channel_ban_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_CHANNEL_UNBAN` | `0x00A6` | `wow_world_messages/src/world/shared/cmsg_channel_unban_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_CHANNEL_ANNOUNCEMENTS` | `0x00A7` | `wow_world_messages/src/world/shared/cmsg_channel_announcements_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_CHANNEL_MODERATE` | `0x00A8` | `wow_world_messages/src/world/shared/cmsg_channel_moderate_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_UPDATE_OBJECT` | `0x00A9` | `wow_world_messages/src/world/wrath/smsg_update_object.rs` | 2; review build provenance |
| `SMSG_DESTROY_OBJECT` | `0x00AA` | `wow_world_messages/src/world/wrath/smsg_destroy_object.rs` | 0; review build provenance |
| `CMSG_USE_ITEM` | `0x00AB` | `wow_world_messages/src/world/wrath/cmsg_use_item.rs` | 0; review build provenance |
| `CMSG_OPEN_ITEM` | `0x00AC` | `wow_world_messages/src/world/shared/cmsg_open_item_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_READ_ITEM` | `0x00AD` | `wow_world_messages/src/world/shared/cmsg_read_item_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_READ_ITEM_OK` | `0x00AE` | `wow_world_messages/src/world/shared/smsg_read_item_ok_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_READ_ITEM_FAILED` | `0x00AF` | `wow_world_messages/src/world/shared/smsg_read_item_failed_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_ITEM_COOLDOWN` | `0x00B0` | `wow_world_messages/src/world/shared/smsg_item_cooldown_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_GAMEOBJ_USE` | `0x00B1` | `wow_world_messages/src/world/shared/cmsg_gameobj_use_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_GAMEOBJECT_CUSTOM_ANIM` | `0x00B3` | `wow_world_messages/src/world/shared/smsg_gameobject_custom_anim_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_AREATRIGGER` | `0x00B4` | `wow_world_messages/src/world/shared/cmsg_areatrigger_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `MSG_MOVE_START_FORWARD` | `0x00B5` | `wow_world_messages/src/world/wrath/msg_move_start_forward.rs` | 0; review build provenance |
| `MSG_MOVE_START_BACKWARD` | `0x00B6` | `wow_world_messages/src/world/wrath/msg_move_start_backward.rs` | 0; review build provenance |
| `MSG_MOVE_STOP` | `0x00B7` | `wow_world_messages/src/world/wrath/msg_move_stop.rs` | 0; review build provenance |
| `MSG_MOVE_START_STRAFE_LEFT` | `0x00B8` | `wow_world_messages/src/world/wrath/msg_move_start_strafe_left.rs` | 0; review build provenance |
| `MSG_MOVE_START_STRAFE_RIGHT` | `0x00B9` | `wow_world_messages/src/world/wrath/msg_move_start_strafe_right.rs` | 0; review build provenance |
| `MSG_MOVE_STOP_STRAFE` | `0x00BA` | `wow_world_messages/src/world/wrath/msg_move_stop_strafe.rs` | 0; review build provenance |
| `MSG_MOVE_JUMP` | `0x00BB` | `wow_world_messages/src/world/wrath/msg_move_jump.rs` | 0; review build provenance |
| `MSG_MOVE_START_TURN_LEFT` | `0x00BC` | `wow_world_messages/src/world/wrath/msg_move_start_turn_left.rs` | 0; review build provenance |
| `MSG_MOVE_START_TURN_RIGHT` | `0x00BD` | `wow_world_messages/src/world/wrath/msg_move_start_turn_right.rs` | 0; review build provenance |
| `MSG_MOVE_STOP_TURN` | `0x00BE` | `wow_world_messages/src/world/wrath/msg_move_stop_turn.rs` | 0; review build provenance |
| `MSG_MOVE_START_PITCH_UP` | `0x00BF` | `wow_world_messages/src/world/wrath/msg_move_start_pitch_up.rs` | 0; review build provenance |
| `MSG_MOVE_START_PITCH_DOWN` | `0x00C0` | `wow_world_messages/src/world/wrath/msg_move_start_pitch_down.rs` | 0; review build provenance |
| `MSG_MOVE_STOP_PITCH` | `0x00C1` | `wow_world_messages/src/world/wrath/msg_move_stop_pitch.rs` | 0; review build provenance |
| `MSG_MOVE_SET_RUN_MODE` | `0x00C2` | `wow_world_messages/src/world/wrath/msg_move_set_run_mode.rs` | 0; review build provenance |
| `MSG_MOVE_SET_WALK_MODE` | `0x00C3` | `wow_world_messages/src/world/wrath/msg_move_set_walk_mode.rs` | 0; review build provenance |
| `MSG_MOVE_TELEPORT_Server` | `0x00C5` | `wow_world_messages/src/world/wrath/msg_move_teleport_server.rs` | 0; review build provenance |
| `MSG_MOVE_TELEPORT_CHEAT_Server` | `0x00C6` | `wow_world_messages/src/world/shared/msg_move_teleport_cheat_server_tbc_wrath.rs` | 0; review build provenance |
| `MSG_MOVE_TELEPORT_ACK_Client` | `0x00C7` | `wow_world_messages/src/world/shared/msg_move_teleport_ack_client_vanilla_tbc_wrath.rs` | 1; review build provenance |
| `MSG_MOVE_TELEPORT_ACK_Server` | `0x00C7` | `wow_world_messages/src/world/wrath/msg_move_teleport_ack_server.rs` | 0; review build provenance |
| `MSG_MOVE_FALL_LAND` | `0x00C9` | `wow_world_messages/src/world/wrath/msg_move_fall_land.rs` | 0; review build provenance |
| `MSG_MOVE_START_SWIM` | `0x00CA` | `wow_world_messages/src/world/wrath/msg_move_start_swim.rs` | 0; review build provenance |
| `MSG_MOVE_STOP_SWIM` | `0x00CB` | `wow_world_messages/src/world/wrath/msg_move_stop_swim.rs` | 0; review build provenance |
| `MSG_MOVE_SET_FACING` | `0x00DA` | `wow_world_messages/src/world/wrath/msg_move_set_facing.rs` | 0; review build provenance |
| `MSG_MOVE_SET_PITCH` | `0x00DB` | `wow_world_messages/src/world/wrath/msg_move_set_pitch.rs` | 0; review build provenance |
| `MSG_MOVE_WORLDPORT_ACK` | `0x00DC` | `wow_world_messages/src/world/shared/msg_move_worldport_ack_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_MONSTER_MOVE` | `0x00DD` | `wow_world_messages/src/world/wrath/smsg_monster_move.rs` | 8; review build provenance |
| `SMSG_MOVE_WATER_WALK` | `0x00DE` | `wow_world_messages/src/world/shared/smsg_move_water_walk_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_MOVE_LAND_WALK` | `0x00DF` | `wow_world_messages/src/world/shared/smsg_move_land_walk_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_MOVE_SET_RAW_POSITION` | `0x00E1` | `wow_world_messages/src/world/shared/cmsg_move_set_raw_position_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_FORCE_RUN_SPEED_CHANGE` | `0x00E2` | `wow_world_messages/src/world/shared/smsg_force_run_speed_change_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_FORCE_RUN_SPEED_CHANGE_ACK` | `0x00E3` | `wow_world_messages/src/world/wrath/cmsg_force_run_speed_change_ack.rs` | 0; review build provenance |
| `SMSG_FORCE_RUN_BACK_SPEED_CHANGE` | `0x00E4` | `wow_world_messages/src/world/shared/smsg_force_run_back_speed_change_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_FORCE_RUN_BACK_SPEED_CHANGE_ACK` | `0x00E5` | `wow_world_messages/src/world/wrath/cmsg_force_run_back_speed_change_ack.rs` | 0; review build provenance |
| `SMSG_FORCE_SWIM_SPEED_CHANGE` | `0x00E6` | `wow_world_messages/src/world/shared/smsg_force_swim_speed_change_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_FORCE_SWIM_SPEED_CHANGE_ACK` | `0x00E7` | `wow_world_messages/src/world/wrath/cmsg_force_swim_speed_change_ack.rs` | 0; review build provenance |
| `SMSG_FORCE_MOVE_ROOT` | `0x00E8` | `wow_world_messages/src/world/wrath/smsg_force_move_root.rs` | 0; review build provenance |
| `CMSG_FORCE_MOVE_ROOT_ACK` | `0x00E9` | `wow_world_messages/src/world/wrath/cmsg_force_move_root_ack.rs` | 0; review build provenance |
| `SMSG_FORCE_MOVE_UNROOT` | `0x00EA` | `wow_world_messages/src/world/wrath/smsg_force_move_unroot.rs` | 0; review build provenance |
| `CMSG_FORCE_MOVE_UNROOT_ACK` | `0x00EB` | `wow_world_messages/src/world/wrath/cmsg_force_move_unroot_ack.rs` | 0; review build provenance |
| `MSG_MOVE_ROOT_Server` | `0x00EC` | `wow_world_messages/src/world/wrath/msg_move_root_server.rs` | 0; review build provenance |
| `MSG_MOVE_UNROOT_Server` | `0x00ED` | `wow_world_messages/src/world/wrath/msg_move_unroot_server.rs` | 0; review build provenance |
| `MSG_MOVE_HEARTBEAT` | `0x00EE` | `wow_world_messages/src/world/wrath/msg_move_heartbeat.rs` | 0; review build provenance |
| `SMSG_MOVE_KNOCK_BACK` | `0x00EF` | `wow_world_messages/src/world/shared/smsg_move_knock_back_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_MOVE_KNOCK_BACK_ACK` | `0x00F0` | `wow_world_messages/src/world/wrath/cmsg_move_knock_back_ack.rs` | 0; review build provenance |
| `MSG_MOVE_KNOCK_BACK_Server` | `0x00F1` | `wow_world_messages/src/world/wrath/msg_move_knock_back_server.rs` | 0; review build provenance |
| `SMSG_MOVE_FEATHER_FALL` | `0x00F2` | `wow_world_messages/src/world/shared/smsg_move_feather_fall_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_MOVE_NORMAL_FALL` | `0x00F3` | `wow_world_messages/src/world/shared/smsg_move_normal_fall_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_MOVE_SET_HOVER` | `0x00F4` | `wow_world_messages/src/world/shared/smsg_move_set_hover_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_MOVE_UNSET_HOVER` | `0x00F5` | `wow_world_messages/src/world/shared/smsg_move_unset_hover_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_MOVE_HOVER_ACK` | `0x00F6` | `wow_world_messages/src/world/wrath/cmsg_move_hover_ack.rs` | 0; review build provenance |
| `MSG_MOVE_HOVER` | `0x00F7` | `wow_world_messages/src/world/wrath/msg_move_hover.rs` | 0; review build provenance |
| `SMSG_TRIGGER_CINEMATIC` | `0x00FA` | `wow_world_messages/src/world/wrath/smsg_trigger_cinematic.rs` | 0; review build provenance |
| `CMSG_NEXT_CINEMATIC_CAMERA` | `0x00FB` | `wow_world_messages/src/world/shared/cmsg_next_cinematic_camera_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_COMPLETE_CINEMATIC` | `0x00FC` | `wow_world_messages/src/world/shared/cmsg_complete_cinematic_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_TUTORIAL_FLAGS` | `0x00FD` | `wow_world_messages/src/world/shared/smsg_tutorial_flags_vanilla_tbc_wrath.rs` | 1; review build provenance |
| `CMSG_TUTORIAL_FLAG` | `0x00FE` | `wow_world_messages/src/world/shared/cmsg_tutorial_flag_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_TUTORIAL_CLEAR` | `0x00FF` | `wow_world_messages/src/world/shared/cmsg_tutorial_clear_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_TUTORIAL_RESET` | `0x0100` | `wow_world_messages/src/world/shared/cmsg_tutorial_reset_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_STANDSTATECHANGE` | `0x0101` | `wow_world_messages/src/world/shared/cmsg_standstatechange_vanilla_tbc_wrath.rs` | 1; review build provenance |
| `CMSG_EMOTE` | `0x0102` | `wow_world_messages/src/world/wrath/cmsg_emote.rs` | 0; review build provenance |
| `SMSG_EMOTE` | `0x0103` | `wow_world_messages/src/world/wrath/smsg_emote.rs` | 0; review build provenance |
| `CMSG_TEXT_EMOTE` | `0x0104` | `wow_world_messages/src/world/wrath/cmsg_text_emote.rs` | 0; review build provenance |
| `SMSG_TEXT_EMOTE` | `0x0105` | `wow_world_messages/src/world/wrath/smsg_text_emote.rs` | 0; review build provenance |
| `CMSG_AUTOSTORE_LOOT_ITEM` | `0x0108` | `wow_world_messages/src/world/shared/cmsg_autostore_loot_item_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_AUTOEQUIP_ITEM` | `0x010A` | `wow_world_messages/src/world/shared/cmsg_autoequip_item_vanilla_tbc_wrath.rs`, `wow_world_messages/src/world/shared/cmsg_autoequip_item_slot_vanilla_tbc_wrath.rs` | 1; review build provenance |
| `CMSG_AUTOSTORE_BAG_ITEM` | `0x010B` | `wow_world_messages/src/world/shared/cmsg_autostore_bag_item_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_SWAP_ITEM` | `0x010C` | `wow_world_messages/src/world/shared/cmsg_swap_item_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_SWAP_INV_ITEM` | `0x010D` | `wow_world_messages/src/world/wrath/cmsg_swap_inv_item.rs` | 1; review build provenance |
| `CMSG_SPLIT_ITEM` | `0x010E` | `wow_world_messages/src/world/wrath/cmsg_split_item.rs` | 0; review build provenance |
| `CMSG_AUTOEQUIP_ITEM_SLOT` | `0x010F` | `wow_world_messages/src/world/shared/cmsg_autoequip_item_slot_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_DESTROYITEM` | `0x0111` | `wow_world_messages/src/world/shared/cmsg_destroyitem_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_INVENTORY_CHANGE_FAILURE` | `0x0112` | `wow_world_messages/src/world/wrath/smsg_inventory_change_failure.rs` | 0; review build provenance |
| `CMSG_INSPECT` | `0x0114` | `wow_world_messages/src/world/shared/cmsg_inspect_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_INITIATE_TRADE` | `0x0116` | `wow_world_messages/src/world/shared/cmsg_initiate_trade_vanilla_tbc_wrath.rs` | 1; review build provenance |
| `CMSG_BEGIN_TRADE` | `0x0117` | `wow_world_messages/src/world/shared/cmsg_begin_trade_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_BUSY_TRADE` | `0x0118` | `wow_world_messages/src/world/shared/cmsg_busy_trade_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_IGNORE_TRADE` | `0x0119` | `wow_world_messages/src/world/shared/cmsg_ignore_trade_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_ACCEPT_TRADE` | `0x011A` | `wow_world_messages/src/world/shared/cmsg_accept_trade_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_UNACCEPT_TRADE` | `0x011B` | `wow_world_messages/src/world/shared/cmsg_unaccept_trade_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_CANCEL_TRADE` | `0x011C` | `wow_world_messages/src/world/shared/cmsg_cancel_trade_vanilla_tbc_wrath.rs` | 1; review build provenance |
| `CMSG_SET_TRADE_ITEM` | `0x011D` | `wow_world_messages/src/world/shared/cmsg_set_trade_item_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_CLEAR_TRADE_ITEM` | `0x011E` | `wow_world_messages/src/world/shared/cmsg_clear_trade_item_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_SET_TRADE_GOLD` | `0x011F` | `wow_world_messages/src/world/shared/cmsg_set_trade_gold_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_TRADE_STATUS` | `0x0120` | `wow_world_messages/src/world/wrath/smsg_trade_status.rs`, `wow_world_messages/src/world/shared/smsg_trade_status_extended_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_TRADE_STATUS_EXTENDED` | `0x0121` | `wow_world_messages/src/world/shared/smsg_trade_status_extended_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_INITIALIZE_FACTIONS` | `0x0122` | `wow_world_messages/src/world/wrath/smsg_initialize_factions.rs` | 0; review build provenance |
| `SMSG_SET_FACTION_VISIBLE` | `0x0123` | `wow_world_messages/src/world/wrath/smsg_set_faction_visible.rs` | 0; review build provenance |
| `SMSG_SET_FACTION_STANDING` | `0x0124` | `wow_world_messages/src/world/wrath/smsg_set_faction_standing.rs` | 0; review build provenance |
| `CMSG_SET_FACTION_ATWAR` | `0x0125` | `wow_world_messages/src/world/wrath/cmsg_set_faction_atwar.rs` | 0; review build provenance |
| `SMSG_SET_PROFICIENCY` | `0x0127` | `wow_world_messages/src/world/wrath/smsg_set_proficiency.rs` | 0; review build provenance |
| `CMSG_SET_ACTION_BUTTON` | `0x0128` | `wow_world_messages/src/world/shared/cmsg_set_action_button_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_ACTION_BUTTONS` | `0x0129` | `wow_world_messages/src/world/wrath/smsg_action_buttons.rs` | 0; review build provenance |
| `SMSG_INITIAL_SPELLS` | `0x012A` | `wow_world_messages/src/world/wrath/smsg_initial_spells.rs` | 0; review build provenance |
| `SMSG_LEARNED_SPELL` | `0x012B` | `wow_world_messages/src/world/wrath/smsg_learned_spell.rs` | 0; review build provenance |
| `SMSG_SUPERCEDED_SPELL` | `0x012C` | `wow_world_messages/src/world/wrath/smsg_superceded_spell.rs` | 0; review build provenance |
| `CMSG_CAST_SPELL` | `0x012E` | `wow_world_messages/src/world/wrath/cmsg_cast_spell.rs` | 0; review build provenance |
| `CMSG_CANCEL_CAST` | `0x012F` | `wow_world_messages/src/world/shared/cmsg_cancel_cast_vanilla_tbc_wrath.rs` | 2; review build provenance |
| `SMSG_CAST_FAILED` | `0x0130` | `wow_world_messages/src/world/wrath/smsg_cast_failed.rs` | 0; review build provenance |
| `SMSG_SPELL_START` | `0x0131` | `wow_world_messages/src/world/wrath/smsg_spell_start.rs` | 0; review build provenance |
| `SMSG_SPELL_GO` | `0x0132` | `wow_world_messages/src/world/wrath/smsg_spell_go.rs` | 0; review build provenance |
| `SMSG_SPELL_FAILURE` | `0x0133` | `wow_world_messages/src/world/wrath/smsg_spell_failure.rs` | 0; review build provenance |
| `SMSG_SPELL_COOLDOWN` | `0x0134` | `wow_world_messages/src/world/shared/smsg_spell_cooldown_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_COOLDOWN_EVENT` | `0x0135` | `wow_world_messages/src/world/shared/smsg_cooldown_event_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_CANCEL_AURA` | `0x0136` | `wow_world_messages/src/world/shared/cmsg_cancel_aura_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_PET_CAST_FAILED` | `0x0138` | `wow_world_messages/src/world/wrath/smsg_pet_cast_failed.rs` | 0; review build provenance |
| `MSG_CHANNEL_START_Server` | `0x0139` | `wow_world_messages/src/world/shared/msg_channel_start_server_tbc_wrath.rs` | 0; review build provenance |
| `MSG_CHANNEL_UPDATE_Server` | `0x013A` | `wow_world_messages/src/world/shared/msg_channel_update_server_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_CANCEL_CHANNELLING` | `0x013B` | `wow_world_messages/src/world/shared/cmsg_cancel_channelling_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_AI_REACTION` | `0x013C` | `wow_world_messages/src/world/shared/smsg_ai_reaction_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_SET_SELECTION` | `0x013D` | `wow_world_messages/src/world/shared/cmsg_set_selection_vanilla_tbc_wrath.rs` | 1; review build provenance |
| `CMSG_DELETEEQUIPMENT_SET` | `0x013E` | `wow_world_messages/src/world/wrath/cmsg_deleteequipment_set.rs` | 0; review build provenance |
| `CMSG_INSTANCE_LOCK_RESPONSE` | `0x013F` | `wow_world_messages/src/world/wrath/cmsg_instance_lock_response.rs` | 0; review build provenance |
| `CMSG_ATTACKSWING` | `0x0141` | `wow_world_messages/src/world/shared/cmsg_attackswing_vanilla_tbc_wrath.rs` | 1; review build provenance |
| `CMSG_ATTACKSTOP` | `0x0142` | `wow_world_messages/src/world/shared/cmsg_attackstop_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_ATTACKSTART` | `0x0143` | `wow_world_messages/src/world/shared/smsg_attackstart_vanilla_tbc_wrath.rs` | 1; review build provenance |
| `SMSG_ATTACKSTOP` | `0x0144` | `wow_world_messages/src/world/shared/smsg_attackstop_vanilla_tbc_wrath.rs` | 1; review build provenance |
| `SMSG_ATTACKSWING_NOTINRANGE` | `0x0145` | `wow_world_messages/src/world/shared/smsg_attackswing_notinrange_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_ATTACKSWING_BADFACING` | `0x0146` | `wow_world_messages/src/world/shared/smsg_attackswing_badfacing_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_INSTANCE_LOCK_WARNING_QUERY` | `0x0147` | `wow_world_messages/src/world/wrath/smsg_instance_lock_warning_query.rs` | 0; review build provenance |
| `SMSG_ATTACKSWING_DEADTARGET` | `0x0148` | `wow_world_messages/src/world/shared/smsg_attackswing_deadtarget_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_ATTACKSWING_CANT_ATTACK` | `0x0149` | `wow_world_messages/src/world/shared/smsg_attackswing_cant_attack_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_ATTACKERSTATEUPDATE` | `0x014A` | `wow_world_messages/src/world/wrath/smsg_attackerstateupdate.rs` | 0; review build provenance |
| `SMSG_CANCEL_COMBAT` | `0x014E` | `wow_world_messages/src/world/shared/smsg_cancel_combat_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_SPELLHEALLOG` | `0x0150` | `wow_world_messages/src/world/wrath/smsg_spellheallog.rs` | 0; review build provenance |
| `SMSG_SPELLENERGIZELOG` | `0x0151` | `wow_world_messages/src/world/wrath/smsg_spellenergizelog.rs` | 0; review build provenance |
| `SMSG_BREAK_TARGET` | `0x0152` | `wow_world_messages/src/world/wrath/smsg_break_target.rs` | 0; review build provenance |
| `SMSG_BINDPOINTUPDATE` | `0x0155` | `wow_world_messages/src/world/wrath/smsg_bindpointupdate.rs` | 0; review build provenance |
| `SMSG_PLAYERBOUND` | `0x0158` | `wow_world_messages/src/world/wrath/smsg_playerbound.rs` | 0; review build provenance |
| `SMSG_CLIENT_CONTROL_UPDATE` | `0x0159` | `wow_world_messages/src/world/shared/smsg_client_control_update_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_REPOP_REQUEST` | `0x015A` | `wow_world_messages/src/world/shared/cmsg_repop_request_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_RESURRECT_REQUEST` | `0x015B` | `wow_world_messages/src/world/shared/smsg_resurrect_request_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_RESURRECT_RESPONSE` | `0x015C` | `wow_world_messages/src/world/shared/cmsg_resurrect_response_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_LOOT` | `0x015D` | `wow_world_messages/src/world/shared/cmsg_loot_vanilla_tbc_wrath.rs`, `wow_world_messages/src/world/shared/cmsg_loot_master_give_vanilla_tbc_wrath.rs`, `wow_world_messages/src/world/shared/cmsg_loot_money_vanilla_tbc_wrath.rs`, `wow_world_messages/src/world/shared/cmsg_loot_release_vanilla_tbc_wrath.rs`, `wow_world_messages/src/world/shared/cmsg_loot_roll_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_LOOT_MONEY` | `0x015E` | `wow_world_messages/src/world/shared/cmsg_loot_money_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_LOOT_RELEASE` | `0x015F` | `wow_world_messages/src/world/shared/cmsg_loot_release_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_LOOT_RESPONSE` | `0x0160` | `wow_world_messages/src/world/wrath/smsg_loot_response.rs` | 1; review build provenance |
| `SMSG_LOOT_RELEASE_RESPONSE` | `0x0161` | `wow_world_messages/src/world/shared/smsg_loot_release_response_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_LOOT_REMOVED` | `0x0162` | `wow_world_messages/src/world/shared/smsg_loot_removed_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_LOOT_MONEY_NOTIFY` | `0x0163` | `wow_world_messages/src/world/wrath/smsg_loot_money_notify.rs` | 0; review build provenance |
| `SMSG_LOOT_CLEAR_MONEY` | `0x0165` | `wow_world_messages/src/world/shared/smsg_loot_clear_money_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_ITEM_PUSH_RESULT` | `0x0166` | `wow_world_messages/src/world/shared/smsg_item_push_result_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_DUEL_REQUESTED` | `0x0167` | `wow_world_messages/src/world/shared/smsg_duel_requested_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_DUEL_OUTOFBOUNDS` | `0x0168` | `wow_world_messages/src/world/shared/smsg_duel_outofbounds_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_DUEL_INBOUNDS` | `0x0169` | `wow_world_messages/src/world/shared/smsg_duel_inbounds_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_DUEL_COMPLETE` | `0x016A` | `wow_world_messages/src/world/shared/smsg_duel_complete_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_DUEL_WINNER` | `0x016B` | `wow_world_messages/src/world/shared/smsg_duel_winner_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_DUEL_ACCEPTED` | `0x016C` | `wow_world_messages/src/world/shared/cmsg_duel_accepted_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_DUEL_CANCELLED` | `0x016D` | `wow_world_messages/src/world/shared/cmsg_duel_cancelled_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_MOUNTRESULT` | `0x016E` | `wow_world_messages/src/world/shared/smsg_mountresult_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_MOUNTSPECIAL_ANIM` | `0x0171` | `wow_world_messages/src/world/shared/cmsg_mountspecial_anim_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_MOUNTSPECIAL_ANIM` | `0x0172` | `wow_world_messages/src/world/shared/smsg_mountspecial_anim_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_PET_TAME_FAILURE` | `0x0173` | `wow_world_messages/src/world/wrath/smsg_pet_tame_failure.rs` | 0; review build provenance |
| `CMSG_PET_SET_ACTION` | `0x0174` | `wow_world_messages/src/world/shared/cmsg_pet_set_action_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_PET_ACTION` | `0x0175` | `wow_world_messages/src/world/shared/cmsg_pet_action_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_PET_ABANDON` | `0x0176` | `wow_world_messages/src/world/shared/cmsg_pet_abandon_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_PET_RENAME` | `0x0177` | `wow_world_messages/src/world/shared/cmsg_pet_rename_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_PET_NAME_INVALID` | `0x0178` | `wow_world_messages/src/world/shared/smsg_pet_name_invalid_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_PET_SPELLS` | `0x0179` | `wow_world_messages/src/world/wrath/smsg_pet_spells.rs` | 0; review build provenance |
| `SMSG_PET_MODE` | `0x017A` | `wow_world_messages/src/world/shared/smsg_pet_mode_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_GOSSIP_HELLO` | `0x017B` | `wow_world_messages/src/world/shared/cmsg_gossip_hello_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_GOSSIP_SELECT_OPTION` | `0x017C` | `wow_world_messages/src/world/shared/cmsg_gossip_select_option_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_GOSSIP_MESSAGE` | `0x017D` | `wow_world_messages/src/world/wrath/smsg_gossip_message.rs` | 0; review build provenance |
| `SMSG_GOSSIP_COMPLETE` | `0x017E` | `wow_world_messages/src/world/shared/smsg_gossip_complete_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_NPC_TEXT_QUERY` | `0x017F` | `wow_world_messages/src/world/shared/cmsg_npc_text_query_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_NPC_TEXT_UPDATE` | `0x0180` | `wow_world_messages/src/world/wrath/smsg_npc_text_update.rs` | 0; review build provenance |
| `CMSG_QUESTGIVER_STATUS_QUERY` | `0x0182` | `wow_world_messages/src/world/shared/cmsg_questgiver_status_query_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_QUESTGIVER_STATUS` | `0x0183` | `wow_world_messages/src/world/wrath/smsg_questgiver_status.rs` | 0; review build provenance |
| `CMSG_QUESTGIVER_HELLO` | `0x0184` | `wow_world_messages/src/world/shared/cmsg_questgiver_hello_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_QUESTGIVER_QUEST_LIST` | `0x0185` | `wow_world_messages/src/world/wrath/smsg_questgiver_quest_list.rs` | 0; review build provenance |
| `CMSG_QUESTGIVER_QUERY_QUEST` | `0x0186` | `wow_world_messages/src/world/wrath/cmsg_questgiver_query_quest.rs` | 0; review build provenance |
| `CMSG_QUESTGIVER_QUEST_AUTOLAUNCH` | `0x0187` | `wow_world_messages/src/world/shared/cmsg_questgiver_quest_autolaunch_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_QUESTGIVER_QUEST_DETAILS` | `0x0188` | `wow_world_messages/src/world/wrath/smsg_questgiver_quest_details.rs` | 0; review build provenance |
| `CMSG_QUESTGIVER_ACCEPT_QUEST` | `0x0189` | `wow_world_messages/src/world/wrath/cmsg_questgiver_accept_quest.rs` | 1; review build provenance |
| `CMSG_QUESTGIVER_COMPLETE_QUEST` | `0x018A` | `wow_world_messages/src/world/shared/cmsg_questgiver_complete_quest_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_QUESTGIVER_REQUEST_ITEMS` | `0x018B` | `wow_world_messages/src/world/wrath/smsg_questgiver_request_items.rs` | 0; review build provenance |
| `CMSG_QUESTGIVER_REQUEST_REWARD` | `0x018C` | `wow_world_messages/src/world/shared/cmsg_questgiver_request_reward_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_QUESTGIVER_OFFER_REWARD` | `0x018D` | `wow_world_messages/src/world/wrath/smsg_questgiver_offer_reward.rs` | 0; review build provenance |
| `CMSG_QUESTGIVER_CHOOSE_REWARD` | `0x018E` | `wow_world_messages/src/world/shared/cmsg_questgiver_choose_reward_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_QUESTGIVER_QUEST_INVALID` | `0x018F` | `wow_world_messages/src/world/wrath/smsg_questgiver_quest_invalid.rs` | 0; review build provenance |
| `CMSG_QUESTGIVER_CANCEL` | `0x0190` | `wow_world_messages/src/world/shared/cmsg_questgiver_cancel_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_QUESTGIVER_QUEST_COMPLETE` | `0x0191` | `wow_world_messages/src/world/wrath/smsg_questgiver_quest_complete.rs` | 0; review build provenance |
| `SMSG_QUESTGIVER_QUEST_FAILED` | `0x0192` | `wow_world_messages/src/world/wrath/smsg_questgiver_quest_failed.rs` | 0; review build provenance |
| `CMSG_QUESTLOG_SWAP_QUEST` | `0x0193` | `wow_world_messages/src/world/shared/cmsg_questlog_swap_quest_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_QUESTLOG_REMOVE_QUEST` | `0x0194` | `wow_world_messages/src/world/shared/cmsg_questlog_remove_quest_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_QUESTLOG_FULL` | `0x0195` | `wow_world_messages/src/world/shared/smsg_questlog_full_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_QUESTUPDATE_FAILED` | `0x0196` | `wow_world_messages/src/world/shared/smsg_questupdate_failed_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_QUESTUPDATE_FAILEDTIMER` | `0x0197` | `wow_world_messages/src/world/shared/smsg_questupdate_failedtimer_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_QUESTUPDATE_COMPLETE` | `0x0198` | `wow_world_messages/src/world/shared/smsg_questupdate_complete_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_QUESTUPDATE_ADD_KILL` | `0x0199` | `wow_world_messages/src/world/shared/smsg_questupdate_add_kill_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_QUESTUPDATE_ADD_ITEM` | `0x019A` | `wow_world_messages/src/world/shared/smsg_questupdate_add_item_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_QUEST_CONFIRM_ACCEPT` | `0x019B` | `wow_world_messages/src/world/shared/cmsg_quest_confirm_accept_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_QUEST_CONFIRM_ACCEPT` | `0x019C` | `wow_world_messages/src/world/shared/smsg_quest_confirm_accept_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_PUSHQUESTTOPARTY` | `0x019D` | `wow_world_messages/src/world/shared/cmsg_pushquesttoparty_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_LIST_INVENTORY` | `0x019E` | `wow_world_messages/src/world/shared/cmsg_list_inventory_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_LIST_INVENTORY` | `0x019F` | `wow_world_messages/src/world/shared/smsg_list_inventory_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_SELL_ITEM` | `0x01A0` | `wow_world_messages/src/world/wrath/cmsg_sell_item.rs` | 1; review build provenance |
| `SMSG_SELL_ITEM` | `0x01A1` | `wow_world_messages/src/world/wrath/smsg_sell_item.rs` | 0; review build provenance |
| `CMSG_BUY_ITEM` | `0x01A2` | `wow_world_messages/src/world/wrath/cmsg_buy_item.rs` | 1; review build provenance |
| `CMSG_BUY_ITEM_IN_SLOT` | `0x01A3` | `wow_world_messages/src/world/wrath/cmsg_buy_item_in_slot.rs` | 1; review build provenance |
| `SMSG_BUY_ITEM` | `0x01A4` | `wow_world_messages/src/world/shared/smsg_buy_item_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_BUY_FAILED` | `0x01A5` | `wow_world_messages/src/world/shared/smsg_buy_failed_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_SHOWTAXINODES` | `0x01A9` | `wow_world_messages/src/world/shared/smsg_showtaxinodes_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_TAXINODE_STATUS_QUERY` | `0x01AA` | `wow_world_messages/src/world/shared/cmsg_taxinode_status_query_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_TAXINODE_STATUS` | `0x01AB` | `wow_world_messages/src/world/shared/smsg_taxinode_status_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_TAXIQUERYAVAILABLENODES` | `0x01AC` | `wow_world_messages/src/world/shared/cmsg_taxiqueryavailablenodes_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_ACTIVATETAXI` | `0x01AD` | `wow_world_messages/src/world/shared/cmsg_activatetaxi_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_ACTIVATETAXIREPLY` | `0x01AE` | `wow_world_messages/src/world/shared/smsg_activatetaxireply_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_NEW_TAXI_PATH` | `0x01AF` | `wow_world_messages/src/world/shared/smsg_new_taxi_path_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_TRAINER_LIST` | `0x01B0` | `wow_world_messages/src/world/shared/cmsg_trainer_list_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_TRAINER_LIST` | `0x01B1` | `wow_world_messages/src/world/wrath/smsg_trainer_list.rs` | 0; review build provenance |
| `CMSG_TRAINER_BUY_SPELL` | `0x01B2` | `wow_world_messages/src/world/shared/cmsg_trainer_buy_spell_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_TRAINER_BUY_SUCCEEDED` | `0x01B3` | `wow_world_messages/src/world/shared/smsg_trainer_buy_succeeded_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_TRAINER_BUY_FAILED` | `0x01B4` | `wow_world_messages/src/world/shared/smsg_trainer_buy_failed_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_BINDER_ACTIVATE` | `0x01B5` | `wow_world_messages/src/world/shared/cmsg_binder_activate_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_BANKER_ACTIVATE` | `0x01B7` | `wow_world_messages/src/world/shared/cmsg_banker_activate_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_SHOW_BANK` | `0x01B8` | `wow_world_messages/src/world/shared/smsg_show_bank_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_BUY_BANK_SLOT` | `0x01B9` | `wow_world_messages/src/world/shared/cmsg_buy_bank_slot_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_BUY_BANK_SLOT_RESULT` | `0x01BA` | `wow_world_messages/src/world/shared/smsg_buy_bank_slot_result_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_PETITION_SHOWLIST` | `0x01BB` | `wow_world_messages/src/world/shared/cmsg_petition_showlist_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_PETITION_SHOWLIST` | `0x01BC` | `wow_world_messages/src/world/shared/smsg_petition_showlist_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_PETITION_BUY` | `0x01BD` | `wow_world_messages/src/world/wrath/cmsg_petition_buy.rs` | 0; review build provenance |
| `CMSG_PETITION_SHOW_SIGNATURES` | `0x01BE` | `wow_world_messages/src/world/shared/cmsg_petition_show_signatures_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_PETITION_SHOW_SIGNATURES` | `0x01BF` | `wow_world_messages/src/world/shared/smsg_petition_show_signatures_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_PETITION_SIGN` | `0x01C0` | `wow_world_messages/src/world/shared/cmsg_petition_sign_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_PETITION_SIGN_RESULTS` | `0x01C1` | `wow_world_messages/src/world/shared/smsg_petition_sign_results_tbc_wrath.rs` | 0; review build provenance |
| `MSG_PETITION_DECLINE` | `0x01C2` | `wow_world_messages/src/world/shared/msg_petition_decline_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_OFFER_PETITION` | `0x01C3` | `wow_world_messages/src/world/shared/cmsg_offer_petition_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_TURN_IN_PETITION` | `0x01C4` | `wow_world_messages/src/world/shared/cmsg_turn_in_petition_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_TURN_IN_PETITION_RESULTS` | `0x01C5` | `wow_world_messages/src/world/shared/smsg_turn_in_petition_results_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_PETITION_QUERY` | `0x01C6` | `wow_world_messages/src/world/shared/cmsg_petition_query_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_PETITION_QUERY_RESPONSE` | `0x01C7` | `wow_world_messages/src/world/wrath/smsg_petition_query_response.rs` | 0; review build provenance |
| `SMSG_FISH_NOT_HOOKED` | `0x01C8` | `wow_world_messages/src/world/shared/smsg_fish_not_hooked_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_FISH_ESCAPED` | `0x01C9` | `wow_world_messages/src/world/shared/smsg_fish_escaped_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_BUG` | `0x01CA` | `wow_world_messages/src/world/shared/cmsg_bug_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_NOTIFICATION` | `0x01CB` | `wow_world_messages/src/world/shared/smsg_notification_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_PLAYED_TIME` | `0x01CC` | `wow_world_messages/src/world/wrath/cmsg_played_time.rs` | 0; review build provenance |
| `SMSG_PLAYED_TIME` | `0x01CD` | `wow_world_messages/src/world/wrath/smsg_played_time.rs` | 0; review build provenance |
| `CMSG_QUERY_TIME` | `0x01CE` | `wow_world_messages/src/world/shared/cmsg_query_time_vanilla_tbc_wrath.rs` | 1; review build provenance |
| `SMSG_QUERY_TIME_RESPONSE` | `0x01CF` | `wow_world_messages/src/world/shared/smsg_query_time_response_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_LOG_XPGAIN` | `0x01D0` | `wow_world_messages/src/world/wrath/smsg_log_xpgain.rs` | 1; review build provenance |
| `CMSG_RECLAIM_CORPSE` | `0x01D2` | `wow_world_messages/src/world/shared/cmsg_reclaim_corpse_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_WRAP_ITEM` | `0x01D3` | `wow_world_messages/src/world/shared/cmsg_wrap_item_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_LEVELUP_INFO` | `0x01D4` | `wow_world_messages/src/world/wrath/smsg_levelup_info.rs` | 0; review build provenance |
| `MSG_MINIMAP_PING_Client` | `0x01D5` | `wow_world_messages/src/world/shared/msg_minimap_ping_client_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `MSG_MINIMAP_PING_Server` | `0x01D5` | `wow_world_messages/src/world/shared/msg_minimap_ping_server_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_ENCHANTMENTLOG` | `0x01D7` | `wow_world_messages/src/world/wrath/smsg_enchantmentlog.rs` | 0; review build provenance |
| `SMSG_START_MIRROR_TIMER` | `0x01D9` | `wow_world_messages/src/world/shared/smsg_start_mirror_timer_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_PAUSE_MIRROR_TIMER` | `0x01DA` | `wow_world_messages/src/world/shared/smsg_pause_mirror_timer_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_STOP_MIRROR_TIMER` | `0x01DB` | `wow_world_messages/src/world/shared/smsg_stop_mirror_timer_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_PING` | `0x01DC` | `wow_world_messages/src/world/shared/cmsg_ping_vanilla_tbc_wrath.rs` | 1; review build provenance |
| `SMSG_PONG` | `0x01DD` | `wow_world_messages/src/world/shared/smsg_pong_vanilla_tbc_wrath.rs` | 1; review build provenance |
| `SMSG_CLEAR_COOLDOWN` | `0x01DE` | `wow_world_messages/src/world/shared/smsg_clear_cooldown_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_GAMEOBJECT_PAGETEXT` | `0x01DF` | `wow_world_messages/src/world/shared/smsg_gameobject_pagetext_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_SETSHEATHED` | `0x01E0` | `wow_world_messages/src/world/shared/cmsg_setsheathed_vanilla_tbc_wrath.rs` | 1; review build provenance |
| `SMSG_SPELL_DELAYED` | `0x01E2` | `wow_world_messages/src/world/shared/smsg_spell_delayed_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_QUEST_POI_QUERY` | `0x01E3` | `wow_world_messages/src/world/wrath/cmsg_quest_poi_query.rs` | 0; review build provenance |
| `SMSG_QUEST_POI_QUERY_RESPONSE` | `0x01E4` | `wow_world_messages/src/world/wrath/smsg_quest_poi_query_response.rs` | 0; review build provenance |
| `SMSG_ITEM_TIME_UPDATE` | `0x01EA` | `wow_world_messages/src/world/shared/smsg_item_time_update_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_ITEM_ENCHANT_TIME_UPDATE` | `0x01EB` | `wow_world_messages/src/world/shared/smsg_item_enchant_time_update_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_AUTH_CHALLENGE` | `0x01EC` | `wow_world_messages/src/world/wrath/smsg_auth_challenge.rs` | 0; review build provenance |
| `CMSG_AUTH_SESSION` | `0x01ED` | `wow_world_messages/src/world/wrath/cmsg_auth_session.rs` | 0; review build provenance |
| `SMSG_AUTH_RESPONSE` | `0x01EE` | `wow_world_messages/src/world/wrath/smsg_auth_response.rs` | 0; review build provenance |
| `CMSG_PET_CAST_SPELL` | `0x01F0` | `wow_world_messages/src/world/wrath/cmsg_pet_cast_spell.rs` | 0; review build provenance |
| `MSG_SAVE_GUILD_EMBLEM_Client` | `0x01F1` | `wow_world_messages/src/world/shared/msg_save_guild_emblem_client_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `MSG_SAVE_GUILD_EMBLEM_Server` | `0x01F1` | `wow_world_messages/src/world/wrath/msg_save_guild_emblem_server.rs` | 0; review build provenance |
| `MSG_TABARDVENDOR_ACTIVATE` | `0x01F2` | `wow_world_messages/src/world/shared/msg_tabardvendor_activate_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_PLAY_SPELL_VISUAL` | `0x01F3` | `wow_world_messages/src/world/shared/smsg_play_spell_visual_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_ZONEUPDATE` | `0x01F4` | `wow_world_messages/src/world/wrath/cmsg_zoneupdate.rs` | 0; review build provenance |
| `SMSG_PARTYKILLLOG` | `0x01F5` | `wow_world_messages/src/world/shared/smsg_partykilllog_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_COMPRESSED_UPDATE_OBJECT` | `0x01F6` | `wow_world_messages/src/world/wrath/smsg_compressed_update_object.rs` | 0; review build provenance |
| `SMSG_PLAY_SPELL_IMPACT` | `0x01F7` | `wow_world_messages/src/world/shared/smsg_play_spell_impact_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_EXPLORATION_EXPERIENCE` | `0x01F8` | `wow_world_messages/src/world/wrath/smsg_exploration_experience.rs` | 0; review build provenance |
| `MSG_RANDOM_ROLL_Client` | `0x01FB` | `wow_world_messages/src/world/shared/msg_random_roll_client_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `MSG_RANDOM_ROLL_Server` | `0x01FB` | `wow_world_messages/src/world/shared/msg_random_roll_server_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_ENVIRONMENTAL_DAMAGE_LOG` | `0x01FC` | `wow_world_messages/src/world/shared/smsg_environmental_damage_log_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_LFG_PLAYER_REWARD` | `0x01FF` | `wow_world_messages/src/world/wrath/smsg_lfg_player_reward.rs` | 0; review build provenance |
| `SMSG_LFG_TELEPORT_DENIED` | `0x0200` | `wow_world_messages/src/world/wrath/smsg_lfg_teleport_denied.rs` | 0; review build provenance |
| `CMSG_UNLEARN_SKILL` | `0x0202` | `wow_world_messages/src/world/wrath/cmsg_unlearn_skill.rs` | 0; review build provenance |
| `SMSG_REMOVED_SPELL` | `0x0203` | `wow_world_messages/src/world/wrath/smsg_removed_spell.rs` | 0; review build provenance |
| `CMSG_GMTICKET_CREATE` | `0x0205` | `wow_world_messages/src/world/wrath/cmsg_gmticket_create.rs` | 0; review build provenance |
| `SMSG_GMTICKET_CREATE` | `0x0206` | `wow_world_messages/src/world/shared/smsg_gmticket_create_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_GMTICKET_UPDATETEXT` | `0x0207` | `wow_world_messages/src/world/shared/cmsg_gmticket_updatetext_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_GMTICKET_UPDATETEXT` | `0x0208` | `wow_world_messages/src/world/shared/smsg_gmticket_updatetext_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_ACCOUNT_DATA_TIMES` | `0x0209` | `wow_world_messages/src/world/wrath/smsg_account_data_times.rs` | 0; review build provenance |
| `CMSG_REQUEST_ACCOUNT_DATA` | `0x020A` | `wow_world_messages/src/world/shared/cmsg_request_account_data_vanilla_tbc_wrath.rs` | 1; review build provenance |
| `CMSG_UPDATE_ACCOUNT_DATA` | `0x020B` | `wow_world_messages/src/world/wrath/cmsg_update_account_data.rs` | 0; review build provenance |
| `SMSG_UPDATE_ACCOUNT_DATA` | `0x020C` | `wow_world_messages/src/world/shared/smsg_update_account_data_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_GMTICKET_GETTICKET` | `0x0211` | `wow_world_messages/src/world/shared/cmsg_gmticket_getticket_vanilla_tbc_wrath.rs` | 1; review build provenance |
| `SMSG_GMTICKET_GETTICKET` | `0x0212` | `wow_world_messages/src/world/wrath/smsg_gmticket_getticket.rs` | 0; review build provenance |
| `CMSG_UNLEARN_TALENTS` | `0x0213` | `wow_world_messages/src/world/shared/cmsg_unlearn_talents_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_UPDATE_INSTANCE_ENCOUNTER_UNIT` | `0x0214` | `wow_world_messages/src/world/wrath/smsg_update_instance_encounter_unit.rs` | 0; review build provenance |
| `SMSG_GAMEOBJECT_DESPAWN_ANIM` | `0x0215` | `wow_world_messages/src/world/shared/smsg_gameobject_despawn_anim_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `MSG_CORPSE_QUERY_Client` | `0x0216` | `wow_world_messages/src/world/shared/msg_corpse_query_client_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `MSG_CORPSE_QUERY_Server` | `0x0216` | `wow_world_messages/src/world/wrath/msg_corpse_query_server.rs` | 0; review build provenance |
| `CMSG_GMTICKET_DELETETICKET` | `0x0217` | `wow_world_messages/src/world/shared/cmsg_gmticket_deleteticket_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_GMTICKET_DELETETICKET` | `0x0218` | `wow_world_messages/src/world/shared/smsg_gmticket_deleteticket_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_CHAT_WRONG_FACTION` | `0x0219` | `wow_world_messages/src/world/shared/smsg_chat_wrong_faction_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_GMTICKET_SYSTEMSTATUS` | `0x021A` | `wow_world_messages/src/world/shared/cmsg_gmticket_systemstatus_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_GMTICKET_SYSTEMSTATUS` | `0x021B` | `wow_world_messages/src/world/shared/smsg_gmticket_systemstatus_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_SPIRIT_HEALER_ACTIVATE` | `0x021C` | `wow_world_messages/src/world/shared/cmsg_spirit_healer_activate_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_QUEST_FORCE_REMOVE` | `0x021E` | `wow_world_messages/src/world/wrath/smsg_quest_force_remove.rs` | 0; review build provenance |
| `SMSG_SPIRIT_HEALER_CONFIRM` | `0x0222` | `wow_world_messages/src/world/shared/smsg_spirit_healer_confirm_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_GOSSIP_POI` | `0x0224` | `wow_world_messages/src/world/shared/smsg_gossip_poi_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_CHAT_IGNORED` | `0x0225` | `wow_world_messages/src/world/shared/cmsg_chat_ignored_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_GUILD_RANK` | `0x0231` | `wow_world_messages/src/world/shared/cmsg_guild_rank_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_GUILD_ADD_RANK` | `0x0232` | `wow_world_messages/src/world/shared/cmsg_guild_add_rank_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_GUILD_DEL_RANK` | `0x0233` | `wow_world_messages/src/world/shared/cmsg_guild_del_rank_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_GUILD_SET_PUBLIC_NOTE` | `0x0234` | `wow_world_messages/src/world/shared/cmsg_guild_set_public_note_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_GUILD_SET_OFFICER_NOTE` | `0x0235` | `wow_world_messages/src/world/shared/cmsg_guild_set_officer_note_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_LOGIN_VERIFY_WORLD` | `0x0236` | `wow_world_messages/src/world/wrath/smsg_login_verify_world.rs` | 0; review build provenance |
| `CMSG_SEND_MAIL` | `0x0238` | `wow_world_messages/src/world/shared/cmsg_send_mail_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_SEND_MAIL_RESULT` | `0x0239` | `wow_world_messages/src/world/wrath/smsg_send_mail_result.rs` | 0; review build provenance |
| `CMSG_GET_MAIL_LIST` | `0x023A` | `wow_world_messages/src/world/shared/cmsg_get_mail_list_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_MAIL_LIST_RESULT` | `0x023B` | `wow_world_messages/src/world/wrath/smsg_mail_list_result.rs` | 0; review build provenance |
| `CMSG_BATTLEFIELD_LIST` | `0x023C` | `wow_world_messages/src/world/wrath/cmsg_battlefield_list.rs` | 0; review build provenance |
| `SMSG_BATTLEFIELD_LIST` | `0x023D` | `wow_world_messages/src/world/wrath/smsg_battlefield_list.rs` | 0; review build provenance |
| `CMSG_ITEM_TEXT_QUERY` | `0x0243` | `wow_world_messages/src/world/wrath/cmsg_item_text_query.rs` | 0; review build provenance |
| `SMSG_ITEM_TEXT_QUERY_RESPONSE` | `0x0244` | `wow_world_messages/src/world/wrath/smsg_item_text_query_response.rs` | 0; review build provenance |
| `CMSG_MAIL_TAKE_MONEY` | `0x0245` | `wow_world_messages/src/world/shared/cmsg_mail_take_money_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_MAIL_TAKE_ITEM` | `0x0246` | `wow_world_messages/src/world/shared/cmsg_mail_take_item_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_MAIL_MARK_AS_READ` | `0x0247` | `wow_world_messages/src/world/shared/cmsg_mail_mark_as_read_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_MAIL_RETURN_TO_SENDER` | `0x0248` | `wow_world_messages/src/world/shared/cmsg_mail_return_to_sender_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_MAIL_DELETE` | `0x0249` | `wow_world_messages/src/world/shared/cmsg_mail_delete_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_MAIL_CREATE_TEXT_ITEM` | `0x024A` | `wow_world_messages/src/world/wrath/cmsg_mail_create_text_item.rs` | 0; review build provenance |
| `SMSG_SPELLLOGMISS` | `0x024B` | `wow_world_messages/src/world/shared/smsg_spelllogmiss_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_SPELLLOGEXECUTE` | `0x024C` | `wow_world_messages/src/world/wrath/smsg_spelllogexecute.rs` | 0; review build provenance |
| `SMSG_PERIODICAURALOG` | `0x024E` | `wow_world_messages/src/world/wrath/smsg_periodicauralog.rs` | 0; review build provenance |
| `SMSG_SPELLDAMAGESHIELD` | `0x024F` | `wow_world_messages/src/world/wrath/smsg_spelldamageshield.rs` | 0; review build provenance |
| `SMSG_SPELLNONMELEEDAMAGELOG` | `0x0250` | `wow_world_messages/src/world/wrath/smsg_spellnonmeleedamagelog.rs` | 0; review build provenance |
| `CMSG_LEARN_TALENT` | `0x0251` | `wow_world_messages/src/world/wrath/cmsg_learn_talent.rs` | 0; review build provenance |
| `SMSG_RESURRECT_FAILED` | `0x0252` | `wow_world_messages/src/world/shared/smsg_resurrect_failed_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_TOGGLE_PVP` | `0x0253` | `wow_world_messages/src/world/shared/cmsg_toggle_pvp_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_ZONE_UNDER_ATTACK` | `0x0254` | `wow_world_messages/src/world/wrath/smsg_zone_under_attack.rs` | 0; review build provenance |
| `MSG_AUCTION_HELLO_Client` | `0x0255` | `wow_world_messages/src/world/shared/msg_auction_hello_client_vanilla_tbc_wrath.rs` | 1; review build provenance |
| `MSG_AUCTION_HELLO_Server` | `0x0255` | `wow_world_messages/src/world/wrath/msg_auction_hello_server.rs` | 0; review build provenance |
| `CMSG_AUCTION_SELL_ITEM` | `0x0256` | `wow_world_messages/src/world/wrath/cmsg_auction_sell_item.rs` | 0; review build provenance |
| `CMSG_AUCTION_REMOVE_ITEM` | `0x0257` | `wow_world_messages/src/world/shared/cmsg_auction_remove_item_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_AUCTION_LIST_ITEMS` | `0x0258` | `wow_world_messages/src/world/wrath/cmsg_auction_list_items.rs` | 0; review build provenance |
| `CMSG_AUCTION_LIST_OWNER_ITEMS` | `0x0259` | `wow_world_messages/src/world/shared/cmsg_auction_list_owner_items_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_AUCTION_PLACE_BID` | `0x025A` | `wow_world_messages/src/world/shared/cmsg_auction_place_bid_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_AUCTION_COMMAND_RESULT` | `0x025B` | `wow_world_messages/src/world/wrath/smsg_auction_command_result.rs` | 0; review build provenance |
| `SMSG_AUCTION_LIST_RESULT` | `0x025C` | `wow_world_messages/src/world/wrath/smsg_auction_list_result.rs` | 0; review build provenance |
| `SMSG_AUCTION_OWNER_LIST_RESULT` | `0x025D` | `wow_world_messages/src/world/wrath/smsg_auction_owner_list_result.rs` | 0; review build provenance |
| `SMSG_AUCTION_BIDDER_NOTIFICATION` | `0x025E` | `wow_world_messages/src/world/wrath/smsg_auction_bidder_notification.rs` | 0; review build provenance |
| `SMSG_AUCTION_OWNER_NOTIFICATION` | `0x025F` | `wow_world_messages/src/world/wrath/smsg_auction_owner_notification.rs` | 0; review build provenance |
| `SMSG_PROCRESIST` | `0x0260` | `wow_world_messages/src/world/shared/smsg_procresist_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_DISPEL_FAILED` | `0x0262` | `wow_world_messages/src/world/shared/smsg_dispel_failed_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_SPELLORDAMAGE_IMMUNE` | `0x0263` | `wow_world_messages/src/world/shared/smsg_spellordamage_immune_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_AUCTION_LIST_BIDDER_ITEMS` | `0x0264` | `wow_world_messages/src/world/shared/cmsg_auction_list_bidder_items_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_AUCTION_BIDDER_LIST_RESULT` | `0x0265` | `wow_world_messages/src/world/wrath/smsg_auction_bidder_list_result.rs` | 0; review build provenance |
| `SMSG_SET_FLAT_SPELL_MODIFIER` | `0x0266` | `wow_world_messages/src/world/shared/smsg_set_flat_spell_modifier_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_SET_PCT_SPELL_MODIFIER` | `0x0267` | `wow_world_messages/src/world/shared/smsg_set_pct_spell_modifier_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_SET_AMMO` | `0x0268` | `wow_world_messages/src/world/shared/cmsg_set_ammo_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_CORPSE_RECLAIM_DELAY` | `0x0269` | `wow_world_messages/src/world/shared/smsg_corpse_reclaim_delay_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_SET_ACTIVE_MOVER` | `0x026A` | `wow_world_messages/src/world/shared/cmsg_set_active_mover_vanilla_tbc_wrath.rs` | 1; review build provenance |
| `CMSG_PET_CANCEL_AURA` | `0x026B` | `wow_world_messages/src/world/shared/cmsg_pet_cancel_aura_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_CANCEL_AUTO_REPEAT_SPELL` | `0x026D` | `wow_world_messages/src/world/shared/cmsg_cancel_auto_repeat_spell_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `MSG_LIST_STABLED_PETS_Client` | `0x026F` | `wow_world_messages/src/world/shared/msg_list_stabled_pets_client_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `MSG_LIST_STABLED_PETS_Server` | `0x026F` | `wow_world_messages/src/world/shared/msg_list_stabled_pets_server_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_STABLE_PET` | `0x0270` | `wow_world_messages/src/world/shared/cmsg_stable_pet_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_UNSTABLE_PET` | `0x0271` | `wow_world_messages/src/world/shared/cmsg_unstable_pet_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_BUY_STABLE_SLOT` | `0x0272` | `wow_world_messages/src/world/shared/cmsg_buy_stable_slot_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_STABLE_RESULT` | `0x0273` | `wow_world_messages/src/world/wrath/smsg_stable_result.rs` | 0; review build provenance |
| `CMSG_STABLE_SWAP_PET` | `0x0275` | `wow_world_messages/src/world/shared/cmsg_stable_swap_pet_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `MSG_QUEST_PUSH_RESULT` | `0x0276` | `wow_world_messages/src/world/wrath/msg_quest_push_result.rs` | 0; review build provenance |
| `SMSG_PLAY_MUSIC` | `0x0277` | `wow_world_messages/src/world/shared/smsg_play_music_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_PLAY_OBJECT_SOUND` | `0x0278` | `wow_world_messages/src/world/shared/smsg_play_object_sound_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_REQUEST_PET_INFO` | `0x0279` | `wow_world_messages/src/world/shared/cmsg_request_pet_info_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_FAR_SIGHT` | `0x027A` | `wow_world_messages/src/world/shared/cmsg_far_sight_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_SPELLDISPELLOG` | `0x027B` | `wow_world_messages/src/world/shared/smsg_spelldispellog_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_GROUP_CHANGE_SUB_GROUP` | `0x027E` | `wow_world_messages/src/world/shared/cmsg_group_change_sub_group_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_REQUEST_PARTY_MEMBER_STATS` | `0x027F` | `wow_world_messages/src/world/shared/cmsg_request_party_member_stats_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_GROUP_SWAP_SUB_GROUP` | `0x0280` | `wow_world_messages/src/world/shared/cmsg_group_swap_sub_group_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_AUTOSTORE_BANK_ITEM` | `0x0282` | `wow_world_messages/src/world/shared/cmsg_autostore_bank_item_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_AUTOBANK_ITEM` | `0x0283` | `wow_world_messages/src/world/shared/cmsg_autobank_item_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `MSG_QUERY_NEXT_MAIL_TIME_Client` | `0x0284` | `wow_world_messages/src/world/shared/msg_query_next_mail_time_client_vanilla_tbc_wrath.rs` | 1; review build provenance |
| `MSG_QUERY_NEXT_MAIL_TIME_Server` | `0x0284` | `wow_world_messages/src/world/shared/msg_query_next_mail_time_server_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_RECEIVED_MAIL` | `0x0285` | `wow_world_messages/src/world/shared/smsg_received_mail_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_RAID_GROUP_ONLY` | `0x0286` | `wow_world_messages/src/world/shared/smsg_raid_group_only_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_PVP_CREDIT` | `0x028C` | `wow_world_messages/src/world/shared/smsg_pvp_credit_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_AUCTION_REMOVED_NOTIFICATION` | `0x028D` | `wow_world_messages/src/world/shared/smsg_auction_removed_notification_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_GROUP_RAID_CONVERT` | `0x028E` | `wow_world_messages/src/world/shared/cmsg_group_raid_convert_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_GROUP_ASSISTANT_LEADER` | `0x028F` | `wow_world_messages/src/world/shared/cmsg_group_assistant_leader_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_BUYBACK_ITEM` | `0x0290` | `wow_world_messages/src/world/wrath/cmsg_buyback_item.rs` | 2; review build provenance |
| `SMSG_SERVER_MESSAGE` | `0x0291` | `wow_world_messages/src/world/wrath/smsg_server_message.rs` | 0; review build provenance |
| `CMSG_SET_SAVED_INSTANCE_EXTEND` | `0x0292` | `wow_world_messages/src/world/wrath/cmsg_set_saved_instance_extend.rs` | 0; review build provenance |
| `SMSG_LFG_OFFER_CONTINUE` | `0x0293` | `wow_world_messages/src/world/wrath/smsg_lfg_offer_continue.rs` | 0; review build provenance |
| `CMSG_LFG_GET_STATUS` | `0x0296` | `wow_world_messages/src/world/wrath/cmsg_lfg_get_status.rs` | 0; review build provenance |
| `SMSG_SHOW_MAILBOX` | `0x0297` | `wow_world_messages/src/world/wrath/smsg_show_mailbox.rs` | 0; review build provenance |
| `CMSG_GMTICKETSYSTEM_TOGGLE` | `0x029A` | `wow_world_messages/src/world/shared/cmsg_gmticketsystem_toggle_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_CANCEL_GROWTH_AURA` | `0x029B` | `wow_world_messages/src/world/shared/cmsg_cancel_growth_aura_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_CANCEL_AUTO_REPEAT` | `0x029C` | `wow_world_messages/src/world/wrath/smsg_cancel_auto_repeat.rs` | 0; review build provenance |
| `SMSG_STANDSTATE_UPDATE` | `0x029D` | `wow_world_messages/src/world/shared/smsg_standstate_update_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_LOOT_ALL_PASSED` | `0x029E` | `wow_world_messages/src/world/shared/smsg_loot_all_passed_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_LOOT_ROLL_WON` | `0x029F` | `wow_world_messages/src/world/shared/smsg_loot_roll_won_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_LOOT_ROLL` | `0x02A0` | `wow_world_messages/src/world/shared/cmsg_loot_roll_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_LOOT_START_ROLL` | `0x02A1` | `wow_world_messages/src/world/wrath/smsg_loot_start_roll.rs` | 0; review build provenance |
| `SMSG_LOOT_ROLL` | `0x02A2` | `wow_world_messages/src/world/shared/smsg_loot_roll_tbc_wrath.rs`, `wow_world_messages/src/world/shared/smsg_loot_roll_won_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_LOOT_MASTER_GIVE` | `0x02A3` | `wow_world_messages/src/world/shared/cmsg_loot_master_give_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_LOOT_MASTER_LIST` | `0x02A4` | `wow_world_messages/src/world/shared/smsg_loot_master_list_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_SET_FORCED_REACTIONS` | `0x02A5` | `wow_world_messages/src/world/wrath/smsg_set_forced_reactions.rs` | 0; review build provenance |
| `SMSG_SPELL_FAILED_OTHER` | `0x02A6` | `wow_world_messages/src/world/shared/smsg_spell_failed_other_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_REPAIR_ITEM` | `0x02A8` | `wow_world_messages/src/world/shared/cmsg_repair_item_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_CHAT_PLAYER_NOT_FOUND` | `0x02A9` | `wow_world_messages/src/world/shared/smsg_chat_player_not_found_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `MSG_TALENT_WIPE_CONFIRM_Client` | `0x02AA` | `wow_world_messages/src/world/shared/msg_talent_wipe_confirm_client_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `MSG_TALENT_WIPE_CONFIRM_Server` | `0x02AA` | `wow_world_messages/src/world/shared/msg_talent_wipe_confirm_server_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_SUMMON_REQUEST` | `0x02AB` | `wow_world_messages/src/world/wrath/smsg_summon_request.rs` | 0; review build provenance |
| `CMSG_SUMMON_RESPONSE` | `0x02AC` | `wow_world_messages/src/world/shared/cmsg_summon_response_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_MONSTER_MOVE_TRANSPORT` | `0x02AE` | `wow_world_messages/src/world/wrath/smsg_monster_move_transport.rs` | 1; review build provenance |
| `SMSG_PET_BROKEN` | `0x02AF` | `wow_world_messages/src/world/shared/smsg_pet_broken_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `MSG_MOVE_FEATHER_FALL_Server` | `0x02B0` | `wow_world_messages/src/world/wrath/msg_move_feather_fall_server.rs` | 0; review build provenance |
| `MSG_MOVE_WATER_WALK` | `0x02B1` | `wow_world_messages/src/world/wrath/msg_move_water_walk.rs` | 0; review build provenance |
| `CMSG_SELF_RES` | `0x02B3` | `wow_world_messages/src/world/shared/cmsg_self_res_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_FEIGN_DEATH_RESISTED` | `0x02B4` | `wow_world_messages/src/world/shared/smsg_feign_death_resisted_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_DUEL_COUNTDOWN` | `0x02B7` | `wow_world_messages/src/world/shared/smsg_duel_countdown_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_AREA_TRIGGER_MESSAGE` | `0x02B8` | `wow_world_messages/src/world/shared/smsg_area_trigger_message_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_TOGGLE_HELM` | `0x02B9` | `wow_world_messages/src/world/shared/cmsg_toggle_helm_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_TOGGLE_CLOAK` | `0x02BA` | `wow_world_messages/src/world/shared/cmsg_toggle_cloak_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_LFG_ROLE_CHOSEN` | `0x02BB` | `wow_world_messages/src/world/wrath/smsg_lfg_role_chosen.rs` | 0; review build provenance |
| `SMSG_PLAYER_SKINNED` | `0x02BC` | `wow_world_messages/src/world/shared/smsg_player_skinned_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_DURABILITY_DAMAGE_DEATH` | `0x02BD` | `wow_world_messages/src/world/shared/smsg_durability_damage_death_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_SET_ACTIONBAR_TOGGLES` | `0x02BF` | `wow_world_messages/src/world/shared/cmsg_set_actionbar_toggles_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `MSG_PETITION_RENAME` | `0x02C1` | `wow_world_messages/src/world/shared/msg_petition_rename_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_INIT_WORLD_STATES` | `0x02C2` | `wow_world_messages/src/world/wrath/smsg_init_world_states.rs` | 0; review build provenance |
| `SMSG_UPDATE_WORLD_STATE` | `0x02C3` | `wow_world_messages/src/world/shared/smsg_update_world_state_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_ITEM_NAME_QUERY` | `0x02C4` | `wow_world_messages/src/world/shared/cmsg_item_name_query_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_ITEM_NAME_QUERY_RESPONSE` | `0x02C5` | `wow_world_messages/src/world/shared/smsg_item_name_query_response_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_PET_ACTION_FEEDBACK` | `0x02C6` | `wow_world_messages/src/world/shared/smsg_pet_action_feedback_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_CHAR_RENAME` | `0x02C7` | `wow_world_messages/src/world/shared/cmsg_char_rename_vanilla_tbc_wrath.rs` | 1; review build provenance |
| `SMSG_CHAR_RENAME` | `0x02C8` | `wow_world_messages/src/world/wrath/smsg_char_rename.rs` | 0; review build provenance |
| `CMSG_MOVE_SPLINE_DONE` | `0x02C9` | `wow_world_messages/src/world/wrath/cmsg_move_spline_done.rs` | 0; review build provenance |
| `CMSG_MOVE_FALL_RESET` | `0x02CA` | `wow_world_messages/src/world/wrath/cmsg_move_fall_reset.rs` | 0; review build provenance |
| `SMSG_INSTANCE_SAVE_CREATED` | `0x02CB` | `wow_world_messages/src/world/shared/smsg_instance_save_created_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_RAID_INSTANCE_INFO` | `0x02CC` | `wow_world_messages/src/world/wrath/smsg_raid_instance_info.rs` | 0; review build provenance |
| `CMSG_REQUEST_RAID_INFO` | `0x02CD` | `wow_world_messages/src/world/shared/cmsg_request_raid_info_vanilla_tbc_wrath.rs` | 1; review build provenance |
| `CMSG_MOVE_TIME_SKIPPED` | `0x02CE` | `wow_world_messages/src/world/wrath/cmsg_move_time_skipped.rs` | 0; review build provenance |
| `CMSG_MOVE_FEATHER_FALL_ACK` | `0x02CF` | `wow_world_messages/src/world/wrath/cmsg_move_feather_fall_ack.rs` | 0; review build provenance |
| `CMSG_MOVE_WATER_WALK_ACK` | `0x02D0` | `wow_world_messages/src/world/wrath/cmsg_move_water_walk_ack.rs` | 0; review build provenance |
| `CMSG_MOVE_NOT_ACTIVE_MOVER` | `0x02D1` | `wow_world_messages/src/world/wrath/cmsg_move_not_active_mover.rs` | 0; review build provenance |
| `SMSG_PLAY_SOUND` | `0x02D2` | `wow_world_messages/src/world/shared/smsg_play_sound_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_BATTLEFIELD_STATUS` | `0x02D3` | `wow_world_messages/src/world/shared/cmsg_battlefield_status_vanilla_tbc_wrath.rs` | 1; review build provenance |
| `SMSG_BATTLEFIELD_STATUS` | `0x02D4` | `wow_world_messages/src/world/wrath/smsg_battlefield_status.rs` | 0; review build provenance |
| `CMSG_BATTLEFIELD_PORT` | `0x02D5` | `wow_world_messages/src/world/shared/cmsg_battlefield_port_tbc_wrath.rs` | 0; review build provenance |
| `MSG_INSPECT_HONOR_STATS_Client` | `0x02D6` | `wow_world_messages/src/world/shared/msg_inspect_honor_stats_client_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `MSG_INSPECT_HONOR_STATS_Server` | `0x02D6` | `wow_world_messages/src/world/shared/msg_inspect_honor_stats_server_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_BATTLEMASTER_HELLO` | `0x02D7` | `wow_world_messages/src/world/shared/cmsg_battlemaster_hello_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_FORCE_WALK_SPEED_CHANGE` | `0x02DA` | `wow_world_messages/src/world/shared/smsg_force_walk_speed_change_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_FORCE_WALK_SPEED_CHANGE_ACK` | `0x02DB` | `wow_world_messages/src/world/wrath/cmsg_force_walk_speed_change_ack.rs` | 0; review build provenance |
| `SMSG_FORCE_SWIM_BACK_SPEED_CHANGE` | `0x02DC` | `wow_world_messages/src/world/shared/smsg_force_swim_back_speed_change_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_FORCE_SWIM_BACK_SPEED_CHANGE_ACK` | `0x02DD` | `wow_world_messages/src/world/wrath/cmsg_force_swim_back_speed_change_ack.rs` | 0; review build provenance |
| `SMSG_FORCE_TURN_RATE_CHANGE` | `0x02DE` | `wow_world_messages/src/world/shared/smsg_force_turn_rate_change_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_FORCE_TURN_RATE_CHANGE_ACK` | `0x02DF` | `wow_world_messages/src/world/wrath/cmsg_force_turn_rate_change_ack.rs` | 0; review build provenance |
| `MSG_PVP_LOG_DATA_Client` | `0x02E0` | `wow_world_messages/src/world/shared/msg_pvp_log_data_client_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_LEAVE_BATTLEFIELD` | `0x02E1` | `wow_world_messages/src/world/wrath/cmsg_leave_battlefield.rs` | 0; review build provenance |
| `CMSG_AREA_SPIRIT_HEALER_QUERY` | `0x02E2` | `wow_world_messages/src/world/shared/cmsg_area_spirit_healer_query_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_AREA_SPIRIT_HEALER_QUEUE` | `0x02E3` | `wow_world_messages/src/world/shared/cmsg_area_spirit_healer_queue_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_AREA_SPIRIT_HEALER_TIME` | `0x02E4` | `wow_world_messages/src/world/shared/smsg_area_spirit_healer_time_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_WARDEN_DATA` | `0x02E6` | `wow_world_messages/src/world/shared/smsg_warden_data_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_WARDEN_DATA` | `0x02E7` | `wow_world_messages/src/world/shared/cmsg_warden_data_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_GROUP_JOINED_BATTLEGROUND` | `0x02E8` | `wow_world_messages/src/world/wrath/smsg_group_joined_battleground.rs` | 0; review build provenance |
| `MSG_BATTLEGROUND_PLAYER_POSITIONS_Client` | `0x02E9` | `wow_world_messages/src/world/shared/msg_battleground_player_positions_client_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `MSG_BATTLEGROUND_PLAYER_POSITIONS_Server` | `0x02E9` | `wow_world_messages/src/world/shared/msg_battleground_player_positions_server_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_PET_STOP_ATTACK` | `0x02EA` | `wow_world_messages/src/world/shared/cmsg_pet_stop_attack_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_BINDER_CONFIRM` | `0x02EB` | `wow_world_messages/src/world/wrath/smsg_binder_confirm.rs` | 0; review build provenance |
| `SMSG_BATTLEGROUND_PLAYER_JOINED` | `0x02EC` | `wow_world_messages/src/world/shared/smsg_battleground_player_joined_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_BATTLEGROUND_PLAYER_LEFT` | `0x02ED` | `wow_world_messages/src/world/shared/smsg_battleground_player_left_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_BATTLEMASTER_JOIN` | `0x02EE` | `wow_world_messages/src/world/wrath/cmsg_battlemaster_join.rs`, `wow_world_messages/src/world/shared/cmsg_battlemaster_join_arena_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_ADDON_INFO` | `0x02EF` | `wow_world_messages/src/world/wrath/smsg_addon_info.rs` | 0; review build provenance |
| `CMSG_PET_UNLEARN` | `0x02F0` | `wow_world_messages/src/world/shared/cmsg_pet_unlearn_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_PET_UNLEARN_CONFIRM` | `0x02F1` | `wow_world_messages/src/world/shared/smsg_pet_unlearn_confirm_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_PARTY_MEMBER_STATS_FULL` | `0x02F2` | `wow_world_messages/src/world/wrath/smsg_party_member_stats_full.rs` | 0; review build provenance |
| `CMSG_PET_SPELL_AUTOCAST` | `0x02F3` | `wow_world_messages/src/world/shared/cmsg_pet_spell_autocast_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_WEATHER` | `0x02F4` | `wow_world_messages/src/world/wrath/smsg_weather.rs` | 0; review build provenance |
| `SMSG_RAID_INSTANCE_MESSAGE` | `0x02FA` | `wow_world_messages/src/world/wrath/smsg_raid_instance_message.rs` | 0; review build provenance |
| `SMSG_COMPRESSED_MOVES` | `0x02FB` | `wow_world_messages/src/world/wrath/smsg_compressed_moves.rs` | 0; review build provenance |
| `CMSG_GUILD_INFO_TEXT` | `0x02FC` | `wow_world_messages/src/world/shared/cmsg_guild_info_text_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_CHAT_RESTRICTED` | `0x02FD` | `wow_world_messages/src/world/wrath/smsg_chat_restricted.rs` | 0; review build provenance |
| `SMSG_SPLINE_SET_RUN_SPEED` | `0x02FE` | `wow_world_messages/src/world/shared/smsg_spline_set_run_speed_vanilla_tbc_wrath.rs` | 1; review build provenance |
| `SMSG_SPLINE_SET_RUN_BACK_SPEED` | `0x02FF` | `wow_world_messages/src/world/shared/smsg_spline_set_run_back_speed_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_SPLINE_SET_SWIM_SPEED` | `0x0300` | `wow_world_messages/src/world/shared/smsg_spline_set_swim_speed_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_SPLINE_SET_WALK_SPEED` | `0x0301` | `wow_world_messages/src/world/shared/smsg_spline_set_walk_speed_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_SPLINE_SET_SWIM_BACK_SPEED` | `0x0302` | `wow_world_messages/src/world/shared/smsg_spline_set_swim_back_speed_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_SPLINE_SET_TURN_RATE` | `0x0303` | `wow_world_messages/src/world/shared/smsg_spline_set_turn_rate_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_SPLINE_MOVE_UNROOT` | `0x0304` | `wow_world_messages/src/world/shared/smsg_spline_move_unroot_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_SPLINE_MOVE_FEATHER_FALL` | `0x0305` | `wow_world_messages/src/world/shared/smsg_spline_move_feather_fall_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_SPLINE_MOVE_NORMAL_FALL` | `0x0306` | `wow_world_messages/src/world/shared/smsg_spline_move_normal_fall_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_SPLINE_MOVE_SET_HOVER` | `0x0307` | `wow_world_messages/src/world/shared/smsg_spline_move_set_hover_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_SPLINE_MOVE_UNSET_HOVER` | `0x0308` | `wow_world_messages/src/world/shared/smsg_spline_move_unset_hover_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_SPLINE_MOVE_WATER_WALK` | `0x0309` | `wow_world_messages/src/world/shared/smsg_spline_move_water_walk_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_SPLINE_MOVE_LAND_WALK` | `0x030A` | `wow_world_messages/src/world/shared/smsg_spline_move_land_walk_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_SPLINE_MOVE_START_SWIM` | `0x030B` | `wow_world_messages/src/world/shared/smsg_spline_move_start_swim_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_SPLINE_MOVE_STOP_SWIM` | `0x030C` | `wow_world_messages/src/world/shared/smsg_spline_move_stop_swim_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_SPLINE_MOVE_SET_RUN_MODE` | `0x030D` | `wow_world_messages/src/world/shared/smsg_spline_move_set_run_mode_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_SPLINE_MOVE_SET_WALK_MODE` | `0x030E` | `wow_world_messages/src/world/shared/smsg_spline_move_set_walk_mode_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_ACTIVATETAXIEXPRESS` | `0x0312` | `wow_world_messages/src/world/wrath/cmsg_activatetaxiexpress.rs` | 0; review build provenance |
| `CMSG_SET_FACTION_INACTIVE` | `0x0317` | `wow_world_messages/src/world/wrath/cmsg_set_faction_inactive.rs` | 0; review build provenance |
| `CMSG_SET_WATCHED_FACTION` | `0x0318` | `wow_world_messages/src/world/wrath/cmsg_set_watched_faction.rs` | 0; review build provenance |
| `MSG_MOVE_TIME_SKIPPED_Server` | `0x0319` | `wow_world_messages/src/world/shared/msg_move_time_skipped_server_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_SPLINE_MOVE_ROOT` | `0x031A` | `wow_world_messages/src/world/shared/smsg_spline_move_root_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_INVALIDATE_PLAYER` | `0x031C` | `wow_world_messages/src/world/shared/smsg_invalidate_player_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_RESET_INSTANCES` | `0x031D` | `wow_world_messages/src/world/shared/cmsg_reset_instances_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_INSTANCE_RESET` | `0x031E` | `wow_world_messages/src/world/wrath/smsg_instance_reset.rs` | 0; review build provenance |
| `SMSG_INSTANCE_RESET_FAILED` | `0x031F` | `wow_world_messages/src/world/wrath/smsg_instance_reset_failed.rs` | 0; review build provenance |
| `SMSG_UPDATE_LAST_INSTANCE` | `0x0320` | `wow_world_messages/src/world/wrath/smsg_update_last_instance.rs` | 0; review build provenance |
| `MSG_RAID_TARGET_UPDATE_Client` | `0x0321` | `wow_world_messages/src/world/shared/msg_raid_target_update_client_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `MSG_RAID_TARGET_UPDATE_Server` | `0x0321` | `wow_world_messages/src/world/shared/msg_raid_target_update_server_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `MSG_RAID_READY_CHECK_Client` | `0x0322` | `wow_world_messages/src/world/shared/msg_raid_ready_check_client_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `MSG_RAID_READY_CHECK_Server` | `0x0322` | `wow_world_messages/src/world/shared/msg_raid_ready_check_server_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_PET_ACTION_SOUND` | `0x0324` | `wow_world_messages/src/world/shared/smsg_pet_action_sound_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_PET_DISMISS_SOUND` | `0x0325` | `wow_world_messages/src/world/shared/smsg_pet_dismiss_sound_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_GM_TICKET_STATUS_UPDATE` | `0x0328` | `wow_world_messages/src/world/shared/smsg_gm_ticket_status_update_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `MSG_SET_DUNGEON_DIFFICULTY_Client` | `0x0329` | `wow_world_messages/src/world/shared/msg_set_dungeon_difficulty_client_tbc_wrath.rs` | 0; review build provenance |
| `MSG_SET_DUNGEON_DIFFICULTY_Server` | `0x0329` | `wow_world_messages/src/world/shared/msg_set_dungeon_difficulty_server_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_GMSURVEY_SUBMIT` | `0x032A` | `wow_world_messages/src/world/shared/cmsg_gmsurvey_submit_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_UPDATE_INSTANCE_OWNERSHIP` | `0x032B` | `wow_world_messages/src/world/shared/smsg_update_instance_ownership_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_CHAT_PLAYER_AMBIGUOUS` | `0x032D` | `wow_world_messages/src/world/shared/smsg_chat_player_ambiguous_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_SPELLINSTAKILLLOG` | `0x032F` | `wow_world_messages/src/world/shared/smsg_spellinstakilllog_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_SPELL_UPDATE_CHAIN_TARGETS` | `0x0330` | `wow_world_messages/src/world/shared/smsg_spell_update_chain_targets_vanilla_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_SPELLSTEALLOG` | `0x0333` | `wow_world_messages/src/world/shared/smsg_spellsteallog_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_DEFENSE_MESSAGE` | `0x033A` | `wow_world_messages/src/world/wrath/smsg_defense_message.rs` | 0; review build provenance |
| `SMSG_INSTANCE_DIFFICULTY` | `0x033B` | `wow_world_messages/src/world/shared/smsg_instance_difficulty_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_MOTD` | `0x033D` | `wow_world_messages/src/world/shared/smsg_motd_tbc_wrath.rs` | 1; review build provenance |
| `CMSG_MOVE_SET_CAN_TRANSITION_BETWEEN_SWIM_AND_FLY_ACK` | `0x0340` | `wow_world_messages/src/world/wrath/cmsg_move_set_can_transition_between_swim_and_fly_ack.rs` | 0; review build provenance |
| `SMSG_MOVE_SET_CAN_FLY` | `0x0343` | `wow_world_messages/src/world/shared/smsg_move_set_can_fly_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_MOVE_UNSET_CAN_FLY` | `0x0344` | `wow_world_messages/src/world/shared/smsg_move_unset_can_fly_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_MOVE_SET_CAN_FLY_ACK` | `0x0345` | `wow_world_messages/src/world/wrath/cmsg_move_set_can_fly_ack.rs` | 0; review build provenance |
| `CMSG_MOVE_SET_FLY` | `0x0346` | `wow_world_messages/src/world/wrath/cmsg_move_set_fly.rs` | 0; review build provenance |
| `CMSG_SOCKET_GEMS` | `0x0347` | `wow_world_messages/src/world/shared/cmsg_socket_gems_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_ARENA_TEAM_COMMAND_RESULT` | `0x0349` | `wow_world_messages/src/world/shared/smsg_arena_team_command_result_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_ARENA_TEAM_QUERY_RESPONSE` | `0x034C` | `wow_world_messages/src/world/shared/smsg_arena_team_query_response_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_ARENA_TEAM_ROSTER` | `0x034D` | `wow_world_messages/src/world/shared/cmsg_arena_team_roster_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_ARENA_TEAM_ROSTER` | `0x034E` | `wow_world_messages/src/world/wrath/smsg_arena_team_roster.rs` | 0; review build provenance |
| `CMSG_ARENA_TEAM_INVITE` | `0x034F` | `wow_world_messages/src/world/shared/cmsg_arena_team_invite_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_ARENA_TEAM_INVITE` | `0x0350` | `wow_world_messages/src/world/shared/smsg_arena_team_invite_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_ARENA_TEAM_ACCEPT` | `0x0351` | `wow_world_messages/src/world/shared/cmsg_arena_team_accept_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_ARENA_TEAM_DECLINE` | `0x0352` | `wow_world_messages/src/world/shared/cmsg_arena_team_decline_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_ARENA_TEAM_LEAVE` | `0x0353` | `wow_world_messages/src/world/shared/cmsg_arena_team_leave_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_ARENA_TEAM_REMOVE` | `0x0354` | `wow_world_messages/src/world/shared/cmsg_arena_team_remove_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_ARENA_TEAM_DISBAND` | `0x0355` | `wow_world_messages/src/world/shared/cmsg_arena_team_disband_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_ARENA_TEAM_LEADER` | `0x0356` | `wow_world_messages/src/world/shared/cmsg_arena_team_leader_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_ARENA_TEAM_EVENT` | `0x0357` | `wow_world_messages/src/world/shared/smsg_arena_team_event_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_BATTLEMASTER_JOIN_ARENA` | `0x0358` | `wow_world_messages/src/world/shared/cmsg_battlemaster_join_arena_tbc_wrath.rs` | 0; review build provenance |
| `MSG_MOVE_START_ASCEND` | `0x0359` | `wow_world_messages/src/world/wrath/msg_move_start_ascend.rs` | 0; review build provenance |
| `MSG_MOVE_STOP_ASCEND` | `0x035A` | `wow_world_messages/src/world/wrath/msg_move_stop_ascend.rs` | 0; review build provenance |
| `SMSG_ARENA_TEAM_STATS` | `0x035B` | `wow_world_messages/src/world/shared/smsg_arena_team_stats_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_LFG_JOIN` | `0x035C` | `wow_world_messages/src/world/wrath/cmsg_lfg_join.rs` | 0; review build provenance |
| `CMSG_LFG_LEAVE` | `0x035D` | `wow_world_messages/src/world/wrath/cmsg_lfg_leave.rs` | 0; review build provenance |
| `CMSG_SEARCH_LFG_JOIN` | `0x035E` | `wow_world_messages/src/world/wrath/cmsg_search_lfg_join.rs` | 0; review build provenance |
| `CMSG_SEARCH_LFG_LEAVE` | `0x035F` | `wow_world_messages/src/world/wrath/cmsg_search_lfg_leave.rs` | 0; review build provenance |
| `SMSG_UPDATE_LFG_LIST` | `0x0360` | `wow_world_messages/src/world/wrath/smsg_update_lfg_list.rs` | 0; review build provenance |
| `SMSG_LFG_PROPOSAL_UPDATE` | `0x0361` | `wow_world_messages/src/world/wrath/smsg_lfg_proposal_update.rs` | 0; review build provenance |
| `CMSG_LFG_PROPOSAL_RESULT` | `0x0362` | `wow_world_messages/src/world/wrath/cmsg_lfg_proposal_result.rs` | 0; review build provenance |
| `SMSG_LFG_ROLE_CHECK_UPDATE` | `0x0363` | `wow_world_messages/src/world/wrath/smsg_lfg_role_check_update.rs` | 0; review build provenance |
| `SMSG_LFG_JOIN_RESULT` | `0x0364` | `wow_world_messages/src/world/wrath/smsg_lfg_join_result.rs` | 0; review build provenance |
| `SMSG_LFG_QUEUE_STATUS` | `0x0365` | `wow_world_messages/src/world/wrath/smsg_lfg_queue_status.rs` | 0; review build provenance |
| `CMSG_SET_LFG_COMMENT` | `0x0366` | `wow_world_messages/src/world/shared/cmsg_set_lfg_comment_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_LFG_UPDATE_PLAYER` | `0x0367` | `wow_world_messages/src/world/wrath/smsg_lfg_update_player.rs` | 0; review build provenance |
| `SMSG_LFG_UPDATE_PARTY` | `0x0368` | `wow_world_messages/src/world/wrath/smsg_lfg_update_party.rs` | 0; review build provenance |
| `SMSG_LFG_UPDATE_SEARCH` | `0x0369` | `wow_world_messages/src/world/wrath/smsg_lfg_update_search.rs` | 0; review build provenance |
| `CMSG_LFG_SET_ROLES` | `0x036A` | `wow_world_messages/src/world/wrath/cmsg_lfg_set_roles.rs` | 0; review build provenance |
| `CMSG_LFG_SET_BOOT_VOTE` | `0x036C` | `wow_world_messages/src/world/wrath/cmsg_lfg_set_boot_vote.rs` | 0; review build provenance |
| `SMSG_LFG_BOOT_PROPOSAL_UPDATE` | `0x036D` | `wow_world_messages/src/world/wrath/smsg_lfg_boot_proposal_update.rs` | 0; review build provenance |
| `CMSG_LFD_PLAYER_LOCK_INFO_REQUEST` | `0x036E` | `wow_world_messages/src/world/wrath/cmsg_lfd_player_lock_info_request.rs` | 0; review build provenance |
| `SMSG_LFG_PLAYER_INFO` | `0x036F` | `wow_world_messages/src/world/wrath/smsg_lfg_player_info.rs` | 0; review build provenance |
| `CMSG_LFG_TELEPORT` | `0x0370` | `wow_world_messages/src/world/wrath/cmsg_lfg_teleport.rs` | 0; review build provenance |
| `CMSG_LFD_PARTY_LOCK_INFO_REQUEST` | `0x0371` | `wow_world_messages/src/world/wrath/cmsg_lfd_party_lock_info_request.rs` | 0; review build provenance |
| `SMSG_LFG_PARTY_INFO` | `0x0372` | `wow_world_messages/src/world/wrath/smsg_lfg_party_info.rs` | 0; review build provenance |
| `SMSG_TITLE_EARNED` | `0x0373` | `wow_world_messages/src/world/shared/smsg_title_earned_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_SET_TITLE` | `0x0374` | `wow_world_messages/src/world/shared/cmsg_set_title_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_CANCEL_MOUNT_AURA` | `0x0375` | `wow_world_messages/src/world/shared/cmsg_cancel_mount_aura_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_ARENA_ERROR` | `0x0376` | `wow_world_messages/src/world/shared/smsg_arena_error_tbc_wrath.rs` | 0; review build provenance |
| `MSG_INSPECT_ARENA_TEAMS_Client` | `0x0377` | `wow_world_messages/src/world/shared/msg_inspect_arena_teams_client_tbc_wrath.rs` | 0; review build provenance |
| `MSG_INSPECT_ARENA_TEAMS_Server` | `0x0377` | `wow_world_messages/src/world/shared/msg_inspect_arena_teams_server_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_DEATH_RELEASE_LOC` | `0x0378` | `wow_world_messages/src/world/wrath/smsg_death_release_loc.rs` | 0; review build provenance |
| `CMSG_CANCEL_TEMP_ENCHANTMENT` | `0x0379` | `wow_world_messages/src/world/shared/cmsg_cancel_temp_enchantment_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_FORCED_DEATH_UPDATE` | `0x037A` | `wow_world_messages/src/world/shared/smsg_forced_death_update_tbc_wrath.rs` | 0; review build provenance |
| `MSG_MOVE_SET_FLIGHT_SPEED_Server` | `0x037E` | `wow_world_messages/src/world/wrath/msg_move_set_flight_speed_server.rs` | 0; review build provenance |
| `MSG_MOVE_SET_FLIGHT_BACK_SPEED` | `0x0380` | `wow_world_messages/src/world/wrath/msg_move_set_flight_back_speed.rs` | 0; review build provenance |
| `SMSG_FORCE_FLIGHT_SPEED_CHANGE` | `0x0381` | `wow_world_messages/src/world/shared/smsg_force_flight_speed_change_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_FORCE_FLIGHT_SPEED_CHANGE_ACK` | `0x0382` | `wow_world_messages/src/world/wrath/cmsg_force_flight_speed_change_ack.rs` | 0; review build provenance |
| `SMSG_FORCE_FLIGHT_BACK_SPEED_CHANGE` | `0x0383` | `wow_world_messages/src/world/shared/smsg_force_flight_back_speed_change_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_FORCE_FLIGHT_BACK_SPEED_CHANGE_ACK` | `0x0384` | `wow_world_messages/src/world/wrath/cmsg_force_flight_back_speed_change_ack.rs` | 0; review build provenance |
| `SMSG_SPLINE_SET_FLIGHT_SPEED` | `0x0385` | `wow_world_messages/src/world/shared/smsg_spline_set_flight_speed_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_SPLINE_SET_FLIGHT_BACK_SPEED` | `0x0386` | `wow_world_messages/src/world/shared/smsg_spline_set_flight_back_speed_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_FLIGHT_SPLINE_SYNC` | `0x0388` | `wow_world_messages/src/world/wrath/smsg_flight_spline_sync.rs` | 0; review build provenance |
| `CMSG_SET_TAXI_BENCHMARK_MODE` | `0x0389` | `wow_world_messages/src/world/shared/cmsg_set_taxi_benchmark_mode_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_REALM_SPLIT` | `0x038B` | `wow_world_messages/src/world/shared/smsg_realm_split_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_REALM_SPLIT` | `0x038C` | `wow_world_messages/src/world/shared/cmsg_realm_split_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_MOVE_CHNG_TRANSPORT` | `0x038D` | `wow_world_messages/src/world/wrath/cmsg_move_chng_transport.rs` | 0; review build provenance |
| `MSG_PARTY_ASSIGNMENT_Client` | `0x038E` | `wow_world_messages/src/world/shared/msg_party_assignment_client_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_TIME_SYNC_REQ` | `0x0390` | `wow_world_messages/src/world/shared/smsg_time_sync_req_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_TIME_SYNC_RESP` | `0x0391` | `wow_world_messages/src/world/shared/cmsg_time_sync_resp_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_RESET_FAILED_NOTIFY` | `0x0396` | `wow_world_messages/src/world/wrath/smsg_reset_failed_notify.rs` | 0; review build provenance |
| `SMSG_LFG_DISABLED` | `0x0398` | `wow_world_messages/src/world/shared/smsg_lfg_disabled_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_UPDATE_COMBO_POINTS` | `0x039D` | `wow_world_messages/src/world/shared/smsg_update_combo_points_tbc_wrath.rs` | 0; review build provenance |
| `MSG_MOVE_START_DESCEND` | `0x03A7` | `wow_world_messages/src/world/wrath/msg_move_start_descend.rs` | 0; review build provenance |
| `SMSG_DISMOUNT` | `0x03AC` | `wow_world_messages/src/world/shared/smsg_dismount_tbc_wrath.rs` | 0; review build provenance |
| `MSG_MOVE_UPDATE_CAN_FLY_Server` | `0x03AD` | `wow_world_messages/src/world/wrath/msg_move_update_can_fly_server.rs` | 0; review build provenance |
| `MSG_RAID_READY_CHECK_CONFIRM_Client` | `0x03AE` | `wow_world_messages/src/world/shared/msg_raid_ready_check_confirm_client_tbc_wrath.rs` | 0; review build provenance |
| `MSG_RAID_READY_CHECK_CONFIRM_Server` | `0x03AE` | `wow_world_messages/src/world/shared/msg_raid_ready_check_confirm_server_tbc_wrath.rs` | 0; review build provenance |
| `CMSG_VOICE_SESSION_ENABLE` | `0x03AF` | `wow_world_messages/src/world/shared/cmsg_voice_session_enable_tbc_wrath.rs` | 0; review build provenance |
| `SMSG_GM_MESSAGECHAT` | `0x03B3` | `wow_world_messages/src/world/wrath/smsg_gm_messagechat.rs` | 0; review build provenance |
| `CMSG_COMMENTATOR_ENABLE` | `0x03B5` | `wow_world_messages/src/world/wrath/cmsg_commentator_enable.rs` | 0; review build provenance |
| `SMSG_CLEAR_TARGET` | `0x03BF` | `wow_world_messages/src/world/wrath/smsg_clear_target.rs` | 0; review build provenance |
| `SMSG_CROSSED_INEBRIATION_THRESHOLD` | `0x03C1` | `wow_world_messages/src/world/wrath/smsg_crossed_inebriation_threshold.rs` | 0; review build provenance |
| `SMSG_KICK_REASON` | `0x03C5` | `wow_world_messages/src/world/wrath/smsg_kick_reason.rs` | 0; review build provenance |
| `MSG_RAID_READY_CHECK_FINISHED_Client` | `0x03C6` | `wow_world_messages/src/world/wrath/msg_raid_ready_check_finished_client.rs` | 0; review build provenance |
| `CMSG_COMPLAIN` | `0x03C7` | `wow_world_messages/src/world/wrath/cmsg_complain.rs` | 0; review build provenance |
| `SMSG_COMPLAIN_RESULT` | `0x03C8` | `wow_world_messages/src/world/wrath/smsg_complain_result.rs` | 0; review build provenance |
| `SMSG_FEATURE_SYSTEM_STATUS` | `0x03C9` | `wow_world_messages/src/world/wrath/smsg_feature_system_status.rs` | 0; review build provenance |
| `CMSG_CHANNEL_DISPLAY_LIST` | `0x03D2` | `wow_world_messages/src/world/wrath/cmsg_channel_display_list.rs` | 0; review build provenance |
| `CMSG_SET_ACTIVE_VOICE_CHANNEL` | `0x03D3` | `wow_world_messages/src/world/wrath/cmsg_set_active_voice_channel.rs` | 0; review build provenance |
| `CMSG_GET_CHANNEL_MEMBER_COUNT` | `0x03D4` | `wow_world_messages/src/world/wrath/cmsg_get_channel_member_count.rs` | 0; review build provenance |
| `SMSG_CHANNEL_MEMBER_COUNT` | `0x03D5` | `wow_world_messages/src/world/wrath/smsg_channel_member_count.rs` | 0; review build provenance |
| `CMSG_CHANNEL_VOICE_ON` | `0x03D6` | `wow_world_messages/src/world/wrath/cmsg_channel_voice_on.rs` | 0; review build provenance |
| `CMSG_REPORT_PVP_AFK` | `0x03E4` | `wow_world_messages/src/world/wrath/cmsg_report_pvp_afk.rs` | 0; review build provenance |
| `CMSG_GUILD_BANKER_ACTIVATE` | `0x03E6` | `wow_world_messages/src/world/wrath/cmsg_guild_banker_activate.rs` | 0; review build provenance |
| `CMSG_GUILD_BANK_QUERY_TAB` | `0x03E7` | `wow_world_messages/src/world/wrath/cmsg_guild_bank_query_tab.rs` | 0; review build provenance |
| `SMSG_GUILD_BANK_LIST` | `0x03E8` | `wow_world_messages/src/world/wrath/smsg_guild_bank_list.rs` | 0; review build provenance |
| `CMSG_GUILD_BANK_SWAP_ITEMS` | `0x03E9` | `wow_world_messages/src/world/wrath/cmsg_guild_bank_swap_items.rs` | 0; review build provenance |
| `CMSG_GUILD_BANK_BUY_TAB` | `0x03EA` | `wow_world_messages/src/world/wrath/cmsg_guild_bank_buy_tab.rs` | 0; review build provenance |
| `CMSG_GUILD_BANK_UPDATE_TAB` | `0x03EB` | `wow_world_messages/src/world/wrath/cmsg_guild_bank_update_tab.rs` | 0; review build provenance |
| `CMSG_GUILD_BANK_DEPOSIT_MONEY` | `0x03EC` | `wow_world_messages/src/world/wrath/cmsg_guild_bank_deposit_money.rs` | 0; review build provenance |
| `CMSG_GUILD_BANK_WITHDRAW_MONEY` | `0x03ED` | `wow_world_messages/src/world/wrath/cmsg_guild_bank_withdraw_money.rs` | 0; review build provenance |
| `MSG_GUILD_BANK_LOG_QUERY_Client` | `0x03EE` | `wow_world_messages/src/world/wrath/msg_guild_bank_log_query_client.rs` | 0; review build provenance |
| `MSG_GUILD_BANK_LOG_QUERY_Server` | `0x03EE` | `wow_world_messages/src/world/wrath/msg_guild_bank_log_query_server.rs` | 0; review build provenance |
| `CMSG_SET_CHANNEL_WATCH` | `0x03EF` | `wow_world_messages/src/world/wrath/cmsg_set_channel_watch.rs` | 0; review build provenance |
| `SMSG_USERLIST_ADD` | `0x03F0` | `wow_world_messages/src/world/wrath/smsg_userlist_add.rs` | 0; review build provenance |
| `SMSG_USERLIST_REMOVE` | `0x03F1` | `wow_world_messages/src/world/wrath/smsg_userlist_remove.rs` | 0; review build provenance |
| `SMSG_USERLIST_UPDATE` | `0x03F2` | `wow_world_messages/src/world/wrath/smsg_userlist_update.rs` | 0; review build provenance |
| `CMSG_CLEAR_CHANNEL_WATCH` | `0x03F3` | `wow_world_messages/src/world/wrath/cmsg_clear_channel_watch.rs` | 0; review build provenance |
| `SMSG_INSPECT_TALENT` | `0x03F4` | `wow_world_messages/src/world/wrath/smsg_inspect_talent.rs` | 0; review build provenance |
| `CMSG_SPELLCLICK` | `0x03F8` | `wow_world_messages/src/world/wrath/cmsg_spellclick.rs` | 0; review build provenance |
| `SMSG_LOOT_LIST` | `0x03F9` | `wow_world_messages/src/world/wrath/smsg_loot_list.rs` | 0; review build provenance |
| `MSG_GUILD_PERMISSIONS_Client` | `0x03FD` | `wow_world_messages/src/world/wrath/msg_guild_permissions_client.rs` | 0; review build provenance |
| `MSG_GUILD_PERMISSIONS_Server` | `0x03FD` | `wow_world_messages/src/world/wrath/msg_guild_permissions_server.rs` | 0; review build provenance |
| `MSG_GUILD_BANK_MONEY_WITHDRAWN_Client` | `0x03FE` | `wow_world_messages/src/world/wrath/msg_guild_bank_money_withdrawn_client.rs` | 0; review build provenance |
| `MSG_GUILD_BANK_MONEY_WITHDRAWN_Server` | `0x03FE` | `wow_world_messages/src/world/wrath/msg_guild_bank_money_withdrawn_server.rs` | 0; review build provenance |
| `MSG_GUILD_EVENT_LOG_QUERY_Client` | `0x03FF` | `wow_world_messages/src/world/wrath/msg_guild_event_log_query_client.rs` | 0; review build provenance |
| `MSG_GUILD_EVENT_LOG_QUERY_Server` | `0x03FF` | `wow_world_messages/src/world/wrath/msg_guild_event_log_query_server.rs` | 0; review build provenance |
| `CMSG_GET_MIRRORIMAGE_DATA` | `0x0401` | `wow_world_messages/src/world/wrath/cmsg_get_mirrorimage_data.rs` | 0; review build provenance |
| `SMSG_MIRRORIMAGE_DATA` | `0x0402` | `wow_world_messages/src/world/wrath/smsg_mirrorimage_data.rs` | 0; review build provenance |
| `CMSG_KEEP_ALIVE` | `0x0407` | `wow_world_messages/src/world/wrath/cmsg_keep_alive.rs` | 0; review build provenance |
| `CMSG_OPT_OUT_OF_LOOT` | `0x0409` | `wow_world_messages/src/world/wrath/cmsg_opt_out_of_loot.rs` | 0; review build provenance |
| `MSG_QUERY_GUILD_BANK_TEXT_Client` | `0x040A` | `wow_world_messages/src/world/wrath/msg_query_guild_bank_text_client.rs` | 0; review build provenance |
| `MSG_QUERY_GUILD_BANK_TEXT_Server` | `0x040A` | `wow_world_messages/src/world/wrath/msg_query_guild_bank_text_server.rs` | 0; review build provenance |
| `CMSG_SET_GUILD_BANK_TEXT` | `0x040B` | `wow_world_messages/src/world/wrath/cmsg_set_guild_bank_text.rs` | 0; review build provenance |
| `CMSG_GRANT_LEVEL` | `0x040D` | `wow_world_messages/src/world/wrath/cmsg_grant_level.rs` | 0; review build provenance |
| `SMSG_OVERRIDE_LIGHT` | `0x0412` | `wow_world_messages/src/world/wrath/smsg_override_light.rs` | 0; review build provenance |
| `SMSG_TOTEM_CREATED` | `0x0413` | `wow_world_messages/src/world/wrath/smsg_totem_created.rs` | 0; review build provenance |
| `CMSG_TOTEM_DESTROYED` | `0x0414` | `wow_world_messages/src/world/wrath/cmsg_totem_destroyed.rs` | 0; review build provenance |
| `CMSG_QUESTGIVER_STATUS_MULTIPLE_QUERY` | `0x0417` | `wow_world_messages/src/world/wrath/cmsg_questgiver_status_multiple_query.rs` | 0; review build provenance |
| `SMSG_QUESTGIVER_STATUS_MULTIPLE` | `0x0418` | `wow_world_messages/src/world/wrath/smsg_questgiver_status_multiple.rs` | 0; review build provenance |
| `CMSG_SET_PLAYER_DECLINED_NAMES` | `0x0419` | `wow_world_messages/src/world/wrath/cmsg_set_player_declined_names.rs` | 0; review build provenance |
| `SMSG_SET_PLAYER_DECLINED_NAMES_RESULT` | `0x041A` | `wow_world_messages/src/world/wrath/smsg_set_player_declined_names_result.rs` | 0; review build provenance |
| `SMSG_SEND_UNLEARN_SPELLS` | `0x041E` | `wow_world_messages/src/world/wrath/smsg_send_unlearn_spells.rs` | 0; review build provenance |
| `SMSG_PROPOSE_LEVEL_GRANT` | `0x041F` | `wow_world_messages/src/world/wrath/smsg_propose_level_grant.rs` | 0; review build provenance |
| `CMSG_ACCEPT_LEVEL_GRANT` | `0x0420` | `wow_world_messages/src/world/wrath/cmsg_accept_level_grant.rs` | 0; review build provenance |
| `SMSG_REFER_A_FRIEND_FAILURE` | `0x0421` | `wow_world_messages/src/world/wrath/smsg_refer_a_friend_failure.rs` | 0; review build provenance |
| `SMSG_SPLINE_MOVE_SET_FLYING` | `0x0422` | `wow_world_messages/src/world/wrath/smsg_spline_move_set_flying.rs` | 0; review build provenance |
| `SMSG_SPLINE_MOVE_UNSET_FLYING` | `0x0423` | `wow_world_messages/src/world/wrath/smsg_spline_move_unset_flying.rs` | 0; review build provenance |
| `CMSG_ALTER_APPEARANCE` | `0x0426` | `wow_world_messages/src/world/wrath/cmsg_alter_appearance.rs` | 0; review build provenance |
| `SMSG_ENABLE_BARBER_SHOP` | `0x0427` | `wow_world_messages/src/world/wrath/smsg_enable_barber_shop.rs` | 0; review build provenance |
| `SMSG_BARBER_SHOP_RESULT` | `0x0428` | `wow_world_messages/src/world/wrath/smsg_barber_shop_result.rs` | 0; review build provenance |
| `CMSG_CALENDAR_GET_CALENDAR` | `0x0429` | `wow_world_messages/src/world/wrath/cmsg_calendar_get_calendar.rs` | 0; review build provenance |
| `CMSG_CALENDAR_GET_EVENT` | `0x042A` | `wow_world_messages/src/world/wrath/cmsg_calendar_get_event.rs` | 0; review build provenance |
| `CMSG_CALENDAR_GUILD_FILTER` | `0x042B` | `wow_world_messages/src/world/wrath/cmsg_calendar_guild_filter.rs` | 0; review build provenance |
| `CMSG_CALENDAR_ARENA_TEAM` | `0x042C` | `wow_world_messages/src/world/wrath/cmsg_calendar_arena_team.rs` | 0; review build provenance |
| `CMSG_CALENDAR_ADD_EVENT` | `0x042D` | `wow_world_messages/src/world/wrath/cmsg_calendar_add_event.rs` | 0; review build provenance |
| `CMSG_CALENDAR_UPDATE_EVENT` | `0x042E` | `wow_world_messages/src/world/wrath/cmsg_calendar_update_event.rs` | 0; review build provenance |
| `CMSG_CALENDAR_REMOVE_EVENT` | `0x042F` | `wow_world_messages/src/world/wrath/cmsg_calendar_remove_event.rs` | 0; review build provenance |
| `CMSG_CALENDAR_COPY_EVENT` | `0x0430` | `wow_world_messages/src/world/wrath/cmsg_calendar_copy_event.rs` | 0; review build provenance |
| `CMSG_CALENDAR_EVENT_INVITE` | `0x0431` | `wow_world_messages/src/world/wrath/cmsg_calendar_event_invite.rs` | 0; review build provenance |
| `CMSG_CALENDAR_EVENT_RSVP` | `0x0432` | `wow_world_messages/src/world/wrath/cmsg_calendar_event_rsvp.rs` | 0; review build provenance |
| `CMSG_CALENDAR_EVENT_REMOVE_INVITE` | `0x0433` | `wow_world_messages/src/world/wrath/cmsg_calendar_event_remove_invite.rs` | 0; review build provenance |
| `CMSG_CALENDAR_EVENT_STATUS` | `0x0434` | `wow_world_messages/src/world/wrath/cmsg_calendar_event_status.rs` | 0; review build provenance |
| `CMSG_CALENDAR_EVENT_MODERATOR_STATUS` | `0x0435` | `wow_world_messages/src/world/wrath/cmsg_calendar_event_moderator_status.rs` | 0; review build provenance |
| `SMSG_CALENDAR_SEND_CALENDAR` | `0x0436` | `wow_world_messages/src/world/wrath/smsg_calendar_send_calendar.rs` | 0; review build provenance |
| `SMSG_CALENDAR_SEND_EVENT` | `0x0437` | `wow_world_messages/src/world/wrath/smsg_calendar_send_event.rs` | 0; review build provenance |
| `SMSG_CALENDAR_FILTER_GUILD` | `0x0438` | `wow_world_messages/src/world/wrath/smsg_calendar_filter_guild.rs` | 0; review build provenance |
| `SMSG_CALENDAR_ARENA_TEAM` | `0x0439` | `wow_world_messages/src/world/wrath/smsg_calendar_arena_team.rs` | 0; review build provenance |
| `SMSG_CALENDAR_EVENT_INVITE` | `0x043A` | `wow_world_messages/src/world/wrath/smsg_calendar_event_invite.rs` | 0; review build provenance |
| `SMSG_CALENDAR_EVENT_INVITE_REMOVED` | `0x043B` | `wow_world_messages/src/world/wrath/smsg_calendar_event_invite_removed.rs` | 0; review build provenance |
| `SMSG_CALENDAR_EVENT_STATUS` | `0x043C` | `wow_world_messages/src/world/wrath/smsg_calendar_event_status.rs` | 0; review build provenance |
| `SMSG_CALENDAR_COMMAND_RESULT` | `0x043D` | `wow_world_messages/src/world/wrath/smsg_calendar_command_result.rs` | 0; review build provenance |
| `SMSG_CALENDAR_RAID_LOCKOUT_ADDED` | `0x043E` | `wow_world_messages/src/world/wrath/smsg_calendar_raid_lockout_added.rs` | 0; review build provenance |
| `SMSG_CALENDAR_RAID_LOCKOUT_REMOVED` | `0x043F` | `wow_world_messages/src/world/wrath/smsg_calendar_raid_lockout_removed.rs` | 0; review build provenance |
| `SMSG_CALENDAR_EVENT_INVITE_ALERT` | `0x0440` | `wow_world_messages/src/world/wrath/smsg_calendar_event_invite_alert.rs` | 0; review build provenance |
| `SMSG_CALENDAR_EVENT_INVITE_REMOVED_ALERT` | `0x0441` | `wow_world_messages/src/world/wrath/smsg_calendar_event_invite_removed_alert.rs` | 0; review build provenance |
| `SMSG_CALENDAR_EVENT_REMOVED_ALERT` | `0x0443` | `wow_world_messages/src/world/wrath/smsg_calendar_event_removed_alert.rs` | 0; review build provenance |
| `SMSG_CALENDAR_EVENT_UPDATED_ALERT` | `0x0444` | `wow_world_messages/src/world/wrath/smsg_calendar_event_updated_alert.rs` | 0; review build provenance |
| `SMSG_CALENDAR_EVENT_MODERATOR_STATUS_ALERT` | `0x0445` | `wow_world_messages/src/world/wrath/smsg_calendar_event_moderator_status_alert.rs` | 0; review build provenance |
| `CMSG_CALENDAR_COMPLAIN` | `0x0446` | `wow_world_messages/src/world/wrath/cmsg_calendar_complain.rs` | 0; review build provenance |
| `CMSG_CALENDAR_GET_NUM_PENDING` | `0x0447` | `wow_world_messages/src/world/wrath/cmsg_calendar_get_num_pending.rs` | 0; review build provenance |
| `SMSG_CALENDAR_SEND_NUM_PENDING` | `0x0448` | `wow_world_messages/src/world/wrath/smsg_calendar_send_num_pending.rs` | 0; review build provenance |
| `MSG_MOVE_SET_PITCH_RATE_Server` | `0x045B` | `wow_world_messages/src/world/wrath/msg_move_set_pitch_rate_server.rs` | 0; review build provenance |
| `SMSG_FORCE_PITCH_RATE_CHANGE` | `0x045C` | `wow_world_messages/src/world/wrath/smsg_force_pitch_rate_change.rs` | 0; review build provenance |
| `SMSG_CALENDAR_EVENT_INVITE_NOTES` | `0x0460` | `wow_world_messages/src/world/wrath/smsg_calendar_event_invite_notes.rs` | 0; review build provenance |
| `SMSG_CALENDAR_EVENT_INVITE_NOTES_ALERT` | `0x0461` | `wow_world_messages/src/world/wrath/smsg_calendar_event_invite_notes_alert.rs` | 0; review build provenance |
| `CMSG_UPDATE_MISSILE_TRAJECTORY` | `0x0462` | `wow_world_messages/src/world/wrath/cmsg_update_missile_trajectory.rs` | 0; review build provenance |
| `SMSG_UPDATE_ACCOUNT_DATA_COMPLETE` | `0x0463` | `wow_world_messages/src/world/wrath/smsg_update_account_data_complete.rs` | 0; review build provenance |
| `SMSG_TRIGGER_MOVIE` | `0x0464` | `wow_world_messages/src/world/wrath/smsg_trigger_movie.rs` | 0; review build provenance |
| `CMSG_COMPLETE_MOVIE` | `0x0465` | `wow_world_messages/src/world/wrath/cmsg_complete_movie.rs` | 0; review build provenance |
| `SMSG_ACHIEVEMENT_EARNED` | `0x0468` | `wow_world_messages/src/world/wrath/smsg_achievement_earned.rs` | 0; review build provenance |
| `SMSG_CRITERIA_UPDATE` | `0x046A` | `wow_world_messages/src/world/wrath/smsg_criteria_update.rs` | 0; review build provenance |
| `CMSG_QUERY_INSPECT_ACHIEVEMENTS` | `0x046B` | `wow_world_messages/src/world/wrath/cmsg_query_inspect_achievements.rs` | 0; review build provenance |
| `SMSG_RESPOND_INSPECT_ACHIEVEMENTS` | `0x046C` | `wow_world_messages/src/world/wrath/smsg_respond_inspect_achievements.rs` | 0; review build provenance |
| `CMSG_DISMISS_CONTROLLED_VEHICLE` | `0x046D` | `wow_world_messages/src/world/wrath/cmsg_dismiss_controlled_vehicle.rs` | 0; review build provenance |
| `SMSG_QUESTUPDATE_ADD_PVP_KILL` | `0x046F` | `wow_world_messages/src/world/wrath/smsg_questupdate_add_pvp_kill.rs` | 0; review build provenance |
| `SMSG_CALENDAR_RAID_LOCKOUT_UPDATED` | `0x0471` | `wow_world_messages/src/world/wrath/smsg_calendar_raid_lockout_updated.rs` | 0; review build provenance |
| `CMSG_CHAR_CUSTOMIZE` | `0x0473` | `wow_world_messages/src/world/wrath/cmsg_char_customize.rs` | 0; review build provenance |
| `SMSG_CHAR_CUSTOMIZE` | `0x0474` | `wow_world_messages/src/world/wrath/smsg_char_customize.rs` | 0; review build provenance |
| `CMSG_REQUEST_VEHICLE_EXIT` | `0x0476` | `wow_world_messages/src/world/wrath/cmsg_request_vehicle_exit.rs` | 0; review build provenance |
| `CMSG_REQUEST_VEHICLE_PREV_SEAT` | `0x0477` | `wow_world_messages/src/world/wrath/cmsg_request_vehicle_prev_seat.rs` | 0; review build provenance |
| `CMSG_REQUEST_VEHICLE_NEXT_SEAT` | `0x0478` | `wow_world_messages/src/world/wrath/cmsg_request_vehicle_next_seat.rs` | 0; review build provenance |
| `CMSG_REQUEST_VEHICLE_SWITCH_SEAT` | `0x0479` | `wow_world_messages/src/world/wrath/cmsg_request_vehicle_switch_seat.rs` | 0; review build provenance |
| `CMSG_PET_LEARN_TALENT` | `0x047A` | `wow_world_messages/src/world/wrath/cmsg_pet_learn_talent.rs` | 0; review build provenance |
| `SMSG_SET_PHASE_SHIFT` | `0x047C` | `wow_world_messages/src/world/wrath/smsg_set_phase_shift.rs` | 0; review build provenance |
| `SMSG_ALL_ACHIEVEMENT_DATA` | `0x047D` | `wow_world_messages/src/world/wrath/smsg_all_achievement_data.rs` | 0; review build provenance |
| `SMSG_POWER_UPDATE` | `0x0480` | `wow_world_messages/src/world/wrath/smsg_power_update.rs` | 0; review build provenance |
| `CMSG_GAMEOBJ_REPORT_USE` | `0x0481` | `wow_world_messages/src/world/wrath/cmsg_gameobj_report_use.rs` | 0; review build provenance |
| `SMSG_HIGHEST_THREAT_UPDATE` | `0x0482` | `wow_world_messages/src/world/wrath/smsg_highest_threat_update.rs` | 0; review build provenance |
| `SMSG_THREAT_UPDATE` | `0x0483` | `wow_world_messages/src/world/wrath/smsg_threat_update.rs` | 0; review build provenance |
| `SMSG_THREAT_REMOVE` | `0x0484` | `wow_world_messages/src/world/wrath/smsg_threat_remove.rs` | 0; review build provenance |
| `SMSG_THREAT_CLEAR` | `0x0485` | `wow_world_messages/src/world/wrath/smsg_threat_clear.rs` | 0; review build provenance |
| `SMSG_CONVERT_RUNE` | `0x0486` | `wow_world_messages/src/world/wrath/smsg_convert_rune.rs` | 0; review build provenance |
| `SMSG_RESYNC_RUNES` | `0x0487` | `wow_world_messages/src/world/wrath/smsg_resync_runes.rs` | 0; review build provenance |
| `SMSG_ADD_RUNE_POWER` | `0x0488` | `wow_world_messages/src/world/wrath/smsg_add_rune_power.rs` | 0; review build provenance |
| `CMSG_REMOVE_GLYPH` | `0x048A` | `wow_world_messages/src/world/wrath/cmsg_remove_glyph.rs` | 0; review build provenance |
| `CMSG_DISMISS_CRITTER` | `0x048D` | `wow_world_messages/src/world/wrath/cmsg_dismiss_critter.rs` | 0; review build provenance |
| `CMSG_AUCTION_LIST_PENDING_SALES` | `0x048F` | `wow_world_messages/src/world/wrath/cmsg_auction_list_pending_sales.rs` | 0; review build provenance |
| `SMSG_AUCTION_LIST_PENDING_SALES` | `0x0490` | `wow_world_messages/src/world/wrath/smsg_auction_list_pending_sales.rs` | 0; review build provenance |
| `SMSG_MODIFY_COOLDOWN` | `0x0491` | `wow_world_messages/src/world/wrath/smsg_modify_cooldown.rs` | 0; review build provenance |
| `SMSG_PET_UPDATE_COMBO_POINTS` | `0x0492` | `wow_world_messages/src/world/wrath/smsg_pet_update_combo_points.rs` | 0; review build provenance |
| `CMSG_ENABLETAXI` | `0x0493` | `wow_world_messages/src/world/wrath/cmsg_enabletaxi.rs` | 0; review build provenance |
| `SMSG_PRE_RESURRECT` | `0x0494` | `wow_world_messages/src/world/wrath/smsg_pre_resurrect.rs` | 0; review build provenance |
| `SMSG_AURA_UPDATE_ALL` | `0x0495` | `wow_world_messages/src/world/wrath/smsg_aura_update_all.rs` | 0; review build provenance |
| `SMSG_AURA_UPDATE` | `0x0496` | `wow_world_messages/src/world/wrath/smsg_aura_update.rs` | 0; review build provenance |
| `SMSG_SERVER_FIRST_ACHIEVEMENT` | `0x0498` | `wow_world_messages/src/world/wrath/smsg_server_first_achievement.rs` | 0; review build provenance |
| `SMSG_PET_LEARNED_SPELL` | `0x0499` | `wow_world_messages/src/world/wrath/smsg_pet_learned_spell.rs` | 0; review build provenance |
| `SMSG_PET_UNLEARNED_SPELL` | `0x049A` | `wow_world_messages/src/world/wrath/smsg_pet_unlearned_spell.rs` | 0; review build provenance |
| `CMSG_CHANGE_SEATS_ON_CONTROLLED_VEHICLE` | `0x049B` | `wow_world_messages/src/world/wrath/cmsg_change_seats_on_controlled_vehicle.rs` | 0; review build provenance |
| `CMSG_HEARTH_AND_RESURRECT` | `0x049C` | `wow_world_messages/src/world/wrath/cmsg_hearth_and_resurrect.rs` | 0; review build provenance |
| `SMSG_ON_CANCEL_EXPECTED_RIDE_VEHICLE_AURA` | `0x049D` | `wow_world_messages/src/world/wrath/smsg_on_cancel_expected_ride_vehicle_aura.rs` | 0; review build provenance |
| `SMSG_CRITERIA_DELETED` | `0x049E` | `wow_world_messages/src/world/wrath/smsg_criteria_deleted.rs` | 0; review build provenance |
| `SMSG_ACHIEVEMENT_DELETED` | `0x049F` | `wow_world_messages/src/world/wrath/smsg_achievement_deleted.rs` | 0; review build provenance |
| `SMSG_BATTLEGROUND_INFO_THROTTLED` | `0x04A6` | `wow_world_messages/src/world/wrath/smsg_battleground_info_throttled.rs` | 0; review build provenance |
| `SMSG_PLAYER_VEHICLE_DATA` | `0x04A7` | `wow_world_messages/src/world/wrath/smsg_player_vehicle_data.rs` | 0; review build provenance |
| `CMSG_PLAYER_VEHICLE_ENTER` | `0x04A8` | `wow_world_messages/src/world/wrath/cmsg_player_vehicle_enter.rs` | 0; review build provenance |
| `CMSG_CONTROLLER_EJECT_PASSENGER` | `0x04A9` | `wow_world_messages/src/world/wrath/cmsg_controller_eject_passenger.rs` | 0; review build provenance |
| `SMSG_PET_GUIDS` | `0x04AA` | `wow_world_messages/src/world/wrath/smsg_pet_guids.rs` | 0; review build provenance |
| `SMSG_CLIENTCACHE_VERSION` | `0x04AB` | `wow_world_messages/src/world/wrath/smsg_clientcache_version.rs` | 0; review build provenance |
| `SMSG_ITEM_REFUND_INFO_RESPONSE` | `0x04B2` | `wow_world_messages/src/world/wrath/smsg_item_refund_info_response.rs` | 0; review build provenance |
| `CMSG_ITEM_REFUND_INFO` | `0x04B3` | `wow_world_messages/src/world/wrath/cmsg_item_refund_info.rs` | 0; review build provenance |
| `CMSG_ITEM_REFUND` | `0x04B4` | `wow_world_messages/src/world/wrath/cmsg_item_refund.rs` | 0; review build provenance |
| `SMSG_ITEM_REFUND_RESULT` | `0x04B5` | `wow_world_messages/src/world/wrath/smsg_item_refund_result.rs` | 0; review build provenance |
| `CMSG_CORPSE_MAP_POSITION_QUERY` | `0x04B6` | `wow_world_messages/src/world/wrath/cmsg_corpse_map_position_query.rs` | 0; review build provenance |
| `SMSG_CORPSE_MAP_POSITION_QUERY_RESPONSE` | `0x04B7` | `wow_world_messages/src/world/wrath/smsg_corpse_map_position_query_response.rs` | 0; review build provenance |
| `CMSG_CALENDAR_EVENT_SIGNUP` | `0x04BA` | `wow_world_messages/src/world/wrath/cmsg_calendar_event_signup.rs` | 0; review build provenance |
| `SMSG_CALENDAR_CLEAR_PENDING_ACTION` | `0x04BB` | `wow_world_messages/src/world/wrath/smsg_calendar_clear_pending_action.rs` | 0; review build provenance |
| `SMSG_EQUIPMENT_SET_LIST` | `0x04BC` | `wow_world_messages/src/world/wrath/smsg_equipment_set_list.rs` | 0; review build provenance |
| `CMSG_EQUIPMENT_SET_SAVE` | `0x04BD` | `wow_world_messages/src/world/wrath/cmsg_equipment_set_save.rs` | 0; review build provenance |
| `CMSG_UPDATE_PROJECTILE_POSITION` | `0x04BE` | `wow_world_messages/src/world/wrath/cmsg_update_projectile_position.rs` | 0; review build provenance |
| `SMSG_SET_PROJECTILE_POSITION` | `0x04BF` | `wow_world_messages/src/world/wrath/smsg_set_projectile_position.rs` | 0; review build provenance |
| `SMSG_TALENTS_INFO` | `0x04C0` | `wow_world_messages/src/world/wrath/smsg_talents_info.rs` | 0; review build provenance |
| `CMSG_LEARN_PREVIEW_TALENTS` | `0x04C1` | `wow_world_messages/src/world/wrath/cmsg_learn_preview_talents.rs` | 0; review build provenance |
| `CMSG_LEARN_PREVIEW_TALENTS_PET` | `0x04C2` | `wow_world_messages/src/world/wrath/cmsg_learn_preview_talents_pet.rs` | 0; review build provenance |
| `SMSG_ARENA_UNIT_DESTROYED` | `0x04C7` | `wow_world_messages/src/world/wrath/smsg_arena_unit_destroyed.rs` | 0; review build provenance |
| `SMSG_ARENA_TEAM_CHANGE_FAILED_QUEUED` | `0x04C8` | `wow_world_messages/src/world/wrath/smsg_arena_team_change_failed_queued.rs` | 0; review build provenance |
| `SMSG_MOVE_GRAVITY_DISABLE` | `0x04CE` | `wow_world_messages/src/world/wrath/smsg_move_gravity_disable.rs` | 0; review build provenance |
| `CMSG_MOVE_GRAVITY_DISABLE_ACK` | `0x04CF` | `wow_world_messages/src/world/wrath/cmsg_move_gravity_disable_ack.rs` | 0; review build provenance |
| `SMSG_MOVE_GRAVITY_ENABLE` | `0x04D0` | `wow_world_messages/src/world/wrath/smsg_move_gravity_enable.rs` | 0; review build provenance |
| `CMSG_MOVE_GRAVITY_ENABLE_ACK` | `0x04D1` | `wow_world_messages/src/world/wrath/cmsg_move_gravity_enable_ack.rs` | 0; review build provenance |
| `MSG_MOVE_GRAVITY_CHNG_Server` | `0x04D2` | `wow_world_messages/src/world/wrath/msg_move_gravity_chng_server.rs` | 0; review build provenance |
| `SMSG_SPLINE_MOVE_GRAVITY_DISABLE` | `0x04D3` | `wow_world_messages/src/world/wrath/smsg_spline_move_gravity_disable.rs` | 0; review build provenance |
| `SMSG_SPLINE_MOVE_GRAVITY_ENABLE` | `0x04D4` | `wow_world_messages/src/world/wrath/smsg_spline_move_gravity_enable.rs` | 0; review build provenance |
| `CMSG_EQUIPMENT_SET_USE` | `0x04D5` | `wow_world_messages/src/world/wrath/cmsg_equipment_set_use.rs` | 0; review build provenance |
| `SMSG_EQUIPMENT_SET_USE_RESULT` | `0x04D6` | `wow_world_messages/src/world/wrath/smsg_equipment_set_use_result.rs` | 0; review build provenance |
| `CMSG_CHAR_FACTION_CHANGE` | `0x04D9` | `wow_world_messages/src/world/wrath/cmsg_char_faction_change.rs` | 0; review build provenance |
| `SMSG_CHAR_FACTION_CHANGE` | `0x04DA` | `wow_world_messages/src/world/wrath/smsg_char_faction_change.rs` | 0; review build provenance |
| `SMSG_BATTLEFIELD_MGR_ENTRY_INVITE` | `0x04DE` | `wow_world_messages/src/world/wrath/smsg_battlefield_mgr_entry_invite.rs` | 0; review build provenance |
| `CMSG_BATTLEFIELD_MGR_ENTRY_INVITE_RESPONSE` | `0x04DF` | `wow_world_messages/src/world/wrath/cmsg_battlefield_mgr_entry_invite_response.rs` | 0; review build provenance |
| `SMSG_BATTLEFIELD_MGR_ENTERED` | `0x04E0` | `wow_world_messages/src/world/wrath/smsg_battlefield_mgr_entered.rs` | 0; review build provenance |
| `SMSG_BATTLEFIELD_MGR_QUEUE_INVITE` | `0x04E1` | `wow_world_messages/src/world/wrath/smsg_battlefield_mgr_queue_invite.rs` | 0; review build provenance |
| `CMSG_BATTLEFIELD_MGR_QUEUE_INVITE_RESPONSE` | `0x04E2` | `wow_world_messages/src/world/wrath/cmsg_battlefield_mgr_queue_invite_response.rs` | 0; review build provenance |
| `SMSG_BATTLEFIELD_MGR_QUEUE_REQUEST_RESPONSE` | `0x04E4` | `wow_world_messages/src/world/wrath/smsg_battlefield_mgr_queue_request_response.rs` | 0; review build provenance |
| `SMSG_BATTLEFIELD_MGR_EJECT_PENDING` | `0x04E5` | `wow_world_messages/src/world/wrath/smsg_battlefield_mgr_eject_pending.rs` | 0; review build provenance |
| `SMSG_BATTLEFIELD_MGR_EJECTED` | `0x04E6` | `wow_world_messages/src/world/wrath/smsg_battlefield_mgr_ejected.rs` | 0; review build provenance |
| `CMSG_BATTLEFIELD_MGR_EXIT_REQUEST` | `0x04E7` | `wow_world_messages/src/world/wrath/cmsg_battlefield_mgr_exit_request.rs` | 0; review build provenance |
| `SMSG_BATTLEFIELD_MGR_STATE_CHANGE` | `0x04E8` | `wow_world_messages/src/world/wrath/smsg_battlefield_mgr_state_change.rs` | 0; review build provenance |
| `MSG_SET_RAID_DIFFICULTY_Client` | `0x04EB` | `wow_world_messages/src/world/wrath/msg_set_raid_difficulty_client.rs` | 0; review build provenance |
| `MSG_SET_RAID_DIFFICULTY_Server` | `0x04EB` | `wow_world_messages/src/world/wrath/msg_set_raid_difficulty_server.rs` | 0; review build provenance |
| `SMSG_TOGGLE_XP_GAIN` | `0x04ED` | `wow_world_messages/src/world/wrath/smsg_toggle_xp_gain.rs` | 0; review build provenance |
| `SMSG_GMRESPONSE_DB_ERROR` | `0x04EE` | `wow_world_messages/src/world/wrath/smsg_gmresponse_db_error.rs` | 0; review build provenance |
| `SMSG_GMRESPONSE_RECEIVED` | `0x04EF` | `wow_world_messages/src/world/wrath/smsg_gmresponse_received.rs` | 0; review build provenance |
| `CMSG_GMRESPONSE_RESOLVE` | `0x04F0` | `wow_world_messages/src/world/wrath/cmsg_gmresponse_resolve.rs` | 0; review build provenance |
| `SMSG_GMRESPONSE_STATUS_UPDATE` | `0x04F1` | `wow_world_messages/src/world/wrath/smsg_gmresponse_status_update.rs` | 0; review build provenance |
| `CMSG_WORLD_STATE_UI_TIMER_UPDATE` | `0x04F6` | `wow_world_messages/src/world/wrath/cmsg_world_state_ui_timer_update.rs` | 0; review build provenance |
| `SMSG_WORLD_STATE_UI_TIMER_UPDATE` | `0x04F7` | `wow_world_messages/src/world/wrath/smsg_world_state_ui_timer_update.rs` | 0; review build provenance |
| `CMSG_CHAR_RACE_CHANGE` | `0x04F8` | `wow_world_messages/src/world/wrath/cmsg_char_race_change.rs` | 0; review build provenance |
| `SMSG_TALENTS_INVOLUNTARILY_RESET` | `0x04FA` | `wow_world_messages/src/world/wrath/smsg_talents_involuntarily_reset.rs` | 0; review build provenance |
| `CMSG_READY_FOR_ACCOUNT_DATA_TIMES` | `0x04FF` | `wow_world_messages/src/world/wrath/cmsg_ready_for_account_data_times.rs` | 0; review build provenance |
| `CMSG_QUERY_QUESTS_COMPLETED` | `0x0500` | `wow_world_messages/src/world/wrath/cmsg_query_quests_completed.rs` | 0; review build provenance |
| `SMSG_QUERY_QUESTS_COMPLETED_RESPONSE` | `0x0501` | `wow_world_messages/src/world/wrath/smsg_query_quests_completed_response.rs` | 0; review build provenance |
| `CMSG_GM_REPORT_LAG` | `0x0502` | `wow_world_messages/src/world/wrath/cmsg_gm_report_lag.rs` | 0; review build provenance |
| `SMSG_CORPSE_NOT_IN_INSTANCE` | `0x0506` | `wow_world_messages/src/world/wrath/smsg_corpse_not_in_instance.rs` | 0; review build provenance |
| `SMSG_CAMERA_SHAKE` | `0x050A` | `wow_world_messages/src/world/wrath/smsg_camera_shake.rs` | 0; review build provenance |
| `SMSG_SOCKET_GEMS_RESULT` | `0x050B` | `wow_world_messages/src/world/wrath/smsg_socket_gems_result.rs` | 0; review build provenance |
| `SMSG_REDIRECT_CLIENT` | `0x050D` | `wow_world_messages/src/world/wrath/smsg_redirect_client.rs` | 0; review build provenance |
| `SMSG_MOVE_SET_COLLISION_HGT` | `0x0516` | `wow_world_messages/src/world/wrath/smsg_move_set_collision_hgt.rs` | 0; review build provenance |
| `CMSG_MOVE_SET_COLLISION_HGT_ACK` | `0x0517` | `wow_world_messages/src/world/wrath/cmsg_move_set_collision_hgt_ack.rs` | 0; review build provenance |
| `SMSG_MULTIPLE_MOVES` | `0x051E` | `wow_world_messages/src/world/wrath/smsg_multiple_moves.rs` | 0; review build provenance |

## AzerothCore non-null receiver method locators

These definitions are found from the registered receiver name, even when the
method body does not contain the literal opcode token indexed by COVERAGE.md.
For typed packet arguments, inspect the packet class's `Read()` implementation
in `Server/Packets/` too. Following dispatch into a shared generic handler is
not proof that every opcode accepted there has an identical layout.
`Handle_NULL`, `Handle_ServerSide` and generic unhandled/early handlers are not
payload evidence; missing direct locators must be researched explicitly.
Server serialization/body occurrences remain in COVERAGE.md.

| Opcode | Catalog name | Registered receiver | Definition locator |
| --- | --- | --- | --- |
| `0x0008` | `CMSG_WORLD_TELEPORT` | `HandleWorldTeleportOpcode` | `src/server/game/Handlers/MiscHandler.cpp:1051` |
| `0x0036` | `CMSG_CHAR_CREATE` | `HandleCharCreateOpcode` | `src/server/game/Handlers/CharacterHandler.cpp:275` |
| `0x0037` | `CMSG_CHAR_ENUM` | `HandleCharEnumOpcode` | `src/server/game/Handlers/CharacterHandler.cpp:258` |
| `0x0038` | `CMSG_CHAR_DELETE` | `HandleCharDeleteOpcode` | `src/server/game/Handlers/CharacterHandler.cpp:625` |
| `0x003D` | `CMSG_PLAYER_LOGIN` | `HandlePlayerLoginOpcode` | `src/server/game/Handlers/CharacterHandler.cpp:686` |
| `0x004A` | `CMSG_PLAYER_LOGOUT` | `HandlePlayerLogoutOpcode` | `src/server/game/Handlers/MiscHandler.cpp:476` |
| `0x004B` | `CMSG_LOGOUT_REQUEST` | `HandleLogoutRequestOpcode` | `src/server/game/Handlers/MiscHandler.cpp:416` |
| `0x004E` | `CMSG_LOGOUT_CANCEL` | `HandleLogoutCancelOpcode` | `src/server/game/Handlers/MiscHandler.cpp:480` |
| `0x0050` | `CMSG_NAME_QUERY` | `HandleNameQueryOpcode` | `src/server/game/Handlers/QueryHandler.cpp:64` |
| `0x0052` | `CMSG_PET_NAME_QUERY` | `HandlePetNameQuery` | `src/server/game/Handlers/PetHandler.cpp:595` |
| `0x0054` | `CMSG_GUILD_QUERY` | `HandleGuildQueryOpcode` | `src/server/game/Handlers/GuildHandler.cpp:27` |
| `0x0056` | `CMSG_ITEM_QUERY_SINGLE` | `HandleItemQuerySingleOpcode` | `src/server/game/Handlers/ItemHandler.cpp:389` |
| `0x005A` | `CMSG_PAGE_TEXT_QUERY` | `HandlePageTextQueryOpcode` | `src/server/game/Handlers/QueryHandler.cpp:361` |
| `0x005C` | `CMSG_QUEST_QUERY` | `HandleQuestQueryOpcode` | `src/server/game/Handlers/QuestHandler.cpp:237` |
| `0x005E` | `CMSG_GAMEOBJECT_QUERY` | `HandleGameObjectQueryOpcode` | `src/server/game/Handlers/QueryHandler.cpp:166` |
| `0x0060` | `CMSG_CREATURE_QUERY` | `HandleCreatureQueryOpcode` | `src/server/game/Handlers/QueryHandler.cpp:88` |
| `0x0062` | `CMSG_WHO` | `HandleWhoOpcode` | `src/server/game/Handlers/MiscHandler.cpp:220` |
| `0x0064` | `CMSG_WHOIS` | `HandleWhoisOpcode` | `src/server/game/Handlers/MiscHandler.cpp:1081` |
| `0x0066` | `CMSG_CONTACT_LIST` | `HandleContactListOpcode` | `src/server/game/Handlers/Socialhandler.cpp:30` |
| `0x0069` | `CMSG_ADD_FRIEND` | `HandleAddFriendOpcode` | `src/server/game/Handlers/Socialhandler.cpp:38` |
| `0x006A` | `CMSG_DEL_FRIEND` | `HandleDelFriendOpcode` | `src/server/game/Handlers/Socialhandler.cpp:92` |
| `0x006B` | `CMSG_SET_CONTACT_NOTES` | `HandleSetContactNotesOpcode` | `src/server/game/Handlers/Socialhandler.cpp:148` |
| `0x006C` | `CMSG_ADD_IGNORE` | `HandleAddIgnoreOpcode` | `src/server/game/Handlers/Socialhandler.cpp:104` |
| `0x006D` | `CMSG_DEL_IGNORE` | `HandleDelIgnoreOpcode` | `src/server/game/Handlers/Socialhandler.cpp:139` |
| `0x006E` | `CMSG_GROUP_INVITE` | `HandleGroupInviteOpcode` | `src/server/game/Handlers/GroupHandler.cpp:64` |
| `0x0072` | `CMSG_GROUP_ACCEPT` | `HandleGroupAcceptOpcode` | `src/server/game/Handlers/GroupHandler.cpp:240` |
| `0x0073` | `CMSG_GROUP_DECLINE` | `HandleGroupDeclineOpcode` | `src/server/game/Handlers/GroupHandler.cpp:332` |
| `0x0075` | `CMSG_GROUP_UNINVITE` | `HandleGroupUninviteOpcode` | `src/server/game/Handlers/GroupHandler.cpp:426` |
| `0x0076` | `CMSG_GROUP_UNINVITE_GUID` | `HandleGroupUninviteGuidOpcode` | `src/server/game/Handlers/GroupHandler.cpp:353` |
| `0x0078` | `CMSG_GROUP_SET_LEADER` | `HandleGroupSetLeaderOpcode` | `src/server/game/Handlers/GroupHandler.cpp:471` |
| `0x007A` | `CMSG_LOOT_METHOD` | `HandleLootMethodOpcode` | `src/server/game/Handlers/GroupHandler.cpp:516` |
| `0x007B` | `CMSG_GROUP_DISBAND` | `HandleGroupDisbandOpcode` | `src/server/game/Handlers/GroupHandler.cpp:490` |
| `0x0081` | `CMSG_GUILD_CREATE` | `HandleGuildCreateOpcode` | `src/server/game/Handlers/GuildHandler.cpp:37` |
| `0x0082` | `CMSG_GUILD_INVITE` | `HandleGuildInviteOpcode` | `src/server/game/Handlers/GuildHandler.cpp:42` |
| `0x0084` | `CMSG_GUILD_ACCEPT` | `HandleGuildAcceptOpcode` | `src/server/game/Handlers/GuildHandler.cpp:59` |
| `0x0085` | `CMSG_GUILD_DECLINE` | `HandleGuildDeclineOpcode` | `src/server/game/Handlers/GuildHandler.cpp:76` |
| `0x0087` | `CMSG_GUILD_INFO` | `HandleGuildInfoOpcode` | `src/server/game/Handlers/GuildHandler.cpp:89` |
| `0x0089` | `CMSG_GUILD_ROSTER` | `HandleGuildRosterOpcode` | `src/server/game/Handlers/GuildHandler.cpp:97` |
| `0x008B` | `CMSG_GUILD_PROMOTE` | `HandleGuildPromoteOpcode` | `src/server/game/Handlers/GuildHandler.cpp:107` |
| `0x008C` | `CMSG_GUILD_DEMOTE` | `HandleGuildDemoteOpcode` | `src/server/game/Handlers/GuildHandler.cpp:116` |
| `0x008D` | `CMSG_GUILD_LEAVE` | `HandleGuildLeaveOpcode` | `src/server/game/Handlers/GuildHandler.cpp:125` |
| `0x008E` | `CMSG_GUILD_REMOVE` | `HandleGuildRemoveOpcode` | `src/server/game/Handlers/GuildHandler.cpp:50` |
| `0x008F` | `CMSG_GUILD_DISBAND` | `HandleGuildDisbandOpcode` | `src/server/game/Handlers/GuildHandler.cpp:133` |
| `0x0090` | `CMSG_GUILD_LEADER` | `HandleGuildLeaderOpcode` | `src/server/game/Handlers/GuildHandler.cpp:141` |
| `0x0091` | `CMSG_GUILD_MOTD` | `HandleGuildMOTDOpcode` | `src/server/game/Handlers/GuildHandler.cpp:150` |
| `0x0095` | `CMSG_MESSAGECHAT` | `HandleMessagechatOpcode` | `src/server/game/Handlers/ChatHandler.cpp:61` |
| `0x0097` | `CMSG_JOIN_CHANNEL` | `HandleJoinChannel` | `src/server/game/Handlers/ChannelHandler.cpp:25` |
| `0x0098` | `CMSG_LEAVE_CHANNEL` | `HandleLeaveChannel` | `src/server/game/Handlers/ChannelHandler.cpp:76` |
| `0x009A` | `CMSG_CHANNEL_LIST` | `HandleChannelList` | `src/server/game/Handlers/ChannelHandler.cpp:92` |
| `0x009C` | `CMSG_CHANNEL_PASSWORD` | `HandleChannelPassword` | `src/server/game/Handlers/ChannelHandler.cpp:105` |
| `0x009D` | `CMSG_CHANNEL_SET_OWNER` | `HandleChannelSetOwner` | `src/server/game/Handlers/ChannelHandler.cpp:120` |
| `0x009E` | `CMSG_CHANNEL_OWNER` | `HandleChannelOwner` | `src/server/game/Handlers/ChannelHandler.cpp:135` |
| `0x009F` | `CMSG_CHANNEL_MODERATOR` | `HandleChannelModerator` | `src/server/game/Handlers/ChannelHandler.cpp:147` |
| `0x00A0` | `CMSG_CHANNEL_UNMODERATOR` | `HandleChannelUnmoderator` | `src/server/game/Handlers/ChannelHandler.cpp:162` |
| `0x00A1` | `CMSG_CHANNEL_MUTE` | `HandleChannelMute` | `src/server/game/Handlers/ChannelHandler.cpp:177` |
| `0x00A2` | `CMSG_CHANNEL_UNMUTE` | `HandleChannelUnmute` | `src/server/game/Handlers/ChannelHandler.cpp:192` |
| `0x00A3` | `CMSG_CHANNEL_INVITE` | `HandleChannelInvite` | `src/server/game/Handlers/ChannelHandler.cpp:207` |
| `0x00A4` | `CMSG_CHANNEL_KICK` | `HandleChannelKick` | `src/server/game/Handlers/ChannelHandler.cpp:222` |
| `0x00A5` | `CMSG_CHANNEL_BAN` | `HandleChannelBan` | `src/server/game/Handlers/ChannelHandler.cpp:237` |
| `0x00A6` | `CMSG_CHANNEL_UNBAN` | `HandleChannelUnban` | `src/server/game/Handlers/ChannelHandler.cpp:252` |
| `0x00A7` | `CMSG_CHANNEL_ANNOUNCEMENTS` | `HandleChannelAnnouncements` | `src/server/game/Handlers/ChannelHandler.cpp:267` |
| `0x00A8` | `CMSG_CHANNEL_MODERATE` | `HandleChannelModerateOpcode` | `src/server/game/Handlers/ChannelHandler.cpp:279` |
| `0x00AB` | `CMSG_USE_ITEM` | `HandleUseItemOpcode` | `src/server/game/Handlers/SpellHandler.cpp:58` |
| `0x00AC` | `CMSG_OPEN_ITEM` | `HandleOpenItemOpcode` | `src/server/game/Handlers/SpellHandler.cpp:204` |
| `0x00AD` | `CMSG_READ_ITEM` | `HandleReadItem` | `src/server/game/Handlers/ItemHandler.cpp:548` |
| `0x00B1` | `CMSG_GAMEOBJ_USE` | `HandleGameObjectUseOpcode` | `src/server/game/Handlers/SpellHandler.cpp:327` |
| `0x00B4` | `CMSG_AREATRIGGER` | `HandleAreaTriggerOpcode` | `src/server/game/Handlers/MiscHandler.cpp:691` |
| `0x00B5` | `MSG_MOVE_START_FORWARD` | `HandleMovementOpcodes` | `src/server/game/Handlers/MovementHandler.cpp:362`; `src/server/game/Entities/Player/Player.cpp:1536` |
| `0x00B6` | `MSG_MOVE_START_BACKWARD` | `HandleMovementOpcodes` | `src/server/game/Handlers/MovementHandler.cpp:362`; `src/server/game/Entities/Player/Player.cpp:1536` |
| `0x00B7` | `MSG_MOVE_STOP` | `HandleMovementOpcodes` | `src/server/game/Handlers/MovementHandler.cpp:362`; `src/server/game/Entities/Player/Player.cpp:1536` |
| `0x00B8` | `MSG_MOVE_START_STRAFE_LEFT` | `HandleMovementOpcodes` | `src/server/game/Handlers/MovementHandler.cpp:362`; `src/server/game/Entities/Player/Player.cpp:1536` |
| `0x00B9` | `MSG_MOVE_START_STRAFE_RIGHT` | `HandleMovementOpcodes` | `src/server/game/Handlers/MovementHandler.cpp:362`; `src/server/game/Entities/Player/Player.cpp:1536` |
| `0x00BA` | `MSG_MOVE_STOP_STRAFE` | `HandleMovementOpcodes` | `src/server/game/Handlers/MovementHandler.cpp:362`; `src/server/game/Entities/Player/Player.cpp:1536` |
| `0x00BB` | `MSG_MOVE_JUMP` | `HandleMovementOpcodes` | `src/server/game/Handlers/MovementHandler.cpp:362`; `src/server/game/Entities/Player/Player.cpp:1536` |
| `0x00BC` | `MSG_MOVE_START_TURN_LEFT` | `HandleMovementOpcodes` | `src/server/game/Handlers/MovementHandler.cpp:362`; `src/server/game/Entities/Player/Player.cpp:1536` |
| `0x00BD` | `MSG_MOVE_START_TURN_RIGHT` | `HandleMovementOpcodes` | `src/server/game/Handlers/MovementHandler.cpp:362`; `src/server/game/Entities/Player/Player.cpp:1536` |
| `0x00BE` | `MSG_MOVE_STOP_TURN` | `HandleMovementOpcodes` | `src/server/game/Handlers/MovementHandler.cpp:362`; `src/server/game/Entities/Player/Player.cpp:1536` |
| `0x00BF` | `MSG_MOVE_START_PITCH_UP` | `HandleMovementOpcodes` | `src/server/game/Handlers/MovementHandler.cpp:362`; `src/server/game/Entities/Player/Player.cpp:1536` |
| `0x00C0` | `MSG_MOVE_START_PITCH_DOWN` | `HandleMovementOpcodes` | `src/server/game/Handlers/MovementHandler.cpp:362`; `src/server/game/Entities/Player/Player.cpp:1536` |
| `0x00C1` | `MSG_MOVE_STOP_PITCH` | `HandleMovementOpcodes` | `src/server/game/Handlers/MovementHandler.cpp:362`; `src/server/game/Entities/Player/Player.cpp:1536` |
| `0x00C2` | `MSG_MOVE_SET_RUN_MODE` | `HandleMovementOpcodes` | `src/server/game/Handlers/MovementHandler.cpp:362`; `src/server/game/Entities/Player/Player.cpp:1536` |
| `0x00C3` | `MSG_MOVE_SET_WALK_MODE` | `HandleMovementOpcodes` | `src/server/game/Handlers/MovementHandler.cpp:362`; `src/server/game/Entities/Player/Player.cpp:1536` |
| `0x00C7` | `MSG_MOVE_TELEPORT_ACK` | `HandleMoveTeleportAck` | `src/server/game/Handlers/MovementHandler.cpp:292` |
| `0x00C9` | `MSG_MOVE_FALL_LAND` | `HandleMovementOpcodes` | `src/server/game/Handlers/MovementHandler.cpp:362`; `src/server/game/Entities/Player/Player.cpp:1536` |
| `0x00CA` | `MSG_MOVE_START_SWIM` | `HandleMovementOpcodes` | `src/server/game/Handlers/MovementHandler.cpp:362`; `src/server/game/Entities/Player/Player.cpp:1536` |
| `0x00CB` | `MSG_MOVE_STOP_SWIM` | `HandleMovementOpcodes` | `src/server/game/Handlers/MovementHandler.cpp:362`; `src/server/game/Entities/Player/Player.cpp:1536` |
| `0x00DA` | `MSG_MOVE_SET_FACING` | `HandleMovementOpcodes` | `src/server/game/Handlers/MovementHandler.cpp:362`; `src/server/game/Entities/Player/Player.cpp:1536` |
| `0x00DB` | `MSG_MOVE_SET_PITCH` | `HandleMovementOpcodes` | `src/server/game/Handlers/MovementHandler.cpp:362`; `src/server/game/Entities/Player/Player.cpp:1536` |
| `0x00DC` | `MSG_MOVE_WORLDPORT_ACK` | `HandleMoveWorldportAckOpcode` | `src/server/game/Handlers/MovementHandler.cpp:45` |
| `0x00E3` | `CMSG_FORCE_RUN_SPEED_CHANGE_ACK` | `HandleForceSpeedChangeAck` | `src/server/game/Handlers/MovementHandler.cpp:678` |
| `0x00E5` | `CMSG_FORCE_RUN_BACK_SPEED_CHANGE_ACK` | `HandleForceSpeedChangeAck` | `src/server/game/Handlers/MovementHandler.cpp:678` |
| `0x00E7` | `CMSG_FORCE_SWIM_SPEED_CHANGE_ACK` | `HandleForceSpeedChangeAck` | `src/server/game/Handlers/MovementHandler.cpp:678` |
| `0x00E9` | `CMSG_FORCE_MOVE_ROOT_ACK` | `HandleMoveRootAck` | `src/server/game/Handlers/MovementHandler.cpp:997` |
| `0x00EB` | `CMSG_FORCE_MOVE_UNROOT_ACK` | `HandleMoveRootAck` | `src/server/game/Handlers/MovementHandler.cpp:997` |
| `0x00EE` | `MSG_MOVE_HEARTBEAT` | `HandleMovementOpcodes` | `src/server/game/Handlers/MovementHandler.cpp:362`; `src/server/game/Entities/Player/Player.cpp:1536` |
| `0x00F0` | `CMSG_MOVE_KNOCK_BACK_ACK` | `HandleMoveKnockBackAck` | `src/server/game/Handlers/MovementHandler.cpp:824` |
| `0x00F6` | `CMSG_MOVE_HOVER_ACK` | `HandleMoveFlagChangeOpcode` | `src/server/game/Handlers/MiscHandler.cpp:1496` |
| `0x00FB` | `CMSG_NEXT_CINEMATIC_CAMERA` | `HandleNextCinematicCamera` | `src/server/game/Handlers/MiscHandler.cpp:946` |
| `0x00FC` | `CMSG_COMPLETE_CINEMATIC` | `HandleCompleteCinematic` | `src/server/game/Handlers/MiscHandler.cpp:940` |
| `0x00FE` | `CMSG_TUTORIAL_FLAG` | `HandleTutorialFlag` | `src/server/game/Handlers/CharacterHandler.cpp:1310` |
| `0x00FF` | `CMSG_TUTORIAL_CLEAR` | `HandleTutorialClear` | `src/server/game/Handlers/CharacterHandler.cpp:1326` |
| `0x0100` | `CMSG_TUTORIAL_RESET` | `HandleTutorialReset` | `src/server/game/Handlers/CharacterHandler.cpp:1332` |
| `0x0101` | `CMSG_STANDSTATECHANGE` | `HandleStandStateChangeOpcode` | `src/server/game/Handlers/MiscHandler.cpp:560` |
| `0x0102` | `CMSG_EMOTE` | `HandleEmoteOpcode` | `src/server/game/Handlers/ChatHandler.cpp:664` |
| `0x0104` | `CMSG_TEXT_EMOTE` | `HandleTextEmoteOpcode` | `src/server/game/Handlers/ChatHandler.cpp:714` |
| `0x0108` | `CMSG_AUTOSTORE_LOOT_ITEM` | `HandleAutostoreLootItemOpcode` | `src/server/game/Handlers/LootHandler.cpp:33` |
| `0x010A` | `CMSG_AUTOEQUIP_ITEM` | `HandleAutoEquipItemOpcode` | `src/server/game/Handlers/ItemHandler.cpp:153` |
| `0x010B` | `CMSG_AUTOSTORE_BAG_ITEM` | `HandleAutoStoreBagItemOpcode` | `src/server/game/Handlers/ItemHandler.cpp:967` |
| `0x010C` | `CMSG_SWAP_ITEM` | `HandleSwapItem` | `src/server/game/Handlers/ItemHandler.cpp:115` |
| `0x010D` | `CMSG_SWAP_INV_ITEM` | `HandleSwapInvItemOpcode` | `src/server/game/Handlers/ItemHandler.cpp:62` |
| `0x010E` | `CMSG_SPLIT_ITEM` | `HandleSplitItemOpcode` | `src/server/game/Handlers/ItemHandler.cpp:34` |
| `0x010F` | `CMSG_AUTOEQUIP_ITEM_SLOT` | `HandleAutoEquipItemSlotOpcode` | `src/server/game/Handlers/ItemHandler.cpp:100` |
| `0x0111` | `CMSG_DESTROYITEM` | `HandleDestroyItemOpcode` | `src/server/game/Handlers/ItemHandler.cpp:280` |
| `0x0114` | `CMSG_INSPECT` | `HandleInspectOpcode` | `src/server/game/Handlers/MiscHandler.cpp:977` |
| `0x0116` | `CMSG_INITIATE_TRADE` | `HandleInitiateTradeOpcode` | `src/server/game/Handlers/TradeHandler.cpp:721` |
| `0x0117` | `CMSG_BEGIN_TRADE` | `HandleBeginTradeOpcode` | `src/server/game/Handlers/TradeHandler.cpp:692` |
| `0x0118` | `CMSG_BUSY_TRADE` | `HandleBusyTradeOpcode` | `src/server/game/Handlers/TradeHandler.cpp:69` |
| `0x0119` | `CMSG_IGNORE_TRADE` | `HandleIgnoreTradeOpcode` | `src/server/game/Handlers/TradeHandler.cpp:64` |
| `0x011A` | `CMSG_ACCEPT_TRADE` | `HandleAcceptTradeOpcode` | `src/server/game/Handlers/TradeHandler.cpp:237` |
| `0x011B` | `CMSG_UNACCEPT_TRADE` | `HandleUnacceptTradeOpcode` | `src/server/game/Handlers/TradeHandler.cpp:683` |
| `0x011C` | `CMSG_CANCEL_TRADE` | `HandleCancelTradeOpcode` | `src/server/game/Handlers/TradeHandler.cpp:714` |
| `0x011D` | `CMSG_SET_TRADE_ITEM` | `HandleSetTradeItemOpcode` | `src/server/game/Handlers/TradeHandler.cpp:870` |
| `0x011E` | `CMSG_CLEAR_TRADE_ITEM` | `HandleClearTradeItemOpcode` | `src/server/game/Handlers/TradeHandler.cpp:935` |
| `0x011F` | `CMSG_SET_TRADE_GOLD` | `HandleSetTradeGoldOpcode` | `src/server/game/Handlers/TradeHandler.cpp:858` |
| `0x0125` | `CMSG_SET_FACTION_ATWAR` | `HandleSetFactionAtWar` | `src/server/game/Handlers/CharacterHandler.cpp:1292` |
| `0x0126` | `CMSG_SET_FACTION_CHEAT` | `HandleSetFactionCheat` | `src/server/game/Handlers/CharacterHandler.cpp:1304` |
| `0x0128` | `CMSG_SET_ACTION_BUTTON` | `HandleSetActionButtonOpcode` | `src/server/game/Handlers/MiscHandler.cpp:899` |
| `0x012E` | `CMSG_CAST_SPELL` | `HandleCastSpellOpcode` | `src/server/game/Handlers/SpellHandler.cpp:376` |
| `0x012F` | `CMSG_CANCEL_CAST` | `HandleCancelCastOpcode` | `src/server/game/Handlers/SpellHandler.cpp:552` |
| `0x0136` | `CMSG_CANCEL_AURA` | `HandleCancelAuraOpcode` | `src/server/game/Handlers/SpellHandler.cpp:566` |
| `0x013B` | `CMSG_CANCEL_CHANNELLING` | `HandleCancelChanneling` | `src/server/game/Handlers/SpellHandler.cpp:651` |
| `0x013D` | `CMSG_SET_SELECTION` | `HandleSetSelectionOpcode` | `src/server/game/Handlers/MiscHandler.cpp:534` |
| `0x013E` | `CMSG_DELETEEQUIPMENT_SET` | `HandleEquipmentSetDelete` | `src/server/game/Handlers/CharacterHandler.cpp:1854` |
| `0x013F` | `CMSG_INSTANCE_LOCK_RESPONSE` | `HandleInstanceLockResponse` | `src/server/game/Handlers/MiscHandler.cpp:1707` |
| `0x0141` | `CMSG_ATTACKSWING` | `HandleAttackSwingOpcode` | `src/server/game/Handlers/CombatHandler.cpp:28` |
| `0x0142` | `CMSG_ATTACKSTOP` | `HandleAttackStopOpcode` | `src/server/game/Handlers/CombatHandler.cpp:68` |
| `0x015A` | `CMSG_REPOP_REQUEST` | `HandleRepopRequestOpcode` | `src/server/game/Handlers/MiscHandler.cpp:59` |
| `0x015C` | `CMSG_RESURRECT_RESPONSE` | `HandleResurrectResponseOpcode` | `src/server/game/Handlers/MiscHandler.cpp:668` |
| `0x015D` | `CMSG_LOOT` | `HandleLootOpcode` | `src/server/game/Handlers/LootHandler.cpp:287` |
| `0x015E` | `CMSG_LOOT_MONEY` | `HandleLootMoneyOpcode` | `src/server/game/Handlers/LootHandler.cpp:122` |
| `0x015F` | `CMSG_LOOT_RELEASE` | `HandleLootReleaseOpcode` | `src/server/game/Handlers/LootHandler.cpp:313` |
| `0x016C` | `CMSG_DUEL_ACCEPTED` | `HandleDuelAcceptedOpcode` | `src/server/game/Handlers/DuelHandler.cpp:25` |
| `0x016D` | `CMSG_DUEL_CANCELLED` | `HandleDuelCancelledOpcode` | `src/server/game/Handlers/DuelHandler.cpp:52` |
| `0x0171` | `CMSG_MOUNTSPECIAL_ANIM` | `HandleMountSpecialAnimOpcode` | `src/server/game/Handlers/MovementHandler.cpp:816` |
| `0x0174` | `CMSG_PET_SET_ACTION` | `HandlePetSetAction` | `src/server/game/Handlers/PetHandler.cpp:675` |
| `0x0175` | `CMSG_PET_ACTION` | `HandlePetAction` | `src/server/game/Handlers/PetHandler.cpp:57`; `src/server/game/Handlers/PetHandler.cpp:155` |
| `0x0176` | `CMSG_PET_ABANDON` | `HandlePetAbandon` | `src/server/game/Handlers/PetHandler.cpp:910` |
| `0x0177` | `CMSG_PET_RENAME` | `HandlePetRename` | `src/server/game/Handlers/PetHandler.cpp:819` |
| `0x017B` | `CMSG_GOSSIP_HELLO` | `HandleGossipHelloOpcode` | `src/server/game/Handlers/NPCHandler.cpp:139` |
| `0x017C` | `CMSG_GOSSIP_SELECT_OPTION` | `HandleGossipSelectOptionOpcode` | `src/server/game/Handlers/NPCHandler.cpp:197`; `src/server/game/Handlers/MiscHandler.cpp:89` |
| `0x017F` | `CMSG_NPC_TEXT_QUERY` | `HandleNpcTextQueryOpcode` | `src/server/game/Handlers/QueryHandler.cpp:274` |
| `0x0182` | `CMSG_QUESTGIVER_STATUS_QUERY` | `HandleQuestgiverStatusQueryOpcode` | `src/server/game/Handlers/QuestHandler.cpp:36` |
| `0x0184` | `CMSG_QUESTGIVER_HELLO` | `HandleQuestgiverHelloOpcode` | `src/server/game/Handlers/QuestHandler.cpp:79` |
| `0x0186` | `CMSG_QUESTGIVER_QUERY_QUEST` | `HandleQuestgiverQueryQuestOpcode` | `src/server/game/Handlers/QuestHandler.cpp:203` |
| `0x0187` | `CMSG_QUESTGIVER_QUEST_AUTOLAUNCH` | `HandleQuestgiverQuestAutoLaunch` | `src/server/game/Handlers/QuestHandler.cpp:525` |
| `0x0189` | `CMSG_QUESTGIVER_ACCEPT_QUEST` | `HandleQuestgiverAcceptQuestOpcode` | `src/server/game/Handlers/QuestHandler.cpp:113` |
| `0x018A` | `CMSG_QUESTGIVER_COMPLETE_QUEST` | `HandleQuestgiverCompleteQuest` | `src/server/game/Handlers/QuestHandler.cpp:478` |
| `0x018C` | `CMSG_QUESTGIVER_REQUEST_REWARD` | `HandleQuestgiverRequestRewardOpcode` | `src/server/game/Handlers/QuestHandler.cpp:355` |
| `0x018E` | `CMSG_QUESTGIVER_CHOOSE_REWARD` | `HandleQuestgiverChooseRewardOpcode` | `src/server/game/Handlers/QuestHandler.cpp:250` |
| `0x0190` | `CMSG_QUESTGIVER_CANCEL` | `HandleQuestgiverCancel` | `src/server/game/Handlers/QuestHandler.cpp:381` |
| `0x0193` | `CMSG_QUESTLOG_SWAP_QUEST` | `HandleQuestLogSwapQuest` | `src/server/game/Handlers/QuestHandler.cpp:386` |
| `0x0194` | `CMSG_QUESTLOG_REMOVE_QUEST` | `HandleQuestLogRemoveQuest` | `src/server/game/Handlers/QuestHandler.cpp:396` |
| `0x019B` | `CMSG_QUEST_CONFIRM_ACCEPT` | `HandleQuestConfirmAccept` | `src/server/game/Handlers/QuestHandler.cpp:446` |
| `0x019D` | `CMSG_PUSHQUESTTOPARTY` | `HandlePushQuestToParty` | `src/server/game/Handlers/QuestHandler.cpp:529` |
| `0x019E` | `CMSG_LIST_INVENTORY` | `HandleListInventoryOpcode` | `src/server/game/Handlers/ItemHandler.cpp:844` |
| `0x01A0` | `CMSG_SELL_ITEM` | `HandleSellItemOpcode` | `src/server/game/Handlers/ItemHandler.cpp:578` |
| `0x01A2` | `CMSG_BUY_ITEM` | `HandleBuyItemOpcode` | `src/server/game/Handlers/ItemHandler.cpp:833` |
| `0x01A3` | `CMSG_BUY_ITEM_IN_SLOT` | `HandleBuyItemInSlotOpcode` | `src/server/game/Handlers/ItemHandler.cpp:798` |
| `0x01AA` | `CMSG_TAXINODE_STATUS_QUERY` | `HandleTaxiNodeStatusQueryOpcode` | `src/server/game/Handlers/TaxiHandler.cpp:27` |
| `0x01AC` | `CMSG_TAXIQUERYAVAILABLENODES` | `HandleTaxiQueryAvailableNodes` | `src/server/game/Handlers/TaxiHandler.cpp:60` |
| `0x01AD` | `CMSG_ACTIVATETAXI` | `HandleActivateTaxiOpcode` | `src/server/game/Handlers/TaxiHandler.cpp:272` |
| `0x01B0` | `CMSG_TRAINER_LIST` | `HandleTrainerListOpcode` | `src/server/game/Handlers/NPCHandler.cpp:81` |
| `0x01B2` | `CMSG_TRAINER_BUY_SPELL` | `HandleTrainerBuySpellOpcode` | `src/server/game/Handlers/NPCHandler.cpp:117` |
| `0x01B5` | `CMSG_BINDER_ACTIVATE` | `HandleBinderActivateOpcode` | `src/server/game/Handlers/NPCHandler.cpp:293` |
| `0x01B7` | `CMSG_BANKER_ACTIVATE` | `HandleBankerActivateOpcode` | `src/server/game/Handlers/BankHandler.cpp:44` |
| `0x01B9` | `CMSG_BUY_BANK_SLOT` | `HandleBuyBankSlotOpcode` | `src/server/game/Handlers/BankHandler.cpp:143` |
| `0x01BB` | `CMSG_PETITION_SHOWLIST` | `HandlePetitionShowListOpcode` | `src/server/game/Handlers/PetitionsHandler.cpp:836` |
| `0x01BD` | `CMSG_PETITION_BUY` | `HandlePetitionBuyOpcode` | `src/server/game/Handlers/PetitionsHandler.cpp:32` |
| `0x01BE` | `CMSG_PETITION_SHOW_SIGNATURES` | `HandlePetitionShowSignOpcode` | `src/server/game/Handlers/PetitionsHandler.cpp:236` |
| `0x01C0` | `CMSG_PETITION_SIGN` | `HandlePetitionSignOpcode` | `src/server/game/Handlers/PetitionsHandler.cpp:400` |
| `0x01C2` | `MSG_PETITION_DECLINE` | `HandlePetitionDeclineOpcode` | `src/server/game/Handlers/PetitionsHandler.cpp:545` |
| `0x01C3` | `CMSG_OFFER_PETITION` | `HandleOfferPetitionOpcode` | `src/server/game/Handlers/PetitionsHandler.cpp:566` |
| `0x01C4` | `CMSG_TURN_IN_PETITION` | `HandleTurnInPetitionOpcode` | `src/server/game/Handlers/PetitionsHandler.cpp:657` |
| `0x01C6` | `CMSG_PETITION_QUERY` | `HandlePetitionQueryOpcode` | `src/server/game/Handlers/PetitionsHandler.cpp:275` |
| `0x01CA` | `CMSG_BUG` | `HandleBugOpcode` | `src/server/game/Handlers/MiscHandler.cpp:616` |
| `0x01CC` | `CMSG_PLAYED_TIME` | `HandlePlayedTime` | `src/server/game/Handlers/MiscHandler.cpp:968` |
| `0x01CE` | `CMSG_QUERY_TIME` | `HandleTimeQueryOpcode` | `src/server/game/Handlers/QueryHandler.cpp:72` |
| `0x01D2` | `CMSG_RECLAIM_CORPSE` | `HandleReclaimCorpseOpcode` | `src/server/game/Handlers/MiscHandler.cpp:633` |
| `0x01D3` | `CMSG_WRAP_ITEM` | `HandleWrapItemOpcode` | `src/server/game/Handlers/ItemHandler.cpp:1085` |
| `0x01D5` | `MSG_MINIMAP_PING` | `HandleMinimapPingOpcode` | `src/server/game/Handlers/GroupHandler.cpp:584` |
| `0x01E0` | `CMSG_SET_SHEATHED` | `HandleSetSheathedOpcode` | `src/server/game/Handlers/CombatHandler.cpp:73` |
| `0x01E3` | `CMSG_QUEST_POI_QUERY` | `HandleQuestPOIQuery` | `src/server/game/Handlers/QueryHandler.cpp:411` |
| `0x01F0` | `CMSG_PET_CAST_SPELL` | `HandlePetCastSpellOpcode` | `src/server/game/Handlers/PetHandler.cpp:990` |
| `0x01F1` | `MSG_SAVE_GUILD_EMBLEM` | `HandleSaveGuildEmblemOpcode` | `src/server/game/Handlers/GuildHandler.cpp:233` |
| `0x01F2` | `MSG_TABARDVENDOR_ACTIVATE` | `HandleTabardVendorActivateOpcode` | `src/server/game/Handlers/NPCHandler.cpp:48` |
| `0x01F4` | `CMSG_ZONEUPDATE` | `HandleZoneUpdateOpcode` | `src/server/game/Handlers/MiscHandler.cpp:521` |
| `0x01FB` | `MSG_RANDOM_ROLL` | `HandleRandomRollOpcode` | `src/server/game/Handlers/GroupHandler.cpp:597` |
| `0x0202` | `CMSG_UNLEARN_SKILL` | `HandleUnlearnSkillOpcode` | `src/server/game/Handlers/SkillHandler.cpp:91` |
| `0x0205` | `CMSG_GMTICKET_CREATE` | `HandleGMTicketCreateOpcode` | `src/server/game/Handlers/TicketHandler.cpp:30` |
| `0x0207` | `CMSG_GMTICKET_UPDATETEXT` | `HandleGMTicketUpdateOpcode` | `src/server/game/Handlers/TicketHandler.cpp:131` |
| `0x020A` | `CMSG_REQUEST_ACCOUNT_DATA` | `HandleRequestAccountData` | `src/server/game/Handlers/MiscHandler.cpp:863` |
| `0x020B` | `CMSG_UPDATE_ACCOUNT_DATA` | `HandleUpdateAccountData` | `src/server/game/Handlers/MiscHandler.cpp:810` |
| `0x0211` | `CMSG_GMTICKET_GETTICKET` | `HandleGMTicketGetTicketOpcode` | `src/server/game/Handlers/TicketHandler.cpp:173` |
| `0x0216` | `MSG_CORPSE_QUERY` | `HandleCorpseQueryOpcode` | `src/server/game/Handlers/QueryHandler.cpp:226` |
| `0x0217` | `CMSG_GMTICKET_DELETETICKET` | `HandleGMTicketDeleteOpcode` | `src/server/game/Handlers/TicketHandler.cpp:158` |
| `0x021A` | `CMSG_GMTICKET_SYSTEMSTATUS` | `HandleGMTicketSystemStatusOpcode` | `src/server/game/Handlers/TicketHandler.cpp:188` |
| `0x021C` | `CMSG_SPIRIT_HEALER_ACTIVATE` | `HandleSpiritHealerActivateOpcode` | `src/server/game/Handlers/NPCHandler.cpp:238` |
| `0x0225` | `CMSG_CHAT_IGNORED` | `HandleChatIgnoredOpcode` | `src/server/game/Handlers/ChatHandler.cpp:789` |
| `0x0231` | `CMSG_GUILD_RANK` | `HandleGuildRankOpcode` | `src/server/game/Handlers/GuildHandler.cpp:177` |
| `0x0232` | `CMSG_GUILD_ADD_RANK` | `HandleGuildAddRankOpcode` | `src/server/game/Handlers/GuildHandler.cpp:209` |
| `0x0233` | `CMSG_GUILD_DEL_RANK` | `HandleGuildDelRankOpcode` | `src/server/game/Handlers/GuildHandler.cpp:217` |
| `0x0234` | `CMSG_GUILD_SET_PUBLIC_NOTE` | `HandleGuildSetPublicNoteOpcode` | `src/server/game/Handlers/GuildHandler.cpp:158` |
| `0x0235` | `CMSG_GUILD_SET_OFFICER_NOTE` | `HandleGuildSetOfficerNoteOpcode` | `src/server/game/Handlers/GuildHandler.cpp:167` |
| `0x0238` | `CMSG_SEND_MAIL` | `HandleSendMail` | `src/server/game/Handlers/MailHandler.cpp:65` |
| `0x023A` | `CMSG_GET_MAIL_LIST` | `HandleGetMailList` | `src/server/game/Handlers/MailHandler.cpp:676` |
| `0x023C` | `CMSG_BATTLEFIELD_LIST` | `HandleBattlefieldListOpcode` | `src/server/game/Handlers/BattleGroundHandler.cpp:368` |
| `0x0243` | `CMSG_ITEM_TEXT_QUERY` | `HandleItemTextQuery` | `src/server/game/Handlers/ItemHandler.cpp:1461` |
| `0x0245` | `CMSG_MAIL_TAKE_MONEY` | `HandleMailTakeMoney` | `src/server/game/Handlers/MailHandler.cpp:631` |
| `0x0246` | `CMSG_MAIL_TAKE_ITEM` | `HandleMailTakeItem` | `src/server/game/Handlers/MailHandler.cpp:517` |
| `0x0247` | `CMSG_MAIL_MARK_AS_READ` | `HandleMailMarkAsRead` | `src/server/game/Handlers/MailHandler.cpp:383` |
| `0x0248` | `CMSG_MAIL_RETURN_TO_SENDER` | `HandleMailReturnToSender` | `src/server/game/Handlers/MailHandler.cpp:436` |
| `0x0249` | `CMSG_MAIL_DELETE` | `HandleMailDelete` | `src/server/game/Handlers/MailHandler.cpp:406` |
| `0x024A` | `CMSG_MAIL_CREATE_TEXT_ITEM` | `HandleMailCreateTextItem` | `src/server/game/Handlers/MailHandler.cpp:804` |
| `0x0251` | `CMSG_LEARN_TALENT` | `HandleLearnTalentOpcode` | `src/server/game/Handlers/SkillHandler.cpp:25` |
| `0x0253` | `CMSG_TOGGLE_PVP` | `HandleTogglePvP` | `src/server/game/Handlers/MiscHandler.cpp:500` |
| `0x0255` | `MSG_AUCTION_HELLO` | `HandleAuctionHelloOpcode` | `src/server/game/Handlers/AuctionHouseHandler.cpp:34` |
| `0x0256` | `CMSG_AUCTION_SELL_ITEM` | `HandleAuctionSellItem` | `src/server/game/Handlers/AuctionHouseHandler.cpp:117` |
| `0x0257` | `CMSG_AUCTION_REMOVE_ITEM` | `HandleAuctionRemoveItem` | `src/server/game/Handlers/AuctionHouseHandler.cpp:594` |
| `0x0258` | `CMSG_AUCTION_LIST_ITEMS` | `HandleAuctionListItems` | `src/server/game/Handlers/AuctionHouseHandler.cpp:749` |
| `0x0259` | `CMSG_AUCTION_LIST_OWNER_ITEMS` | `HandleAuctionListOwnerItems` | `src/server/game/Handlers/AuctionHouseHandler.cpp:723` |
| `0x025A` | `CMSG_AUCTION_PLACE_BID` | `HandleAuctionPlaceBid` | `src/server/game/Handlers/AuctionHouseHandler.cpp:425` |
| `0x0264` | `CMSG_AUCTION_LIST_BIDDER_ITEMS` | `HandleAuctionListBidderItems` | `src/server/game/Handlers/AuctionHouseHandler.cpp:671` |
| `0x0268` | `CMSG_SET_AMMO` | `HandleSetAmmoOpcode` | `src/server/game/Handlers/ItemHandler.cpp:1014` |
| `0x026A` | `CMSG_SET_ACTIVE_MOVER` | `HandleSetActiveMoverOpcode` | `src/server/game/Handlers/MovementHandler.cpp:780` |
| `0x026B` | `CMSG_PET_CANCEL_AURA` | `HandlePetCancelAuraOpcode` | `src/server/game/Handlers/SpellHandler.cpp:602` |
| `0x026D` | `CMSG_CANCEL_AUTO_REPEAT_SPELL` | `HandleCancelAutoRepeatSpellOpcode` | `src/server/game/Handlers/SpellHandler.cpp:644` |
| `0x026F` | `MSG_LIST_STABLED_PETS` | `HandleListStabledPetsOpcode` | `src/server/game/Handlers/NPCHandler.cpp:334` |
| `0x0270` | `CMSG_STABLE_PET` | `HandleStablePet` | `src/server/game/Handlers/NPCHandler.cpp:425` |
| `0x0271` | `CMSG_UNSTABLE_PET` | `HandleUnstablePet` | `src/server/game/Handlers/NPCHandler.cpp:493` |
| `0x0272` | `CMSG_BUY_STABLE_SLOT` | `HandleBuyStableSlot` | `src/server/game/Handlers/NPCHandler.cpp:607` |
| `0x0274` | `CMSG_STABLE_REVIVE_PET` | `HandleStableRevivePet` | `src/server/game/Handlers/NPCHandler.cpp:641` |
| `0x0275` | `CMSG_STABLE_SWAP_PET` | `HandleStableSwapPet` | `src/server/game/Handlers/NPCHandler.cpp:646` |
| `0x0276` | `MSG_QUEST_PUSH_RESULT` | `HandleQuestPushResult` | `src/server/game/Handlers/QuestHandler.cpp:605` |
| `0x0279` | `CMSG_REQUEST_PET_INFO` | `HandleRequestPetInfo` | `src/server/game/Handlers/MiscHandler.cpp:1560` |
| `0x027A` | `CMSG_FAR_SIGHT` | `HandleFarSightOpcode` | `src/server/game/Handlers/MiscHandler.cpp:1187` |
| `0x027E` | `CMSG_GROUP_CHANGE_SUB_GROUP` | `HandleGroupChangeSubGroupOpcode` | `src/server/game/Handlers/GroupHandler.cpp:672` |
| `0x027F` | `CMSG_REQUEST_PARTY_MEMBER_STATS` | `HandleRequestPartyMemberStatsOpcode` | `src/server/game/Handlers/GroupHandler.cpp:1003` |
| `0x0280` | `CMSG_GROUP_SWAP_SUB_GROUP` | `HandleGroupSwapSubGroupOpcode` | `src/server/game/Handlers/GroupHandler.cpp:1154` |
| `0x0282` | `CMSG_AUTOSTORE_BANK_ITEM` | `HandleAutoStoreBankItemOpcode` | `src/server/game/Handlers/BankHandler.cpp:98` |
| `0x0283` | `CMSG_AUTOBANK_ITEM` | `HandleAutoBankItemOpcode` | `src/server/game/Handlers/BankHandler.cpp:64` |
| `0x0284` | `MSG_QUERY_NEXT_MAIL_TIME` | `HandleQueryNextMailTime` | `src/server/game/Handlers/MailHandler.cpp:871` |
| `0x028E` | `CMSG_GROUP_RAID_CONVERT` | `HandleGroupRaidConvertOpcode` | `src/server/game/Handlers/GroupHandler.cpp:647` |
| `0x028F` | `CMSG_GROUP_ASSISTANT_LEADER` | `HandleGroupAssistantLeaderOpcode` | `src/server/game/Handlers/GroupHandler.cpp:709` |
| `0x0290` | `CMSG_BUYBACK_ITEM` | `HandleBuybackItem` | `src/server/game/Handlers/ItemHandler.cpp:748` |
| `0x0292` | `CMSG_SET_SAVED_INSTANCE_EXTEND` | `HandleSetSavedInstanceExtend` | `src/server/game/Handlers/CalendarHandler.cpp:786` |
| `0x0296` | `CMSG_LFG_GET_STATUS` | `HandleLfgGetStatus` | `src/server/game/Handlers/LFGHandler.cpp:281` |
| `0x029B` | `CMSG_CANCEL_GROWTH_AURA` | `HandleCancelGrowthAuraOpcode` | `src/server/game/Handlers/SpellHandler.cpp:640` |
| `0x02A0` | `CMSG_LOOT_ROLL` | `HandleLootRoll` | `src/server/game/Handlers/GroupHandler.cpp:549` |
| `0x02A3` | `CMSG_LOOT_MASTER_GIVE` | `HandleLootMasterGiveOpcode` | `src/server/game/Handlers/LootHandler.cpp:478`; `src/server/game/Handlers/LootHandler.cpp:498` |
| `0x02A8` | `CMSG_REPAIR_ITEM` | `HandleRepairItemOpcode` | `src/server/game/Handlers/NPCHandler.cpp:759` |
| `0x02AA` | `MSG_TALENT_WIPE_CONFIRM` | `HandleTalentWipeConfirmOpcode` | `src/server/game/Handlers/SkillHandler.cpp:58` |
| `0x02AC` | `CMSG_SUMMON_RESPONSE` | `HandleSummonResponseOpcode` | `src/server/game/Handlers/MovementHandler.cpp:870` |
| `0x02B3` | `CMSG_SELF_RES` | `HandleSelfResOpcode` | `src/server/game/Handlers/SpellHandler.cpp:705` |
| `0x02B9` | `CMSG_SHOWING_HELM` | `HandleShowingHelmOpcode` | `src/server/game/Handlers/CharacterHandler.cpp:1354` |
| `0x02BA` | `CMSG_SHOWING_CLOAK` | `HandleShowingCloakOpcode` | `src/server/game/Handlers/CharacterHandler.cpp:1362` |
| `0x02BF` | `CMSG_SET_ACTIONBAR_TOGGLES` | `HandleSetActionBarToggles` | `src/server/game/Handlers/MiscHandler.cpp:952` |
| `0x02C1` | `MSG_PETITION_RENAME` | `HandlePetitionRenameOpcode` | `src/server/game/Handlers/PetitionsHandler.cpp:335` |
| `0x02C4` | `CMSG_ITEM_NAME_QUERY` | `HandleItemNameQueryOpcode` | `src/server/game/Handlers/ItemHandler.cpp:1061` |
| `0x02C7` | `CMSG_CHAR_RENAME` | `HandleCharRenameOpcode` | `src/server/game/Handlers/CharacterHandler.cpp:1370` |
| `0x02C9` | `CMSG_MOVE_SPLINE_DONE` | `HandleMoveSplineDoneOpcode` | `src/server/game/Handlers/TaxiHandler.cpp:204` |
| `0x02CA` | `CMSG_MOVE_FALL_RESET` | `HandleMovementOpcodes` | `src/server/game/Handlers/MovementHandler.cpp:362`; `src/server/game/Entities/Player/Player.cpp:1536` |
| `0x02CD` | `CMSG_REQUEST_RAID_INFO` | `HandleRequestRaidInfoOpcode` | `src/server/game/Handlers/GroupHandler.cpp:1137` |
| `0x02CE` | `CMSG_MOVE_TIME_SKIPPED` | `HandleMoveTimeSkippedOpcode` | `src/server/game/Handlers/MovementHandler.cpp:894` |
| `0x02CF` | `CMSG_MOVE_FEATHER_FALL_ACK` | `HandleMoveFlagChangeOpcode` | `src/server/game/Handlers/MiscHandler.cpp:1496` |
| `0x02D0` | `CMSG_MOVE_WATER_WALK_ACK` | `HandleMoveFlagChangeOpcode` | `src/server/game/Handlers/MiscHandler.cpp:1496` |
| `0x02D1` | `CMSG_MOVE_NOT_ACTIVE_MOVER` | `HandleMoveNotActiveMover` | `src/server/game/Handlers/MovementHandler.cpp:795` |
| `0x02D3` | `CMSG_BATTLEFIELD_STATUS` | `HandleBattlefieldStatusOpcode` | `src/server/game/Handlers/BattleGroundHandler.cpp:637` |
| `0x02D5` | `CMSG_BATTLEFIELD_PORT` | `HandleBattleFieldPortOpcode` | `src/server/game/Handlers/BattleGroundHandler.cpp:393` |
| `0x02D6` | `MSG_INSPECT_HONOR_STATS` | `HandleInspectHonorStatsOpcode` | `src/server/game/Handlers/MiscHandler.cpp:1019` |
| `0x02D7` | `CMSG_BATTLEMASTER_HELLO` | `HandleBattlemasterHelloOpcode` | `src/server/game/Handlers/BattleGroundHandler.cpp:37` |
| `0x02DB` | `CMSG_FORCE_WALK_SPEED_CHANGE_ACK` | `HandleForceSpeedChangeAck` | `src/server/game/Handlers/MovementHandler.cpp:678` |
| `0x02DD` | `CMSG_FORCE_SWIM_BACK_SPEED_CHANGE_ACK` | `HandleForceSpeedChangeAck` | `src/server/game/Handlers/MovementHandler.cpp:678` |
| `0x02DF` | `CMSG_FORCE_TURN_RATE_CHANGE_ACK` | `HandleForceSpeedChangeAck` | `src/server/game/Handlers/MovementHandler.cpp:678` |
| `0x02E0` | `MSG_PVP_LOG_DATA` | `HandlePVPLogDataOpcode` | `src/server/game/Handlers/BattleGroundHandler.cpp:349` |
| `0x02E1` | `CMSG_LEAVE_BATTLEFIELD` | `HandleBattlefieldLeaveOpcode` | `src/server/game/Handlers/BattleGroundHandler.cpp:619` |
| `0x02E2` | `CMSG_AREA_SPIRIT_HEALER_QUERY` | `HandleAreaSpiritHealerQueryOpcode` | `src/server/game/Handlers/MiscHandler.cpp:1640` |
| `0x02E3` | `CMSG_AREA_SPIRIT_HEALER_QUEUE` | `HandleAreaSpiritHealerQueueOpcode` | `src/server/game/Handlers/MiscHandler.cpp:1663` |
| `0x02E7` | `CMSG_WARDEN_DATA` | `HandleWardenDataOpcode` | `src/server/game/Warden/Warden.cpp:320` |
| `0x02E9` | `MSG_BATTLEGROUND_PLAYER_POSITIONS` | `HandleBattlegroundPlayerPositionsOpcode` | `src/server/game/Handlers/BattleGroundHandler.cpp:298` |
| `0x02EA` | `CMSG_PET_STOP_ATTACK` | `HandlePetStopAttack` | `src/server/game/Handlers/PetHandler.cpp:127` |
| `0x02EE` | `CMSG_BATTLEMASTER_JOIN` | `HandleBattlemasterJoinOpcode` | `src/server/game/Handlers/BattleGroundHandler.cpp:72` |
| `0x02F3` | `CMSG_PET_SPELL_AUTOCAST` | `HandlePetSpellAutocastOpcode` | `src/server/game/Handlers/PetHandler.cpp:934` |
| `0x02FC` | `CMSG_GUILD_INFO_TEXT` | `HandleGuildChangeInfoTextOpcode` | `src/server/game/Handlers/GuildHandler.cpp:225` |
| `0x0312` | `CMSG_ACTIVATETAXIEXPRESS` | `HandleActivateTaxiExpressOpcode` | `src/server/game/Handlers/TaxiHandler.cpp:165` |
| `0x0317` | `CMSG_SET_FACTION_INACTIVE` | `HandleSetFactionInactiveOpcode` | `src/server/game/Handlers/CharacterHandler.cpp:1345` |
| `0x0318` | `CMSG_SET_WATCHED_FACTION` | `HandleSetWatchedFactionOpcode` | `src/server/game/Handlers/CharacterHandler.cpp:1338` |
| `0x031D` | `CMSG_RESET_INSTANCES` | `HandleResetInstancesOpcode` | `src/server/game/Handlers/MiscHandler.cpp:1255` |
| `0x0321` | `MSG_RAID_TARGET_UPDATE` | `HandleRaidTargetUpdateOpcode` | `src/server/game/Handlers/GroupHandler.cpp:610` |
| `0x0322` | `MSG_RAID_READY_CHECK` | `HandleRaidReadyCheckOpcode` | `src/server/game/Handlers/GroupHandler.cpp:760` |
| `0x0329` | `MSG_SET_DUNGEON_DIFFICULTY` | `HandleSetDungeonDifficultyOpcode` | `src/server/game/Handlers/MiscHandler.cpp:1268` |
| `0x032A` | `CMSG_GMSURVEY_SUBMIT` | `HandleGMSurveySubmit` | `src/server/game/Handlers/TicketHandler.cpp:197` |
| `0x0345` | `CMSG_MOVE_SET_CAN_FLY_ACK` | `HandleMoveFlagChangeOpcode` | `src/server/game/Handlers/MiscHandler.cpp:1496` |
| `0x0346` | `CMSG_MOVE_SET_FLY` | `HandleMovementOpcodes` | `src/server/game/Handlers/MovementHandler.cpp:362`; `src/server/game/Entities/Player/Player.cpp:1536` |
| `0x0347` | `CMSG_SOCKET_GEMS` | `HandleSocketOpcode` | `src/server/game/Handlers/ItemHandler.cpp:1213`; `src/server/game/Entities/Player/Player.cpp:11429` |
| `0x034B` | `CMSG_ARENA_TEAM_QUERY` | `HandleArenaTeamQueryOpcode` | `src/server/game/Handlers/ArenaTeamHandler.cpp:63` |
| `0x034D` | `CMSG_ARENA_TEAM_ROSTER` | `HandleArenaTeamRosterOpcode` | `src/server/game/Handlers/ArenaTeamHandler.cpp:75` |
| `0x034F` | `CMSG_ARENA_TEAM_INVITE` | `HandleArenaTeamInviteOpcode` | `src/server/game/Handlers/ArenaTeamHandler.cpp:84` |
| `0x0351` | `CMSG_ARENA_TEAM_ACCEPT` | `HandleArenaTeamAcceptOpcode` | `src/server/game/Handlers/ArenaTeamHandler.cpp:168` |
| `0x0352` | `CMSG_ARENA_TEAM_DECLINE` | `HandleArenaTeamDeclineOpcode` | `src/server/game/Handlers/ArenaTeamHandler.cpp:201` |
| `0x0353` | `CMSG_ARENA_TEAM_LEAVE` | `HandleArenaTeamLeaveOpcode` | `src/server/game/Handlers/ArenaTeamHandler.cpp:209` |
| `0x0354` | `CMSG_ARENA_TEAM_REMOVE` | `HandleArenaTeamRemoveOpcode` | `src/server/game/Handlers/ArenaTeamHandler.cpp:298` |
| `0x0355` | `CMSG_ARENA_TEAM_DISBAND` | `HandleArenaTeamDisbandOpcode` | `src/server/game/Handlers/ArenaTeamHandler.cpp:266` |
| `0x0356` | `CMSG_ARENA_TEAM_LEADER` | `HandleArenaTeamLeaderOpcode` | `src/server/game/Handlers/ArenaTeamHandler.cpp:363` |
| `0x0358` | `CMSG_BATTLEMASTER_JOIN_ARENA` | `HandleBattlemasterJoinArena` | `src/server/game/Handlers/BattleGroundHandler.cpp:698` |
| `0x0359` | `MSG_MOVE_START_ASCEND` | `HandleMovementOpcodes` | `src/server/game/Handlers/MovementHandler.cpp:362`; `src/server/game/Entities/Player/Player.cpp:1536` |
| `0x035A` | `MSG_MOVE_STOP_ASCEND` | `HandleMovementOpcodes` | `src/server/game/Handlers/MovementHandler.cpp:362`; `src/server/game/Entities/Player/Player.cpp:1536` |
| `0x035C` | `CMSG_LFG_JOIN` | `HandleLfgJoinOpcode` | `src/server/game/Handlers/LFGHandler.cpp:50` |
| `0x035D` | `CMSG_LFG_LEAVE` | `HandleLfgLeaveOpcode` | `src/server/game/Handlers/LFGHandler.cpp:78` |
| `0x035E` | `CMSG_SEARCH_LFG_JOIN` | `HandleLfrSearchJoinOpcode` | `src/server/game/Handlers/LFGHandler.cpp:265` |
| `0x035F` | `CMSG_SEARCH_LFG_LEAVE` | `HandleLfrSearchLeaveOpcode` | `src/server/game/Handlers/LFGHandler.cpp:274` |
| `0x0362` | `CMSG_LFG_PROPOSAL_RESULT` | `HandleLfgProposalResultOpcode` | `src/server/game/Handlers/LFGHandler.cpp:95` |
| `0x0366` | `CMSG_SET_LFG_COMMENT` | `HandleLfgSetCommentOpcode` | `src/server/game/Handlers/LFGHandler.cpp:122` |
| `0x036A` | `CMSG_LFG_SET_ROLES` | `HandleLfgSetRolesOpcode` | `src/server/game/Handlers/LFGHandler.cpp:106` |
| `0x036C` | `CMSG_LFG_SET_BOOT_VOTE` | `HandleLfgSetBootVoteOpcode` | `src/server/game/Handlers/LFGHandler.cpp:133` |
| `0x036E` | `CMSG_LFD_PLAYER_LOCK_INFO_REQUEST` | `HandleLfgPlayerLockInfoRequestOpcode` | `src/server/game/Handlers/LFGHandler.cpp:152` |
| `0x0370` | `CMSG_LFG_TELEPORT` | `HandleLfgTeleportOpcode` | `src/server/game/Handlers/LFGHandler.cpp:143` |
| `0x0371` | `CMSG_LFD_PARTY_LOCK_INFO_REQUEST` | `HandleLfgPartyLockInfoRequestOpcode` | `src/server/game/Handlers/LFGHandler.cpp:230` |
| `0x0374` | `CMSG_SET_TITLE` | `HandleSetTitleOpcode` | `src/server/game/Handlers/MiscHandler.cpp:1236` |
| `0x0375` | `CMSG_CANCEL_MOUNT_AURA` | `HandleCancelMountAuraOpcode` | `src/server/game/Handlers/MiscHandler.cpp:1475` |
| `0x0377` | `MSG_INSPECT_ARENA_TEAMS` | `HandleInspectArenaTeamsOpcode` | `src/server/game/Handlers/ArenaTeamHandler.cpp:29` |
| `0x0379` | `CMSG_CANCEL_TEMP_ENCHANTMENT` | `HandleCancelTempEnchantmentOpcode` | `src/server/game/Handlers/ItemHandler.cpp:1404` |
| `0x0382` | `CMSG_FORCE_FLIGHT_SPEED_CHANGE_ACK` | `HandleForceSpeedChangeAck` | `src/server/game/Handlers/MovementHandler.cpp:678` |
| `0x0384` | `CMSG_FORCE_FLIGHT_BACK_SPEED_CHANGE_ACK` | `HandleForceSpeedChangeAck` | `src/server/game/Handlers/MovementHandler.cpp:678` |
| `0x0389` | `CMSG_SET_TAXI_BENCHMARK_MODE` | `HandleSetTaxiBenchmarkOpcode` | `src/server/game/Handlers/MiscHandler.cpp:1580` |
| `0x038C` | `CMSG_REALM_SPLIT` | `HandleRealmSplitOpcode` | `src/server/game/Handlers/MiscHandler.cpp:1168` |
| `0x038D` | `CMSG_MOVE_CHNG_TRANSPORT` | `HandleMovementOpcodes` | `src/server/game/Handlers/MovementHandler.cpp:362`; `src/server/game/Entities/Player/Player.cpp:1536` |
| `0x038E` | `MSG_PARTY_ASSIGNMENT` | `HandlePartyAssignmentOpcode` | `src/server/game/Handlers/GroupHandler.cpp:728` |
| `0x0391` | `CMSG_TIME_SYNC_RESP` | `HandleTimeSyncResp` | `src/server/game/Handlers/MovementHandler.cpp:926` |
| `0x03A7` | `MSG_MOVE_START_DESCEND` | `HandleMovementOpcodes` | `src/server/game/Handlers/MovementHandler.cpp:362`; `src/server/game/Entities/Player/Player.cpp:1536` |
| `0x03AF` | `CMSG_VOICE_SESSION_ENABLE` | `HandleVoiceSessionEnableOpcode` | `src/server/game/Handlers/VoiceChatHandler.cpp:23` |
| `0x03C6` | `MSG_RAID_READY_CHECK_FINISHED` | `HandleRaidReadyCheckFinishedOpcode` | `src/server/game/Handlers/GroupHandler.cpp:804` |
| `0x03C7` | `CMSG_COMPLAIN` | `HandleComplainOpcode` | `src/server/game/Handlers/MiscHandler.cpp:1141` |
| `0x03D2` | `CMSG_CHANNEL_DISPLAY_LIST` | `HandleChannelDisplayListQuery` | `src/server/game/Handlers/ChannelHandler.cpp:292` |
| `0x03D3` | `CMSG_SET_ACTIVE_VOICE_CHANNEL` | `HandleSetActiveVoiceChannel` | `src/server/game/Handlers/VoiceChatHandler.cpp:37` |
| `0x03D4` | `CMSG_GET_CHANNEL_MEMBER_COUNT` | `HandleGetChannelMemberCount` | `src/server/game/Handlers/ChannelHandler.cpp:298` |
| `0x03D6` | `CMSG_CHANNEL_VOICE_ON` | `HandleChannelVoiceOnOpcode` | `src/server/game/Handlers/VoiceChatHandler.cpp:31` |
| `0x03E4` | `CMSG_REPORT_PVP_AFK` | `HandleReportPvPAFK` | `src/server/game/Handlers/BattleGroundHandler.cpp:928` |
| `0x03E6` | `CMSG_GUILD_BANKER_ACTIVATE` | `HandleGuildBankerActivate` | `src/server/game/Handlers/GuildHandler.cpp:280` |
| `0x03E7` | `CMSG_GUILD_BANK_QUERY_TAB` | `HandleGuildBankQueryTab` | `src/server/game/Handlers/GuildHandler.cpp:300` |
| `0x03E9` | `CMSG_GUILD_BANK_SWAP_ITEMS` | `HandleGuildBankSwapItems` | `src/server/game/Handlers/GuildHandler.cpp:330` |
| `0x03EA` | `CMSG_GUILD_BANK_BUY_TAB` | `HandleGuildBankBuyTab` | `src/server/game/Handlers/GuildHandler.cpp:369` |
| `0x03EB` | `CMSG_GUILD_BANK_UPDATE_TAB` | `HandleGuildBankUpdateTab` | `src/server/game/Handlers/GuildHandler.cpp:378` |
| `0x03EC` | `CMSG_GUILD_BANK_DEPOSIT_MONEY` | `HandleGuildBankDepositMoney` | `src/server/game/Handlers/GuildHandler.cpp:310` |
| `0x03ED` | `CMSG_GUILD_BANK_WITHDRAW_MONEY` | `HandleGuildBankWithdrawMoney` | `src/server/game/Handlers/GuildHandler.cpp:321` |
| `0x03EE` | `MSG_GUILD_BANK_LOG_QUERY` | `HandleGuildBankLogQuery` | `src/server/game/Handlers/GuildHandler.cpp:389` |
| `0x03EF` | `CMSG_SET_CHANNEL_WATCH` | `HandleSetChannelWatch` | `src/server/game/Handlers/ChannelHandler.cpp:321` |
| `0x03F3` | `CMSG_CLEAR_CHANNEL_WATCH` | `HandleClearChannelWatch` | `src/server/game/Handlers/ChannelHandler.cpp:336` |
| `0x03F8` | `CMSG_SPELLCLICK` | `HandleSpellClick` | `src/server/game/Handlers/SpellHandler.cpp:721` |
| `0x03FD` | `MSG_GUILD_PERMISSIONS` | `HandleGuildPermissions` | `src/server/game/Handlers/GuildHandler.cpp:273` |
| `0x03FE` | `MSG_GUILD_BANK_MONEY_WITHDRAWN` | `HandleGuildBankMoneyWithdrawn` | `src/server/game/Handlers/GuildHandler.cpp:265` |
| `0x03FF` | `MSG_GUILD_EVENT_LOG_QUERY` | `HandleGuildEventLogQueryOpcode` | `src/server/game/Handlers/GuildHandler.cpp:257` |
| `0x0401` | `CMSG_GET_MIRRORIMAGE_DATA` | `HandleMirrorImageDataRequest` | `src/server/game/Handlers/SpellHandler.cpp:739` |
| `0x0409` | `CMSG_OPT_OUT_OF_LOOT` | `HandleOptOutOfLootOpcode` | `src/server/game/Handlers/GroupHandler.cpp:1143` |
| `0x040A` | `MSG_QUERY_GUILD_BANK_TEXT` | `HandleQueryGuildBankTabText` | `src/server/game/Handlers/GuildHandler.cpp:397` |
| `0x040B` | `CMSG_SET_GUILD_BANK_TEXT` | `HandleSetGuildBankTabText` | `src/server/game/Handlers/GuildHandler.cpp:405` |
| `0x040D` | `CMSG_GRANT_LEVEL` | `HandleGrantLevel` | `src/server/game/Handlers/ReferAFriendHandler.cpp:23` |
| `0x0410` | `CMSG_DECLINE_CHANNEL_INVITE` | `HandleChannelDeclineInvite` | `src/server/game/Handlers/ChatHandler.cpp:806` |
| `0x0414` | `CMSG_TOTEM_DESTROYED` | `HandleTotemDestroyed` | `src/server/game/Handlers/SpellHandler.cpp:684` |
| `0x0417` | `CMSG_QUESTGIVER_STATUS_MULTIPLE_QUERY` | `HandleQuestgiverStatusMultipleQuery` | `src/server/game/Handlers/QuestHandler.cpp:620` |
| `0x0419` | `CMSG_SET_PLAYER_DECLINED_NAMES` | `HandleSetPlayerDeclinedNames` | `src/server/game/Handlers/CharacterHandler.cpp:1458` |
| `0x0420` | `CMSG_ACCEPT_LEVEL_GRANT` | `HandleAcceptGrantLevel` | `src/server/game/Handlers/ReferAFriendHandler.cpp:66` |
| `0x0426` | `CMSG_ALTER_APPEARANCE` | `HandleAlterAppearance` | `src/server/game/Handlers/CharacterHandler.cpp:1537` |
| `0x0429` | `CMSG_CALENDAR_GET_CALENDAR` | `HandleCalendarGetCalendar` | `src/server/game/Handlers/CalendarHandler.cpp:53` |
| `0x042A` | `CMSG_CALENDAR_GET_EVENT` | `HandleCalendarGetEvent` | `src/server/game/Handlers/CalendarHandler.cpp:188` |
| `0x042B` | `CMSG_CALENDAR_GUILD_FILTER` | `HandleCalendarGuildFilter` | `src/server/game/Handlers/CalendarHandler.cpp:198` |
| `0x042C` | `CMSG_CALENDAR_ARENA_TEAM` | `HandleCalendarArenaTeam` | `src/server/game/Handlers/CalendarHandler.cpp:208` |
| `0x042D` | `CMSG_CALENDAR_ADD_EVENT` | `HandleCalendarAddEvent` | `src/server/game/Handlers/CalendarHandler.cpp:228` |
| `0x042E` | `CMSG_CALENDAR_UPDATE_EVENT` | `HandleCalendarUpdateEvent` | `src/server/game/Handlers/CalendarHandler.cpp:357` |
| `0x042F` | `CMSG_CALENDAR_REMOVE_EVENT` | `HandleCalendarRemoveEvent` | `src/server/game/Handlers/CalendarHandler.cpp:414` |
| `0x0430` | `CMSG_CALENDAR_COPY_EVENT` | `HandleCalendarCopyEvent` | `src/server/game/Handlers/CalendarHandler.cpp:425` |
| `0x0431` | `CMSG_CALENDAR_EVENT_INVITE` | `HandleCalendarEventInvite` | `src/server/game/Handlers/CalendarHandler.cpp:510` |
| `0x0432` | `CMSG_CALENDAR_EVENT_RSVP` | `HandleCalendarEventRsvp` | `src/server/game/Handlers/CalendarHandler.cpp:630` |
| `0x0433` | `CMSG_CALENDAR_EVENT_REMOVE_INVITE` | `HandleCalendarEventRemoveInvite` | `src/server/game/Handlers/CalendarHandler.cpp:666` |
| `0x0434` | `CMSG_CALENDAR_EVENT_STATUS` | `HandleCalendarEventStatus` | `src/server/game/Handlers/CalendarHandler.cpp:694` |
| `0x0435` | `CMSG_CALENDAR_EVENT_MODERATOR_STATUS` | `HandleCalendarEventModeratorStatus` | `src/server/game/Handlers/CalendarHandler.cpp:726` |
| `0x0446` | `CMSG_CALENDAR_COMPLAIN` | `HandleCalendarComplain` | `src/server/game/Handlers/CalendarHandler.cpp:755` |
| `0x0447` | `CMSG_CALENDAR_GET_NUM_PENDING` | `HandleCalendarGetNumPending` | `src/server/game/Handlers/CalendarHandler.cpp:774` |
| `0x045D` | `CMSG_FORCE_PITCH_RATE_CHANGE_ACK` | `HandleForceSpeedChangeAck` | `src/server/game/Handlers/MovementHandler.cpp:678` |
| `0x0462` | `CMSG_UPDATE_MISSILE_TRAJECTORY` | `HandleUpdateMissileTrajectory` | `src/server/game/Handlers/MiscHandler.cpp:1724` |
| `0x046B` | `CMSG_QUERY_INSPECT_ACHIEVEMENTS` | `HandleQueryInspectAchievements` | `src/server/game/Handlers/MiscHandler.cpp:1590` |
| `0x046D` | `CMSG_DISMISS_CONTROLLED_VEHICLE` | `HandleDismissControlledVehicle` | `src/server/game/Handlers/VehicleHandler.cpp:26` |
| `0x0473` | `CMSG_CHAR_CUSTOMIZE` | `HandleCharCustomize` | `src/server/game/Handlers/CharacterHandler.cpp:1649` |
| `0x0476` | `CMSG_REQUEST_VEHICLE_EXIT` | `HandleRequestVehicleExit` | `src/server/game/Handlers/VehicleHandler.cpp:229` |
| `0x0477` | `CMSG_REQUEST_VEHICLE_PREV_SEAT` | `HandleChangeSeatsOnControlledVehicle` | `src/server/game/Handlers/VehicleHandler.cpp:61` |
| `0x0478` | `CMSG_REQUEST_VEHICLE_NEXT_SEAT` | `HandleChangeSeatsOnControlledVehicle` | `src/server/game/Handlers/VehicleHandler.cpp:61` |
| `0x0479` | `CMSG_REQUEST_VEHICLE_SWITCH_SEAT` | `HandleChangeSeatsOnControlledVehicle` | `src/server/game/Handlers/VehicleHandler.cpp:61` |
| `0x047A` | `CMSG_PET_LEARN_TALENT` | `HandlePetLearnTalent` | `src/server/game/Handlers/PetHandler.cpp:1107` |
| `0x0481` | `CMSG_GAMEOBJ_REPORT_USE` | `HandleGameobjectReportUse` | `src/server/game/Handlers/SpellHandler.cpp:348` |
| `0x048A` | `CMSG_REMOVE_GLYPH` | `HandleRemoveGlyph` | `src/server/game/Handlers/CharacterHandler.cpp:1609` |
| `0x048D` | `CMSG_DISMISS_CRITTER` | `HandleDismissCritter` | `src/server/game/Handlers/PetHandler.cpp:39` |
| `0x048F` | `CMSG_AUCTION_LIST_PENDING_SALES` | `HandleAuctionListPendingSales` | `src/server/game/Handlers/AuctionHouseHandler.cpp:849` |
| `0x0493` | `CMSG_ENABLETAXI` | `HandleTaxiQueryAvailableNodes` | `src/server/game/Handlers/TaxiHandler.cpp:60` |
| `0x049B` | `CMSG_CHANGE_SEATS_ON_CONTROLLED_VEHICLE` | `HandleChangeSeatsOnControlledVehicle` | `src/server/game/Handlers/VehicleHandler.cpp:61` |
| `0x049C` | `CMSG_HEARTH_AND_RESURRECT` | `HandleHearthAndResurrect` | `src/server/game/Handlers/MiscHandler.cpp:1686` |
| `0x04A8` | `CMSG_PLAYER_VEHICLE_ENTER` | `HandleEnterPlayerVehicle` | `src/server/game/Handlers/VehicleHandler.cpp:143` |
| `0x04A9` | `CMSG_CONTROLLER_EJECT_PASSENGER` | `HandleEjectPassenger` | `src/server/game/Handlers/VehicleHandler.cpp:165` |
| `0x04B3` | `CMSG_ITEM_REFUND_INFO` | `HandleItemRefundInfoRequest` | `src/server/game/Handlers/ItemHandler.cpp:1424` |
| `0x04B4` | `CMSG_ITEM_REFUND` | `HandleItemRefund` | `src/server/game/Handlers/ItemHandler.cpp:1438` |
| `0x04B6` | `CMSG_CORPSE_MAP_POSITION_QUERY` | `HandleCorpseMapPositionQuery` | `src/server/game/Handlers/QueryHandler.cpp:399` |
| `0x04BA` | `CMSG_CALENDAR_EVENT_SIGNUP` | `HandleCalendarEventSignup` | `src/server/game/Handlers/CalendarHandler.cpp:604` |
| `0x04BD` | `CMSG_EQUIPMENT_SET_SAVE` | `HandleEquipmentSetSave` | `src/server/game/Handlers/CharacterHandler.cpp:1783` |
| `0x04BE` | `CMSG_UPDATE_PROJECTILE_POSITION` | `HandleUpdateProjectilePosition` | `src/server/game/Handlers/SpellHandler.cpp:832` |
| `0x04C1` | `CMSG_LEARN_PREVIEW_TALENTS` | `HandleLearnPreviewTalents` | `src/server/game/Handlers/SkillHandler.cpp:34` |
| `0x04C2` | `CMSG_LEARN_PREVIEW_TALENTS_PET` | `HandleLearnPreviewTalentsPet` | `src/server/game/Handlers/PetHandler.cpp:1119` |
| `0x04CF` | `CMSG_MOVE_GRAVITY_DISABLE_ACK` | `HandleMoveFlagChangeOpcode` | `src/server/game/Handlers/MiscHandler.cpp:1496` |
| `0x04D1` | `CMSG_MOVE_GRAVITY_ENABLE_ACK` | `HandleMoveFlagChangeOpcode` | `src/server/game/Handlers/MiscHandler.cpp:1496` |
| `0x04D5` | `CMSG_EQUIPMENT_SET_USE` | `HandleEquipmentSetUse` | `src/server/game/Handlers/CharacterHandler.cpp:1864` |
| `0x04D9` | `CMSG_CHAR_FACTION_CHANGE` | `HandleCharFactionOrRaceChange` | `src/server/game/Handlers/CharacterHandler.cpp:1957` |
| `0x04DF` | `CMSG_BATTLEFIELD_MGR_ENTRY_INVITE_RESPONSE` | `HandleBfEntryInviteResponse` | `src/server/game/Battlefield/BattlefieldHandler.cpp:105` |
| `0x04E2` | `CMSG_BATTLEFIELD_MGR_QUEUE_INVITE_RESPONSE` | `HandleBfQueueInviteResponse` | `src/server/game/Battlefield/BattlefieldHandler.cpp:89` |
| `0x04E7` | `CMSG_BATTLEFIELD_MGR_EXIT_REQUEST` | `HandleBfExitRequest` | `src/server/game/Battlefield/BattlefieldHandler.cpp:125` |
| `0x04EB` | `MSG_SET_RAID_DIFFICULTY` | `HandleSetRaidDifficultyOpcode` | `src/server/game/Handlers/MiscHandler.cpp:1318` |
| `0x04F0` | `CMSG_GMRESPONSE_RESOLVE` | `HandleGMResponseResolve` | `src/server/game/Handlers/TicketHandler.cpp:280` |
| `0x04F6` | `CMSG_WORLD_STATE_UI_TIMER_UPDATE` | `HandleWorldStateUITimerUpdate` | `src/server/game/Handlers/MiscHandler.cpp:1614` |
| `0x04F8` | `CMSG_CHAR_RACE_CHANGE` | `HandleCharFactionOrRaceChange` | `src/server/game/Handlers/CharacterHandler.cpp:1957` |
| `0x04FF` | `CMSG_READY_FOR_ACCOUNT_DATA_TIMES` | `HandleReadyForAccountDataTimes` | `src/server/game/Handlers/MiscHandler.cpp:1624` |
| `0x0500` | `CMSG_QUERY_QUESTS_COMPLETED` | `HandleQueryQuestsCompleted` | `src/server/game/Handlers/QuestHandler.cpp:625` |
| `0x0502` | `CMSG_GM_REPORT_LAG` | `HandleReportLag` | `src/server/game/Handlers/TicketHandler.cpp:256` |
| `0x0517` | `CMSG_MOVE_SET_COLLISION_HGT_ACK` | `HandleForceSpeedChangeAck` | `src/server/game/Handlers/MovementHandler.cpp:678` |

## Framing, helpers and omitted-envelope research

- Login: `wow_login_messages/src/logon/version_8/opcodes.rs` and AzerothCore
  `src/server/apps/authserver/Server/AuthSession.cpp`.
- World dispatch: `wow_world_messages/src/world/wrath/opcodes.rs` and AzerothCore
  `src/server/game/Server/Protocol/Opcodes.cpp`.
- Native world auth bypasses ordinary receiver dispatch: AzerothCore
  `src/server/game/Server/WorldSocket.cpp: HandleAuthSession` and addon helpers.
- Corrected monster-move record: `wow_world_messages/src/world/wrath/monster_move_data.rs`;
  paths and nine helper regressions: `wow_world_messages/src/util/functions/wrath.rs`
  and `wow_world_messages/src/util/functions/wrath/tests.rs`. SPEC-021 and
  [KNOWN-ORACLE-BUGS.md](KNOWN-ORACLE-BUGS.md) supply independent expectations.
- Reputation codecs/records remain defective in this snapshot; their locators
  are not approved field tables. Apply SPEC-050's explicit u32 list-index and
  base-faction corrections before using them as comparison evidence.
- Shared specialized records: `wow_world_messages/src/util/functions/shared.rs`,
  `wow_world_messages/src/util/functions/wrath.rs`, Wrath manual movement and
  update-mask modules; see WIRE-TYPES.md and their owning numbered features.
- Warden plaintext bodies: AzerothCore `src/server/game/Warden/`; gtker's outer
  encrypted-data array does not establish inner coverage.
- Compound mini-message bodies: AzerothCore's `SMSG_MULTIPLE_MOVES` writer and
  the pinned movement `.wowm` declarations; review size exclusions and subopcodes.
- Catalog-only and non-null-unhandled entries have no inferred wire schema.
  Their feature evidence gates still require native layout/direction review.

Maintain this locator snapshot directly alongside reviewed layouts and fixtures.
No source generator or production oracle dependency is added.
