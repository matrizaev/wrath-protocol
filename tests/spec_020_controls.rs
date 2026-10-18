//! Independent native SPEC-020 transition, pitch and collision contracts.

use std::fmt::Debug;

use proptest::{collection, prop_assert_eq, proptest};
use wrath_protocol::codec::ReadError;
use wrath_protocol::types::{F32Bits, Guid, PrimitiveError, Vector4};
use wrath_protocol::world::framing::{
    PreparedClientFrame, PreparedServerFrame, decode_client_frame, decode_server_frame,
};
use wrath_protocol::world::messages::movement_control::{
    CmsgForcePitchRateChangeAck, MovementControlError, SmsgMoveSetCanTransitionBetweenSwimAndFly,
    SmsgMoveSetCollisionHgt, SmsgMoveUnsetCanTransitionBetweenSwimAndFly,
};
use wrath_protocol::world::movement::info::{
    ExtraMovementFlags, JumpMovement, MovementFlags, MovementInfo, MovementInfoError,
    MovementInfoFields, TransportMovement,
};
use wrath_protocol::world::opcode::{
    ClientOpcode, CodecStatus, EvidenceStatus, OpcodeError, ServerOpcode, opcode_info,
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

#[test]
fn fixture_reader_accepts_compact_movement_records_and_spaced_octets_regression() {
    assert_eq!(hex("8123a1"), [0x81, 0x23, 0xa1]);
    assert_eq!(hex("81 23 a1\n"), [0x81, 0x23, 0xa1]);
}

#[expect(
    clippy::unwrap_used,
    reason = "checked-in fixture columns are trusted test data"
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

fn truncated(error: &MovementControlError) -> bool {
    matches!(
        error,
        MovementControlError::Read(ReadError::Truncated { .. })
            | MovementControlError::Primitive(PrimitiveError::Read(ReadError::Truncated { .. }))
            | MovementControlError::Movement {
                source: MovementInfoError::Read(ReadError::Truncated { .. })
                    | MovementInfoError::Primitive(PrimitiveError::Read(
                        ReadError::Truncated { .. }
                    )),
                ..
            }
    )
}

fn boundaries<T: Debug>(bytes: &[u8], decode: impl Fn(&[u8]) -> Result<T, MovementControlError>) {
    for prefix in (0..bytes.len()).filter_map(|end| bytes.get(..end)) {
        assert!(
            matches!(decode(prefix), Err(error) if truncated(&error)),
            "prefix {}",
            prefix.len()
        );
    }
    let mut tail = bytes.to_vec();
    tail.push(0xEE);
    assert!(matches!(decode(&tail), Err(MovementControlError::Read(
        ReadError::TrailingBytes { offset, remaining: 1 }
    )) if offset == bytes.len()));
    assert!(
        decode(bytes).is_ok(),
        "failure does not corrupt next operation"
    );
}

#[expect(
    clippy::unwrap_used,
    reason = "test frame expectations use small trusted fixtures"
)]
fn server_frame(opcode: u16, body: &[u8]) {
    let mut expected = u16::try_from(body.len().checked_add(2).unwrap())
        .unwrap()
        .to_be_bytes()
        .to_vec();
    expected.extend(opcode.to_le_bytes());
    expected.extend(body);
    let prepared = PreparedServerFrame::new(ServerOpcode::new(opcode), body).unwrap();
    assert_eq!(prepared.as_bytes(), expected);
    let read = decode_server_frame(&expected).unwrap();
    assert_eq!(read.body(), body);
    assert_eq!(read.opcode().value(), opcode);
}

#[expect(
    clippy::unwrap_used,
    reason = "test frame expectations use small trusted fixtures"
)]
fn client_frame(opcode: u32, body: &[u8]) {
    let mut expected = u16::try_from(body.len().checked_add(4).unwrap())
        .unwrap()
        .to_be_bytes()
        .to_vec();
    expected.extend(opcode.to_le_bytes());
    expected.extend(body);
    let prepared = PreparedClientFrame::new(ClientOpcode::new(opcode), body).unwrap();
    assert_eq!(prepared.as_bytes(), expected);
    let read = decode_client_frame(&expected).unwrap();
    assert_eq!(read.body(), body);
    assert_eq!(read.opcode().value(), opcode);
}

