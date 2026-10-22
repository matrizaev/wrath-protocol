//! SPEC-045 independent channel/voice literals, strict body boundaries, and arbitrary-input checks.

use std::collections::BTreeSet;

use proptest::collection;
use proptest::prelude::any;
use proptest::{prop_assert_eq, proptest};
use wrath_protocol::codec::ReadError;
use wrath_protocol::types::{Guid, WireCString};
use wrath_protocol::world::messages::channel::{
    ChannelError, ChannelMember, ChannelNotification, CmsgAddVoiceIgnore, CmsgChannelAnnouncements,
    CmsgChannelBan, CmsgChannelDisplayList, CmsgChannelInvite, CmsgChannelKick, CmsgChannelList,
    CmsgChannelModerator, CmsgChannelMute, CmsgChannelOwner, CmsgChannelPassword,
    CmsgChannelSetOwner, CmsgChannelSilenceAll, CmsgChannelSilenceVoice, CmsgChannelUnban,
    CmsgChannelUnmoderator, CmsgChannelUnmute, CmsgChannelUnsilenceAll, CmsgChannelUnsilenceVoice,
    CmsgChannelVoiceOff, CmsgChannelVoiceOn, CmsgClearChannelWatch, CmsgDeclineChannelInvite,
    CmsgDelVoiceIgnore, CmsgSetActiveVoiceChannel, CmsgSetChannelWatch, CmsgVoiceSessionEnable,
    SmsgAvailableVoiceChannel, SmsgChannelList, SmsgChannelMemberCount, SmsgChannelNotify,
    SmsgComsatConnectFail, SmsgComsatDisconnect, SmsgComsatReconnectTry, SmsgVoiceChatStatus,
    SmsgVoiceParentalControls, SmsgVoiceSessionLeave, SmsgVoiceSessionRosterUpdate,
    SmsgVoiceSetTalkerMuted, SmsgVoicesessionFull, VoiceControl, VoiceRosterMember,
};
use wrath_protocol::world::opcode::{CodecStatus, DirectionClaim, PacketDirection, opcode_info};

const GUID_A: Guid = Guid::new(0x0123_4567_89AB_CDEF);
const GUID_B: Guid = Guid::new(0xFEDC_BA98_7654_3210);
const CLIENT_OPCODES: [u32; 27] = [
    CmsgChannelList::OPCODE,
    CmsgChannelPassword::OPCODE,
    CmsgChannelSetOwner::OPCODE,
    CmsgChannelOwner::OPCODE,
    CmsgChannelModerator::OPCODE,
    CmsgChannelUnmoderator::OPCODE,
    CmsgChannelMute::OPCODE,
    CmsgChannelUnmute::OPCODE,
    CmsgChannelInvite::OPCODE,
    CmsgChannelKick::OPCODE,
    CmsgChannelBan::OPCODE,
    CmsgChannelUnban::OPCODE,
    CmsgChannelAnnouncements::OPCODE,
    CmsgVoiceSessionEnable::OPCODE,
    CmsgChannelSilenceVoice::OPCODE,
    CmsgChannelSilenceAll::OPCODE,
    CmsgChannelUnsilenceVoice::OPCODE,
    CmsgChannelUnsilenceAll::OPCODE,
    CmsgChannelDisplayList::OPCODE,
    CmsgSetActiveVoiceChannel::OPCODE,
    CmsgChannelVoiceOn::OPCODE,
    CmsgChannelVoiceOff::OPCODE,
    CmsgAddVoiceIgnore::OPCODE,
    CmsgDelVoiceIgnore::OPCODE,
    CmsgSetChannelWatch::OPCODE,
    CmsgClearChannelWatch::OPCODE,
    CmsgDeclineChannelInvite::OPCODE,
];
const SERVER_OPCODES: [u16; 13] = [
    SmsgChannelNotify::OPCODE,
    SmsgChannelList::OPCODE,
    SmsgVoiceSessionRosterUpdate::OPCODE,
    SmsgVoiceSessionLeave::OPCODE,
    SmsgVoiceSetTalkerMuted::OPCODE,
    SmsgVoiceParentalControls::OPCODE,
    SmsgChannelMemberCount::OPCODE,
    SmsgAvailableVoiceChannel::OPCODE,
    SmsgComsatReconnectTry::OPCODE,
    SmsgComsatDisconnect::OPCODE,
    SmsgComsatConnectFail::OPCODE,
    SmsgVoiceChatStatus::OPCODE,
    SmsgVoicesessionFull::OPCODE,
];

type NotificationCase = (u8, Vec<u8>, ChannelNotification);

macro_rules! assert_arbitrary_decode_round_trips {
    ($message:ty, $input:expr) => {{
        if let Ok(decoded) = <$message>::decode_body($input) {
            let encoded = decoded
                .encode_body()
                .expect("a successfully decoded body must re-encode");
            prop_assert_eq!(encoded.as_slice(), $input);
            let decoded_again =
                <$message>::decode_body(&encoded).expect("canonical encoded body must decode");
            prop_assert_eq!(decoded_again, decoded);
        }
    }};
}

#[expect(
    clippy::unwrap_used,
    reason = "checked-in SPEC-045 hex literals contain valid two-digit octets"
)]
fn fixture(text: &str) -> Vec<u8> {
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).unwrap())
        .collect()
}

#[expect(
    clippy::unwrap_used,
    reason = "synthetic test C strings exclude interior NUL bytes"
)]
fn cstring(bytes: &[u8]) -> WireCString {
    WireCString::try_from_bytes(bytes).unwrap()
}

fn notification_case(selector: u8, bytes: &str, value: ChannelNotification) -> NotificationCase {
    (selector, fixture(bytes), value)
}

fn one_cstring_decoders_reject(input: &[u8]) -> bool {
    [
        CmsgChannelList::decode_body(input).is_err(),
        CmsgChannelOwner::decode_body(input).is_err(),
        CmsgChannelAnnouncements::decode_body(input).is_err(),
        CmsgChannelDisplayList::decode_body(input).is_err(),
        CmsgChannelVoiceOn::decode_body(input).is_err(),
        CmsgChannelVoiceOff::decode_body(input).is_err(),
        CmsgSetChannelWatch::decode_body(input).is_err(),
        CmsgDeclineChannelInvite::decode_body(input).is_err(),
        CmsgAddVoiceIgnore::decode_body(input).is_err(),
    ]
    .into_iter()
    .all(std::convert::identity)
}

fn two_cstring_decoders_reject(input: &[u8]) -> bool {
    [
        CmsgChannelPassword::decode_body(input).is_err(),
        CmsgChannelSetOwner::decode_body(input).is_err(),
        CmsgChannelModerator::decode_body(input).is_err(),
        CmsgChannelUnmoderator::decode_body(input).is_err(),
        CmsgChannelMute::decode_body(input).is_err(),
        CmsgChannelUnmute::decode_body(input).is_err(),
        CmsgChannelInvite::decode_body(input).is_err(),
        CmsgChannelKick::decode_body(input).is_err(),
        CmsgChannelBan::decode_body(input).is_err(),
        CmsgChannelUnban::decode_body(input).is_err(),
        CmsgChannelSilenceVoice::decode_body(input).is_err(),
        CmsgChannelSilenceAll::decode_body(input).is_err(),
        CmsgChannelUnsilenceVoice::decode_body(input).is_err(),
        CmsgChannelUnsilenceAll::decode_body(input).is_err(),
    ]
    .into_iter()
    .all(std::convert::identity)
}

