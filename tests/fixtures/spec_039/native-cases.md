# SPEC-039 native/source review

## Pinned evidence

- Target native image: WoW 3.3.5a build 12340, SHA-256
  `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.
- Reusable native artifact: `.upstream/native-12340/client-12340.text.disassembly.txt`;
  extraction identity/commands/checksums: `.upstream/native-12340/README.md`
  and `manifest.json`. Registration trace index:
  `.upstream/native-12340/native-message-handler-map.tsv`.
- wowdecomp reconstruction:
  `b1c71b8bd108823bca952f16c6f83a7ad33b9648`.
- AzerothCore:
  `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
- wow_messages:
  `c649e09477528a36472f8c05baff60c0fc7db4d6`.

Native instructions control direction and body layout. Reconstructed C++ is a
locator and corroboration, not proof by itself. AzerothCore and wow_messages
are comparison sources, not native validity policy.

## Native direction and body traces

Addresses below are absolute virtual addresses in the pinned native disassembly.
The handler-registration addresses directly pair incoming opcodes with client
readers; send functions directly construct corresponding client-to-server
messages. The reusable binary transcript contains the full instruction bodies.

| Opcode / direction | Native trace | Body proven by instructions |
| --- | --- | --- |
| `0x0238` C→S | `Script_SendMail`, `0x00570910–0x00570BC6`; opcode write at `0x00570AB9` | Full mailbox GUID; receiver/subject/body NUL strings; stationery/package u32; attachment count u8; repeated slot u8 then full item GUID; money/COD u32; suffix u64 then u8. |
| `0x0239` S→C | registration `0x00572384` → `CGMailInfo__OnMailCommandResult`, `0x005717B0–0x005719AA` | Three u32 prefix words. Result `1` reads one u32 equipment error. Otherwise action `2` with result `0` or `21` reads two u32 item words. Other pairs read no tail. |
| `0x023A` C→S | `Script_CheckInbox`, `0x0056E440`, opcode at `0x0056E49E`; alternate `CGMailInfo__Complain`, `0x0056FAF0`, opcode at `0x0056FC32` | Both construct `0x023A` and write one full mailbox GUID; body is 8 bytes. |
| `0x023B` S→C | registration `0x00572395` → `CGMailInfo__OnMailListResult`, `0x00571C50–0x00572207` | u32 real-mail total, u8 record count; sequential records. Each reads u16 size, u32 ID, u8 sender type; type 0 reads GUID, types 1–5 read u32, types >5 read no identity. Then seven u32 words, two NUL strings, u8 attachment count, and fixed attachment records. Size is read but never consulted as delimiter or validity check. |
| `0x0245` C→S | `CGMailInfo__AutoLoot`, `0x00570410–0x005704C4` (also `Script_TakeInboxMoney`, `0x0056EDF0`); opcode at `0x00570442` | Opcode, mailbox GUID and mail ID u32; body is 12 bytes. |
| `0x0246` C→S | `CGMailInfo__ProcessAutoLootAttachments`, `0x00570270–0x00570404`; opcode at `0x00570311` | Opcode, mailbox GUID, mail ID u32, item low-GUID u32; body is 16 bytes. |
| `0x0247` C→S | `CGMailInfo__MarkAsRead`, `0x0056FE30–0x0056FF68`; opcode at `0x0056FE63` | Opcode, mailbox GUID and mail ID u32; body is 12 bytes. |
| `0x0248` C→S | `Script_ReturnInboxItem`, `0x0056F000–0x0056F13F`, opcode at `0x0056F0D8`; mail-list follow-up at `0x00572034` | Opcode, mailbox GUID, mail ID u32, original sender GUID; body is 20 bytes. |
| `0x0249` C→S | `Script_DeleteInboxItem`, `0x0056F140–0x0056F27F`, opcode at `0x0056F213`; `CGMailInfo__RemoveMoney`, `0x0056F770`, opcode at `0x0056F817`; `CGMailInfo__RemoveItem`, `0x0056F8D0`, opcode at `0x0056F9C8`; mail-list follow-up at `0x00571FC6` | Opcode, mailbox GUID, mail ID u32, final raw u32. Native paths vary final values 0–3; no value validation belongs in codec. |
| `0x024A` C→S | `Script_TakeInboxTextItem`, `0x0056EEF0–0x0056EFFF`; opcode at `0x0056EFAA` | Opcode, mailbox GUID and mail ID u32; body is 12 bytes. |
| `0x0284` C→S | `CGMailInfo__QueryNextMailTime`, `0x0056FF70–0x0056FFE8`; opcode at `0x0056FF79` | Client constructs datastore, writes opcode, finalizes; no body writes. Empty request. |
| `0x0284` S→C | registration `0x005723A6` → `CGMailInfo__OnQueryNextMailTimeResult`, `0x0056DAF0–0x0056DBC0` | f32 word, u32 record count; each record is GUID, sender-entry u32, message-type u32, stationery u32, time f32. Handler stores at most first three records; no native EOF policy is established. |
| `0x0285` S→C | registration `0x005723B7` → `CGMailInfo__OnReceivedMail`, `0x00571A10–0x00571A38` | One f32 delay word; body is 4 bytes. |
| `0x0297` S→C | registration `0x005723C8` → `CGMailInfo__OnPostmasterActivate`, `0x0056DBC0–0x0056DC18` | One full mailbox GUID; body is 8 bytes. |

