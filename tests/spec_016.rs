//! SPEC-016 public fixed-body and plaintext-frame compatibility tests.

use proptest::{collection, prop_assert_eq, proptest};
use wrath_protocol::codec::ReadError;
use wrath_protocol::types::{F32Bits, PackedCalendarTime};
use wrath_protocol::world::framing::{
    FramePrefix, PreparedClientFrame, PreparedServerFrame, decode_client_frame,
    decode_client_prefix, decode_server_frame, decode_server_prefix,
};
use wrath_protocol::world::messages::liveness::{
    CmsgCompleteMovie, CmsgKeepAlive, CmsgLogoutCancel, CmsgLogoutRequest, CmsgPing,
    CmsgPlayerLogout, CmsgTimeSyncResponse, LivenessError, LogoutResult, SmsgLoginSettimespeed,
    SmsgLogoutCancelAck, SmsgLogoutComplete, SmsgLogoutResponse, SmsgPong, SmsgTimeSyncRequest,
    SmsgTriggerMovie,
};
use wrath_protocol::world::opcode::{
    ClientOpcode, CodecStatus, DirectionClaim, EvidenceStatus, OpcodeError, ServerOpcode,
    opcode_info, resolve_client_opcode, resolve_server_opcode,
};

#[expect(
    clippy::unwrap_used,
    reason = "checked-in literals contain valid hexadecimal octets"
)]
fn fixture(text: &str) -> Vec<u8> {
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).unwrap())
        .collect()
}

#[expect(
    clippy::unwrap_used,
    reason = "prefix bounds come from the fixture length"
)]
fn assert_boundaries<T>(bytes: &[u8], decode: impl Fn(&[u8]) -> Result<T, LivenessError>) {
    for end in 0..bytes.len() {
        assert!(
            matches!(
                decode(bytes.get(..end).unwrap()),
                Err(LivenessError::Read(ReadError::Truncated { .. }))
            ),
            "prefix {end}"
        );
    }
    let mut trailing = bytes.to_vec();
    trailing.push(0xEE);
    assert!(
        matches!(decode(&trailing), Err(LivenessError::Read(ReadError::TrailingBytes { offset, remaining: 1 })) if offset == bytes.len())
    );
}

macro_rules! body_case {
    ($ty:ty, $built:expr, $file:literal, $len:expr) => {{
        let bytes = fixture(include_str!(concat!("fixtures/spec_016/", $file, ".hex")));
        let built = $built;
        let decoded = <$ty>::decode_body(&bytes).unwrap();
        assert_eq!(decoded, built, "{} read", $file);
        assert_eq!(built.encoded_body_len().unwrap(), $len, "{} size", $file);
        assert_eq!(bytes.len(), $len, "{} literal size", $file);
        assert_eq!(built.encode_body().unwrap(), bytes, "{} write", $file);
        assert_boundaries(&bytes, <$ty>::decode_body);
        decoded
    }};
}

#[test]
fn ping_pong_have_independent_words_and_exact_bodies() {
    let ping = body_case!(
        CmsgPing,
        CmsgPing {
            sequence: 0x1122_3344,
            latency_ms: 0x5566_7788,
        },
        "ping",
        8
    );
    assert_eq!(ping.sequence, 0x1122_3344);
    assert_eq!(ping.latency_ms, 0x5566_7788);
    let max = body_case!(
        CmsgPing,
        CmsgPing {
            sequence: u32::MAX,
            latency_ms: 0,
        },
        "ping-max",
        8
    );
    assert_eq!(max.sequence, u32::MAX);
    assert_eq!(max.latency_ms, 0);
    let reply = body_case!(
        SmsgPong,
        SmsgPong {
            sequence: 0x1122_3344
        },
        "pong",
        4
    );
    assert_eq!(reply.sequence, 0x1122_3344);
    assert!(matches!(
        CmsgPing::decode_body(&fixture(include_str!("fixtures/spec_016/ping-short.hex"))),
        Err(LivenessError::Read(ReadError::Truncated {
            offset: 4,
            needed: 4,
            remaining: 3
        }))
    ));
    assert!(matches!(
        CmsgPing::decode_body(&fixture(include_str!(
            "fixtures/spec_016/ping-trailing.hex"
        ))),
        Err(LivenessError::Read(ReadError::TrailingBytes {
            offset: 8,
            remaining: 1
        }))
    ));
    // Failed parsing cannot affect later operations or the borrowed input.
    assert_eq!(
        CmsgPing::decode_body(&ping.encode_body().unwrap()).unwrap(),
        ping
    );
}