#[expect(
    clippy::expect_used,
    reason = "test harness reports which expected-success codec stage failed"
)]
#[expect(
    clippy::needless_pass_by_value,
    reason = "expected protocol values are constructed inline at exact-byte call sites"
)]
fn assert_exact<T: std::fmt::Debug + Eq>(
    bytes: &[u8],
    expected: T,
    decode: fn(&[u8]) -> Result<T, ChannelError>,
    encode: impl Fn(&T) -> Result<Vec<u8>, ChannelError>,
    length: impl Fn(&T) -> Result<usize, ChannelError>,
) {
    let decoded = decode(bytes).expect("independent literal must decode");
    assert_eq!(decoded, expected);
    assert_eq!(
        length(&expected).expect("independent expected value has a valid length"),
        bytes.len()
    );
    assert_eq!(
        encode(&expected).expect("independently constructed value must encode"),
        bytes
    );
}

#[expect(
    clippy::expect_used,
    reason = "test prefix slicing is bounded by the literal length"
)]
fn assert_all_prefixes_fail<T>(bytes: &[u8], decode: fn(&[u8]) -> Result<T, ChannelError>) {
    for end in 0..bytes.len() {
        let prefix = bytes.get(..end).expect("prefix is within literal");
        assert!(
            decode(prefix).is_err(),
            "prefix length {end} must be incomplete"
        );
    }
    let mut suffixed = bytes.to_vec();
    suffixed.push(0xEE);
    assert!(
        matches!(
            decode(&suffixed),
            Err(ChannelError::Read(ReadError::TrailingBytes { .. }))
        ),
        "complete body APIs must reject an unwanted suffix"
    );
}

#[test]
#[expect(
    clippy::redundant_closure_for_method_calls,
    reason = "closures normalize differing encoded-length return types for shared helper"
)]
fn client_cstring_request_codecs_share_exact_independent_layouts() {
    let one = fixture(include_str!("fixtures/spec_045/cstring-x.hex"));
    let name = cstring(b"x");

    assert_exact(
        &one,
        CmsgChannelList::new(name.clone()),
        CmsgChannelList::decode_body,
        |v| v.encode_body(),
        |v| v.encoded_body_len(),
    );
    assert_exact(
        &one,
        CmsgChannelOwner::new(name.clone()),
        CmsgChannelOwner::decode_body,
        |v| v.encode_body(),
        |v| v.encoded_body_len(),
    );
    assert_exact(
        &one,
        CmsgChannelAnnouncements::new(name.clone()),
        CmsgChannelAnnouncements::decode_body,
        |v| v.encode_body(),
        |v| v.encoded_body_len(),
    );
    assert_exact(
        &one,
        CmsgChannelDisplayList::new(name.clone()),
        CmsgChannelDisplayList::decode_body,
        |v| v.encode_body(),
        |v| v.encoded_body_len(),
    );
    assert_exact(
        &one,
        CmsgChannelVoiceOn::new(name.clone()),
        CmsgChannelVoiceOn::decode_body,
        |v| v.encode_body(),
        |v| v.encoded_body_len(),
    );
    assert_exact(
        &one,
        CmsgChannelVoiceOff::new(name.clone()),
        CmsgChannelVoiceOff::decode_body,
        |v| v.encode_body(),
        |v| v.encoded_body_len(),
    );
    assert_exact(
        &one,
        CmsgSetChannelWatch::new(name.clone()),
        CmsgSetChannelWatch::decode_body,
        |v| v.encode_body(),
        |v| v.encoded_body_len(),
    );
    assert_exact(
        &one,
        CmsgDeclineChannelInvite::new(name.clone()),
        CmsgDeclineChannelInvite::decode_body,
        |v| v.encode_body(),
        |v| v.encoded_body_len(),
    );
    assert_exact(
        &one,
        CmsgAddVoiceIgnore::new(name),
        CmsgAddVoiceIgnore::decode_body,
        |v| v.encode_body(),
        |v| v.encoded_body_len(),
    );

    for end in 0..one.len() {
        let prefix = one.get(..end).expect("prefix is within fixture");
        assert!(
            one_cstring_decoders_reject(prefix),
            "one-CString prefix {end} is incomplete"
        );
    }
    let mut suffixed = one;
    suffixed.push(0xEE);
    assert!(one_cstring_decoders_reject(&suffixed));
    assert!(matches!(
        CmsgChannelList::decode_body(&[0x78]),
        Err(ChannelError::Read(ReadError::MissingTerminator { .. }))
    ));
}

#[test]
#[expect(
    clippy::redundant_closure_for_method_calls,
    reason = "closures normalize differing encoded-length return types for shared helper"
)]
fn client_two_cstring_administration_and_voice_requests_have_exact_order() {
    let bytes = fixture(include_str!("fixtures/spec_045/cstrings-x-y.hex"));
    let x = cstring(b"x");
    let y = cstring(b"y");

    assert_exact(
        &bytes,
        CmsgChannelPassword::new(x.clone(), y.clone()),
        CmsgChannelPassword::decode_body,
        |v| v.encode_body(),
        |v| v.encoded_body_len(),
    );
    assert_exact(
        &bytes,
        CmsgChannelSetOwner::new(x.clone(), y.clone()),
        CmsgChannelSetOwner::decode_body,
        |v| v.encode_body(),
        |v| v.encoded_body_len(),
    );
    assert_exact(
        &bytes,
        CmsgChannelModerator::new(x.clone(), y.clone()),
        CmsgChannelModerator::decode_body,
        |v| v.encode_body(),
        |v| v.encoded_body_len(),
    );
    assert_exact(
        &bytes,
        CmsgChannelUnmoderator::new(x, y),
        CmsgChannelUnmoderator::decode_body,
        |v| v.encode_body(),
        |v| v.encoded_body_len(),
    );
    for end in 0..bytes.len() {
        let prefix = bytes.get(..end).expect("prefix is within fixture");
        assert!(
            two_cstring_decoders_reject(prefix),
            "two-CString prefix {end} is incomplete"
        );
    }
    let mut suffixed = bytes;
    suffixed.push(0xEE);
    assert!(two_cstring_decoders_reject(&suffixed));
}

#[test]
#[expect(
    clippy::redundant_closure_for_method_calls,
    reason = "closures normalize differing encoded-length return types for shared helper"
)]
fn client_two_cstring_moderation_and_voice_requests_have_exact_order() {
    let bytes = fixture(include_str!("fixtures/spec_045/cstrings-x-y.hex"));
    let x = cstring(b"x");
    let y = cstring(b"y");

    assert_exact(
        &bytes,
        CmsgChannelMute::new(x.clone(), y.clone()),
        CmsgChannelMute::decode_body,
        |v| v.encode_body(),
        |v| v.encoded_body_len(),
    );
    assert_exact(
        &bytes,
        CmsgChannelUnmute::new(x.clone(), y.clone()),
        CmsgChannelUnmute::decode_body,
        |v| v.encode_body(),
        |v| v.encoded_body_len(),
    );
    assert_exact(
        &bytes,
        CmsgChannelInvite::new(x.clone(), y.clone()),
        CmsgChannelInvite::decode_body,
        |v| v.encode_body(),
        |v| v.encoded_body_len(),
    );
    assert_exact(
        &bytes,
        CmsgChannelKick::new(x.clone(), y.clone()),
        CmsgChannelKick::decode_body,
        |v| v.encode_body(),
        |v| v.encoded_body_len(),
    );
    assert_exact(
        &bytes,
        CmsgChannelBan::new(x.clone(), y.clone()),
        CmsgChannelBan::decode_body,
        |v| v.encode_body(),
        |v| v.encoded_body_len(),
    );
    assert_exact(
        &bytes,
        CmsgChannelUnban::new(x.clone(), y.clone()),
        CmsgChannelUnban::decode_body,
        |v| v.encode_body(),
        |v| v.encoded_body_len(),
    );
    assert_exact(
        &bytes,
        CmsgChannelSilenceVoice::new(x.clone(), y.clone()),
        CmsgChannelSilenceVoice::decode_body,
        |v| v.encode_body(),
        |v| v.encoded_body_len(),
    );
    assert_exact(
        &bytes,
        CmsgChannelSilenceAll::new(x.clone(), y.clone()),
        CmsgChannelSilenceAll::decode_body,
        |v| v.encode_body(),
        |v| v.encoded_body_len(),
    );
    assert_exact(
        &bytes,
        CmsgChannelUnsilenceVoice::new(x.clone(), y.clone()),
        CmsgChannelUnsilenceVoice::decode_body,
        |v| v.encode_body(),
        |v| v.encoded_body_len(),
    );
    assert_exact(
        &bytes,
        CmsgChannelUnsilenceAll::new(x, y),
        CmsgChannelUnsilenceAll::decode_body,
        |v| v.encode_body(),
        |v| v.encoded_body_len(),
    );

    assert_all_prefixes_fail(&bytes, CmsgChannelPassword::decode_body);
}

