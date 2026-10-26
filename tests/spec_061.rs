//! SPEC-061 independent byte regressions for dance and minigame codecs.

use proptest::prelude::*;
use wrath_protocol::codec::ReadError;
use wrath_protocol::types::{Guid, PrimitiveError, WireCString};
use wrath_protocol::world::messages::dance_minigame::{
    CmsgDanceQuery, CmsgMinigameMove, CmsgPlayDance, CmsgStopDance, CmsgSyncDance,
    DanceMinigameError, DanceMove, DanceNotification, DanceQueryResponse, MinigameType,
    SmsgDanceQueryResponse, SmsgInvalidateDance, SmsgLearnedDanceMoves, SmsgMinigameSetup,
    SmsgMinigameState, SmsgNotifyDance, SmsgPlayDance, SmsgStopDance,
};
use wrath_protocol::world::opcode::{
    ClientOpcode, CodecStatus, DirectionClaim, OpcodeError, OpcodeValue, PacketDirection,
    ServerOpcode, opcode_info, resolve_client_opcode, resolve_server_opcode,
};

#[expect(
    clippy::unwrap_used,
    reason = "checked-in fixture files contain valid hexadecimal octets"
)]
fn fixture(text: &str) -> Vec<u8> {
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).unwrap())
        .collect()
}

fn is_truncation_or_missing_terminator(error: &DanceMinigameError) -> bool {
    matches!(
        error,
        DanceMinigameError::Read(ReadError::Truncated { .. } | ReadError::MissingTerminator { .. })
            | DanceMinigameError::Primitive(PrimitiveError::Read(
                ReadError::Truncated { .. } | ReadError::MissingTerminator { .. }
            ))
    )
}

#[expect(
    clippy::expect_used,
    reason = "prefix ranges derive from validated fixture length and must fail decoding"
)]
fn assert_prefixes_fail<T: std::fmt::Debug>(
    bytes: &[u8],
    decode: fn(&[u8]) -> Result<T, DanceMinigameError>,
) {
    for length in 0..bytes.len() {
        let prefix = bytes
            .get(..length)
            .expect("prefix is bounded by fixture length");
        let error = decode(prefix).expect_err("strict prefix must not decode");
        assert!(
            is_truncation_or_missing_terminator(&error),
            "prefix {length} returned non-boundary error: {error}"
        );
    }
}

fn assert_trailing_fails<T>(bytes: &[u8], decode: fn(&[u8]) -> Result<T, DanceMinigameError>) {
    let mut trailing = bytes.to_vec();
    trailing.push(0xA5);
    assert!(matches!(
        decode(&trailing),
        Err(DanceMinigameError::Read(ReadError::TrailingBytes { .. }))
    ));
}

#[expect(
    clippy::expect_used,
    reason = "every fixed board index is within the u8 representation"
)]
fn board64() -> [u8; 64] {
    std::array::from_fn(|index| u8::try_from(index).expect("board index fits u8"))
}

#[expect(
    clippy::expect_used,
    reason = "test helper pairs state 2 only with its required tail"
)]
fn setup(state: u8) -> SmsgMinigameSetup {
    SmsgMinigameSetup::try_new(
        Guid::new(0x8877_6655_4433_2211),
        MinigameType::TicTacToe,
        state,
        0x1122_3344_5566_7788,
        0x99AA_BBCC_DDEE_FF00,
        board64(),
        (state == 2).then_some(0xFE),
    )
    .expect("test setup satisfies selector/tail invariant")
}