#[test]
fn time_sync_preserves_rollover_and_unmatched_timestamp() {
    let max = body_case!(
        SmsgTimeSyncRequest,
        SmsgTimeSyncRequest { counter: u32::MAX },
        "sync-request",
        4
    );
    assert_eq!(max.counter, u32::MAX);
    let zero = body_case!(
        SmsgTimeSyncRequest,
        SmsgTimeSyncRequest { counter: 0 },
        "sync-request-zero",
        4
    );
    assert_eq!(zero.counter, 0);
    let response = body_case!(
        CmsgTimeSyncResponse,
        CmsgTimeSyncResponse {
            counter: u32::MAX,
            client_timestamp: 0x0102_0304,
        },
        "sync-response",
        8
    );
    assert_eq!(response.counter, u32::MAX);
    assert_eq!(response.client_timestamp, 0x0102_0304);
    let zero_response = body_case!(
        CmsgTimeSyncResponse,
        CmsgTimeSyncResponse {
            counter: 0,
            client_timestamp: 0,
        },
        "sync-response-zero",
        8
    );
    assert_eq!(zero_response.counter, 0);
    assert_eq!(zero_response.client_timestamp, 0);
}

#[test]
fn login_time_preserves_calendar_nonfinite_speed_and_holiday_bits() {
    let time = body_case!(
        SmsgLoginSettimespeed,
        SmsgLoginSettimespeed {
            time: PackedCalendarTime::from_bits(0x1673_320A),
            speed: F32Bits::from_bits(0x3C88_888A),
            holiday_offset_bits: 0,
        },
        "login-time",
        12
    );
    assert_eq!(time.time.bits(), 0x1673_320A);
    assert_eq!(time.speed.bits(), 0x3C88_888A); // AC decimal literal, not older 1/60 fixture.
    assert_eq!(time.holiday_offset_bits, 0);
    let raw = body_case!(
        SmsgLoginSettimespeed,
        SmsgLoginSettimespeed {
            time: PackedCalendarTime::from_bits(u32::MAX),
            speed: F32Bits::from_bits(0x7FC1_2345),
            holiday_offset_bits: 0xAABB_CCDD,
        },
        "login-time-raw",
        12
    );
    assert_eq!(raw.time.bits(), u32::MAX);
    assert_eq!(raw.speed.bits(), 0x7FC1_2345);
    assert_eq!(raw.holiday_offset_bits, 0xAABB_CCDD);
}

#[test]
fn logout_response_always_has_independent_result_and_raw_instant() {
    let cases = [
        (
            "delayed",
            include_str!("fixtures/spec_016/logout-delayed.hex"),
            LogoutResult::SUCCESS,
            0,
        ),
        (
            "instant",
            include_str!("fixtures/spec_016/logout-instant.hex"),
            LogoutResult::SUCCESS,
            1,
        ),
        (
            "combat",
            include_str!("fixtures/spec_016/logout-combat.hex"),
            LogoutResult::COMBAT,
            0,
        ),
        (
            "restricted",
            include_str!("fixtures/spec_016/logout-restricted.hex"),
            LogoutResult::RESTRICTED,
            0,
        ),
        (
            "falling",
            include_str!("fixtures/spec_016/logout-falling.hex"),
            LogoutResult::JUMPING_OR_FALLING,
            1,
        ),
        (
            "raw",
            include_str!("fixtures/spec_016/logout-raw.hex"),
            LogoutResult::from(0x1122_3344),
            0xFE,
        ),
    ];
    for (label, text, result, instant) in cases {
        let bytes = fixture(text);
        let decoded = SmsgLogoutResponse::decode_body(&bytes).unwrap();
        assert_eq!(decoded.result, result, "{label}");
        assert_eq!(decoded.instant, instant, "{label}");
        let built = SmsgLogoutResponse { result, instant };
        assert_eq!(built.encoded_body_len().unwrap(), 5);
        assert_eq!(built.encode_body().unwrap(), bytes, "{label}");
        assert_boundaries(&bytes, SmsgLogoutResponse::decode_body);
    }
    for result in [0_u32, 1, 2, 3, 4, 0xFFFF_FFFF] {
        for instant in 0..=u8::MAX {
            let mut expected = result.to_le_bytes().to_vec();
            expected.push(instant);
            let built = SmsgLogoutResponse {
                result: LogoutResult::new(result),
                instant,
            };
            assert_eq!(built.encode_body().unwrap(), expected);
            let decoded = SmsgLogoutResponse::decode_body(&expected).unwrap();
            assert_eq!(decoded.result.value(), result);
            assert_eq!(decoded.instant, instant);
        }
    }
}

