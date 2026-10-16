//! Independent build-12340 vehicle-message fixtures and public boundary tests.

use std::error::Error;
use std::fmt::Debug;

use proptest::collection;
use proptest::prelude::any;
use proptest::prop_assert;
use proptest::proptest;
use wrath_protocol::types::{F32Bits, Guid, Vector4};
use wrath_protocol::world::framing::{
    PreparedClientFrame, PreparedServerFrame, decode_client_frame, decode_server_frame,
};
use wrath_protocol::world::messages::vehicle::{
    CmsgChangeSeatsOnControlledVehicle, CmsgControllerEjectPassenger, CmsgDismissControlledVehicle,
    CmsgPlayerVehicleEnter, CmsgRequestVehicleExit, CmsgRequestVehicleNextSeat,
    CmsgRequestVehiclePrevSeat, CmsgRequestVehicleSwitchSeat, SmsgOnCancelExpectedRideVehicleAura,
    SmsgPlayerVehicleData, VehicleError, VehicleSeat,
};
use wrath_protocol::world::movement::info::{
    ExtraMovementFlags, JumpMovement, MovementFlags, MovementInfo, MovementInfoError,
    MovementInfoFields, TransportMovement,
};
use wrath_protocol::world::opcode::{
    ClientOpcode, CodecStatus, DirectionClaim, EvidenceStatus, ServerOpcode, opcode_info,
    resolve_client_opcode, resolve_server_opcode,
};

type TestResult = Result<(), Box<dyn Error>>;
type Codec<T> = (
    fn(&[u8]) -> Result<T, VehicleError>,
    fn(&T) -> Result<Vec<u8>, VehicleError>,
    fn(&T) -> Result<usize, VehicleError>,
);

fn fixture(text: &str) -> Result<Vec<u8>, std::num::ParseIntError> {
    text.split_whitespace()
        .map(|word| u8::from_str_radix(word, 16))
        .collect()
}

fn check<T: Debug + Eq>(
    id: &str,
    bytes: &[u8],
    opcode: u16,
    client: bool,
    value: T,
    codec: Codec<T>,
) -> TestResult {
    let (decode, encode, length) = codec;
    assert_eq!(decode(bytes)?, value, "{id} READ");
    assert_eq!(encode(&value)?, bytes, "{id} WRITE");
    assert_eq!(length(&value)?, bytes.len(), "{id} LENGTH");
    for end in 0..bytes.len() {
        assert!(
            decode(bytes.get(..end).ok_or("fixture prefix")?).is_err(),
            "{id} PREFIX {end}"
        );
    }
    let mut trailing = bytes.to_vec();
    trailing.push(0xEE);
    assert!(decode(&trailing).is_err(), "{id} TRAILING");
    assert_eq!(decode(bytes)?, value, "{id} AFTER FAILURE");

    if client {
        resolve_client_opcode(ClientOpcode::new(u32::from(opcode)))?;
        assert!(resolve_server_opcode(ServerOpcode::new(opcode)).is_err());
        let frame = PreparedClientFrame::new(ClientOpcode::new(u32::from(opcode)), bytes)?;
        assert_eq!(
            frame.as_bytes().len(),
            bytes.len().checked_add(6).ok_or("client frame length")?
        );
        assert_eq!(decode_client_frame(frame.as_bytes())?.body(), bytes);
    } else {
        resolve_server_opcode(ServerOpcode::new(opcode))?;
        assert!(resolve_client_opcode(ClientOpcode::new(u32::from(opcode))).is_err());
        let frame = PreparedServerFrame::new(ServerOpcode::new(opcode), bytes)?;
        assert_eq!(
            frame.as_bytes().len(),
            bytes.len().checked_add(4).ok_or("server frame length")?
        );
        assert_eq!(decode_server_frame(frame.as_bytes())?.body(), bytes);
    }
    drop(value);
    Ok(())
}

fn minimal_movement() -> Result<MovementInfo, MovementInfoError> {
    MovementInfo::try_from(MovementInfoFields {
        flags: MovementFlags::from_bits(0),
        extra_flags: ExtraMovementFlags::from_bits(0),
        timestamp: 0x0403_0201,
        position: Vector4::new([
            F32Bits::from_bits(0x3F80_0000),
            F32Bits::from_bits(0x4000_0000),
            F32Bits::from_bits(0x4040_0000),
            F32Bits::from_bits(0x4080_0000),
        ]),
        transport: None,
        pitch: None,
        fall_time: 0x1122_3344,
        jump: None,
        spline_elevation: None,
    })
}

