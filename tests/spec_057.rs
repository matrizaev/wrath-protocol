//! SPEC-057 canonical presentation codecs and boundary tests.

use proptest::collection;
use proptest::prelude::any;
use proptest::{prop_assert, prop_assert_eq, proptest};
use wrath_protocol::codec::ReadError;
use wrath_protocol::types::{F32Bits, Guid, PrimitiveError};
use wrath_protocol::world::messages::presentation::{
    CinematicSequenceId, CmsgChangePlayerDifficulty, CmsgCompleteCinematic,
    CmsgNextCinematicCamera, CmsgOpeningCinematic, CmsgSetDungeonDifficulty,
    PlayerDifficultyChangeResult, PresentationError, SmsgCameraShake,
    SmsgChangePlayerDifficultyResult, SmsgForceDisplayUpdate, SmsgGameSpeedSet, SmsgGameTimeSet,
    SmsgGameTimeUpdate, SmsgInitWorldStates, SmsgOverrideLight, SmsgPlayMusic, SmsgPlaySound,
    SmsgPlayTimeWarning, SmsgServerTime, SmsgSetDungeonDifficulty, SmsgSummonCancel,
    SmsgTriggerCinematic, SmsgUpdateWorldState, SmsgWeather, SoundKitId, WorldAreaId, WorldMapId,
    WorldState,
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

fn assert_fixed_four_byte_boundaries<T>(
    bytes: &[u8],
    decode: fn(&[u8]) -> Result<T, PresentationError>,
) {
    for prefix in (0..bytes.len()).filter_map(|end| bytes.get(..end)) {
        assert!(matches!(
            decode(prefix),
            Err(PresentationError::Read(ReadError::Truncated { .. }))
        ));
    }
    let mut trailing = bytes.to_vec();
    trailing.push(0xEE);
    assert!(matches!(
        decode(&trailing),
        Err(PresentationError::Read(ReadError::TrailingBytes { .. }))
    ));
}

#[test]
fn trigger_cinematic_literal_preserves_raw_sequence_ids() {
    let cases = [
        (
            "zero",
            include_str!("fixtures/spec_057/cinematic-sequence-zero.hex"),
            0,
        ),
        (
            "asymmetric",
            include_str!("fixtures/spec_057/cinematic-sequence.hex"),
            0x1122_3344,
        ),
        (
            "maximum",
            include_str!("fixtures/spec_057/cinematic-sequence-max.hex"),
            u32::MAX,
        ),
    ];
    let opcode: u16 = SmsgTriggerCinematic::OPCODE;
    assert_eq!(opcode, 0x00FA);

    for (label, text, value) in cases {
        let bytes = fixture(text);
        let expected = SmsgTriggerCinematic {
            sequence_id: CinematicSequenceId::new(value),
        };
        let decoded = SmsgTriggerCinematic::decode_body(&bytes).unwrap();

        assert_eq!(decoded, expected, "{label}");
        assert_eq!(decoded.sequence_id.value(), value, "{label}");
        assert_eq!(expected.encoded_body_len().unwrap(), bytes.len(), "{label}");
        assert_eq!(expected.encode_body().unwrap(), bytes, "{label}");
        assert_fixed_four_byte_boundaries(&bytes, SmsgTriggerCinematic::decode_body);
    }
}

#[test]
fn standalone_music_and_sound_preserve_raw_u32_ids() {
    for (label, text, sound_id) in [
        (
            "music-zero",
            include_str!("fixtures/spec_057/play-music-zero.hex"),
            0,
        ),
        (
            "music-raw",
            include_str!("fixtures/spec_057/play-music-raw.hex"),
            0x1234_5678,
        ),
        (
            "music-max",
            include_str!("fixtures/spec_057/play-music-max.hex"),
            u32::MAX,
        ),
    ] {
        let bytes = fixture(text);
        let expected = SmsgPlayMusic {
            sound_id: SoundKitId::new(sound_id),
        };
        let decoded = SmsgPlayMusic::decode_body(&bytes).unwrap();
        let opcode: u16 = SmsgPlayMusic::OPCODE;
        assert_eq!(opcode, 0x0277, "{label}");
        assert_eq!(decoded, expected, "{label}");
        assert_eq!(decoded.sound_id.value(), sound_id, "{label}");
        assert_eq!(expected.encoded_body_len().unwrap(), bytes.len(), "{label}");
        assert_eq!(expected.encode_body().unwrap(), bytes, "{label}");
        assert_fixed_four_byte_boundaries(&bytes, SmsgPlayMusic::decode_body);
    }
    for (label, text, sound_id) in [
        (
            "sound-zero",
            include_str!("fixtures/spec_057/play-sound-zero.hex"),
            0,
        ),
        (
            "sound-raw",
            include_str!("fixtures/spec_057/play-sound-raw.hex"),
            0x1234_5678,
        ),
        (
            "sound-max",
            include_str!("fixtures/spec_057/play-sound-max.hex"),
            u32::MAX,
        ),
    ] {
        let bytes = fixture(text);
        let expected = SmsgPlaySound {
            sound_id: SoundKitId::new(sound_id),
        };
        let decoded = SmsgPlaySound::decode_body(&bytes).unwrap();
        let opcode: u16 = SmsgPlaySound::OPCODE;
        assert_eq!(opcode, 0x02D2, "{label}");
        assert_eq!(decoded, expected, "{label}");
        assert_eq!(decoded.sound_id.value(), sound_id, "{label}");
        assert_eq!(expected.encoded_body_len().unwrap(), bytes.len(), "{label}");
        assert_eq!(expected.encode_body().unwrap(), bytes, "{label}");
        assert_fixed_four_byte_boundaries(&bytes, SmsgPlaySound::decode_body);
    }
}

#[test]
fn cinematic_client_requests_are_distinct_empty_bodies() {
    let bytes = fixture(include_str!("fixtures/spec_057/cinematic-empty.hex"));
    let opening = CmsgOpeningCinematic;
    let next = CmsgNextCinematicCamera;
    let complete = CmsgCompleteCinematic;

    let opening_opcode: u32 = CmsgOpeningCinematic::OPCODE;
    let next_opcode: u32 = CmsgNextCinematicCamera::OPCODE;
    let complete_opcode: u32 = CmsgCompleteCinematic::OPCODE;
    assert_eq!(opening_opcode, 0x00F9);
    assert_eq!(next_opcode, 0x00FB);
    assert_eq!(complete_opcode, 0x00FC);
    assert_eq!(CmsgOpeningCinematic::decode_body(&bytes).unwrap(), opening);
    assert_eq!(CmsgNextCinematicCamera::decode_body(&bytes).unwrap(), next);
    assert_eq!(
        CmsgCompleteCinematic::decode_body(&bytes).unwrap(),
        complete
    );
    assert_eq!(opening.encoded_body_len().unwrap(), 0);
    assert_eq!(opening.encode_body().unwrap(), bytes);
    assert_eq!(next.encoded_body_len().unwrap(), 0);
    assert_eq!(complete.encoded_body_len().unwrap(), 0);
    assert_eq!(next.encode_body().unwrap(), bytes);
    assert_eq!(complete.encode_body().unwrap(), bytes);

    assert!(matches!(
        CmsgOpeningCinematic::decode_body(&[0x00]),
        Err(PresentationError::Read(ReadError::TrailingBytes { .. }))
    ));
    assert!(matches!(
        CmsgNextCinematicCamera::decode_body(&[0x00]),
        Err(PresentationError::Read(ReadError::TrailingBytes { .. }))
    ));
    assert!(matches!(
        CmsgCompleteCinematic::decode_body(&[0x00]),
        Err(PresentationError::Read(ReadError::TrailingBytes { .. }))
    ));
}

fn assert_fixed_body_boundaries<T>(
    bytes: &[u8],
    decode: fn(&[u8]) -> Result<T, PresentationError>,
) {
    for prefix in (0..bytes.len()).filter_map(|end| bytes.get(..end)) {
        assert!(matches!(
            decode(prefix),
            Err(PresentationError::Read(
                ReadError::Truncated { .. } | ReadError::MissingTerminator { .. }
            ) | PresentationError::Primitive(PrimitiveError::Read(
                ReadError::Truncated { .. } | ReadError::MissingTerminator { .. }
            )),)
        ));
    }
    let mut trailing = bytes.to_vec();
    trailing.push(0xEE);
    assert!(matches!(
        decode(&trailing),
        Err(PresentationError::Read(ReadError::TrailingBytes { .. }))
    ));
}

#[test]
fn raw_game_time_and_warning_fields_match_independent_bytes() {
    let update_bytes = fixture(include_str!("fixtures/spec_057/game-time-update.hex"));
    let update = SmsgGameTimeUpdate {
        encoded_time: 0x1122_3344,
        timezone_hours: 0x5566_7788,
    };
    assert_eq!(SmsgGameTimeUpdate::OPCODE, 0x0043);
    assert_eq!(
        SmsgGameTimeUpdate::decode_body(&update_bytes).unwrap(),
        update
    );
    assert_eq!(update.encoded_body_len().unwrap(), update_bytes.len());
    assert_eq!(update.encode_body().unwrap(), update_bytes);
    assert_fixed_body_boundaries(&update_bytes, SmsgGameTimeUpdate::decode_body);

    let set_bytes = fixture(include_str!("fixtures/spec_057/game-time-set.hex"));
    let set = SmsgGameTimeSet {
        encoded_time: 0xDEAD_BEEF,
        timezone_hours: 0x1234_5678,
    };
    assert_eq!(SmsgGameTimeSet::OPCODE, 0x0045);
    assert_eq!(SmsgGameTimeSet::decode_body(&set_bytes).unwrap(), set);
    assert_eq!(set.encoded_body_len().unwrap(), set_bytes.len());
    assert_eq!(set.encode_body().unwrap(), set_bytes);
    assert_fixed_body_boundaries(&set_bytes, SmsgGameTimeSet::decode_body);

    let speed_bytes = fixture(include_str!("fixtures/spec_057/game-speed-set.hex"));
    let speed = SmsgGameSpeedSet {
        minutes_per_second: F32Bits::from_bits(0x7FC1_2345),
    };
    assert_eq!(SmsgGameSpeedSet::OPCODE, 0x0047);
    assert_eq!(SmsgGameSpeedSet::decode_body(&speed_bytes).unwrap(), speed);
    assert_eq!(speed.encoded_body_len().unwrap(), speed_bytes.len());
    assert_eq!(speed.encode_body().unwrap(), speed_bytes);
    assert_fixed_four_byte_boundaries(&speed_bytes, SmsgGameSpeedSet::decode_body);

    let server_time_bytes = fixture(include_str!("fixtures/spec_057/server-time.hex"));
    let server_time = SmsgServerTime {
        encoded_time: 0x7856_3412,
        last_tick: 0xF0DE_BC9A,
    };
    assert_eq!(SmsgServerTime::OPCODE, 0x0049);
    assert_eq!(
        SmsgServerTime::decode_body(&server_time_bytes).unwrap(),
        server_time
    );
    assert_eq!(
        server_time.encoded_body_len().unwrap(),
        server_time_bytes.len()
    );
    assert_eq!(server_time.encode_body().unwrap(), server_time_bytes);
    assert_fixed_body_boundaries(&server_time_bytes, SmsgServerTime::decode_body);

    let warning_bytes = fixture(include_str!("fixtures/spec_057/play-time-warning.hex"));
    let warning = SmsgPlayTimeWarning {
        flags: 0xA500_2000,
        seconds: -1_234_567,
    };
    assert_eq!(SmsgPlayTimeWarning::OPCODE, 0x02F5);
    assert_eq!(
        SmsgPlayTimeWarning::decode_body(&warning_bytes).unwrap(),
        warning
    );
    assert_eq!(warning.encoded_body_len().unwrap(), warning_bytes.len());
    assert_eq!(warning.encode_body().unwrap(), warning_bytes);
    assert_fixed_body_boundaries(&warning_bytes, SmsgPlayTimeWarning::decode_body);
}

#[test]
fn counted_world_state_bodies_check_boundaries_and_preserve_raw_words() {
    let bytes = fixture(include_str!("fixtures/spec_057/world-states-init.hex"));
    let expected_states = vec![
        WorldState {
            state: 0x1122_3344,
            value: 0xAABB_CCDD,
        },
        WorldState {
            state: u32::MAX,
            value: 0,
        },
    ];
    let expected = SmsgInitWorldStates::try_new(
        WorldMapId::new(0x0102_0304),
        WorldAreaId::new(0xA1B2_C3D4),
        WorldAreaId::new(0x5566_7788),
        expected_states,
    )
    .unwrap();
    assert_eq!(SmsgInitWorldStates::OPCODE, 0x02C2);
    let decoded = SmsgInitWorldStates::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.states(), expected.states());
    assert_eq!(decoded.map_id.value(), 0x0102_0304);
    assert_eq!(decoded.zone_id.value(), 0xA1B2_C3D4);
    assert_eq!(decoded.sub_area_id.value(), 0x5566_7788);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_fixed_body_boundaries(&bytes, SmsgInitWorldStates::decode_body);

    let empty_bytes = fixture(include_str!(
        "fixtures/spec_057/world-states-init-empty.hex"
    ));
    let empty = SmsgInitWorldStates::try_new(
        WorldMapId::new(0x1122_3344),
        WorldAreaId::new(0x5566_7788),
        WorldAreaId::new(0x99AA_BBCC),
        Vec::new(),
    )
    .unwrap();
    assert_eq!(
        SmsgInitWorldStates::decode_body(&empty_bytes).unwrap(),
        empty
    );
    assert_eq!(empty.encode_body().unwrap(), empty_bytes);
    assert_eq!(empty.encoded_body_len().unwrap(), 14);

    let one_record_bytes = fixture(include_str!(
        "fixtures/spec_057/world-states-init-one-max-ids.hex"
    ));
    let one_record = SmsgInitWorldStates::try_new(
        WorldMapId::new(u32::MAX),
        WorldAreaId::new(u32::MAX),
        WorldAreaId::new(u32::MAX),
        vec![WorldState {
            state: 0x1122_3344,
            value: 0xAABB_CCDD,
        }],
    )
    .unwrap();
    assert_eq!(
        SmsgInitWorldStates::decode_body(&one_record_bytes).unwrap(),
        one_record
    );
    assert_eq!(
        one_record.encoded_body_len().unwrap(),
        one_record_bytes.len()
    );
    assert_eq!(one_record.encode_body().unwrap(), one_record_bytes);
    assert_fixed_body_boundaries(&one_record_bytes, SmsgInitWorldStates::decode_body);

    let update_bytes = fixture(include_str!("fixtures/spec_057/world-state-update.hex"));
    let update = SmsgUpdateWorldState {
        world_state: WorldState {
            state: 0x1122_3344,
            value: 0xAABB_CCDD,
        },
    };
    assert_eq!(SmsgUpdateWorldState::OPCODE, 0x02C3);
    assert_eq!(
        SmsgUpdateWorldState::decode_body(&update_bytes).unwrap(),
        update
    );
    assert_eq!(update.encoded_body_len().unwrap(), update_bytes.len());
    assert_eq!(update.encode_body().unwrap(), update_bytes);
    assert_fixed_body_boundaries(&update_bytes, SmsgUpdateWorldState::decode_body);

    let mut missing_record = empty_bytes.clone();
    missing_record[12] = 1;
    assert!(matches!(
        SmsgInitWorldStates::decode_body(&missing_record),
        Err(PresentationError::Read(ReadError::Truncated { .. }))
    ));

    let mut maximum_declared_count_without_records = empty_bytes.clone();
    maximum_declared_count_without_records[12..14].copy_from_slice(&u16::MAX.to_le_bytes());
    assert!(matches!(
        SmsgInitWorldStates::decode_body(&maximum_declared_count_without_records),
        Err(PresentationError::Read(ReadError::Truncated { .. }))
    ));
    let mut trailing = empty_bytes;
    trailing.push(0);
    assert!(matches!(
        SmsgInitWorldStates::decode_body(&trailing),
        Err(PresentationError::Read(ReadError::TrailingBytes { .. }))
    ));
}

