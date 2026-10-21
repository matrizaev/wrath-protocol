# Rustshire world-message usage audit

## Scope and method

Audited Rustshire `crates/rustshire/src/**/*.rs` at checkout revision
`96af28cd08cfbdcffd4a49333359a328b132a8de`, excluding test files and comments.
Collected production references to canonical `CMSG_*`, `SMSG_*`, and `MSG_*`
message names; checked the client dispatch in
`src/protocol/world/messages/mod.rs`, character-screen/auth dispatch in
`src/protocol/world/auth/mod.rs`, and transport handling in
`src/protocol/world/transport/mod.rs`. Mapped each name to its current owner in
`specs/COVERAGE.md`.

This is source-use evidence, not a wire review or compatibility claim. It counts
125 explicitly referenced top-level message types: 49 CMSG, 17 MSG messages,
and 59 SMSG. The MSG set contains 15 client-originated movement messages and
two server-originated channel messages. Excluding the capacity-only ticket
symbol below, Rustshire handles 63 client-originated and emits 61
server-originated packet types. Nested wire records and non-opcode types are not
counted.

`CMSG_GMTICKET_CREATE` (`0x0205`) is a special case: transport only uses its
expanded data length in ingress-capacity accounting. It is not a ticket handler;
client-message conversion falls through to `Unsupported`. Do not count it as a
Rustshire packet-codec requirement or ticket support.

Important completeness caveat: Rustshire calls the generic
`ClientOpcodeMessage::read_encrypted` decoder, then preserves unmatched decoded
messages in `WorldClientMessage::Unsupported`. Therefore this 125-name list is
the explicit Rustshire source-use set, **not** the full set of message codecs
whose behavior the current generic decoder may exercise. Changing to a partial
decoder can alter malformed-unhandled-packet behavior and diagnostics. Resolve
that behavior separately before treating this list as a complete migration
boundary.

Rustshire pins `wrath-protocol` at `1537d38dd115f0cf5cff7711fbae2c11714815cb`
for login behavior. Ownership below follows the current working-tree
`specs/COVERAGE.md`; it does not assert that pinned revision contains these
world codecs.

## Direct message-to-spec map

