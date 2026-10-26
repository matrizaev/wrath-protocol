//! SPEC-060 independent public-API fixtures for referral and level-grant bodies.

use proptest::prelude::*;
use wrath_protocol::codec::ReadError;
use wrath_protocol::types::{Guid, PrimitiveError, WireCString};
use wrath_protocol::world::messages::referral::{
    CmsgAcceptLevelGrant, CmsgGrantLevel, ReferAFriendFailureCode, ReferralError,
    SmsgProposeLevelGrant, SmsgReferAFriendExpired, SmsgReferAFriendFailure,
};
use wrath_protocol::world::opcode::{
    ClientOpcode, CodecStatus, DirectionClaim, OpcodeError, OpcodeValue, PacketDirection,
    ServerOpcode, opcode_info, resolve_client_opcode, resolve_server_opcode,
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

#[expect(
    clippy::unwrap_used,
    reason = "prefix ranges are bounded by the accepted fixture length"
)]
fn assert_prefixes_fail<T>(bytes: &[u8], decode: fn(&[u8]) -> Result<T, ReferralError>) {
    for prefix_length in 0..bytes.len() {
        assert!(
            decode(bytes.get(..prefix_length).unwrap()).is_err(),
            "strict prefix {prefix_length} unexpectedly decoded"
        );
    }
}

fn assert_trailing_byte_fails<T>(bytes: &[u8], decode: fn(&[u8]) -> Result<T, ReferralError>) {
    let mut trailing = bytes.to_vec();
    trailing.push(0xA5);
    assert!(decode(&trailing).is_err(), "complete body accepted suffix");
}

type GuidDecode<T> = fn(&[u8]) -> Result<T, ReferralError>;
type GuidConstruct<T> = fn(Guid) -> T;
type GuidObserve<T> = fn(&T) -> Guid;
type GuidEncode<T> = fn(&T) -> Result<Vec<u8>, ReferralError>;
type GuidLength<T> = fn(&T) -> Result<usize, ReferralError>;

#[expect(
    clippy::unwrap_used,
    reason = "accepted packed-GUID fixture cases must decode and encode successfully"
)]
fn check_packed_guid_fixtures<T>(
    cases: &[(&str, &str, Guid, &str)],
    decode: GuidDecode<T>,
    construct: GuidConstruct<T>,
    observe: GuidObserve<T>,
    encode: GuidEncode<T>,
    encoded_len: GuidLength<T>,
) where
    T: std::fmt::Debug,
{
    for (label, literal, expected_guid, canonical_literal) in cases {
        let bytes = fixture(literal);
        let canonical = fixture(canonical_literal);
        let decoded = decode(&bytes).unwrap();
        assert_eq!(observe(&decoded), *expected_guid, "{label} decoded GUID");
        assert_eq!(
            encoded_len(&decoded).unwrap(),
            canonical.len(),
            "{label} length"
        );
        assert_eq!(
            encode(&decoded).unwrap(),
            canonical,
            "{label} canonical bytes"
        );

        let separately_constructed = construct(*expected_guid);
        assert_eq!(
            encode(&separately_constructed).unwrap(),
            canonical,
            "{label} write"
        );
        assert_eq!(
            encoded_len(&separately_constructed).unwrap(),
            canonical.len(),
            "{label} written length"
        );
        assert_prefixes_fail(&bytes, decode);
        assert_trailing_byte_fails(&bytes, decode);
    }
}