#[test]
fn world_state_count_maximum_and_maximum_plus_one_are_checked() {
    let mut states = Vec::new();
    states.try_reserve_exact(usize::from(u16::MAX)).unwrap();
    for value in 0..u16::MAX {
        states.push(WorldState {
            state: u32::from(value),
            value: u32::MAX - u32::from(value),
        });
    }
    let maximum = SmsgInitWorldStates::try_new(
        WorldMapId::new(0),
        WorldAreaId::new(0),
        WorldAreaId::new(0),
        states,
    )
    .unwrap();
    assert_eq!(maximum.encoded_body_len().unwrap(), 524_294);
    let bytes = maximum.encode_body().unwrap();
    assert_eq!(bytes.len(), 524_294);
    assert_eq!(bytes.get(12..14).unwrap(), &[0xFF, 0xFF]);

    let mut expected = Vec::new();
    expected.try_reserve_exact(524_294).unwrap();
    expected.extend_from_slice(&[0; 12]);
    expected.extend_from_slice(&[0xFF, 0xFF]);
    for value in 0..u16::MAX {
        let value = u32::from(value);
        expected.extend_from_slice(&value.to_le_bytes());
        expected.extend_from_slice(&(u32::MAX - value).to_le_bytes());
    }
    assert_eq!(
        bytes, expected,
        "maximum-count body matches independent bytes"
    );
    assert_eq!(SmsgInitWorldStates::decode_body(&bytes).unwrap(), maximum);

    let mut too_many = Vec::new();
    too_many
        .try_reserve_exact(usize::from(u16::MAX) + 1)
        .unwrap();
    for _ in 0..=u16::MAX {
        too_many.push(WorldState::default());
    }
    assert!(matches!(
        SmsgInitWorldStates::try_new(
            WorldMapId::new(0),
            WorldAreaId::new(0),
            WorldAreaId::new(0),
            too_many,
        ),
        Err(PresentationError::CountOverflow { .. })
    ));
}

