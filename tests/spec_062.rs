//! SPEC-062 independent byte regressions for admitted console message bodies.

use proptest::prelude::*;
use wrath_protocol::codec::ReadError;
use wrath_protocol::world::framing::{PreparedServerFrame, decode_server_frame};
use wrath_protocol::world::messages::console::{ConsoleError, SmsgForceActionShow, SmsgGodmode};
use wrath_protocol::world::opcode::{
    ClientOpcode, CodecStatus, DirectionClaim, OpcodeError, OpcodeValue, PacketDirection,
    ServerOpcode, opcode_info, resolve_client_opcode, resolve_server_opcode,
};

const CATALOG_FIXTURE: &str = include_str!("fixtures/spec_010/catalog.tsv");
const ADMITTED_ROWS: [(u16, &str); 2] =
    [(0x001B, "SMSG_FORCEACTIONSHOW"), (0x0023, "SMSG_GODMODE")];
const CATALOG_ONLY_ROWS: [(u16, &str, PacketDirection); 17] = [
    (0x0002, "CMSG_DBLOOKUP", PacketDirection::ClientToServer),
    (0x0003, "SMSG_DBLOOKUP", PacketDirection::ServerToClient),
    (0x000A, "CMSG_ZONE_MAP", PacketDirection::ClientToServer),
    (0x000B, "SMSG_ZONE_MAP", PacketDirection::ServerToClient),
    (0x000F, "CMSG_RECHARGE", PacketDirection::ClientToServer),
    (
        0x0011,
        "CMSG_CREATEMONSTER",
        PacketDirection::ClientToServer,
    ),
    (
        0x0012,
        "CMSG_DESTROYMONSTER",
        PacketDirection::ClientToServer,
    ),
    (
        0x0016,
        "CMSG_MAKEMONSTERATTACKGUID",
        PacketDirection::ClientToServer,
    ),
    (0x0018, "CMSG_FORCEACTION", PacketDirection::ClientToServer),
    (
        0x0019,
        "CMSG_FORCEACTIONONOTHER",
        PacketDirection::ClientToServer,
    ),
    (
        0x001A,
        "CMSG_FORCEACTIONSHOW",
        PacketDirection::ClientToServer,
    ),
    (
        0x0020,
        "CMSG_UNDRESSPLAYER",
        PacketDirection::ClientToServer,
    ),
    (0x0021, "CMSG_BEASTMASTER", PacketDirection::ClientToServer),
    (0x0022, "CMSG_GODMODE", PacketDirection::ClientToServer),
    (
        0x0027,
        "CMSG_SET_WORLDSTATE",
        PacketDirection::ClientToServer,
    ),
    (0x002D, "CMSG_SEND_EVENT", PacketDirection::ClientToServer),
    (
        0x0031,
        "CMSG_ADVANCE_SPAWN_TIME",
        PacketDirection::ClientToServer,
    ),
];

#[expect(
    clippy::unwrap_used,
    reason = "checked-in fixture files contain valid hexadecimal octets"
)]
fn fixture(text: &str) -> Vec<u8> {
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).unwrap())
        .collect()
}

#[expect(
    clippy::expect_used,
    reason = "the independent catalog fixture contains every SPEC-062 row"
)]
fn fixture_evidence_status(opcode: u16) -> &'static str {
    let prefix = format!("{opcode:04X}|");
    CATALOG_FIXTURE
        .lines()
        .skip(1)
        .find(|line| line.starts_with(&prefix))
        .and_then(|line| line.split('|').nth(4))
        .expect("SPEC-062 opcode is present in catalog fixture")
}

