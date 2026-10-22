//! SPEC-044 chat/emote literals, route coverage, and arbitrary-input checks.

use proptest::collection;
use proptest::prelude::any;
use proptest::{prop_assert_eq, proptest};
use wrath_protocol::codec::ReadError;
use wrath_protocol::types::{Guid, PrimitiveError, WireCString, WireSizedNul};
use wrath_protocol::world::messages::chat::{
    ChatError, ChatRestrictionType, CmsgChatFiltered, CmsgChatIgnored, CmsgEmote, CmsgGuildDemote,
    CmsgJoinChannel, CmsgLeaveChannel, CmsgMessageChat, CmsgTextEmote, SmsgChatNotInParty,
    SmsgChatPlayerNotFound, SmsgChatRestricted, SmsgChatWrongFaction, SmsgDefenseMessage,
    SmsgEmote, SmsgExpectedSpamRecords, SmsgGmMessageChat, SmsgMessageChat, SmsgMessageChatRoute,
    SmsgMotd, SmsgNotification, SmsgServerMessage, SmsgTextEmote, SmsgUserlistAdd,
    SmsgUserlistRemove, SmsgUserlistUpdate, TextEmoteNameLength,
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

#[expect(
    clippy::unwrap_used,
    reason = "synthetic test C strings exclude interior NUL bytes"
)]
fn cstring(bytes: &[u8]) -> WireCString {
    WireCString::try_from_bytes(bytes).unwrap()
}

fn repeated_cstring(length: usize) -> WireCString {
    cstring(&vec![b'X'; length])
}

fn cstring_body(content_len: usize) -> Vec<u8> {
    let mut body = vec![b'X'; content_len];
    body.push(0);
    body
}

fn channel_chat_body(channel_content_len: usize, is_gm: bool) -> Vec<u8> {
    let mut body = vec![0x11];
    body.extend_from_slice(&[0_u8; 16]);
    if is_gm {
        body.extend_from_slice(&1_u32.to_le_bytes());
        body.push(0);
    }
    body.extend(cstring_body(channel_content_len));
    body.extend_from_slice(&[0_u8; 8]);
    body.extend_from_slice(&1_u32.to_le_bytes());
    body.push(0);
    body.push(0);
    body
}