#[test]
fn empty_body_messages_have_exact_lengths_and_reject_suffixes() {
    let empty = fixture(include_str!("fixtures/spec_045/empty.hex"));
    for (label, decoded) in [
        (
            "clear-watch",
            CmsgClearChannelWatch::decode_body(&empty).map(|_| 0_u8),
        ),
        (
            "reconnect",
            SmsgComsatReconnectTry::decode_body(&empty).map(|_| 1_u8),
        ),
        (
            "disconnect",
            SmsgComsatDisconnect::decode_body(&empty).map(|_| 2_u8),
        ),
        (
            "connect-fail",
            SmsgComsatConnectFail::decode_body(&empty).map(|_| 3_u8),
        ),
        (
            "session-full",
            SmsgVoicesessionFull::decode_body(&empty).map(|_| 4_u8),
        ),
    ] {
        assert!(decoded.is_ok(), "{label}: native action has empty body");
    }
    for (label, length) in [
        ("clear-watch", CmsgClearChannelWatch.encoded_body_len()),
        ("reconnect", SmsgComsatReconnectTry.encoded_body_len()),
        ("disconnect", SmsgComsatDisconnect.encoded_body_len()),
        ("connect-fail", SmsgComsatConnectFail.encoded_body_len()),
        ("session-full", SmsgVoicesessionFull.encoded_body_len()),
    ] {
        assert_eq!(length, empty.len(), "{label} exact empty-body length");
    }
    for (label, encoded) in [
        ("clear-watch", CmsgClearChannelWatch.encode_body()),
        ("reconnect", SmsgComsatReconnectTry.encode_body()),
        ("disconnect", SmsgComsatDisconnect.encode_body()),
        ("connect-fail", SmsgComsatConnectFail.encode_body()),
        ("session-full", SmsgVoicesessionFull.encode_body()),
    ] {
        assert_eq!(
            encoded.expect("empty body allocates"),
            Vec::<u8>::new(),
            "{label} native body is empty"
        );
    }
    for (label, decoded) in [
        (
            "clear-watch",
            CmsgClearChannelWatch::decode_body(&[0xEE]).map(|_| ()),
        ),
        (
            "reconnect",
            SmsgComsatReconnectTry::decode_body(&[0xEE]).map(|_| ()),
        ),
        (
            "disconnect",
            SmsgComsatDisconnect::decode_body(&[0xEE]).map(|_| ()),
        ),
        (
            "connect-fail",
            SmsgComsatConnectFail::decode_body(&[0xEE]).map(|_| ()),
        ),
        (
            "session-full",
            SmsgVoicesessionFull::decode_body(&[0xEE]).map(|_| ()),
        ),
    ] {
        assert!(
            matches!(
                decoded,
                Err(ChannelError::Read(ReadError::TrailingBytes { .. }))
            ),
            "{label} rejects nonempty body"
        );
    }
}

#[test]
#[expect(
    clippy::redundant_closure_for_method_calls,
    reason = "closures normalize fixed body methods for shared exact-byte helper"
)]
fn fixed_scalar_voice_fields_match_native_bytes() {
    let enable_values = fixture(include_str!(
        "fixtures/spec_045/voice-session-enable-raw-values.hex"
    ));
    let expected = CmsgVoiceSessionEnable {
        control: VoiceControl {
            voice_enabled: 0x80,
            microphone_enabled: 0xFE,
        },
    };
    assert_exact(
        &enable_values,
        expected,
        CmsgVoiceSessionEnable::decode_body,
        |v| v.encode_body(),
        |v| Ok(v.encoded_body_len()),
    );
    assert_all_prefixes_fail(&enable_values, CmsgVoiceSessionEnable::decode_body);

    let status = fixture(include_str!("fixtures/spec_045/voice-chat-status.hex"));
    assert_exact(
        &status,
        SmsgVoiceChatStatus { status: 0xA5 },
        SmsgVoiceChatStatus::decode_body,
        |v| v.encode_body(),
        |v| Ok(v.encoded_body_len()),
    );
    assert_all_prefixes_fail(&status, SmsgVoiceChatStatus::decode_body);
    assert!(matches!(
        SmsgVoiceChatStatus::decode_body(&[0xA5, 0]),
        Err(ChannelError::Read(ReadError::TrailingBytes { .. }))
    ));

    let parental = fixture(include_str!(
        "fixtures/spec_045/voice-parental-controls.hex"
    ));
    assert_exact(
        &parental,
        SmsgVoiceParentalControls {
            voice_chat_value: 0xA5,
            microphone_value: 0x5A,
        },
        SmsgVoiceParentalControls::decode_body,
        |v| v.encode_body(),
        |v| Ok(v.encoded_body_len()),
    );
    assert_all_prefixes_fail(&parental, SmsgVoiceParentalControls::decode_body);
}

#[test]
#[expect(
    clippy::redundant_closure_for_method_calls,
    reason = "closures normalize fixed body methods for shared exact-byte helper"
)]
fn guid_voice_messages_preserve_full_little_endian_identifiers() {
    let one_guid = fixture(include_str!("fixtures/spec_045/guid-a.hex"));
    assert_exact(
        &one_guid,
        CmsgDelVoiceIgnore { player: GUID_A },
        CmsgDelVoiceIgnore::decode_body,
        |v| v.encode_body(),
        |v| Ok(v.encoded_body_len()),
    );
    assert_all_prefixes_fail(&one_guid, CmsgDelVoiceIgnore::decode_body);
    let one_guid_and_status = fixture(include_str!("fixtures/spec_045/guid-a-u8.hex"));
    assert_exact(
        &one_guid_and_status,
        SmsgVoiceSetTalkerMuted {
            player: GUID_A,
            muted_value: 0x5A,
        },
        SmsgVoiceSetTalkerMuted::decode_body,
        |v| v.encode_body(),
        |v| Ok(v.encoded_body_len()),
    );
    assert_all_prefixes_fail(&one_guid_and_status, SmsgVoiceSetTalkerMuted::decode_body);

    let pair = fixture(include_str!("fixtures/spec_045/guid-a-b.hex"));
    assert_exact(
        &pair,
        SmsgVoiceSessionLeave {
            talker: GUID_A,
            session: GUID_B,
        },
        SmsgVoiceSessionLeave::decode_body,
        |v| v.encode_body(),
        |v| Ok(v.encoded_body_len()),
    );
    assert_all_prefixes_fail(&pair, SmsgVoiceSessionLeave::decode_body);
}

