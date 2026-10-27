//! SPEC-065 exact-byte tests for the two native low-level raid requests.

use proptest::prelude::*;
use wrath_protocol::codec::ReadError;
use wrath_protocol::world::messages::legacy_service::{
    CmsgSetAllowLowLevelRaid1, CmsgSetAllowLowLevelRaid2, LegacyServiceError,
};
use wrath_protocol::world::opcode::{
    ClientOpcode, CodecStatus, DirectionClaim, OpcodeError, OpcodeInfo, OpcodeValue,
    PacketDirection, ServerOpcode, opcode_info, resolve_client_opcode, resolve_server_opcode,
};

#[expect(
    clippy::unwrap_used,
    reason = "checked-in SPEC-065 fixture text contains valid hexadecimal octets"
)]
fn fixture(text: &str) -> Vec<u8> {
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).unwrap())
        .collect()
}

#[test]
fn low_level_raid1_matches_independent_literals() {
    let cases = [
        (
            include_str!("fixtures/spec_065/set-allow-low-level-raid1-0.hex"),
            0,
        ),
        (
            include_str!("fixtures/spec_065/set-allow-low-level-raid1-1.hex"),
            1,
        ),
        (
            include_str!("fixtures/spec_065/set-allow-low-level-raid1-raw-80.hex"),
            0x80,
        ),
        (
            include_str!("fixtures/spec_065/set-allow-low-level-raid1-raw-ff.hex"),
            0xFF,
        ),
    ];

    for (literal, setting) in cases {
        let bytes = fixture(literal);
        let decoded = CmsgSetAllowLowLevelRaid1::decode_body(&bytes).unwrap();
        assert_eq!(decoded.setting, setting);
        assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
        assert_eq!(decoded.encode_body().unwrap(), bytes);
        assert_eq!(
            CmsgSetAllowLowLevelRaid1 { setting }.encode_body().unwrap(),
            bytes
        );
    }
}

#[test]
fn low_level_raid2_matches_independent_literals() {
    let cases = [
        (
            include_str!("fixtures/spec_065/set-allow-low-level-raid2-0.hex"),
            0,
        ),
        (
            include_str!("fixtures/spec_065/set-allow-low-level-raid2-1.hex"),
            1,
        ),
        (
            include_str!("fixtures/spec_065/set-allow-low-level-raid2-raw-80.hex"),
            0x80,
        ),
        (
            include_str!("fixtures/spec_065/set-allow-low-level-raid2-raw-ff.hex"),
            0xFF,
        ),
    ];

    for (literal, setting) in cases {
        let bytes = fixture(literal);
        let decoded = CmsgSetAllowLowLevelRaid2::decode_body(&bytes).unwrap();
        assert_eq!(decoded.setting, setting);
        assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
        assert_eq!(decoded.encode_body().unwrap(), bytes);
        assert_eq!(
            CmsgSetAllowLowLevelRaid2 { setting }.encode_body().unwrap(),
            bytes
        );
    }
}

#[test]
fn both_low_level_raid_codecs_preserve_every_octet_and_enforce_exact_bodies() {
    for setting in 0..=u8::MAX {
        let expected = [setting];

        let raid1 = CmsgSetAllowLowLevelRaid1::decode_body(&expected).unwrap();
        assert_eq!(raid1.setting, setting);
        assert_eq!(raid1.encoded_body_len().unwrap(), expected.len());
        assert_eq!(raid1.encode_body().unwrap(), expected);
        assert_eq!(
            CmsgSetAllowLowLevelRaid1 { setting }.encode_body().unwrap(),
            expected
        );

        let raid2 = CmsgSetAllowLowLevelRaid2::decode_body(&expected).unwrap();
        assert_eq!(raid2.setting, setting);
        assert_eq!(raid2.encoded_body_len().unwrap(), expected.len());
        assert_eq!(raid2.encode_body().unwrap(), expected);
        assert_eq!(
            CmsgSetAllowLowLevelRaid2 { setting }.encode_body().unwrap(),
            expected
        );
    }

    assert!(matches!(
        CmsgSetAllowLowLevelRaid1::decode_body(&[]),
        Err(LegacyServiceError::Read(ReadError::Truncated { .. }))
    ));
    assert!(matches!(
        CmsgSetAllowLowLevelRaid2::decode_body(&[]),
        Err(LegacyServiceError::Read(ReadError::Truncated { .. }))
    ));
    assert!(matches!(
        CmsgSetAllowLowLevelRaid1::decode_body(&[0, 0]),
        Err(LegacyServiceError::Read(ReadError::TrailingBytes { .. }))
    ));
    assert!(matches!(
        CmsgSetAllowLowLevelRaid2::decode_body(&[0, 0]),
        Err(LegacyServiceError::Read(ReadError::TrailingBytes { .. }))
    ));
}

