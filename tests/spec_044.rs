//! SPEC-071 provisional chat/emote literals and arbitrary-input checks.

use proptest::collection;
use proptest::prelude::any;
use proptest::{prop_assert_eq, proptest};
use wrath_protocol::codec::ReadError;
use wrath_protocol::types::{Guid, WireCString, WireSizedNul};
use wrath_protocol::world::messages::chat::{
    ChatError, CmsgChatFiltered, CmsgEmote, CmsgMessageChat, CmsgTextEmote, SmsgChatNotInParty,
    SmsgEmote, SmsgExpectedSpamRecords, SmsgMessageChat, SmsgMessageChatRoute, SmsgTextEmote,
    TextEmoteNameLength,
};
use wrath_protocol::world::opcode::{
    ClientOpcode, CodecStatus, ServerOpcode, opcode_info, resolve_client_opcode,
    resolve_server_opcode,
};

#[expect(
    clippy::unwrap_used,
    reason = "checked-in fixture literals contain valid hexadecimal octets"
)]
fn fixture(text: &str) -> Vec<u8> {
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).unwrap())
        .collect()
}

#[expect(
    clippy::unwrap_used,
    reason = "synthetic test string bytes exclude NUL and fit the counted u32 field"
)]
fn sized_nul(bytes: &[u8]) -> WireSizedNul {
    WireSizedNul::try_from(bytes.to_vec()).unwrap()
}

fn assert_message_chat_boundaries(bytes: &[u8]) {
    for prefix in (0..bytes.len()).filter_map(|end| bytes.get(..end)) {
        assert!(
            SmsgMessageChat::decode_body(prefix).is_err(),
            "message-chat prefix length {}",
            prefix.len()
        );
    }
    assert!(matches!(
        SmsgMessageChat::decode_body(&[bytes, &[0xEE]].concat()),
        Err(ChatError::Read(ReadError::TrailingBytes { .. }))
    ));
}

