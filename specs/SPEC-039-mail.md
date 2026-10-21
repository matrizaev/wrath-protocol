# SPEC-039: Mail messages

Status: unimplemented.

**Planning/evidence status:** source-backed candidate contracts and explicit
blocking research obligations; not a claim of completed compatibility.

Prerequisites: [SPEC-038](implemented/SPEC-038-auctions.md). Numeric implementation order still applies.

## Goal

Cover mail list/send/read/delete/return/item/money/COD/text and next-mail-time payloads.

## Scope

Own the following 13 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x0238` | `CMSG_SEND_MAIL` | C→S | gt-layout |
| `0x0239` | `SMSG_SEND_MAIL_RESULT` | S→C | gt-layout |
| `0x023A` | `CMSG_GET_MAIL_LIST` | C→S | gt-layout |
| `0x023B` | `SMSG_MAIL_LIST_RESULT` | S→C | gt-layout |
| `0x0245` | `CMSG_MAIL_TAKE_MONEY` | C→S | gt-layout |
| `0x0246` | `CMSG_MAIL_TAKE_ITEM` | C→S | gt-layout |
| `0x0247` | `CMSG_MAIL_MARK_AS_READ` | C→S | gt-layout |
| `0x0248` | `CMSG_MAIL_RETURN_TO_SENDER` | C→S | gt-layout |
| `0x0249` | `CMSG_MAIL_DELETE` | C→S | gt-layout |
| `0x024A` | `CMSG_MAIL_CREATE_TEXT_ITEM` | C→S | gt-layout |
| `0x0284` | `MSG_QUERY_NEXT_MAIL_TIME` | C↔S | gt-layout; MSG review |
| `0x0285` | `SMSG_RECEIVED_MAIL` | S→C | gt-layout |
| `0x0297` | `SMSG_SHOW_MAILBOX` | S→C | gt-layout |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Mail list envelopes have both byte-size and record counts; each record has a bounded size, sender-type-selected identity, subject/body metadata, attachments, money/COD/flags and timing fields.
- Client send-mail attachments pair bag-slot metadata with full item GUIDs. Server action result tails depend on operation/result, not merely whether an attachment exists.
- Preserve mail IDs, raw flags, monetary words and floating time bits. No recipient resolution, postage, delivery scheduling, mailbox range or COD authorization.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Freeze mail lists with different sender types and several attachments; independently verify outer size and each mail record size exclusion.
- Test send-mail attachment count limits, every action-result tail, next-mail-time special sentinel and empty list.
- Reject records crossing declared mail/outer boundaries, unterminated subjects and inconsistent attachment counts without allocating by untrusted size.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `src/server/game/Handlers/MailHandler.cpp`

Before implementation, inspect matching source declarations, Rust codecs/manual
helpers and tests plus AzerothCore readers/writers; freeze reviewed field
tables and independent expected bytes. Resolve every blocker and native-build
discrepancy. Do not declare coverage from round trips or opaque forwarding.
Run all project quality gates, update coverage/fixture statuses, then move only
this completed active spec to `implemented/`.

## Source-layout candidate appendix

Field order below is a research baseline, not an unchecked adoption of oracle
behavior. Scalars are little-endian unless framing/field evidence says
otherwise. `mask predicate` retains the source selector names; review whether
it tests any/all bits and its branch precedence. Optional tails and self-size
coverage require field-specific review. Specialized types and nested records
are indexed in [WIRE-TYPES.md](WIRE-TYPES.md). Source constants/ranges are
observations, not automatically valid input restrictions.

### `CMSG_SEND_MAIL` (C→S declaration)

Definition: `wow_message_parser/wowm/world/mail/cmsg_send_mail.wowm:28–47`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
mailbox: Guid<u64>
receiver: CString<NUL>
subject: CString<NUL>
body: CString<NUL>
unknown1: u32
unknown2: u32
amount_of_items: u8; count/length for items
items: MailItem[amount_of_items]
money: Gold
cash_on_delivery_amount: u32
unknown3: u32
unknown4: u32
```

