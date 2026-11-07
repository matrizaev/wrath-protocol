//! SPEC-039 mail-message exact-byte, validation, and arbitrary-input regressions.

use wrath_protocol::types::{Guid, WireCString};
use wrath_protocol::world::messages::mail::{
    CmsgGetMailList, CmsgMailCreateTextItem, CmsgMailDelete, CmsgMailMarkAsRead,
    CmsgMailReturnToSender, CmsgMailTakeItem, CmsgMailTakeMoney, CmsgQueryNextMailTime,
    CmsgSendMail, MailAttachment, MailError, MailListAttachment, MailListEnchantment, MailRecord,
    MailResultTail, MailSender, MailSenderIdentity, ReceivedMail, SmsgMailListResult,
    SmsgQueryNextMailTime, SmsgReceivedMail, SmsgSendMailResult, SmsgShowMailbox,
};
use wrath_protocol::world::opcode::{
    ClientOpcode, ServerOpcode, resolve_client_opcode, resolve_server_opcode,
};

#[expect(
    clippy::expect_used,
    reason = "checked-in test fixtures contain valid hex octets"
)]
fn hex_bytes(source: &str) -> Vec<u8> {
    source
        .split_whitespace()
        .map(|pair| u8::from_str_radix(pair, 16).expect("fixture token must be one byte"))
        .collect()
}

#[expect(
    clippy::expect_used,
    reason = "test strings are known-valid wire strings"
)]
fn wire_string(value: &[u8]) -> WireCString {
    WireCString::try_from_bytes(value).expect("test string must be a valid wire string")
}

#[expect(
    clippy::expect_used,
    reason = "prefix lengths are bounded by fixture length"
)]
fn assert_truncations_rejected<T, E: std::fmt::Debug>(
    bytes: &[u8],
    mut decode: impl FnMut(&[u8]) -> Result<T, E>,
) {
    for length in 0..bytes.len() {
        let prefix = bytes.get(..length).expect("prefix must be in bounds");
        assert!(decode(prefix).is_err(), "accepted truncation at {length}");
    }
}

fn assert_trailing_byte_rejected<T, E: std::fmt::Debug>(
    bytes: &[u8],
    decode: impl FnOnce(&[u8]) -> Result<T, E>,
) {
    let mut extended = bytes.to_vec();
    extended.push(0);
    assert!(decode(&extended).is_err(), "accepted one trailing byte");
}

#[expect(
    clippy::expect_used,
    reason = "successful decoder output must remain encodable"
)]
fn assert_valid_roundtrip_matches_input<
    T,
    DecodeError: std::fmt::Debug,
    EncodeError: std::fmt::Debug,
>(
    decoded: Result<T, DecodeError>,
    input: &[u8],
    encode: impl FnOnce(T) -> Result<Vec<u8>, EncodeError>,
) {
    if let Ok(value) = decoded {
        assert_eq!(
            encode(value).expect("validated message must encode"),
            input,
            "successful decode must reproduce complete input"
        );
    }
}

#[test]
fn fixed_mail_bodies_match_independent_bytes() {
    let mailbox = Guid::new(0x0102_0304_0506_0708);
    let cases = [
        (
            include_str!("fixtures/spec_039/get-mail-list.hex"),
            CmsgGetMailList::new(mailbox).encode_body(),
        ),
        (
            include_str!("fixtures/spec_039/mail-take-money.hex"),
            CmsgMailTakeMoney::new(mailbox, 0x1122_3344).encode_body(),
        ),
        (
            include_str!("fixtures/spec_039/mail-take-item.hex"),
            CmsgMailTakeItem::new(mailbox, 0x1122_3344, 0xA1B2_C3D4).encode_body(),
        ),
        (
            include_str!("fixtures/spec_039/mail-mark-as-read.hex"),
            CmsgMailMarkAsRead::new(mailbox, 0x1122_3344).encode_body(),
        ),
        (
            include_str!("fixtures/spec_039/mail-return-to-sender.hex"),
            CmsgMailReturnToSender::new(mailbox, 0x1122_3344, Guid::new(0x1122_3344_5566_7788))
                .encode_body(),
        ),
        (
            include_str!("fixtures/spec_039/mail-delete.hex"),
            CmsgMailDelete::new(mailbox, 0x1122_3344, 0xAABB_CCDD).encode_body(),
        ),
        (
            include_str!("fixtures/spec_039/mail-create-text-item.hex"),
            CmsgMailCreateTextItem::new(mailbox, 0x1122_3344).encode_body(),
        ),
        (
            include_str!("fixtures/spec_039/show-mailbox.hex"),
            SmsgShowMailbox::new(mailbox).encode_body(),
        ),
        (
            include_str!("fixtures/spec_039/received-mail.hex"),
            SmsgReceivedMail::new(0x3F80_0000).encode_body(),
        ),
        (
            include_str!("fixtures/spec_039/query-next-mail-time-client.hex"),
            CmsgQueryNextMailTime.encode_body(),
        ),
    ];
    for (expected, actual) in cases {
        assert_eq!(
            actual.expect("body encoding must succeed"),
            hex_bytes(expected)
        );
    }
}