#[test]
fn minigame_setup_has_exact_conditional_bodies_and_validated_selector() {
    let cases = [
        (
            include_str!("fixtures/spec_061/minigame-setup-state-01.hex"),
            1,
            None,
        ),
        (
            include_str!("fixtures/spec_061/minigame-setup-state-02.hex"),
            2,
            Some(0xFE),
        ),
    ];
    for (literal, state, tail) in cases {
        let bytes = fixture(literal);
        let decoded = SmsgMinigameSetup::decode_body(&bytes).unwrap();
        assert_eq!(decoded.guid(), Guid::new(0x8877_6655_4433_2211));
        assert_eq!(decoded.game_type(), MinigameType::TicTacToe);
        assert_eq!(decoded.state(), state);
        assert_eq!(decoded.unknown_0010(), 0x1122_3344_5566_7788);
        assert_eq!(decoded.unknown_0018(), 0x99AA_BBCC_DDEE_FF00);
        assert_eq!(decoded.board(), &board64());
        assert_eq!(decoded.state_2_value(), tail);
        assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
        assert_eq!(decoded.encode_body().unwrap(), bytes);
        assert_eq!(setup(state).encode_body().unwrap(), bytes);
        assert_eq!(setup(state).encoded_body_len().unwrap(), bytes.len());
        assert_prefixes_fail(&bytes, SmsgMinigameSetup::decode_body);
        assert_trailing_fails(&bytes, SmsgMinigameSetup::decode_body);
    }

    for raw in 0..=u8::MAX {
        if raw == 1 {
            assert!(matches!(
                MinigameType::try_from(raw),
                Ok(MinigameType::TicTacToe)
            ));
        } else {
            assert!(matches!(
                MinigameType::try_from(raw),
                Err(DanceMinigameError::UnsupportedLayout {
                    selector: "game_type",
                    value
                }) if value == raw
            ));
            let mut body = fixture(include_str!(
                "fixtures/spec_061/minigame-setup-state-01.hex"
            ));
            body[8] = raw;
            assert!(matches!(
                SmsgMinigameSetup::decode_body(&body),
                Err(DanceMinigameError::UnsupportedLayout {
                    selector: "game_type",
                    value
                }) if value == raw
            ));
        }
    }

    for state in 0..=u8::MAX {
        let mut body = fixture(include_str!(
            "fixtures/spec_061/minigame-setup-state-01.hex"
        ));
        body[9] = state;
        if state == 2 {
            body.push(0xFE);
        }
        let decoded = SmsgMinigameSetup::decode_body(&body).unwrap();
        let expected_length = if state == 2 { 91 } else { 90 };
        assert_eq!(decoded.state(), state);
        assert_eq!(decoded.encoded_body_len().unwrap(), expected_length);
        assert_eq!(decoded.encode_body().unwrap(), body);
    }

    assert!(matches!(
        SmsgMinigameSetup::try_new(
            Guid::new(0),
            MinigameType::TicTacToe,
            2,
            0,
            0,
            [0; 64],
            None
        ),
        Err(DanceMinigameError::SetupTailMismatch {
            state: 2,
            required: true,
            present: false
        })
    ));
}

#[test]
fn minigame_state_and_move_match_independent_literals() {
    let state_bytes = fixture(include_str!("fixtures/spec_061/minigame-state-update.hex"));
    let state = SmsgMinigameState::decode_body(&state_bytes).unwrap();
    assert_eq!(
        state.board,
        [0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18]
    );
    assert_eq!(state.unknown, 0xA5);
    assert_eq!(state.encoded_body_len(), 10);
    assert_eq!(state.encode_body().unwrap(), state_bytes);
    assert_eq!(
        SmsgMinigameState {
            board: state.board,
            unknown: 0xA5
        }
        .encode_body()
        .unwrap(),
        state_bytes
    );
    assert_prefixes_fail(&state_bytes, SmsgMinigameState::decode_body);
    assert_trailing_fails(&state_bytes, SmsgMinigameState::decode_body);

    let move_bytes = fixture(include_str!("fixtures/spec_061/minigame-move-raw.hex"));
    let movement = CmsgMinigameMove::decode_body(&move_bytes).unwrap();
    assert_eq!(movement.guid, Guid::new(0x8877_6655_4433_2211));
    assert_eq!(movement.move_type, 0xE3);
    assert_eq!(movement.parameter, -1_985_229_329);
    assert_eq!(movement.encoded_body_len(), 13);
    assert_eq!(movement.encode_body().unwrap(), move_bytes);
    assert_eq!(
        CmsgMinigameMove {
            guid: movement.guid,
            move_type: 0xE3,
            parameter: -1_985_229_329
        }
        .encode_body()
        .unwrap(),
        move_bytes
    );
    assert_prefixes_fail(&move_bytes, CmsgMinigameMove::decode_body);
    assert_trailing_fails(&move_bytes, CmsgMinigameMove::decode_body);
}