### `SMSG_SEND_MAIL_RESULT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/mail/smsg_send_mail_result.wowm:51–71`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_send_mail_result.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
mail_id: u32
action: MailAction<u32; numeric catalog>
if selector(action; ITEM_TAKEN):
    result: MailResult<u32; numeric catalog>
    if selector(result; ERR_EQUIP_ERROR):
        equip_error: u32
    else if selector(result; OK, ERR_CANNOT_SEND_TO_SELF, ERR_NOT_ENOUGH_MONEY, ERR_RECIPIENT_NOT_FOUND, ERR_NOT_YOUR_TEAM, ERR_INTERNAL_ERROR, ERR_DISABLED_FOR_TRIAL_ACC, ERR_RECIPIENT_CAP_REACHED, ERR_CANT_SEND_WRAPPED_COD, ERR_MAIL_AND_CHAT_SUSPENDED, ERR_TOO_MANY_ATTACHMENTS, ERR_MAIL_ATTACHMENT_INVALID, ERR_ITEM_HAS_EXPIRED):
        item: Item
        item_count: u32
else if selector(action; SEND, MONEY_TAKEN, RETURNED_TO_SENDER, DELETED, MADE_PERMANENT):
    result2: MailResultTwo<u32; numeric catalog>
    if selector(result2; ERR_EQUIP_ERROR):
        equip_error2: u32
```

### `CMSG_GET_MAIL_LIST` (C→S declaration)

Definition: `wow_message_parser/wowm/world/mail/cmsg_get_mail_list.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
mailbox: Guid<u64>
```

### `SMSG_MAIL_LIST_RESULT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/mail/smsg_mail_list_result.wowm:167–174`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_mail_list_result.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
real_mail_amount: u32
amount_of_mails: u8; count/length for mails
mails: Mail[amount_of_mails]
```

### `CMSG_MAIL_TAKE_MONEY` (C→S declaration)

Definition: `wow_message_parser/wowm/world/mail/cmsg_mail_take_money.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
mailbox: Guid<u64>
mail_id: u32
```

### `CMSG_MAIL_TAKE_ITEM` (C→S declaration)

Definition: `wow_message_parser/wowm/world/mail/cmsg_mail_take_item.wowm:8–14`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
mailbox: Guid<u64>
mail_id: u32
item: Item
```

### `CMSG_MAIL_MARK_AS_READ` (C→S declaration)

Definition: `wow_message_parser/wowm/world/mail/cmsg_mail_mark_as_read.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
mailbox: Guid<u64>
mail_id: u32
```

### `CMSG_MAIL_RETURN_TO_SENDER` (C→S declaration)

Definition: `wow_message_parser/wowm/world/mail/cmsg_mail_return_to_sender.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
mailbox_id: Guid<u64>
mail_id: u32
```

### `CMSG_MAIL_DELETE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/mail/cmsg_mail_delete.wowm:8–14`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
mailbox_id: Guid<u64>
mail_id: u32
mail_template_id: u32
```

### `CMSG_MAIL_CREATE_TEXT_ITEM` (C→S declaration)

Definition: `wow_message_parser/wowm/world/mail/cmsg_mail_create_text_item.wowm:10–15`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_mail_create_text_item.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
mailbox: Guid<u64>
mail_id: u32
```

### `MSG_QUERY_NEXT_MAIL_TIME_Client` (C→S declaration)

Definition: `wow_message_parser/wowm/world/queries/msg_query_next_mail_time_client.wowm:2–4`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 1; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `MSG_QUERY_NEXT_MAIL_TIME_Server` (S→C declaration)

Definition: `wow_message_parser/wowm/world/queries/msg_query_next_mail_time_server.wowm:37–43`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
float: u32
amount_of_mails: u32; count/length for mails
mails: ReceivedMail[amount_of_mails]
```

### `SMSG_RECEIVED_MAIL` (S→C declaration)

Definition: `wow_message_parser/wowm/world/mail/smsg_received_mail.wowm:4–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
unknown1: u32
```

### `SMSG_SHOW_MAILBOX` (S→C declaration)

Definition: `wow_message_parser/wowm/world/mail/smsg_show_mailbox.wowm:1–5`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_show_mailbox.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
```