#[test]
fn expiry_uses_full_little_endian_guid_not_packed_guid() {
    let cases: [(&str, &str, u64); 3] = [
        (
            "asymmetric full GUID",
            include_str!("fixtures/spec_060/expiry-full-guid.hex"),
            0xFEDC_BA98_7654_3210,
        ),
        (
            "zero full GUID",
            include_str!("fixtures/spec_060/expiry-full-guid-zero.hex"),
            0,
        ),
        (
            "maximum full GUID",
            include_str!("fixtures/spec_060/expiry-full-guid-max.hex"),
            u64::MAX,
        ),
    ];

    for (label, literal, expected) in cases {
        let bytes = fixture(literal);
        assert_eq!(bytes.len(), 8, "{label} independent body length");
        let decoded = SmsgReferAFriendExpired::decode_body(&bytes).unwrap();
        assert_eq!(decoded.guid, Guid::new(expected), "{label} read");
        assert_eq!(decoded.encoded_body_len().unwrap(), 8, "{label} size");
        assert_eq!(decoded.encode_body().unwrap(), bytes, "{label} re-encoding");
        let separately_constructed = SmsgReferAFriendExpired {
            guid: Guid::new(expected),
        };
        assert_eq!(
            separately_constructed.encode_body().unwrap(),
            bytes,
            "{label} write"
        );
        assert_prefixes_fail(&bytes, SmsgReferAFriendExpired::decode_body);
        assert_trailing_byte_fails(&bytes, SmsgReferAFriendExpired::decode_body);
    }
}

#[test]
fn each_level_grant_direction_uses_its_own_packed_guid_codec() {
    let grant_cases: [(&str, &str, Guid, &str); 3] = [
        (
            "high-byte grant GUID",
            include_str!("fixtures/spec_060/grant-level-packed-guid.hex"),
            Guid::new(0xFEDC_BA98_7654_3210),
            include_str!("fixtures/spec_060/grant-level-packed-guid.hex"),
        ),
        (
            "zero grant GUID",
            include_str!("fixtures/spec_060/grant-level-zero.hex"),
            Guid::new(0),
            include_str!("fixtures/spec_060/grant-level-zero.hex"),
        ),
        (
            "maximum grant GUID",
            include_str!("fixtures/spec_060/grant-level-max.hex"),
            Guid::new(u64::MAX),
            include_str!("fixtures/spec_060/grant-level-max.hex"),
        ),
    ];
    check_packed_guid_fixtures(
        &grant_cases,
        CmsgGrantLevel::decode_body,
        |player| CmsgGrantLevel { player },
        |message| message.player,
        CmsgGrantLevel::encode_body,
        CmsgGrantLevel::encoded_body_len,
    );

    let proposal_cases: [(&str, &str, Guid, &str); 4] = [
        (
            "proposal asymmetric GUID",
            include_str!("fixtures/spec_060/propose-level-packed-guid.hex"),
            Guid::new(0x80FF_0000_0000_0001),
            include_str!("fixtures/spec_060/propose-level-packed-guid.hex"),
        ),
        (
            "zero proposal GUID",
            include_str!("fixtures/spec_060/propose-level-zero.hex"),
            Guid::new(0),
            include_str!("fixtures/spec_060/propose-level-zero.hex"),
        ),
        (
            "maximum proposal GUID",
            include_str!("fixtures/spec_060/propose-level-max.hex"),
            Guid::new(u64::MAX),
            include_str!("fixtures/spec_060/propose-level-max.hex"),
        ),
        (
            "noncanonical selected-zero proposal GUID",
            include_str!("fixtures/spec_060/propose-level-selected-zeros.hex"),
            Guid::new(0),
            "00",
        ),
    ];
    check_packed_guid_fixtures(
        &proposal_cases,
        SmsgProposeLevelGrant::decode_body,
        |player| SmsgProposeLevelGrant { player },
        |message| message.player,
        SmsgProposeLevelGrant::encode_body,
        SmsgProposeLevelGrant::encoded_body_len,
    );

    let accept_cases: [(&str, &str, Guid, &str); 3] = [
        (
            "acceptance asymmetric GUID",
            include_str!("fixtures/spec_060/accept-level-packed-guid.hex"),
            Guid::new(0x0001_2300_0045_0000),
            include_str!("fixtures/spec_060/accept-level-packed-guid.hex"),
        ),
        (
            "zero accept GUID",
            include_str!("fixtures/spec_060/accept-level-zero.hex"),
            Guid::new(0),
            include_str!("fixtures/spec_060/accept-level-zero.hex"),
        ),
        (
            "maximum accept GUID",
            include_str!("fixtures/spec_060/accept-level-max.hex"),
            Guid::new(u64::MAX),
            include_str!("fixtures/spec_060/accept-level-max.hex"),
        ),
    ];
    check_packed_guid_fixtures(
        &accept_cases,
        CmsgAcceptLevelGrant::decode_body,
        |guid| CmsgAcceptLevelGrant { guid },
        |message| message.guid,
        CmsgAcceptLevelGrant::encode_body,
        CmsgAcceptLevelGrant::encoded_body_len,
    );
}