#[test]
fn notify_dance_selects_by_one_raw_flag_bit_and_keeps_raw_name() {
    let error_bytes = fixture(include_str!("fixtures/spec_061/notify-dance-error.hex"));
    let error = SmsgNotifyDance::decode_body(&error_bytes).unwrap();
    assert_eq!(error.flags(), 0x88);
    assert_eq!(error.notification(), &DanceNotification::Error { error: 2 });
    assert_eq!(error.encoded_body_len().unwrap(), 8);
    assert_eq!(error.encode_body().unwrap(), error_bytes);
    assert_eq!(
        SmsgNotifyDance::try_new(0x88, DanceNotification::Error { error: 2 })
            .unwrap()
            .encode_body()
            .unwrap(),
        error_bytes
    );
    assert_prefixes_fail(&error_bytes, SmsgNotifyDance::decode_body);
    assert_trailing_fails(&error_bytes, SmsgNotifyDance::decode_body);

    let dance_bytes = fixture(include_str!("fixtures/spec_061/notify-dance-nonutf8.hex"));
    let dance = SmsgNotifyDance::decode_body(&dance_bytes).unwrap();
    assert_eq!(dance.flags(), 0x8000_0001);
    assert_eq!(
        dance.notification(),
        &DanceNotification::Dance {
            dance_id: 0x1122_3344,
            name: WireCString::try_from_bytes(&[0x80]).unwrap(),
            unknown: 0xAABB_CCDD,
        }
    );
    assert_eq!(dance.encoded_body_len().unwrap(), 14);
    assert_eq!(dance.encode_body().unwrap(), dance_bytes);
    assert_eq!(
        SmsgNotifyDance::try_new(
            0x8000_0001,
            DanceNotification::Dance {
                dance_id: 0x1122_3344,
                name: WireCString::try_from_bytes(&[0x80]).unwrap(),
                unknown: 0xAABB_CCDD,
            }
        )
        .unwrap()
        .encode_body()
        .unwrap(),
        dance_bytes
    );
    assert_prefixes_fail(&dance_bytes, SmsgNotifyDance::decode_body);
    assert_trailing_fails(&dance_bytes, SmsgNotifyDance::decode_body);

    let mut missing_nul = dance_bytes.clone();
    missing_nul.remove(9);
    assert!(matches!(
        SmsgNotifyDance::decode_body(&missing_nul),
        Err(DanceMinigameError::Primitive(PrimitiveError::Read(
            ReadError::MissingTerminator { offset: 8 }
        )))
    ));
    let mut long_name = dance_bytes;
    long_name.splice(8..10, std::iter::once(0x41).cycle().take(128).chain([0]));
    let long = SmsgNotifyDance::decode_body(&long_name).unwrap();
    assert_eq!(long.encoded_body_len().unwrap(), 141);
    assert_eq!(long.encode_body().unwrap(), long_name);
    assert_prefixes_fail(&long_name, SmsgNotifyDance::decode_body);

    assert!(matches!(
        SmsgNotifyDance::try_new(
            0x08,
            DanceNotification::Dance {
                dance_id: 1,
                name: WireCString::try_from_bytes(b"x").unwrap(),
                unknown: 2
            }
        ),
        Err(DanceMinigameError::NotificationBranchMismatch { .. })
    ));
}