| Spec | Count | Rustshire-referenced messages (opcode) |
| --- | ---: | --- |
| SPEC-014 | 3 | `SMSG_AUTH_CHALLENGE` (`0x01EC`), `CMSG_AUTH_SESSION` (`0x01ED`), `SMSG_AUTH_RESPONSE` (`0x01EE`) |
| SPEC-015 | 11 | `CMSG_CHAR_CREATE` (`0x0036`), `CMSG_CHAR_ENUM` (`0x0037`), `CMSG_CHAR_DELETE` (`0x0038`), `SMSG_CHAR_CREATE` (`0x003A`), `SMSG_CHAR_ENUM` (`0x003B`), `SMSG_CHAR_DELETE` (`0x003C`), `CMSG_PLAYER_LOGIN` (`0x003D`), `SMSG_CHARACTER_LOGIN_FAILED` (`0x0041`), `SMSG_LOGIN_VERIFY_WORLD` (`0x0236`), `SMSG_REALM_SPLIT` (`0x038B`), `CMSG_REALM_SPLIT` (`0x038C`) |
| SPEC-016 | 9 | `SMSG_LOGIN_SETTIMESPEED` (`0x0042`), `CMSG_LOGOUT_REQUEST` (`0x004B`), `SMSG_LOGOUT_RESPONSE` (`0x004C`), `SMSG_LOGOUT_COMPLETE` (`0x004D`), `CMSG_LOGOUT_CANCEL` (`0x004E`), `CMSG_PING` (`0x01DC`), `SMSG_PONG` (`0x01DD`), `SMSG_TIME_SYNC_REQ` (`0x0390`), `CMSG_TIME_SYNC_RESP` (`0x0391`) |
| SPEC-017 | 8 | `CMSG_NAME_QUERY` (`0x0050`), `SMSG_NAME_QUERY_RESPONSE` (`0x0051`), `CMSG_ITEM_QUERY_SINGLE` (`0x0056`), `SMSG_ITEM_QUERY_SINGLE_RESPONSE` (`0x0058`), `CMSG_CREATURE_QUERY` (`0x0060`), `SMSG_CREATURE_QUERY_RESPONSE` (`0x0061`), `CMSG_QUERY_TIME` (`0x01CE`), `SMSG_QUERY_TIME_RESPONSE` (`0x01CF`) |
| SPEC-019 | 14 | `MSG_MOVE_START_FORWARD` (`0x00B5`), `MSG_MOVE_STOP` (`0x00B7`), `MSG_MOVE_START_STRAFE_LEFT` (`0x00B8`), `MSG_MOVE_START_STRAFE_RIGHT` (`0x00B9`), `MSG_MOVE_STOP_STRAFE` (`0x00BA`), `MSG_MOVE_JUMP` (`0x00BB`), `MSG_MOVE_START_TURN_LEFT` (`0x00BC`), `MSG_MOVE_START_TURN_RIGHT` (`0x00BD`), `MSG_MOVE_STOP_TURN` (`0x00BE`), `MSG_MOVE_SET_RUN_MODE` (`0x00C2`), `MSG_MOVE_SET_WALK_MODE` (`0x00C3`), `MSG_MOVE_FALL_LAND` (`0x00C9`), `MSG_MOVE_SET_FACING` (`0x00DA`), `MSG_MOVE_HEARTBEAT` (`0x00EE`) |
| SPEC-020 | 2 | `MSG_MOVE_START_BACKWARD` (`0x00B6`), `CMSG_SET_ACTIVE_MOVER` (`0x026A`) |
| SPEC-021 | 1 | `SMSG_MONSTER_MOVE` (`0x00DD`) |
| SPEC-026 | 2 | `SMSG_UPDATE_OBJECT` (`0x00A9`), `SMSG_DESTROY_OBJECT` (`0x00AA`) |
| SPEC-028 | 7 | `CMSG_ATTACKSWING` (`0x0141`), `CMSG_ATTACKSTOP` (`0x0142`), `SMSG_ATTACKSTART` (`0x0143`), `SMSG_ATTACKSTOP` (`0x0144`), `SMSG_ATTACKSWING_NOTINRANGE` (`0x0145`), `SMSG_ATTACKSWING_BADFACING` (`0x0146`), `SMSG_ATTACKERSTATEUPDATE` (`0x014A`) |
| SPEC-030 | 9 | `CMSG_CAST_SPELL` (`0x012E`), `CMSG_CANCEL_CAST` (`0x012F`), `SMSG_CAST_FAILED` (`0x0130`), `SMSG_SPELL_START` (`0x0131`), `SMSG_SPELL_GO` (`0x0132`), `SMSG_SPELL_FAILURE` (`0x0133`), `MSG_CHANNEL_START` (`0x0139`), `MSG_CHANNEL_UPDATE` (`0x013A`), `SMSG_SPELL_FAILED_OTHER` (`0x02A6`) |
| SPEC-031 | 3 | `SMSG_SPELL_COOLDOWN` (`0x0134`), `SMSG_CLEAR_TARGET` (`0x03BF`), `SMSG_AURA_UPDATE_ALL` (`0x0495`) |
| SPEC-032 | 1 | `SMSG_SPELLNONMELEEDAMAGELOG` (`0x0250`) |
| SPEC-033 | 1 | `SMSG_INITIAL_SPELLS` (`0x012A`) |
| SPEC-034 | 10 | `CMSG_AUTOEQUIP_ITEM` (`0x010A`), `CMSG_AUTOSTORE_BAG_ITEM` (`0x010B`), `CMSG_SWAP_ITEM` (`0x010C`), `CMSG_SWAP_INV_ITEM` (`0x010D`), `CMSG_SPLIT_ITEM` (`0x010E`), `CMSG_AUTOEQUIP_ITEM_SLOT` (`0x010F`), `CMSG_DESTROYITEM` (`0x0111`), `SMSG_INVENTORY_CHANGE_FAILURE` (`0x0112`), `SMSG_ITEM_PUSH_RESULT` (`0x0166`), `SMSG_BUY_FAILED` (`0x01A5`) |
| SPEC-035 | 9 | `CMSG_LIST_INVENTORY` (`0x019E`), `SMSG_LIST_INVENTORY` (`0x019F`), `CMSG_SELL_ITEM` (`0x01A0`), `SMSG_SELL_ITEM` (`0x01A1`), `CMSG_BUY_ITEM` (`0x01A2`), `CMSG_BUY_ITEM_IN_SLOT` (`0x01A3`), `SMSG_BUY_ITEM` (`0x01A4`), `CMSG_BUYBACK_ITEM` (`0x0290`), `CMSG_REPAIR_ITEM` (`0x02A8`) |
| SPEC-036 | 6 | `CMSG_AUTOSTORE_LOOT_ITEM` (`0x0108`), `CMSG_LOOT` (`0x015D`), `CMSG_LOOT_RELEASE` (`0x015F`), `SMSG_LOOT_RESPONSE` (`0x0160`), `SMSG_LOOT_RELEASE_RESPONSE` (`0x0161`), `SMSG_LOOT_REMOVED` (`0x0162`) |
| SPEC-040 | 16 | `CMSG_QUEST_QUERY` (`0x005C`), `SMSG_QUEST_QUERY_RESPONSE` (`0x005D`), `CMSG_QUESTGIVER_STATUS_QUERY` (`0x0182`), `SMSG_QUESTGIVER_STATUS` (`0x0183`), `CMSG_QUESTGIVER_HELLO` (`0x0184`), `SMSG_QUESTGIVER_QUEST_LIST` (`0x0185`), `CMSG_QUESTGIVER_QUERY_QUEST` (`0x0186`), `SMSG_QUESTGIVER_QUEST_DETAILS` (`0x0188`), `CMSG_QUESTGIVER_ACCEPT_QUEST` (`0x0189`), `CMSG_QUESTGIVER_COMPLETE_QUEST` (`0x018A`), `CMSG_QUESTGIVER_REQUEST_REWARD` (`0x018C`), `SMSG_QUESTGIVER_OFFER_REWARD` (`0x018D`), `CMSG_QUESTGIVER_CHOOSE_REWARD` (`0x018E`), `SMSG_QUESTGIVER_QUEST_COMPLETE` (`0x0191`), `SMSG_QUESTUPDATE_COMPLETE` (`0x0198`), `SMSG_QUESTUPDATE_ADD_KILL` (`0x0199`) |
| SPEC-041 | 2 | `CMSG_GOSSIP_HELLO` (`0x017B`), `SMSG_GOSSIP_COMPLETE` (`0x017E`) |
| SPEC-050 | 2 | `SMSG_LOG_XPGAIN` (`0x01D0`), `SMSG_LEVELUP_INFO` (`0x01D4`) |
| SPEC-056 | 8 | `SMSG_TUTORIAL_FLAGS` (`0x00FD`), `CMSG_SET_SELECTION` (`0x013D`), `SMSG_ACCOUNT_DATA_TIMES` (`0x0209`), `CMSG_REQUEST_ACCOUNT_DATA` (`0x020A`), `CMSG_UPDATE_ACCOUNT_DATA` (`0x020B`), `SMSG_UPDATE_ACCOUNT_DATA` (`0x020C`), `SMSG_UPDATE_ACCOUNT_DATA_COMPLETE` (`0x0463`), `CMSG_READY_FOR_ACCOUNT_DATA_TIMES` (`0x04FF`) |
| SPEC-059 | 1 | `CMSG_GMTICKET_CREATE` (`0x0205`; transport capacity accounting only) |