#[test]
fn failure_result_catalog_uses_full_u32_and_independent_literal_bytes() {
    let cases: [(&str, &str, ReferAFriendFailureCode); 13] = [
        (
            "00",
            include_str!("fixtures/spec_060/result-00.hex"),
            ReferAFriendFailureCode::None,
        ),
        (
            "01",
            include_str!("fixtures/spec_060/result-01.hex"),
            ReferAFriendFailureCode::NotReferredBy,
        ),
        (
            "02",
            include_str!("fixtures/spec_060/result-02.hex"),
            ReferAFriendFailureCode::TargetTooHigh,
        ),
        (
            "03",
            include_str!("fixtures/spec_060/result-03.hex"),
            ReferAFriendFailureCode::InsufficientGrantableLevels,
        ),
        (
            "04",
            include_str!("fixtures/spec_060/result-04.hex"),
            ReferAFriendFailureCode::TooFar,
        ),
        (
            "05",
            include_str!("fixtures/spec_060/result-05.hex"),
            ReferAFriendFailureCode::DifferentFaction,
        ),
        (
            "06",
            include_str!("fixtures/spec_060/result-06.hex"),
            ReferAFriendFailureCode::NotNow,
        ),
        (
            "07",
            include_str!("fixtures/spec_060/result-07.hex"),
            ReferAFriendFailureCode::GrantLevelMax,
        ),
        (
            "08",
            include_str!("fixtures/spec_060/no-target.hex"),
            ReferAFriendFailureCode::NoTarget,
        ),
        (
            "0A",
            include_str!("fixtures/spec_060/result-0A.hex"),
            ReferAFriendFailureCode::SummonLevelMax,
        ),
        (
            "0B",
            include_str!("fixtures/spec_060/result-0B.hex"),
            ReferAFriendFailureCode::SummonCooldown,
        ),
        (
            "0C",
            include_str!("fixtures/spec_060/result-0C.hex"),
            ReferAFriendFailureCode::InsufficientExpansionLevel,
        ),
        (
            "0D",
            include_str!("fixtures/spec_060/result-0D.hex"),
            ReferAFriendFailureCode::SummonOffline,
        ),
    ];

    for (label, literal, expected) in cases {
        let bytes = fixture(literal);
        let decoded = SmsgReferAFriendFailure::decode_body(&bytes).unwrap();
        assert_eq!(decoded.result(), expected, "result {label} read");
        assert!(
            decoded.target_name().is_none(),
            "result {label} has no tail"
        );
        assert_eq!(expected.value(), u32::from_str_radix(label, 16).unwrap());
        assert_eq!(
            decoded.encoded_body_len().unwrap(),
            4,
            "result {label} length"
        );
        assert_eq!(
            decoded.encode_body().unwrap(),
            bytes,
            "result {label} write"
        );

        let constructed = SmsgReferAFriendFailure::try_new(expected, None).unwrap();
        assert_eq!(
            constructed.encode_body().unwrap(),
            bytes,
            "result {label} independent write"
        );
        assert_prefixes_fail(&bytes, SmsgReferAFriendFailure::decode_body);
        assert_trailing_byte_fails(&bytes, SmsgReferAFriendFailure::decode_body);
    }
}