#[test]
fn dance_play_stop_sync_and_fixed_records_match_exact_bytes() {
    let request_bytes = fixture(include_str!("fixtures/spec_061/play-dance-request.hex"));
    let request = CmsgPlayDance::decode_body(&request_bytes).unwrap();
    assert_eq!(
        (request.dance_id, request.unknown),
        (0x1122_3344, 0xAABB_CCDD)
    );
    assert_eq!(request.encoded_body_len(), 8);
    assert_eq!(request.encode_body().unwrap(), request_bytes);
    assert_eq!(
        CmsgPlayDance {
            dance_id: 0x1122_3344,
            unknown: 0xAABB_CCDD
        }
        .encode_body()
        .unwrap(),
        request_bytes
    );
    assert_prefixes_fail(&request_bytes, CmsgPlayDance::decode_body);
    assert_trailing_fails(&request_bytes, CmsgPlayDance::decode_body);

    let update_bytes = fixture(include_str!("fixtures/spec_061/play-dance-update.hex"));
    let update = SmsgPlayDance::decode_body(&update_bytes).unwrap();
    assert_eq!(update.guid, Guid::new(0x8877_6655_4433_2211));
    assert_eq!(
        (update.dance_id, update.start, update.seed, update.version),
        (-2, 0x1020_3040, 0x5566_7788, 0x99AA_BBCC)
    );
    assert_eq!(update.encoded_body_len(), 24);
    assert_eq!(update.encode_body().unwrap(), update_bytes);
    assert_eq!(
        SmsgPlayDance {
            guid: update.guid,
            dance_id: -2,
            start: 0x1020_3040,
            seed: 0x5566_7788,
            version: 0x99AA_BBCC
        }
        .encode_body()
        .unwrap(),
        update_bytes
    );
    assert_prefixes_fail(&update_bytes, SmsgPlayDance::decode_body);
    assert_trailing_fails(&update_bytes, SmsgPlayDance::decode_body);

    for (literal, value) in [
        (include_str!("fixtures/spec_061/stop-dance-zero.hex"), 0),
        (
            include_str!("fixtures/spec_061/stop-dance-raw-e7.hex"),
            0xE7,
        ),
    ] {
        let bytes = fixture(literal);
        let stop = CmsgStopDance::decode_body(&bytes).unwrap();
        assert_eq!(stop.value, value);
        assert_eq!(stop.encoded_body_len(), 1);
        assert_eq!(stop.encode_body().unwrap(), bytes);
        assert_eq!(CmsgStopDance { value }.encode_body().unwrap(), bytes);
        assert_prefixes_fail(&bytes, CmsgStopDance::decode_body);
        assert_trailing_fails(&bytes, CmsgStopDance::decode_body);
    }

    let stop_bytes = fixture(include_str!("fixtures/spec_061/stop-dance-update.hex"));
    let stop = SmsgStopDance::decode_body(&stop_bytes).unwrap();
    assert_eq!(stop.guid, Guid::new(0x0123_4567_89AB_CDEF));
    assert_eq!(stop.encoded_body_len(), 8);
    assert_eq!(stop.encode_body().unwrap(), stop_bytes);
    assert_eq!(
        SmsgStopDance { guid: stop.guid }.encode_body().unwrap(),
        stop_bytes
    );
    assert_prefixes_fail(&stop_bytes, SmsgStopDance::decode_body);
    assert_trailing_fails(&stop_bytes, SmsgStopDance::decode_body);

    let empty = fixture(include_str!("fixtures/spec_061/dance-sync-empty.hex"));
    let sync = CmsgSyncDance::decode_body(&empty).unwrap();
    assert_eq!(sync.encoded_body_len(), 0);
    assert_eq!(sync.encode_body().unwrap(), empty);
    assert_eq!(CmsgSyncDance.encode_body().unwrap(), empty);
    assert!(matches!(
        CmsgSyncDance::decode_body(&[0xA5]),
        Err(DanceMinigameError::Read(ReadError::TrailingBytes {
            offset: 0,
            remaining: 1
        }))
    ));
}

#[test]
fn dance_query_request_invalidation_and_learned_mask_preserve_raw_words() {
    let query_bytes = fixture(include_str!("fixtures/spec_061/dance-query-request.hex"));
    let query = CmsgDanceQuery::decode_body(&query_bytes).unwrap();
    assert_eq!(query.dance_id, -2);
    assert_eq!(query.encoded_body_len(), 4);
    assert_eq!(query.encode_body().unwrap(), query_bytes);
    assert_eq!(
        CmsgDanceQuery { dance_id: -2 }.encode_body().unwrap(),
        query_bytes
    );
    assert_prefixes_fail(&query_bytes, CmsgDanceQuery::decode_body);
    assert_trailing_fails(&query_bytes, CmsgDanceQuery::decode_body);

    let invalidation_bytes = fixture(include_str!("fixtures/spec_061/dance-invalidate.hex"));
    let invalidation = SmsgInvalidateDance::decode_body(&invalidation_bytes).unwrap();
    assert_eq!(invalidation.dance_id, 0x89AB_CDEF);
    assert_eq!(invalidation.encoded_body_len(), 4);
    assert_eq!(invalidation.encode_body().unwrap(), invalidation_bytes);
    assert_eq!(
        SmsgInvalidateDance {
            dance_id: 0x89AB_CDEF
        }
        .encode_body()
        .unwrap(),
        invalidation_bytes
    );
    assert_prefixes_fail(&invalidation_bytes, SmsgInvalidateDance::decode_body);
    assert_trailing_fails(&invalidation_bytes, SmsgInvalidateDance::decode_body);

    for (literal, expected) in [
        (
            include_str!("fixtures/spec_061/learned-dance-moves-zero.hex"),
            0,
        ),
        (
            include_str!("fixtures/spec_061/learned-dance-moves-raw.hex"),
            0xFEDC_BA98_7654_3210,
        ),
    ] {
        let bytes = fixture(literal);
        let learned = SmsgLearnedDanceMoves::decode_body(&bytes).unwrap();
        assert_eq!(learned.learned_moves, expected);
        assert_eq!(learned.encoded_body_len(), 8);
        assert_eq!(learned.encode_body().unwrap(), bytes);
        assert_eq!(
            SmsgLearnedDanceMoves {
                learned_moves: expected
            }
            .encode_body()
            .unwrap(),
            bytes
        );
        assert_prefixes_fail(&bytes, SmsgLearnedDanceMoves::decode_body);
        assert_trailing_fails(&bytes, SmsgLearnedDanceMoves::decode_body);
    }
}