The registration map plus these direct traces establish the thirteen opcode
slots and fourteen implemented message/direction bodies. For `0x023B`, the
native sequential parse establishes record fields, not independent record
boundaries: the u16 size value is ignored. The body has no enclosing byte-size
word; its first word is real-mail total, followed by the u8 record count.

For each mail-list attachment the native reader consumes item index u8, low GUID
u32, entry u32, seven triples of `(enchant ID u32, duration u32, charges u32)`,
then six u32 words (random property, suffix factor, count, charges, maximum
 durability, current durability), then unknown u8: exactly 118 bytes. Native count
loop consumes every declared attachment; its application maps only selected
indices into fixed storage. Codec preserves raw indices and all records.

The send-mail sender loop has 16 candidate slots, while native item-insertion
helpers accept only indices 0–11. This establishes stock UI availability of at
most 12 attachments, not a wire-width restriction: the body count is u8, so the
codec preserves all representable counts and leaves eligibility to callers.
Likewise, the next-mail-time client handler only stores three records; codec
parses the declared u32 count and does not impose that application storage cap.

### Exhaustive raw opcode-literal review

Focused name/transport searches were supplemented with all-instruction
cross-reference queries for every owned opcode. Reproduce each row from the
repository root with
`python3 .upstream/native-12340/extract-message-evidence.py <opcode-name> --all-literals`;
this queries existing cached indexes and full `.text` disassembly without
re-disassembly or client execution. The thirteen reports contain 121 raw
immediate hits total. Raw hits, function-name overlaps, and nearby
`ClientServices::Send` calls are navigation only: endpoint attribution below
requires reviewed datastore construction/registration control flow. Exact
false-positive instruction addresses are listed so each query's unrelated
numeric matches remain auditable.