#[expect(
    clippy::unwrap_used,
    reason = "accepted result-9 name fixture must decode and construct successfully"
)]
fn assert_result_nine_name_fixture(
    literal: &str,
    expected_name: &[u8],
    expected_body_len: usize,
    label: &str,
) {
    let bytes = fixture(literal);
    let decoded = SmsgReferAFriendFailure::decode_body(&bytes).unwrap();
    assert_eq!(
        decoded.result(),
        ReferAFriendFailureCode::NotInGroup,
        "{label}"
    );
    assert_eq!(
        decoded.target_name().unwrap().as_bytes(),
        expected_name,
        "{label} decoded name"
    );
    assert_eq!(bytes.len(), expected_body_len, "{label} fixture length");
    assert_eq!(
        decoded.encoded_body_len().unwrap(),
        expected_body_len,
        "{label} size"
    );
    assert_eq!(
        decoded.encode_body().unwrap(),
        bytes,
        "{label} decoded write"
    );

    let name = WireCString::try_from_bytes(expected_name).unwrap();
    let constructed =
        SmsgReferAFriendFailure::try_new(ReferAFriendFailureCode::NotInGroup, Some(name)).unwrap();
    assert_eq!(
        constructed.encoded_body_len().unwrap(),
        expected_body_len,
        "{label} constructed size"
    );
    assert_eq!(
        constructed.encode_body().unwrap(),
        bytes,
        "{label} independent write"
    );
    assert_prefixes_fail(&bytes, SmsgReferAFriendFailure::decode_body);
    assert_trailing_byte_fails(&bytes, SmsgReferAFriendFailure::decode_body);
}

#[test]
fn result_nine_preserves_raw_name_bytes_and_accepts_over_destination_capacity() {
    let cases: [(&str, &str, &[u8]); 3] = [
        (
            "ASCII target name",
            include_str!("fixtures/spec_060/not-in-group.hex"),
            b"Ada",
        ),
        (
            "empty target name",
            include_str!("fixtures/spec_060/not-in-group-empty-name.hex"),
            b"",
        ),
        (
            "non-UTF8 target name",
            include_str!("fixtures/spec_060/not-in-group-nonutf8.hex"),
            &[0x80, 0xFE],
        ),
    ];

    for (label, literal, expected_name) in cases {
        let bytes = fixture(literal);
        let decoded = SmsgReferAFriendFailure::decode_body(&bytes).unwrap();
        assert_eq!(
            decoded.result(),
            ReferAFriendFailureCode::NotInGroup,
            "{label} result"
        );
        assert_eq!(
            decoded.target_name().unwrap().as_bytes(),
            expected_name,
            "{label} bytes"
        );
        assert_eq!(decoded.encode_body().unwrap(), bytes, "{label} read/write");
        assert_eq!(
            decoded.encoded_body_len().unwrap(),
            bytes.len(),
            "{label} length"
        );

        let independent_name = WireCString::try_from_bytes(expected_name).unwrap();
        let constructed = SmsgReferAFriendFailure::try_new(
            ReferAFriendFailureCode::NotInGroup,
            Some(independent_name),
        )
        .unwrap();
        assert_eq!(
            constructed.encode_body().unwrap(),
            bytes,
            "{label} independent write"
        );
        assert_prefixes_fail(&bytes, SmsgReferAFriendFailure::decode_body);
        assert_trailing_byte_fails(&bytes, SmsgReferAFriendFailure::decode_body);
    }

    assert_result_nine_name_fixture(
        include_str!("fixtures/spec_060/not-in-group-name-47-content.hex"),
        &[b'A'; 47],
        52,
        "47 content bytes fit native destination",
    );
    assert_result_nine_name_fixture(
        include_str!(
            "fixtures/spec_060/not-in-group-name-48-content-over-destination-capacity.hex"
        ),
        &[b'A'; 48],
        53,
        "48 content bytes exceed native destination capacity",
    );

    let missing_terminator = fixture(include_str!(
        "fixtures/spec_060/not-in-group-name-missing-nul.hex"
    ));
    assert!(matches!(
        SmsgReferAFriendFailure::decode_body(&missing_terminator),
        Err(ReferralError::Primitive(PrimitiveError::Read(
            ReadError::MissingTerminator { offset: 4 }
        )))
    ));

    let trailing = fixture(include_str!("fixtures/spec_060/not-in-group-trailing.hex"));
    assert!(matches!(
        SmsgReferAFriendFailure::decode_body(&trailing),
        Err(ReferralError::Read(ReadError::TrailingBytes {
            offset: 8,
            remaining: 1
        }))
    ));
}