#[test]
fn weather_keeps_float_bits_and_noncanonical_change_octets() {
    let bytes = fixture(include_str!("fixtures/spec_057/weather.hex"));
    let expected = SmsgWeather {
        weather_id: 0x1122_3344,
        intensity: F32Bits::from_bits(0xC020_0000),
        abrupt: 0xFE,
    };
    assert_eq!(SmsgWeather::OPCODE, 0x02F4);
    assert_eq!(SmsgWeather::decode_body(&bytes).unwrap(), expected);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_fixed_body_boundaries(&bytes, SmsgWeather::decode_body);
}

#[test]
fn difficulty_requests_match_literal_bodies() {
    let change_bytes = fixture(include_str!(
        "fixtures/spec_057/change-player-difficulty.hex"
    ));
    let change = CmsgChangePlayerDifficulty {
        difficulty: 0x89AB_CDEF,
    };
    assert_eq!(CmsgChangePlayerDifficulty::OPCODE, 0x01FD);
    assert_eq!(
        CmsgChangePlayerDifficulty::decode_body(&change_bytes).unwrap(),
        change
    );
    assert_eq!(change.encoded_body_len().unwrap(), change_bytes.len());
    assert_eq!(change.encode_body().unwrap(), change_bytes);
    assert_fixed_four_byte_boundaries(&change_bytes, CmsgChangePlayerDifficulty::decode_body);

    let client_bytes = fixture(include_str!(
        "fixtures/spec_057/set-dungeon-difficulty-client.hex"
    ));
    let client = CmsgSetDungeonDifficulty {
        difficulty: 0x0102_0304,
    };
    assert_eq!(CmsgSetDungeonDifficulty::OPCODE, 0x0329);
    assert_eq!(
        CmsgSetDungeonDifficulty::decode_body(&client_bytes).unwrap(),
        client
    );
    assert_eq!(client.encoded_body_len().unwrap(), client_bytes.len());
    assert_eq!(client.encode_body().unwrap(), client_bytes);
    assert_fixed_four_byte_boundaries(&client_bytes, CmsgSetDungeonDifficulty::decode_body);

    let server_bytes = fixture(include_str!(
        "fixtures/spec_057/set-dungeon-difficulty-server.hex"
    ));
    let server = SmsgSetDungeonDifficulty {
        difficulty: 0x0102_0304,
        unknown: 0x1122_3344,
        is_in_group: 2,
    };
    assert_eq!(SmsgSetDungeonDifficulty::OPCODE, 0x0329);
    assert_eq!(
        SmsgSetDungeonDifficulty::decode_body(&server_bytes).unwrap(),
        server
    );
    assert_eq!(server.encoded_body_len().unwrap(), server_bytes.len());
    assert_eq!(server.encode_body().unwrap(), server_bytes);
    assert_fixed_body_boundaries(&server_bytes, SmsgSetDungeonDifficulty::decode_body);
}

