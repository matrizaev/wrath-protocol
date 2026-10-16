//! SPEC-020 complete admitted-kind matrix and independent body fixtures.

use std::collections::BTreeSet;
use std::error::Error;
use std::fmt::Debug;

use proptest::{collection, prop_assert_eq, proptest};
use wrath_protocol::codec::ReadError;
use wrath_protocol::types::{F32Bits, Guid, PrimitiveError, Vector4};
use wrath_protocol::world::framing::{
    PreparedClientFrame, PreparedServerFrame, decode_client_frame, decode_server_frame,
};
use wrath_protocol::world::messages::movement_control::{
    ClientCounterAck, ClientCounterAckKind, ClientMovementEvent, ClientMovementKind,
    ClientScalarAck, ClientScalarAckKind, CmsgMoveCharmPortCheat, CmsgMoveSetRawPosition,
    CmsgMoveTimeSkipped, MovementControlError, MsgMoveKnockBack, MsgMoveTimeSkipped,
    ServerCounterCommand, ServerCounterKind, ServerMovementKind, ServerMovementUpdate,
    ServerRateCommand, ServerRateKind, ServerRateUpdate, ServerRateUpdateKind,
    SmsgClientControlUpdate, SmsgForceRunSpeedChange, SmsgMoveKnockBack,
};
use wrath_protocol::world::movement::info::{
    ExtraMovementFlags, JumpMovement, MovementFlags, MovementInfo, MovementInfoError,
    MovementInfoFields, TransportMovement,
};
use wrath_protocol::world::opcode::{
    ClientOpcode, CodecStatus, EvidenceStatus, OpcodeError, ServerOpcode, opcode_info,
    resolve_client_opcode, resolve_server_opcode,
};

const COUNTERS: [(u16, ServerCounterKind); 12] = [
    (0xDE, ServerCounterKind::WaterWalk),
    (0xDF, ServerCounterKind::LandWalk),
    (0xE8, ServerCounterKind::Root),
    (0xEA, ServerCounterKind::Unroot),
    (0xF2, ServerCounterKind::FeatherFall),
    (0xF3, ServerCounterKind::NormalFall),
    (0xF4, ServerCounterKind::SetHover),
    (0xF5, ServerCounterKind::UnsetHover),
    (0x343, ServerCounterKind::SetCanFly),
    (0x344, ServerCounterKind::UnsetCanFly),
    (0x4CE, ServerCounterKind::DisableGravity),
    (0x4D0, ServerCounterKind::EnableGravity),
];
const RATES: [(u16, ServerRateKind); 9] = [
    (0xE4, ServerRateKind::RunBack),
    (0xE6, ServerRateKind::Swim),
    (0x2DA, ServerRateKind::Walk),
    (0x2DC, ServerRateKind::SwimBack),
    (0x2DE, ServerRateKind::Turn),
    (0x381, ServerRateKind::Flight),
    (0x383, ServerRateKind::FlightBack),
    (0x45C, ServerRateKind::Pitch),
    (0x516, ServerRateKind::CollisionHeight),
];
const UPDATES: [(u16, ServerMovementKind); 11] = [
    (0xB6, ServerMovementKind::StartBackward),
    (0xD9, ServerMovementKind::ToggleCollision),
    (0xEC, ServerMovementKind::Root),
    (0xED, ServerMovementKind::Unroot),
    (0xF7, ServerMovementKind::Hover),
    (0x2B0, ServerMovementKind::FeatherFall),
    (0x2B1, ServerMovementKind::WaterWalk),
    (0x341, ServerMovementKind::StartSwimCheat),
    (0x342, ServerMovementKind::StopSwimCheat),
    (0x3AD, ServerMovementKind::UpdateCanFly),
    (0x4D2, ServerMovementKind::GravityChange),
];
const RATE_UPDATES: [(u16, ServerRateUpdateKind); 9] = [
    (0xCD, ServerRateUpdateKind::Run),
    (0xCF, ServerRateUpdateKind::RunBack),
    (0xD1, ServerRateUpdateKind::Walk),
    (0xD3, ServerRateUpdateKind::Swim),
    (0xD5, ServerRateUpdateKind::SwimBack),
    (0xD8, ServerRateUpdateKind::Turn),
    (0x37E, ServerRateUpdateKind::Flight),
    (0x380, ServerRateUpdateKind::FlightBack),
    (0x45B, ServerRateUpdateKind::Pitch),
];
const EVENTS: [(u16, ClientMovementKind); 5] = [
    (0xB6, ClientMovementKind::StartBackward),
    (0x2CA, ClientMovementKind::FallReset),
    (0x2D1, ClientMovementKind::NotActiveMover),
    (0x346, ClientMovementKind::SetFly),
    (0x38D, ClientMovementKind::ChangeTransport),
];
const COUNTER_ACKS: [(u16, ClientCounterAckKind); 5] = [
    (0xE9, ClientCounterAckKind::Root),
    (0xEB, ClientCounterAckKind::Unroot),
    (0xF0, ClientCounterAckKind::KnockBack),
    (0x4CF, ClientCounterAckKind::DisableGravity),
    (0x4D1, ClientCounterAckKind::EnableGravity),
];
const SCALAR_ACKS: [(u16, ClientScalarAckKind); 14] = [
    (0xE3, ClientScalarAckKind::Run),
    (0xE5, ClientScalarAckKind::RunBack),
    (0xE7, ClientScalarAckKind::Swim),
    (0xF6, ClientScalarAckKind::Hover),
    (0x2CF, ClientScalarAckKind::FeatherFall),
    (0x2D0, ClientScalarAckKind::WaterWalk),
    (0x2DB, ClientScalarAckKind::Walk),
    (0x2DD, ClientScalarAckKind::SwimBack),
    (0x2DF, ClientScalarAckKind::Turn),
    (0x340, ClientScalarAckKind::TransitionSwimFly),
    (0x345, ClientScalarAckKind::CanFly),
    (0x382, ClientScalarAckKind::Flight),
    (0x384, ClientScalarAckKind::FlightBack),
    (0x517, ClientScalarAckKind::CollisionHeight),
];
const EXCLUDED: [u16; 18] = [
    0xD, 0xE, 0xC4, 0xC8, 0xCC, 0xCE, 0xD0, 0xD2, 0xD4, 0xD6, 0xD7, 0x2D8, 0x2D9, 0x37D, 0x37F,
    0x3AB, 0x45A, 0x4C5,
];