#[test]
fn referral_failure_0x109_full_width_unknown_code_regression() {
    let cases: [(&str, u32); 3] = [
        (include_str!("fixtures/spec_060/unsupported-0e.hex"), 14),
        (include_str!("fixtures/spec_060/high-result.hex"), 0x109),
        (
            include_str!("fixtures/spec_060/unsupported-u32-max.hex"),
            u32::MAX,
        ),
    ];
    for (literal, expected) in cases {
        let bytes = fixture(literal);
        assert!(matches!(
            SmsgReferAFriendFailure::decode_body(&bytes),
            Err(ReferralError::UnsupportedFailureCode { value }) if value == expected
        ));
    }
}

#[test]
fn failure_constructor_protects_result_name_coupling_without_name_capacity_policy() {
    let name = WireCString::try_from_bytes(b"Ada").unwrap();
    assert!(matches!(
        SmsgReferAFriendFailure::try_new(ReferAFriendFailureCode::NotInGroup, None),
        Err(ReferralError::TargetNamePresenceMismatch {
            result: ReferAFriendFailureCode::NotInGroup,
            required: true,
            present: false
        })
    ));
    assert!(matches!(
        SmsgReferAFriendFailure::try_new(ReferAFriendFailureCode::NoTarget, Some(name)),
        Err(ReferralError::TargetNamePresenceMismatch {
            result: ReferAFriendFailureCode::NoTarget,
            required: false,
            present: true
        })
    ));

    let over_destination_capacity = WireCString::try_from_bytes(&[b'A'; 48]).unwrap();
    let constructed = SmsgReferAFriendFailure::try_new(
        ReferAFriendFailureCode::NotInGroup,
        Some(over_destination_capacity),
    )
    .unwrap();
    assert_eq!(constructed.encoded_body_len().unwrap(), 53);
    assert_eq!(
        constructed.encode_body().unwrap(),
        fixture(include_str!(
            "fixtures/spec_060/not-in-group-name-48-content-over-destination-capacity.hex"
        ))
    );
}

#[test]
fn referral_opcodes_match_catalog_directions_and_codec_status() {
    let client_opcodes: [(u32, u16); 2] = [
        (CmsgGrantLevel::OPCODE, 0x040D),
        (CmsgAcceptLevelGrant::OPCODE, 0x0420),
    ];
    let server_opcodes: [(u16, u32); 3] = [
        (SmsgReferAFriendExpired::OPCODE, 0x001E),
        (SmsgProposeLevelGrant::OPCODE, 0x041F),
        (SmsgReferAFriendFailure::OPCODE, 0x0421),
    ];
    assert_eq!(client_opcodes, [(0x040D, 0x040D), (0x0420, 0x0420)]);
    assert_eq!(
        server_opcodes,
        [(0x001E, 0x001E), (0x041F, 0x041F), (0x0421, 0x0421)]
    );

    for (opcode, server_width_value) in client_opcodes {
        let info = opcode_info(opcode).unwrap();
        assert_eq!(info.codec_status(), CodecStatus::Implemented);
        assert_eq!(
            info.direction().client_to_server(),
            DirectionClaim::Catalogued
        );
        assert_eq!(
            resolve_client_opcode(ClientOpcode::new(opcode)).unwrap(),
            info
        );
        assert!(matches!(
            resolve_server_opcode(ServerOpcode::new(server_width_value)),
            Err(OpcodeError::WrongDirection {
                direction: PacketDirection::ServerToClient,
                ..
            })
        ));
    }
    for (opcode, client_width_value) in server_opcodes {
        let info = opcode_info(u32::from(opcode)).unwrap();
        assert_eq!(info.codec_status(), CodecStatus::Implemented);
        assert_eq!(
            info.direction().server_to_client(),
            DirectionClaim::Catalogued
        );
        assert_eq!(
            resolve_server_opcode(ServerOpcode::new(opcode)).unwrap(),
            info
        );
        assert!(matches!(
            resolve_client_opcode(ClientOpcode::new(client_width_value)),
            Err(OpcodeError::WrongDirection {
                direction: PacketDirection::ClientToServer,
                ..
            })
        ));
    }

    for (opcode, expected_name) in [
        (0x040B_u16, "CMSG_SET_GUILD_BANK_TEXT"),
        (0x040F, "MSG_GM_CHANGE_ARENA_RATING"),
    ] {
        let info = opcode_info(u32::from(opcode)).unwrap();
        assert_eq!(info.canonical_name(), expected_name);
    }

    for opcode in [0x040C_u16, 0x040E_u16] {
        assert_eq!(opcode_info(u32::from(opcode)), None);
        assert!(matches!(
            resolve_client_opcode(ClientOpcode::new(u32::from(opcode))),
            Err(OpcodeError::UnknownOpcode {
                opcode: OpcodeValue::Client(raw),
                direction: PacketDirection::ClientToServer,
            }) if raw.value() == u32::from(opcode)
        ));
        assert!(matches!(
            resolve_server_opcode(ServerOpcode::new(opcode)),
            Err(OpcodeError::UnknownOpcode {
                opcode: OpcodeValue::Server(raw),
                direction: PacketDirection::ServerToClient,
            }) if raw.value() == opcode
        ));
    }
}