#[expect(
    clippy::unwrap_used,
    reason = "independent synthetic chat fixtures must decode and re-encode as constructed"
)]
fn assert_server_message_chat_literal(literal: &str, expected: &SmsgMessageChat) {
    let bytes = fixture(literal);
    let decoded = SmsgMessageChat::decode_body(&bytes).unwrap();
    assert_eq!(SmsgMessageChat::OPCODE, 0x0096);
    assert_eq!(&decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_message_chat_boundaries(&bytes);
}

fn assert_fixed_four_byte_boundaries<T>(bytes: &[u8], decode: fn(&[u8]) -> Result<T, ChatError>) {
    for prefix in (0..bytes.len()).filter_map(|end| bytes.get(..end)) {
        assert!(matches!(
            decode(prefix),
            Err(ChatError::Read(ReadError::Truncated { .. }))
        ));
    }
    let mut trailing = bytes.to_vec();
    trailing.push(0xEE);
    assert!(matches!(
        decode(&trailing),
        Err(ChatError::Read(ReadError::TrailingBytes { .. }))
    ));
}

fn assert_fixed_eight_byte_boundaries<T>(bytes: &[u8], decode: fn(&[u8]) -> Result<T, ChatError>) {
    for prefix in (0..bytes.len()).filter_map(|end| bytes.get(..end)) {
        assert!(matches!(
            decode(prefix),
            Err(ChatError::Read(ReadError::Truncated { .. }))
        ));
    }
    let mut trailing = bytes.to_vec();
    trailing.push(0xEE);
    assert!(matches!(
        decode(&trailing),
        Err(ChatError::Read(ReadError::TrailingBytes { .. }))
    ));
}

fn assert_fixed_sixteen_byte_boundaries<T>(
    bytes: &[u8],
    decode: fn(&[u8]) -> Result<T, ChatError>,
) {
    for prefix in (0..bytes.len()).filter_map(|end| bytes.get(..end)) {
        assert!(matches!(
            decode(prefix),
            Err(ChatError::Read(ReadError::Truncated { .. }))
        ));
    }
    let mut trailing = bytes.to_vec();
    trailing.push(0xEE);
    assert!(matches!(
        decode(&trailing),
        Err(ChatError::Read(ReadError::TrailingBytes { .. }))
    ));
}

fn assert_fixed_twelve_byte_boundaries<T>(bytes: &[u8], decode: fn(&[u8]) -> Result<T, ChatError>) {
    for prefix in (0..bytes.len()).filter_map(|end| bytes.get(..end)) {
        assert!(matches!(
            decode(prefix),
            Err(ChatError::Read(ReadError::Truncated { .. }))
        ));
    }
    let mut trailing = bytes.to_vec();
    trailing.push(0xEE);
    assert!(matches!(
        decode(&trailing),
        Err(ChatError::Read(ReadError::TrailingBytes { .. }))
    ));
}

#[test]
fn emote_request_preserves_raw_u32_and_exact_body() {
    for (label, text, emote_id) in [
        ("zero", include_str!("fixtures/spec_044/emote-zero.hex"), 0),
        (
            "raw",
            include_str!("fixtures/spec_044/emote-raw.hex"),
            0x1234_5678,
        ),
        (
            "max",
            include_str!("fixtures/spec_044/emote-max.hex"),
            u32::MAX,
        ),
    ] {
        let bytes = fixture(text);
        let expected = CmsgEmote::new(emote_id);
        let decoded = CmsgEmote::decode_body(&bytes).unwrap();

        assert_eq!(CmsgEmote::OPCODE, 0x0102, "{label}");
        assert_eq!(decoded, expected, "{label}");
        assert_eq!(decoded.emote_id(), emote_id, "{label}");
        assert_eq!(decoded.encoded_body_len(), bytes.len(), "{label}");
        assert_eq!(decoded.encode_body().unwrap(), bytes, "{label}");
        assert_fixed_four_byte_boundaries(&bytes, CmsgEmote::decode_body);
    }
}

#[test]
fn text_emote_request_preserves_two_raw_words_and_full_guid() {
    for (label, text, text_emote, emote, target) in [
        (
            "zero",
            include_str!("fixtures/spec_044/text-emote-zero.hex"),
            0,
            0,
            Guid::new(0),
        ),
        (
            "raw",
            include_str!("fixtures/spec_044/text-emote-raw.hex"),
            0x1122_3344,
            0x5566_7788,
            Guid::new(0x0123_4567_89AB_CDEF),
        ),
        (
            "max",
            include_str!("fixtures/spec_044/text-emote-max.hex"),
            u32::MAX,
            u32::MAX,
            Guid::new(u64::MAX),
        ),
    ] {
        let bytes = fixture(text);
        let expected = CmsgTextEmote::new(text_emote, emote, target);
        let decoded = CmsgTextEmote::decode_body(&bytes).unwrap();

        assert_eq!(CmsgTextEmote::OPCODE, 0x0104, "{label}");
        assert_eq!(decoded, expected, "{label}");
        assert_eq!(decoded.text_emote(), text_emote, "{label}");
        assert_eq!(decoded.emote(), emote, "{label}");
        assert_eq!(decoded.target(), target, "{label}");
        assert_eq!(decoded.encoded_body_len(), bytes.len(), "{label}");
        assert_eq!(decoded.encode_body().unwrap(), bytes, "{label}");
        assert_fixed_sixteen_byte_boundaries(&bytes, CmsgTextEmote::decode_body);
    }
}

#[test]
fn server_emote_preserves_raw_u32_and_full_guid() {
    for (label, text, emote_id, guid) in [
        (
            "zero",
            include_str!("fixtures/spec_044/server-emote-zero.hex"),
            0,
            Guid::new(0),
        ),
        (
            "raw",
            include_str!("fixtures/spec_044/server-emote-raw.hex"),
            0x1234_5678,
            Guid::new(0x0123_4567_89AB_CDEF),
        ),
        (
            "max",
            include_str!("fixtures/spec_044/server-emote-max.hex"),
            u32::MAX,
            Guid::new(u64::MAX),
        ),
    ] {
        let bytes = fixture(text);
        let expected = SmsgEmote::new(emote_id, guid);
        let decoded = SmsgEmote::decode_body(&bytes).unwrap();

        assert_eq!(SmsgEmote::OPCODE, 0x0103, "{label}");
        assert_eq!(decoded, expected, "{label}");
        assert_eq!(decoded.emote_id(), emote_id, "{label}");
        assert_eq!(decoded.guid(), guid, "{label}");
        assert_eq!(decoded.encoded_body_len(), bytes.len(), "{label}");
        assert_eq!(decoded.encode_body().unwrap(), bytes, "{label}");
        assert_fixed_twelve_byte_boundaries(&bytes, SmsgEmote::decode_body);
    }
}

proptest! {
    #[test]
    fn arbitrary_emote_bodies_remain_bounded(bytes in collection::vec(any::<u8>(), 0..32)) {
        if let Ok(message) = SmsgEmote::decode_body(&bytes) {
            prop_assert_eq!(bytes.len(), 12);
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = CmsgTextEmote::decode_body(&bytes) {
            prop_assert_eq!(bytes.len(), 16);
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = CmsgEmote::decode_body(&bytes) {
            prop_assert_eq!(bytes.len(), 4);
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
    }
}

#[test]
fn client_message_chat_matches_native_conditional_layouts() {
    for (label, literal, chat_type, language, target, message) in [
        (
            "say",
            include_str!("fixtures/spec_044/messagechat-say.hex"),
            0,
            7,
            None,
            b"hello".as_slice(),
        ),
        (
            "whisper",
            include_str!("fixtures/spec_044/messagechat-whisper.hex"),
            CmsgMessageChat::WHISPER_CHAT_TYPE,
            0,
            Some(b"Bob".as_slice()),
            b"Hi".as_slice(),
        ),
        (
            "channel",
            include_str!("fixtures/spec_044/messagechat-channel.hex"),
            CmsgMessageChat::CHANNEL_CHAT_TYPE,
            0,
            Some(b"world".as_slice()),
            b"join".as_slice(),
        ),
        (
            "empty whisper fields",
            include_str!("fixtures/spec_044/messagechat-empty-whisper.hex"),
            CmsgMessageChat::WHISPER_CHAT_TYPE,
            0,
            Some(b"".as_slice()),
            b"".as_slice(),
        ),
        (
            "unknown raw type",
            include_str!("fixtures/spec_044/messagechat-unknown-type.hex"),
            u32::MAX,
            u32::MAX,
            None,
            b"\xff\x80".as_slice(),
        ),
    ] {
        let bytes = fixture(literal);
        let target = target.map(WireCString::try_from_bytes).transpose().unwrap();
        let expected = CmsgMessageChat::new(
            chat_type,
            language,
            target,
            WireCString::try_from_bytes(message).unwrap(),
        )
        .unwrap();
        let decoded = CmsgMessageChat::decode_body(&bytes).unwrap();

        assert_eq!(CmsgMessageChat::OPCODE, 0x0095, "{label}");
        assert_eq!(decoded, expected, "{label}");
        assert_eq!(decoded.chat_type(), chat_type, "{label}");
        assert_eq!(decoded.language(), language, "{label}");
        assert_eq!(decoded.message().as_bytes(), message, "{label}");
        assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len(), "{label}");
        assert_eq!(decoded.encode_body().unwrap(), bytes, "{label}");
        for prefix in (0..bytes.len()).filter_map(|end| bytes.get(..end)) {
            assert!(matches!(
                CmsgMessageChat::decode_body(prefix),
                Err(ChatError::Read(_))
            ));
        }
        let mut trailing = bytes.clone();
        trailing.push(0xEE);
        assert!(matches!(
            CmsgMessageChat::decode_body(&trailing),
            Err(ChatError::Read(ReadError::TrailingBytes { .. }))
        ));
    }
}

#[test]
fn client_message_chat_rejects_contradictory_target_presence() {
    let message = WireCString::try_from_bytes(b"text").unwrap();
    let target = WireCString::try_from_bytes(b"target").unwrap();

    assert!(matches!(
        CmsgMessageChat::new(CmsgMessageChat::WHISPER_CHAT_TYPE, 0, None, message.clone()),
        Err(ChatError::InvalidTargetPresence {
            expected: true,
            actual: false,
            ..
        })
    ));
    assert!(matches!(
        CmsgMessageChat::new(0, 0, Some(target), message),
        Err(ChatError::InvalidTargetPresence {
            expected: false,
            actual: true,
            ..
        })
    ));
}

#[test]
fn server_message_chat_matches_standard_and_monster_routes() {
    assert_server_message_chat_literal(
        include_str!("fixtures/spec_044/smsg-messagechat-standard-raw.hex"),
        &SmsgMessageChat::try_new(
            0xFF,
            0x1122_3344,
            Guid::new(0x8877_6655_4433_2211),
            0xA1B2_C3D4,
            SmsgMessageChatRoute::Other {
                target: Guid::new(0x0102_0304_0506_0708),
            },
            sized_nul(b"hey"),
            0xFE,
            None,
        )
        .unwrap(),
    );
    assert_server_message_chat_literal(
        include_str!("fixtures/spec_044/smsg-messagechat-monster-named-target.hex"),
        &SmsgMessageChat::try_new(
            0x0C,
            0x0102_0304,
            Guid::new(0x1122_3344_5566_7788),
            0xAABB_CCDD,
            SmsgMessageChatRoute::Monster {
                sender_name: sized_nul(b"Bob"),
                target: Guid::new(0xF130_0000_0000_0001),
                target_name: Some(sized_nul(b"Wolf")),
            },
            sized_nul(b"Roar"),
            3,
            None,
        )
        .unwrap(),
    );
    assert_server_message_chat_literal(
        include_str!("fixtures/spec_044/smsg-messagechat-monster-player-target-no-name.hex"),
        &SmsgMessageChat::try_new(
            0x0E,
            0x1122_3344,
            Guid::new(u64::MAX),
            0x0102_0304,
            SmsgMessageChatRoute::Monster {
                sender_name: sized_nul(b""),
                target: Guid::new(1),
                target_name: None,
            },
            sized_nul(b""),
            0x80,
            None,
        )
        .unwrap(),
    );
}

#[test]
fn server_message_chat_matches_foreign_battleground_and_channel_routes() {
    assert_server_message_chat_literal(
        include_str!("fixtures/spec_044/smsg-messagechat-foreign-whisper.hex"),
        &SmsgMessageChat::try_new(
            0x08,
            0xAABB_CCDD,
            Guid::new(0x0102_0304_0506_0708),
            0x1122_3344,
            SmsgMessageChatRoute::ForeignWhisper {
                sender_name: sized_nul(b"Alice"),
                target: Guid::new(0x8877_6655_4433_2211),
            },
            sized_nul(b"priv"),
            0x80,
            None,
        )
        .unwrap(),
    );
    assert_server_message_chat_literal(
        include_str!("fixtures/spec_044/smsg-messagechat-battleground-pet-target-named.hex"),
        &SmsgMessageChat::try_new(
            0x25,
            0,
            Guid::new(0),
            0,
            SmsgMessageChatRoute::BattlegroundSystem {
                target: Guid::new(0xF140_0000_0000_0002),
                target_name: Some(sized_nul(b"Imp")),
            },
            sized_nul(b"Ready"),
            0x11,
            None,
        )
        .unwrap(),
    );
    assert_server_message_chat_literal(
        include_str!("fixtures/spec_044/smsg-messagechat-channel-raw-bytes.hex"),
        &SmsgMessageChat::try_new(
            0x11,
            0x5566_7788,
            Guid::new(0x1122_3344_5566_7788),
            0xAABB_CCDD,
            SmsgMessageChatRoute::Channel {
                channel_name: WireCString::try_from_bytes(b"#help").unwrap(),
                target: Guid::new(0),
            },
            sized_nul(b"\xFF"),
            0x7F,
            None,
        )
        .unwrap(),
    );
}

#[test]
fn server_message_chat_preserves_conditional_target_name_predicates() {
    assert_server_message_chat_literal(
        include_str!("fixtures/spec_044/smsg-messagechat-monster-pet-target-no-name.hex"),
        &SmsgMessageChat::try_new(
            0x0C,
            0x0102_0304,
            Guid::new(0x1122_3344_5566_7788),
            0xAABB_CCDD,
            SmsgMessageChatRoute::Monster {
                sender_name: sized_nul(b"M"),
                target: Guid::new(0xF140_0000_0000_0002),
                target_name: None,
            },
            sized_nul(b"pet"),
            2,
            None,
        )
        .unwrap(),
    );
    assert_server_message_chat_literal(
        include_str!("fixtures/spec_044/smsg-messagechat-monster-special-guid-no-name.hex"),
        &SmsgMessageChat::try_new(
            0x0C,
            0x0102_0304,
            Guid::new(0x1122_3344_5566_7788),
            0xAABB_CCDD,
            SmsgMessageChatRoute::Monster {
                sender_name: sized_nul(b"M"),
                target: Guid::new(0xF040_0000_0000_0001),
                target_name: None,
            },
            sized_nul(b"pet"),
            2,
            None,
        )
        .unwrap(),
    );
    assert_server_message_chat_literal(
        include_str!("fixtures/spec_044/smsg-messagechat-battleground-player-target-no-name.hex"),
        &SmsgMessageChat::try_new(
            0x25,
            u32::MAX,
            Guid::new(0),
            0,
            SmsgMessageChatRoute::BattlegroundSystem {
                target: Guid::new(1),
                target_name: None,
            },
            sized_nul(b"!"),
            5,
            None,
        )
        .unwrap(),
    );
}

#[test]
fn server_message_chat_achievement_suffix_matches_sources() {
    for (label, literal, chat_type, sender, target, language, flags, text, tag, achievement) in [
        (
            "achievement",
            include_str!("fixtures/spec_044/smsg-messagechat-achievement-tail.hex"),
            SmsgMessageChat::ACHIEVEMENT_CHAT_TYPE,
            Guid::new(0x8877_6655_4433_2211),
            Guid::new(0x0102_0304_0506_0708),
            0x1122_3344,
            0xA1B2_C3D4,
            b"A!".as_slice(),
            0xFE,
            0xDEAD_BEEF,
        ),
        (
            "guild achievement",
            include_str!("fixtures/spec_044/smsg-messagechat-guild-achievement-tail.hex"),
            SmsgMessageChat::GUILD_ACHIEVEMENT_CHAT_TYPE,
            Guid::new(0),
            Guid::new(u64::MAX),
            1,
            0,
            b"Guild".as_slice(),
            0,
            0x1234,
        ),
    ] {
        let bytes = fixture(literal);
        let expected = SmsgMessageChat::try_new(
            chat_type,
            language,
            sender,
            flags,
            SmsgMessageChatRoute::Achievement { target },
            sized_nul(text),
            tag,
            Some(achievement),
        )
        .unwrap();
        let decoded = SmsgMessageChat::decode_body(&bytes).unwrap();
        assert_eq!(decoded, expected, "{label}");
        assert_eq!(decoded.achievement_id(), Some(achievement), "{label}");
        assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len(), "{label}");
        assert_eq!(decoded.encode_body().unwrap(), bytes, "{label}");
        assert_message_chat_boundaries(&bytes);
    }
}

#[test]
fn server_message_chat_rejects_contradictory_conditional_fields() {
    assert!(matches!(
        SmsgMessageChat::try_new(
            0x0E,
            0,
            Guid::new(0),
            0,
            SmsgMessageChatRoute::Monster {
                sender_name: sized_nul(b""),
                target: Guid::new(1),
                target_name: Some(sized_nul(b"Player")),
            },
            sized_nul(b""),
            0,
            None,
        ),
        Err(ChatError::InvalidConditionalPresence {
            field: "chat target name",
            expected: false,
            actual: true,
        })
    ));
    assert!(matches!(
        SmsgMessageChat::try_new(
            0x30,
            0,
            Guid::new(0),
            0,
            SmsgMessageChatRoute::Achievement {
                target: Guid::new(0)
            },
            sized_nul(b""),
            0,
            None,
        ),
        Err(ChatError::InvalidConditionalPresence {
            field: "achievement ID",
            expected: true,
            actual: false,
        })
    ));
    assert!(matches!(
        SmsgMessageChat::try_new(
            0x01,
            0,
            Guid::new(0),
            0,
            SmsgMessageChatRoute::Channel {
                channel_name: WireCString::try_from_bytes(b"channel").unwrap(),
                target: Guid::new(0),
            },
            sized_nul(b""),
            0,
            None,
        ),
        Err(ChatError::InvalidMessageRoute { chat_type: 0x01 })
    ));
}

#[test]
fn server_message_chat_checks_counted_text_before_allocation() {
    let mut impossible_count = fixture(include_str!(
        "fixtures/spec_044/smsg-messagechat-standard-raw.hex"
    ));
    let message_count = impossible_count.get_mut(25..29).unwrap();
    message_count.copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(matches!(
        SmsgMessageChat::decode_body(&impossible_count),
        Err(ChatError::Primitive(
            wrath_protocol::types::PrimitiveError::Read(ReadError::Truncated { .. })
        ))
    ));

    let mut zero_count = fixture(include_str!(
        "fixtures/spec_044/smsg-messagechat-standard-raw.hex"
    ));
    let message_count = zero_count.get_mut(25..29).unwrap();
    message_count.copy_from_slice(&0_u32.to_le_bytes());
    assert!(matches!(
        SmsgMessageChat::decode_body(&zero_count),
        Err(ChatError::Primitive(
            wrath_protocol::types::PrimitiveError::InvalidSizedNulLength { actual: 0 }
        ))
    ));

    let mut impossible_sender_count = fixture(include_str!(
        "fixtures/spec_044/smsg-messagechat-monster-named-target.hex"
    ));
    impossible_sender_count
        .get_mut(17..21)
        .unwrap()
        .copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(matches!(
        SmsgMessageChat::decode_body(&impossible_sender_count),
        Err(ChatError::Primitive(
            wrath_protocol::types::PrimitiveError::Read(ReadError::Truncated { .. })
        ))
    ));

    let mut impossible_target_count = fixture(include_str!(
        "fixtures/spec_044/smsg-messagechat-monster-named-target.hex"
    ));
    impossible_target_count
        .get_mut(33..37)
        .unwrap()
        .copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(matches!(
        SmsgMessageChat::decode_body(&impossible_target_count),
        Err(ChatError::Primitive(
            wrath_protocol::types::PrimitiveError::Read(ReadError::Truncated { .. })
        ))
    ));
}

#[test]
fn server_text_emote_accepts_both_native_name_count_forms() {
    for (label, literal, mode) in [
        (
            "content-byte count",
            include_str!("fixtures/spec_044/server-text-emote-content-count.hex"),
            TextEmoteNameLength::ContentBytes,
        ),
        (
            "NUL-inclusive count",
            include_str!("fixtures/spec_044/server-text-emote-inclusive-count.hex"),
            TextEmoteNameLength::IncludesTerminator,
        ),
        (
            "empty content-byte count",
            include_str!("fixtures/spec_044/server-text-emote-empty-content-count.hex"),
            TextEmoteNameLength::ContentBytes,
        ),
        (
            "empty NUL-inclusive count",
            include_str!("fixtures/spec_044/server-text-emote-empty-inclusive-count.hex"),
            TextEmoteNameLength::IncludesTerminator,
        ),
    ] {
        let bytes = fixture(literal);
        let name: &[u8] = if label.starts_with("empty") {
            b""
        } else {
            b"orc"
        };
        let expected = SmsgTextEmote::new(
            Guid::new(0x0123_4567_89AB_CDEF),
            0x1122_3344,
            0x5566_7788,
            WireCString::try_from_bytes(name).unwrap(),
            mode,
        )
        .unwrap();
        let decoded = SmsgTextEmote::decode_body(&bytes).unwrap();

        assert_eq!(SmsgTextEmote::OPCODE, 0x0105, "{label}");
        assert_eq!(decoded, expected, "{label}");
        assert_eq!(decoded.guid(), Guid::new(0x0123_4567_89AB_CDEF), "{label}");
        assert_eq!(decoded.text_emote(), 0x1122_3344, "{label}");
        assert_eq!(decoded.emote(), 0x5566_7788, "{label}");
        assert_eq!(decoded.name().as_bytes(), name, "{label}");
        assert_eq!(decoded.name_length_mode(), mode, "{label}");
        assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len(), "{label}");
        assert_eq!(decoded.encode_body().unwrap(), bytes, "{label}");
        for prefix in (0..bytes.len()).filter_map(|end| bytes.get(..end)) {
            assert!(matches!(
                SmsgTextEmote::decode_body(prefix),
                Err(ChatError::Read(_))
            ));
        }
        let mut trailing = bytes.clone();
        trailing.push(0xEE);
        assert!(matches!(
            SmsgTextEmote::decode_body(&trailing),
            Err(ChatError::Read(ReadError::TrailingBytes { .. }))
        ));
    }
}

#[test]
fn server_text_emote_rejects_invalid_external_terminator_and_huge_count() {
    let mut invalid_terminator = fixture(include_str!(
        "fixtures/spec_044/server-text-emote-empty-content-count.hex"
    ));
    let end = invalid_terminator.len();
    let last = end.checked_sub(1).unwrap();
    let terminator = invalid_terminator.get_mut(last).unwrap();
    *terminator = 0x41;
    assert!(matches!(
        SmsgTextEmote::decode_body(&invalid_terminator),
        Err(ChatError::InvalidNameTerminator { actual: 0x41 })
    ));

    let mut huge_count = fixture(include_str!(
        "fixtures/spec_044/server-text-emote-empty-content-count.hex"
    ));
    huge_count.truncate(16);
    huge_count.extend_from_slice(&u32::MAX.to_le_bytes());
    assert!(matches!(
        SmsgTextEmote::decode_body(&huge_count),
        Err(ChatError::Read(ReadError::Truncated { .. }))
    ));
}

proptest! {
    #[test]
    fn arbitrary_variable_chat_bodies_remain_bounded(bytes in collection::vec(any::<u8>(), 0..512)) {
        if let Ok(message) = SmsgMessageChat::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
            prop_assert_eq!(message.encoded_body_len().unwrap(), bytes.len());
        }
        if let Ok(message) = CmsgMessageChat::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = SmsgTextEmote::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = CmsgChatFiltered::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = SmsgChatNotInParty::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = SmsgExpectedSpamRecords::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
            prop_assert_eq!(message.encoded_body_len().unwrap(), bytes.len());
        }
    }
}

