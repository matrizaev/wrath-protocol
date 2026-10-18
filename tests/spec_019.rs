//! Independent SPEC-019 mover-prefix, nested-layout and directional tests.

use proptest::{collection, prop_assert_eq, proptest};
use wrath_protocol::codec::ReadError;
use wrath_protocol::types::{F32Bits, Guid, PrimitiveError, Vector4};
use wrath_protocol::world::framing::{
    FramePrefix, PreparedClientFrame, PreparedServerFrame, decode_client_frame,
    decode_client_prefix, decode_server_frame, decode_server_prefix,
};
use wrath_protocol::world::messages::player_movement::{
    MsgMoveFallLand, MsgMoveHeartbeat, MsgMoveJump, MsgMoveSetFacing, MsgMoveSetPitch,
    MsgMoveSetRunMode, MsgMoveSetWalkMode, MsgMoveStartAscend, MsgMoveStartDescend,
    MsgMoveStartForward, MsgMoveStartPitchDown, MsgMoveStartPitchUp, MsgMoveStartStrafeLeft,
    MsgMoveStartStrafeRight, MsgMoveStartSwim, MsgMoveStartTurnLeft, MsgMoveStartTurnRight,
    MsgMoveStop, MsgMoveStopAscend, MsgMoveStopPitch, MsgMoveStopStrafe, MsgMoveStopSwim,
    MsgMoveStopTurn, PlayerMovementError, SmsgMoveUpdateCanTransitionBetweenSwimAndFly,
};
use wrath_protocol::world::movement::info::{
    ExtraMovementFlags, JumpMovement, MovementFlags, MovementInfo, MovementInfoError,
    MovementInfoFields, TransportMovement,
};
use wrath_protocol::world::opcode::{
    ClientOpcode, CodecStatus, DirectionClaim, OpcodeError, ServerOpcode, opcode_info,
    resolve_client_opcode, resolve_server_opcode,
};

#[expect(
    clippy::unwrap_used,
    reason = "checked-in literal hex is trusted test data"
)]
fn hex(text: &str) -> Vec<u8> {
    let compact: String = text.split_whitespace().collect();
    compact
        .as_bytes()
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect()
}

#[expect(
    clippy::unwrap_used,
    reason = "fixture columns are checked-in literal data"
)]
fn shape(columns: &[&str]) -> MovementInfo {
    MovementInfo::try_from(MovementInfoFields {
        flags: MovementFlags::from_bits(u32::from_str_radix(columns.get(1).unwrap(), 16).unwrap()),
        extra_flags: ExtraMovementFlags::from_bits(
            u16::from_str_radix(columns.get(2).unwrap(), 16).unwrap(),
        ),
        timestamp: 0x1122_3344,
        position: Vector4::new(
            [0x8000_0000, 0x7fc1_2345, 0x7fa5_4321, 0xff80_0000].map(F32Bits::from_bits),
        ),
        transport: (columns.get(4) == Some(&"1")).then(|| {
            TransportMovement::new(
                Guid::new(u64::from_str_radix(columns.get(3).unwrap(), 16).unwrap()),
                Vector4::new(
                    [0x3f80_0000, 0xc000_0000, 0x7fca_bcde, 0x8000_0000].map(F32Bits::from_bits),
                ),
                0x5566_7788,
                0xff,
                (columns.get(5) == Some(&"1")).then_some(0x99aa_bbcc),
            )
        }),
        pitch: (columns.get(6) == Some(&"1")).then_some(F32Bits::from_bits(0x8000_0000)),
        fall_time: 0x0102_0304,
        jump: (columns.get(7) == Some(&"1")).then_some(JumpMovement::new(
            F32Bits::from_bits(0x40a0_0000),
            F32Bits::from_bits(0x3e80_0000),
            F32Bits::from_bits(0x3f40_0000),
            F32Bits::from_bits(0x40c0_0000),
        )),
        spline_elevation: (columns.get(8) == Some(&"1")).then_some(F32Bits::from_bits(0xffc0_1234)),
    })
    .unwrap()
}