// Test-only adapters exercise each distinct public type; no production packet DSL.
macro_rules! transition_case {
    ($test:ident, $ty:ty, $opcode:literal) => {
        #[test]
        fn $test() {
            let bytes = hex(include_str!("fixtures/spec_020/transition-control.hex"));
            let mover = Guid::new(0xa100_0000_0000_0023);
            let built = <$ty>::try_new(mover, 0x8765_4321).unwrap();
            let read = <$ty>::decode_body(&bytes).unwrap();
            assert_eq!(read.guid(), mover);
            assert_eq!(read.counter(), 0x8765_4321);
            assert_eq!(built.encode_body().unwrap(), bytes);
            assert_eq!(built.encoded_body_len().unwrap(), 7);
            assert_eq!(<$ty>::OPCODE, $opcode);
            boundaries(&bytes, <$ty>::decode_body);
            server_frame($opcode, &bytes);
            for (label, guid, counter, expected) in [
                ("zero", 0, 0, vec![0; 5]),
                ("maximum", u64::MAX, u32::MAX, vec![0xff; 13]),
                ("sparse", 0x8000_0000_0000_0000, 1, hex("80 80 01 00 00 00")),
            ] {
                let value = <$ty>::try_new(Guid::new(guid), counter).unwrap();
                let read = <$ty>::decode_body(&expected).unwrap();
                assert_eq!(read.guid().value(), guid, "{label}");
                assert_eq!(read.counter(), counter, "{label}");
                assert_eq!(value.encode_body().unwrap(), expected, "{label}");
                assert_eq!(value.encoded_body_len().unwrap(), expected.len(), "{label}");
                boundaries(&expected, <$ty>::decode_body);
            }
            let noncanonical = hex("81 00 a1 21 43 65 87");
            let read = <$ty>::decode_body(&noncanonical).unwrap();
            assert_eq!(read.guid().value(), 0xa100_0000_0000_0000);
            assert_eq!(read.encode_body().unwrap(), hex("80 a1 21 43 65 87"));
        }
    };
}

transition_case!(
    transition_enable_native_counter_only_no_boolean_tail,
    SmsgMoveSetCanTransitionBetweenSwimAndFly,
    0x033E
);
transition_case!(
    transition_disable_native_distinct_opcode_no_boolean_tail,
    SmsgMoveUnsetCanTransitionBetweenSwimAndFly,
    0x033F
);

#[test]
fn pitch_rate_ack_native_packed_guid_counter_movement_float_regression() {
    let bytes = hex(include_str!("fixtures/spec_020/pitch-rate-ack.hex"));
    let info = MovementInfo::decode(&[0; 30]).unwrap();
    let built = CmsgForcePitchRateChangeAck::try_new(
        Guid::new(0xa100_0000_0000_0023),
        0x8765_4321,
        info,
        F32Bits::from_bits(0x8000_0000),
    )
    .unwrap();
    let read = CmsgForcePitchRateChangeAck::decode_body(&bytes).unwrap();
    assert_eq!(read.guid(), built.guid());
    assert_eq!(read.counter(), 0x8765_4321);
    assert_eq!(*read.info(), info);
    assert_eq!(read.rate().bits(), 0x8000_0000);
    assert_eq!(built.encode_body().unwrap(), bytes);
    assert_eq!(built.encoded_body_len().unwrap(), 41);
    assert_eq!(CmsgForcePitchRateChangeAck::OPCODE, 0x045D);
    boundaries(&bytes, CmsgForcePitchRateChangeAck::decode_body);
    client_frame(0x045D, &bytes);
}

