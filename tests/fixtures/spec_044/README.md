# SPEC-044 chat, emote, notice, and user-list fixtures

Independent synthetic body literals for canonical SPEC-044 codecs. Target is
unmodified WoW 3.3.5a build 12340. Fixtures are hand-constructed expected
bytes, not captures; packet framing and native EOF policy are not claimed.
This index records 71 independent valid exact-byte body fixtures and six
malformed regression fixtures: one GM sender-name count overlap and five
`SMSG_DEFENSE_MESSAGE` trailing/count/terminator cases.
Native/source findings and trace limits:
[SPEC-044 review](../../../docs/evidence/spec-044-review.md) and
[SPEC-071 chat/emote source review](../../../docs/evidence/spec-071-emote-review.md).

| Fixture ID | File | Bytes | Message/direction | Literal intent |
| --- | --- | ---: | --- | --- |
| `S044-008C-CS-GUILD-DEMOTE` | `cmsg-guild-demote.hex` | 4 | `CMSG_GUILD_DEMOTE`, C→S, `0x008C` | NUL-terminated player name. |
| `S044-0095-CS-MESSAGECHAT-SAY` | `messagechat-say.hex` | 14 | `CMSG_MESSAGECHAT`, C→S, `0x0095` | No target; raw type/language and NUL-terminated message. |
| `S044-0095-CS-MESSAGECHAT-WHISPER` | `messagechat-whisper.hex` | 15 | `CMSG_MESSAGECHAT`, C→S, `0x0095` | Type 7 selects target CString before message. |
| `S044-0095-CS-MESSAGECHAT-CHANNEL` | `messagechat-channel.hex` | 19 | `CMSG_MESSAGECHAT`, C→S, `0x0095` | Type 17 selects channel CString before message. |
| `S044-0095-CS-MESSAGECHAT-EMPTY-WHISPER` | `messagechat-empty-whisper.hex` | 10 | `CMSG_MESSAGECHAT`, C→S, `0x0095` | Empty target and message retain both NULs. |
| `S044-0095-CS-MESSAGECHAT-UNKNOWN-TYPE` | `messagechat-unknown-type.hex` | 11 | `CMSG_MESSAGECHAT`, C→S, `0x0095` | Maximum raw type/language and non-UTF-8 message; no target. |
| `S044-0095-CS-MESSAGECHAT-BATTLENET-DIRECT` | `messagechat-battlenet-direct.hex` | 11 | `CMSG_MESSAGECHAT`, C→S, `0x0095` | Type 47 direct-send path has message CString only. |
| `S044-0095-CS-MESSAGECHAT-BATTLENET-THROTTLED` | `messagechat-battlenet-throttled.hex` | 15 | `CMSG_MESSAGECHAT`, C→S, `0x0095` | Type 47 throttled-send path has target and message CStrings. |
| `S044-0096-SC-MESSAGECHAT-STANDARD-RAW` | `smsg-messagechat-standard-raw.hex` | 34 | `SMSG_MESSAGECHAT`, S→C, `0x0096` | Generic route preserves unknown type, raw language/flags, text, and tag. |
| `S044-0096-SC-MESSAGECHAT-MONSTER-NAMED` | `smsg-messagechat-monster-named-target.hex` | 52 | `SMSG_MESSAGECHAT`, S→C, `0x0096` | Counted sender and named non-player receiver. |
| `S044-0096-SC-MESSAGECHAT-MONSTER-PLAYER` | `smsg-messagechat-monster-player-target-no-name.hex` | 36 | `SMSG_MESSAGECHAT`, S→C, `0x0096` | Monster target player omits receiver name. |
| `S044-0096-SC-MESSAGECHAT-MONSTER-PET` | `smsg-messagechat-monster-pet-target-no-name.hex` | 40 | `SMSG_MESSAGECHAT`, S→C, `0x0096` | Native GUID mask omits pet name; differs from wowm `NamedGuid`. |
| `S044-0096-SC-MESSAGECHAT-MONSTER-SPECIAL-GUID` | `smsg-messagechat-monster-special-guid-no-name.hex` | 40 | `SMSG_MESSAGECHAT`, S→C, `0x0096` | Native special high-GUID predicate suppresses receiver name. |
| `S044-0096-SC-MESSAGECHAT-FOREIGN-WHISPER` | `smsg-messagechat-foreign-whisper.hex` | 45 | `SMSG_MESSAGECHAT`, S→C, `0x0096` | Counted sender name and recipient GUID. |
| `S044-0096-SC-MESSAGECHAT-BATTLEGROUND` | `smsg-messagechat-battleground-pet-target-named.hex` | 44 | `SMSG_MESSAGECHAT`, S→C, `0x0096` | Battleground route with conditional named pet target. |
| `S044-0096-SC-MESSAGECHAT-BATTLEGROUND-PLAYER` | `smsg-messagechat-battleground-player-target-no-name.hex` | 32 | `SMSG_MESSAGECHAT`, S→C, `0x0096` | Battleground player target omits name. |
| `S044-0096-SC-MESSAGECHAT-CHANNEL` | `smsg-messagechat-channel-raw-bytes.hex` | 38 | `SMSG_MESSAGECHAT`, S→C, `0x0096` | Channel CString, target GUID, non-UTF-8 message byte. |
| `S044-0096-SC-MESSAGECHAT-ACHIEVEMENT` | `smsg-messagechat-achievement-tail.hex` | 37 | `SMSG_MESSAGECHAT`, S→C, `0x0096` | Achievement u32 follows tag for type `0x30`. |
| `S044-0096-SC-MESSAGECHAT-GUILD-ACHIEVEMENT` | `smsg-messagechat-guild-achievement-tail.hex` | 40 | `SMSG_MESSAGECHAT`, S→C, `0x0096` | Achievement u32 follows tag for type `0x31`. |
| `S044-0097-CS-JOIN-CHANNEL` | `cmsg-join-channel.hex` | 14 | `CMSG_JOIN_CHANNEL`, C→S, `0x0097` | Channel ID, two raw flag octets, channel and password CStrings. |
| `S044-0098-CS-LEAVE-CHANNEL` | `cmsg-leave-channel.hex` | 9 | `CMSG_LEAVE_CHANNEL`, C→S, `0x0098` | Channel ID and channel CString. |
| `S044-0102-CS-EMOTE-ZERO` | `emote-zero.hex` | 4 | `CMSG_EMOTE`, C→S, `0x0102` | Zero raw emote ID. |
| `S044-0102-CS-EMOTE-RAW` | `emote-raw.hex` | 4 | `CMSG_EMOTE`, C→S, `0x0102` | Raw emote ID `0x12345678`. |
| `S044-0102-CS-EMOTE-MAX` | `emote-max.hex` | 4 | `CMSG_EMOTE`, C→S, `0x0102` | Maximum raw emote ID. |
| `S044-0103-SC-SERVER-EMOTE-ZERO` | `server-emote-zero.hex` | 12 | `SMSG_EMOTE`, S→C, `0x0103` | Zero emote ID and full GUID. |
| `S044-0103-SC-SERVER-EMOTE-RAW` | `server-emote-raw.hex` | 12 | `SMSG_EMOTE`, S→C, `0x0103` | Raw emote ID and asymmetric full GUID. |
| `S044-0103-SC-SERVER-EMOTE-MAX` | `server-emote-max.hex` | 12 | `SMSG_EMOTE`, S→C, `0x0103` | Maximum emote ID and full GUID. |
| `S044-0104-CS-TEXT-EMOTE-ZERO` | `text-emote-zero.hex` | 16 | `CMSG_TEXT_EMOTE`, C→S, `0x0104` | Two zero raw words and zero full GUID. |
| `S044-0104-CS-TEXT-EMOTE-RAW` | `text-emote-raw.hex` | 16 | `CMSG_TEXT_EMOTE`, C→S, `0x0104` | Asymmetric raw words and full GUID. |
| `S044-0104-CS-TEXT-EMOTE-MAX` | `text-emote-max.hex` | 16 | `CMSG_TEXT_EMOTE`, C→S, `0x0104` | Maximum raw words and full GUID. |
| `S044-0105-SC-TEXT-EMOTE-CONTENT-COUNT` | `server-text-emote-content-count.hex` | 24 | `SMSG_TEXT_EMOTE`, S→C, `0x0105` | Name count excludes terminal NUL. |
| `S044-0105-SC-TEXT-EMOTE-INCLUSIVE-COUNT` | `server-text-emote-inclusive-count.hex` | 24 | `SMSG_TEXT_EMOTE`, S→C, `0x0105` | Name count includes terminal NUL. |
| `S044-0105-SC-TEXT-EMOTE-EMPTY-CONTENT-COUNT` | `server-text-emote-empty-content-count.hex` | 21 | `SMSG_TEXT_EMOTE`, S→C, `0x0105` | Empty name, count zero, following NUL. |
| `S044-0105-SC-TEXT-EMOTE-EMPTY-INCLUSIVE-COUNT` | `server-text-emote-empty-inclusive-count.hex` | 21 | `SMSG_TEXT_EMOTE`, S→C, `0x0105` | Empty name, NUL-inclusive count one. |
| `S044-01CB-SC-NOTIFICATION` | `smsg-notification.hex` | 3 | `SMSG_NOTIFICATION`, S→C, `0x01CB` | NUL-terminated notification text. |
| `S044-0219-SC-WRONG-FACTION-EMPTY` | `smsg-chat-wrong-faction.hex` | 0 | `SMSG_CHAT_WRONG_FACTION`, S→C, `0x0219` | Active native action with no body reads; valid empty body. |
| `S044-0225-CS-CHAT-IGNORED` | `cmsg-chat-ignored.hex` | 9 | `CMSG_CHAT_IGNORED`, native internal name `CMSG_CHAT_REPORT_IGNORED`, C→S, `0x0225` | Full GUID plus raw metadata octet. |
| `S044-0291-SC-SERVER-MESSAGE` | `smsg-server-message.hex` | 7 | `SMSG_CHAT_SERVER_MESSAGE`, S→C, `0x0291` | Raw u32 message ID and CString argument. |
| `S044-0299-SC-CHAT-NOT-IN-PARTY-ZERO` | `chat-not-in-party-error-zero.hex` | 4 | `SMSG_CHAT_NOT_IN_PARTY`, S→C, `0x0299` | Zero raw error word. |
| `S044-0299-SC-CHAT-NOT-IN-PARTY-RAW` | `chat-not-in-party-error-raw.hex` | 4 | `SMSG_CHAT_NOT_IN_PARTY`, S→C, `0x0299` | Raw reference error word 51 preserved. |
| `S044-0299-SC-CHAT-NOT-IN-PARTY-MAX` | `chat-not-in-party-error-max.hex` | 4 | `SMSG_CHAT_NOT_IN_PARTY`, S→C, `0x0299` | Maximum raw u32. |
| `S044-02A9-SC-PLAYER-NOT-FOUND` | `smsg-chat-player-not-found.hex` | 6 | `SMSG_CHAT_PLAYER_NOT_FOUND`, S→C, `0x02A9` | NUL-terminated player name. |
| `S044-02FD-SC-CHAT-RESTRICTED-YELL` | `smsg-chat-restricted.hex` | 1 | `SMSG_CHAT_RESTRICTED`, S→C, `0x02FD` | Raw value 3 maps to native yell-restricted action. |
| `S044-0331-CS-CHAT-FILTERED-ZERO` | `chat-filtered-target-zero.hex` | 8 | `CMSG_CHAT_FILTERED`, C→S, `0x0331` | Full zero target GUID. |
| `S044-0331-CS-CHAT-FILTERED-RAW` | `chat-filtered-target-raw.hex` | 8 | `CMSG_CHAT_FILTERED`, C→S, `0x0331` | Asymmetric full GUID `0x0123456789ABCDEF`. |
| `S044-0331-CS-CHAT-FILTERED-MAX` | `chat-filtered-target-max.hex` | 8 | `CMSG_CHAT_FILTERED`, C→S, `0x0331` | Maximum full GUID. |
| `S044-0332-SC-EXPECTED-SPAM-RECORDS-EMPTY` | `expected-spam-records-empty.hex` | 4 | `SMSG_EXPECTED_SPAM_RECORDS`, S→C, `0x0332` | Zero count and no records. |
| `S044-0332-SC-EXPECTED-SPAM-RECORDS-TWO-RAW` | `expected-spam-records-two-raw.hex` | 10 | `SMSG_EXPECTED_SPAM_RECORDS`, S→C, `0x0332` | Two counted CStrings, including non-UTF-8 byte. |
| `S044-0332-SC-EXPECTED-SPAM-RECORDS-HIGHBIT` | `expected-spam-records-highbit-count.hex` | 4 | `SMSG_EXPECTED_SPAM_RECORDS`, S→C, `0x0332` | High-bit signed-negative count selects no strings. |
| `S044-0332-SC-EXPECTED-SPAM-RECORDS-MAX-COUNT-ERROR` | `expected-spam-records-count-signed-max-no-strings.hex` | 4 | `SMSG_EXPECTED_SPAM_RECORDS`, S→C, `0x0332` | Maximum positive signed count fails feasibility first. |
| `S044-0332-SC-EXPECTED-SPAM-RECORDS-HIGHBIT-MAX` | `expected-spam-records-highbit-max.hex` | 4 | `SMSG_EXPECTED_SPAM_RECORDS`, S→C, `0x0332` | Maximum raw count is signed-negative and selects no strings. |
| `S044-033A-SC-DEFENSE-MESSAGE` | `smsg-defense-message.hex` | 11 | `SMSG_DEFENSE_MESSAGE`, S→C, `0x033A` | Area u32 and u32-sized NUL-terminated message. |
| `S044-033A-SC-DEFENSE-MESSAGE-TRAIL` | `smsg-defense-message-trailing.hex` | 12 | `SMSG_DEFENSE_MESSAGE`, S→C, `0x033A` | Appended byte rejected by complete-body decoder. |
| `S044-033A-SC-DEFENSE-MESSAGE-ZERO-COUNT` | `smsg-defense-message-zero-count.hex` | 8 | `SMSG_DEFENSE_MESSAGE`, S→C, `0x033A` | Zero count cannot include required terminator. |
| `S044-033A-SC-DEFENSE-MESSAGE-NON-NUL-TERMINATOR` | `smsg-defense-message-non-nul-terminator.hex` | 11 | `SMSG_DEFENSE_MESSAGE`, S→C, `0x033A` | Declared final byte is nonzero; typed terminator error. |
| `S044-033A-SC-DEFENSE-MESSAGE-COUNT-EXCEEDS-REMAINDER` | `smsg-defense-message-count-exceeds-remainder.hex` | 11 | `SMSG_DEFENSE_MESSAGE`, S→C, `0x033A` | Declares four bytes with only three available; typed truncation before allocation. |
| `S044-033A-SC-DEFENSE-MESSAGE-COUNT-U32-MAX` | `smsg-defense-message-count-u32-max.hex` | 11 | `SMSG_DEFENSE_MESSAGE`, S→C, `0x033A` | Maximum declared u32 span rejected by checked boundary validation before allocation. |
| `S044-033D-SC-MOTD-TWO-LINES` | `smsg-motd-two-lines.hex` | 9 | `SMSG_MOTD`, S→C, `0x033D` | Positive count and two CStrings. |
| `S044-033D-SC-MOTD-ZERO-LINES` | `smsg-motd-zero-lines.hex` | 4 | `SMSG_MOTD`, S→C, `0x033D` | Zero count and no lines. |
| `S044-033D-SC-MOTD-HIGHBIT-COUNT` | `smsg-motd-negative-count.hex` | 4 | `SMSG_MOTD`, S→C, `0x033D` | Raw `0x80000000` signed-negative count selects no lines. |
| `S044-033D-SC-MOTD-HIGHBIT-MAX-COUNT` | `smsg-motd-negative-max-count.hex` | 4 | `SMSG_MOTD`, S→C, `0x033D` | Distinct raw `0xFFFFFFFF` signed-negative count selects no lines and remains inspectable after decoding. |
| `S044-03B3-SC-GM-MESSAGECHAT-CHANNEL` | `smsg-gm-messagechat-channel.hex` | 48 | `SMSG_GM_MESSAGECHAT`, S→C, `0x03B3` | GM channel route with conditional sender name. |
| `S044-03B3-SC-GM-MESSAGECHAT-MONSTER` | `smsg-gm-messagechat-monster.hex` | 41 | `SMSG_GM_MESSAGECHAT`, S→C, `0x03B3` | Specialized monster route omits default GM name. |
| `S044-03B3-SC-GM-MESSAGECHAT-OTHER` | `smsg-gm-messagechat-other.hex` | 40 | `SMSG_GM_MESSAGECHAT`, S→C, `0x03B3` | Default GM route includes sender name and target GUID. |
| `S044-03B3-SC-GM-FOREIGN-WHISPER` | `smsg-gm-messagechat-foreign-whisper.hex` | 48 | `SMSG_GM_MESSAGECHAT`, S→C, `0x03B3` | Type `0x08`: foreign sender name belongs to route; GM-only sender name absent. |
| `S044-03B3-SC-GM-BATTLEGROUND-24-NAMED` | `smsg-gm-messagechat-battleground-24.hex` | 44 | `SMSG_GM_MESSAGECHAT`, S→C, `0x03B3` | Type `0x24`: target name present; GM-only sender name absent. |
| `S044-03B3-SC-GM-BATTLEGROUND-25-UNNAMED` | `smsg-gm-messagechat-battleground-25.hex` | 35 | `SMSG_GM_MESSAGECHAT`, S→C, `0x03B3` | Type `0x25`: target name absent; GM-only sender name absent. |
| `S044-03B3-SC-GM-BATTLEGROUND-26-NAMED` | `smsg-gm-messagechat-battleground-26.hex` | 44 | `SMSG_GM_MESSAGECHAT`, S→C, `0x03B3` | Type `0x26`: target name present; GM-only sender name absent. |
| `S044-03B3-SC-GM-ACHIEVEMENT-30` | `smsg-gm-messagechat-achievement-30.hex` | 39 | `SMSG_GM_MESSAGECHAT`, S→C, `0x03B3` | Type `0x30`: no GM sender name; achievement u32 follows tag. |
| `S044-03B3-SC-GM-ACHIEVEMENT-31` | `smsg-gm-messagechat-achievement-31.hex` | 39 | `SMSG_GM_MESSAGECHAT`, S→C, `0x03B3` | Type `0x31`: no GM sender name; achievement u32 follows tag. |
| `S044-03B3-SC-GM-MESSAGECHAT-GM-NAME-COUNT-SUFFIX-OVERLAP` | `smsg-gm-messagechat-name-count-overlaps-suffix.hex` | 48 | `SMSG_GM_MESSAGECHAT`, S→C, `0x03B3` | Malformed count 14 fits 27 remaining bytes only if it consumes one byte of the required 14-byte route/message/tag suffix; decoder returns truncation before parsing the name. |
| `S044-03F0-SC-USERLIST-ADD` | `smsg-userlist-add.hex` | 19 | `SMSG_USERLIST_ADD`, S→C, `0x03F0` | GUID, two raw flag octets, raw member count, channel CString. |
| `S044-03F0-SC-USERLIST-ADD-MAX-COUNT` | `smsg-userlist-add-max-count.hex` | 19 | `SMSG_USERLIST_ADD`, S→C, `0x03F0` | Maximum raw member-count word preserved. |
| `S044-03F1-SC-USERLIST-REMOVE` | `smsg-userlist-remove.hex` | 18 | `SMSG_USERLIST_REMOVE`, S→C, `0x03F1` | GUID, raw flag, raw member count, channel CString. |
| `S044-03F1-SC-USERLIST-REMOVE-MAX-COUNT` | `smsg-userlist-remove-max-count.hex` | 18 | `SMSG_USERLIST_REMOVE`, S→C, `0x03F1` | Maximum raw member-count word preserved. |
| `S044-03F2-SC-USERLIST-UPDATE` | `smsg-userlist-update.hex` | 19 | `SMSG_USERLIST_UPDATE`, S→C, `0x03F2` | GUID, two raw flag octets, raw member count, channel CString. |
| `S044-03F2-SC-USERLIST-UPDATE-MAX-COUNT` | `smsg-userlist-update-max-count.hex` | 19 | `SMSG_USERLIST_UPDATE`, S→C, `0x03F2` | Maximum raw member-count word preserved. |

Public tests exercise exact bytes, lengths, truncation, suffix rejection,
conditional routes, raw values, maximum fields, distinct negative MOTD counts,
signed-count branches, malformed
strings/counts, both Battle.net client-send paths, and arbitrary-input decoding. The
two GM-route regressions cover `0x08`, all selectors `0x24..=0x26`, and both
`0x30..=0x31` achievement tails; each of these six fixtures is checked for
independent decode, encode, length, every strict prefix, and trailing-byte
rejection. Native `GetString` boundary tests cover 4096-byte notification,
1024-byte server notice, 305-byte player-name, 100-byte
MOTD-line, and 128-byte user-list/chat-channel wire capacities (all include NUL),
plus the expected-spam 512-byte record capacity. `CMSG_EMOTE` has a
reviewed native sender; native EOF/trailing-byte policy remains unproven for all
body codecs. `SMSG_TEXT_EMOTE` accepts both source-evidenced name count forms;
its strict complete-body boundary is local API policy. The two reviewed
catalog-only rows (`0x032D`, `0x03B2`) have no body fixtures and are not counted
as codec support.