fn truncated(error: &PlayerMovementError) -> bool {
    matches!(
        error,
        PlayerMovementError::Primitive(PrimitiveError::Read(ReadError::Truncated { .. }))
            | PlayerMovementError::Movement {
                source: MovementInfoError::Read(ReadError::Truncated { .. })
                    | MovementInfoError::Primitive(PrimitiveError::Read(
                        ReadError::Truncated { .. }
                    )),
                ..
            }
    )
}

// Test adapters only. All construction, sizes and body parsing use public APIs.
macro_rules! movement_case {
    ($test:ident, $ty:ty, $opcode:literal) => {
        #[test]
        fn $test() {
            const OP: u16 = $opcode;
            assert_eq!(<$ty>::OPCODE, u32::from(OP));
            assert_eq!(<$ty>::SERVER_OPCODE, OP);
            assert_eq!(
                resolve_client_opcode(ClientOpcode::new(u32::from(OP)))
                    .unwrap()
                    .codec_status(),
                CodecStatus::Implemented
            );
            assert_eq!(
                resolve_server_opcode(ServerOpcode::new(OP))
                    .unwrap()
                    .codec_status(),
                CodecStatus::Implemented
            );
            exercise_body!($ty, OP, true);
        }
    };
}

macro_rules! exercise_body {
    ($ty:ty, $opcode:expr, $client:expr) => {{
        let mover = Guid::new(0xa100_0000_0000_0023);
        let mut count = 0_usize;
        for row in include_str!("fixtures/spec_018/shapes.tsv").lines().filter(|l| !l.starts_with('#')) {
            let columns: Vec<_> = row.split('\t').collect();
            let id = format!("S019-{:04X}-{}", $opcode, columns[0]);
            let expected_info = shape(&columns);
            let built = <$ty>::try_new(mover, expected_info).unwrap();
            let mut bytes = hex("81 23 a1");
            bytes.extend(hex(columns[10]));
            let expected_len: usize = columns[9].parse::<usize>().unwrap().checked_add(3).unwrap();
            let decoded = <$ty>::decode_body(&bytes).unwrap();
            assert_eq!(decoded.guid(), mover, "{id} READ guid");
            assert_eq!(*decoded.info(), expected_info, "{id} READ fields");
            assert_eq!(built.encode_body().unwrap(), bytes, "{id} WRITE");
            assert_eq!(built.encoded_body_len().unwrap(), expected_len, "{id} LENGTH");
            for end in 0..bytes.len() {
                assert!(truncated(&<$ty>::decode_body(&bytes[..end]).unwrap_err()), "{id} PREFIX {end}");
            }
            let mut trailing = bytes.clone();
            trailing.push(0xee);
            assert!(matches!(<$ty>::decode_body(&trailing), Err(PlayerMovementError::Read(ReadError::TrailingBytes { offset, remaining: 1 })) if offset == bytes.len()), "{id} TRAIL");
            // Separate frame expectations for both directions: only headers differ.
            let server = PreparedServerFrame::new(ServerOpcode::new($opcode), &bytes).unwrap();
            let mut expected = u16::try_from(bytes.len().checked_add(2).unwrap()).unwrap().to_be_bytes().to_vec();
            expected.extend($opcode.to_le_bytes());
            expected.extend(&bytes);
            assert_eq!(server.as_bytes(), expected, "{id} SC frame");
            assert_eq!(decode_server_frame(server.as_bytes()).unwrap().body(), bytes);
            if $client {
                let client = PreparedClientFrame::new(ClientOpcode::new(u32::from($opcode)), &bytes).unwrap();
                let mut expected = u16::try_from(bytes.len().checked_add(4).unwrap()).unwrap().to_be_bytes().to_vec();
                expected.extend(u32::from($opcode).to_le_bytes());
                expected.extend(&bytes);
                assert_eq!(client.as_bytes(), expected, "{id} CS frame");
                assert_eq!(decode_client_frame(client.as_bytes()).unwrap().body(), bytes);
            }
            count = count.checked_add(1).unwrap();
        }
        assert_eq!(count, 130);
        // Independent full-mask outer GUID plus the literal 88-byte nested maximum.
        let full_row = include_str!("fixtures/spec_018/shapes.tsv").lines()
            .find(|row| row.starts_with("S018-MI-FULL\t")).unwrap();
        let columns: Vec<_> = full_row.split('\t').collect();
        let mut maximum = hex("ff 11 22 33 44 55 66 77 88");
        maximum.extend(hex(columns[10]));
        let built = <$ty>::try_new(Guid::new(0x8877_6655_4433_2211), shape(&columns)).unwrap();
        assert_eq!(maximum.len(), 97);
        assert_eq!(built.encoded_body_len().unwrap(), 97);
        assert_eq!(built.encode_body().unwrap(), maximum);
        assert_eq!(<$ty>::decode_body(&maximum).unwrap(), built);
        for end in 0..97 {
            assert!(truncated(&<$ty>::decode_body(&maximum[..end]).unwrap_err()));
        }
        maximum.push(0);
        assert!(matches!(<$ty>::decode_body(&maximum), Err(PlayerMovementError::Read(ReadError::TrailingBytes { offset: 97, remaining: 1 }))));
    }};
}