fn full_movement() -> Result<MovementInfo, MovementInfoError> {
    MovementInfo::try_from(MovementInfoFields {
        flags: MovementFlags::from_bits(0x8420_1200),
        extra_flags: ExtraMovementFlags::from_bits(0x8420),
        timestamp: 0xA1B2_C3D4,
        position: Vector4::new([
            F32Bits::from_bits(0x3F80_0000),
            F32Bits::from_bits(0xC020_0000),
            F32Bits::from_bits(0x7FC1_2345),
            F32Bits::from_bits(0x8000_0000),
        ]),
        transport: Some(TransportMovement::new(
            Guid::new(0x0102_0304_0506_0708),
            Vector4::new([
                F32Bits::from_bits(0x3F80_0000),
                F32Bits::from_bits(0x4000_0000),
                F32Bits::from_bits(0x4040_0000),
                F32Bits::from_bits(0x4080_0000),
            ]),
            0x1122_3344,
            0xFE,
            Some(0x5566_7788),
        )),
        pitch: Some(F32Bits::from_bits(0x3E4C_CCCD)),
        fall_time: 0xAABB_CCDD,
        jump: Some(JumpMovement::new(
            F32Bits::from_bits(0x3F00_0000),
            F32Bits::from_bits(0xBF00_0000),
            F32Bits::from_bits(0x3E80_0000),
            F32Bits::from_bits(0x4120_0000),
        )),
        spline_elevation: Some(F32Bits::from_bits(0x7FC0_BEEF)),
    })
}

#[test]
fn dismiss_controlled_vehicle_matches_independent_movement_bodies() -> TestResult {
    for (id, bytes, mover, info) in [
        (
            "S024-046D-CS-MIN",
            fixture(include_str!("fixtures/spec_024/dismiss-min.hex"))?,
            Guid::new(0),
            minimal_movement()?,
        ),
        (
            "S024-046D-CS-FULL",
            fixture(include_str!("fixtures/spec_024/dismiss-full.hex"))?,
            Guid::new(0x0102_0304_0506_0708),
            full_movement()?,
        ),
    ] {
        check(
            id,
            &bytes,
            0x046D,
            true,
            CmsgDismissControlledVehicle::try_new(mover, info),
            (
                CmsgDismissControlledVehicle::decode_body,
                CmsgDismissControlledVehicle::encode_body,
                CmsgDismissControlledVehicle::encoded_body_len,
            ),
        )?;
    }
    let full = CmsgDismissControlledVehicle::decode_body(&fixture(include_str!(
        "fixtures/spec_024/dismiss-full.hex"
    ))?)?;
    assert_eq!(full.info().fields().flags.bits(), 0x8420_1200);
    assert_eq!(full.info().fields().extra_flags.bits(), 0x8420);
    Ok(())
}

#[test]
fn empty_vehicle_requests_have_exact_direction_and_zero_body() -> TestResult {
    check(
        "S024-0476-CS-EMPTY",
        &fixture(include_str!("fixtures/spec_024/request-exit-empty.hex"))?,
        0x0476,
        true,
        CmsgRequestVehicleExit::new(),
        (
            CmsgRequestVehicleExit::decode_body,
            CmsgRequestVehicleExit::encode_body,
            CmsgRequestVehicleExit::encoded_body_len,
        ),
    )?;
    check(
        "S024-0477-CS-EMPTY",
        &fixture(include_str!(
            "fixtures/spec_024/request-prev-seat-empty.hex"
        ))?,
        0x0477,
        true,
        CmsgRequestVehiclePrevSeat::new(),
        (
            CmsgRequestVehiclePrevSeat::decode_body,
            CmsgRequestVehiclePrevSeat::encode_body,
            CmsgRequestVehiclePrevSeat::encoded_body_len,
        ),
    )?;
    check(
        "S024-0478-CS-EMPTY",
        &fixture(include_str!(
            "fixtures/spec_024/request-next-seat-empty.hex"
        ))?,
        0x0478,
        true,
        CmsgRequestVehicleNextSeat::new(),
        (
            CmsgRequestVehicleNextSeat::decode_body,
            CmsgRequestVehicleNextSeat::encode_body,
            CmsgRequestVehicleNextSeat::encoded_body_len,
        ),
    )?;
    check(
        "S024-049D-SC-EMPTY",
        &fixture(include_str!("fixtures/spec_024/cancel-aura-empty.hex"))?,
        0x049D,
        false,
        SmsgOnCancelExpectedRideVehicleAura::new(),
        (
            SmsgOnCancelExpectedRideVehicleAura::decode_body,
            SmsgOnCancelExpectedRideVehicleAura::encode_body,
            SmsgOnCancelExpectedRideVehicleAura::encoded_body_len,
        ),
    )?;
    Ok(())
}