#[test]
fn fixed_mail_readers_preserve_independent_fixture_fields() {
    let mailbox = Guid::new(0x0102_0304_0506_0708);
    let mail_id = 0x1122_3344;
    let get_list = CmsgGetMailList::decode_body(&hex_bytes(include_str!(
        "fixtures/spec_039/get-mail-list.hex"
    )))
    .expect("get-list fixture must decode");
    assert_eq!(get_list.mailbox(), mailbox);

    let take_money = CmsgMailTakeMoney::decode_body(&hex_bytes(include_str!(
        "fixtures/spec_039/mail-take-money.hex"
    )))
    .expect("take-money fixture must decode");
    assert_eq!(take_money.mailbox(), mailbox);
    assert_eq!(take_money.mail_id(), mail_id);

    let take_item = CmsgMailTakeItem::decode_body(&hex_bytes(include_str!(
        "fixtures/spec_039/mail-take-item.hex"
    )))
    .expect("take-item fixture must decode");
    assert_eq!(take_item.mailbox(), mailbox);
    assert_eq!(take_item.mail_id(), mail_id);
    assert_eq!(take_item.item_low_guid(), 0xA1B2_C3D4);

    let mark_read = CmsgMailMarkAsRead::decode_body(&hex_bytes(include_str!(
        "fixtures/spec_039/mail-mark-as-read.hex"
    )))
    .expect("mark-read fixture must decode");
    assert_eq!(mark_read.mailbox(), mailbox);
    assert_eq!(mark_read.mail_id(), mail_id);

    let return_mail = CmsgMailReturnToSender::decode_body(&hex_bytes(include_str!(
        "fixtures/spec_039/mail-return-to-sender.hex"
    )))
    .expect("return-mail fixture must decode");
    assert_eq!(return_mail.mailbox(), mailbox);
    assert_eq!(return_mail.mail_id(), mail_id);
    assert_eq!(
        return_mail.original_sender(),
        Guid::new(0x1122_3344_5566_7788)
    );

    let delete = CmsgMailDelete::decode_body(&hex_bytes(include_str!(
        "fixtures/spec_039/mail-delete.hex"
    )))
    .expect("delete fixture must decode");
    assert_eq!(delete.mailbox(), mailbox);
    assert_eq!(delete.mail_id(), mail_id);
    assert_eq!(delete.raw_parameter(), 0xAABB_CCDD);

    let create_text = CmsgMailCreateTextItem::decode_body(&hex_bytes(include_str!(
        "fixtures/spec_039/mail-create-text-item.hex"
    )))
    .expect("create-text fixture must decode");
    assert_eq!(create_text.mailbox(), mailbox);
    assert_eq!(create_text.mail_id(), mail_id);

    let show_mailbox = SmsgShowMailbox::decode_body(&hex_bytes(include_str!(
        "fixtures/spec_039/show-mailbox.hex"
    )))
    .expect("show-mailbox fixture must decode");
    assert_eq!(show_mailbox.mailbox(), mailbox);

    let received_mail = SmsgReceivedMail::decode_body(&hex_bytes(include_str!(
        "fixtures/spec_039/received-mail.hex"
    )))
    .expect("received-mail fixture must decode");
    assert_eq!(received_mail.delay_bits(), 0x3F80_0000);
}

#[test]
fn send_mail_matches_both_attachment_count_branches() {
    let mailbox = Guid::new(0x0102_0304_0506_0708);
    let fields = (
        wire_string(b"R"),
        wire_string(b"S"),
        wire_string(b"B"),
        0x1122_3344,
        0x5566_7788,
        0xAABB_CCDD,
        0xEEFF_0011,
        0x1122_3344_5566_7788,
        0x99,
    );
    let zero_attachments = CmsgSendMail::try_new(
        mailbox,
        fields.0.clone(),
        fields.1.clone(),
        fields.2.clone(),
        fields.3,
        fields.4,
        Vec::new(),
        fields.5,
        fields.6,
        fields.7,
        fields.8,
    )
    .expect("zero-attachment send mail is valid");
    let one_attachment = CmsgSendMail::try_new(
        mailbox,
        fields.0,
        fields.1,
        fields.2,
        fields.3,
        fields.4,
        vec![MailAttachment {
            slot: 3,
            item: Guid::new(0x0102_0304_0506_0708),
        }],
        fields.5,
        fields.6,
        fields.7,
        fields.8,
    )
    .expect("one-attachment send mail is valid");
    assert_eq!(
        zero_attachments
            .encode_body()
            .expect("zero-attachment encoding must succeed"),
        hex_bytes(include_str!(
            "fixtures/spec_039/send-mail-zero-attachments.hex"
        ))
    );
    assert_eq!(
        one_attachment
            .encode_body()
            .expect("one-attachment encoding must succeed"),
        hex_bytes(include_str!(
            "fixtures/spec_039/send-mail-one-attachment.hex"
        ))
    );
    assert_eq!(
        zero_attachments.encoded_body_len().expect("size must fit"),
        40
    );
    assert_eq!(
        one_attachment.encoded_body_len().expect("size must fit"),
        49
    );

    let decoded = CmsgSendMail::decode_body(&hex_bytes(include_str!(
        "fixtures/spec_039/send-mail-one-attachment.hex"
    )))
    .expect("independent send-mail fixture must decode");
    assert_eq!(decoded.receiver().as_bytes(), b"R");
    assert_eq!(decoded.subject().as_bytes(), b"S");
    assert_eq!(decoded.body().as_bytes(), b"B");
    assert_eq!(decoded.stationery(), 0x1122_3344);
    assert_eq!(decoded.package(), 0x5566_7788);
    assert_eq!(decoded.attachments().len(), 1);
    assert_eq!(
        decoded
            .attachments()
            .first()
            .expect("attachment exists")
            .slot,
        3
    );
    assert_eq!(decoded.money(), 0xAABB_CCDD);
    assert_eq!(decoded.cash_on_delivery(), 0xEEFF_0011);
    assert_eq!(decoded.unknown3(), 0x1122_3344_5566_7788);
    assert_eq!(decoded.unknown4(), 0x99);
}

#[test]
fn send_mail_result_writes_native_conditional_branches() {
    let cases = [
        (
            include_str!("fixtures/spec_039/send-mail-result-item-success.hex"),
            SmsgSendMailResult::try_new(
                0x1122_3344,
                2,
                0,
                MailResultTail::Item {
                    item_low_guid: 0xA1B2_C3D4,
                    item_count: 0x0102_0304,
                },
            ),
        ),
        (
            include_str!("fixtures/spec_039/send-mail-result-item-expired.hex"),
            SmsgSendMailResult::try_new(
                0x1122_3344,
                2,
                21,
                MailResultTail::Item {
                    item_low_guid: 3,
                    item_count: 2,
                },
            ),
        ),
        (
            include_str!("fixtures/spec_039/send-mail-result-equip-error.hex"),
            SmsgSendMailResult::try_new(
                0x1122_3344,
                2,
                1,
                MailResultTail::EquipError { error: 13 },
            ),
        ),
        (
            include_str!("fixtures/spec_039/send-mail-result-equip-error-other-action.hex"),
            SmsgSendMailResult::try_new(
                0x1122_3344,
                0,
                1,
                MailResultTail::EquipError { error: 13 },
            ),
        ),
        (
            include_str!("fixtures/spec_039/send-mail-result-other-error-no-tail.hex"),
            SmsgSendMailResult::try_new(0x1122_3344, 2, 2, MailResultTail::None),
        ),
        (
            include_str!("fixtures/spec_039/send-mail-result-send-success.hex"),
            SmsgSendMailResult::try_new(0x1122_3344, 0, 0, MailResultTail::None),
        ),
        (
            include_str!("fixtures/spec_039/send-mail-result-unknown-selectors-no-tail.hex"),
            SmsgSendMailResult::try_new(
                0x1122_3344,
                0xAABB_CCDD,
                0xFEED_C0DE,
                MailResultTail::None,
            ),
        ),
    ];
    for (expected, message) in cases {
        assert_eq!(
            message
                .expect("selector-specific result constructor must succeed")
                .encode_body()
                .expect("result body encoding must succeed"),
            hex_bytes(expected)
        );
    }
    assert!(
        SmsgSendMailResult::try_new(
            0,
            2,
            2,
            MailResultTail::Item {
                item_low_guid: 1,
                item_count: 1,
            }
        )
        .is_err()
    );
}