#[test]
fn dance_query_denied_response_matches_independent_literal() {
    let denied_bytes = fixture(include_str!("fixtures/spec_061/dance-query-denied.hex"));
    let denied = SmsgDanceQueryResponse::decode_body(&denied_bytes).unwrap();
    assert!(denied.response.is_denied());
    assert_eq!(denied.response.dance_id(), 42);
    assert_eq!(denied.response.guid(), None);
    assert_eq!(denied.encoded_body_len().unwrap(), 4);
    assert_eq!(denied.encode_body().unwrap(), denied_bytes);
    assert_eq!(
        SmsgDanceQueryResponse {
            response: DanceQueryResponse::denied(42).unwrap()
        }
        .encode_body()
        .unwrap(),
        denied_bytes
    );
    assert_prefixes_fail(&denied_bytes, SmsgDanceQueryResponse::decode_body);
    assert_trailing_fails(&denied_bytes, SmsgDanceQueryResponse::decode_body);
}

#[test]
fn dance_query_record_fixtures_cover_names_and_move_counts() {
    let records = [
        (
            include_str!("fixtures/spec_061/dance-query-record-zero-moves.hex"),
            b"D".as_slice(),
            0_usize,
            23_usize,
        ),
        (
            include_str!("fixtures/spec_061/dance-query-response-name-127.hex"),
            &[b'A'; 127],
            0,
            149,
        ),
        (
            include_str!("fixtures/spec_061/dance-query-record-one-move.hex"),
            b"D".as_slice(),
            1,
            27,
        ),
        (
            include_str!("fixtures/spec_061/dance-query-response-name-128.hex"),
            &[b'A'; 128],
            0,
            150,
        ),
    ];
    for (literal, expected_name, expected_moves, expected_len) in records {
        let bytes = fixture(literal);
        let decoded = SmsgDanceQueryResponse::decode_body(&bytes).unwrap();
        assert!(!decoded.response.is_denied());
        assert_eq!(decoded.response.dance_id(), 0x1234_5678);
        assert_eq!(
            decoded.response.guid(),
            Some(Guid::new(0x8877_6655_4433_2211))
        );
        assert_eq!(decoded.response.name().unwrap().as_bytes(), expected_name);
        assert_eq!(decoded.response.moves().unwrap().len(), expected_moves);
        if expected_moves == 1 {
            assert_eq!(
                decoded.response.moves().unwrap(),
                &[DanceMove {
                    move_id: -16_657,
                    chance: 0x7D,
                    move_type: 0xA6
                }]
            );
        }
        assert_eq!(decoded.response.version(), Some(0x1020_3040));
        assert_eq!(decoded.encoded_body_len().unwrap(), expected_len);
        assert_eq!(decoded.encode_body().unwrap(), bytes);
        let constructed = DanceQueryResponse::record(
            0x1234_5678,
            Guid::new(0x8877_6655_4433_2211),
            WireCString::try_from_bytes(expected_name).unwrap(),
            if expected_moves == 0 {
                Vec::new()
            } else {
                vec![DanceMove {
                    move_id: -16_657,
                    chance: 0x7D,
                    move_type: 0xA6,
                }]
            },
            0x1020_3040,
        )
        .unwrap();
        let value = SmsgDanceQueryResponse {
            response: constructed,
        };
        assert_eq!(value.encoded_body_len().unwrap(), expected_len);
        assert_eq!(value.encode_body().unwrap(), bytes);
        assert_prefixes_fail(&bytes, SmsgDanceQueryResponse::decode_body);
        assert_trailing_fails(&bytes, SmsgDanceQueryResponse::decode_body);
    }
}