| Opcode | Hits | Native endpoint / registration hits | Reviewed non-wire literal hits |
| --- | ---: | --- | --- |
| `0x0238` | 8 | `0x00570AB9`, `Script_SendMail` opcode argument | `0x004067F3` stack adjustment; `0x0056B4F4` commentator path; `0x005AFC12` equipment-manager path; `0x00614338` comparison; `0x006B71C7`, `0x006B7811` friend-list paths; `0x008E6DFD` assert/diagnostic path |
| `0x0239` | 6 | `0x005716D9` shutdown removal and `0x0057237F` initialization registration for handler at `0x005717B0` | `0x00528403` enter-world; `0x006B63EB`, `0x006B782A` friend-list paths; `0x0073F279` unit-flag path |
| `0x023A` | 8 | `0x0056E49E` `Script_CheckInbox`; `0x0056FC32` `CGMailInfo__Complain` (both are packet construction) | `0x0052FB9B` barber UI; `0x005AC23B` helper/diagnostic arguments; `0x005D7533` container slots; `0x006AFCB1` file-lock path; `0x006B784A` friend-list path; `0x0075AFDF` vehicle-camera path |
| `0x023B` | 11 | `0x005716F5` shutdown removal and `0x00572390` initialization registration for handler at `0x00571C50` | `0x0052EA05` barber UI; `0x005DD7E2` tradeskill path; `0x007261DA` comparison; `0x008F435A` linked-list setup; `0x009CECA1`, `0x009CECC1`, `0x009CECE1`, `0x009CED01`, `0x009CED21` helper/resource arguments |
| `0x0245` | 4 | `0x0056EE92` `Script_TakeInboxMoney`; `0x00570442` `CGMailInfo__AutoLoot` | `0x00576A77` dance UI; `0x005B797B` helper/notification argument |
| `0x0246` | 10 | `0x00570311` `CGMailInfo__ProcessAutoLootAttachments`; `0x005712D6` `Script_TakeInboxItem` | `0x004E1586` character-creation path; `0x00576A61` dance UI; `0x005AC286` helper/diagnostic arguments; `0x005B99C6`, `0x005BBDAB`, `0x005BBF84`, `0x005BC097`, `0x005BC823` calendar UI |
| `0x0247` | 19 | `0x0056FE63` `CGMailInfo__MarkAsRead` | `0x00439AC5`, `0x005B7E34` helper arguments; `0x00576A4B` dance UI; `0x005B9919`, `0x005B99D7`, `0x005BAC94`, `0x005BAE44`, `0x005BBDBC`, `0x005BBF95`, `0x005BC0A8`, `0x005BC59B`, `0x005BC692`, `0x005BC782`, `0x005BC834`, `0x005BCBE0`, `0x005BE2AD`, `0x005C403E` calendar/UI helper paths; `0x007546FF` bitmask operation |
| `0x0248` | 22 | `0x0056F0D8` `Script_ReturnInboxItem`; `0x00572034` mail-list return-message construction | `0x00461E13`, `0x0048136E`, `0x004E4B33`, `0x00832F0A`, `0x00833B99`, `0x00833BA3`, `0x009AF9D1`, `0x009AFD0E`, `0x009AFE14`, `0x009B0BDE`, `0x009B0C2E`, `0x009B0C8F`, `0x009B134D`, `0x009B289F` arithmetic/object-size uses; `0x0057018D` mail UI error argument; `0x005853D5` merchant UI; `0x0074C5D1`, `0x0074C5E4` vehicle UI; `0x008E9A9F` object value; `0x00981560` particle-emitter path |
| `0x0249` | 8 | `0x0056F213` `Script_DeleteInboxItem`; `0x0056F817` `CGMailInfo__RemoveMoney`; `0x0056F9C8` `CGMailInfo__RemoveItem`; `0x00571FC6` mail-list delete-message construction | `0x0057190C` result/UI selection; `0x005FA99E`, `0x0073F2B9` vehicle/unit paths; `0x007EB1DC` helper/diagnostic arguments |
| `0x024A` | 6 | `0x0056EFAA` `Script_TakeInboxTextItem` | `0x00466D69` arithmetic; `0x00571913` result/UI selection; `0x005AC2AD` helper/diagnostic arguments; `0x0074C609`, `0x0074C61A` vehicle UI |
| `0x0284` | 7 | `0x0056FF79` `CGMailInfo__QueryNextMailTime`; `0x005716FF` shutdown removal and `0x005723A1` initialization registration for handler at `0x0056DAF0` | `0x00495EEB` stored value; `0x0054B65E` battlefield UI; `0x006CC090` group-command path; `0x00861AD3` stack adjustment |
| `0x0285` | 5 | `0x00571709` shutdown removal and `0x005723B2` initialization registration for handler at `0x00571A10` | `0x005499A9` battlefield path; `0x005AD962` equipment-manager bit test; `0x006CC0A6` group-command path |
| `0x0297` | 7 | `0x00571713` shutdown removal and `0x005723C3` initialization registration for handler at `0x0056DBC0` | `0x0052C92A` party path; `0x0054DBBC`, `0x00556CEA` battlefield/LFG helpers; `0x0055BE4F` LFG path; `0x005E7628` quest-POI handler |