#[test]
fn send_mail_result_readers_preserve_selector_and_tail_fields() {
    let item_success = SmsgSendMailResult::decode_body(&hex_bytes(include_str!(
        "fixtures/spec_039/send-mail-result-item-success.hex"
    )))
    .expect("item-success fixture must decode");
    assert_eq!(item_success.action(), 2);
    assert_eq!(item_success.result(), 0);
    assert_eq!(
        item_success.tail(),
        MailResultTail::Item {
            item_low_guid: 0xA1B2_C3D4,
            item_count: 0x0102_0304,
        }
    );
    let equip_other_action = SmsgSendMailResult::decode_body(&hex_bytes(include_str!(
        "fixtures/spec_039/send-mail-result-equip-error-other-action.hex"
    )))
    .expect("non-item equipment-error fixture must decode");
    assert_eq!(equip_other_action.action(), 0);
    assert_eq!(equip_other_action.result(), 1);
    assert_eq!(
        equip_other_action.tail(),
        MailResultTail::EquipError { error: 13 }
    );
    let unknown = SmsgSendMailResult::decode_body(&hex_bytes(include_str!(
        "fixtures/spec_039/send-mail-result-unknown-selectors-no-tail.hex"
    )))
    .expect("unknown selector fixture must decode");
    assert_eq!(unknown.action(), 0xAABB_CCDD);
    assert_eq!(unknown.result(), 0xFEED_C0DE);
    assert_eq!(unknown.tail(), MailResultTail::None);
}

#[test]
fn send_mail_result_fixtures_reencode_exactly() {
    for expected in [
        include_str!("fixtures/spec_039/send-mail-result-item-success.hex"),
        include_str!("fixtures/spec_039/send-mail-result-item-expired.hex"),
        include_str!("fixtures/spec_039/send-mail-result-equip-error.hex"),
        include_str!("fixtures/spec_039/send-mail-result-equip-error-other-action.hex"),
        include_str!("fixtures/spec_039/send-mail-result-other-error-no-tail.hex"),
        include_str!("fixtures/spec_039/send-mail-result-send-success.hex"),
        include_str!("fixtures/spec_039/send-mail-result-unknown-selectors-no-tail.hex"),
    ] {
        let bytes = hex_bytes(expected);
        let decoded = SmsgSendMailResult::decode_body(&bytes).expect("result fixture must decode");
        assert_eq!(decoded.encode_body().expect("result must re-encode"), bytes);
    }
}

#[test]
fn mail_list_preserves_native_sender_and_attachment_shapes() {
    let normal = hex_bytes(include_str!(
        "fixtures/spec_039/mail-list-normal-two-attachments.hex"
    ));
    let decoded = SmsgMailListResult::decode_body(&normal)
        .expect("two-attachment mail-list fixture must decode");
    assert_eq!(decoded.real_mail_amount(), 3);
    assert_eq!(decoded.mails().len(), 1);
    assert_eq!(
        decoded.encode_body().expect("mail list must re-encode"),
        normal
    );
    let record = decoded.mails().first().expect("one mail record exists");
    assert_eq!(record.declared_size(), 0xBEEF);
    assert_eq!(record.message_id(), 0x1122_3344);
    assert_eq!(
        record.sender(),
        MailSender::try_new(
            0,
            MailSenderIdentity::Player(Guid::new(0x0102_0304_0506_0708))
        )
        .expect("player sender shape is valid")
    );
    assert_eq!(record.cash_on_delivery(), 0xA1A2_A3A4);
    assert_eq!(record.unknown(), 0xB1B2_B3B4);
    assert_eq!(record.stationery(), 0xC1C2_C3C4);
    assert_eq!(record.money(), 0xD1D2_D3D4);
    assert_eq!(record.flags(), 0xE1E2_E3E4);
    assert_eq!(record.expiration_time_bits(), 0x7FC0_1234);
    assert_eq!(record.mail_template_id(), 0x5566_7788);
    assert_eq!(record.subject().as_bytes(), b"s");
    assert_eq!(record.message().as_bytes(), b"b");
    assert_eq!(record.attachments().len(), 2);
    assert_mail_list_attachment_fields(record);
}

#[test]
fn constructed_mail_list_attachments_match_independent_fixture() {
    let normal = hex_bytes(include_str!(
        "fixtures/spec_039/mail-list-normal-two-attachments.hex"
    ));
    let zero_enchantment = MailListEnchantment {
        enchant_id: 0,
        duration: 0,
        charges: 0,
    };
    let attachments = vec![
        MailListAttachment {
            item_index: 3,
            low_guid: 0x0102_0304,
            item_entry: 0x1122_3344,
            enchantments: [
                MailListEnchantment {
                    enchant_id: 0xAABB_CCDD,
                    duration: 0x1122_3344,
                    charges: 0x5566_7788,
                },
                zero_enchantment,
                zero_enchantment,
                zero_enchantment,
                zero_enchantment,
                zero_enchantment,
                zero_enchantment,
            ],
            random_property_id_bits: 0xFFFF_FFFE,
            suffix_factor: 0x0102_0304,
            item_count: 0xAABB_CCDD,
            charges: 0x1020_3040,
            max_durability: 0x5060_7080,
            durability: 0x90A0_B0C0,
            unknown: 0x5A,
        },
        MailListAttachment {
            item_index: 4,
            low_guid: 0,
            item_entry: 0,
            enchantments: [zero_enchantment; 7],
            random_property_id_bits: 0,
            suffix_factor: 0,
            item_count: 0,
            charges: 0,
            max_durability: 0,
            durability: 0,
            unknown: 0,
        },
    ];
    let constructed_record = MailRecord::try_new(
        0xBEEF,
        0x1122_3344,
        MailSender::try_new(
            0,
            MailSenderIdentity::Player(Guid::new(0x0102_0304_0506_0708)),
        )
        .expect("player sender shape is valid"),
        0xA1A2_A3A4,
        0xB1B2_B3B4,
        0xC1C2_C3C4,
        0xD1D2_D3D4,
        0xE1E2_E3E4,
        0x7FC0_1234,
        0x5566_7788,
        wire_string(b"s"),
        wire_string(b"b"),
        attachments,
    )
    .expect("two-attachment record must construct");
    let constructed_list = SmsgMailListResult::try_new(3, vec![constructed_record])
        .expect("one-record list must construct");
    assert_eq!(
        constructed_list
            .encode_body()
            .expect("mail list must encode"),
        normal
    );
}