#[test]
fn difficulty_result_branches_match_literal_bodies() {
    let cases = [
        (
            "code-0",
            include_str!("fixtures/spec_057/difficulty-result-0.hex"),
            PlayerDifficultyChangeResult::Code0 { difficulty: 0x7E },
        ),
        (
            "code-1",
            include_str!("fixtures/spec_057/difficulty-result-1.hex"),
            PlayerDifficultyChangeResult::Code1 { value: 0x1122_3344 },
        ),
        (
            "code-2",
            include_str!("fixtures/spec_057/difficulty-result-2.hex"),
            PlayerDifficultyChangeResult::Code2,
        ),
        (
            "code-3",
            include_str!("fixtures/spec_057/difficulty-result-3.hex"),
            PlayerDifficultyChangeResult::Code3,
        ),
        (
            "code-4",
            include_str!("fixtures/spec_057/difficulty-result-4.hex"),
            PlayerDifficultyChangeResult::Code4,
        ),
        (
            "code-5",
            include_str!("fixtures/spec_057/difficulty-result-5.hex"),
            PlayerDifficultyChangeResult::Code5,
        ),
        (
            "code-6",
            include_str!("fixtures/spec_057/difficulty-result-6.hex"),
            PlayerDifficultyChangeResult::Code6 { value: 0xA1B2_C3D4 },
        ),
        (
            "code-7",
            include_str!("fixtures/spec_057/difficulty-result-7.hex"),
            PlayerDifficultyChangeResult::Code7,
        ),
        (
            "code-8",
            include_str!("fixtures/spec_057/difficulty-result-8.hex"),
            PlayerDifficultyChangeResult::Code8 { value: 0x1234_5678 },
        ),
        (
            "code-9",
            include_str!("fixtures/spec_057/difficulty-result-9.hex"),
            PlayerDifficultyChangeResult::Code9,
        ),
        (
            "unknown",
            include_str!("fixtures/spec_057/difficulty-result-unknown.hex"),
            PlayerDifficultyChangeResult::Unknown(0xAABB_CCDD),
        ),
    ];
    assert_eq!(SmsgChangePlayerDifficultyResult::OPCODE, 0x020E);
    for (label, text, result) in cases {
        let body = fixture(text);
        let message = SmsgChangePlayerDifficultyResult { result };
        assert_eq!(
            SmsgChangePlayerDifficultyResult::decode_body(&body).unwrap(),
            message,
            "{label}"
        );
        assert_eq!(message.encoded_body_len().unwrap(), body.len(), "{label}");
        assert_eq!(message.encode_body().unwrap(), body, "{label}");
        assert_fixed_body_boundaries(&body, SmsgChangePlayerDifficultyResult::decode_body);
    }
}