The apparent cross-message hits in UI, calendar, battlefield, LFG, and quest
functions were checked against their surrounding instructions: they pass the
same integer to UI/resource/error helpers or use it in comparisons, arithmetic,
or object bookkeeping; they do not construct one of these mail datastore
messages or register another handler. The `0x0056FC32` complain path and
`0x00571FC6` mail-list follow-up were traced as real packet construction, not
misattributed because a nearby send call happened in the same function. In particular, nearby `Send` calls in
calendar and other UI functions do not make their later `0x0247` literals
packet opcodes; the literal is passed to the separate `0x0081B530` helper.
No additional mail endpoint or second handler for these values was established.

## Pinned-source comparison and controlling corrections

### Per-message pinned-source locators

Pinned paths are checkout-relative. wowm paths below are under
`wow_message_parser/wowm/world/`; generated Rust paths are under
`wow_world_messages/src/world/`. Repeated revisions and comparison findings are
recorded above and in the relevant sections below.

| Message / direction | wowm and generated codec/helper | AzerothCore reader/writer | wowdecomp locator |
| --- | --- | --- | --- |
| `CMSG_SEND_MAIL` C→S | `mail/cmsg_send_mail.wowm`; `shared/cmsg_send_mail_tbc_wrath.rs`, `shared/mail_item_tbc_wrath.rs` | `MailHandler.cpp::HandleSendMail` line 65 | `Ui/MailInfo_Scripts.cpp::Script_SendMail` `0x00570910` |
| `SMSG_SEND_MAIL_RESULT` S→C | `mail/smsg_send_mail_result.wowm`; `wrath/smsg_send_mail_result.rs` | `Entities/Player/Player.cpp::SendMailResult` line 2958 | `Ui/MailInfo.cpp::CGMailInfo__OnMailCommandResult` `0x005717B0` |
| `CMSG_GET_MAIL_LIST` C→S | `mail/cmsg_get_mail_list.wowm`; `shared/cmsg_get_mail_list_vanilla_tbc_wrath.rs` | `MailHandler.cpp::HandleGetMailList` line 676 | `Ui/MailInfo_Scripts.cpp::Script_CheckInbox` `0x0056E440`; `Ui/MailInfo.cpp::CGMailInfo__Complain` `0x0056FAF0` |
| `SMSG_MAIL_LIST_RESULT` S→C | `mail/smsg_mail_list_result.wowm`, `mail/mail.wowm`; `wrath/smsg_mail_list_result.rs`, `wrath/mail_list_item.rs`, `shared/mail_list_item_enchant_tbc_wrath.rs` | `MailHandler.cpp::HandleGetMailList` writer from line 689 | `Ui/MailInfo.cpp::CGMailInfo__OnMailListResult` `0x00571C50` |
| `CMSG_MAIL_TAKE_MONEY` C→S | `mail/cmsg_mail_take_money.wowm`; `shared/cmsg_mail_take_money_vanilla_tbc_wrath.rs` | `MailHandler.cpp::HandleMailTakeMoney` line 631 | `Ui/MailInfo_Scripts.cpp::Script_TakeInboxMoney` `0x0056EDF0`; packet call path also reviewed |
| `CMSG_MAIL_TAKE_ITEM` C→S | `mail/cmsg_mail_take_item.wowm`; `shared/cmsg_mail_take_item_tbc_wrath.rs` | `MailHandler.cpp::HandleMailTakeItem` line 517 | `Ui/MailInfo_Scripts.cpp::Script_TakeInboxItem` `0x005711C0`; `Ui/MailInfo.cpp::CGMailInfo__ProcessAutoLootAttachments` `0x00570270` |
| `CMSG_MAIL_MARK_AS_READ` C→S | `mail/cmsg_mail_mark_as_read.wowm`; `shared/cmsg_mail_mark_as_read_vanilla_tbc_wrath.rs` | `MailHandler.cpp::HandleMailMarkAsRead` line 383 | `Ui/MailInfo.cpp::CGMailInfo__MarkAsRead` `0x0056FE30` |
| `CMSG_MAIL_RETURN_TO_SENDER` C→S | `mail/cmsg_mail_return_to_sender.wowm`; `shared/cmsg_mail_return_to_sender_vanilla_tbc_wrath.rs` | `MailHandler.cpp::HandleMailReturnToSender` line 436 | `Ui/MailInfo_Scripts.cpp::Script_ReturnInboxItem` `0x0056F000` |
| `CMSG_MAIL_DELETE` C→S | `mail/cmsg_mail_delete.wowm`; `shared/cmsg_mail_delete_tbc_wrath.rs` | `MailHandler.cpp::HandleMailDelete` line 406 | `Ui/MailInfo_Scripts.cpp::Script_DeleteInboxItem` `0x0056F140`; other delete paths reviewed in `MailInfo.cpp` |
| `CMSG_MAIL_CREATE_TEXT_ITEM` C→S | `mail/cmsg_mail_create_text_item.wowm`; `wrath/cmsg_mail_create_text_item.rs` | `MailHandler.cpp::HandleMailCreateTextItem` line 804 | `Ui/MailInfo_Scripts.cpp::Script_TakeInboxTextItem` `0x0056EEF0` |
| Client `MSG_QUERY_NEXT_MAIL_TIME` C→S | `queries/msg_query_next_mail_time_client.wowm`; `shared/msg_query_next_mail_time_client_vanilla_tbc_wrath.rs` | `MailHandler.cpp::HandleQueryNextMailTime` line 871 | `Ui/MailInfo.cpp::CGMailInfo__QueryNextMailTime` `0x0056FF70` |
| Server `MSG_QUERY_NEXT_MAIL_TIME` S→C | `queries/msg_query_next_mail_time_server.wowm`; `shared/msg_query_next_mail_time_server_tbc_wrath.rs` | Same handler's response writer, line 871 | `Ui/MailInfo.cpp::CGMailInfo__OnQueryNextMailTimeResult` `0x0056DAF0` |
| `SMSG_RECEIVED_MAIL` S→C | `mail/smsg_received_mail.wowm`; `shared/smsg_received_mail_vanilla_tbc_wrath.rs`, `shared/received_mail_tbc_wrath.rs` | `Entities/Player/Player.cpp::SendNewMail` line 2975 (`SMSG_RECEIVED_MAIL` write at 2977) | `Ui/MailInfo.cpp::CGMailInfo__OnReceivedMail` `0x00571A10` |
| `SMSG_SHOW_MAILBOX` S→C | `mail/smsg_show_mailbox.wowm`; `wrath/smsg_show_mailbox.rs` | `NPCHandler.cpp::SendShowMailBox` line 74 | `Ui/MailInfo.cpp::CGMailInfo__OnPostmasterActivate` `0x0056DBC0` |