#[test]
fn switch_seat_preserves_signed_octet_and_canonicalizes_packed_guid() -> TestResult {
    let cases = [
        (
            "S024-0479-CS-HIGH",
            fixture(include_str!("fixtures/spec_024/switch-high.hex"))?,
            Guid::new(0x0100_0000_0000_0002),
            -2,
        ),
        (
            "S024-0479-CS-ZERO",
            fixture(include_str!("fixtures/spec_024/switch-zero.hex"))?,
            Guid::new(0),
            -1,
        ),
        (
            "S024-0479-CS-FULL",
            fixture(include_str!("fixtures/spec_024/switch-full.hex"))?,
            Guid::new(0x0807_0605_0403_0201),
            -2,
        ),
        (
            "S024-0479-CS-CANONICAL",
            fixture(include_str!("fixtures/spec_024/switch-canonical.hex"))?,
            Guid::new(0),
            -2,
        ),
    ];
    for (id, bytes, vehicle, seat) in cases {
        check(
            id,
            &bytes,
            0x0479,
            true,
            CmsgRequestVehicleSwitchSeat::try_new(vehicle, VehicleSeat::new(seat)),
            (
                CmsgRequestVehicleSwitchSeat::decode_body,
                CmsgRequestVehicleSwitchSeat::encode_body,
                CmsgRequestVehicleSwitchSeat::encoded_body_len,
            ),
        )?;
    }
    let noncanonical = fixture(include_str!("fixtures/spec_024/switch-noncanonical.hex"))?;
    let decoded = CmsgRequestVehicleSwitchSeat::decode_body(&noncanonical)?;
    let canonical = fixture(include_str!("fixtures/spec_024/switch-canonical.hex"))?;
    assert_eq!(decoded.vehicle(), Guid::new(0));
    assert_eq!(decoded.seat().value(), -2);
    assert_eq!(decoded.encoded_body_len()?, canonical.len());
    assert_eq!(decoded.encode_body()?, canonical);
    for end in 0..noncanonical.len() {
        assert!(
            CmsgRequestVehicleSwitchSeat::decode_body(
                noncanonical.get(..end).ok_or("noncanonical prefix")?
            )
            .is_err()
        );
    }
    let mut trailing = noncanonical;
    trailing.push(0xEE);
    assert!(CmsgRequestVehicleSwitchSeat::decode_body(&trailing).is_err());
    assert!(CmsgRequestVehicleSwitchSeat::decode_body(&canonical).is_ok());
    Ok(())
}

#[test]
fn controlled_vehicle_seat_change_matches_conditional_movement_layouts() -> TestResult {
    for (id, bytes, vehicle, info, accessory, seat) in [
        (
            "S024-049B-CS-MIN",
            fixture(include_str!("fixtures/spec_024/vehicle-change-min.hex"))?,
            Guid::new(0),
            minimal_movement()?,
            Guid::new(0),
            -1,
        ),
        (
            "S024-049B-CS-FULL",
            fixture(include_str!("fixtures/spec_024/vehicle-change-full.hex"))?,
            Guid::new(0x0102_0304_0506_0708),
            full_movement()?,
            Guid::new(0x8877_6655_4433_2211),
            -128,
        ),
    ] {
        check(
            id,
            &bytes,
            0x049B,
            true,
            CmsgChangeSeatsOnControlledVehicle::try_new(
                vehicle,
                info,
                accessory,
                VehicleSeat::new(seat),
            ),
            (
                CmsgChangeSeatsOnControlledVehicle::decode_body,
                CmsgChangeSeatsOnControlledVehicle::encode_body,
                CmsgChangeSeatsOnControlledVehicle::encoded_body_len,
            ),
        )?;
    }
    Ok(())
}

