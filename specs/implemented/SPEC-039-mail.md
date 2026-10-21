# SPEC-039: Mail messages

Status: **implemented; ready for independent review**.

This spec owns 13 build-12340 world opcode slots and 14 directional body
codecs. It covers mail send/result/list, mailbox actions, and both directions of
`MSG_QUERY_NEXT_MAIL_TIME`. Runtime, sockets, session policy, persistence, and
application adapters remain caller-owned.

## Scope and public owners

| Opcode | Direction | Message | Codec |
| --- | --- | --- | --- |
| `0x0238` | C→S | `CMSG_SEND_MAIL` | `mail::CmsgSendMail` |
| `0x0239` | S→C | `SMSG_SEND_MAIL_RESULT` | `mail::SmsgSendMailResult` |
| `0x023A` | C→S | `CMSG_GET_MAIL_LIST` | `mail::CmsgGetMailList` |
| `0x023B` | S→C | `SMSG_MAIL_LIST_RESULT` | `mail::SmsgMailListResult` |
| `0x0245` | C→S | `CMSG_MAIL_TAKE_MONEY` | `mail::CmsgMailTakeMoney` |
| `0x0246` | C→S | `CMSG_MAIL_TAKE_ITEM` | `mail::CmsgMailTakeItem` |
| `0x0247` | C→S | `CMSG_MAIL_MARK_AS_READ` | `mail::CmsgMailMarkAsRead` |
| `0x0248` | C→S | `CMSG_MAIL_RETURN_TO_SENDER` | `mail::CmsgMailReturnToSender` |
| `0x0249` | C→S | `CMSG_MAIL_DELETE` | `mail::CmsgMailDelete` |
| `0x024A` | C→S | `CMSG_MAIL_CREATE_TEXT_ITEM` | `mail::CmsgMailCreateTextItem` |
| `0x0284` | C→S | `MSG_QUERY_NEXT_MAIL_TIME` request | `mail::CmsgQueryNextMailTime` |
| `0x0284` | S→C | `MSG_QUERY_NEXT_MAIL_TIME` response | `mail::SmsgQueryNextMailTime` |
| `0x0285` | S→C | `SMSG_RECEIVED_MAIL` | `mail::SmsgReceivedMail` |
| `0x0297` | S→C | `SMSG_SHOW_MAILBOX` | `mail::SmsgShowMailbox` |

Supporting public wire types: `MailAttachment`, `MailSender`,
`MailSenderIdentity`, `MailRecord`, `MailListAttachment`,
`MailListEnchantment`, `ReceivedMail`, and `MailResultTail`. Errors are exposed
as `MailError`. There are no message codecs for other directions.

## Frozen body contracts

All scalar words are little-endian. These are world-message bodies without
opcode or frame headers.

### Client requests

- `CMSG_SEND_MAIL`: mailbox GUID u64; receiver, subject, body as raw
  NUL-terminated byte strings; stationery u32; package u32; attachment count
  u8; for each attachment, slot u8 then full item GUID u64; money u32; COD u32;
  trailing raw u64; trailing raw u8. Empty strings and zero attachments are
  valid byte shapes. Decoder enforces NUL termination and count feasibility;
  the count's full u8 range remains representable. Stock-client attachment
  availability and send eligibility are not codec rules.
- `CMSG_GET_MAIL_LIST`: mailbox GUID u64.
- `CMSG_MAIL_TAKE_MONEY`: mailbox GUID u64, mail ID u32.
- `CMSG_MAIL_TAKE_ITEM`: mailbox GUID u64, mail ID u32, item low-GUID u32.
- `CMSG_MAIL_MARK_AS_READ`: mailbox GUID u64, mail ID u32.
- `CMSG_MAIL_RETURN_TO_SENDER`: mailbox GUID u64, mail ID u32, original sender
  GUID u64. wowm omits final GUID; native sender and AzerothCore reader prove it.
- `CMSG_MAIL_DELETE`: mailbox GUID u64, mail ID u32, raw final u32. Native
  paths emit multiple values; this is not validated as a mail-template ID.
- `CMSG_MAIL_CREATE_TEXT_ITEM`: mailbox GUID u64, mail ID u32.
- Client `MSG_QUERY_NEXT_MAIL_TIME`: empty body.

### Server result and notification bodies

- `SMSG_SEND_MAIL_RESULT`: mail ID, action, result are raw u32. If result is 1,
  one equipment-error u32 follows, regardless of action. Otherwise item low GUID
  u32 plus count u32 follow only when action is 2 and result is 0 or 21. All
  other raw selector combinations have no native-read tail. This gives 12-,
  16-, or 20-byte shapes.
- `SMSG_MAIL_LIST_RESULT`: real-mail total u32, record count u8, then sequential
  records. Each record is raw declared-size u16, mail ID u32, raw sender-type
  u8 and selected identity (type 0 → GUID u64; types 1–5 → u32; types >5 → no
  identity), then seven u32 words in order: COD, unknown, stationery, money,
  flags, expiration-time bits, mail-template ID. Subject and message are raw
  NUL-terminated strings, followed by attachment count u8. Each attachment is
  exactly 118 bytes: item index u8, low GUID u32, item entry u32, seven
  `(enchant ID u32, duration u32, charges u32)` triples, random-property u32,
  suffix-factor u32, item-count u32, charges u32, maximum durability u32,
  current durability u32, final unknown u8.

  Native reads the record u16 but ignores it. It is preserved raw and is not a
  record delimiter, computed size, or validity check. The body has no outer
  byte-size field: its first u32 is real-mail total, not a size. Record parsing
  advances by the fields and attachment count. Complete body decoding requires
  every field to fit and rejects trailing bytes.