#[test]
fn all_admitted_empty_messages_are_exactly_empty() {
    let _player_logout = body_case!(
        CmsgPlayerLogout,
        CmsgPlayerLogout::new(),
        "player-logout",
        0
    );
    let _logout_request = body_case!(
        CmsgLogoutRequest,
        CmsgLogoutRequest::new(),
        "logout-request",
        0
    );
    let _logout_cancel = body_case!(
        CmsgLogoutCancel,
        CmsgLogoutCancel::new(),
        "logout-cancel",
        0
    );
    let _logout_complete = body_case!(
        SmsgLogoutComplete,
        SmsgLogoutComplete::new(),
        "logout-complete",
        0
    );
    let _cancel_ack = body_case!(
        SmsgLogoutCancelAck,
        SmsgLogoutCancelAck::new(),
        "logout-cancel-ack",
        0
    );
    let _keep_alive = body_case!(CmsgKeepAlive, CmsgKeepAlive::new(), "keepalive-empty", 0);
    let _complete_movie = body_case!(
        CmsgCompleteMovie,
        CmsgCompleteMovie::new(),
        "movie-complete",
        0
    );
    let tail = fixture(include_str!("fixtures/spec_016/empty-trailing.hex"));
    assert!(matches!(
        CmsgLogoutRequest::decode_body(&tail),
        Err(LivenessError::Read(ReadError::TrailingBytes {
            offset: 0,
            remaining: 1
        }))
    ));
}

#[test]
fn trigger_movie_retains_full_identifier_without_content_lookup() {
    let movie = body_case!(
        SmsgTriggerMovie,
        SmsgTriggerMovie {
            movie_id: 0x1122_3344
        },
        "movie",
        4
    );
    assert_eq!(movie.movie_id, 0x1122_3344);
    for id in [0, u32::MAX] {
        let movie = SmsgTriggerMovie { movie_id: id };
        assert_eq!(movie.encode_body().unwrap(), id.to_le_bytes());
        assert_eq!(
            SmsgTriggerMovie::decode_body(&id.to_le_bytes())
                .unwrap()
                .movie_id,
            id
        );
    }
}

#[expect(
    clippy::unwrap_used,
    reason = "reviewed frame literals, bounded prefixes and u16 opcodes are valid test inputs"
)]
fn client_frame_case(opcode: u32, body: &[u8], text: &str) {
    let bytes = fixture(text);
    let raw_opcode = ClientOpcode::new(opcode);
    let frame = decode_client_frame(&bytes).unwrap();
    assert_eq!(frame.opcode(), raw_opcode);
    assert_eq!(frame.body(), body);
    assert_eq!(frame.header_len(), 6);
    assert_eq!(frame.wire_len(), bytes.len());
    assert_eq!(
        PreparedClientFrame::new(raw_opcode, body)
            .unwrap()
            .as_bytes(),
        bytes
    );
    assert_eq!(
        resolve_client_opcode(raw_opcode).unwrap().codec_status(),
        CodecStatus::Implemented
    );
    assert!(matches!(
        resolve_server_opcode(ServerOpcode::new(u16::try_from(opcode).unwrap())),
        Err(OpcodeError::WrongDirection { .. })
    ));
    for end in 0..bytes.len() {
        assert!(
            matches!(
                decode_client_prefix(bytes.get(..end).unwrap()).unwrap(),
                FramePrefix::Incomplete { .. }
            ),
            "{opcode:04X} prefix {end}"
        );
    }
    let mut followed = bytes.clone();
    followed.push(0xEE);
    assert!(decode_client_frame(&followed).is_err());
    assert!(
        matches!(decode_client_prefix(&followed).unwrap(), FramePrefix::Complete { frame, consumed } if consumed == bytes.len() && frame.body() == body)
    );
}