#[test]
#[expect(
    clippy::redundant_closure_for_method_calls,
    reason = "closures normalize differing encoded-length return types for shared helper"
)]
fn active_voice_channel_and_available_session_use_native_field_order() {
    let active = fixture(include_str!("fixtures/spec_045/active-voice-channel.hex"));
    assert_exact(
        &active,
        CmsgSetActiveVoiceChannel::new(0x1234_5678, cstring(b"x")),
        CmsgSetActiveVoiceChannel::decode_body,
        |v| v.encode_body(),
        |v| v.encoded_body_len(),
    );

    assert_all_prefixes_fail(&active, CmsgSetActiveVoiceChannel::decode_body);

    let available = fixture(include_str!(
        "fixtures/spec_045/available-voice-channel.hex"
    ));
    assert_all_prefixes_fail(&available, SmsgAvailableVoiceChannel::decode_body);
    let expected = SmsgAvailableVoiceChannel::try_new(GUID_A, 0x44, cstring(b"x"), GUID_B)
        .expect("short native name fits");
    assert_exact(
        &available,
        expected,
        SmsgAvailableVoiceChannel::decode_body,
        |v| v.encode_body(),
        |v| v.encoded_body_len(),
    );
}

#[test]
#[expect(
    clippy::redundant_closure_for_method_calls,
    reason = "closures normalize differing encoded-length return types for shared helper"
)]
fn channel_member_count_reply_preserves_raw_flags_and_count() {
    let bytes = fixture(include_str!("fixtures/spec_045/channel-member-count.hex"));
    let expected = SmsgChannelMemberCount::try_new(cstring(b"x"), 0xA5, 0x1234_5678)
        .expect("short native name fits");
    assert_exact(
        &bytes,
        expected,
        SmsgChannelMemberCount::decode_body,
        |v| v.encode_body(),
        |v| v.encoded_body_len(),
    );
    assert_all_prefixes_fail(&bytes, SmsgChannelMemberCount::decode_body);
}

#[test]
#[expect(
    clippy::redundant_closure_for_method_calls,
    reason = "closures normalize differing encoded-length return types for shared helper"
)]
fn channel_lists_preserve_selector_raw_flags_order_and_member_count() {
    let members = vec![
        ChannelMember {
            guid: GUID_A,
            flags: 0xA5,
        },
        ChannelMember {
            guid: GUID_B,
            flags: 0x5A,
        },
    ];
    for (label, path, display) in [
        ("regular", "channel-list-two-members.hex", 0),
        ("display", "channel-display-list-two-members.hex", 1),
    ] {
        let bytes = match path {
            "channel-list-two-members.hex" => fixture(include_str!(
                "fixtures/spec_045/channel-list-two-members.hex"
            )),
            _ => fixture(include_str!(
                "fixtures/spec_045/channel-display-list-two-members.hex"
            )),
        };
        let expected = SmsgChannelList::try_new(display, cstring(b"x"), 0x80, members.clone())
            .expect("two records fit u32 count");
        assert_exact(
            &bytes,
            expected,
            SmsgChannelList::decode_body,
            |v| v.encode_body(),
            |v| v.encoded_body_len(),
        );
        for end in 0..bytes.len() {
            assert!(
                SmsgChannelList::decode_body(&bytes[..end]).is_err(),
                "{label} prefix {end}"
            );
        }
    }

    let empty = fixture(include_str!("fixtures/spec_045/channel-list-empty.hex"));
    let empty_expected = SmsgChannelList::try_new(0, cstring(b"x"), 0x80, Vec::new())
        .expect("empty member list is valid");
    assert_exact(
        &empty,
        empty_expected,
        SmsgChannelList::decode_body,
        |v| v.encode_body(),
        |v| v.encoded_body_len(),
    );

    assert_all_prefixes_fail(&empty, SmsgChannelList::decode_body);

    let impossible_regular = [0x00, 0x78, 0x00, 0x80, 0xFF, 0xFF, 0xFF, 0x7F];
    assert!(matches!(
        SmsgChannelList::decode_body(&impossible_regular),
        Err(ChannelError::CountExceedsRemaining {
            count: 0x7FFF_FFFF,
            remaining: 0,
            ..
        })
    ));
    let impossible_display = [0x01, 0x78, 0x00, 0x80, 0xFF, 0xFF, 0xFF, 0x7F];
    assert!(matches!(
        SmsgChannelList::decode_body(&impossible_display),
        Err(ChannelError::CountExceedsRemaining {
            count: 0x7FFF_FFFF,
            remaining: 0,
            ..
        })
    ));
    let zero_count_with_suffix = [0x00, 0x78, 0x00, 0x80, 0, 0, 0, 0, 0xEE];
    assert!(matches!(
        SmsgChannelList::decode_body(&zero_count_with_suffix),
        Err(ChannelError::Read(ReadError::TrailingBytes { .. }))
    ));
}

#[test]
fn channel_lists_preserve_high_bit_count_with_native_signed_loops_in_both_modes() {
    for (label, display, bytes) in [
        (
            "regular",
            0,
            fixture(include_str!(
                "fixtures/spec_045/channel-list-high-bit-count.hex"
            )),
        ),
        (
            "display",
            1,
            fixture(include_str!(
                "fixtures/spec_045/channel-display-list-high-bit-count.hex"
            )),
        ),
    ] {
        let decoded = SmsgChannelList::decode_body(&bytes)
            .expect("native signed list loops skip high-bit counts");
        assert_eq!(decoded.display_mode(), display, "{label} selector");
        assert_eq!(decoded.member_count(), 0x8000_0000, "{label} count");
        assert_eq!(
            decoded.members(),
            [],
            "{label} high-bit count skips records"
        );
        assert_eq!(
            decoded
                .encoded_body_len()
                .expect("raw high-bit count has valid size"),
            bytes.len(),
            "{label} high-bit count size"
        );
        assert_eq!(
            decoded.encode_body().expect("raw count re-encodes"),
            bytes,
            "{label} high-bit count is preserved"
        );
        assert_all_prefixes_fail(&bytes, SmsgChannelList::decode_body);
    }
}