#[test]
fn collision_height_update_native_has_movement_and_float_but_no_counter_regression() {
    let bytes = hex(include_str!(
        "fixtures/spec_020/collision-height-update.hex"
    ));
    let info = MovementInfo::decode(&[0; 30]).unwrap();
    let built = SmsgMoveSetCollisionHgt::try_new(
        Guid::new(0xa100_0000_0000_0023),
        info,
        F32Bits::from_bits(0x7fc1_2345),
    )
    .unwrap();
    let read = SmsgMoveSetCollisionHgt::decode_body(&bytes).unwrap();
    assert_eq!(read.guid(), built.guid());
    assert_eq!(*read.info(), info);
    assert_eq!(read.height().bits(), 0x7fc1_2345);
    assert_eq!(built.encode_body().unwrap(), bytes);
    assert_eq!(built.encoded_body_len().unwrap(), 37);
    assert_eq!(SmsgMoveSetCollisionHgt::OPCODE, 0x0518);
    boundaries(&bytes, SmsgMoveSetCollisionHgt::decode_body);
    server_frame(0x0518, &bytes);
    let mut guessed_counter = bytes[..3].to_vec();
    guessed_counter.extend([0x21, 0x43, 0x65, 0x87]);
    guessed_counter.extend(&bytes[3..]);
    assert!(SmsgMoveSetCollisionHgt::decode_body(&guessed_counter).is_err());
}

#[test]
fn native_nested_controls_all_130_independent_movement_shapes_and_raw_scalars() {
    let mover = Guid::new(0xa100_0000_0000_0023);
    let mut count = 0;
    for row in include_str!("fixtures/spec_018/shapes.tsv")
        .lines()
        .filter(|row| !row.starts_with('#'))
    {
        let columns: Vec<_> = row.split('\t').collect();
        let info = shape(&columns);
        for scalar in [
            0,
            0x8000_0000,
            0x7fc1_2345,
            0x7fa5_4321,
            0xff80_0000,
            u32::MAX,
        ] {
            let scalar_bits = F32Bits::from_bits(scalar);
            let mut ack_bytes = hex("81 23 a1 21 43 65 87");
            ack_bytes.extend(hex(columns[10]));
            ack_bytes.extend(scalar.to_le_bytes());
            let ack = CmsgForcePitchRateChangeAck::try_new(mover, 0x8765_4321, info, scalar_bits)
                .unwrap();
            let read = CmsgForcePitchRateChangeAck::decode_body(&ack_bytes).unwrap();
            assert_eq!(read.guid(), mover, "{}", columns[0]);
            assert_eq!(read.counter(), 0x8765_4321);
            assert_eq!(*read.info(), info, "{}", columns[0]);
            assert_eq!(read.rate(), scalar_bits);
            assert_eq!(ack.encode_body().unwrap(), ack_bytes);
            assert_eq!(ack.encoded_body_len().unwrap(), ack_bytes.len());
            boundaries(&ack_bytes, CmsgForcePitchRateChangeAck::decode_body);
            client_frame(0x045D, &ack_bytes);
            let mut update_bytes = hex("81 23 a1");
            update_bytes.extend(hex(columns[10]));
            update_bytes.extend(scalar.to_le_bytes());
            let update = SmsgMoveSetCollisionHgt::try_new(mover, info, scalar_bits).unwrap();
            let read = SmsgMoveSetCollisionHgt::decode_body(&update_bytes).unwrap();
            assert_eq!(read.guid(), mover);
            assert_eq!(*read.info(), info);
            assert_eq!(read.height(), scalar_bits);
            assert_eq!(update.encode_body().unwrap(), update_bytes);
            assert_eq!(update.encoded_body_len().unwrap(), update_bytes.len());
            boundaries(&update_bytes, SmsgMoveSetCollisionHgt::decode_body);
            server_frame(0x0518, &update_bytes);
        }
        count += 1;
    }
    assert_eq!(count, 130);
}