#[expect(clippy::unwrap_used, reason = "trusted literal fixture hex")]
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
    reason = "trusted independent SPEC-018 field/byte fixture table"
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
fn trailing(error: &MovementControlError, length: usize) -> bool {
    matches!(error, MovementControlError::Read(ReadError::TrailingBytes { offset, remaining: 1 })
        | MovementControlError::Primitive(PrimitiveError::Read(ReadError::TrailingBytes { offset, remaining: 1 })) if *offset == length)
}
fn check<T: Debug + Eq>(
    value: &T,
    bytes: &[u8],
    encoded: Result<Vec<u8>, MovementControlError>,
    length: Result<usize, MovementControlError>,
    decode: impl Fn(&[u8]) -> Result<T, MovementControlError>,
    endpoint: (u16, bool),
) -> Result<(), Box<dyn Error>> {
    let (op, client) = endpoint;
    assert_eq!(&decode(bytes)?, value, "{op:04X} READ");
    assert_eq!(encoded?, bytes, "{op:04X} WRITE");
    assert_eq!(length?, bytes.len(), "{op:04X} LENGTH");
    for prefix in (0..bytes.len()).filter_map(|n| bytes.get(..n)) {
        assert!(
            matches!(decode(prefix), Err(error) if truncated(&error)),
            "{op:04X} PREFIX {}",
            prefix.len()
        );
    }
    let mut extra = bytes.to_vec();
    extra.push(0xee);
    assert!(
        matches!(decode(&extra),Err(error) if trailing(&error,bytes.len())),
        "{op:04X} TRAIL"
    );
    assert_eq!(&decode(bytes)?, value, "failure then success");
    let mut expected = u16::try_from(
        bytes
            .len()
            .checked_add(if client { 4 } else { 2 })
            .ok_or("test length")?,
    )?
    .to_be_bytes()
    .to_vec();
    if client {
        assert_eq!(
            resolve_client_opcode(ClientOpcode::new(u32::from(op)))?.codec_status(),
            CodecStatus::Implemented
        );
        expected.extend(u32::from(op).to_le_bytes());
        expected.extend(bytes);
        let frame = PreparedClientFrame::new(ClientOpcode::new(u32::from(op)), bytes)?;
        assert_eq!(frame.as_bytes(), expected);
        assert_eq!(decode_client_frame(&expected)?.body(), bytes);
        if op != 0xB6 {
            assert!(matches!(
                resolve_server_opcode(ServerOpcode::new(op)),
                Err(OpcodeError::WrongDirection { .. })
            ));
        }
    } else {
        assert_eq!(
            resolve_server_opcode(ServerOpcode::new(op))?.codec_status(),
            CodecStatus::Implemented
        );
        expected.extend(op.to_le_bytes());
        expected.extend(bytes);
        let frame = PreparedServerFrame::new(ServerOpcode::new(op), bytes)?;
        assert_eq!(frame.as_bytes(), expected);
        assert_eq!(decode_server_frame(&expected)?.body(), bytes);
        if op != 0xB6 {
            assert!(matches!(
                resolve_client_opcode(ClientOpcode::new(u32::from(op))),
                Err(OpcodeError::WrongDirection { .. })
            ));
        }
    }
    Ok(())
}

#[test]
fn every_counter_command_has_literal_bytes_distinct_opcode_and_no_tail() {
    let bytes = hex(include_str!("fixtures/spec_020/transition-control.hex"));
    for (op, kind) in COUNTERS {
        assert_eq!(kind.opcode(), op);
        let value = ServerCounterCommand::new(kind, Guid::new(0xa100_0000_0000_0023), 0x8765_4321);
        assert_eq!(value.kind(), kind);
        assert_eq!(value.guid().value(), 0xa100_0000_0000_0023);
        assert_eq!(value.counter(), 0x8765_4321);
        check(
            &value,
            &bytes,
            value.encode_body(),
            value.encoded_body_len(),
            |b| ServerCounterCommand::decode_body(kind, b),
            (op, false),
        )
        .unwrap();
        for (guid, prefix, counter) in [(0, hex("00"), 0), (u64::MAX, vec![0xff; 9], u32::MAX)] {
            let mut expected = prefix;
            expected.extend(counter.to_le_bytes());
            let value = ServerCounterCommand::new(kind, Guid::new(guid), counter);
            check(
                &value,
                &expected,
                value.encode_body(),
                value.encoded_body_len(),
                |b| ServerCounterCommand::decode_body(kind, b),
                (op, false),
            )
            .unwrap();
        }
        let noncanonical = hex("81 00 a1 21 43 65 87");
        assert_eq!(
            ServerCounterCommand::decode_body(kind, &noncanonical)
                .unwrap()
                .encode_body()
                .unwrap(),
            hex("80 a1 21 43 65 87")
        );
    }
}

#[test]
fn every_rate_command_and_run_metadata_have_independent_literals_and_float_bits() {
    let bytes = hex(include_str!("fixtures/spec_020/rate-command.hex"));
    for (op, kind) in RATES {
        assert_eq!(kind.opcode(), op);
        let value = ServerRateCommand::new(
            kind,
            Guid::new(0xa100_0000_0000_0023),
            0x8765_4321,
            F32Bits::from_bits(0x8000_0000),
        );
        assert_eq!(value.kind(), kind);
        assert_eq!(value.counter(), 0x8765_4321);
        assert_eq!(value.parameter().bits(), 0x8000_0000);
        check(
            &value,
            &bytes,
            value.encode_body(),
            value.encoded_body_len(),
            |b| ServerRateCommand::decode_body(kind, b),
            (op, false),
        )
        .unwrap();
        for scalar in [
            0,
            0x8000_0000,
            0x3f80_0000,
            0x7fc1_2345,
            0x7fa5_4321,
            0xff80_0000,
            u32::MAX,
        ] {
            let mut expected = vec![0xff; 13];
            expected.extend(scalar.to_le_bytes());
            let value = ServerRateCommand::new(
                kind,
                Guid::new(u64::MAX),
                u32::MAX,
                F32Bits::from_bits(scalar),
            );
            check(
                &value,
                &expected,
                value.encode_body(),
                value.encoded_body_len(),
                |b| ServerRateCommand::decode_body(kind, b),
                (op, false),
            )
            .unwrap();
        }
    }
    let bytes = hex(include_str!("fixtures/spec_020/run-command.hex"));
    let value = SmsgForceRunSpeedChange::new(
        Guid::new(0xa100_0000_0000_0023),
        0x8765_4321,
        0xfe,
        F32Bits::from_bits(0x8000_0000),
    );
    assert_eq!(value.metadata(), 0xfe);
    assert_eq!(value.speed().bits(), 0x8000_0000);
    check(
        &value,
        &bytes,
        value.encode_body(),
        value.encoded_body_len(),
        SmsgForceRunSpeedChange::decode_body,
        (SmsgForceRunSpeedChange::OPCODE, false),
    )
    .unwrap();
}