All listed wowm declarations, generated helpers/codecs and available tests were
examined at the pinned wow_messages revision. Generated enums, size helpers,
and implementation-specific validation are not promoted to wire rules where
native instructions disagree. All listed AzerothCore handlers/writers were
examined at its pinned revision; gameplay checks and server limits are excluded
from codec validity. All listed wowdecomp functions were inspected as locators
and reconstruction; native disassembly remains controlling.

### Send request and fixed client requests

- wow_messages `cmsg_send_mail.wowm` / generated
  `shared/cmsg_send_mail_tbc_wrath.rs` models each attachment as full item GUID
  then slot byte, opposite native instruction order (slot then GUID). Its
  generated tail uses two u32 fields; native writes u64 then u8. AzerothCore
  `MailHandler.cpp::HandleSendMail` reads slot then full GUID, then money/COD,
  u64 `unk3`, and u8 `unk4`, corroborating native. Native writes stationery and
  package words in the order represented by this codec. The generated codec's
  UTF-8 `String` conversion and `36..=3105` body-size check are not native wire
  constraints.
- `CMSG_GET_MAIL_LIST`, take-money, take-item, mark-read, create-text-item, and
  delete field widths/order match the pinned AzerothCore readers and/or
  wow_messages declarations. `CMSG_MAIL_TAKE_ITEM` ends in low-GUID u32.
- wowm `CMSG_MAIL_RETURN_TO_SENDER` declares only GUID plus mail ID. Native
  client appends original sender full GUID; AzerothCore
  `HandleMailReturnToSender` reads and skips this u64 at `MailHandler.cpp:442`.
  Keep the native 20-byte body.