#[test]
fn nested_controls_guid_and_counter_extremes_maximum_lengths_and_canonicalization() {
    let columns: Vec<_> = include_str!("fixtures/spec_018/shapes.tsv")
        .lines()
        .find(|row| row.starts_with("S018-MI-FULL\t"))
        .unwrap()
        .split('\t')
        .collect();
    let full_info = shape(&columns);
    for (guid, prefix) in [
        (0, hex("00")),
        (u64::MAX, hex("ff ff ff ff ff ff ff ff ff")),
    ] {
        for counter in [0, u32::MAX] {
            let mut expected = prefix.clone();
            expected.extend(counter.to_le_bytes());
            expected.extend(hex(columns[10]));
            expected.extend([0xff; 4]);
            let ack = CmsgForcePitchRateChangeAck::try_new(
                Guid::new(guid),
                counter,
                full_info,
                F32Bits::from_bits(u32::MAX),
            )
            .unwrap();
            assert_eq!(ack.encode_body().unwrap(), expected);
            assert_eq!(ack.encoded_body_len().unwrap(), expected.len());
            assert_eq!(expected.len(), if guid == 0 { 97 } else { 105 });
            assert_eq!(
                CmsgForcePitchRateChangeAck::decode_body(&expected).unwrap(),
                ack
            );
            boundaries(&expected, CmsgForcePitchRateChangeAck::decode_body);
        }
        let mut expected = prefix;
        expected.extend(hex(columns[10]));
        expected.extend([0xff; 4]);
        let update = SmsgMoveSetCollisionHgt::try_new(
            Guid::new(guid),
            full_info,
            F32Bits::from_bits(u32::MAX),
        )
        .unwrap();
        assert_eq!(update.encode_body().unwrap(), expected);
        assert_eq!(update.encoded_body_len().unwrap(), expected.len());
        assert_eq!(expected.len(), if guid == 0 { 93 } else { 101 });
        assert_eq!(
            SmsgMoveSetCollisionHgt::decode_body(&expected).unwrap(),
            update
        );
        boundaries(&expected, SmsgMoveSetCollisionHgt::decode_body);
    }
    let mut noncanonical = hex("ff 00 00 00 00 00 00 00 00");
    noncanonical.extend([0; 38]);
    let ack = CmsgForcePitchRateChangeAck::decode_body(&noncanonical).unwrap();
    assert_eq!(ack.encoded_body_len().unwrap(), 39);
    assert_eq!(ack.encode_body().unwrap(), vec![0; 39]);
    noncanonical.truncate(43);
    let update = SmsgMoveSetCollisionHgt::decode_body(&noncanonical).unwrap();
    assert_eq!(update.encoded_body_len().unwrap(), 35);
    assert_eq!(update.encode_body().unwrap(), vec![0; 35]);
}

#[test]
fn nested_control_errors_preserve_enclosing_opcode_and_sources() {
    for (opcode, error) in [
        (
            0x045D,
            CmsgForcePitchRateChangeAck::decode_body(&[0; 5]).unwrap_err(),
        ),
        (
            0x0518,
            SmsgMoveSetCollisionHgt::decode_body(&[0]).unwrap_err(),
        ),
    ] {
        assert!(matches!(error, MovementControlError::Movement {
            opcode: actual, source: MovementInfoError::Read(ReadError::Truncated { .. })
        } if actual == opcode));
    }
}

#[test]
fn native_admissions_have_reviewed_direction_and_no_guessed_opposite_endpoint() {
    for (opcode, client) in [
        (0x033E_u16, false),
        (0x033F, false),
        (0x045D, true),
        (0x0518, false),
    ] {
        let info = opcode_info(u32::from(opcode)).unwrap();
        assert_eq!(info.codec_status(), CodecStatus::Implemented);
        assert_eq!(info.evidence_status(), EvidenceStatus::CorrectionRequired);
        if client {
            assert!(resolve_client_opcode(ClientOpcode::new(u32::from(opcode))).is_ok());
            assert!(matches!(
                resolve_server_opcode(ServerOpcode::new(opcode)),
                Err(OpcodeError::WrongDirection { .. })
            ));
        } else {
            assert!(resolve_server_opcode(ServerOpcode::new(opcode)).is_ok());
            assert!(matches!(
                resolve_client_opcode(ClientOpcode::new(u32::from(opcode))),
                Err(OpcodeError::WrongDirection { .. })
            ));
        }
    }
}