#[expect(
    clippy::expect_used,
    reason = "fixture record explicitly carries two attachments"
)]
fn assert_mail_list_attachment_fields(record: &MailRecord) {
    assert_eq!(record.attachments().len(), 2);
    let attachment = record
        .attachments()
        .first()
        .expect("first attachment exists");
    assert_eq!(attachment.item_index, 3);
    assert_eq!(attachment.low_guid, 0x0102_0304);
    assert_eq!(attachment.item_entry, 0x1122_3344);
    assert_eq!(
        attachment.enchantments.first(),
        Some(&MailListEnchantment {
            enchant_id: 0xAABB_CCDD,
            duration: 0x1122_3344,
            charges: 0x5566_7788,
        })
    );
    assert_eq!(attachment.random_property_id_bits, 0xFFFF_FFFE);
    assert_eq!(attachment.suffix_factor, 0x0102_0304);
    assert_eq!(attachment.item_count, 0xAABB_CCDD);
    assert_eq!(attachment.charges, 0x1020_3040);
    assert_eq!(attachment.max_durability, 0x5060_7080);
    assert_eq!(attachment.durability, 0x90A0_B0C0);
    assert_eq!(attachment.unknown, 0x5A);
    assert_eq!(
        record.attachments().get(1),
        Some(&MailListAttachment {
            item_index: 4,
            low_guid: 0,
            item_entry: 0,
            enchantments: [MailListEnchantment {
                enchant_id: 0,
                duration: 0,
                charges: 0,
            }; 7],
            random_property_id_bits: 0,
            suffix_factor: 0,
            item_count: 0,
            charges: 0,
            max_durability: 0,
            durability: 0,
            unknown: 0,
        })
    );
}

#[test]
fn mail_list_preserves_sender_selector_widths_and_empty_lists() {
    let type_five = hex_bytes(include_str!(
        "fixtures/spec_039/mail-list-type-five-entry.hex"
    ));
    let decoded =
        SmsgMailListResult::decode_body(&type_five).expect("sender type five fixture must decode");
    assert_eq!(
        decoded.encode_body().expect("mail list must re-encode"),
        type_five
    );
    let sender = decoded
        .mails()
        .first()
        .expect("mail record exists")
        .sender();
    assert_eq!(sender.sender_type(), 5);
    assert_eq!(sender.identity(), MailSenderIdentity::Entry(0x99AA_BBCC));

    let type_one = hex_bytes(include_str!(
        "fixtures/spec_039/mail-list-type-one-entry.hex"
    ));
    let decoded =
        SmsgMailListResult::decode_body(&type_one).expect("sender type one fixture must decode");
    let record = decoded.mails().first().expect("type-one mail exists");
    assert_eq!(record.sender().sender_type(), 1);
    assert_eq!(
        record.sender().identity(),
        MailSenderIdentity::Entry(0xAABB_CCDD)
    );
    let constructed_record = MailRecord::try_new(
        0x1234,
        0x0102_0304,
        MailSender::try_new(1, MailSenderIdentity::Entry(0xAABB_CCDD))
            .expect("type-one sender shape is valid"),
        0x1111_1111,
        0x2222_2222,
        0x3333_3333,
        0x4444_4444,
        0x5555_5555,
        0x3F80_0000,
        0x6666_6666,
        wire_string(b"t"),
        wire_string(b""),
        Vec::new(),
    )
    .expect("type-one mail record must construct");
    let constructed_list = SmsgMailListResult::try_new(0x1122_3344, vec![constructed_record])
        .expect("one-record list must construct");
    assert_eq!(
        constructed_list.encode_body().expect("list must encode"),
        type_one
    );

    let unknown = hex_bytes(include_str!(
        "fixtures/spec_039/mail-list-unknown-type-six.hex"
    ));
    let decoded = SmsgMailListResult::decode_body(&unknown)
        .expect("unknown sender selector fixture must decode");
    assert_eq!(
        decoded.encode_body().expect("mail list must re-encode"),
        unknown
    );
    let sender = decoded
        .mails()
        .first()
        .expect("mail record exists")
        .sender();
    assert_eq!(sender.sender_type(), 6);
    assert_eq!(sender.identity(), MailSenderIdentity::None);

    let empty = hex_bytes(include_str!("fixtures/spec_039/mail-list-empty.hex"));
    assert_eq!(
        SmsgMailListResult::decode_body(&empty)
            .expect("empty mail list fixture must decode")
            .encode_body()
            .expect("empty mail list must re-encode"),
        empty
    );
    assert!(MailSender::try_new(5, MailSenderIdentity::None).is_err());
    assert!(MailSender::try_new(6, MailSenderIdentity::Entry(7)).is_err());
}

#[test]
fn mail_list_chains_mixed_sender_shapes_across_records() {
    let bytes = hex_bytes(include_str!(
        "fixtures/spec_039/mail-list-mixed-sender-records.hex"
    ));
    let decoded =
        SmsgMailListResult::decode_body(&bytes).expect("mixed sender records must decode");
    assert_eq!(decoded.real_mail_amount(), 0x1122_3344);
    assert_eq!(decoded.mails().len(), 2);
    let first = decoded.mails().first().expect("first mail record exists");
    let second = decoded.mails().get(1).expect("second mail record exists");
    assert_eq!(first.sender().sender_type(), 1);
    assert_eq!(
        first.sender().identity(),
        MailSenderIdentity::Entry(0xAABB_CCDD)
    );
    assert_eq!(first.subject().as_bytes(), b"t");
    assert_eq!(second.sender().sender_type(), 6);
    assert_eq!(second.sender().identity(), MailSenderIdentity::None);
    assert_eq!(
        decoded.encode_body().expect("mixed records must re-encode"),
        bytes
    );

    let first = MailRecord::try_new(
        0x1234,
        0x0102_0304,
        MailSender::try_new(1, MailSenderIdentity::Entry(0xAABB_CCDD))
            .expect("type-one sender shape is valid"),
        0x1111_1111,
        0x2222_2222,
        0x3333_3333,
        0x4444_4444,
        0x5555_5555,
        0x3F80_0000,
        0x6666_6666,
        wire_string(b"t"),
        wire_string(b""),
        Vec::new(),
    )
    .expect("type-one record must construct");
    let second = MailRecord::try_new(
        0,
        0,
        MailSender::try_new(6, MailSenderIdentity::None).expect("unknown sender shape is valid"),
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        wire_string(b""),
        wire_string(b""),
        Vec::new(),
    )
    .expect("type-six record must construct");
    assert_eq!(
        SmsgMailListResult::try_new(0x1122_3344, vec![first, second])
            .expect("two mixed records must construct")
            .encode_body()
            .expect("mixed records must encode"),
        bytes
    );
}