#[test]
fn low_level_raid_catalog_resolution_matches_admitted_directions() {
    for (opcode, name) in [
        (
            CmsgSetAllowLowLevelRaid1::OPCODE,
            "CMSG_SET_ALLOW_LOW_LEVEL_RAID1",
        ),
        (
            CmsgSetAllowLowLevelRaid2::OPCODE,
            "CMSG_SET_ALLOW_LOW_LEVEL_RAID2",
        ),
    ] {
        let info = opcode_info(opcode).expect("SPEC-065 opcode remains in catalog");
        assert_eq!(info.canonical_name(), name);
        assert_eq!(info.codec_status(), CodecStatus::Implemented);
        assert_eq!(
            info.direction().client_to_server(),
            DirectionClaim::Catalogued
        );
        assert_eq!(
            info.direction().server_to_client(),
            DirectionClaim::NotIndicated
        );
        assert_eq!(
            resolve_client_opcode(ClientOpcode::new(opcode)).unwrap(),
            info
        );
        assert!(matches!(
            resolve_server_opcode(ServerOpcode::new(u16::try_from(opcode).unwrap())),
            Err(OpcodeError::WrongDirection {
                direction: PacketDirection::ServerToClient,
                ..
            })
        ));
    }

    assert!(matches!(
        resolve_client_opcode(ClientOpcode::new(0)),
        Err(OpcodeError::UnknownOpcode { .. })
    ));
}

#[expect(
    clippy::unwrap_used,
    reason = "table entries must be present in the public opcode catalog"
)]
fn catalog_info(opcode: u16) -> &'static OpcodeInfo {
    opcode_info(u32::from(opcode)).unwrap()
}

fn assert_catalog_only_client_row(opcode: u16, name: &str) {
    let info = catalog_info(opcode);
    assert_eq!(info.opcode(), opcode, "catalog opcode for {name}");
    assert_eq!(
        info.canonical_name(),
        name,
        "canonical name for {opcode:#06x}"
    );
    assert_eq!(
        info.codec_status(),
        CodecStatus::Unimplemented,
        "no codec for {name}"
    );
    assert_eq!(
        info.direction().client_to_server(),
        DirectionClaim::Catalogued
    );
    assert_eq!(
        info.direction().server_to_client(),
        DirectionClaim::NotIndicated
    );
    assert!(matches!(
        resolve_client_opcode(ClientOpcode::new(u32::from(opcode))),
        Err(OpcodeError::KnownUnimplemented {
            opcode: OpcodeValue::Client(raw),
            canonical_name,
            direction: PacketDirection::ClientToServer,
        }) if raw.value() == u32::from(opcode) && canonical_name == name
    ));
    assert!(matches!(
        resolve_server_opcode(ServerOpcode::new(opcode)),
        Err(OpcodeError::WrongDirection {
            opcode: OpcodeValue::Server(raw),
            canonical_name,
            direction: PacketDirection::ServerToClient,
            evidence,
        }) if raw.value() == opcode && canonical_name == name && evidence == info.direction()
    ));
}