proptest! {
    #[test]
    fn arbitrary_native_control_inputs_are_bounded(bytes in collection::vec(proptest::num::u8::ANY, 0..140)) {
        if let Ok(value) = SmsgMoveSetCanTransitionBetweenSwimAndFly::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(encoded.len(), value.encoded_body_len().unwrap());
            prop_assert_eq!(SmsgMoveSetCanTransitionBetweenSwimAndFly::decode_body(&encoded).unwrap(), value);
        }
        if let Ok(value) = SmsgMoveUnsetCanTransitionBetweenSwimAndFly::decode_body(&bytes) {
            prop_assert_eq!(value.encode_body().unwrap().len(), value.encoded_body_len().unwrap());
        }
        if let Ok(value) = CmsgForcePitchRateChangeAck::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(encoded.len(), value.encoded_body_len().unwrap());
            prop_assert_eq!(CmsgForcePitchRateChangeAck::decode_body(&encoded).unwrap(), value);
        }
        if let Ok(value) = SmsgMoveSetCollisionHgt::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(encoded.len(), value.encoded_body_len().unwrap());
            prop_assert_eq!(SmsgMoveSetCollisionHgt::decode_body(&encoded).unwrap(), value);
        }
    }

    #[test]
    fn structured_native_controls_keep_guid_counter_float_bits(
        guid in proptest::num::u64::ANY, counter in proptest::num::u32::ANY,
        scalar in proptest::num::u32::ANY, shape_index in 0_usize..130,
    ) {
        let row = include_str!("fixtures/spec_018/shapes.tsv").lines()
            .filter(|row| !row.starts_with('#')).nth(shape_index).unwrap();
        let columns: Vec<_> = row.split('\t').collect();
        let info = shape(&columns);
        let mut prefix = vec![0_u8];
        for (index, byte) in guid.to_le_bytes().into_iter().enumerate() {
            if byte != 0 {
                prefix[0] |= 1 << index;
                prefix.push(byte);
            }
        }
        let mut command_bytes = prefix.clone();
        command_bytes.extend(counter.to_le_bytes());
        let command = SmsgMoveSetCanTransitionBetweenSwimAndFly::try_new(Guid::new(guid), counter).unwrap();
        prop_assert_eq!(&command.encode_body().unwrap(), &command_bytes);
        prop_assert_eq!(SmsgMoveSetCanTransitionBetweenSwimAndFly::decode_body(&command_bytes).unwrap(), command);
        let disable = SmsgMoveUnsetCanTransitionBetweenSwimAndFly::try_new(Guid::new(guid), counter).unwrap();
        prop_assert_eq!(disable.encode_body().unwrap(), command_bytes.clone());
        prop_assert_eq!(SmsgMoveUnsetCanTransitionBetweenSwimAndFly::decode_body(&command_bytes).unwrap(), disable);
        let mut ack_bytes = command_bytes;
        ack_bytes.extend(hex(columns[10]));
        ack_bytes.extend(scalar.to_le_bytes());
        let ack = CmsgForcePitchRateChangeAck::try_new(Guid::new(guid), counter, info, F32Bits::from_bits(scalar)).unwrap();
        prop_assert_eq!(&ack.encode_body().unwrap(), &ack_bytes);
        prop_assert_eq!(CmsgForcePitchRateChangeAck::decode_body(&ack_bytes).unwrap(), ack);
        let mut update_bytes = prefix;
        update_bytes.extend(hex(columns[10]));
        update_bytes.extend(scalar.to_le_bytes());
        let update = SmsgMoveSetCollisionHgt::try_new(Guid::new(guid), info, F32Bits::from_bits(scalar)).unwrap();
        prop_assert_eq!(&update.encode_body().unwrap(), &update_bytes);
        prop_assert_eq!(SmsgMoveSetCollisionHgt::decode_body(&update_bytes).unwrap(), update);
    }
}