#[expect(
    clippy::expect_used,
    reason = "fixed prefix lengths are bounded by each eight-byte fixture"
)]
fn assert_force_action_show_boundaries(bytes: &[u8]) {
    for (length, offset, remaining) in [
        (0, 0, 0),
        (1, 0, 1),
        (2, 0, 2),
        (3, 0, 3),
        (4, 4, 0),
        (5, 4, 1),
        (6, 4, 2),
        (7, 4, 3),
    ] {
        let prefix = bytes
            .get(..length)
            .expect("strict prefix is within fixture boundary");
        assert!(matches!(
            SmsgForceActionShow::decode_body(prefix),
            Err(ConsoleError::Read(ReadError::Truncated {
                offset: actual_offset,
                needed: 4,
                remaining: actual_remaining,
            })) if actual_offset == offset && actual_remaining == remaining
        ));
    }

    let mut trailing = bytes.to_vec();
    trailing.push(0xEE);
    assert!(matches!(
        SmsgForceActionShow::decode_body(&trailing),
        Err(ConsoleError::Read(ReadError::TrailingBytes {
            offset: 8,
            remaining: 1
        }))
    ));
}

fn assert_godmode_boundaries(bytes: &[u8]) {
    assert!(matches!(
        SmsgGodmode::decode_body(&[]),
        Err(ConsoleError::Read(ReadError::Truncated {
            offset: 0,
            needed: 1,
            remaining: 0
        }))
    ));

    let mut trailing = bytes.to_vec();
    trailing.push(0xEE);
    assert!(matches!(
        SmsgGodmode::decode_body(&trailing),
        Err(ConsoleError::Read(ReadError::TrailingBytes {
            offset: 1,
            remaining: 1
        }))
    ));
}

#[test]
fn force_action_show_fixtures_preserve_ordered_raw_words_and_exact_boundaries() {
    let cases = [
        (
            include_str!("fixtures/spec_062/force-action-show-asymmetric.hex"),
            0x1122_3344,
            0xA1B2_C3D4,
        ),
        (
            include_str!("fixtures/spec_062/force-action-show-zero-max.hex"),
            0,
            u32::MAX,
        ),
    ];

    for (literal, first, second) in cases {
        let bytes = fixture(literal);
        let decoded = SmsgForceActionShow::decode_body(&bytes).unwrap();
        assert_eq!(decoded.first, first);
        assert_eq!(decoded.second, second);
        assert_eq!(decoded.encoded_body_len().unwrap(), 8);
        assert_eq!(decoded.encode_body().unwrap(), bytes);

        let independently_constructed = SmsgForceActionShow { first, second };
        assert_eq!(independently_constructed.encode_body().unwrap(), bytes);
        assert_eq!(
            independently_constructed.encoded_body_len().unwrap(),
            bytes.len()
        );
        assert_force_action_show_boundaries(&bytes);
    }
}

#[test]
fn godmode_fixtures_preserve_all_raw_octets_and_exact_boundaries() {
    let cases = [
        (include_str!("fixtures/spec_062/godmode-disabled.hex"), 0),
        (
            include_str!("fixtures/spec_062/godmode-noncanonical.hex"),
            0xFE,
        ),
        (include_str!("fixtures/spec_062/godmode-max.hex"), u8::MAX),
    ];

    for (literal, enabled) in cases {
        let bytes = fixture(literal);
        let decoded = SmsgGodmode::decode_body(&bytes).unwrap();
        assert_eq!(decoded.enabled, enabled);
        assert_eq!(decoded.encoded_body_len().unwrap(), 1);
        assert_eq!(decoded.encode_body().unwrap(), bytes);

        let independently_constructed = SmsgGodmode { enabled };
        assert_eq!(independently_constructed.encode_body().unwrap(), bytes);
        assert_eq!(
            independently_constructed.encoded_body_len().unwrap(),
            bytes.len()
        );
        assert_godmode_boundaries(&bytes);
    }

    for enabled in u8::MIN..=u8::MAX {
        let message = SmsgGodmode { enabled };
        let bytes = message.encode_body().unwrap();
        assert_eq!(bytes, vec![enabled]);
        assert_eq!(message.encoded_body_len().unwrap(), 1);
        assert_eq!(SmsgGodmode::decode_body(&bytes).unwrap(), message);
    }
}