#[expect(
    clippy::unwrap_used,
    reason = "reviewed frame literals and fixture-bounded prefixes are valid test inputs"
)]
fn server_frame_case(opcode: u16, body: &[u8], text: &str) {
    let bytes = fixture(text);
    let raw_opcode = ServerOpcode::new(opcode);
    let frame = decode_server_frame(&bytes).unwrap();
    assert_eq!(frame.opcode(), raw_opcode);
    assert_eq!(frame.body(), body);
    assert_eq!(frame.header_len(), 4);
    assert_eq!(frame.wire_len(), bytes.len());
    assert_eq!(
        PreparedServerFrame::new(raw_opcode, body)
            .unwrap()
            .as_bytes(),
        bytes
    );
    assert_eq!(
        resolve_server_opcode(raw_opcode).unwrap().codec_status(),
        CodecStatus::Implemented
    );
    assert!(matches!(
        resolve_client_opcode(ClientOpcode::new(u32::from(opcode))),
        Err(OpcodeError::WrongDirection { .. })
    ));
    for end in 0..bytes.len() {
        assert!(
            matches!(
                decode_server_prefix(bytes.get(..end).unwrap()).unwrap(),
                FramePrefix::Incomplete { .. }
            ),
            "{opcode:04X} prefix {end}"
        );
    }
    let mut followed = bytes.clone();
    followed.push(0xEE);
    assert!(decode_server_frame(&followed).is_err());
    assert!(
        matches!(decode_server_prefix(&followed).unwrap(), FramePrefix::Complete { frame, consumed } if consumed == bytes.len() && frame.body() == body)
    );
}

#[test]
fn keep_alive_frame_size_is_big_endian_and_body_is_empty() {
    let bytes = fixture(include_str!("fixtures/spec_016/frame-keepalive-empty.hex"));
    assert_eq!(bytes, [0x00, 0x04, 0x07, 0x04, 0x00, 0x00]);
    let frame = decode_client_frame(&bytes).unwrap();
    assert_eq!(frame.opcode().value(), CmsgKeepAlive::OPCODE);
    assert_eq!(frame.body(), []);
    assert_eq!(
        CmsgKeepAlive::decode_body(frame.body()).unwrap(),
        CmsgKeepAlive::new()
    );
}

#[test]
fn scalar_boundaries_and_nonfinite_speed_words_are_valid() {
    for word in [0_u32, u32::MAX] {
        let bytes = word.to_le_bytes();
        assert_eq!(SmsgPong::decode_body(&bytes).unwrap().sequence, word);
        assert_eq!((SmsgPong { sequence: word }).encode_body().unwrap(), bytes);
        assert_eq!(
            SmsgTimeSyncRequest::decode_body(&bytes).unwrap().counter,
            word
        );
        assert_eq!(
            (SmsgTimeSyncRequest { counter: word })
                .encode_body()
                .unwrap(),
            bytes
        );
        for other in [0_u32, u32::MAX] {
            let mut pair = bytes.to_vec();
            pair.extend_from_slice(&other.to_le_bytes());
            assert_eq!(
                (CmsgPing {
                    sequence: word,
                    latency_ms: other,
                })
                .encode_body()
                .unwrap(),
                pair
            );
            let request = CmsgPing::decode_body(&pair).unwrap();
            assert_eq!((request.sequence, request.latency_ms), (word, other));
            assert_eq!(
                (CmsgTimeSyncResponse {
                    counter: word,
                    client_timestamp: other,
                })
                .encode_body()
                .unwrap(),
                pair
            );
            let response = CmsgTimeSyncResponse::decode_body(&pair).unwrap();
            assert_eq!((response.counter, response.client_timestamp), (word, other));
        }
        for speed in [
            0,
            0x8000_0000,
            0x7F80_0000,
            0xFF80_0000,
            0x7F80_0001,
            u32::MAX,
        ] {
            let mut bytes = bytes.to_vec();
            bytes.extend_from_slice(&speed.to_le_bytes());
            bytes.extend_from_slice(&word.to_le_bytes());
            let built = SmsgLoginSettimespeed {
                time: PackedCalendarTime::from_bits(word),
                speed: F32Bits::from_bits(speed),
                holiday_offset_bits: word,
            };
            assert_eq!(built.encode_body().unwrap(), bytes);
            assert_eq!(SmsgLoginSettimespeed::decode_body(&bytes).unwrap(), built);
        }
    }
}