#[test]
fn query_next_mail_time_directions_have_distinct_layouts() {
    let request = hex_bytes(include_str!(
        "fixtures/spec_039/query-next-mail-time-client.hex"
    ));
    assert_eq!(
        request,
        CmsgQueryNextMailTime.encode_body().expect("empty body")
    );
    assert!(CmsgQueryNextMailTime::decode_body(&request).is_ok());

    let response = hex_bytes(include_str!(
        "fixtures/spec_039/query-next-mail-time-server-one-record.hex"
    ));
    let decoded = SmsgQueryNextMailTime::decode_body(&response)
        .expect("one-record server response must decode");
    assert_eq!(decoded.next_mail_time_bits(), 0x8000_0000);
    assert_eq!(decoded.mails().len(), 1);
    assert_eq!(
        decoded.encode_body().expect("response must re-encode"),
        response
    );
    assert_eq!(
        decoded.mails().first(),
        Some(&ReceivedMail {
            sender: Guid::new(0x0102_0304_0506_0708),
            sender_entry: 0xAABB_CCDD,
            message_type: 4,
            stationery: 5,
            time_bits: 0x7FC0_1234,
        })
    );
    let constructed = SmsgQueryNextMailTime::try_new(
        0x8000_0000,
        vec![ReceivedMail {
            sender: Guid::new(0x0102_0304_0506_0708),
            sender_entry: 0xAABB_CCDD,
            message_type: 4,
            stationery: 5,
            time_bits: 0x7FC0_1234,
        }],
    )
    .expect("one-record server response must construct");
    assert_eq!(
        constructed.encode_body().expect("response must encode"),
        response
    );

    let no_mail = hex_bytes(include_str!(
        "fixtures/spec_039/query-next-mail-time-server-no-mail.hex"
    ));
    let no_mail_message = SmsgQueryNextMailTime::decode_body(&no_mail)
        .expect("no-mail sentinel response must decode");
    assert_eq!(no_mail_message.next_mail_time_bits(), 0xC7A8_C000);
    assert_eq!(no_mail_message.mails(), []);
    assert_eq!(
        SmsgQueryNextMailTime::try_new(0xC7A8_C000, Vec::new())
            .expect("empty response must construct")
            .encode_body()
            .expect("empty response must encode"),
        no_mail
    );

    let unknown = hex_bytes(include_str!(
        "fixtures/spec_039/query-next-mail-time-server-unknown-selector.hex"
    ));
    let unknown_message = SmsgQueryNextMailTime::decode_body(&unknown)
        .expect("raw message-type selector must decode");
    assert_eq!(
        unknown_message
            .mails()
            .first()
            .map(|mail| mail.message_type),
        Some(6)
    );
}

#[test]
fn all_mail_layouts_reject_truncation_and_trailing_bytes() {
    let get_list = hex_bytes(include_str!("fixtures/spec_039/get-mail-list.hex"));
    assert_truncations_rejected(&get_list, CmsgGetMailList::decode_body);
    assert_trailing_byte_rejected(&get_list, CmsgGetMailList::decode_body);

    let fixed_requests = [
        hex_bytes(include_str!("fixtures/spec_039/mail-take-money.hex")),
        hex_bytes(include_str!("fixtures/spec_039/mail-take-item.hex")),
        hex_bytes(include_str!("fixtures/spec_039/mail-mark-as-read.hex")),
        hex_bytes(include_str!("fixtures/spec_039/mail-return-to-sender.hex")),
        hex_bytes(include_str!("fixtures/spec_039/mail-delete.hex")),
        hex_bytes(include_str!("fixtures/spec_039/mail-create-text-item.hex")),
        hex_bytes(include_str!("fixtures/spec_039/show-mailbox.hex")),
        hex_bytes(include_str!("fixtures/spec_039/received-mail.hex")),
    ];
    assert_truncations_rejected(&fixed_requests[0], CmsgMailTakeMoney::decode_body);
    assert_truncations_rejected(&fixed_requests[1], CmsgMailTakeItem::decode_body);
    assert_truncations_rejected(&fixed_requests[2], CmsgMailMarkAsRead::decode_body);
    assert_truncations_rejected(&fixed_requests[3], CmsgMailReturnToSender::decode_body);
    assert_truncations_rejected(&fixed_requests[4], CmsgMailDelete::decode_body);
    assert_truncations_rejected(&fixed_requests[5], CmsgMailCreateTextItem::decode_body);
    assert_truncations_rejected(&fixed_requests[6], SmsgShowMailbox::decode_body);
    assert_truncations_rejected(&fixed_requests[7], SmsgReceivedMail::decode_body);
    assert_trailing_byte_rejected(&fixed_requests[0], CmsgMailTakeMoney::decode_body);
    assert_trailing_byte_rejected(&fixed_requests[1], CmsgMailTakeItem::decode_body);
    assert_trailing_byte_rejected(&fixed_requests[2], CmsgMailMarkAsRead::decode_body);
    assert_trailing_byte_rejected(&fixed_requests[3], CmsgMailReturnToSender::decode_body);
    assert_trailing_byte_rejected(&fixed_requests[4], CmsgMailDelete::decode_body);
    assert_trailing_byte_rejected(&fixed_requests[5], CmsgMailCreateTextItem::decode_body);
    assert_trailing_byte_rejected(&fixed_requests[6], SmsgShowMailbox::decode_body);
    assert_trailing_byte_rejected(&fixed_requests[7], SmsgReceivedMail::decode_body);

    for source in [
        include_str!("fixtures/spec_039/send-mail-zero-attachments.hex"),
        include_str!("fixtures/spec_039/send-mail-one-attachment.hex"),
    ] {
        let bytes = hex_bytes(source);
        assert_truncations_rejected(&bytes, CmsgSendMail::decode_body);
        assert_trailing_byte_rejected(&bytes, CmsgSendMail::decode_body);
    }
    for source in [
        include_str!("fixtures/spec_039/send-mail-result-item-success.hex"),
        include_str!("fixtures/spec_039/send-mail-result-item-expired.hex"),
        include_str!("fixtures/spec_039/send-mail-result-equip-error.hex"),
        include_str!("fixtures/spec_039/send-mail-result-equip-error-other-action.hex"),
        include_str!("fixtures/spec_039/send-mail-result-other-error-no-tail.hex"),
        include_str!("fixtures/spec_039/send-mail-result-send-success.hex"),
        include_str!("fixtures/spec_039/send-mail-result-unknown-selectors-no-tail.hex"),
    ] {
        let bytes = hex_bytes(source);
        assert_truncations_rejected(&bytes, SmsgSendMailResult::decode_body);
        assert_trailing_byte_rejected(&bytes, SmsgSendMailResult::decode_body);
    }
    for source in [
        include_str!("fixtures/spec_039/mail-list-empty.hex"),
        include_str!("fixtures/spec_039/mail-list-normal-two-attachments.hex"),
        include_str!("fixtures/spec_039/mail-list-mixed-sender-records.hex"),
        include_str!("fixtures/spec_039/mail-list-type-five-entry.hex"),
        include_str!("fixtures/spec_039/mail-list-type-one-entry.hex"),
        include_str!("fixtures/spec_039/mail-list-unknown-type-six.hex"),
    ] {
        let bytes = hex_bytes(source);
        assert_truncations_rejected(&bytes, SmsgMailListResult::decode_body);
        assert_trailing_byte_rejected(&bytes, SmsgMailListResult::decode_body);
    }
    for source in [
        include_str!("fixtures/spec_039/query-next-mail-time-server-one-record.hex"),
        include_str!("fixtures/spec_039/query-next-mail-time-server-no-mail.hex"),
        include_str!("fixtures/spec_039/query-next-mail-time-server-unknown-selector.hex"),
    ] {
        let response = hex_bytes(source);
        assert_truncations_rejected(&response, SmsgQueryNextMailTime::decode_body);
        assert_trailing_byte_rejected(&response, SmsgQueryNextMailTime::decode_body);
    }
    assert_trailing_byte_rejected(
        &hex_bytes(include_str!(
            "fixtures/spec_039/query-next-mail-time-client.hex"
        )),
        CmsgQueryNextMailTime::decode_body,
    );
}