#[test]
fn chat_owner_backlog_codecs_are_available_to_resolvers() {
    for (opcode, client_to_server) in [(0x0299_u16, false), (0x0331, true), (0x0332, false)] {
        let info = opcode_info(u32::from(opcode)).unwrap();
        assert_eq!(
            info.codec_status(),
            CodecStatus::Implemented,
            "{opcode:#06X}"
        );
        let resolved = if client_to_server {
            resolve_client_opcode(ClientOpcode::new(u32::from(opcode))).unwrap()
        } else {
            resolve_server_opcode(ServerOpcode::new(opcode)).unwrap()
        };
        assert_eq!(resolved, info);
    }
}

#[test]
fn gm_whisper_is_reviewed_catalog_only_for_build_12340() {
    assert_eq!(
        opcode_info(0x03B2).unwrap().codec_status(),
        CodecStatus::Unimplemented
    );
}

#[test]
fn chat_not_in_party_preserves_native_raw_error_word() {
    for (label, literal, error_code) in [
        (
            "zero",
            include_str!("fixtures/spec_044/chat-not-in-party-error-zero.hex"),
            0,
        ),
        (
            "known reference code",
            include_str!("fixtures/spec_044/chat-not-in-party-error-raw.hex"),
            51,
        ),
        (
            "maximum",
            include_str!("fixtures/spec_044/chat-not-in-party-error-max.hex"),
            u32::MAX,
        ),
    ] {
        let bytes = fixture(literal);
        let expected = SmsgChatNotInParty::new(error_code);
        let decoded = SmsgChatNotInParty::decode_body(&bytes).unwrap();

        assert_eq!(SmsgChatNotInParty::OPCODE, 0x0299, "{label}");
        assert_eq!(decoded, expected, "{label}");
        assert_eq!(decoded.error_code(), error_code, "{label}");
        assert_eq!(decoded.encoded_body_len(), bytes.len(), "{label}");
        assert_eq!(decoded.encode_body().unwrap(), bytes, "{label}");
        assert_fixed_four_byte_boundaries(&bytes, SmsgChatNotInParty::decode_body);
    }
}