#[test]
fn spec_062_admitted_catalog_rows_match_server_codecs() {
    assert_eq!(
        ADMITTED_ROWS,
        [
            (SmsgForceActionShow::OPCODE, "SMSG_FORCEACTIONSHOW"),
            (SmsgGodmode::OPCODE, "SMSG_GODMODE"),
        ]
    );

    for (opcode, name) in ADMITTED_ROWS {
        let info = opcode_info(u32::from(opcode)).unwrap();
        assert_eq!(info.canonical_name(), name);
        assert_eq!(info.codec_status(), CodecStatus::Implemented);
        assert_eq!(
            info.direction().client_to_server(),
            DirectionClaim::NotIndicated
        );
        assert_eq!(
            info.direction().server_to_client(),
            DirectionClaim::Catalogued
        );
        assert_eq!(
            resolve_server_opcode(ServerOpcode::new(opcode)).unwrap(),
            info
        );
        assert!(matches!(
            resolve_client_opcode(ClientOpcode::new(u32::from(opcode))),
            Err(OpcodeError::WrongDirection {
                direction: PacketDirection::ClientToServer,
                ..
            })
        ));
    }
}

#[test]
fn spec_062_remaining_rows_stay_unimplemented_in_their_catalogued_direction() {
    for (opcode, name, direction) in CATALOG_ONLY_ROWS {
        let info = opcode_info(u32::from(opcode)).unwrap();
        assert_eq!(info.canonical_name(), name);
        assert_eq!(info.codec_status(), CodecStatus::Unimplemented);
        assert_eq!(
            fixture_evidence_status(opcode),
            if opcode == 0x0002 {
                "LayoutCandidate"
            } else {
                "ReviewedCatalogOnly"
            }
        );

        match direction {
            PacketDirection::ClientToServer => {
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
                        direction: PacketDirection::ClientToServer,
                        ..
                    }) if raw.value() == u32::from(opcode)
                ));
                assert!(matches!(
                    resolve_server_opcode(ServerOpcode::new(opcode)),
                    Err(OpcodeError::WrongDirection {
                        direction: PacketDirection::ServerToClient,
                        ..
                    })
                ));
            }
            PacketDirection::ServerToClient => {
                assert_eq!(
                    info.direction().client_to_server(),
                    DirectionClaim::NotIndicated
                );
                assert_eq!(
                    info.direction().server_to_client(),
                    DirectionClaim::Catalogued
                );
                assert!(matches!(
                    resolve_server_opcode(ServerOpcode::new(opcode)),
                    Err(OpcodeError::KnownUnimplemented {
                        opcode: OpcodeValue::Server(raw),
                        direction: PacketDirection::ServerToClient,
                        ..
                    }) if raw.value() == opcode
                ));
                assert!(matches!(
                    resolve_client_opcode(ClientOpcode::new(u32::from(opcode))),
                    Err(OpcodeError::WrongDirection {
                        direction: PacketDirection::ClientToServer,
                        ..
                    })
                ));
            }
        }
    }
}