## Migration-order implications

The direct operational message owners span 20 specs: SPEC-014–017, SPEC-019–021,
SPEC-026, SPEC-028, SPEC-030–036, SPEC-040–041, SPEC-050, and SPEC-056.
`SPEC-059` is capacity accounting only, not a message-codec dependency. Two
no-opcode feature specs are important transitive foundations:
SPEC-018 movement-info records for SPEC-019/020/021/026, and SPEC-025
update-field catalog/masks for SPEC-026. Shared foundations SPEC-010–013 are
already implemented.

A strict full-spec migration waits for every earlier spec, including many
families Rustshire does not explicitly reference. In particular, SPEC-022–024
sit between used movement messages and the used object-update pair; SPEC-027
sits before used combat; SPEC-029 is complete and SPEC-030 covers used
spell-casting; SPEC-031–037 are now complete, while SPEC-038–039 and used quests
remain later canonical owners. These are sequencing candidates, not reasons to
delete or narrow complete-protocol scope.

SPEC-070 now approves a bounded provisional priority slice for Rustshire's
current explicit message set plus queued SPEC-090 reputation packets. The audit
is refreshed at Rustshire revision `96af28cd08cfbdcffd4a49333359a328b132a8de`;
SPEC-070's implementation plan records the exact selected set and native-cache
survey. It does not resolve how Rustshire preserves generic decoding and
`Unsupported` behavior for unselected messages; its consumer-owned migration
spec must decide that before partial decoding replaces the generic path.

This audit's SPEC-016 row lists nine Rustshire-referenced message types only;
it is not the full feature inventory. Subsequent SPEC-016 implementation added
five more admitted message codecs and closed BOOTME as reviewed
catalog-only/nonblocking. Current implementation status and evidence live in
[the archived spec](../../specs/implemented/SPEC-016-world-login-logout-and-liveness.md),
[its fixture dossier](../../tests/fixtures/spec_016/README.md), and
[bootstrap](../bootstrap.md).
