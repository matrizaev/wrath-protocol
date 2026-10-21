# SPEC-044 chat and emote fixtures

Independent synthetic body literals for SPEC-071 provisional chat/emote codecs.
They test current codec behavior, not native compatibility. Target is unmodified
WoW 3.3.5a build 12340; no frame or capture claim. Source review:
[`docs/evidence/spec-071-emote-review.md`](../../../docs/evidence/spec-071-emote-review.md).

| Fixture ID | File | Bytes | Message/direction | Literal intent |
| --- | --- | ---: | --- | --- |
| `S044-0095-CS-MESSAGECHAT-SAY` | `messagechat-say.hex` | 14 | `CMSG_MESSAGECHAT`, C→S, `0x0095` | No target field; raw say type/language and NUL-terminated message. |
| `S044-0095-CS-MESSAGECHAT-WHISPER` | `messagechat-whisper.hex` | 15 | `CMSG_MESSAGECHAT`, C→S, `0x0095` | Type 7 selects target CString before message. |
| `S044-0095-CS-MESSAGECHAT-CHANNEL` | `messagechat-channel.hex` | 19 | `CMSG_MESSAGECHAT`, C→S, `0x0095` | Type 17 selects channel CString before message. |
| `S044-0095-CS-MESSAGECHAT-EMPTY-WHISPER` | `messagechat-empty-whisper.hex` | 10 | `CMSG_MESSAGECHAT`, C→S, `0x0095` | Empty target and message preserve both required NUL bytes. |
| `S044-0095-CS-MESSAGECHAT-UNKNOWN-TYPE` | `messagechat-unknown-type.hex` | 11 | `CMSG_MESSAGECHAT`, C→S, `0x0095` | Maximum raw type/language and non-UTF-8 message bytes; no target. |
| `S044-0096-SC-MESSAGECHAT-STANDARD-RAW` | `smsg-messagechat-standard-raw.hex` | 34 | `SMSG_MESSAGECHAT`, S→C, `0x0096` | Unknown raw chat type uses generic target GUID; preserves raw language, flags, text bytes, and tag. |
| `S044-0096-SC-MESSAGECHAT-MONSTER-NAMED` | `smsg-messagechat-monster-named-target.hex` | 52 | `SMSG_MESSAGECHAT`, S→C, `0x0096` | Counted sender and named non-player receiver fields. |
| `S044-0096-SC-MESSAGECHAT-MONSTER-PLAYER` | `smsg-messagechat-monster-player-target-no-name.hex` | 36 | `SMSG_MESSAGECHAT`, S→C, `0x0096` | Monster branch with player target; receiver name omitted. |
| `S044-0096-SC-MESSAGECHAT-MONSTER-PET` | `smsg-messagechat-monster-pet-target-no-name.hex` | 40 | `SMSG_MESSAGECHAT`, S→C, `0x0096` | Native GUID mask omits pet receiver name, matching AzerothCore; wowm `NamedGuid` would include a name for nonzero GUID. |
| `S044-0096-SC-MESSAGECHAT-MONSTER-SPECIAL-GUID` | `smsg-messagechat-monster-special-guid-no-name.hex` | 40 | `SMSG_MESSAGECHAT`, S→C, `0x0096` | Native special high-GUID mask suppresses receiver name; AzerothCore's generic non-player/non-pet predicate would include it. |
| `S044-0096-SC-MESSAGECHAT-FOREIGN-WHISPER` | `smsg-messagechat-foreign-whisper.hex` | 45 | `SMSG_MESSAGECHAT`, S→C, `0x0096` | Counted sender name followed by recipient GUID. |
| `S044-0096-SC-MESSAGECHAT-BATTLEGROUND` | `smsg-messagechat-battleground-pet-target-named.hex` | 44 | `SMSG_MESSAGECHAT`, S→C, `0x0096` | Battleground target GUID and conditional named pet target. |
| `S044-0096-SC-MESSAGECHAT-BATTLEGROUND-PLAYER` | `smsg-messagechat-battleground-player-target-no-name.hex` | 32 | `SMSG_MESSAGECHAT`, S→C, `0x0096` | Battleground branch with player target; receiver name omitted. |
| `S044-0096-SC-MESSAGECHAT-CHANNEL` | `smsg-messagechat-channel-raw-bytes.hex` | 38 | `SMSG_MESSAGECHAT`, S→C, `0x0096` | Channel CString, target GUID, and non-UTF-8 message byte. |
| `S044-0096-SC-MESSAGECHAT-ACHIEVEMENT` | `smsg-messagechat-achievement-tail.hex` | 37 | `SMSG_MESSAGECHAT`, S→C, `0x0096` | Source-selected achievement u32 follows tag; native suffix and remaining parser trace are untraced. |
| `S044-0096-SC-MESSAGECHAT-GUILD-ACHIEVEMENT` | `smsg-messagechat-guild-achievement-tail.hex` | 40 | `SMSG_MESSAGECHAT`, S→C, `0x0096` | Source-selected guild-achievement u32 follows tag; native suffix and remaining parser trace are untraced. |
| `S044-0299-SC-CHAT-NOT-IN-PARTY-ZERO` | `chat-not-in-party-error-zero.hex` | 4 | `SMSG_CHAT_NOT_IN_PARTY`, S→C, `0x0299` | Zero raw error code. |
| `S044-0299-SC-CHAT-NOT-IN-PARTY-RAW` | `chat-not-in-party-error-raw.hex` | 4 | `SMSG_CHAT_NOT_IN_PARTY`, S→C, `0x0299` | Raw reference error code 51 preserved. |
| `S044-0299-SC-CHAT-NOT-IN-PARTY-MAX` | `chat-not-in-party-error-max.hex` | 4 | `SMSG_CHAT_NOT_IN_PARTY`, S→C, `0x0299` | Maximum raw u32. |
| `S044-0331-CS-CHAT-FILTERED-ZERO` | `chat-filtered-target-zero.hex` | 8 | `CMSG_CHAT_FILTERED`, C→S, `0x0331` | Full zero target GUID. |
| `S044-0331-CS-CHAT-FILTERED-RAW` | `chat-filtered-target-raw.hex` | 8 | `CMSG_CHAT_FILTERED`, C→S, `0x0331` | Asymmetric full target GUID `0x0123456789ABCDEF`. |
| `S044-0331-CS-CHAT-FILTERED-MAX` | `chat-filtered-target-max.hex` | 8 | `CMSG_CHAT_FILTERED`, C→S, `0x0331` | Maximum full GUID. |
| `S044-0332-SC-EXPECTED-SPAM-RECORDS-EMPTY` | `expected-spam-records-empty.hex` | 4 | `SMSG_EXPECTED_SPAM_RECORDS`, S→C, `0x0332` | Zero count and empty record list. |
| `S044-0332-SC-EXPECTED-SPAM-RECORDS-TWO-RAW` | `expected-spam-records-two-raw.hex` | 10 | `SMSG_EXPECTED_SPAM_RECORDS`, S→C, `0x0332` | Two counted CStrings, including non-UTF-8 byte. |
| `S044-0332-SC-EXPECTED-SPAM-RECORDS-HIGHBIT` | `expected-spam-records-highbit-count.hex` | 4 | `SMSG_EXPECTED_SPAM_RECORDS`, S→C, `0x0332` | High-bit raw count is signed-negative natively and selects no strings. |
| `S044-0332-SC-EXPECTED-SPAM-RECORDS-MAX-COUNT-ERROR` | `expected-spam-records-count-signed-max-no-strings.hex` | 4 | `SMSG_EXPECTED_SPAM_RECORDS`, S→C, `0x0332` | Maximum positive signed count fails feasibility before allocation. |
| `S044-0332-SC-EXPECTED-SPAM-RECORDS-HIGHBIT-MAX` | `expected-spam-records-highbit-max.hex` | 4 | `SMSG_EXPECTED_SPAM_RECORDS`, S→C, `0x0332` | Maximum raw count is signed-negative and selects no strings. |
| `S044-0102-CS-EMOTE-ZERO` | `emote-zero.hex` | 4 | `CMSG_EMOTE`, C→S, `0x0102` | Zero raw emote ID. |
| `S044-0102-CS-EMOTE-RAW` | `emote-raw.hex` | 4 | `CMSG_EMOTE`, C→S, `0x0102` | Raw emote ID `0x12345678`. |
| `S044-0102-CS-EMOTE-MAX` | `emote-max.hex` | 4 | `CMSG_EMOTE`, C→S, `0x0102` | Maximum raw emote ID. |
| `S044-0103-SC-SERVER-EMOTE-ZERO` | `server-emote-zero.hex` | 12 | `SMSG_EMOTE`, S→C, `0x0103` | Zero raw emote ID and full GUID. |
| `S044-0103-SC-SERVER-EMOTE-RAW` | `server-emote-raw.hex` | 12 | `SMSG_EMOTE`, S→C, `0x0103` | Raw emote ID `0x12345678` and asymmetric full GUID. |
| `S044-0103-SC-SERVER-EMOTE-MAX` | `server-emote-max.hex` | 12 | `SMSG_EMOTE`, S→C, `0x0103` | Maximum raw emote ID and full GUID. |
| `S044-0104-CS-TEXT-EMOTE-ZERO` | `text-emote-zero.hex` | 16 | `CMSG_TEXT_EMOTE`, C→S, `0x0104` | Two zero raw words and zero full GUID. |
| `S044-0104-CS-TEXT-EMOTE-RAW` | `text-emote-raw.hex` | 16 | `CMSG_TEXT_EMOTE`, C→S, `0x0104` | Asymmetric raw words and full GUID `0x0123456789ABCDEF`. |
| `S044-0104-CS-TEXT-EMOTE-MAX` | `text-emote-max.hex` | 16 | `CMSG_TEXT_EMOTE`, C→S, `0x0104` | Maximum raw words and full GUID. |
| `S044-0105-SC-TEXT-EMOTE-CONTENT-COUNT` | `server-text-emote-content-count.hex` | 24 | `SMSG_TEXT_EMOTE`, S→C, `0x0105` | Name count excludes terminal NUL. |
| `S044-0105-SC-TEXT-EMOTE-INCLUSIVE-COUNT` | `server-text-emote-inclusive-count.hex` | 24 | `SMSG_TEXT_EMOTE`, S→C, `0x0105` | Name count includes terminal NUL. |
| `S044-0105-SC-TEXT-EMOTE-EMPTY-CONTENT-COUNT` | `server-text-emote-empty-content-count.hex` | 21 | `SMSG_TEXT_EMOTE`, S→C, `0x0105` | Empty name with content-byte count zero and following NUL. |
| `S044-0105-SC-TEXT-EMOTE-EMPTY-INCLUSIVE-COUNT` | `server-text-emote-empty-inclusive-count.hex` | 21 | `SMSG_TEXT_EMOTE`, S→C, `0x0105` | Empty name with NUL-inclusive count one. |

Public tests check independent exact bytes, field values, lengths, every strict
prefix, trailing bytes, conditional fields, malformed terminators, maximal
counts, native string-cap boundaries, and arbitrary input. Native sender for `CMSG_EMOTE` and native EOF
policies remain unproven. `SMSG_TEXT_EMOTE` supports both count conventions
observed in selected sources; strict complete-body boundaries are codec policy,
not native EOF evidence. `SMSG_MESSAGECHAT` uses independent synthetic body
literals for each selected route, native GUID-mask name condition, and
achievement suffix; target-name count layout follows native/AzerothCore evidence
where wowm `NamedGuid` behavior differs. Achievement suffix follows matching
AzerothCore/wowm evidence where native EOF behavior is unknown.