#[test]
fn dance_query_selected_zero_guid_canonicalizes_to_independent_bytes() {
    let selected_zero = fixture(include_str!(
        "fixtures/spec_061/dance-query-selected-zero-guid.hex"
    ));
    let canonical = fixture(include_str!(
        "fixtures/spec_061/dance-query-selected-zero-guid-canonical.hex"
    ));
    let decoded = SmsgDanceQueryResponse::decode_body(&selected_zero).unwrap();
    assert_eq!(decoded.response.guid(), Some(Guid::new(0)));
    assert_eq!(decoded.encoded_body_len().unwrap(), canonical.len());
    assert_eq!(decoded.encode_body().unwrap(), canonical);
    let constructed = SmsgDanceQueryResponse {
        response: DanceQueryResponse::record(
            7,
            Guid::new(0),
            WireCString::try_from_bytes(b"").unwrap(),
            Vec::new(),
            0x1020_3040,
        )
        .unwrap(),
    };
    assert_eq!(constructed.encoded_body_len().unwrap(), canonical.len());
    assert_eq!(constructed.encode_body().unwrap(), canonical);
    assert_prefixes_fail(&selected_zero, SmsgDanceQueryResponse::decode_body);
    assert_trailing_fails(&selected_zero, SmsgDanceQueryResponse::decode_body);

    assert!(matches!(
        DanceQueryResponse::record(
            0x8000_0000,
            Guid::new(0),
            WireCString::try_from_bytes(b"").unwrap(),
            Vec::new(),
            0
        ),
        Err(DanceMinigameError::ResponseBranchMismatch {
            dance_id: 0x8000_0000
        })
    ));
    assert!(matches!(
        DanceQueryResponse::denied(0x8000_0000),
        Err(DanceMinigameError::ResponseBranchMismatch {
            dance_id: 0x8000_0000
        })
    ));
}

#[test]
fn dance_query_response_count_and_name_malformed_boundaries_are_typed() {
    let zero_moves = fixture(include_str!(
        "fixtures/spec_061/dance-query-record-zero-moves.hex"
    ));
    let mut one_missing_move = zero_moves.clone();
    one_missing_move[15..19].copy_from_slice(&1_u32.to_le_bytes());
    assert!(matches!(
        SmsgDanceQueryResponse::decode_body(&one_missing_move),
        Err(DanceMinigameError::Read(ReadError::Truncated { .. }))
    ));
    let mut maximum_count = zero_moves;
    maximum_count[15..19].copy_from_slice(&u32::MAX.to_le_bytes());
    let count_size_overflows = usize::try_from(u32::MAX)
        .ok()
        .and_then(|count| count.checked_mul(4))
        .and_then(|move_bytes| move_bytes.checked_add(4))
        .is_none();
    let maximum_count_error =
        SmsgDanceQueryResponse::decode_body(&maximum_count).expect_err("maximum count cannot fit");
    if count_size_overflows {
        assert!(matches!(
            maximum_count_error,
            DanceMinigameError::Read(ReadError::LengthOverflow { .. })
        ));
    } else {
        assert!(matches!(
            maximum_count_error,
            DanceMinigameError::Read(ReadError::Truncated { .. })
        ));
    }

    let one_move = fixture(include_str!(
        "fixtures/spec_061/dance-query-record-one-move.hex"
    ));
    let missing_version = &one_move[..one_move.len() - 4];
    assert!(matches!(
        SmsgDanceQueryResponse::decode_body(missing_version),
        Err(DanceMinigameError::Read(ReadError::Truncated { .. }))
    ));

    let mut missing_name_nul = fixture(include_str!(
        "fixtures/spec_061/dance-query-response-name-127.hex"
    ));
    missing_name_nul.remove(140);
    missing_name_nul.splice(140.., [0xFF; 8]);
    assert!(matches!(
        SmsgDanceQueryResponse::decode_body(&missing_name_nul),
        Err(DanceMinigameError::Primitive(PrimitiveError::Read(
            ReadError::MissingTerminator { offset: 13 }
        )))
    ));
}