#[test]
fn every_nested_group_has_independent_zero_record_body_fixture() {
    let guid = Guid::new(0xa100_0000_0000_0023);
    let info = MovementInfo::decode(&[0; 30]).unwrap();
    let movement = hex(include_str!("fixtures/spec_020/movement.hex"));
    for (op, kind) in UPDATES {
        assert_eq!(kind.opcode(), op);
        let v = ServerMovementUpdate::new(kind, guid, info);
        check(
            &v,
            &movement,
            v.encode_body(),
            v.encoded_body_len(),
            |b| ServerMovementUpdate::decode_body(kind, b),
            (op, false),
        )
        .unwrap();
    }
    for (op, kind) in EVENTS {
        assert_eq!(kind.opcode(), u32::from(op));
        let v = ClientMovementEvent::new(kind, guid, info);
        check(
            &v,
            &movement,
            v.encode_body(),
            v.encoded_body_len(),
            |b| ClientMovementEvent::decode_body(kind, b),
            (op, true),
        )
        .unwrap();
    }
    let counter = hex(include_str!("fixtures/spec_020/counter-ack.hex"));
    for (op, kind) in COUNTER_ACKS {
        assert_eq!(kind.opcode(), u32::from(op));
        let v = ClientCounterAck::new(kind, guid, 0x8765_4321, info);
        check(
            &v,
            &counter,
            v.encode_body(),
            v.encoded_body_len(),
            |b| ClientCounterAck::decode_body(kind, b),
            (op, true),
        )
        .unwrap();
    }
    let scalar = hex(include_str!("fixtures/spec_020/pitch-rate-ack.hex"));
    for (op, kind) in SCALAR_ACKS {
        assert_eq!(kind.opcode(), u32::from(op));
        let v = ClientScalarAck::new(
            kind,
            guid,
            0x8765_4321,
            info,
            F32Bits::from_bits(0x8000_0000),
        );
        check(
            &v,
            &scalar,
            v.encode_body(),
            v.encoded_body_len(),
            |b| ClientScalarAck::decode_body(kind, b),
            (op, true),
        )
        .unwrap();
    }
    let rate = hex(include_str!(
        "fixtures/spec_020/collision-height-update.hex"
    ));
    for (op, kind) in RATE_UPDATES {
        assert_eq!(kind.opcode(), op);
        let v = ServerRateUpdate::new(kind, guid, info, F32Bits::from_bits(0x7fc1_2345));
        check(
            &v,
            &rate,
            v.encode_body(),
            v.encoded_body_len(),
            |b| ServerRateUpdate::decode_body(kind, b),
            (op, false),
        )
        .unwrap();
    }
}

fn check_plain_events(
    guid: Guid,
    info: MovementInfo,
    movement: &[u8],
) -> Result<(), Box<dyn Error>> {
    for (op, kind) in UPDATES {
        let value = ServerMovementUpdate::new(kind, guid, info);
        assert_eq!(value.guid(), guid);
        assert_eq!(*value.info(), info);
        assert_eq!(value.kind(), kind);
        check(
            &value,
            movement,
            value.encode_body(),
            value.encoded_body_len(),
            |bytes| ServerMovementUpdate::decode_body(kind, bytes),
            (op, false),
        )?;
    }
    for (op, kind) in EVENTS {
        let value = ClientMovementEvent::new(kind, guid, info);
        assert_eq!(value.guid(), guid);
        assert_eq!(*value.info(), info);
        assert_eq!(value.kind(), kind);
        check(
            &value,
            movement,
            value.encode_body(),
            value.encoded_body_len(),
            |bytes| ClientMovementEvent::decode_body(kind, bytes),
            (op, true),
        )?;
    }
    Ok(())
}

fn check_counter_acks(guid: Guid, info: MovementInfo, bytes: &[u8]) -> Result<(), Box<dyn Error>> {
    for (op, kind) in COUNTER_ACKS {
        let value = ClientCounterAck::new(kind, guid, 0x8765_4321, info);
        assert_eq!(value.guid(), guid);
        assert_eq!(*value.info(), info);
        assert_eq!(value.counter(), 0x8765_4321);
        assert_eq!(value.kind(), kind);
        check(
            &value,
            bytes,
            value.encode_body(),
            value.encoded_body_len(),
            |body| ClientCounterAck::decode_body(kind, body),
            (op, true),
        )?;
    }
    Ok(())
}