#[test]
fn difficulty_result_unknown_variant_rejects_known_selectors() {
    for selector in 0..=9 {
        let message = SmsgChangePlayerDifficultyResult {
            result: PlayerDifficultyChangeResult::Unknown(selector),
        };
        assert!(matches!(
            message.encoded_body_len(),
            Err(PresentationError::KnownDifficultyResultAsUnknown {
                selector: found
            }) if found == selector
        ));
        assert!(matches!(
            message.encode_body(),
            Err(PresentationError::KnownDifficultyResultAsUnknown {
                selector: found
            }) if found == selector
        ));
    }
}

#[test]
fn lighting_camera_and_packed_guid_layouts_are_exact() {
    let lighting_bytes = fixture(include_str!("fixtures/spec_057/override-light.hex"));
    let lighting = SmsgOverrideLight {
        default_id: 0x0102_0304,
        override_id: 0x1122_3344,
        fade_in_time: 0x1234_5678,
    };
    assert_eq!(SmsgOverrideLight::OPCODE, 0x0412);
    assert_eq!(
        SmsgOverrideLight::decode_body(&lighting_bytes).unwrap(),
        lighting
    );
    assert_eq!(lighting.encoded_body_len().unwrap(), lighting_bytes.len());
    assert_eq!(lighting.encode_body().unwrap(), lighting_bytes);
    assert_fixed_body_boundaries(&lighting_bytes, SmsgOverrideLight::decode_body);

    let camera_bytes = fixture(include_str!("fixtures/spec_057/camera-shake.hex"));
    let camera = SmsgCameraShake {
        camera_shake_id: 0x1122_3344,
        unknown: 0x89AB_CDEF,
    };
    assert_eq!(SmsgCameraShake::OPCODE, 0x050A);
    assert_eq!(SmsgCameraShake::decode_body(&camera_bytes).unwrap(), camera);
    assert_eq!(camera.encoded_body_len().unwrap(), camera_bytes.len());
    assert_eq!(camera.encode_body().unwrap(), camera_bytes);
    assert_fixed_body_boundaries(&camera_bytes, SmsgCameraShake::decode_body);

    let packed_bytes = fixture(include_str!(
        "fixtures/spec_057/force-display-update-packed-guid.hex"
    ));
    let packed = SmsgForceDisplayUpdate {
        target: Guid::new(0x0102_0304_0506_0708),
    };
    assert_eq!(SmsgForceDisplayUpdate::OPCODE, 0x0403);
    assert_eq!(
        SmsgForceDisplayUpdate::decode_body(&packed_bytes).unwrap(),
        packed
    );
    assert_eq!(packed.encoded_body_len().unwrap(), packed_bytes.len());
    assert_eq!(packed.encode_body().unwrap(), packed_bytes);
    assert_fixed_body_boundaries(&packed_bytes, SmsgForceDisplayUpdate::decode_body);

    let selected_zero = fixture(include_str!(
        "fixtures/spec_057/force-display-update-selected-zero.hex"
    ));
    let decoded_zero = SmsgForceDisplayUpdate::decode_body(&selected_zero).unwrap();
    assert_eq!(decoded_zero.target, Guid::new(0));
    let canonical_bytes = decoded_zero.encode_body().unwrap();
    assert_eq!(decoded_zero.encoded_body_len().unwrap(), 1);
    assert_eq!(
        canonical_bytes.len(),
        decoded_zero.encoded_body_len().unwrap()
    );
    assert_eq!(
        canonical_bytes,
        fixture(include_str!(
            "fixtures/spec_057/force-display-update-zero-canonical.hex"
        ))
    );
}