#[test]
#[expect(
    clippy::redundant_closure_for_method_calls,
    reason = "closures normalize differing encoded-length return types for shared helper"
)]
fn voice_roster_fixture_covers_asymmetric_network_fields_and_remote_record() {
    let bytes = fixture(include_str!(
        "fixtures/spec_045/voice-session-roster-one-remote.hex"
    ));
    let remote = VoiceRosterMember {
        player: GUID_A,
        priority: 0x99,
        talker_priority: 0xAA,
        flags: 0xBB,
    };
    let expected = SmsgVoiceSessionRosterUpdate::try_new(
        GUID_A,
        0x1234,
        0x56,
        cstring(b"x"),
        [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
        0xC000_020A,
        0xBEEF,
        2,
        GUID_B,
        0x77,
        0x88,
        vec![remote],
    )
    .expect("one remote member matches count two");
    assert_exact(
        &bytes,
        expected,
        SmsgVoiceSessionRosterUpdate::decode_body,
        |v| v.encode_body(),
        |v| v.encoded_body_len(),
    );
    assert_all_prefixes_fail(&bytes, SmsgVoiceSessionRosterUpdate::decode_body);

    let too_many = [
        0xEF, 0xCD, 0xAB, 0x89, 0x67, 0x45, 0x23, 0x01, 0x34, 0x12, 0x56, 0x78, 0, 0, 1, 2, 3, 4,
        5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 10, 2, 0, 0xC0, 0xEF, 0xBE, 42,
    ];
    assert!(matches!(
        SmsgVoiceSessionRosterUpdate::decode_body(&too_many),
        Err(ChannelError::VoiceRosterCountTooLarge {
            count: 42,
            maximum: 41
        })
    ));
    assert!(matches!(
        SmsgVoiceSessionRosterUpdate::try_new(
            GUID_A,
            0,
            0,
            cstring(b"x"),
            [0; 16],
            0,
            0,
            2,
            GUID_B,
            0,
            0,
            Vec::new()
        ),
        Err(ChannelError::VoiceRosterMemberCountMismatch { .. })
    ));
}

#[test]
#[expect(
    clippy::redundant_closure_for_method_calls,
    reason = "closures normalize fixed body methods for shared exact-byte helper"
)]
fn voice_roster_zero_and_native_capacity_boundaries() {
    let empty_bytes = fixture(include_str!(
        "fixtures/spec_045/voice-session-roster-zero.hex"
    ));
    let empty = SmsgVoiceSessionRosterUpdate::try_new(
        GUID_A,
        0x1234,
        0x56,
        cstring(b"x"),
        [0; 16],
        0x1020_3040,
        0x3344,
        0,
        GUID_B,
        0x77,
        0x88,
        Vec::new(),
    )
    .expect("zero count has no remote records");
    assert_exact(
        &empty_bytes,
        empty,
        SmsgVoiceSessionRosterUpdate::decode_body,
        |v| v.encode_body(),
        |v| v.encoded_body_len(),
    );
    assert_all_prefixes_fail(&empty_bytes, SmsgVoiceSessionRosterUpdate::decode_body);

    let remote = VoiceRosterMember {
        player: GUID_A,
        priority: 0xA5,
        talker_priority: 0xC3,
        flags: 0x3C,
    };
    let maximum_bytes = fixture(include_str!(
        "fixtures/spec_045/voice-session-roster-maximum.hex"
    ));
    let maximum_members = (0_u64..40)
        .map(|index| {
            let index_octet = u8::try_from(index).expect("maximum roster index fits u8");
            VoiceRosterMember {
                player: Guid::new(0x0102_0304_0506_0700 | index),
                priority: 0x80_u8.wrapping_add(index_octet),
                talker_priority: 0xC0_u8.wrapping_add(index_octet),
                flags: 0xF0 ^ index_octet,
            }
        })
        .collect();
    let maximum = SmsgVoiceSessionRosterUpdate::try_new(
        Guid::new(0x8877_6655_4433_2211),
        0xA1B2,
        0xC3,
        cstring(b"max"),
        [
            0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1A, 0x1B, 0x1C, 0x1D,
            0x1E, 0x1F,
        ],
        0xC0A8_0102,
        0xD4E5,
        SmsgVoiceSessionRosterUpdate::MAX_MEMBER_COUNT,
        Guid::new(0xFFEE_DDCC_BBAA_9988),
        0xF1,
        0xF2,
        maximum_members,
    )
    .expect("native fixed array holds forty remote records");
    assert_eq!(maximum_bytes.len(), 488);
    assert_exact(
        &maximum_bytes,
        maximum,
        SmsgVoiceSessionRosterUpdate::decode_body,
        |value| value.encode_body(),
        |value| value.encoded_body_len(),
    );
    assert_all_prefixes_fail(&maximum_bytes, SmsgVoiceSessionRosterUpdate::decode_body);

    let over_max = SmsgVoiceSessionRosterUpdate::try_new(
        GUID_A,
        0,
        0,
        cstring(b"x"),
        [0; 16],
        0,
        0,
        42,
        GUID_B,
        0,
        0,
        vec![remote; 41],
    );
    assert!(matches!(
        over_max,
        Err(ChannelError::VoiceRosterCountTooLarge {
            count: 42,
            maximum: 41
        })
    ));
}

#[test]
fn voice_roster_debug_redacts_session_key() {
    let key = [0xA7; 16];
    let roster = SmsgVoiceSessionRosterUpdate::try_new(
        GUID_A,
        0,
        0,
        cstring(b"x"),
        key,
        0,
        0,
        0,
        GUID_B,
        0,
        0,
        Vec::new(),
    )
    .expect("empty roster has no remote entries");
    let debug = format!("{roster:?}");

    assert!(
        debug.contains("key: \"[REDACTED]\""),
        "Debug marks key redacted"
    );
    assert!(
        !debug.contains(&format!("{key:?}")),
        "Debug must not expose key bytes"
    );
    assert_eq!(
        roster.key(),
        &key,
        "key remains available through explicit accessor"
    );
}

fn notification_cases_first() -> Vec<NotificationCase> {
    vec![
        notification_case(
            0,
            include_str!("fixtures/spec_045/channel-notify-joined.hex"),
            ChannelNotification::Joined { player: GUID_A },
        ),
        notification_case(
            1,
            include_str!("fixtures/spec_045/notify-01-left.hex"),
            ChannelNotification::Left { player: GUID_B },
        ),
        notification_case(
            2,
            include_str!("fixtures/spec_045/channel-notify-you-joined-no-extra.hex"),
            ChannelNotification::YouJoined {
                flags: 0xA5,
                zone_channel_id: 0x1122_3344,
                channel_flags: 0x5566_7788,
                extra_text: None,
            },
        ),
        notification_case(
            2,
            include_str!("fixtures/spec_045/channel-notify-you-joined-extra.hex"),
            ChannelNotification::YouJoined {
                flags: 0xA5,
                zone_channel_id: 0x1122_3344,
                channel_flags: 0x5566_7788,
                extra_text: Some(cstring(b"y")),
            },
        ),
        notification_case(
            3,
            include_str!("fixtures/spec_045/notify-03-you-left.hex"),
            ChannelNotification::YouLeft {
                zone_channel_id: 0x0102_0304,
                suspended: 0xFE,
            },
        ),
        notification_case(
            4,
            include_str!("fixtures/spec_045/notify-04-wrong-password.hex"),
            ChannelNotification::WrongPassword,
        ),
        notification_case(
            5,
            include_str!("fixtures/spec_045/notify-05-not-member.hex"),
            ChannelNotification::NotMember,
        ),
    ]
}

fn notification_cases_second() -> Vec<NotificationCase> {
    vec![
        notification_case(
            6,
            include_str!("fixtures/spec_045/notify-06-not-moderator.hex"),
            ChannelNotification::NotModerator,
        ),
        notification_case(
            7,
            include_str!("fixtures/spec_045/notify-07-password-changed.hex"),
            ChannelNotification::PasswordChanged { player: GUID_A },
        ),
        notification_case(
            8,
            include_str!("fixtures/spec_045/notify-08-owner-changed.hex"),
            ChannelNotification::OwnerChanged { player: GUID_B },
        ),
        notification_case(
            9,
            include_str!("fixtures/spec_045/notify-09-player-not-found.hex"),
            ChannelNotification::PlayerNotFound {
                player_name: cstring(b"y"),
            },
        ),
        notification_case(
            10,
            include_str!("fixtures/spec_045/notify-0A-not-owner.hex"),
            ChannelNotification::NotOwner,
        ),
        notification_case(
            11,
            include_str!("fixtures/spec_045/notify-0B-channel-owner.hex"),
            ChannelNotification::ChannelOwner {
                owner_name: cstring(b"y"),
            },
        ),
        notification_case(
            12,
            include_str!("fixtures/spec_045/notify-0C-mode-change.hex"),
            ChannelNotification::ModeChange {
                player: GUID_A,
                old_flags: 0xA5,
                new_flags: 0x5A,
            },
        ),
    ]
}

fn notification_cases_third() -> Vec<NotificationCase> {
    vec![
        notification_case(
            13,
            include_str!("fixtures/spec_045/notify-0D-announcements-on.hex"),
            ChannelNotification::AnnouncementsOn { player: GUID_A },
        ),
        notification_case(
            14,
            include_str!("fixtures/spec_045/notify-0E-announcements-off.hex"),
            ChannelNotification::AnnouncementsOff { player: GUID_B },
        ),
        notification_case(
            15,
            include_str!("fixtures/spec_045/notify-0F-moderation-on.hex"),
            ChannelNotification::ModerationOn { player: GUID_A },
        ),
        notification_case(
            16,
            include_str!("fixtures/spec_045/notify-10-moderation-off.hex"),
            ChannelNotification::ModerationOff { player: GUID_B },
        ),
        notification_case(
            17,
            include_str!("fixtures/spec_045/notify-11-muted.hex"),
            ChannelNotification::Muted,
        ),
        notification_case(
            18,
            include_str!("fixtures/spec_045/notify-12-player-kicked.hex"),
            ChannelNotification::PlayerKicked {
                affected: GUID_A,
                actor: GUID_B,
            },
        ),
    ]
}