- Server `MSG_QUERY_NEXT_MAIL_TIME`: top f32 bits u32; record count u32; then
  count records, each 24 bytes: sender GUID u64, raw sender-entry u32, raw
  message-type u32, stationery u32, and time f32 bits u32. Native stores only
  its first three records, but wire count is u32 and codec parses all declared
  records without applying that application storage cap.
- `SMSG_RECEIVED_MAIL`: one raw f32 word, represented as exact bits u32.
- `SMSG_SHOW_MAILBOX`: one full mailbox GUID u64.

### Bounds and failure behavior

- Fixed bodies reject truncation and trailing bytes. Variable complete-body
  decoders reject truncation and trailing bytes; NUL strings must terminate in
  the supplied input. `WireCString` retains arbitrary non-NUL bytes without
  imposing UTF-8 policy.
- Every u8/u32 count is converted with checked operations. Attachment widths,
  record minima, `count * width`, total lengths, and allocations are checked
  before reserve or iteration. u8 count maxima (255) are tested; count 256 fails
  construction. The u32 query count is preflighted as `count * 24` against
  remaining bytes before allocation.
- Raw selector words, unknown sender-type values, flags, monetary words, size
  words, and floating-point bit patterns are retained. Codecs do not authorize
  mail actions, resolve recipients, enforce postage/COD, filter mail, or impose
  database/content policy.
- Writers calculate fallible sizes and capacity before output writes. These
  codecs have no coupled crypto state. Errors do not return partial output.

## Native evidence and source findings

Required references inspected at pinned revisions:

- Native build 12340, SHA-256
  `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`;
  reusable transcript `.upstream/native-12340/client-12340.text.disassembly.txt`,
  native handler map `.upstream/native-12340/native-message-handler-map.tsv`,
  cache manifest/commands in `.upstream/native-12340/README.md` and
  `manifest.json`.
- wowdecomp `b1c71b8bd108823bca952f16c6f83a7ad33b9648`, especially
  `WoW/Source/Ui/MailInfo_Scripts.cpp` and `WoW/Source/Ui/MailInfo.cpp`.
- AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`, especially
  `src/server/game/Handlers/MailHandler.cpp`,
  `src/server/game/Entities/Player/Player.cpp`, and
  `src/server/game/Handlers/NPCHandler.cpp`.
- wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`, matching mail/query
  wowm declarations, generated Rust codecs/helpers and available test cases.

Direct native reader/sender function addresses, registration addresses, per-row
field findings, source discrepancies, and trace limits are recorded in the
[review dossier](../../tests/fixtures/spec_039/native-cases.md). Highlights:

- Native sender `Script_SendMail` (`0x00570910`) proves slot-before-GUID and
  u64/u8 suffix; AzerothCore parser corroborates. wow_messages emits reversed
  attachment order and wrong suffix widths.
- Native send-result reader (`0x005717B0`) proves result-specific tails. Both
  wow_messages and AzerothCore produce broader action-2 tails than native reads.
- Native mail-list reader (`0x00571C50`) proves raw sender branches, ignored
  record-size word, sequential fields, and 118-byte attachments. wowm/generated
  omit sender type 1, reject unknown types, reverse enchant words, and use u8
  item count/115-byte records; AzerothCore's wire writer agrees with native
  order/width, while its declared-size formula is four bytes high.
- Native return-to-sender sender includes original sender GUID omitted by wowm;
  AzerothCore reads and skips it. Native delete sender's final u32 varies by
  path and is skipped by AzerothCore.
- Native client query sender emits empty `0x0284`; response handler reads f32,
  u32 count, and raw 24-byte records. wow_messages enum helpers narrow raw
  values; AzerothCore no-mail sentinel is `-DAY` (`0xC7A8C000`).
- Native notification handlers read one f32 for `0x0285` and one GUID for
  `0x0297`; AzerothCore writers corroborate field widths.

Native static instructions establish send/read accesses and registration, not
packet captures, runtime frequency, network framing, or complete-message EOF
policy. Some native handlers stop after selected reads; no unread-suffix
rejection or tolerance is claimed. Repository complete-body decoders reject
trailing bytes. AzerothCore application caps/policy are not copied into native
wire validity.

## Independent fixtures and verification

All literal bodies are synthetic, not captures. The
[fixture dossier](../../tests/fixtures/spec_039/README.md) indexes 28 files by
stable ID, length, direction and expected branch. Public tests are in
`tests/spec_039.rs` and cover independent read/write bytes; all fixed and
conditional layouts; raw selector and float preservation; every strict fixture
prefix; trailing bytes; malformed NUL termination; maximum u8 counts and
maximum-plus-one; count feasibility before allocation; and arbitrary-input
no-panic/re-encode properties for every decoder.

Local checks passed: `cargo +nightly fmt --all --check`,
`cargo clippy --all-targets --all-features -- -D warnings`,
`cargo test --all-features`,
`RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features`, `make check`, and
`cargo test --no-default-features`. Cargo manifest declares no named feature
matrix. Fuzz targets and reproducible fuzz smoke infrastructure are not yet
available; arbitrary-input tests are present, and no fuzz assurance is claimed.
No captured traffic, native execution, hosted CI, or independent review is
claimed.