- wowm calls the last `CMSG_MAIL_DELETE` word `mail_template_id`. Native
  send paths use raw values 0–3 for distinct deletion/removal paths;
  AzerothCore reads and skips the word. API exposes `raw_parameter`, not a
  validated mail-template concept.

### Send result

- Native result reader branch is keyed first by `result == 1`, independent of
  action; otherwise item words are read only for action 2 and results 0 or 21.
  This also proves unknown action/result words remain raw and can select no tail.
- Pinned wowm/generated `SMSG_SEND_MAIL_RESULT` models enums and gives action 2
  an item tail for every non-equipment result. AzerothCore
  `Player::SendMailResult` writes an action-2 item tail for every result except
  equipment error. Both disagree with the native read path. Native trace
  controls the codec's tail table; complete-body decoding rejects any extra
  bytes. Unread-suffix/frame-completion behavior is not claimed.

### Mail-list result

- Native and AzerothCore agree on u32 real-mail total + u8 number of records;
  there is no outer byte-size field. wowm v3 agrees on these envelope fields.
- Native sender selector is raw: zero → GUID; 1–5 → u32; greater than 5 → no
  identity bytes. AzerothCore emits calendar type 1 with u32 sender. wowm's
  `MailType` enum omits type 1 and unknown values, and models type 5 as `Item`;
  preserve native raw selector and its actual u32 identity width.
- wowm/generated attachment declares enchant triples in
  `(charges,duration,enchant ID)` order and item amount as u8. Native
  `0x571E23–0x571F32` reads `(enchant ID,duration,charges)` and a u32 item
  count; AzerothCore `MailHandler.cpp` writer agrees. Native/AzerothCore
  attachment width is 118, while generated `MailListItem::size` assumes 115.
- Native reads, then ignores, per-record u16 size. wow_messages writes a
  computed record size minus two; AzerothCore's `next_mail_size` formula is
  four bytes larger than its emitted record. No source size formula controls
  this codec: raw u16 is preserved and never used as a boundary.
- Native string reads are NUL-terminated; no wire length prefix exists. Client
  destination-buffer truncation and AzerothCore gameplay/content filters do not
  narrow codec-valid bytes.

### Shared query, notification, and mailbox activation

- wow_messages client query declaration is empty and has an old-version empty
  test; native `QueryNextMailTime` directly establishes the empty 3.3.5a
  request. Its server declaration has u32 count and 24-byte records. Native
  reads the top word as f32 and all record fields as primitive/raw u32s;
  generated `AuctionHouse` and `MailMessageType` enums would reject unknown
  words and are not adopted.
- AzerothCore query writer emits f32 zero/count zero with unread mail, otherwise
  f32 `-DAY` (`0xC7A8C000`)/count zero when none; located writer emits at most
  two unique senders. Native handler stores at most three records and ignores
  the rest after its third. These are observed source/application behaviors,
  not u32 count or selector validation rules.
- wow_messages and AzerothCore represent `SMSG_RECEIVED_MAIL` as a raw u32;
  native reads f32. The four wire bytes coincide, so API exposes raw f32 bits.
  AzerothCore's zero u32 sender output is not evidence of a different width.
- Native and pinned AzerothCore/wow_messages agree on `SMSG_SHOW_MAILBOX` full
  GUID body.

## Static-evidence limits and fixtures

Native instructions establish static send/read accesses and handler registration.
They do not establish packet captures, network framing, runtime sender
frequency, full-message EOF policy, or whether unread suffix bytes are rejected
outside the traced handler. The codecs implement repository complete-body
semantics (reject trailing bytes); no capture, client execution, or hosted CI is
claimed. AzerothCore acceptance/authorization, its limits, and its content rules
are excluded from wire validity.

Independent expected bodies and public regressions are indexed once in
[`README.md`](README.md). `mail-list-mixed-sender-records.hex` concatenates two
manually specified record literals under one two-record envelope to exercise
sequential type-1/type-6 sender-width transitions. Cases cover every body
direction, fixed and conditional layouts, all strict fixture prefixes, trailing
bytes, malformed strings, raw unknown values, maximum u8 counts,
maximum-plus-one construction, nested count feasibility, raw float sentinels
and separate read/write evidence.