fn notification_cases_fourth() -> Vec<NotificationCase> {
    vec![
        notification_case(
            19,
            include_str!("fixtures/spec_045/notify-13-banned.hex"),
            ChannelNotification::Banned,
        ),
        notification_case(
            20,
            include_str!("fixtures/spec_045/notify-14-player-banned.hex"),
            ChannelNotification::PlayerBanned {
                affected: GUID_A,
                actor: GUID_B,
            },
        ),
        notification_case(
            21,
            include_str!("fixtures/spec_045/notify-15-player-unbanned.hex"),
            ChannelNotification::PlayerUnbanned {
                affected: GUID_B,
                actor: GUID_A,
            },
        ),
        notification_case(
            22,
            include_str!("fixtures/spec_045/notify-16-player-not-banned.hex"),
            ChannelNotification::PlayerNotBanned {
                player_name: cstring(b"y"),
            },
        ),
        notification_case(
            23,
            include_str!("fixtures/spec_045/notify-17-player-already-member.hex"),
            ChannelNotification::PlayerAlreadyMember { player: GUID_A },
        ),
        notification_case(
            24,
            include_str!("fixtures/spec_045/notify-18-invite.hex"),
            ChannelNotification::Invite { inviter: GUID_B },
        ),
    ]
}

fn notification_cases_fifth() -> Vec<NotificationCase> {
    vec![
        notification_case(
            25,
            include_str!("fixtures/spec_045/notify-19-invite-wrong-faction.hex"),
            ChannelNotification::InviteWrongFaction,
        ),
        notification_case(
            26,
            include_str!("fixtures/spec_045/notify-1A-wrong-faction.hex"),
            ChannelNotification::WrongFaction,
        ),
        notification_case(
            27,
            include_str!("fixtures/spec_045/notify-1B-invalid-name.hex"),
            ChannelNotification::InvalidName,
        ),
        notification_case(
            28,
            include_str!("fixtures/spec_045/notify-1C-not-moderated.hex"),
            ChannelNotification::NotModerated,
        ),
        notification_case(
            29,
            include_str!("fixtures/spec_045/notify-1D-player-invited.hex"),
            ChannelNotification::PlayerInvited {
                player_name: cstring(b"y"),
            },
        ),
        notification_case(
            30,
            include_str!("fixtures/spec_045/notify-1E-player-invite-banned.hex"),
            ChannelNotification::PlayerInviteBanned {
                player_name: cstring(b"y"),
            },
        ),
    ]
}

fn notification_cases_sixth() -> Vec<NotificationCase> {
    vec![
        notification_case(
            31,
            include_str!("fixtures/spec_045/notify-1F-throttled.hex"),
            ChannelNotification::Throttled,
        ),
        notification_case(
            32,
            include_str!("fixtures/spec_045/notify-20-not-in-area.hex"),
            ChannelNotification::NotInArea,
        ),
        notification_case(
            33,
            include_str!("fixtures/spec_045/notify-21-not-in-lfg.hex"),
            ChannelNotification::NotInLfg,
        ),
        notification_case(
            34,
            include_str!("fixtures/spec_045/notify-22-voice-on.hex"),
            ChannelNotification::VoiceOn { player: GUID_A },
        ),
        notification_case(
            35,
            include_str!("fixtures/spec_045/notify-23-voice-off.hex"),
            ChannelNotification::VoiceOff { player: GUID_B },
        ),
        notification_case(
            36,
            include_str!("fixtures/spec_045/notify-24-native-case.hex"),
            ChannelNotification::NativeCase36 { player: GUID_A },
        ),
    ]
}

#[test]
#[expect(
    clippy::redundant_closure_for_method_calls,
    reason = "closures normalize differing encoded-length return types for shared helper"
)]
fn channel_notification_selector_matrix_has_independent_exact_bytes() {
    for (selector, bytes, notification) in notification_cases_first()
        .into_iter()
        .chain(notification_cases_second())
        .chain(notification_cases_third())
        .chain(notification_cases_fourth())
        .chain(notification_cases_fifth())
        .chain(notification_cases_sixth())
    {
        let expected = SmsgChannelNotify::try_new(cstring(b"x"), notification)
            .expect("known variant is valid");
        let decoded = SmsgChannelNotify::decode_body(&bytes).expect("selector fixture decodes");
        assert_eq!(decoded, expected, "selector {selector}");
        assert_eq!(decoded.notification().selector(), selector);
        assert_eq!(
            decoded.encoded_body_len().expect("valid length"),
            bytes.len()
        );
        assert_eq!(decoded.encode_body().expect("known branch encodes"), bytes);
        let mut suffixed = bytes.clone();
        suffixed.push(0xEE);
        assert!(
            SmsgChannelNotify::decode_body(&suffixed).is_err(),
            "selector {selector} rejects suffix"
        );
        for end in 0..bytes.len() {
            let prefix = &bytes[..end];
            let result = SmsgChannelNotify::decode_body(prefix);
            let fixed_joined_prefix = selector == 2 && end == 12;
            if fixed_joined_prefix {
                assert!(
                    result.is_ok(),
                    "selector 2 fixed fields admit absent optional text"
                );
            } else {
                assert!(
                    result.is_err(),
                    "selector {selector} prefix {end} is incomplete"
                );
            }
        }
    }

    let unknown_bytes = fixture(include_str!("fixtures/spec_045/channel-notify-unknown.hex"));
    let unknown = ChannelNotification::Unknown {
        selector: 0xFE,
        payload: vec![0xDE, 0xAD],
    };
    let expected = SmsgChannelNotify::try_new(cstring(b"x"), unknown)
        .expect("unknown selector remains representable");
    assert_exact(
        &unknown_bytes,
        expected,
        SmsgChannelNotify::decode_body,
        |v| v.encode_body(),
        |v| v.encoded_body_len(),
    );
    for end in 0..unknown_bytes.len() {
        let prefix = unknown_bytes.get(..end).expect("unknown prefix is bounded");
        assert_eq!(
            SmsgChannelNotify::decode_body(prefix).is_ok(),
            end >= 3,
            "unknown selector prefix {end}"
        );
    }
}

#[test]
fn native_bounded_strings_enforce_capacity_including_terminator() {
    let accepted = cstring(&[b'X'; 127]);
    let rejected = cstring(&[b'X'; 128]);
    assert!(SmsgChannelMemberCount::try_new(accepted.clone(), 0, 0).is_ok());
    assert!(SmsgChannelMemberCount::try_new(rejected.clone(), 0, 0).is_err());
    assert!(SmsgChannelNotify::try_new(accepted, ChannelNotification::Muted).is_ok());
    assert!(SmsgChannelNotify::try_new(rejected, ChannelNotification::Muted).is_err());

    let mut accepted_member_count = vec![b'X'; 127];
    accepted_member_count.extend_from_slice(&[0, 0xA5, 0x78, 0x56, 0x34, 0x12]);
    assert!(SmsgChannelMemberCount::decode_body(&accepted_member_count).is_ok());
    let mut rejected_member_count = vec![b'X'; 128];
    rejected_member_count.extend_from_slice(&[0, 0xA5, 0x78, 0x56, 0x34, 0x12]);
    assert!(matches!(
        SmsgChannelMemberCount::decode_body(&rejected_member_count),
        Err(ChannelError::Read(ReadError::MissingTerminator { .. }))
    ));

    let accepted_extra = cstring(&[b'Y'; 515]);
    let rejected_extra = cstring(&[b'Y'; 516]);
    assert!(
        SmsgChannelNotify::try_new(
            cstring(b"x"),
            ChannelNotification::PlayerNotFound {
                player_name: accepted_extra,
            }
        )
        .is_ok()
    );
    assert!(
        SmsgChannelNotify::try_new(
            cstring(b"x"),
            ChannelNotification::PlayerNotFound {
                player_name: rejected_extra,
            }
        )
        .is_err()
    );
    let mut accepted_extra_body = vec![9, b'x', 0];
    accepted_extra_body.extend_from_slice(&[b'Y'; 515]);
    accepted_extra_body.push(0);
    assert!(SmsgChannelNotify::decode_body(&accepted_extra_body).is_ok());
    let mut rejected_extra_body = vec![9, b'x', 0];
    rejected_extra_body.extend_from_slice(&[b'Y'; 516]);
    rejected_extra_body.push(0);
    assert!(matches!(
        SmsgChannelNotify::decode_body(&rejected_extra_body),
        Err(ChannelError::Read(ReadError::MissingTerminator { .. }))
    ));
}