movement_case!(start_forward_both_directions, MsgMoveStartForward, 0x00B5);
movement_case!(stop_both_directions, MsgMoveStop, 0x00B7);
movement_case!(strafe_left_both_directions, MsgMoveStartStrafeLeft, 0x00B8);
movement_case!(
    strafe_right_both_directions,
    MsgMoveStartStrafeRight,
    0x00B9
);
movement_case!(stop_strafe_both_directions, MsgMoveStopStrafe, 0x00BA);
movement_case!(jump_both_directions, MsgMoveJump, 0x00BB);
movement_case!(turn_left_both_directions, MsgMoveStartTurnLeft, 0x00BC);
movement_case!(turn_right_both_directions, MsgMoveStartTurnRight, 0x00BD);
movement_case!(stop_turn_both_directions, MsgMoveStopTurn, 0x00BE);
movement_case!(pitch_up_both_directions, MsgMoveStartPitchUp, 0x00BF);
movement_case!(pitch_down_both_directions, MsgMoveStartPitchDown, 0x00C0);
movement_case!(stop_pitch_both_directions, MsgMoveStopPitch, 0x00C1);
movement_case!(run_both_directions, MsgMoveSetRunMode, 0x00C2);
movement_case!(walk_both_directions, MsgMoveSetWalkMode, 0x00C3);
movement_case!(fall_land_both_directions, MsgMoveFallLand, 0x00C9);
movement_case!(start_swim_both_directions, MsgMoveStartSwim, 0x00CA);
movement_case!(stop_swim_both_directions, MsgMoveStopSwim, 0x00CB);
movement_case!(facing_both_directions, MsgMoveSetFacing, 0x00DA);
movement_case!(pitch_both_directions, MsgMoveSetPitch, 0x00DB);
movement_case!(heartbeat_both_directions, MsgMoveHeartbeat, 0x00EE);
movement_case!(start_ascend_both_directions, MsgMoveStartAscend, 0x0359);
movement_case!(stop_ascend_both_directions, MsgMoveStopAscend, 0x035A);
movement_case!(start_descend_both_directions, MsgMoveStartDescend, 0x03A7);

#[test]
fn transition_native_server_receiver_admission_and_no_guessed_client_direction() {
    const OP: u16 = SmsgMoveUpdateCanTransitionBetweenSwimAndFly::OPCODE;
    assert_eq!(OP, 0x034A);
    exercise_body!(SmsgMoveUpdateCanTransitionBetweenSwimAndFly, OP, false);
    assert!(matches!(
        resolve_client_opcode(ClientOpcode::new(0x034A)),
        Err(OpcodeError::WrongDirection { .. })
    ));
    let info = resolve_server_opcode(ServerOpcode::new(OP)).unwrap();
    assert_eq!(info.codec_status(), CodecStatus::Implemented);
    assert_eq!(
        info.direction().server_to_client(),
        DirectionClaim::Catalogued
    );
    for extra in [0_u16, 0x4000, 0x8000, 0xc000] {
        let mut bytes = hex(include_str!("fixtures/spec_019/base.hex"));
        bytes[7..9].copy_from_slice(&extra.to_le_bytes());
        let value = SmsgMoveUpdateCanTransitionBetweenSwimAndFly::decode_body(&bytes).unwrap();
        assert_eq!(value.info().fields().extra_flags.bits(), extra);
        assert_eq!(value.encode_body().unwrap(), bytes);
    }
}

