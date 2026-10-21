# SPEC-039 mail fixtures

All cases target unmodified build 12340. These are hand-authored synthetic
body bytes, not captures. Read expectations come from the independent literal
bytes and frozen native traces in [`native-cases.md`](native-cases.md); write
expectations use separately constructed public message values. No oracle
encoder generated expected bytes.

| Fixture ID | File | Bytes | Expected branch / observation |
| --- | --- | ---: | --- |
| `S039-0238-CS-SEND-ZERO` | `send-mail-zero-attachments.hex` | 40 | Empty strings, zero attachments, exact 17-byte suffix |
| `S039-0238-CS-SEND-ONE` | `send-mail-one-attachment.hex` | 49 | Slot byte precedes full item GUID; money/COD/u64/u8 suffix |
| `S039-0239-SC-ITEM-OK` | `send-mail-result-item-success.hex` | 20 | Action 2/result 0: item low GUID and count |
| `S039-0239-SC-ITEM-EXPIRED` | `send-mail-result-item-expired.hex` | 20 | Action 2/result 21: item low GUID and count |
| `S039-0239-SC-EQUIP-ACTION-2` | `send-mail-result-equip-error.hex` | 16 | Result 1: equipment-error word |
| `S039-0239-SC-EQUIP-ACTION-0` | `send-mail-result-equip-error-other-action.hex` | 16 | Result 1 tail takes precedence for non-item action |
| `S039-0239-SC-OTHER-ERROR` | `send-mail-result-other-error-no-tail.hex` | 12 | Action 2/result 2: no native tail |
| `S039-0239-SC-SEND-OK` | `send-mail-result-send-success.hex` | 12 | Action 0/result 0: no tail |
| `S039-0239-SC-UNKNOWN-SELECTORS` | `send-mail-result-unknown-selectors-no-tail.hex` | 12 | Unknown raw action/result retained; no tail |
| `S039-023A-CS-GET-LIST` | `get-mail-list.hex` | 8 | Mailbox GUID |
| `S039-023B-SC-EMPTY` | `mail-list-empty.hex` | 5 | Real-mail total and zero record count |
| `S039-023B-SC-MIXED-SENDERS` | `mail-list-mixed-sender-records.hex` | 86 | Two sequential records chain type-1 u32 identity into type-6 no-identity record |
| `S039-023B-SC-PLAYER-TWO-ATTACHMENTS` | `mail-list-normal-two-attachments.hex` | 289 | Player GUID, raw `0xBEEF` declared size, raw float/flags, 2 unequal 118-byte attachments |
| `S039-023B-SC-TYPE-1` | `mail-list-type-one-entry.hex` | 48 | Native type 1 takes one u32 sender identity; exact independently constructed writer |
| `S039-023B-SC-TYPE-5` | `mail-list-type-five-entry.hex` | 47 | Type 5 also takes one u32 identity in native reader |
| `S039-023B-SC-TYPE-6` | `mail-list-unknown-type-six.hex` | 43 | Type above 5 has no identity payload; selector preserved |
| `S039-0245-CS-TAKE-MONEY` | `mail-take-money.hex` | 12 | Mailbox GUID and mail ID |
| `S039-0246-CS-TAKE-ITEM` | `mail-take-item.hex` | 16 | Mailbox GUID, mail ID, item low GUID |
| `S039-0247-CS-MARK-READ` | `mail-mark-as-read.hex` | 12 | Mailbox GUID and mail ID |
| `S039-0248-CS-RETURN` | `mail-return-to-sender.hex` | 20 | Mailbox GUID, mail ID, original sender GUID |
| `S039-0249-CS-DELETE` | `mail-delete.hex` | 16 | Mailbox GUID, mail ID, raw final u32 |
| `S039-024A-CS-CREATE-TEXT` | `mail-create-text-item.hex` | 12 | Mailbox GUID and mail ID |
| `S039-0284-CS-EMPTY-REQUEST` | `query-next-mail-time-client.hex` | 0 | Native client request is empty |
| `S039-0284-SC-NO-UNREAD-MAIL` | `query-next-mail-time-server-no-mail.hex` | 8 | Raw `-86400.0f` sentinel (`0xC7A8C000`), zero records |
| `S039-0284-SC-ONE-RECORD` | `query-next-mail-time-server-one-record.hex` | 32 | One 24-byte sender record and raw float words |
| `S039-0284-SC-UNKNOWN-TYPE` | `query-next-mail-time-server-unknown-selector.hex` | 32 | Unknown raw message-type selector retained |
| `S039-0285-SC-RECEIVED` | `received-mail.hex` | 4 | Native f32 delay bits |
| `S039-0297-SC-SHOW-MAILBOX` | `show-mailbox.hex` | 8 | Full mailbox GUID |

`tests/spec_039.rs` exercises independent reads and separately constructed
writes, exact lengths, each strict truncation point, trailing bytes, sender and
result selector branches, raw unknown values, malformed string termination,
count feasibility and u8 maximum/maximum-plus-one cases. A proptest arbitrary-
input test covers every decoder. Fuzz target/smoke infrastructure remains
unavailable; this dossier does not claim fuzz assurance or native execution.