#[expect(
    clippy::expect_used,
    reason = "a missing expected catalog opcode must fail this protocol identity test"
)]
fn assert_opcode_identities(identities: &[(u32, u32, &str)]) {
    for &(actual, expected, name) in identities {
        assert_eq!(actual, expected, "{name} opcode identity");
        let info = opcode_info(actual).expect("expected opcode remains catalogued");
        assert_eq!(info.canonical_name(), name, "{actual:#06X} canonical name");
    }
}

#[test]
fn channel_opcode_constants_match_expected_names() {
    assert_opcode_identities(&[
        (
            u32::from(SmsgChannelNotify::OPCODE),
            0x0099,
            "SMSG_CHANNEL_NOTIFY",
        ),
        (CmsgChannelList::OPCODE, 0x009A, "CMSG_CHANNEL_LIST"),
        (
            u32::from(SmsgChannelList::OPCODE),
            0x009B,
            "SMSG_CHANNEL_LIST",
        ),
        (CmsgChannelPassword::OPCODE, 0x009C, "CMSG_CHANNEL_PASSWORD"),
        (
            CmsgChannelSetOwner::OPCODE,
            0x009D,
            "CMSG_CHANNEL_SET_OWNER",
        ),
        (CmsgChannelOwner::OPCODE, 0x009E, "CMSG_CHANNEL_OWNER"),
        (
            CmsgChannelModerator::OPCODE,
            0x009F,
            "CMSG_CHANNEL_MODERATOR",
        ),
        (
            CmsgChannelUnmoderator::OPCODE,
            0x00A0,
            "CMSG_CHANNEL_UNMODERATOR",
        ),
        (CmsgChannelMute::OPCODE, 0x00A1, "CMSG_CHANNEL_MUTE"),
        (CmsgChannelUnmute::OPCODE, 0x00A2, "CMSG_CHANNEL_UNMUTE"),
        (CmsgChannelInvite::OPCODE, 0x00A3, "CMSG_CHANNEL_INVITE"),
        (CmsgChannelKick::OPCODE, 0x00A4, "CMSG_CHANNEL_KICK"),
        (CmsgChannelBan::OPCODE, 0x00A5, "CMSG_CHANNEL_BAN"),
        (CmsgChannelUnban::OPCODE, 0x00A6, "CMSG_CHANNEL_UNBAN"),
        (
            CmsgChannelAnnouncements::OPCODE,
            0x00A7,
            "CMSG_CHANNEL_ANNOUNCEMENTS",
        ),
        (0x00A8, 0x00A8, "CMSG_CHANNEL_MODERATE"),
    ]);
}

#[test]
fn voice_opcode_constants_match_expected_names() {
    assert_opcode_identities(&[
        (
            u32::from(SmsgVoiceSessionRosterUpdate::OPCODE),
            0x039E,
            "SMSG_VOICE_SESSION_ROSTER_UPDATE",
        ),
        (
            u32::from(SmsgVoiceSessionLeave::OPCODE),
            0x039F,
            "SMSG_VOICE_SESSION_LEAVE",
        ),
        (0x03A0, 0x03A0, "SMSG_VOICE_SESSION_ADJUST_PRIORITY"),
        (0x03A1, 0x03A1, "CMSG_VOICE_SET_TALKER_MUTED_REQUEST"),
        (
            u32::from(SmsgVoiceSetTalkerMuted::OPCODE),
            0x03A2,
            "SMSG_VOICE_SET_TALKER_MUTED",
        ),
        (
            CmsgVoiceSessionEnable::OPCODE,
            0x03AF,
            "CMSG_VOICE_SESSION_ENABLE",
        ),
        (0x03B0, 0x03B0, "SMSG_VOICE_SESSION_ENABLE"),
        (
            u32::from(SmsgVoiceParentalControls::OPCODE),
            0x03B1,
            "SMSG_VOICE_PARENTAL_CONTROLS",
        ),
        (
            CmsgChannelSilenceVoice::OPCODE,
            0x03CC,
            "CMSG_CHANNEL_SILENCE_VOICE",
        ),
        (
            CmsgChannelSilenceAll::OPCODE,
            0x03CD,
            "CMSG_CHANNEL_SILENCE_ALL",
        ),
        (
            CmsgChannelUnsilenceVoice::OPCODE,
            0x03CE,
            "CMSG_CHANNEL_UNSILENCE_VOICE",
        ),
        (
            CmsgChannelUnsilenceAll::OPCODE,
            0x03CF,
            "CMSG_CHANNEL_UNSILENCE_ALL",
        ),
        (
            CmsgChannelDisplayList::OPCODE,
            0x03D2,
            "CMSG_CHANNEL_DISPLAY_LIST",
        ),
        (
            CmsgSetActiveVoiceChannel::OPCODE,
            0x03D3,
            "CMSG_SET_ACTIVE_VOICE_CHANNEL",
        ),
        (0x03D4, 0x03D4, "CMSG_GET_CHANNEL_MEMBER_COUNT"),
    ]);
}

#[test]
fn remaining_voice_opcode_constants_match_expected_names() {
    assert_opcode_identities(&[
        (
            u32::from(SmsgChannelMemberCount::OPCODE),
            0x03D5,
            "SMSG_CHANNEL_MEMBER_COUNT",
        ),
        (CmsgChannelVoiceOn::OPCODE, 0x03D6, "CMSG_CHANNEL_VOICE_ON"),
        (
            CmsgChannelVoiceOff::OPCODE,
            0x03D7,
            "CMSG_CHANNEL_VOICE_OFF",
        ),
        (
            u32::from(SmsgAvailableVoiceChannel::OPCODE),
            0x03DA,
            "SMSG_AVAILABLE_VOICE_CHANNEL",
        ),
        (CmsgAddVoiceIgnore::OPCODE, 0x03DB, "CMSG_ADD_VOICE_IGNORE"),
        (CmsgDelVoiceIgnore::OPCODE, 0x03DC, "CMSG_DEL_VOICE_IGNORE"),
        (
            u32::from(SmsgComsatReconnectTry::OPCODE),
            0x03E0,
            "SMSG_COMSAT_RECONNECT_TRY",
        ),
        (
            u32::from(SmsgComsatDisconnect::OPCODE),
            0x03E1,
            "SMSG_COMSAT_DISCONNECT",
        ),
        (
            u32::from(SmsgComsatConnectFail::OPCODE),
            0x03E2,
            "SMSG_COMSAT_CONNECT_FAIL",
        ),
        (
            u32::from(SmsgVoiceChatStatus::OPCODE),
            0x03E3,
            "SMSG_VOICE_CHAT_STATUS",
        ),
        (
            CmsgSetChannelWatch::OPCODE,
            0x03EF,
            "CMSG_SET_CHANNEL_WATCH",
        ),
        (
            CmsgClearChannelWatch::OPCODE,
            0x03F3,
            "CMSG_CLEAR_CHANNEL_WATCH",
        ),
        (
            u32::from(SmsgVoicesessionFull::OPCODE),
            0x03FC,
            "SMSG_VOICESESSION_FULL",
        ),
        (
            CmsgDeclineChannelInvite::OPCODE,
            0x0410,
            "CMSG_DECLINE_CHANNEL_INVITE",
        ),
    ]);
}