#[test]
fn all_admitted_and_catalog_only_rows_resolve_with_correct_direction_status() {
    let codecs: [(u32, PacketDirection); 13] = [
        (0x02F6, PacketDirection::ServerToClient),
        (0x02F7, PacketDirection::ServerToClient),
        (0x02F8, PacketDirection::ClientToServer),
        (0x044A, PacketDirection::ServerToClient),
        (0x044B, PacketDirection::ClientToServer),
        (0x044C, PacketDirection::ServerToClient),
        (0x044E, PacketDirection::ClientToServer),
        (0x044F, PacketDirection::ServerToClient),
        (0x0450, PacketDirection::ClientToServer),
        (0x0451, PacketDirection::ClientToServer),
        (0x0452, PacketDirection::ServerToClient),
        (0x0453, PacketDirection::ServerToClient),
        (0x0455, PacketDirection::ServerToClient),
    ];
    let client_constants = [
        (CmsgMinigameMove::OPCODE, 0x02F8),
        (CmsgPlayDance::OPCODE, 0x044B),
        (CmsgStopDance::OPCODE, 0x044E),
        (CmsgSyncDance::OPCODE, 0x0450),
        (CmsgDanceQuery::OPCODE, 0x0451),
    ];
    let server_constants = [
        (SmsgMinigameSetup::OPCODE, 0x02F6),
        (SmsgMinigameState::OPCODE, 0x02F7),
        (SmsgNotifyDance::OPCODE, 0x044A),
        (SmsgPlayDance::OPCODE, 0x044C),
        (SmsgStopDance::OPCODE, 0x044F),
        (SmsgDanceQueryResponse::OPCODE, 0x0452),
        (SmsgInvalidateDance::OPCODE, 0x0453),
        (SmsgLearnedDanceMoves::OPCODE, 0x0455),
    ];
    assert_eq!(
        client_constants,
        [
            (0x02F8, 0x02F8),
            (0x044B, 0x044B),
            (0x044E, 0x044E),
            (0x0450, 0x0450),
            (0x0451, 0x0451)
        ]
    );
    assert_eq!(
        server_constants,
        [
            (0x02F6, 0x02F6),
            (0x02F7, 0x02F7),
            (0x044A, 0x044A),
            (0x044C, 0x044C),
            (0x044F, 0x044F),
            (0x0452, 0x0452),
            (0x0453, 0x0453),
            (0x0455, 0x0455)
        ]
    );

    for (opcode, direction) in codecs {
        let info = opcode_info(opcode).unwrap();
        assert_eq!(
            info.codec_status(),
            CodecStatus::Implemented,
            "{opcode:#06x}"
        );
        match direction {
            PacketDirection::ClientToServer => {
                assert_eq!(
                    info.direction().client_to_server(),
                    DirectionClaim::Catalogued
                );
                assert_eq!(
                    resolve_client_opcode(ClientOpcode::new(opcode)).unwrap(),
                    info
                );
                assert!(matches!(
                    resolve_server_opcode(ServerOpcode::new(u16::try_from(opcode).unwrap())),
                    Err(OpcodeError::WrongDirection { .. })
                ));
            }
            PacketDirection::ServerToClient => {
                assert_eq!(
                    info.direction().server_to_client(),
                    DirectionClaim::Catalogued
                );
                assert_eq!(
                    resolve_server_opcode(ServerOpcode::new(u16::try_from(opcode).unwrap()))
                        .unwrap(),
                    info
                );
                assert!(matches!(
                    resolve_client_opcode(ClientOpcode::new(opcode)),
                    Err(OpcodeError::WrongDirection { .. })
                ));
            }
        }
    }
}

#[test]
fn dance_minigame_catalog_only_rows_remain_known_unimplemented() {
    let catalog_only: [(u16, PacketDirection); 10] = [
        (0x02F9, PacketDirection::ServerToClient),
        (0x0334, PacketDirection::ClientToServer),
        (0x0335, PacketDirection::ServerToClient),
        (0x0336, PacketDirection::ClientToServer),
        (0x0337, PacketDirection::ServerToClient),
        (0x0449, PacketDirection::ClientToServer),
        (0x044D, PacketDirection::ClientToServer),
        (0x0454, PacketDirection::ClientToServer),
        (0x0456, PacketDirection::ClientToServer),
        (0x0457, PacketDirection::ClientToServer),
    ];
    for (opcode, direction) in catalog_only {
        let info = opcode_info(u32::from(opcode)).unwrap();
        assert_eq!(
            info.codec_status(),
            CodecStatus::Unimplemented,
            "{opcode:#06x}"
        );
        let result = match direction {
            PacketDirection::ClientToServer => {
                resolve_client_opcode(ClientOpcode::new(u32::from(opcode)))
            }
            PacketDirection::ServerToClient => resolve_server_opcode(ServerOpcode::new(opcode)),
        };
        assert!(
            matches!(
                result,
                Err(OpcodeError::KnownUnimplemented { opcode: OpcodeValue::Client(raw), direction: PacketDirection::ClientToServer, .. })
                    if raw.value() == u32::from(opcode)
            ) || matches!(
                result,
                Err(OpcodeError::KnownUnimplemented { opcode: OpcodeValue::Server(raw), direction: PacketDirection::ServerToClient, .. })
                    if raw.value() == opcode
            )
        );
    }
    assert!(matches!(
        resolve_client_opcode(ClientOpcode::new(0)),
        Err(OpcodeError::UnknownOpcode { .. })
    ));
    assert!(matches!(
        resolve_server_opcode(ServerOpcode::new(0)),
        Err(OpcodeError::UnknownOpcode { .. })
    ));
}