#[test]
fn all_nested_kinds_cover_130_independent_conditional_shapes_and_full_guid_maxima() {
    let mut count = 0;
    for row in include_str!("fixtures/spec_018/shapes.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
    {
        let cols: Vec<_> = row.split('\t').collect();
        let info = shape(&cols);
        for (raw, prefix) in [
            (0, hex("00")),
            (0xa100_0000_0000_0023, hex("81 23 a1")),
            (u64::MAX, vec![0xff; 9]),
        ] {
            let guid = Guid::new(raw);
            let mut movement = prefix.clone();
            movement.extend(hex(cols[10]));
            check_plain_events(guid, info, &movement).unwrap();
            let mut counter = prefix;
            counter.extend([0x21, 0x43, 0x65, 0x87]);
            counter.extend(hex(cols[10]));
            check_counter_acks(guid, info, &counter).unwrap();
            let mut scalar = counter;
            scalar.extend([0x45, 0x23, 0xc1, 0x7f]);
            for (op, kind) in SCALAR_ACKS {
                let v = ClientScalarAck::new(
                    kind,
                    guid,
                    0x8765_4321,
                    info,
                    F32Bits::from_bits(0x7fc1_2345),
                );
                assert_eq!(v.guid(), guid);
                assert_eq!(*v.info(), info);
                assert_eq!(v.counter(), 0x8765_4321);
                assert_eq!(v.kind(), kind);
                assert_eq!(v.parameter().bits(), 0x7fc1_2345);
                check(
                    &v,
                    &scalar,
                    v.encode_body(),
                    v.encoded_body_len(),
                    |b| ClientScalarAck::decode_body(kind, b),
                    (op, true),
                )
                .unwrap();
            }
            let mut rate = movement.clone();
            rate.extend([0x45, 0x23, 0xc1, 0x7f]);
            for (op, kind) in RATE_UPDATES {
                let v = ServerRateUpdate::new(kind, guid, info, F32Bits::from_bits(0x7fc1_2345));
                assert_eq!(v.guid(), guid);
                assert_eq!(*v.info(), info);
                assert_eq!(v.kind(), kind);
                assert_eq!(v.parameter().bits(), 0x7fc1_2345);
                check(
                    &v,
                    &rate,
                    v.encode_body(),
                    v.encoded_body_len(),
                    |b| ServerRateUpdate::decode_body(kind, b),
                    (op, false),
                )
                .unwrap();
            }
            let slots =
                [0x8000_0000, 0x7fc1_2345, 0x3f80_0000, 0xc000_0000].map(F32Bits::from_bits);
            let mut knockback = movement;
            knockback.extend(hex("00 00 00 80 45 23 c1 7f 00 00 80 3f 00 00 00 c0"));
            let v = MsgMoveKnockBack::new(guid, info, slots);
            assert_eq!(v.guid(), guid);
            assert_eq!(*v.info(), info);
            assert_eq!(v.parameters(), &slots);
            check(
                &v,
                &knockback,
                v.encode_body(),
                v.encoded_body_len(),
                MsgMoveKnockBack::decode_body,
                (0xF1, false),
            )
            .unwrap();
            if cols[0] == "S018-MI-FULL" && raw == u64::MAX {
                assert_eq!(knockback.len(), 113);
                assert_eq!(scalar.len(), 105);
                assert_eq!(rate.len(), 101);
            }
        }
        count += 1;
    }
    assert_eq!(count, 130);
}

#[test]
fn knockback_command_and_unconditional_update_suffix_have_distinct_literal_order() {
    let guid = Guid::new(0xa100_0000_0000_0023);
    let info = MovementInfo::decode(&[0; 30]).unwrap();
    let slots = [0x8000_0000, 0x7fc1_2345, 0x3f80_0000, 0xc000_0000].map(F32Bits::from_bits);
    let command = SmsgMoveKnockBack::new(guid, 0x8765_4321, slots);
    let bytes = hex(include_str!("fixtures/spec_020/knockback-command.hex"));
    assert_eq!(command.guid(), guid);
    assert_eq!(command.counter(), 0x8765_4321);
    assert_eq!(command.parameters(), &slots);
    check(
        &command,
        &bytes,
        command.encode_body(),
        command.encoded_body_len(),
        SmsgMoveKnockBack::decode_body,
        (SmsgMoveKnockBack::OPCODE, false),
    )
    .unwrap();
    let update = MsgMoveKnockBack::new(guid, info, slots);
    let bytes = hex(include_str!("fixtures/spec_020/knockback-update.hex"));
    check(
        &update,
        &bytes,
        update.encode_body(),
        update.encoded_body_len(),
        MsgMoveKnockBack::decode_body,
        (MsgMoveKnockBack::OPCODE, false),
    )
    .unwrap();
    assert!(
        MsgMoveKnockBack::decode_body(&bytes[..33]).is_err(),
        "no FALLING still requires suffix"
    );
}

#[test]
fn metadata_bodies_have_raw_noncanonical_control_byte_and_independent_widths() {
    let guid = Guid::new(0xa100_0000_0000_0023);
    let v = SmsgClientControlUpdate::new(guid, 0xfe);
    let bytes = hex(include_str!("fixtures/spec_020/client-control.hex"));
    assert_eq!(v.guid(), guid);
    assert_eq!(v.allow_control(), 0xfe);
    check(
        &v,
        &bytes,
        v.encode_body(),
        v.encoded_body_len(),
        SmsgClientControlUpdate::decode_body,
        (SmsgClientControlUpdate::OPCODE, false),
    )
    .unwrap();
    for raw in u8::MIN..=u8::MAX {
        let v = SmsgClientControlUpdate::new(guid, raw);
        let expected = [0x81, 0x23, 0xa1, raw];
        assert_eq!(v.encode_body().unwrap(), expected);
        assert_eq!(
            SmsgClientControlUpdate::decode_body(&expected)
                .unwrap()
                .allow_control(),
            raw
        );
    }
    let bytes = hex(include_str!("fixtures/spec_020/transition-control.hex"));
    let v = CmsgMoveTimeSkipped::new(guid, 0x8765_4321);
    assert_eq!(v.guid(), guid);
    assert_eq!(v.duration(), 0x8765_4321);
    check(
        &v,
        &bytes,
        v.encode_body(),
        v.encoded_body_len(),
        CmsgMoveTimeSkipped::decode_body,
        (0x2CE, true),
    )
    .unwrap();
    let v = MsgMoveTimeSkipped::new(guid, 0x8765_4321);
    assert_eq!(v.guid(), guid);
    assert_eq!(v.duration(), 0x8765_4321);
    check(
        &v,
        &bytes,
        v.encode_body(),
        v.encoded_body_len(),
        MsgMoveTimeSkipped::decode_body,
        (0x319, false),
    )
    .unwrap();
    assert_eq!(CmsgMoveTimeSkipped::OPCODE, 0x2CE);
    assert_eq!(MsgMoveTimeSkipped::OPCODE, 0x319);
    let position =
        Vector4::new([0x8000_0000, 0x7fc1_2345, 0x7fa5_4321, 0xff80_0000].map(F32Bits::from_bits));
    let v = CmsgMoveSetRawPosition::new(position);
    let bytes = hex(include_str!("fixtures/spec_020/raw-position.hex"));
    assert_eq!(v.position(), position);
    check(
        &v,
        &bytes,
        v.encode_body(),
        v.encoded_body_len(),
        CmsgMoveSetRawPosition::decode_body,
        (0xE1, true),
    )
    .unwrap();
    assert_eq!(CmsgMoveSetRawPosition::OPCODE, 0xE1);
}

#[test]
fn computed_native_charmport_opcode_has_typed_four_float_body_regression() {
    let bytes = hex(include_str!("fixtures/spec_020/charm-port.hex"));
    let position =
        Vector4::new([0x3fa0_0000, 0xc020_0000, 0x4070_0000, 0x8000_0000].map(F32Bits::from_bits));
    let value = CmsgMoveCharmPortCheat::new(position);
    assert_eq!(value.position(), position);
    assert_eq!(CmsgMoveCharmPortCheat::OPCODE, 0xE0);
    assert_eq!(
        opcode_info(0xE0).unwrap().evidence_status(),
        EvidenceStatus::CorrectionRequired
    );
    check(
        &value,
        &bytes,
        value.encode_body(),
        value.encoded_body_len(),
        CmsgMoveCharmPortCheat::decode_body,
        (0xE0, true),
    )
    .unwrap();
    // This console request is not an ordinary packed-GUID + MovementInfo event.
    assert!(CmsgMoveCharmPortCheat::decode_body(&[0; 31]).is_err());
    for bits in [
        0,
        0x8000_0000,
        0x7fc1_2345,
        0x7fa5_4321,
        0xff80_0000,
        u32::MAX,
    ] {
        let position = Vector4::new([F32Bits::from_bits(bits); 4]);
        let value = CmsgMoveCharmPortCheat::new(position);
        check(
            &value,
            &bits.to_le_bytes().repeat(4),
            value.encode_body(),
            value.encoded_body_len(),
            CmsgMoveCharmPortCheat::decode_body,
            (0xE0, true),
        )
        .unwrap();
    }
}

#[test]
fn vector_primitive_errors_do_not_claim_a_guid_failed_regression() {
    let empty: &[u8] = &[];
    let overlong: &[u8] = &[0; 17];
    for bytes in [empty, overlong] {
        let errors = [
            CmsgMoveCharmPortCheat::decode_body(bytes).unwrap_err(),
            CmsgMoveSetRawPosition::decode_body(bytes).unwrap_err(),
        ];
        for error in errors {
            assert!(matches!(
                error,
                MovementControlError::Primitive(PrimitiveError::Read(_))
            ));
            assert!(error.source().is_some());
            assert!(
                error
                    .to_string()
                    .starts_with("movement-control primitive failed: ")
            );
            assert!(!error.to_string().contains("GUID"));
        }
    }
    let error = CmsgMoveSetRawPosition::decode_body(empty).unwrap_err();
    assert_eq!(
        error.to_string(),
        "movement-control primitive failed: wire primitive read failed: truncated input at byte 0: needed 4 bytes, 0 remain"
    );
    assert!(CmsgMoveSetRawPosition::decode_body(&[0; 16]).is_ok());
    assert!(CmsgMoveCharmPortCheat::decode_body(&[0; 16]).is_ok());
}

#[test]
fn flag_ack_float_one_is_not_integer_bool32_and_guid_prefix_regressions() {
    let guid = Guid::new(0xa100_0000_0000_0023);
    let info = MovementInfo::decode(&[0; 30]).unwrap();
    for kind in [
        ClientScalarAckKind::Hover,
        ClientScalarAckKind::FeatherFall,
        ClientScalarAckKind::WaterWalk,
        ClientScalarAckKind::CanFly,
        ClientScalarAckKind::TransitionSwimFly,
    ] {
        let mut bytes = hex(include_str!("fixtures/spec_020/counter-ack.hex"));
        bytes.extend([0, 0, 0x80, 0x3f]);
        let v = ClientScalarAck::new(
            kind,
            guid,
            0x8765_4321,
            info,
            F32Bits::from_bits(0x3f80_0000),
        );
        check(
            &v,
            &bytes,
            v.encode_body(),
            v.encoded_body_len(),
            |b| ClientScalarAck::decode_body(kind, b),
            (u16::try_from(kind.opcode()).unwrap(), true),
        )
        .unwrap();
        assert_eq!(
            ClientScalarAck::decode_body(kind, &bytes)
                .unwrap()
                .parameter()
                .bits(),
            0x3f80_0000
        );
    }
    for kind in [
        ClientMovementKind::NotActiveMover,
        ClientMovementKind::FallReset,
        ClientMovementKind::SetFly,
        ClientMovementKind::ChangeTransport,
    ] {
        assert_eq!(
            ClientMovementEvent::new(kind, Guid::new(0), info)
                .encode_body()
                .unwrap(),
            [0; 31]
        );
    }
    for kind in [ServerMovementKind::Root, ServerMovementKind::Unroot] {
        assert_eq!(
            ServerMovementUpdate::new(kind, Guid::new(0), info)
                .encode_body()
                .unwrap(),
            [0; 31]
        );
    }
}

#[test]
fn all_98_dispositions_include_computed_charmport_and_eighteen_catalog_only_rows() {
    let mut directions = BTreeSet::new();
    for op in COUNTERS
        .iter()
        .map(|&(op, _)| op)
        .chain(RATES.iter().map(|&(op, _)| op))
        .chain(UPDATES.iter().map(|&(op, _)| op))
        .chain(RATE_UPDATES.iter().map(|&(op, _)| op))
    {
        assert!(directions.insert((op, false)), "duplicate SC {op:04X}");
    }
    for op in EVENTS
        .iter()
        .map(|&(op, _)| op)
        .chain(COUNTER_ACKS.iter().map(|&(op, _)| op))
        .chain(SCALAR_ACKS.iter().map(|&(op, _)| op))
    {
        assert!(directions.insert((op, true)), "duplicate CS {op:04X}");
    }
    for endpoint in [
        (0x033E, false),
        (0x033F, false),
        (0x045D, true),
        (0x0518, false),
        (0x00E2, false),
        (0x00EF, false),
        (0x00F1, false),
        (0x0159, false),
        (0x02CE, true),
        (0x0319, false),
        (0x00E0, true),
        (0x00E1, true),
        (0x0194, true),
        (0x0257, true),
        (0x026A, true),
        (0x048A, true),
    ] {
        assert!(directions.insert(endpoint), "duplicate {endpoint:?}");
    }
    assert_eq!(directions.len(), 81);
    let admitted: BTreeSet<_> = directions.iter().map(|&(op, _)| op).collect();
    assert_eq!(admitted.len(), 80);
    let excluded: BTreeSet<_> = EXCLUDED.into_iter().collect();
    assert_eq!(excluded.len(), 18);
    assert!(admitted.is_disjoint(&excluded));
    assert_eq!(admitted.union(&excluded).count(), 98);
    assert!(admitted.contains(&0xE0));
    for op in admitted {
        assert_eq!(
            opcode_info(u32::from(op)).unwrap().codec_status(),
            CodecStatus::Implemented
        );
    }
    for op in EXCLUDED {
        let info = opcode_info(u32::from(op)).unwrap();
        assert_eq!(
            info.evidence_status(),
            EvidenceStatus::ReviewedCatalogOnly,
            "{op:04X}"
        );
        assert_eq!(info.codec_status(), CodecStatus::Unimplemented, "{op:04X}");
        assert!(resolve_client_opcode(ClientOpcode::new(u32::from(op))).is_err());
        assert!(resolve_server_opcode(ServerOpcode::new(op)).is_err());
    }
    for op in [0xF7, 0x2B1, 0x380] {
        assert!(resolve_server_opcode(ServerOpcode::new(op)).is_ok());
        assert!(matches!(
            resolve_client_opcode(ClientOpcode::new(u32::from(op))),
            Err(OpcodeError::WrongDirection { .. })
        ));
    }
}

#[test]
fn zero_maximum_scalar_counter_guid_and_noncanonical_nested_prefix_boundaries() {
    let info = MovementInfo::decode(&[0; 30]).unwrap();
    for (guid, prefix, counter) in [(0, vec![0], 0), (u64::MAX, vec![0xff; 9], u32::MAX)] {
        let mut plain = prefix.clone();
        plain.extend([0; 30]);
        let mut ack = prefix.clone();
        ack.extend(counter.to_le_bytes());
        ack.extend([0; 30]);
        for (op, kind) in COUNTER_ACKS {
            let value = ClientCounterAck::new(kind, Guid::new(guid), counter, info);
            check(
                &value,
                &ack,
                value.encode_body(),
                value.encoded_body_len(),
                |body| ClientCounterAck::decode_body(kind, body),
                (op, true),
            )
            .unwrap();
        }
        for bits in [
            0,
            0x8000_0000,
            0x3f80_0000,
            0x7fa5_4321,
            0xff80_0000,
            u32::MAX,
        ] {
            let scalar = F32Bits::from_bits(bits);
            let mut scalar_ack = ack.clone();
            scalar_ack.extend(bits.to_le_bytes());
            for (op, kind) in SCALAR_ACKS {
                let value = ClientScalarAck::new(kind, Guid::new(guid), counter, info, scalar);
                check(
                    &value,
                    &scalar_ack,
                    value.encode_body(),
                    value.encoded_body_len(),
                    |body| ClientScalarAck::decode_body(kind, body),
                    (op, true),
                )
                .unwrap();
            }
            let mut rate = plain.clone();
            rate.extend(bits.to_le_bytes());
            for (op, kind) in RATE_UPDATES {
                let value = ServerRateUpdate::new(kind, Guid::new(guid), info, scalar);
                check(
                    &value,
                    &rate,
                    value.encode_body(),
                    value.encoded_body_len(),
                    |body| ServerRateUpdate::decode_body(kind, body),
                    (op, false),
                )
                .unwrap();
            }
            let mut command = prefix.clone();
            command.extend(counter.to_le_bytes());
            command.push(0xff);
            command.extend(bits.to_le_bytes());
            let value = SmsgForceRunSpeedChange::new(Guid::new(guid), counter, 0xff, scalar);
            check(
                &value,
                &command,
                value.encode_body(),
                value.encoded_body_len(),
                SmsgForceRunSpeedChange::decode_body,
                (0xE2, false),
            )
            .unwrap();
        }
    }
    let mut noncanonical = vec![0xff];
    noncanonical.extend([0; 46]);
    for (_, kind) in EVENTS {
        let value = ClientMovementEvent::decode_body(kind, &noncanonical[..39]).unwrap();
        assert_eq!(value.encode_body().unwrap(), vec![0; 31]);
    }
    for (_, kind) in UPDATES {
        let value = ServerMovementUpdate::decode_body(kind, &noncanonical[..39]).unwrap();
        assert_eq!(value.encode_body().unwrap(), vec![0; 31]);
    }
    for (_, kind) in COUNTER_ACKS {
        let value = ClientCounterAck::decode_body(kind, &noncanonical[..43]).unwrap();
        assert_eq!(value.encode_body().unwrap(), vec![0; 35]);
    }
    for (_, kind) in SCALAR_ACKS {
        let value = ClientScalarAck::decode_body(kind, &noncanonical).unwrap();
        assert_eq!(value.encode_body().unwrap(), vec![0; 39]);
    }
    for (_, kind) in RATE_UPDATES {
        let value = ServerRateUpdate::decode_body(kind, &noncanonical[..43]).unwrap();
        assert_eq!(value.encode_body().unwrap(), vec![0; 35]);
    }
}

fn check_metadata_bounds(
    guid: Guid,
    prefix: &[u8],
    duration: u32,
    allow: u8,
) -> Result<(), Box<dyn Error>> {
    let mut counter = prefix.to_vec();
    counter.extend(duration.to_le_bytes());
    let client = CmsgMoveTimeSkipped::new(guid, duration);
    check(
        &client,
        &counter,
        client.encode_body(),
        client.encoded_body_len(),
        CmsgMoveTimeSkipped::decode_body,
        (0x2CE, true),
    )?;
    let server = MsgMoveTimeSkipped::new(guid, duration);
    check(
        &server,
        &counter,
        server.encode_body(),
        server.encoded_body_len(),
        MsgMoveTimeSkipped::decode_body,
        (0x319, false),
    )?;
    let mut control = prefix.to_vec();
    control.push(allow);
    let value = SmsgClientControlUpdate::new(guid, allow);
    check(
        &value,
        &control,
        value.encode_body(),
        value.encoded_body_len(),
        SmsgClientControlUpdate::decode_body,
        (0x159, false),
    )?;
    Ok(())
}

#[test]
fn special_bodies_zero_and_maximum_packed_guid_boundaries() {
    let info = MovementInfo::decode(&[0; 30]).unwrap();
    for (guid, prefix, word, byte) in [
        (0, vec![0], 0, 0),
        (u64::MAX, vec![0xff; 9], u32::MAX, 0xff),
    ] {
        let mut counter = prefix.clone();
        counter.extend(word.to_le_bytes());
        check_metadata_bounds(Guid::new(guid), &prefix, word, byte).unwrap();
        let slots = [F32Bits::from_bits(word); 4];
        let mut command = counter;
        command.extend(word.to_le_bytes().repeat(4));
        let value = SmsgMoveKnockBack::new(Guid::new(guid), word, slots);
        check(
            &value,
            &command,
            value.encode_body(),
            value.encoded_body_len(),
            SmsgMoveKnockBack::decode_body,
            (0xEF, false),
        )
        .unwrap();
        let mut update = prefix;
        update.extend([0; 30]);
        update.extend(word.to_le_bytes().repeat(4));
        let value = MsgMoveKnockBack::new(Guid::new(guid), info, slots);
        check(
            &value,
            &update,
            value.encode_body(),
            value.encoded_body_len(),
            MsgMoveKnockBack::decode_body,
            (0xF1, false),
        )
        .unwrap();
        let value = CmsgMoveSetRawPosition::new(Vector4::new(slots));
        check(
            &value,
            &word.to_le_bytes().repeat(4),
            value.encode_body(),
            value.encoded_body_len(),
            CmsgMoveSetRawPosition::decode_body,
            (0xE1, true),
        )
        .unwrap();
    }
    for (op, kind) in RATES {
        let value = ServerRateCommand::new(kind, Guid::new(0), 0, F32Bits::from_bits(0));
        check(
            &value,
            &[0; 9],
            value.encode_body(),
            value.encoded_body_len(),
            |body| ServerRateCommand::decode_body(kind, body),
            (op, false),
        )
        .unwrap();
    }
}

#[test]
fn special_body_noncanonical_guid_masks_encode_canonically_regression() {
    let mut zero = vec![0xff];
    zero.extend([0; 54]);
    for (_, kind) in RATES {
        assert_eq!(
            ServerRateCommand::decode_body(kind, &zero[..17])
                .unwrap()
                .encode_body()
                .unwrap(),
            vec![0; 9]
        );
    }
    assert_eq!(
        SmsgForceRunSpeedChange::decode_body(&zero[..18])
            .unwrap()
            .encode_body()
            .unwrap(),
        vec![0; 10]
    );
    assert_eq!(
        SmsgMoveKnockBack::decode_body(&zero[..29])
            .unwrap()
            .encode_body()
            .unwrap(),
        vec![0; 21]
    );
    assert_eq!(
        MsgMoveKnockBack::decode_body(&zero)
            .unwrap()
            .encode_body()
            .unwrap(),
        vec![0; 47]
    );
    assert_eq!(
        SmsgClientControlUpdate::decode_body(&zero[..10])
            .unwrap()
            .encode_body()
            .unwrap(),
        vec![0; 2]
    );
    assert_eq!(
        CmsgMoveTimeSkipped::decode_body(&zero[..13])
            .unwrap()
            .encode_body()
            .unwrap(),
        vec![0; 5]
    );
    assert_eq!(
        MsgMoveTimeSkipped::decode_body(&zero[..13])
            .unwrap()
            .encode_body()
            .unwrap(),
        vec![0; 5]
    );
}

// Test adapters verify normal-return invariants on every successful arbitrary parse.
macro_rules! arbitrary_decode {
    ($ty:ty, $decode:expr, $bytes:expr) => {
        if let Ok(value) = ($decode)($bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(encoded.len(), value.encoded_body_len().unwrap());
            prop_assert_eq!(($decode)(&encoded).unwrap(), value);
        }
    };
}

proptest! {
    #[test]
    fn arbitrary_complete_decoder_surfaces_are_checked(bytes in collection::vec(proptest::num::u8::ANY,0..150)) {
        for (_,kind) in COUNTERS { arbitrary_decode!(ServerCounterCommand, |b: &[u8]| ServerCounterCommand::decode_body(kind,b), &bytes); }
        for (_,kind) in RATES { arbitrary_decode!(ServerRateCommand, |b: &[u8]| ServerRateCommand::decode_body(kind,b), &bytes); }
        for (_,kind) in EVENTS { arbitrary_decode!(ClientMovementEvent, |b: &[u8]| ClientMovementEvent::decode_body(kind,b), &bytes); }
        for (_,kind) in UPDATES { arbitrary_decode!(ServerMovementUpdate, |b: &[u8]| ServerMovementUpdate::decode_body(kind,b), &bytes); }
        for (_,kind) in RATE_UPDATES { arbitrary_decode!(ServerRateUpdate, |b: &[u8]| ServerRateUpdate::decode_body(kind,b), &bytes); }
        for (_,kind) in COUNTER_ACKS { arbitrary_decode!(ClientCounterAck, |b: &[u8]| ClientCounterAck::decode_body(kind,b), &bytes); }
        for (_,kind) in SCALAR_ACKS { arbitrary_decode!(ClientScalarAck, |b: &[u8]| ClientScalarAck::decode_body(kind,b), &bytes); }
        arbitrary_decode!(SmsgForceRunSpeedChange, SmsgForceRunSpeedChange::decode_body, &bytes);
        arbitrary_decode!(SmsgMoveKnockBack, SmsgMoveKnockBack::decode_body, &bytes);
        arbitrary_decode!(MsgMoveKnockBack, MsgMoveKnockBack::decode_body, &bytes);
        arbitrary_decode!(SmsgClientControlUpdate, SmsgClientControlUpdate::decode_body, &bytes);
        arbitrary_decode!(CmsgMoveTimeSkipped, CmsgMoveTimeSkipped::decode_body, &bytes);
        arbitrary_decode!(MsgMoveTimeSkipped, MsgMoveTimeSkipped::decode_body, &bytes);
        arbitrary_decode!(CmsgMoveSetRawPosition, CmsgMoveSetRawPosition::decode_body, &bytes);
        prop_assert_eq!(CmsgMoveCharmPortCheat::decode_body(&bytes).is_ok(), bytes.len() == 16);
        arbitrary_decode!(CmsgMoveCharmPortCheat, CmsgMoveCharmPortCheat::decode_body, &bytes);
    }
    #[test]
    fn structured_raw_values_have_independent_expected_bytes(guid in proptest::num::u64::ANY,counter in proptest::num::u32::ANY,scalar in proptest::num::u32::ANY,metadata in proptest::num::u8::ANY,shape_index in 0_usize..130) {
        let row=include_str!("fixtures/spec_018/shapes.tsv").lines().filter(|l|!l.starts_with('#')).nth(shape_index).unwrap();
        let cols:Vec<_>=row.split('\t').collect();let info=shape(&cols);
        let mut p=vec![0_u8];for (index,b) in guid.to_le_bytes().into_iter().enumerate() {if b!=0 {p[0]|=1<<index;p.push(b);}}
        let mut c=p.clone();c.extend(counter.to_le_bytes());let mut m=p.clone();m.extend(hex(cols[10]));
        let mut a=c.clone();a.extend(hex(cols[10]));let mut s=a.clone();s.extend(scalar.to_le_bytes());let mut r=m.clone();r.extend(scalar.to_le_bytes());
        for (_,kind) in COUNTERS {let v=ServerCounterCommand::new(kind,Guid::new(guid),counter);prop_assert_eq!(v.encode_body().unwrap(),c.clone());prop_assert_eq!(ServerCounterCommand::decode_body(kind,&c).unwrap(),v);}
        for (_,kind) in RATES {let v=ServerRateCommand::new(kind,Guid::new(guid),counter,F32Bits::from_bits(scalar));let mut expected=c.clone();expected.extend(scalar.to_le_bytes());prop_assert_eq!(v.encode_body().unwrap(),expected.clone());prop_assert_eq!(ServerRateCommand::decode_body(kind,&expected).unwrap(),v);}
        for (_,kind) in EVENTS {let v=ClientMovementEvent::new(kind,Guid::new(guid),info);prop_assert_eq!(v.encode_body().unwrap(),m.clone());prop_assert_eq!(ClientMovementEvent::decode_body(kind,&m).unwrap(),v);}
        for (_,kind) in UPDATES {let v=ServerMovementUpdate::new(kind,Guid::new(guid),info);prop_assert_eq!(v.encode_body().unwrap(),m.clone());prop_assert_eq!(ServerMovementUpdate::decode_body(kind,&m).unwrap(),v);}
        for (_,kind) in RATE_UPDATES {let v=ServerRateUpdate::new(kind,Guid::new(guid),info,F32Bits::from_bits(scalar));prop_assert_eq!(v.encode_body().unwrap(),r.clone());prop_assert_eq!(ServerRateUpdate::decode_body(kind,&r).unwrap(),v);}
        for (_,kind) in COUNTER_ACKS {let v=ClientCounterAck::new(kind,Guid::new(guid),counter,info);prop_assert_eq!(v.encode_body().unwrap(),a.clone());prop_assert_eq!(ClientCounterAck::decode_body(kind,&a).unwrap(),v);}
        for (_,kind) in SCALAR_ACKS {let v=ClientScalarAck::new(kind,Guid::new(guid),counter,info,F32Bits::from_bits(scalar));prop_assert_eq!(v.encode_body().unwrap(),s.clone());prop_assert_eq!(ClientScalarAck::decode_body(kind,&s).unwrap(),v);}
        let mut run=c.clone();run.push(metadata);run.extend(scalar.to_le_bytes());let v=SmsgForceRunSpeedChange::new(Guid::new(guid),counter,metadata,F32Bits::from_bits(scalar));prop_assert_eq!(v.encode_body().unwrap(),run.clone());prop_assert_eq!(SmsgForceRunSpeedChange::decode_body(&run).unwrap(),v);
        let mut control=p;control.push(metadata);let v=SmsgClientControlUpdate::new(Guid::new(guid),metadata);prop_assert_eq!(v.encode_body().unwrap(),control.clone());prop_assert_eq!(SmsgClientControlUpdate::decode_body(&control).unwrap(),v);
        let v=CmsgMoveTimeSkipped::new(Guid::new(guid),counter);prop_assert_eq!(v.encode_body().unwrap(),c.clone());prop_assert_eq!(CmsgMoveTimeSkipped::decode_body(&c).unwrap(),v);
        let v=MsgMoveTimeSkipped::new(Guid::new(guid),counter);prop_assert_eq!(v.encode_body().unwrap(),c.clone());prop_assert_eq!(MsgMoveTimeSkipped::decode_body(&c).unwrap(),v);
        let words = [scalar, counter, u32::from(metadata), !scalar];
        let slots = words.map(F32Bits::from_bits);
        let suffix: Vec<_> = words.into_iter().flat_map(u32::to_le_bytes).collect();
        let mut expected = c; expected.extend(&suffix);
        let value = SmsgMoveKnockBack::new(Guid::new(guid), counter, slots);
        prop_assert_eq!(value.encode_body().unwrap(), expected.clone());
        prop_assert_eq!(SmsgMoveKnockBack::decode_body(&expected).unwrap(), value);
        let mut expected = m; expected.extend(&suffix);
        let value = MsgMoveKnockBack::new(Guid::new(guid), info, slots);
        prop_assert_eq!(value.encode_body().unwrap(), expected.clone());
        prop_assert_eq!(MsgMoveKnockBack::decode_body(&expected).unwrap(), value);
        let value = CmsgMoveSetRawPosition::new(Vector4::new(slots));
        prop_assert_eq!(value.encode_body().unwrap(), suffix.clone());
        prop_assert_eq!(CmsgMoveSetRawPosition::decode_body(&suffix).unwrap(), value);
        let value = CmsgMoveCharmPortCheat::new(Vector4::new(slots));
        prop_assert_eq!(value.encode_body().unwrap(), suffix.clone());
        prop_assert_eq!(CmsgMoveCharmPortCheat::decode_body(&suffix).unwrap(), value);
    }
}