#[test]
fn independent_outer_guid_minimum_maximum_noncanonical_and_nested_error_context() {
    let base = hex(include_str!("fixtures/spec_019/base.hex"));
    let info = MovementInfo::decode(&base[3..]).unwrap();
    for (literal, mover, size) in [
        ("00", 0, 31),
        ("ff 11 22 33 44 55 66 77 88", 0x8877_6655_4433_2211, 39),
    ] {
        let mut bytes = hex(literal);
        bytes.extend(&base[3..]);
        let built = MsgMoveHeartbeat::try_new(Guid::new(mover), info).unwrap();
        assert_eq!(MsgMoveHeartbeat::decode_body(&bytes).unwrap(), built);
        assert_eq!(built.encode_body().unwrap(), bytes);
        assert_eq!(built.encoded_body_len().unwrap(), size);
    }
    let mut noncanonical = hex("ff 23 00 00 00 00 00 00 a1");
    noncanonical.extend(&base[3..]);
    assert_eq!(
        MsgMoveHeartbeat::decode_body(&noncanonical)
            .unwrap()
            .encode_body()
            .unwrap(),
        base
    );
    let mut missing_jump = base.clone();
    missing_jump[4] |= 0x10;
    assert!(matches!(
        MsgMoveHeartbeat::decode_body(&missing_jump),
        Err(PlayerMovementError::Movement {
            opcode: 0x00EE,
            source: MovementInfoError::Read(ReadError::Truncated { .. })
        })
    ));
    // Failed operation leaves independent subsequent decoding and input intact.
    assert_eq!(MsgMoveHeartbeat::decode_body(&base).unwrap().info(), &info);
}

#[test]
fn consecutive_plaintext_frames_keep_child_boundaries_and_opcode_identity() {
    let body = hex(include_str!("fixtures/spec_019/base.hex"));
    let client_a = PreparedClientFrame::new(ClientOpcode::new(0x00B5), &body).unwrap();
    let client_b = PreparedClientFrame::new(ClientOpcode::new(0x00EE), &body).unwrap();
    let mut stream = client_a.as_bytes().to_vec();
    stream.extend(client_b.as_bytes());
    let FramePrefix::Complete { frame, consumed } = decode_client_prefix(&stream).unwrap() else {
        panic!("complete client frame expected")
    };
    assert_eq!(consumed, client_a.as_bytes().len());
    assert_eq!(
        MsgMoveStartForward::decode_body(frame.body())
            .unwrap()
            .encode_body()
            .unwrap(),
        body
    );
    let second = decode_client_frame(&stream[consumed..]).unwrap();
    assert_eq!(second.opcode().value(), 0x00EE);
    assert_eq!(
        MsgMoveHeartbeat::decode_body(second.body())
            .unwrap()
            .encode_body()
            .unwrap(),
        body
    );
    let server_a = PreparedServerFrame::new(ServerOpcode::new(0x00B5), &body).unwrap();
    let server_b = PreparedServerFrame::new(ServerOpcode::new(0x034A), &body).unwrap();
    let mut stream = server_a.as_bytes().to_vec();
    stream.extend(server_b.as_bytes());
    let FramePrefix::Complete { frame, consumed } = decode_server_prefix(&stream).unwrap() else {
        panic!("complete server frame expected")
    };
    assert_eq!(frame.opcode().value(), 0x00B5);
    assert_eq!(consumed, server_a.as_bytes().len());
    assert_eq!(
        decode_server_frame(&stream[consumed..])
            .unwrap()
            .opcode()
            .value(),
        0x034A
    );
    // Same body does not determine opcode; types and frame metadata do.
    assert_ne!(opcode_info(0x00B5).unwrap(), opcode_info(0x00EE).unwrap());
}