#[test]
fn mail_decoders_reject_infeasible_declared_counts() {
    let mut send_mail = hex_bytes(include_str!(
        "fixtures/spec_039/send-mail-zero-attachments.hex"
    ));
    *send_mail
        .get_mut(22)
        .expect("send attachment count offset exists") = u8::MAX;
    assert!(CmsgSendMail::decode_body(&send_mail).is_err());

    let mut mail_list = hex_bytes(include_str!(
        "fixtures/spec_039/mail-list-normal-two-attachments.hex"
    ));
    *mail_list.get_mut(4).expect("outer record count exists") = u8::MAX;
    assert!(SmsgMailListResult::decode_body(&mail_list).is_err());
    *mail_list
        .get_mut(52)
        .expect("nested attachment count exists") = u8::MAX;
    assert!(SmsgMailListResult::decode_body(&mail_list).is_err());

    let mut response = hex_bytes(include_str!(
        "fixtures/spec_039/query-next-mail-time-server-one-record.hex"
    ));
    for byte in response.get_mut(4..8).expect("u32 count range exists") {
        *byte = u8::MAX;
    }
    assert!(SmsgQueryNextMailTime::decode_body(&response).is_err());
}

#[test]
fn mail_constructors_reject_counts_above_u8() {
    let attachment = MailAttachment {
        slot: 0,
        item: Guid::new(0),
    };
    let overlong_attachments = std::iter::repeat_n(attachment, 256).collect();
    assert!(
        CmsgSendMail::try_new(
            Guid::new(0),
            wire_string(b""),
            wire_string(b""),
            wire_string(b""),
            0,
            0,
            overlong_attachments,
            0,
            0,
            0,
            0,
        )
        .is_err()
    );

    let record = SmsgMailListResult::decode_body(&hex_bytes(include_str!(
        "fixtures/spec_039/mail-list-unknown-type-six.hex"
    )))
    .expect("unknown-sender fixture must decode")
    .mails()
    .first()
    .expect("mail record exists")
    .clone();
    let too_many_records = std::iter::repeat_n(record, 256).collect();
    assert!(SmsgMailListResult::try_new(0, too_many_records).is_err());
}

#[test]
fn maximum_mail_record_and_send_attachment_counts_roundtrip() {
    let record = SmsgMailListResult::decode_body(&hex_bytes(include_str!(
        "fixtures/spec_039/mail-list-unknown-type-six.hex"
    )))
    .expect("unknown-sender fixture must decode")
    .mails()
    .first()
    .expect("mail record exists")
    .clone();
    let max_records = std::iter::repeat_n(record, usize::from(u8::MAX)).collect();
    let max_record_list =
        SmsgMailListResult::try_new(0, max_records).expect("u8 maximum record count is valid");
    let max_record_bytes = max_record_list
        .encode_body()
        .expect("maximum record count must encode");
    assert_eq!(max_record_bytes.get(4), Some(&u8::MAX));
    assert_eq!(
        SmsgMailListResult::decode_body(&max_record_bytes)
            .expect("maximum record count must decode")
            .mails()
            .len(),
        usize::from(u8::MAX)
    );

    let zero_attachment = MailAttachment {
        slot: 0,
        item: Guid::new(0),
    };
    let max_send = CmsgSendMail::try_new(
        Guid::new(0),
        wire_string(b""),
        wire_string(b""),
        wire_string(b""),
        0,
        0,
        std::iter::repeat_n(zero_attachment, usize::from(u8::MAX)).collect(),
        0,
        0,
        0,
        0,
    )
    .expect("u8 maximum send attachment count is valid");
    let max_send_bytes = max_send.encode_body().expect("maximum attachments encode");
    assert_eq!(max_send_bytes.get(19), Some(&u8::MAX));
    assert_eq!(
        CmsgSendMail::decode_body(&max_send_bytes)
            .expect("maximum send attachment count decodes")
            .attachments()
            .len(),
        usize::from(u8::MAX)
    );
}