#[test]
fn every_client_opcode_matches_literal_frame_and_direction() {
    client_frame_case(
        CmsgPing::OPCODE,
        &(CmsgPing {
            sequence: 0x1122_3344,
            latency_ms: 0x5566_7788,
        })
        .encode_body()
        .unwrap(),
        include_str!("fixtures/spec_016/frame-ping.hex"),
    );
    client_frame_case(
        CmsgTimeSyncResponse::OPCODE,
        &(CmsgTimeSyncResponse {
            counter: u32::MAX,
            client_timestamp: 0x0102_0304,
        })
        .encode_body()
        .unwrap(),
        include_str!("fixtures/spec_016/frame-sync-response.hex"),
    );
    client_frame_case(
        CmsgPlayerLogout::OPCODE,
        &CmsgPlayerLogout::new().encode_body().unwrap(),
        include_str!("fixtures/spec_016/frame-player-logout.hex"),
    );
    client_frame_case(
        CmsgLogoutRequest::OPCODE,
        &CmsgLogoutRequest::new().encode_body().unwrap(),
        include_str!("fixtures/spec_016/frame-logout-request.hex"),
    );
    client_frame_case(
        CmsgLogoutCancel::OPCODE,
        &CmsgLogoutCancel::new().encode_body().unwrap(),
        include_str!("fixtures/spec_016/frame-logout-cancel.hex"),
    );
    client_frame_case(
        CmsgKeepAlive::OPCODE,
        &CmsgKeepAlive::new().encode_body().unwrap(),
        include_str!("fixtures/spec_016/frame-keepalive-empty.hex"),
    );
    client_frame_case(
        CmsgCompleteMovie::OPCODE,
        &CmsgCompleteMovie::new().encode_body().unwrap(),
        include_str!("fixtures/spec_016/frame-movie-complete.hex"),
    );
}

#[test]
fn bootme_reviewed_catalog_only_disposition_does_not_claim_codec_support() {
    let info = opcode_info(1).unwrap();
    assert_eq!(info.canonical_name(), "CMSG_BOOTME");
    assert_eq!(info.opcode(), 1);
    assert_eq!(
        info.direction().client_to_server(),
        DirectionClaim::Catalogued
    );
    assert_eq!(info.evidence_status(), EvidenceStatus::ReviewedCatalogOnly);
    assert_eq!(info.codec_status(), CodecStatus::Unimplemented);
    assert!(matches!(
        resolve_client_opcode(ClientOpcode::new(1)),
        Err(OpcodeError::KnownUnimplemented { .. })
    ));
    assert!(matches!(
        resolve_server_opcode(ServerOpcode::new(1)),
        Err(OpcodeError::WrongDirection { .. })
    ));
}

#[test]
fn every_server_opcode_matches_literal_frame_and_direction() {
    server_frame_case(
        SmsgPong::OPCODE,
        &(SmsgPong {
            sequence: 0x1122_3344,
        })
        .encode_body()
        .unwrap(),
        include_str!("fixtures/spec_016/frame-pong.hex"),
    );
    server_frame_case(
        SmsgTimeSyncRequest::OPCODE,
        &(SmsgTimeSyncRequest { counter: u32::MAX })
            .encode_body()
            .unwrap(),
        include_str!("fixtures/spec_016/frame-sync-request.hex"),
    );
    server_frame_case(
        SmsgLoginSettimespeed::OPCODE,
        &(SmsgLoginSettimespeed {
            time: PackedCalendarTime::from_bits(0x1673_320A),
            speed: F32Bits::from_bits(0x3C88_888A),
            holiday_offset_bits: 0,
        })
        .encode_body()
        .unwrap(),
        include_str!("fixtures/spec_016/frame-login-time.hex"),
    );
    server_frame_case(
        SmsgLogoutResponse::OPCODE,
        &(SmsgLogoutResponse {
            result: LogoutResult::SUCCESS,
            instant: 1,
        })
        .encode_body()
        .unwrap(),
        include_str!("fixtures/spec_016/frame-logout-response.hex"),
    );
    server_frame_case(
        SmsgLogoutComplete::OPCODE,
        &SmsgLogoutComplete::new().encode_body().unwrap(),
        include_str!("fixtures/spec_016/frame-logout-complete.hex"),
    );
    server_frame_case(
        SmsgLogoutCancelAck::OPCODE,
        &SmsgLogoutCancelAck::new().encode_body().unwrap(),
        include_str!("fixtures/spec_016/frame-logout-cancel-ack.hex"),
    );
    server_frame_case(
        SmsgTriggerMovie::OPCODE,
        &(SmsgTriggerMovie {
            movie_id: 0x1122_3344,
        })
        .encode_body()
        .unwrap(),
        include_str!("fixtures/spec_016/frame-movie.hex"),
    );
}