fn assert_all_prefixes_fail<T>(bytes: &[u8], decode: fn(&[u8]) -> Result<T, ChatError>) {
    for prefix in (0..bytes.len()).filter_map(|end| bytes.get(..end)) {
        assert!(decode(prefix).is_err(), "prefix length {}", prefix.len());
    }
    let mut trailing = bytes.to_vec();
    trailing.push(0xEE);
    assert!(decode(&trailing).is_err(), "trailing byte rejected");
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
fn client_message_chat_battlenet_accepts_direct_and_throttled_layouts() {
    for (label, literal, target, message, has_ambiguous_prefix) in [
        (
            "direct message-only",
            include_str!("fixtures/spec_044/messagechat-battlenet-direct.hex"),
            None,
            b"Hi".as_slice(),
            false,
        ),
        (
            "throttled target plus message",
            include_str!("fixtures/spec_044/messagechat-battlenet-throttled.hex"),
            Some(b"Bob".as_slice()),
            b"Hi".as_slice(),
            true,
        ),
    ] {
        let bytes = fixture(literal);
        let target = target.map(WireCString::try_from_bytes).transpose().unwrap();
        let expected = CmsgMessageChat::new(
            CmsgMessageChat::BATTLENET_CHAT_TYPE,
            0x1122_3344,
            target,
            WireCString::try_from_bytes(message).unwrap(),
        )
        .unwrap();
        let decoded = CmsgMessageChat::decode_body(&bytes).unwrap();

        assert_eq!(decoded, expected, "{label}");
        assert_eq!(
            decoded.target().map(WireCString::as_bytes),
            expected.target().map(WireCString::as_bytes),
            "{label}"
        );
        assert_eq!(decoded.encode_body().unwrap(), bytes, "{label}");
        for prefix in (0..bytes.len()).filter_map(|end| bytes.get(..end)) {
            let decoded_prefix = CmsgMessageChat::decode_body(prefix);
            if has_ambiguous_prefix && prefix.len() == 12 {
                let ambiguous = decoded_prefix.unwrap();
                assert!(ambiguous.target().is_none());
                assert_eq!(ambiguous.message().as_bytes(), b"Bob");
            } else {
                assert!(decoded_prefix.is_err(), "prefix length {}", prefix.len());
            }
        }
        let mut trailing = bytes.clone();
        trailing.push(0xEE);
        assert!(CmsgMessageChat::decode_body(&trailing).is_err());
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
        Err(ChatError::Primitive(PrimitiveError::Read(
            ReadError::Truncated { .. }
        )))
    ));

    let mut zero_count = fixture(include_str!(
        "fixtures/spec_044/smsg-messagechat-standard-raw.hex"
    ));
    let message_count = zero_count.get_mut(25..29).unwrap();
    message_count.copy_from_slice(&0_u32.to_le_bytes());
    assert!(matches!(
        SmsgMessageChat::decode_body(&zero_count),
        Err(ChatError::Primitive(
            PrimitiveError::InvalidSizedNulLength { actual: 0 }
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
        Err(ChatError::Primitive(PrimitiveError::Read(
            ReadError::Truncated { .. }
        )))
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
        Err(ChatError::Primitive(PrimitiveError::Read(
            ReadError::Truncated { .. }
        )))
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
        if let Ok(message) = SmsgGmMessageChat::decode_body(&bytes) {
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

#[expect(
    clippy::unwrap_used,
    reason = "every client opcode constant under test names a reviewed implemented catalog row"
)]
fn assert_client_catalog_codec(opcode: u32, expected: u16, canonical_name: &str) {
    assert_eq!(opcode, u32::from(expected), "client opcode constant");
    let info = opcode_info(opcode).unwrap();
    assert_eq!(info.opcode(), expected, "catalog slot for {canonical_name}");
    assert_eq!(info.canonical_name(), canonical_name);
    assert_eq!(info.codec_status(), CodecStatus::Implemented);
    assert_eq!(
        resolve_client_opcode(ClientOpcode::new(opcode)).unwrap(),
        info
    );
}

#[expect(
    clippy::unwrap_used,
    reason = "every server opcode constant under test names a reviewed implemented catalog row"
)]
fn assert_server_catalog_codec(opcode: u16, canonical_name: &str) {
    let info = opcode_info(u32::from(opcode)).unwrap();
    assert_eq!(info.opcode(), opcode, "catalog slot for {canonical_name}");
    assert_eq!(info.canonical_name(), canonical_name);
    assert_eq!(info.codec_status(), CodecStatus::Implemented);
    assert_eq!(
        resolve_server_opcode(ServerOpcode::new(opcode)).unwrap(),
        info
    );
}

#[test]
fn message_opcode_constants_match_catalog_rows_and_directional_widths() {
    for (opcode, expected, name) in [
        (CmsgGuildDemote::OPCODE, 0x008C, "CMSG_GUILD_DEMOTE"),
        (CmsgMessageChat::OPCODE, 0x0095, "CMSG_MESSAGECHAT"),
        (CmsgJoinChannel::OPCODE, 0x0097, "CMSG_JOIN_CHANNEL"),
        (CmsgLeaveChannel::OPCODE, 0x0098, "CMSG_LEAVE_CHANNEL"),
        (CmsgEmote::OPCODE, 0x0102, "CMSG_EMOTE"),
        (CmsgTextEmote::OPCODE, 0x0104, "CMSG_TEXT_EMOTE"),
        (CmsgChatIgnored::OPCODE, 0x0225, "CMSG_CHAT_IGNORED"),
        (CmsgChatFiltered::OPCODE, 0x0331, "CMSG_CHAT_FILTERED"),
    ] {
        assert_client_catalog_codec(opcode, expected, name);
    }

    for (opcode, name) in [
        (SmsgMessageChat::OPCODE, "SMSG_MESSAGECHAT"),
        (SmsgEmote::OPCODE, "SMSG_EMOTE"),
        (SmsgTextEmote::OPCODE, "SMSG_TEXT_EMOTE"),
        (SmsgNotification::OPCODE, "SMSG_NOTIFICATION"),
        (SmsgChatWrongFaction::OPCODE, "SMSG_CHAT_WRONG_FACTION"),
        (SmsgServerMessage::OPCODE, "SMSG_CHAT_SERVER_MESSAGE"),
        (SmsgChatNotInParty::OPCODE, "SMSG_CHAT_NOT_IN_PARTY"),
        (SmsgChatPlayerNotFound::OPCODE, "SMSG_CHAT_PLAYER_NOT_FOUND"),
        (SmsgChatRestricted::OPCODE, "SMSG_CHAT_RESTRICTED"),
        (
            SmsgExpectedSpamRecords::OPCODE,
            "SMSG_EXPECTED_SPAM_RECORDS",
        ),
        (SmsgDefenseMessage::OPCODE, "SMSG_DEFENSE_MESSAGE"),
        (SmsgMotd::OPCODE, "SMSG_MOTD"),
        (SmsgGmMessageChat::OPCODE, "SMSG_GM_MESSAGECHAT"),
        (SmsgUserlistAdd::OPCODE, "SMSG_USERLIST_ADD"),
        (SmsgUserlistRemove::OPCODE, "SMSG_USERLIST_REMOVE"),
        (SmsgUserlistUpdate::OPCODE, "SMSG_USERLIST_UPDATE"),
    ] {
        assert_server_catalog_codec(opcode, name);
    }
}

#[test]
fn native_chat_ignored_opcode_name_is_preserved_as_alias() {
    let info = opcode_info(0x0225).unwrap();
    assert_eq!(info.canonical_name(), "CMSG_CHAT_IGNORED");
    assert_eq!(info.aliases(), &["CMSG_CHAT_REPORT_IGNORED"]);
}

#[test]
fn ambiguous_chat_and_gm_whisper_remain_reviewed_catalog_only() {
    for opcode in [0x032D_u16, 0x03B2] {
        assert_eq!(
            opcode_info(u32::from(opcode)).unwrap().codec_status(),
            CodecStatus::Unimplemented,
            "catalog-only row {opcode:#06X} has no public body codec"
        );
    }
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

#[test]
fn native_notice_c_string_capacities_apply_to_decode_and_encode() {
    let notification = cstring_body(4095);
    let decoded = SmsgNotification::decode_body(&notification).unwrap();
    assert_eq!(decoded.notification().as_bytes().len(), 4095);
    assert_eq!(decoded.encode_body().unwrap(), notification);
    let notification_over = cstring_body(4096);
    assert!(matches!(
        SmsgNotification::decode_body(&notification_over),
        Err(ChatError::Read(ReadError::MissingTerminator { offset: 0 }))
    ));
    assert!(matches!(
        SmsgNotification::try_new(repeated_cstring(4096)),
        Err(ChatError::NativeCStringTooLong {
            field: "notification text",
            actual: 4097,
            maximum: 4096,
        })
    ));

    let mut server_message = 0x1234_5678_u32.to_le_bytes().to_vec();
    server_message.extend(cstring_body(1023));
    let decoded = SmsgServerMessage::decode_body(&server_message).unwrap();
    assert_eq!(decoded.message().as_bytes().len(), 1023);
    assert_eq!(decoded.encode_body().unwrap(), server_message);
    let mut server_message_over = 0x1234_5678_u32.to_le_bytes().to_vec();
    server_message_over.extend(cstring_body(1024));
    assert!(matches!(
        SmsgServerMessage::decode_body(&server_message_over),
        Err(ChatError::Read(ReadError::MissingTerminator { offset: 4 }))
    ));
    assert!(matches!(
        SmsgServerMessage::try_new(0, repeated_cstring(1024)),
        Err(ChatError::NativeCStringTooLong {
            field: "server message text",
            actual: 1025,
            maximum: 1024,
        })
    ));

    let not_found = cstring_body(304);
    let decoded = SmsgChatPlayerNotFound::decode_body(&not_found).unwrap();
    assert_eq!(decoded.name().as_bytes().len(), 304);
    assert_eq!(decoded.encode_body().unwrap(), not_found);
    let not_found_over = cstring_body(305);
    assert!(matches!(
        SmsgChatPlayerNotFound::decode_body(&not_found_over),
        Err(ChatError::Read(ReadError::MissingTerminator { offset: 0 }))
    ));
    assert!(matches!(
        SmsgChatPlayerNotFound::try_new(repeated_cstring(305)),
        Err(ChatError::NativeCStringTooLong {
            field: "player name",
            actual: 306,
            maximum: 305,
        })
    ));
}

#[test]
fn native_motd_and_userlist_c_string_capacities_apply() {
    let mut motd = 1_u32.to_le_bytes().to_vec();
    motd.extend(cstring_body(99));
    let decoded = SmsgMotd::decode_body(&motd).unwrap();
    assert_eq!(decoded.lines().first().unwrap().as_bytes().len(), 99);
    assert_eq!(decoded.encode_body().unwrap(), motd);
    let mut motd_over = 1_u32.to_le_bytes().to_vec();
    motd_over.extend(cstring_body(100));
    assert!(matches!(
        SmsgMotd::decode_body(&motd_over),
        Err(ChatError::Read(ReadError::MissingTerminator { offset: 0 }))
    ));
    assert!(matches!(
        SmsgMotd::try_new(1, vec![repeated_cstring(100)]),
        Err(ChatError::NativeCStringTooLong {
            field: "MOTD line",
            actual: 101,
            maximum: 100,
        })
    ));

    let mut userlist_add = vec![0; 14];
    userlist_add.extend(cstring_body(127));
    let decoded = SmsgUserlistAdd::decode_body(&userlist_add).unwrap();
    assert_eq!(decoded.name().as_bytes().len(), 127);
    assert_eq!(decoded.encode_body().unwrap(), userlist_add);
    let mut userlist_add_over = vec![0; 14];
    userlist_add_over.extend(cstring_body(128));
    assert!(matches!(
        SmsgUserlistAdd::decode_body(&userlist_add_over),
        Err(ChatError::Read(ReadError::MissingTerminator { offset: 14 }))
    ));

    let mut userlist_remove = vec![0; 13];
    userlist_remove.extend(cstring_body(127));
    let decoded = SmsgUserlistRemove::decode_body(&userlist_remove).unwrap();
    assert_eq!(decoded.name().as_bytes().len(), 127);
    assert_eq!(decoded.encode_body().unwrap(), userlist_remove);
    let mut userlist_remove_over = vec![0; 13];
    userlist_remove_over.extend(cstring_body(128));
    assert!(matches!(
        SmsgUserlistRemove::decode_body(&userlist_remove_over),
        Err(ChatError::Read(ReadError::MissingTerminator { offset: 13 }))
    ));

    let mut userlist_update = vec![0; 14];
    userlist_update.extend(cstring_body(127));
    let decoded = SmsgUserlistUpdate::decode_body(&userlist_update).unwrap();
    assert_eq!(decoded.name().as_bytes().len(), 127);
    assert_eq!(decoded.encode_body().unwrap(), userlist_update);
    let mut userlist_update_over = vec![0; 14];
    userlist_update_over.extend(cstring_body(128));
    assert!(matches!(
        SmsgUserlistUpdate::decode_body(&userlist_update_over),
        Err(ChatError::Read(ReadError::MissingTerminator { offset: 14 }))
    ));
    for result in [
        SmsgUserlistAdd::try_new(Guid::new(0), 0, 0, 0, repeated_cstring(128)).map(|_| ()),
        SmsgUserlistRemove::try_new(Guid::new(0), 0, 0, repeated_cstring(128)).map(|_| ()),
        SmsgUserlistUpdate::try_new(Guid::new(0), 0, 0, 0, repeated_cstring(128)).map(|_| ()),
    ] {
        assert!(matches!(
            result,
            Err(ChatError::NativeCStringTooLong {
                field: "user-list channel name",
                actual: 129,
                maximum: 128,
            })
        ));
    }
}

#[test]
fn native_chat_channel_c_string_capacity_applies_to_both_opcodes() {
    let too_long_channel = repeated_cstring(128);
    let route = SmsgMessageChatRoute::Channel {
        channel_name: too_long_channel.clone(),
        target: Guid::new(0),
    };
    assert!(matches!(
        SmsgMessageChat::try_new(0x11, 0, Guid::new(0), 0, route, sized_nul(b""), 0, None,),
        Err(ChatError::NativeCStringTooLong {
            field: "chat channel name",
            actual: 129,
            maximum: 128,
        })
    ));
    assert!(matches!(
        SmsgGmMessageChat::try_new(
            0x11,
            0,
            Guid::new(0),
            0,
            Some(sized_nul(b"GM")),
            SmsgMessageChatRoute::Channel {
                channel_name: too_long_channel,
                target: Guid::new(0),
            },
            sized_nul(b""),
            0,
            None,
        ),
        Err(ChatError::NativeCStringTooLong {
            field: "chat channel name",
            actual: 129,
            maximum: 128,
        })
    ));

    for (label, gm) in [("chat", false), ("GM chat", true)] {
        let valid = channel_chat_body(127, gm);
        if gm {
            let decoded = SmsgGmMessageChat::decode_body(&valid).unwrap();
            assert_eq!(decoded.encode_body().unwrap(), valid, "{label}");
        } else {
            let decoded = SmsgMessageChat::decode_body(&valid).unwrap();
            assert_eq!(decoded.encode_body().unwrap(), valid, "{label}");
        }
        let over = channel_chat_body(128, gm);
        let result = if gm {
            SmsgGmMessageChat::decode_body(&over).map(|_| ())
        } else {
            SmsgMessageChat::decode_body(&over).map(|_| ())
        };
        assert!(
            matches!(
                result,
                Err(ChatError::Read(ReadError::MissingTerminator { .. }))
            ),
            "{label} channel name over native 128-byte capacity"
        );
    }
}

#[test]
fn guild_channel_notification_and_ignored_literals_match_exact_bodies() {
    let guild_bytes = fixture(include_str!("fixtures/spec_044/cmsg-guild-demote.hex"));
    let guild = CmsgGuildDemote {
        player_name: cstring(b"Bob"),
    };
    assert_eq!(CmsgGuildDemote::decode_body(&guild_bytes).unwrap(), guild);
    assert_eq!(guild.encoded_body_len().unwrap(), guild_bytes.len());
    assert_eq!(guild.encode_body().unwrap(), guild_bytes);
    assert_all_prefixes_fail(&guild_bytes, CmsgGuildDemote::decode_body);

    let join_bytes = fixture(include_str!("fixtures/spec_044/cmsg-join-channel.hex"));
    let join = CmsgJoinChannel {
        channel_id: 0x1122_3344,
        unknown1: 0xA5,
        unknown2: 0x5A,
        channel_name: cstring(b"chan"),
        channel_password: cstring(b"pw"),
    };
    assert_eq!(CmsgJoinChannel::decode_body(&join_bytes).unwrap(), join);
    assert_eq!(join.encoded_body_len().unwrap(), join_bytes.len());
    assert_eq!(join.encode_body().unwrap(), join_bytes);
    assert_all_prefixes_fail(&join_bytes, CmsgJoinChannel::decode_body);

    let leave_bytes = fixture(include_str!("fixtures/spec_044/cmsg-leave-channel.hex"));
    let leave = CmsgLeaveChannel {
        channel_id: 0x0102_0304,
        channel_name: cstring(b"chan"),
    };
    assert_eq!(CmsgLeaveChannel::decode_body(&leave_bytes).unwrap(), leave);
    assert_eq!(leave.encoded_body_len().unwrap(), leave_bytes.len());
    assert_eq!(leave.encode_body().unwrap(), leave_bytes);
    assert_all_prefixes_fail(&leave_bytes, CmsgLeaveChannel::decode_body);

    let notification_bytes = fixture(include_str!("fixtures/spec_044/smsg-notification.hex"));
    let notification = SmsgNotification::try_new(cstring(b"hi")).unwrap();
    assert_eq!(
        SmsgNotification::decode_body(&notification_bytes).unwrap(),
        notification
    );
    assert_eq!(
        notification.encoded_body_len().unwrap(),
        notification_bytes.len()
    );
    assert_eq!(notification.encode_body().unwrap(), notification_bytes);
    assert_all_prefixes_fail(&notification_bytes, SmsgNotification::decode_body);

    let ignored_bytes = fixture(include_str!("fixtures/spec_044/cmsg-chat-ignored.hex"));
    let ignored = CmsgChatIgnored {
        guid: Guid::new(0x0123_4567_89AB_CDEF),
        unknown: 0xA5,
    };
    assert_eq!(
        CmsgChatIgnored::decode_body(&ignored_bytes).unwrap(),
        ignored
    );
    assert_eq!(ignored.encoded_body_len(), ignored_bytes.len());
    assert_eq!(ignored.encode_body().unwrap(), ignored_bytes);
    assert_all_prefixes_fail(&ignored_bytes, CmsgChatIgnored::decode_body);
}

#[test]
fn server_notice_and_restriction_literals_match_exact_bodies() {
    let server_message_bytes = fixture(include_str!("fixtures/spec_044/smsg-server-message.hex"));
    let server_message = SmsgServerMessage::try_new(0xDEAD_BEEF, cstring(b"go")).unwrap();
    assert_eq!(
        SmsgServerMessage::decode_body(&server_message_bytes).unwrap(),
        server_message
    );
    assert_eq!(
        server_message.encoded_body_len().unwrap(),
        server_message_bytes.len()
    );
    assert_eq!(server_message.encode_body().unwrap(), server_message_bytes);
    assert_all_prefixes_fail(&server_message_bytes, SmsgServerMessage::decode_body);

    let not_found_bytes = fixture(include_str!(
        "fixtures/spec_044/smsg-chat-player-not-found.hex"
    ));
    let not_found = SmsgChatPlayerNotFound::try_new(cstring(b"Alice")).unwrap();
    assert_eq!(
        SmsgChatPlayerNotFound::decode_body(&not_found_bytes).unwrap(),
        not_found
    );
    assert_eq!(not_found.encoded_body_len().unwrap(), not_found_bytes.len());
    assert_eq!(not_found.encode_body().unwrap(), not_found_bytes);
    assert_all_prefixes_fail(&not_found_bytes, SmsgChatPlayerNotFound::decode_body);

    for raw in 0..=u8::MAX {
        let bytes = [raw];
        let expected = SmsgChatRestricted::new(ChatRestrictionType::new(raw));
        let decoded = SmsgChatRestricted::decode_body(&bytes).unwrap();
        assert_eq!(decoded, expected, "raw restriction {raw:#04X}");
        assert_eq!(decoded.restriction().value(), raw);
        assert_eq!(decoded.encoded_body_len(), bytes.len());
        assert_eq!(decoded.encode_body().unwrap(), bytes);
        assert_all_prefixes_fail(&bytes, SmsgChatRestricted::decode_body);
    }
    let native_category = fixture(include_str!("fixtures/spec_044/smsg-chat-restricted.hex"));
    assert_eq!(native_category, [3]);
    assert_eq!(
        SmsgChatRestricted::decode_body(&native_category).unwrap(),
        SmsgChatRestricted::new(ChatRestrictionType::YELL_RESTRICTED)
    );

    let defense_bytes = fixture(include_str!("fixtures/spec_044/smsg-defense-message.hex"));
    let defense = SmsgDefenseMessage {
        area: 0x1234_5678,
        message: sized_nul(b"hi"),
    };
    assert_eq!(
        SmsgDefenseMessage::decode_body(&defense_bytes).unwrap(),
        defense
    );
    assert_eq!(defense.encoded_body_len().unwrap(), defense_bytes.len());
    assert_eq!(defense.encode_body().unwrap(), defense_bytes);
    assert_all_prefixes_fail(&defense_bytes, SmsgDefenseMessage::decode_body);
}

#[test]
fn defense_message_rejects_trailing_bytes_and_malformed_sized_nul_counts() {
    let trailing = fixture(include_str!(
        "fixtures/spec_044/smsg-defense-message-trailing.hex"
    ));
    assert!(matches!(
        SmsgDefenseMessage::decode_body(&trailing),
        Err(ChatError::Read(ReadError::TrailingBytes {
            remaining: 1,
            ..
        }))
    ));

    let zero_count = fixture(include_str!(
        "fixtures/spec_044/smsg-defense-message-zero-count.hex"
    ));
    assert!(matches!(
        SmsgDefenseMessage::decode_body(&zero_count),
        Err(ChatError::Primitive(
            PrimitiveError::InvalidSizedNulLength { actual: 0 }
        ))
    ));

    let bad_terminator = fixture(include_str!(
        "fixtures/spec_044/smsg-defense-message-non-nul-terminator.hex"
    ));
    assert!(matches!(
        SmsgDefenseMessage::decode_body(&bad_terminator),
        Err(ChatError::Primitive(PrimitiveError::InvalidTerminator {
            actual: b'!',
            ..
        }))
    ));

    let short_span = fixture(include_str!(
        "fixtures/spec_044/smsg-defense-message-count-exceeds-remainder.hex"
    ));
    assert!(matches!(
        SmsgDefenseMessage::decode_body(&short_span),
        Err(ChatError::Primitive(PrimitiveError::Read(
            ReadError::Truncated { .. }
        )))
    ));

    let maximum_count = fixture(include_str!(
        "fixtures/spec_044/smsg-defense-message-count-u32-max.hex"
    ));
    assert!(matches!(
        SmsgDefenseMessage::decode_body(&maximum_count),
        Err(ChatError::Primitive(PrimitiveError::Read(
            ReadError::Truncated { .. } | ReadError::LengthOverflow { .. }
        )))
    ));
}

#[test]
fn motd_literals_preserve_native_signed_count_semantics() {
    let motd_bytes = fixture(include_str!("fixtures/spec_044/smsg-motd-two-lines.hex"));
    let motd = SmsgMotd::try_new(2, vec![cstring(b"A"), cstring(b"xy")]).unwrap();
    assert_eq!(SmsgMotd::decode_body(&motd_bytes).unwrap(), motd);
    assert_eq!(motd.encoded_body_len().unwrap(), motd_bytes.len());
    assert_eq!(motd.encode_body().unwrap(), motd_bytes);
    assert_all_prefixes_fail(&motd_bytes, SmsgMotd::decode_body);

    let empty_motd_bytes = fixture(include_str!("fixtures/spec_044/smsg-motd-zero-lines.hex"));
    let empty_motd = SmsgMotd::try_new(0, Vec::new()).unwrap();
    assert_eq!(
        SmsgMotd::decode_body(&empty_motd_bytes).unwrap(),
        empty_motd
    );
    assert_eq!(
        empty_motd.encoded_body_len().unwrap(),
        empty_motd_bytes.len()
    );
    assert_eq!(empty_motd.encode_body().unwrap(), empty_motd_bytes);
    assert_all_prefixes_fail(&empty_motd_bytes, SmsgMotd::decode_body);

    let negative_motd_bytes = fixture(include_str!(
        "fixtures/spec_044/smsg-motd-negative-count.hex"
    ));
    let negative_motd = SmsgMotd::try_new(0x8000_0000, Vec::new()).unwrap();
    assert_eq!(
        SmsgMotd::decode_body(&negative_motd_bytes).unwrap(),
        negative_motd
    );
    assert_eq!(
        negative_motd.encoded_body_len().unwrap(),
        negative_motd_bytes.len()
    );
    assert_eq!(negative_motd.encode_body().unwrap(), negative_motd_bytes);
    assert_all_prefixes_fail(&negative_motd_bytes, SmsgMotd::decode_body);
}

#[test]
fn motd_exposes_distinct_negative_raw_count_words_after_decode() {
    for (label, bytes, raw_count) in [
        (
            "i32 minimum",
            fixture(include_str!(
                "fixtures/spec_044/smsg-motd-negative-count.hex"
            )),
            0x8000_0000,
        ),
        (
            "u32 maximum",
            fixture(include_str!(
                "fixtures/spec_044/smsg-motd-negative-max-count.hex"
            )),
            u32::MAX,
        ),
    ] {
        let decoded = SmsgMotd::decode_body(&bytes).unwrap();
        let constructed = SmsgMotd::try_new(raw_count, Vec::new()).unwrap();
        assert_eq!(decoded.raw_line_count(), raw_count, "{label}");
        assert_eq!(constructed.raw_line_count(), raw_count, "{label}");
        assert!(decoded.lines().is_empty(), "{label}");
        assert_eq!(
            constructed.encoded_body_len().unwrap(),
            bytes.len(),
            "{label}"
        );
        assert_eq!(constructed.encode_body().unwrap(), bytes, "{label}");
        assert_eq!(decoded, constructed, "{label}");
        assert_all_prefixes_fail(&bytes, SmsgMotd::decode_body);
    }
}

#[test]
fn userlist_add_and_remove_literals_preserve_raw_counts() {
    let add_bytes = fixture(include_str!("fixtures/spec_044/smsg-userlist-add.hex"));
    let add = SmsgUserlistAdd::try_new(
        Guid::new(0x0123_4567_89AB_CDEF),
        0xF1,
        0xA2,
        3,
        cstring(b"zone"),
    )
    .unwrap();
    assert_eq!(SmsgUserlistAdd::decode_body(&add_bytes).unwrap(), add);
    assert_eq!(add.encoded_body_len().unwrap(), add_bytes.len());
    assert_eq!(add.encode_body().unwrap(), add_bytes);
    assert_all_prefixes_fail(&add_bytes, SmsgUserlistAdd::decode_body);

    let add_max_bytes = fixture(include_str!(
        "fixtures/spec_044/smsg-userlist-add-max-count.hex"
    ));
    let add_max = SmsgUserlistAdd::try_new(
        Guid::new(0x0123_4567_89AB_CDEF),
        0xF1,
        0xA2,
        u32::MAX,
        cstring(b"zone"),
    )
    .unwrap();
    assert_eq!(
        SmsgUserlistAdd::decode_body(&add_max_bytes).unwrap(),
        add_max
    );
    assert_eq!(add_max.encoded_body_len().unwrap(), add_max_bytes.len());
    assert_eq!(add_max.encode_body().unwrap(), add_max_bytes);
    assert_all_prefixes_fail(&add_max_bytes, SmsgUserlistAdd::decode_body);

    let remove_bytes = fixture(include_str!("fixtures/spec_044/smsg-userlist-remove.hex"));
    let remove =
        SmsgUserlistRemove::try_new(Guid::new(0x0123_4567_89AB_CDEF), 0xA2, 3, cstring(b"zone"))
            .unwrap();
    assert_eq!(
        SmsgUserlistRemove::decode_body(&remove_bytes).unwrap(),
        remove
    );
    assert_eq!(remove.encoded_body_len().unwrap(), remove_bytes.len());
    assert_eq!(remove.encode_body().unwrap(), remove_bytes);
    assert_all_prefixes_fail(&remove_bytes, SmsgUserlistRemove::decode_body);

    let remove_max_bytes = fixture(include_str!(
        "fixtures/spec_044/smsg-userlist-remove-max-count.hex"
    ));
    let remove_max = SmsgUserlistRemove::try_new(
        Guid::new(0x0123_4567_89AB_CDEF),
        0xA2,
        u32::MAX,
        cstring(b"zone"),
    )
    .unwrap();
    assert_eq!(
        SmsgUserlistRemove::decode_body(&remove_max_bytes).unwrap(),
        remove_max
    );
    assert_eq!(
        remove_max.encoded_body_len().unwrap(),
        remove_max_bytes.len()
    );
    assert_eq!(remove_max.encode_body().unwrap(), remove_max_bytes);
    assert_all_prefixes_fail(&remove_max_bytes, SmsgUserlistRemove::decode_body);
}

#[test]
fn userlist_update_and_empty_notice_literals_match_exact_bodies() {
    let update_bytes = fixture(include_str!("fixtures/spec_044/smsg-userlist-update.hex"));
    let update = SmsgUserlistUpdate::try_new(
        Guid::new(0x0123_4567_89AB_CDEF),
        0xF1,
        0xA2,
        3,
        cstring(b"zone"),
    )
    .unwrap();
    assert_eq!(
        SmsgUserlistUpdate::decode_body(&update_bytes).unwrap(),
        update
    );
    assert_eq!(update.encoded_body_len().unwrap(), update_bytes.len());
    assert_eq!(update.encode_body().unwrap(), update_bytes);
    assert_all_prefixes_fail(&update_bytes, SmsgUserlistUpdate::decode_body);

    let update_max_bytes = fixture(include_str!(
        "fixtures/spec_044/smsg-userlist-update-max-count.hex"
    ));
    let update_max = SmsgUserlistUpdate::try_new(
        Guid::new(0x0123_4567_89AB_CDEF),
        0xF1,
        0xA2,
        u32::MAX,
        cstring(b"zone"),
    )
    .unwrap();
    assert_eq!(
        SmsgUserlistUpdate::decode_body(&update_max_bytes).unwrap(),
        update_max
    );
    assert_eq!(
        update_max.encoded_body_len().unwrap(),
        update_max_bytes.len()
    );
    assert_eq!(update_max.encode_body().unwrap(), update_max_bytes);
    assert_all_prefixes_fail(&update_max_bytes, SmsgUserlistUpdate::decode_body);

    let empty = fixture(include_str!(
        "fixtures/spec_044/smsg-chat-wrong-faction.hex"
    ));
    let wrong_faction = SmsgChatWrongFaction;
    assert_eq!(
        SmsgChatWrongFaction::decode_body(&empty).unwrap(),
        wrong_faction
    );
    assert_eq!(wrong_faction.encoded_body_len(), empty.len());
    assert_eq!(wrong_faction.encode_body().unwrap(), empty);
    assert!(SmsgChatWrongFaction::decode_body(&[0]).is_err());
}

#[test]
fn motd_count_uses_native_signed_cast_and_checks_positive_counts() {
    assert!(matches!(
        SmsgMotd::try_new(2, vec![cstring(b"only one")]),
        Err(ChatError::MotdLineCountMismatch {
            raw_count: 2,
            expected: 2,
            actual: 1,
        })
    ));
    let negative_count = SmsgMotd::decode_body(&[0xFF, 0xFF, 0xFF, 0xFF]).unwrap();
    assert_eq!(negative_count.lines(), &[]);
    assert_eq!(
        negative_count.encode_body().unwrap(),
        [0xFF, 0xFF, 0xFF, 0xFF]
    );
    assert!(matches!(
        SmsgMotd::decode_body(&[0xFF, 0xFF, 0xFF, 0x7F]),
        Err(ChatError::CountExceedsRemaining {
            field: "MOTD lines",
            count: 0x7FFF_FFFF,
            remaining: 0,
        })
    ));
    assert!(matches!(
        SmsgMotd::decode_body(&[2, 0, 0, 0, 0]),
        Err(ChatError::CountExceedsRemaining {
            count: 2,
            remaining: 1,
            ..
        })
    ));
    assert!(matches!(
        SmsgMotd::decode_body(&[0, 0, 0, 0, 0]),
        Err(ChatError::Read(ReadError::TrailingBytes { .. }))
    ));
}

#[test]
fn gm_message_chat_matches_native_gm_default_and_special_routes() {
    let other_bytes = fixture(include_str!(
        "fixtures/spec_044/smsg-gm-messagechat-other.hex"
    ));
    let other = SmsgGmMessageChat::try_new(
        0x00,
        0,
        Guid::new(0x0123_4567_89AB_CDEF),
        0xAABB_CCDD,
        Some(sized_nul(b"GM")),
        SmsgMessageChatRoute::Other {
            target: Guid::new(0xFEDC_BA98_7654_3210),
        },
        sized_nul(b"hi"),
        0xFF,
        None,
    )
    .unwrap();
    assert_eq!(SmsgGmMessageChat::decode_body(&other_bytes).unwrap(), other);
    assert_eq!(other.encoded_body_len().unwrap(), other_bytes.len());
    assert_eq!(other.encode_body().unwrap(), other_bytes);
    assert_all_prefixes_fail(&other_bytes, SmsgGmMessageChat::decode_body);

    let channel_bytes = fixture(include_str!(
        "fixtures/spec_044/smsg-gm-messagechat-channel.hex"
    ));
    let channel = SmsgGmMessageChat::try_new(
        0x11,
        u32::MAX,
        Guid::new(0),
        0,
        Some(sized_nul(b"GM")),
        SmsgMessageChatRoute::Channel {
            channel_name: cstring(b"General"),
            target: Guid::new(u64::MAX),
        },
        sized_nul(b"Yo"),
        0x80,
        None,
    )
    .unwrap();
    assert_eq!(
        SmsgGmMessageChat::decode_body(&channel_bytes).unwrap(),
        channel
    );
    assert_eq!(channel.encoded_body_len().unwrap(), channel_bytes.len());
    assert_eq!(channel.encode_body().unwrap(), channel_bytes);
    assert_all_prefixes_fail(&channel_bytes, SmsgGmMessageChat::decode_body);

    let monster_bytes = fixture(include_str!(
        "fixtures/spec_044/smsg-gm-messagechat-monster.hex"
    ));
    let monster = SmsgGmMessageChat::try_new(
        0x0C,
        0,
        Guid::new(0),
        0,
        None,
        SmsgMessageChatRoute::Monster {
            sender_name: sized_nul(b"npc"),
            target: Guid::new(0),
            target_name: None,
        },
        sized_nul(b"hi"),
        0,
        None,
    )
    .unwrap();
    assert_eq!(
        SmsgGmMessageChat::decode_body(&monster_bytes).unwrap(),
        monster
    );
    assert_eq!(monster.encoded_body_len().unwrap(), monster_bytes.len());
    assert_eq!(monster.encode_body().unwrap(), monster_bytes);
    assert_all_prefixes_fail(&monster_bytes, SmsgGmMessageChat::decode_body);

    assert!(matches!(
        SmsgGmMessageChat::try_new(
            0,
            0,
            Guid::new(0),
            0,
            None,
            SmsgMessageChatRoute::Other {
                target: Guid::new(0)
            },
            sized_nul(b"x"),
            0,
            None,
        ),
        Err(ChatError::InvalidConditionalPresence {
            field: "GM sender name",
            ..
        })
    ));
}

fn gm_chat(
    chat_type: u8,
    route: SmsgMessageChatRoute,
    message: &[u8],
    tag: u8,
    achievement_id: Option<u32>,
) -> Result<SmsgGmMessageChat, ChatError> {
    SmsgGmMessageChat::try_new(
        chat_type,
        0x1122_3344,
        Guid::new(0x0102_0304_0506_0708),
        0xA1B2_C3D4,
        None,
        route,
        sized_nul(message),
        tag,
        achievement_id,
    )
}

#[test]
fn gm_message_chat_rejects_sender_name_count_that_overlaps_route_and_message_suffix() {
    let bytes = fixture(include_str!(
        "fixtures/spec_044/smsg-gm-messagechat-name-count-overlaps-suffix.hex"
    ));
    assert_eq!(bytes.len(), 48);
    assert!(matches!(
        SmsgGmMessageChat::decode_body(&bytes),
        Err(ChatError::Primitive(PrimitiveError::Read(
            ReadError::Truncated {
                needed: 28,
                remaining: 27,
                ..
            }
        )))
    ));
}

#[test]
fn gm_message_chat_foreign_whisper_and_battleground_routes_omit_gm_name() {
    let cases: [(&str, &str, SmsgGmMessageChat, Option<u32>); 4] = [
        (
            "foreign whisper",
            include_str!("fixtures/spec_044/smsg-gm-messagechat-foreign-whisper.hex"),
            gm_chat(
                0x08,
                SmsgMessageChatRoute::ForeignWhisper {
                    sender_name: sized_nul(b"foreign"),
                    target: Guid::new(0x8877_6655_4433_2211),
                },
                b"hello",
                0xA5,
                None,
            )
            .unwrap(),
            None,
        ),
        (
            "battleground type 0x24 with target name",
            include_str!("fixtures/spec_044/smsg-gm-messagechat-battleground-24.hex"),
            gm_chat(
                0x24,
                SmsgMessageChatRoute::BattlegroundSystem {
                    target: Guid::new(0xF123_4567_89AB_CDEF),
                    target_name: Some(sized_nul(b"team")),
                },
                b"BG24",
                0x24,
                None,
            )
            .unwrap(),
            None,
        ),
        (
            "battleground type 0x25 without target name",
            include_str!("fixtures/spec_044/smsg-gm-messagechat-battleground-25.hex"),
            gm_chat(
                0x25,
                SmsgMessageChatRoute::BattlegroundSystem {
                    target: Guid::new(0x0000_0001_0000_0001),
                    target_name: None,
                },
                b"BG25",
                0x25,
                None,
            )
            .unwrap(),
            None,
        ),
        (
            "battleground type 0x26 with target name",
            include_str!("fixtures/spec_044/smsg-gm-messagechat-battleground-26.hex"),
            gm_chat(
                0x26,
                SmsgMessageChatRoute::BattlegroundSystem {
                    target: Guid::new(0xA123_4567_89AB_CDEF),
                    target_name: Some(sized_nul(b"flag")),
                },
                b"BG26",
                0x26,
                None,
            )
            .unwrap(),
            None,
        ),
    ];

    for (label, literal, expected, expected_achievement_id) in cases {
        let bytes = fixture(literal);
        let decoded = SmsgGmMessageChat::decode_body(&bytes).unwrap();
        assert_eq!(SmsgGmMessageChat::OPCODE, 0x03B3);
        assert_eq!(decoded, expected, "{label} independent byte layout");
        assert_eq!(
            decoded.gm_sender_name(),
            None,
            "{label} omits GM sender name"
        );
        assert_eq!(
            decoded.achievement_id(),
            expected_achievement_id,
            "{label} achievement suffix"
        );
        assert_eq!(expected.encoded_body_len().unwrap(), bytes.len(), "{label}");
        assert_eq!(expected.encode_body().unwrap(), bytes, "{label}");
        assert_all_prefixes_fail(&bytes, SmsgGmMessageChat::decode_body);
    }
}

#[test]
fn gm_message_chat_achievement_routes_omit_gm_name_and_keep_tail() {
    let cases: [(u8, &str, u64, u8, u32); 2] = [
        (
            0x30,
            include_str!("fixtures/spec_044/smsg-gm-messagechat-achievement-30.hex"),
            0x8877_6655_4433_2211,
            0xA0,
            0x1122_3344,
        ),
        (
            0x31,
            include_str!("fixtures/spec_044/smsg-gm-messagechat-achievement-31.hex"),
            0xF0E0_D0C0_B0A0_9080,
            0xB1,
            0x89AB_CDEF,
        ),
    ];

    for (chat_type, literal, target, tag, achievement_id) in cases {
        let expected = gm_chat(
            chat_type,
            SmsgMessageChatRoute::Achievement {
                target: Guid::new(target),
            },
            if chat_type == 0x30 { b"ACH0" } else { b"ACH1" },
            tag,
            Some(achievement_id),
        )
        .unwrap();
        let bytes = fixture(literal);
        let decoded = SmsgGmMessageChat::decode_body(&bytes).unwrap();
        assert_eq!(decoded, expected, "achievement type {chat_type:#04x}");
        assert_eq!(decoded.gm_sender_name(), None);
        assert_eq!(decoded.achievement_id(), Some(achievement_id));
        assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
        assert_eq!(expected.encode_body().unwrap(), bytes);
        assert_all_prefixes_fail(&bytes, SmsgGmMessageChat::decode_body);
    }
}

proptest! {
    #[test]
    fn arbitrary_new_spec_044_bodies_never_escape_bounds(bytes in collection::vec(any::<u8>(), 0..300)) {
        if let Ok(message) = CmsgGuildDemote::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = SmsgMotd::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
            prop_assert_eq!(message.encoded_body_len().unwrap(), bytes.len());
        }
        if let Ok(message) = CmsgJoinChannel::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = CmsgLeaveChannel::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = SmsgNotification::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = CmsgChatIgnored::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = SmsgServerMessage::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = SmsgChatPlayerNotFound::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = SmsgChatRestricted::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = SmsgDefenseMessage::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = SmsgMotd::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = SmsgUserlistAdd::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = SmsgUserlistRemove::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = SmsgUserlistUpdate::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = SmsgChatWrongFaction::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
    }
}