#[test]
fn maximum_mail_list_attachment_count_roundtrips() {
    let max_mail_attachments = MailRecord::try_new(
        0,
        1,
        MailSender::try_new(6, MailSenderIdentity::None)
            .expect("unknown sender without identity is valid"),
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        wire_string(b""),
        wire_string(b""),
        std::iter::repeat_n(
            MailListAttachment {
                item_index: 0,
                low_guid: 0,
                item_entry: 0,
                enchantments: [MailListEnchantment {
                    enchant_id: 0,
                    duration: 0,
                    charges: 0,
                }; 7],
                random_property_id_bits: 0,
                suffix_factor: 0,
                item_count: 0,
                charges: 0,
                max_durability: 0,
                durability: 0,
                unknown: 0,
            },
            usize::from(u8::MAX),
        )
        .collect(),
    )
    .expect("u8 maximum mail attachment count is valid");
    let max_nested_bytes = SmsgMailListResult::try_new(0, vec![max_mail_attachments])
        .expect("one mail record must construct")
        .encode_body()
        .expect("maximum nested attachment count must encode");
    assert_eq!(
        SmsgMailListResult::decode_body(&max_nested_bytes)
            .expect("maximum nested attachment count must decode")
            .mails()
            .first()
            .expect("mail record exists")
            .attachments()
            .len(),
        usize::from(u8::MAX)
    );
}

#[test]
fn mail_strings_require_terminators_within_the_input() {
    let mut unterminated_send = vec![0; 8];
    unterminated_send.extend_from_slice(b"missing-terminator");
    assert!(CmsgSendMail::decode_body(&unterminated_send).is_err());

    let mut unterminated_mail = hex_bytes(include_str!(
        "fixtures/spec_039/mail-list-type-one-entry.hex"
    ));
    *unterminated_mail
        .get_mut(45)
        .expect("subject terminator offset exists") = b'x';
    assert!(SmsgMailListResult::decode_body(&unterminated_mail).is_err());
}

#[expect(
    clippy::expect_used,
    reason = "successfully built mail messages must have measurable body sizes"
)]
fn assert_mail_body_size(
    label: &str,
    encoded_len: Result<usize, MailError>,
    encoded_body: Result<Vec<u8>, MailError>,
) {
    let encoded_len = encoded_len.expect("body length calculation must succeed");
    let encoded_body = encoded_body.expect("body encoding must succeed");
    assert_eq!(encoded_len, encoded_body.len(), "{label}");
}

#[test]
fn fixed_mail_codecs_report_encoded_body_lengths() {
    let mailbox = Guid::new(0x0102_0304_0506_0708);
    let get_list = CmsgGetMailList::new(mailbox);
    assert_mail_body_size(
        "CMSG_GET_MAIL_LIST",
        Ok(get_list.encoded_body_len()),
        get_list.encode_body(),
    );
    let take_money = CmsgMailTakeMoney::new(mailbox, 1);
    assert_mail_body_size(
        "CMSG_MAIL_TAKE_MONEY",
        Ok(take_money.encoded_body_len()),
        take_money.encode_body(),
    );
    let take_item = CmsgMailTakeItem::new(mailbox, 1, 2);
    assert_mail_body_size(
        "CMSG_MAIL_TAKE_ITEM",
        Ok(take_item.encoded_body_len()),
        take_item.encode_body(),
    );
    let mark_read = CmsgMailMarkAsRead::new(mailbox, 1);
    assert_mail_body_size(
        "CMSG_MAIL_MARK_AS_READ",
        Ok(mark_read.encoded_body_len()),
        mark_read.encode_body(),
    );
    let return_to_sender = CmsgMailReturnToSender::new(mailbox, 1, Guid::new(2));
    assert_mail_body_size(
        "CMSG_MAIL_RETURN_TO_SENDER",
        Ok(return_to_sender.encoded_body_len()),
        return_to_sender.encode_body(),
    );
    let delete = CmsgMailDelete::new(mailbox, 1, 2);
    assert_mail_body_size(
        "CMSG_MAIL_DELETE",
        Ok(delete.encoded_body_len()),
        delete.encode_body(),
    );
    let create_text_item = CmsgMailCreateTextItem::new(mailbox, 1);
    assert_mail_body_size(
        "CMSG_MAIL_CREATE_TEXT_ITEM",
        Ok(create_text_item.encoded_body_len()),
        create_text_item.encode_body(),
    );

    let query_request = CmsgQueryNextMailTime;
    assert_mail_body_size(
        "client MSG_QUERY_NEXT_MAIL_TIME",
        Ok(query_request.encoded_body_len()),
        query_request.encode_body(),
    );
    let received = SmsgReceivedMail::new(0x3F80_0000);
    assert_mail_body_size(
        "SMSG_RECEIVED_MAIL",
        Ok(received.encoded_body_len()),
        received.encode_body(),
    );
    let show_mailbox = SmsgShowMailbox::new(mailbox);
    assert_mail_body_size(
        "SMSG_SHOW_MAILBOX",
        Ok(show_mailbox.encoded_body_len()),
        show_mailbox.encode_body(),
    );
}

#[test]
fn send_mail_encoded_length_matches_fixture_bytes() {
    for (label, source) in [
        (
            "CMSG_SEND_MAIL zero attachments",
            include_str!("fixtures/spec_039/send-mail-zero-attachments.hex"),
        ),
        (
            "CMSG_SEND_MAIL one attachment",
            include_str!("fixtures/spec_039/send-mail-one-attachment.hex"),
        ),
    ] {
        let message =
            CmsgSendMail::decode_body(&hex_bytes(source)).expect("send-mail fixture is valid");
        assert_mail_body_size(label, message.encoded_body_len(), message.encode_body());
    }
}