macro_rules! arbitrary_body {
    ($ty:ty, $bytes:expr, $len:expr) => {{
        let decoded = <$ty>::decode_body($bytes);
        prop_assert_eq!(decoded.is_ok(), $bytes.len() == $len);
        if let Ok(value) = decoded {
            prop_assert_eq!(value.encoded_body_len().unwrap(), $len);
            prop_assert_eq!(&value.encode_body().unwrap(), $bytes);
        }
    }};
}

proptest! {
    #[test]
    fn arbitrary_input_has_exact_length_acceptance(bytes in collection::vec(proptest::num::u8::ANY, 0..40)) {
        arbitrary_body!(CmsgPing, &bytes, 8);
        arbitrary_body!(SmsgPong, &bytes, 4);
        arbitrary_body!(SmsgTimeSyncRequest, &bytes, 4);
        arbitrary_body!(CmsgTimeSyncResponse, &bytes, 8);
        arbitrary_body!(SmsgLoginSettimespeed, &bytes, 12);
        arbitrary_body!(SmsgLogoutResponse, &bytes, 5);
        arbitrary_body!(SmsgTriggerMovie, &bytes, 4);
        arbitrary_body!(CmsgPlayerLogout, &bytes, 0);
        arbitrary_body!(CmsgLogoutRequest, &bytes, 0);
        arbitrary_body!(CmsgLogoutCancel, &bytes, 0);
        arbitrary_body!(SmsgLogoutComplete, &bytes, 0);
        arbitrary_body!(SmsgLogoutCancelAck, &bytes, 0);
        arbitrary_body!(CmsgKeepAlive, &bytes, 0);
        arbitrary_body!(CmsgCompleteMovie, &bytes, 0);
    }

    #[test]
    fn structured_full_width_fields_remain_independent(a in proptest::num::u32::ANY, b in proptest::num::u32::ANY, c in proptest::num::u32::ANY, instant in proptest::num::u8::ANY) {
        let ping = CmsgPing {
            sequence: a,
            latency_ms: b,
        };
        let mut pair = a.to_le_bytes().to_vec();
        pair.extend_from_slice(&b.to_le_bytes());
        prop_assert_eq!(&ping.encode_body().unwrap(), &pair);
        let decoded = CmsgPing::decode_body(&pair).unwrap();
        prop_assert_eq!((decoded.sequence, decoded.latency_ms), (a, b));
        prop_assert_eq!((SmsgPong { sequence: a }).encode_body().unwrap(), a.to_le_bytes());
        prop_assert_eq!((SmsgTimeSyncRequest { counter: a }).encode_body().unwrap(), a.to_le_bytes());
        prop_assert_eq!(&(CmsgTimeSyncResponse { counter: a, client_timestamp: b }).encode_body().unwrap(), &pair);
        prop_assert_eq!((SmsgTriggerMovie { movie_id: a }).encode_body().unwrap(), a.to_le_bytes());
        let mut logout = a.to_le_bytes().to_vec();
        logout.push(instant);
        prop_assert_eq!(&(SmsgLogoutResponse { result: LogoutResult::new(a), instant }).encode_body().unwrap(), &logout);
        let decoded = SmsgLogoutResponse::decode_body(&logout).unwrap();
        prop_assert_eq!((decoded.result.value(), decoded.instant), (a, instant));
        let mut triple = pair;
        triple.extend_from_slice(&c.to_le_bytes());
        let time = SmsgLoginSettimespeed {
            time: PackedCalendarTime::from_bits(a),
            speed: F32Bits::from_bits(b),
            holiday_offset_bits: c,
        };
        prop_assert_eq!(&time.encode_body().unwrap(), &triple);
        let decoded = SmsgLoginSettimespeed::decode_body(&triple).unwrap();
        prop_assert_eq!((decoded.time.bits(), decoded.speed.bits(), decoded.holiday_offset_bits), (a, b, c));
    }
}