#[test]
fn all_channel_opcode_slots_are_unique() {
    let mut unique_opcodes = BTreeSet::new();
    for opcode in CLIENT_OPCODES
        .into_iter()
        .chain(SERVER_OPCODES.into_iter().map(u32::from))
        .chain([0x00A8, 0x03A0, 0x03A1, 0x03B0, 0x03D4])
    {
        assert!(
            unique_opcodes.insert(opcode),
            "duplicate opcode {opcode:#06X}"
        );
    }
    assert_eq!(unique_opcodes.len(), 45);
}

#[test]
fn channel_opcode_catalog_matches_public_codec_dispositions_and_directions() {
    let catalog_only: [(u16, PacketDirection, &str); 5] = [
        (
            0x00A8,
            PacketDirection::ClientToServer,
            "CMSG_CHANNEL_MODERATE",
        ),
        (
            0x03A0,
            PacketDirection::ServerToClient,
            "SMSG_VOICE_SESSION_ADJUST_PRIORITY",
        ),
        (
            0x03A1,
            PacketDirection::ClientToServer,
            "CMSG_VOICE_SET_TALKER_MUTED_REQUEST",
        ),
        (
            0x03B0,
            PacketDirection::ServerToClient,
            "SMSG_VOICE_SESSION_ENABLE",
        ),
        (
            0x03D4,
            PacketDirection::ClientToServer,
            "CMSG_GET_CHANNEL_MEMBER_COUNT",
        ),
    ];

    for opcode in CLIENT_OPCODES {
        let info = opcode_info(opcode).expect("client opcode remains catalogued");
        assert_eq!(
            info.codec_status(),
            CodecStatus::Implemented,
            "{opcode:#06X}"
        );
        assert_eq!(
            info.direction().client_to_server(),
            DirectionClaim::Catalogued,
            "{opcode:#06X} client direction"
        );
        assert_eq!(
            info.direction().server_to_client(),
            DirectionClaim::NotIndicated,
            "{opcode:#06X} has no server direction"
        );
    }
    for opcode in SERVER_OPCODES {
        let info = opcode_info(u32::from(opcode)).expect("server opcode remains catalogued");
        assert_eq!(
            info.codec_status(),
            CodecStatus::Implemented,
            "{opcode:#06X}"
        );
        assert_eq!(
            info.direction().server_to_client(),
            DirectionClaim::Catalogued,
            "{opcode:#06X} server direction"
        );
        assert_eq!(
            info.direction().client_to_server(),
            DirectionClaim::NotIndicated,
            "{opcode:#06X} has no client direction"
        );
    }
    for (opcode, direction, name) in catalog_only {
        let info = opcode_info(u32::from(opcode)).expect("catalog-only opcode remains catalogued");
        assert_eq!(info.canonical_name(), name);
        assert_eq!(
            info.codec_status(),
            CodecStatus::Unimplemented,
            "{opcode:#06X}"
        );
        let (selected, opposite) = match direction {
            PacketDirection::ClientToServer => (
                info.direction().client_to_server(),
                info.direction().server_to_client(),
            ),
            PacketDirection::ServerToClient => (
                info.direction().server_to_client(),
                info.direction().client_to_server(),
            ),
        };
        assert_eq!(selected, DirectionClaim::Catalogued, "{opcode:#06X}");
        assert_eq!(opposite, DirectionClaim::NotIndicated, "{opcode:#06X}");
    }
}

#[test]
fn every_channel_decoder_round_trips_arbitrary_successful_bodies_without_panicking() {
    proptest!(|(input in collection::vec(any::<u8>(), 0..1024))| {
        assert_arbitrary_decode_round_trips!(CmsgChannelList, &input);
        assert_arbitrary_decode_round_trips!(CmsgChannelPassword, &input);
        assert_arbitrary_decode_round_trips!(CmsgChannelSetOwner, &input);
        assert_arbitrary_decode_round_trips!(CmsgChannelOwner, &input);
        assert_arbitrary_decode_round_trips!(CmsgChannelModerator, &input);
        assert_arbitrary_decode_round_trips!(CmsgChannelUnmoderator, &input);
        assert_arbitrary_decode_round_trips!(CmsgChannelMute, &input);
        assert_arbitrary_decode_round_trips!(CmsgChannelUnmute, &input);
        assert_arbitrary_decode_round_trips!(CmsgChannelInvite, &input);
        assert_arbitrary_decode_round_trips!(CmsgChannelKick, &input);
        assert_arbitrary_decode_round_trips!(CmsgChannelBan, &input);
        assert_arbitrary_decode_round_trips!(CmsgChannelUnban, &input);
        assert_arbitrary_decode_round_trips!(CmsgChannelAnnouncements, &input);
        assert_arbitrary_decode_round_trips!(CmsgClearChannelWatch, &input);
        assert_arbitrary_decode_round_trips!(CmsgVoiceSessionEnable, &input);
        assert_arbitrary_decode_round_trips!(CmsgChannelSilenceVoice, &input);
        assert_arbitrary_decode_round_trips!(CmsgChannelSilenceAll, &input);
        assert_arbitrary_decode_round_trips!(CmsgChannelUnsilenceVoice, &input);
        assert_arbitrary_decode_round_trips!(CmsgChannelUnsilenceAll, &input);
        assert_arbitrary_decode_round_trips!(CmsgChannelDisplayList, &input);
        assert_arbitrary_decode_round_trips!(CmsgSetActiveVoiceChannel, &input);
        assert_arbitrary_decode_round_trips!(CmsgChannelVoiceOn, &input);
        assert_arbitrary_decode_round_trips!(CmsgChannelVoiceOff, &input);
        assert_arbitrary_decode_round_trips!(CmsgAddVoiceIgnore, &input);
        assert_arbitrary_decode_round_trips!(CmsgDelVoiceIgnore, &input);
        assert_arbitrary_decode_round_trips!(CmsgSetChannelWatch, &input);
        assert_arbitrary_decode_round_trips!(CmsgDeclineChannelInvite, &input);
        assert_arbitrary_decode_round_trips!(SmsgChannelNotify, &input);
        assert_arbitrary_decode_round_trips!(SmsgChannelList, &input);
        assert_arbitrary_decode_round_trips!(SmsgChannelMemberCount, &input);
        assert_arbitrary_decode_round_trips!(SmsgVoiceSessionRosterUpdate, &input);
        assert_arbitrary_decode_round_trips!(SmsgVoiceSessionLeave, &input);
        assert_arbitrary_decode_round_trips!(SmsgVoiceSetTalkerMuted, &input);
        assert_arbitrary_decode_round_trips!(SmsgVoiceParentalControls, &input);
        assert_arbitrary_decode_round_trips!(SmsgAvailableVoiceChannel, &input);
        assert_arbitrary_decode_round_trips!(SmsgComsatReconnectTry, &input);
        assert_arbitrary_decode_round_trips!(SmsgComsatDisconnect, &input);
        assert_arbitrary_decode_round_trips!(SmsgComsatConnectFail, &input);
        assert_arbitrary_decode_round_trips!(SmsgVoiceChatStatus, &input);
        assert_arbitrary_decode_round_trips!(SmsgVoicesessionFull, &input);
    });
}