proptest! {
    #[test]
    fn arbitrary_input_decoders_never_panic_and_successes_reencode_canonically(
        bytes in proptest::collection::vec(any::<u8>(), 0..=192)
    ) {
        macro_rules! round_trip {
            ($decoder:path, $length:expr) => {
                if let Ok(value) = $decoder(&bytes) {
                    let encoded = value.encode_body().expect("validated value encodes");
                    prop_assert_eq!(($length)(&value), encoded.len());
                    prop_assert_eq!($decoder(&encoded).expect("canonical bytes decode"), value);
                }
            };
        }
        round_trip!(SmsgMinigameSetup::decode_body, |value: &SmsgMinigameSetup| value.encoded_body_len().expect("validated setup has size"));
        round_trip!(SmsgMinigameState::decode_body, |value: &SmsgMinigameState| value.encoded_body_len());
        round_trip!(CmsgMinigameMove::decode_body, |value: &CmsgMinigameMove| value.encoded_body_len());
        round_trip!(SmsgNotifyDance::decode_body, |value: &SmsgNotifyDance| value.encoded_body_len().expect("validated notification has size"));
        round_trip!(CmsgPlayDance::decode_body, |value: &CmsgPlayDance| value.encoded_body_len());
        round_trip!(SmsgPlayDance::decode_body, |value: &SmsgPlayDance| value.encoded_body_len());
        round_trip!(CmsgStopDance::decode_body, |value: &CmsgStopDance| value.encoded_body_len());
        round_trip!(SmsgStopDance::decode_body, |value: &SmsgStopDance| value.encoded_body_len());
        round_trip!(CmsgSyncDance::decode_body, |value: &CmsgSyncDance| value.encoded_body_len());
        round_trip!(CmsgDanceQuery::decode_body, |value: &CmsgDanceQuery| value.encoded_body_len());
        round_trip!(SmsgDanceQueryResponse::decode_body, |value: &SmsgDanceQueryResponse| value.encoded_body_len().expect("validated response has size"));
        round_trip!(SmsgInvalidateDance::decode_body, |value: &SmsgInvalidateDance| value.encoded_body_len());
        round_trip!(SmsgLearnedDanceMoves::decode_body, |value: &SmsgLearnedDanceMoves| value.encoded_body_len());
    }

    #[test]
    fn notification_flag_bit_three_selects_branch_independent_of_other_bits(flags in any::<u32>()) {
        let notification = if flags & 8 != 0 {
            DanceNotification::Error { error: 0xAABB_CCDD }
        } else {
            DanceNotification::Dance {
                dance_id: 0x1122_3344,
                name: WireCString::try_from_bytes(&[0x80, 0xFE]).expect("raw name contains no NUL"),
                unknown: 0x5566_7788,
            }
        };
        let message = SmsgNotifyDance::try_new(flags, notification).expect("branch follows bit three");
        let encoded = message.encode_body().expect("notification encodes");
        prop_assert_eq!(message.encoded_body_len().expect("notification has exact size"), encoded.len());
        let decoded = SmsgNotifyDance::decode_body(&encoded).expect("notification decodes");
        prop_assert_eq!(decoded.flags(), flags);
        prop_assert_eq!(decoded.notification(), message.notification());
    }

    #[test]
    fn structured_dance_records_round_trip_with_raw_names_and_move_fields(
        dance_id in 0_u32..0x8000_0000,
        name_bytes in proptest::collection::vec(1_u8..=u8::MAX, 0..=128),
        move_ids in proptest::collection::vec(any::<i16>(), 0..=20),
        version in any::<u32>(),
    ) {
        let name = WireCString::try_from_bytes(&name_bytes).expect("generated name excludes NUL");
        let moves: Vec<_> = move_ids.into_iter().enumerate().map(|(index, move_id)| DanceMove {
            move_id,
            chance: u8::try_from(index).unwrap_or(u8::MAX),
            move_type: u8::try_from(index.wrapping_mul(3)).unwrap_or(u8::MAX),
        }).collect();
        let response = DanceQueryResponse::record(dance_id, Guid::new(0xFEDC_BA98_7654_3210), name, moves, version)
            .expect("dance ID is in record branch");
        let message = SmsgDanceQueryResponse { response };
        let encoded = message.encode_body().expect("structured record encodes");
        prop_assert_eq!(message.encoded_body_len().expect("structured record has length"), encoded.len());
        prop_assert_eq!(SmsgDanceQueryResponse::decode_body(&encoded).expect("structured record decodes"), message);
    }
}