#[test]
fn chat_filtered_preserves_full_target_guid() {
    for (label, literal, target) in [
        (
            "zero",
            include_str!("fixtures/spec_044/chat-filtered-target-zero.hex"),
            Guid::new(0),
        ),
        (
            "asymmetric raw",
            include_str!("fixtures/spec_044/chat-filtered-target-raw.hex"),
            Guid::new(0x0123_4567_89AB_CDEF),
        ),
        (
            "maximum",
            include_str!("fixtures/spec_044/chat-filtered-target-max.hex"),
            Guid::new(u64::MAX),
        ),
    ] {
        let bytes = fixture(literal);
        let expected = CmsgChatFiltered::new(target);
        let decoded = CmsgChatFiltered::decode_body(&bytes).unwrap();

        assert_eq!(CmsgChatFiltered::OPCODE, 0x0331, "{label}");
        assert_eq!(decoded, expected, "{label}");
        assert_eq!(decoded.target(), target, "{label}");
        assert_eq!(decoded.encoded_body_len(), bytes.len(), "{label}");
        assert_eq!(decoded.encode_body().unwrap(), bytes, "{label}");
        assert_fixed_eight_byte_boundaries(&bytes, CmsgChatFiltered::decode_body);
    }
}

#[test]
fn expected_spam_records_preserve_signed_count_branch_and_strings() {
    for (label, literal, raw_count, records) in [
        (
            "empty",
            include_str!("fixtures/spec_044/expected-spam-records-empty.hex"),
            0,
            Vec::new(),
        ),
        (
            "two raw strings",
            include_str!("fixtures/spec_044/expected-spam-records-two-raw.hex"),
            2,
            vec![
                WireCString::try_from_bytes(b"one").unwrap(),
                WireCString::try_from_bytes(b"\xff").unwrap(),
            ],
        ),
        (
            "high-bit signed-negative count",
            include_str!("fixtures/spec_044/expected-spam-records-highbit-count.hex"),
            0x8000_0000,
            Vec::new(),
        ),
        (
            "maximum raw negative count",
            include_str!("fixtures/spec_044/expected-spam-records-highbit-max.hex"),
            u32::MAX,
            Vec::new(),
        ),
    ] {
        let bytes = fixture(literal);
        let expected = SmsgExpectedSpamRecords::try_new(raw_count, records).unwrap();
        let decoded = SmsgExpectedSpamRecords::decode_body(&bytes).unwrap();

        assert_eq!(SmsgExpectedSpamRecords::OPCODE, 0x0332, "{label}");
        assert_eq!(decoded, expected, "{label}");
        assert_eq!(decoded.raw_count(), raw_count, "{label}");
        assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len(), "{label}");
        assert_eq!(decoded.encode_body().unwrap(), bytes, "{label}");
        for prefix in (0..bytes.len()).filter_map(|end| bytes.get(..end)) {
            assert!(
                matches!(
                    SmsgExpectedSpamRecords::decode_body(prefix),
                    Err(ChatError::Read(_))
                ),
                "{label}: prefix length {}",
                prefix.len()
            );
        }
        let mut trailing = bytes.clone();
        trailing.push(0xEE);
        assert!(
            matches!(
                SmsgExpectedSpamRecords::decode_body(&trailing),
                Err(ChatError::Read(ReadError::TrailingBytes { .. }))
            ),
            "{label}"
        );
    }
}