#[test]
fn summon_cancel_is_a_native_empty_presentation_signal() {
    let empty = fixture(include_str!("fixtures/spec_057/summon-cancel-empty.hex"));
    assert_eq!(SmsgSummonCancel::OPCODE, 0x0424);
    assert_eq!(
        SmsgSummonCancel::decode_body(&empty).unwrap(),
        SmsgSummonCancel
    );
    assert_eq!(SmsgSummonCancel.encoded_body_len().unwrap(), 0);
    assert_eq!(SmsgSummonCancel.encode_body().unwrap(), empty);
    assert!(matches!(
        SmsgSummonCancel::decode_body(&[0]),
        Err(PresentationError::Read(ReadError::TrailingBytes { .. }))
    ));
}

proptest! {
    #[test]
    fn arbitrary_cinematic_bodies_remain_bounded(bytes in collection::vec(any::<u8>(), 0..16)) {
        if let Ok(message) = SmsgPlayMusic::decode_body(&bytes) {
            prop_assert_eq!(bytes.len(), 4);
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = SmsgPlaySound::decode_body(&bytes) {
            prop_assert_eq!(bytes.len(), 4);
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = SmsgTriggerCinematic::decode_body(&bytes) {
            prop_assert_eq!(bytes.len(), 4);
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = CmsgOpeningCinematic::decode_body(&bytes) {
            prop_assert!(bytes.is_empty());
            prop_assert!(message.encode_body().unwrap().is_empty());
        }
        if let Ok(message) = CmsgNextCinematicCamera::decode_body(&bytes) {
            prop_assert!(bytes.is_empty());
            prop_assert!(message.encode_body().unwrap().is_empty());
        }
        if let Ok(message) = CmsgCompleteCinematic::decode_body(&bytes) {
            prop_assert!(bytes.is_empty());
            prop_assert!(message.encode_body().unwrap().is_empty());
        }
        if let Ok(message) = SmsgGameTimeUpdate::decode_body(&bytes) {
            prop_assert_eq!(SmsgGameTimeUpdate::decode_body(&message.encode_body().unwrap()).unwrap(), message);
        }
        if let Ok(message) = SmsgGameTimeSet::decode_body(&bytes) {
            prop_assert_eq!(SmsgGameTimeSet::decode_body(&message.encode_body().unwrap()).unwrap(), message);
        }
        if let Ok(message) = SmsgGameSpeedSet::decode_body(&bytes) {
            prop_assert_eq!(SmsgGameSpeedSet::decode_body(&message.encode_body().unwrap()).unwrap(), message);
        }
        if let Ok(message) = SmsgServerTime::decode_body(&bytes) {
            prop_assert_eq!(SmsgServerTime::decode_body(&message.encode_body().unwrap()).unwrap(), message);
        }
        if let Ok(message) = SmsgPlayTimeWarning::decode_body(&bytes) {
            prop_assert_eq!(SmsgPlayTimeWarning::decode_body(&message.encode_body().unwrap()).unwrap(), message);
        }
        if let Ok(message) = SmsgInitWorldStates::decode_body(&bytes) {
            prop_assert_eq!(SmsgInitWorldStates::decode_body(&message.encode_body().unwrap()).unwrap(), message);
        }
        if let Ok(message) = SmsgUpdateWorldState::decode_body(&bytes) {
            prop_assert_eq!(SmsgUpdateWorldState::decode_body(&message.encode_body().unwrap()).unwrap(), message);
        }
        if let Ok(message) = SmsgWeather::decode_body(&bytes) {
            prop_assert_eq!(SmsgWeather::decode_body(&message.encode_body().unwrap()).unwrap(), message);
        }
        if let Ok(message) = CmsgChangePlayerDifficulty::decode_body(&bytes) {
            prop_assert_eq!(CmsgChangePlayerDifficulty::decode_body(&message.encode_body().unwrap()).unwrap(), message);
        }
        if let Ok(message) = CmsgSetDungeonDifficulty::decode_body(&bytes) {
            prop_assert_eq!(CmsgSetDungeonDifficulty::decode_body(&message.encode_body().unwrap()).unwrap(), message);
        }
        if let Ok(message) = SmsgSetDungeonDifficulty::decode_body(&bytes) {
            prop_assert_eq!(SmsgSetDungeonDifficulty::decode_body(&message.encode_body().unwrap()).unwrap(), message);
        }
        if let Ok(message) = SmsgChangePlayerDifficultyResult::decode_body(&bytes) {
            prop_assert_eq!(SmsgChangePlayerDifficultyResult::decode_body(&message.encode_body().unwrap()).unwrap(), message);
        }
        if let Ok(message) = SmsgOverrideLight::decode_body(&bytes) {
            prop_assert_eq!(SmsgOverrideLight::decode_body(&message.encode_body().unwrap()).unwrap(), message);
        }
        if let Ok(message) = SmsgForceDisplayUpdate::decode_body(&bytes) {
            prop_assert_eq!(SmsgForceDisplayUpdate::decode_body(&message.encode_body().unwrap()).unwrap(), message);
        }
        if let Ok(message) = SmsgCameraShake::decode_body(&bytes) {
            prop_assert_eq!(SmsgCameraShake::decode_body(&message.encode_body().unwrap()).unwrap(), message);
        }
        if let Ok(message) = SmsgSummonCancel::decode_body(&bytes) {
            prop_assert!(message.encode_body().unwrap().is_empty());
        }
    }
}