macro_rules! arbitrary_case {
    ($ty:ty, $bytes:expr) => {
        if let Ok(value) = <$ty>::decode_body($bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(encoded.len(), value.encoded_body_len().unwrap());
            prop_assert_eq!(<$ty>::decode_body(&encoded).unwrap(), value);
        }
    };
}

proptest! {
    #[test]
    fn arbitrary_input_every_public_decoder(bytes in collection::vec(proptest::num::u8::ANY, 0..180)) {
        arbitrary_case!(MsgMoveStartForward, &bytes);
        arbitrary_case!(MsgMoveStop, &bytes);
        arbitrary_case!(MsgMoveStartStrafeLeft, &bytes);
        arbitrary_case!(MsgMoveStartStrafeRight, &bytes);
        arbitrary_case!(MsgMoveStopStrafe, &bytes);
        arbitrary_case!(MsgMoveJump, &bytes);
        arbitrary_case!(MsgMoveStartTurnLeft, &bytes);
        arbitrary_case!(MsgMoveStartTurnRight, &bytes);
        arbitrary_case!(MsgMoveStopTurn, &bytes);
        arbitrary_case!(MsgMoveStartPitchUp, &bytes);
        arbitrary_case!(MsgMoveStartPitchDown, &bytes);
        arbitrary_case!(MsgMoveStopPitch, &bytes);
        arbitrary_case!(MsgMoveSetRunMode, &bytes);
        arbitrary_case!(MsgMoveSetWalkMode, &bytes);
        arbitrary_case!(MsgMoveFallLand, &bytes);
        arbitrary_case!(MsgMoveStartSwim, &bytes);
        arbitrary_case!(MsgMoveStopSwim, &bytes);
        arbitrary_case!(MsgMoveSetFacing, &bytes);
        arbitrary_case!(MsgMoveSetPitch, &bytes);
        arbitrary_case!(MsgMoveHeartbeat, &bytes);
        arbitrary_case!(MsgMoveStartAscend, &bytes);
        arbitrary_case!(MsgMoveStopAscend, &bytes);
        arbitrary_case!(MsgMoveStartDescend, &bytes);
        arbitrary_case!(SmsgMoveUpdateCanTransitionBetweenSwimAndFly, &bytes);
    }

    #[test]
    fn structured_outer_and_nested_guids_preserve_state(mover in proptest::num::u64::ANY, transport in proptest::num::u64::ANY, timestamp in proptest::num::u32::ANY, words in proptest::array::uniform4(proptest::num::u32::ANY)) {
        let info = MovementInfo::try_from(MovementInfoFields {
            flags: MovementFlags::from_bits(0x8020_1203),
            extra_flags: ExtraMovementFlags::from_bits(0xc400),
            timestamp, position: Vector4::new(words.map(F32Bits::from_bits)),
            transport: Some(TransportMovement::new(Guid::new(transport), Vector4::new(words.map(F32Bits::from_bits)), timestamp, 0xff, Some(!timestamp))),
            pitch: Some(F32Bits::from_bits(words[0])), fall_time: !timestamp,
            jump: Some(JumpMovement::new(F32Bits::from_bits(words[0]), F32Bits::from_bits(words[1]), F32Bits::from_bits(words[2]), F32Bits::from_bits(words[3]))), spline_elevation: None,
        }).unwrap();
        let value = MsgMoveHeartbeat::try_new(Guid::new(mover), info).unwrap();
        let bytes = value.encode_body().unwrap();
        prop_assert_eq!(MsgMoveHeartbeat::decode_body(&bytes).unwrap(), value);
        prop_assert_eq!(bytes.len(), value.encoded_body_len().unwrap());
    }
}