fn assert_catalog_only_server_row(opcode: u16, name: &str) {
    let info = catalog_info(opcode);
    assert_eq!(info.opcode(), opcode, "catalog opcode for {name}");
    assert_eq!(
        info.canonical_name(),
        name,
        "canonical name for {opcode:#06x}"
    );
    assert_eq!(
        info.codec_status(),
        CodecStatus::Unimplemented,
        "no codec for {name}"
    );
    assert_eq!(
        info.direction().server_to_client(),
        DirectionClaim::Catalogued
    );
    assert_eq!(
        info.direction().client_to_server(),
        DirectionClaim::NotIndicated
    );
    assert!(matches!(
        resolve_server_opcode(ServerOpcode::new(opcode)),
        Err(OpcodeError::KnownUnimplemented {
            opcode: OpcodeValue::Server(raw),
            canonical_name,
            direction: PacketDirection::ServerToClient,
        }) if raw.value() == opcode && canonical_name == name
    ));
    assert!(matches!(
        resolve_client_opcode(ClientOpcode::new(u32::from(opcode))),
        Err(OpcodeError::WrongDirection {
            opcode: OpcodeValue::Client(raw),
            canonical_name,
            direction: PacketDirection::ClientToServer,
            evidence,
        }) if raw.value() == u32::from(opcode) && canonical_name == name && evidence == info.direction()
    ));
}

#[test]
fn reviewed_catalog_only_rows_keep_metadata_and_directional_errors() {
    const CLIENT_ROWS: &[(u16, &str)] = &[
        (0x0110, "CMSG_UNCLAIM_LICENSE"),
        (0x014C, "CMSG_PERFORM_ACTION_SET"),
        (0x0153, "CMSG_SAVE_PLAYER"),
        (0x0204, "CMSG_DECHARGE"),
        (0x0237, "CMSG_CLEAR_EXPLORATION"),
        (0x027D, "CMSG_ENABLE_DAMAGE_LOG"),
        (0x02BE, "CMSG_SET_EXPLORATION"),
        (0x031B, "CMSG_SET_EXPLORATION_ALL"),
        (0x0392, "CMSG_SEND_LOCAL_EVENT"),
        (0x0393, "CMSG_SEND_GENERAL_TRIGGER"),
        (0x0394, "CMSG_SEND_COMBAT_TRIGGER"),
        (0x04A4, "CMSG_SET_BREATH"),
        (0x04B8, "CMSG_UNUSED5"),
        (0x04B9, "CMSG_UNUSED6"),
    ];
    const SERVER_ROWS: &[(u16, &str)] = &[(0x03F5, "SMSG_GOGOGO_OBSOLETE")];

    for &(opcode, name) in CLIENT_ROWS {
        assert_catalog_only_client_row(opcode, name);
    }
    for &(opcode, name) in SERVER_ROWS {
        assert_catalog_only_server_row(opcode, name);
    }
}

proptest! {
    #[test]
    fn arbitrary_low_level_raid_bodies_never_panic_and_successes_preserve_bytes(
        bytes in proptest::collection::vec(any::<u8>(), 0..=192)
    ) {
        let raid1 = CmsgSetAllowLowLevelRaid1::decode_body(&bytes);
        prop_assert_eq!(raid1.is_ok(), bytes.len() == 1);
        if let Ok(value) = raid1 {
            let encoded = value.encode_body().expect("validated raid1 setting encodes");
            prop_assert_eq!(value.encoded_body_len().expect("fixed-size body length"), encoded.len());
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }

        let raid2 = CmsgSetAllowLowLevelRaid2::decode_body(&bytes);
        prop_assert_eq!(raid2.is_ok(), bytes.len() == 1);
        if let Ok(value) = raid2 {
            let encoded = value.encode_body().expect("validated raid2 setting encodes");
            prop_assert_eq!(value.encoded_body_len().expect("fixed-size body length"), encoded.len());
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
    }
}