proptest! {
    #[test]
    fn arbitrary_inputs_validate_successful_referral_decodes(bytes in proptest::collection::vec(any::<u8>(), 0..=256)) {
        if let Ok(message) = SmsgReferAFriendExpired::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(message.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgReferAFriendExpired::decode_body(&encoded).unwrap(), message);
        }
        if let Ok(message) = CmsgGrantLevel::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(message.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(CmsgGrantLevel::decode_body(&encoded).unwrap(), message);
        }
        if let Ok(message) = SmsgProposeLevelGrant::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(message.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgProposeLevelGrant::decode_body(&encoded).unwrap(), message);
        }
        if let Ok(message) = CmsgAcceptLevelGrant::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(message.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(CmsgAcceptLevelGrant::decode_body(&encoded).unwrap(), message);
        }
        if let Ok(message) = SmsgReferAFriendFailure::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(message.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgReferAFriendFailure::decode_body(&encoded).unwrap(), message);
        }
    }

    #[test]
    fn arbitrary_guid_values_round_trip_through_each_admitted_layout(value in any::<u64>()) {
        let guid = Guid::new(value);
        let expired = SmsgReferAFriendExpired { guid };
        prop_assert_eq!(SmsgReferAFriendExpired::decode_body(&expired.encode_body().unwrap()).unwrap().guid, guid);

        let grant = CmsgGrantLevel { player: guid };
        prop_assert_eq!(CmsgGrantLevel::decode_body(&grant.encode_body().unwrap()).unwrap().player, guid);

        let proposal = SmsgProposeLevelGrant { player: guid };
        prop_assert_eq!(SmsgProposeLevelGrant::decode_body(&proposal.encode_body().unwrap()).unwrap().player, guid);

        let accept = CmsgAcceptLevelGrant { guid };
        prop_assert_eq!(CmsgAcceptLevelGrant::decode_body(&accept.encode_body().unwrap()).unwrap().guid, guid);
    }

    #[test]
    fn result_nine_raw_names_round_trip_without_text_assumptions(bytes in proptest::collection::vec(1_u8..=u8::MAX, 0..=128)) {
        let name = WireCString::try_from_bytes(&bytes).unwrap();
        let message = SmsgReferAFriendFailure::try_new(ReferAFriendFailureCode::NotInGroup, Some(name)).unwrap();
        let encoded = message.encode_body().unwrap();
        let decoded = SmsgReferAFriendFailure::decode_body(&encoded).unwrap();
        prop_assert_eq!(decoded.target_name().unwrap().as_bytes(), bytes.as_slice());
        prop_assert_eq!(decoded.encoded_body_len().unwrap(), encoded.len());
    }
}