#[test]
fn expected_spam_records_check_feasibility_and_native_string_capacity() {
    let impossible_count = fixture(include_str!(
        "fixtures/spec_044/expected-spam-records-count-signed-max-no-strings.hex"
    ));
    assert!(matches!(
        SmsgExpectedSpamRecords::decode_body(&impossible_count),
        Err(ChatError::Read(ReadError::Truncated {
            needed: 0x7FFF_FFFF,
            remaining: 0,
            ..
        }))
    ));

    assert!(matches!(
        SmsgExpectedSpamRecords::try_new(1, Vec::new()),
        Err(ChatError::SpamRecordCountMismatch {
            raw_count: 1,
            expected: 1,
            actual: 0,
        })
    ));
    assert!(matches!(
        SmsgExpectedSpamRecords::try_new(
            0x8000_0000,
            vec![WireCString::try_from_bytes(b"unexpected").unwrap()]
        ),
        Err(ChatError::SpamRecordCountMismatch {
            raw_count: 0x8000_0000,
            expected: 0,
            actual: 1,
        })
    ));

    let overlong_content = vec![b'A'; 512];
    let overlong_record = WireCString::try_from_bytes(&overlong_content).unwrap();
    assert!(matches!(
        SmsgExpectedSpamRecords::try_new(1, vec![overlong_record]),
        Err(ChatError::SpamRecordStringTooLong {
            index: 0,
            actual: 513,
            maximum: 512,
        })
    ));

    let mut at_native_limit = vec![1, 0, 0, 0];
    at_native_limit.extend(std::iter::repeat_n(b'A', 511));
    at_native_limit.push(0);
    let decoded = SmsgExpectedSpamRecords::decode_body(&at_native_limit).unwrap();
    assert_eq!(decoded.records().first().unwrap().as_bytes().len(), 511);
    assert_eq!(decoded.encode_body().unwrap(), at_native_limit);

    let mut beyond_native_limit = vec![1, 0, 0, 0];
    beyond_native_limit.extend(std::iter::repeat_n(b'A', 512));
    beyond_native_limit.push(0);
    assert!(matches!(
        SmsgExpectedSpamRecords::decode_body(&beyond_native_limit),
        Err(ChatError::Read(ReadError::MissingTerminator { offset: 4 }))
    ));
}