#[test]
fn every_signed_seat_octet_round_trips_in_both_vehicle_layouts() -> TestResult {
    let info = minimal_movement()?;
    let vehicle_change_base = fixture(include_str!("fixtures/spec_024/vehicle-change-min.hex"))?;
    for seat in i8::MIN..=i8::MAX {
        let [octet] = seat.to_le_bytes();
        let switch = CmsgRequestVehicleSwitchSeat::try_new(Guid::new(0), VehicleSeat::new(seat));
        let expected_switch = [0, octet];
        assert_eq!(switch.encode_body()?, expected_switch);
        assert_eq!(
            CmsgRequestVehicleSwitchSeat::decode_body(&expected_switch)?
                .seat()
                .value(),
            seat
        );

        let vehicle_change = CmsgChangeSeatsOnControlledVehicle::try_new(
            Guid::new(0),
            info,
            Guid::new(0),
            VehicleSeat::new(seat),
        );
        let mut expected_change = vehicle_change_base.clone();
        assert_eq!(expected_change.pop(), Some(0xFF));
        expected_change.push(octet);
        let encoded_change = vehicle_change.encode_body()?;
        assert_eq!(vehicle_change.encoded_body_len()?, expected_change.len());
        assert_eq!(encoded_change, expected_change);
        assert_eq!(
            CmsgChangeSeatsOnControlledVehicle::decode_body(&expected_change)?
                .seat()
                .value(),
            seat
        );
    }
    Ok(())
}

#[test]
fn all_vehicle_message_opcode_constants_have_expected_types_and_values() {
    let client_opcodes: [u32; 8] = [
        CmsgDismissControlledVehicle::OPCODE,
        CmsgRequestVehicleExit::OPCODE,
        CmsgRequestVehiclePrevSeat::OPCODE,
        CmsgRequestVehicleNextSeat::OPCODE,
        CmsgRequestVehicleSwitchSeat::OPCODE,
        CmsgChangeSeatsOnControlledVehicle::OPCODE,
        CmsgPlayerVehicleEnter::OPCODE,
        CmsgControllerEjectPassenger::OPCODE,
    ];
    assert_eq!(
        client_opcodes,
        [
            0x046D, 0x0476, 0x0477, 0x0478, 0x0479, 0x049B, 0x04A8, 0x04A9
        ]
    );

    let server_opcodes: [u16; 2] = [
        SmsgPlayerVehicleData::OPCODE,
        SmsgOnCancelExpectedRideVehicleAura::OPCODE,
    ];
    assert_eq!(server_opcodes, [0x04A7, 0x049D]);
}

#[test]
fn server_vehicle_data_and_full_guid_requests_match_independent_fixtures() -> TestResult {
    for (id, bytes, target, vehicle_id) in [
        (
            "S024-04A7-SC-ZERO",
            fixture(include_str!("fixtures/spec_024/player-data-zero.hex"))?,
            Guid::new(0),
            0,
        ),
        (
            "S024-04A7-SC-MAX",
            fixture(include_str!("fixtures/spec_024/player-data-full.hex"))?,
            Guid::new(0x0102_0304_0506_0708),
            u32::MAX,
        ),
    ] {
        check(
            id,
            &bytes,
            0x04A7,
            false,
            SmsgPlayerVehicleData::try_new(target, vehicle_id),
            (
                SmsgPlayerVehicleData::decode_body,
                SmsgPlayerVehicleData::encode_body,
                SmsgPlayerVehicleData::encoded_body_len,
            ),
        )?;
    }
    check(
        "S024-04A8-CS-FULL",
        &fixture(include_str!("fixtures/spec_024/player-enter.hex"))?,
        0x04A8,
        true,
        CmsgPlayerVehicleEnter::try_new(Guid::new(0x8877_6655_4433_2211)),
        (
            CmsgPlayerVehicleEnter::decode_body,
            CmsgPlayerVehicleEnter::encode_body,
            CmsgPlayerVehicleEnter::encoded_body_len,
        ),
    )?;
    check(
        "S024-04A9-CS-FULL",
        &fixture(include_str!("fixtures/spec_024/eject-passenger.hex"))?,
        0x04A9,
        true,
        CmsgControllerEjectPassenger::try_new(Guid::new(0x0102_0304_0506_0708)),
        (
            CmsgControllerEjectPassenger::decode_body,
            CmsgControllerEjectPassenger::encode_body,
            CmsgControllerEjectPassenger::encoded_body_len,
        ),
    )?;
    Ok(())
}