#[test]
fn admitted_console_bodies_fit_existing_server_frame_api_exactly() {
    let force_body = SmsgForceActionShow {
        first: 0x1122_3344,
        second: 0xA1B2_C3D4,
    }
    .encode_body()
    .unwrap();
    let force_expected = vec![
        0x00, 0x0A, 0x1B, 0x00, 0x44, 0x33, 0x22, 0x11, 0xD4, 0xC3, 0xB2, 0xA1,
    ];
    let force_prepared =
        PreparedServerFrame::new(ServerOpcode::new(SmsgForceActionShow::OPCODE), &force_body)
            .unwrap();
    assert_eq!(force_prepared.opcode().value(), 0x001B_u16);
    assert_eq!(force_prepared.as_bytes(), force_expected);
    assert_eq!(force_prepared.header_len(), 4);
    assert_eq!(force_prepared.body_len(), 8);
    assert_eq!(force_prepared.wire_len(), 12);
    assert_eq!(
        resolve_server_opcode(force_prepared.opcode())
            .unwrap()
            .canonical_name(),
        "SMSG_FORCEACTIONSHOW"
    );

    let force_decoded = decode_server_frame(force_prepared.as_bytes()).unwrap();
    assert_eq!(force_decoded.opcode().value(), 0x001B_u16);
    assert_eq!(force_decoded.body().len(), 8);
    assert_eq!(force_decoded.body(), force_body);
    assert_eq!(force_decoded.header_len(), 4);
    assert_eq!(force_decoded.wire_len(), 12);
    assert_eq!(
        resolve_server_opcode(force_decoded.opcode())
            .unwrap()
            .canonical_name(),
        "SMSG_FORCEACTIONSHOW"
    );

    let godmode_body = SmsgGodmode { enabled: 0xFE }.encode_body().unwrap();
    let godmode_expected = vec![0x00, 0x03, 0x23, 0x00, 0xFE];
    let godmode_prepared =
        PreparedServerFrame::new(ServerOpcode::new(SmsgGodmode::OPCODE), &godmode_body).unwrap();
    assert_eq!(godmode_prepared.opcode().value(), 0x0023_u16);
    assert_eq!(godmode_prepared.as_bytes(), godmode_expected);
    assert_eq!(godmode_prepared.header_len(), 4);
    assert_eq!(godmode_prepared.body_len(), 1);
    assert_eq!(godmode_prepared.wire_len(), 5);
    assert_eq!(
        resolve_server_opcode(godmode_prepared.opcode())
            .unwrap()
            .canonical_name(),
        "SMSG_GODMODE"
    );

    let godmode_decoded = decode_server_frame(godmode_prepared.as_bytes()).unwrap();
    assert_eq!(godmode_decoded.opcode().value(), 0x0023_u16);
    assert_eq!(godmode_decoded.body().len(), 1);
    assert_eq!(godmode_decoded.body(), godmode_body);
    assert_eq!(godmode_decoded.header_len(), 4);
    assert_eq!(godmode_decoded.wire_len(), 5);
    assert_eq!(
        resolve_server_opcode(godmode_decoded.opcode())
            .unwrap()
            .canonical_name(),
        "SMSG_GODMODE"
    );
}

proptest! {
    #[test]
    fn arbitrary_console_body_inputs_are_bounded_and_successes_round_trip(
        bytes in proptest::collection::vec(any::<u8>(), 0..=64)
    ) {
        if let Ok(decoded) = SmsgForceActionShow::decode_body(&bytes) {
            prop_assert_eq!(bytes.len(), 8);
            let encoded = decoded.encode_body().expect("validated two-word body encodes");
            prop_assert_eq!(decoded.encoded_body_len().expect("fixed body length is available"), bytes.len());
            prop_assert_eq!(&encoded, &bytes);
        }

        if let Ok(decoded) = SmsgGodmode::decode_body(&bytes) {
            prop_assert_eq!(bytes.len(), 1);
            let encoded = decoded.encode_body().expect("validated one-byte body encodes");
            prop_assert_eq!(decoded.encoded_body_len().expect("fixed body length is available"), bytes.len());
            prop_assert_eq!(&encoded, &bytes);
        }
    }

    #[test]
    fn force_action_show_preserves_arbitrary_raw_word_pairs(first in any::<u32>(), second in any::<u32>()) {
        let message = SmsgForceActionShow { first, second };
        let mut expected = Vec::new();
        expected.extend_from_slice(&first.to_le_bytes());
        expected.extend_from_slice(&second.to_le_bytes());
        let encoded = message.encode_body().expect("fixed words encode");
        prop_assert_eq!(&encoded, &expected);
        prop_assert_eq!(message.encoded_body_len().expect("fixed body length is available"), 8);
        prop_assert_eq!(SmsgForceActionShow::decode_body(&encoded).expect("encoded words decode"), message);
    }
}