#[test]
fn variable_mail_body_lengths_match_every_fixture_branch() {
    for (label, source) in [
        (
            "SMSG_SEND_MAIL_RESULT item success",
            include_str!("fixtures/spec_039/send-mail-result-item-success.hex"),
        ),
        (
            "SMSG_SEND_MAIL_RESULT item expired",
            include_str!("fixtures/spec_039/send-mail-result-item-expired.hex"),
        ),
        (
            "SMSG_SEND_MAIL_RESULT equipment error",
            include_str!("fixtures/spec_039/send-mail-result-equip-error.hex"),
        ),
        (
            "SMSG_SEND_MAIL_RESULT equipment error other action",
            include_str!("fixtures/spec_039/send-mail-result-equip-error-other-action.hex"),
        ),
        (
            "SMSG_SEND_MAIL_RESULT other error",
            include_str!("fixtures/spec_039/send-mail-result-other-error-no-tail.hex"),
        ),
        (
            "SMSG_SEND_MAIL_RESULT send success",
            include_str!("fixtures/spec_039/send-mail-result-send-success.hex"),
        ),
        (
            "SMSG_SEND_MAIL_RESULT unknown selectors",
            include_str!("fixtures/spec_039/send-mail-result-unknown-selectors-no-tail.hex"),
        ),
    ] {
        let message = SmsgSendMailResult::decode_body(&hex_bytes(source))
            .expect("send-mail result fixture is valid");
        assert_mail_body_size(label, Ok(message.encoded_body_len()), message.encode_body());
    }

    for (label, source) in [
        (
            "SMSG_MAIL_LIST_RESULT empty",
            include_str!("fixtures/spec_039/mail-list-empty.hex"),
        ),
        (
            "SMSG_MAIL_LIST_RESULT mixed senders",
            include_str!("fixtures/spec_039/mail-list-mixed-sender-records.hex"),
        ),
        (
            "SMSG_MAIL_LIST_RESULT player attachments",
            include_str!("fixtures/spec_039/mail-list-normal-two-attachments.hex"),
        ),
        (
            "SMSG_MAIL_LIST_RESULT sender type one",
            include_str!("fixtures/spec_039/mail-list-type-one-entry.hex"),
        ),
        (
            "SMSG_MAIL_LIST_RESULT sender type five",
            include_str!("fixtures/spec_039/mail-list-type-five-entry.hex"),
        ),
        (
            "SMSG_MAIL_LIST_RESULT unknown sender",
            include_str!("fixtures/spec_039/mail-list-unknown-type-six.hex"),
        ),
    ] {
        let message = SmsgMailListResult::decode_body(&hex_bytes(source))
            .expect("mail-list fixture is valid");
        assert_mail_body_size(label, message.encoded_body_len(), message.encode_body());
    }

    for (label, source) in [
        (
            "server MSG_QUERY_NEXT_MAIL_TIME no mail",
            include_str!("fixtures/spec_039/query-next-mail-time-server-no-mail.hex"),
        ),
        (
            "server MSG_QUERY_NEXT_MAIL_TIME one record",
            include_str!("fixtures/spec_039/query-next-mail-time-server-one-record.hex"),
        ),
        (
            "server MSG_QUERY_NEXT_MAIL_TIME unknown selector",
            include_str!("fixtures/spec_039/query-next-mail-time-server-unknown-selector.hex"),
        ),
    ] {
        let message = SmsgQueryNextMailTime::decode_body(&hex_bytes(source))
            .expect("query response fixture is valid");
        assert_mail_body_size(label, message.encoded_body_len(), message.encode_body());
    }
}

#[test]
fn mail_opcode_constants_use_u32_for_client_messages() {
    let client_opcodes: [u32; 9] = [
        CmsgSendMail::OPCODE,
        CmsgGetMailList::OPCODE,
        CmsgMailTakeMoney::OPCODE,
        CmsgMailTakeItem::OPCODE,
        CmsgMailMarkAsRead::OPCODE,
        CmsgMailReturnToSender::OPCODE,
        CmsgMailDelete::OPCODE,
        CmsgMailCreateTextItem::OPCODE,
        CmsgQueryNextMailTime::OPCODE,
    ];
    assert_eq!(
        client_opcodes,
        [
            0x0238, 0x023A, 0x0245, 0x0246, 0x0247, 0x0248, 0x0249, 0x024A, 0x0284
        ]
    );

    let server_opcodes: [u16; 5] = [
        SmsgSendMailResult::OPCODE,
        SmsgMailListResult::OPCODE,
        SmsgQueryNextMailTime::OPCODE,
        SmsgReceivedMail::OPCODE,
        SmsgShowMailbox::OPCODE,
    ];
    assert_eq!(server_opcodes, [0x0239, 0x023B, 0x0284, 0x0285, 0x0297]);
}

#[test]
fn every_admitted_mail_direction_resolves_as_implemented() {
    let client_opcodes = [
        0x0238, 0x023A, 0x0245, 0x0246, 0x0247, 0x0248, 0x0249, 0x024A, 0x0284,
    ];
    for opcode in client_opcodes {
        assert!(
            resolve_client_opcode(ClientOpcode::new(opcode)).is_ok(),
            "mail client opcode {opcode:#06X} must resolve to its owner codec"
        );
    }

    let server_opcodes = [0x0239, 0x023B, 0x0284, 0x0285, 0x0297];
    for opcode in server_opcodes {
        assert!(
            resolve_server_opcode(ServerOpcode::new(opcode)).is_ok(),
            "mail server opcode {opcode:#06X} must resolve to its owner codec"
        );
    }
}

proptest::proptest! {
    #[test]
    fn arbitrary_input_never_panics_and_successes_reencode_exactly(input in proptest::collection::vec(0_u8..=u8::MAX, 0..=512)) {
            assert_valid_roundtrip_matches_input(CmsgGetMailList::decode_body(&input), &input, CmsgGetMailList::encode_body);
            assert_valid_roundtrip_matches_input(CmsgMailTakeMoney::decode_body(&input), &input, CmsgMailTakeMoney::encode_body);
            assert_valid_roundtrip_matches_input(CmsgMailTakeItem::decode_body(&input), &input, CmsgMailTakeItem::encode_body);
            assert_valid_roundtrip_matches_input(CmsgMailMarkAsRead::decode_body(&input), &input, CmsgMailMarkAsRead::encode_body);
            assert_valid_roundtrip_matches_input(CmsgMailReturnToSender::decode_body(&input), &input, CmsgMailReturnToSender::encode_body);
            assert_valid_roundtrip_matches_input(CmsgMailDelete::decode_body(&input), &input, CmsgMailDelete::encode_body);
            assert_valid_roundtrip_matches_input(CmsgMailCreateTextItem::decode_body(&input), &input, CmsgMailCreateTextItem::encode_body);
            assert_valid_roundtrip_matches_input(CmsgQueryNextMailTime::decode_body(&input), &input, CmsgQueryNextMailTime::encode_body);
            assert_valid_roundtrip_matches_input(CmsgSendMail::decode_body(&input), &input, |message| message.encode_body());
            assert_valid_roundtrip_matches_input(SmsgSendMailResult::decode_body(&input), &input, SmsgSendMailResult::encode_body);
            assert_valid_roundtrip_matches_input(SmsgMailListResult::decode_body(&input), &input, |message| message.encode_body());
            assert_valid_roundtrip_matches_input(SmsgQueryNextMailTime::decode_body(&input), &input, |message| message.encode_body());
            assert_valid_roundtrip_matches_input(SmsgReceivedMail::decode_body(&input), &input, SmsgReceivedMail::encode_body);
            assert_valid_roundtrip_matches_input(SmsgShowMailbox::decode_body(&input), &input, SmsgShowMailbox::encode_body);
    }
}