#[test]
fn nested_movement_errors_keep_enclosing_opcode_context() {
    assert!(matches!(
        CmsgDismissControlledVehicle::decode_body(&[0]),
        Err(VehicleError::Movement { opcode: 0x046D, .. })
    ));
    assert!(matches!(
        CmsgChangeSeatsOnControlledVehicle::decode_body(&[0]),
        Err(VehicleError::Movement { opcode: 0x049B, .. })
    ));
}

#[test]
fn catalog_only_vehicle_candidates_remain_unimplemented_in_both_resolvers() -> TestResult {
    for (opcode, name, client_to_server) in [
        (0x023F_u16, "SMSG_FORCE_SET_VEHICLE_REC_ID", false),
        (0x0240_u16, "CMSG_SET_VEHICLE_REC_ID_ACK", true),
        (0x04A5_u16, "CMSG_QUERY_VEHICLE_STATUS", true),
    ] {
        let info = opcode_info(u32::from(opcode)).ok_or("catalog entry")?;
        assert_eq!(info.canonical_name(), name);
        assert_eq!(info.codec_status(), CodecStatus::Unimplemented);
        assert_eq!(info.evidence_status(), EvidenceStatus::ReviewedCatalogOnly);
        let (expected_client, expected_server) = if client_to_server {
            (DirectionClaim::Catalogued, DirectionClaim::NotIndicated)
        } else {
            (DirectionClaim::NotIndicated, DirectionClaim::Catalogued)
        };
        assert_eq!(info.direction().client_to_server(), expected_client);
        assert_eq!(info.direction().server_to_client(), expected_server);
        assert!(resolve_client_opcode(ClientOpcode::new(u32::from(opcode))).is_err());
        assert!(resolve_server_opcode(ServerOpcode::new(opcode)).is_err());
    }
    Ok(())
}

fn canonical_if_accepted<T: Eq>(
    decode: fn(&[u8]) -> Result<T, VehicleError>,
    encode: fn(&T) -> Result<Vec<u8>, VehicleError>,
    input: &[u8],
) -> bool {
    match decode(input) {
        Ok(value) => match encode(&value) {
            Ok(canonical) => matches!(decode(&canonical), Ok(round_trip) if round_trip == value),
            Err(_) => false,
        },
        Err(_) => true,
    }
}

proptest! {
    #[test]
    fn arbitrary_vehicle_bodies_never_panic_and_successes_reencode_validly(
        input in collection::vec(any::<u8>(), 0..160)
    ) {
        prop_assert!(canonical_if_accepted(CmsgDismissControlledVehicle::decode_body, CmsgDismissControlledVehicle::encode_body, &input));
        prop_assert!(canonical_if_accepted(CmsgRequestVehicleExit::decode_body, CmsgRequestVehicleExit::encode_body, &input));
        prop_assert!(canonical_if_accepted(CmsgRequestVehiclePrevSeat::decode_body, CmsgRequestVehiclePrevSeat::encode_body, &input));
        prop_assert!(canonical_if_accepted(CmsgRequestVehicleNextSeat::decode_body, CmsgRequestVehicleNextSeat::encode_body, &input));
        prop_assert!(canonical_if_accepted(CmsgRequestVehicleSwitchSeat::decode_body, CmsgRequestVehicleSwitchSeat::encode_body, &input));
        prop_assert!(canonical_if_accepted(CmsgChangeSeatsOnControlledVehicle::decode_body, CmsgChangeSeatsOnControlledVehicle::encode_body, &input));
        prop_assert!(canonical_if_accepted(SmsgOnCancelExpectedRideVehicleAura::decode_body, SmsgOnCancelExpectedRideVehicleAura::encode_body, &input));
        prop_assert!(canonical_if_accepted(SmsgPlayerVehicleData::decode_body, SmsgPlayerVehicleData::encode_body, &input));
        prop_assert!(canonical_if_accepted(CmsgPlayerVehicleEnter::decode_body, CmsgPlayerVehicleEnter::encode_body, &input));
        prop_assert!(canonical_if_accepted(CmsgControllerEjectPassenger::decode_body, CmsgControllerEjectPassenger::encode_body, &input));
    }
}
