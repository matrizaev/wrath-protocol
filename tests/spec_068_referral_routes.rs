//! SPEC-068 typed dispatch coverage for admitted SPEC-060 referral messages.

use proptest::prelude::*;
use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::world::envelope::{ServerWorldPayload, SmsgMultiplePackets};
use wrath_protocol::world::framing::{
    ClientWorldMessage, ServerDecodeContext, ServerWorldMessage, WorldDecodeLimits,
    decode_client_body, decode_server_body,
};
use wrath_protocol::world::messages::liveness::SmsgLogoutComplete;
use wrath_protocol::world::opcode::{ClientOpcode, ServerOpcode};

struct ClientFixture {
    opcode: u32,
    name: &'static str,
    bytes: &'static str,
}

const CLIENT_FIXTURES: &[ClientFixture] = &[
    ClientFixture {
        opcode: 0x040D,
        name: "grant-level-packed-guid",
        bytes: include_str!("fixtures/spec_060/grant-level-packed-guid.hex"),
    },
    ClientFixture {
        opcode: 0x040D,
        name: "grant-level-zero",
        bytes: include_str!("fixtures/spec_060/grant-level-zero.hex"),
    },
    ClientFixture {
        opcode: 0x040D,
        name: "grant-level-max",
        bytes: include_str!("fixtures/spec_060/grant-level-max.hex"),
    },
    ClientFixture {
        opcode: 0x0420,
        name: "accept-level-packed-guid",
        bytes: include_str!("fixtures/spec_060/accept-level-packed-guid.hex"),
    },
    ClientFixture {
        opcode: 0x0420,
        name: "accept-level-zero",
        bytes: include_str!("fixtures/spec_060/accept-level-zero.hex"),
    },
    ClientFixture {
        opcode: 0x0420,
        name: "accept-level-max",
        bytes: include_str!("fixtures/spec_060/accept-level-max.hex"),
    },
];

struct ServerFixture {
    opcode: u16,
    name: &'static str,
    bytes: &'static str,
    canonical_bytes: Option<&'static str>,
}

const SERVER_FIXTURES: &[ServerFixture] = &[
    ServerFixture {
        opcode: 0x001E,
        name: "expiry-full-guid",
        bytes: include_str!("fixtures/spec_060/expiry-full-guid.hex"),
        canonical_bytes: None,
    },
    ServerFixture {
        opcode: 0x001E,
        name: "expiry-full-guid-zero",
        bytes: include_str!("fixtures/spec_060/expiry-full-guid-zero.hex"),
        canonical_bytes: None,
    },
    ServerFixture {
        opcode: 0x001E,
        name: "expiry-full-guid-max",
        bytes: include_str!("fixtures/spec_060/expiry-full-guid-max.hex"),
        canonical_bytes: None,
    },
    ServerFixture {
        opcode: 0x041F,
        name: "propose-level-packed-guid",
        bytes: include_str!("fixtures/spec_060/propose-level-packed-guid.hex"),
        canonical_bytes: None,
    },
    ServerFixture {
        opcode: 0x041F,
        name: "propose-level-zero",
        bytes: include_str!("fixtures/spec_060/propose-level-zero.hex"),
        canonical_bytes: None,
    },
    ServerFixture {
        opcode: 0x041F,
        name: "propose-level-max",
        bytes: include_str!("fixtures/spec_060/propose-level-max.hex"),
        canonical_bytes: None,
    },
    ServerFixture {
        opcode: 0x041F,
        name: "propose-level-selected-zeros",
        bytes: include_str!("fixtures/spec_060/propose-level-selected-zeros.hex"),
        canonical_bytes: Some("00"),
    },
    ServerFixture {
        opcode: 0x0421,
        name: "result-00",
        bytes: include_str!("fixtures/spec_060/result-00.hex"),
        canonical_bytes: None,
    },
    ServerFixture {
        opcode: 0x0421,
        name: "result-01",
        bytes: include_str!("fixtures/spec_060/result-01.hex"),
        canonical_bytes: None,
    },
    ServerFixture {
        opcode: 0x0421,
        name: "result-02",
        bytes: include_str!("fixtures/spec_060/result-02.hex"),
        canonical_bytes: None,
    },
    ServerFixture {
        opcode: 0x0421,
        name: "result-03",
        bytes: include_str!("fixtures/spec_060/result-03.hex"),
        canonical_bytes: None,
    },
    ServerFixture {
        opcode: 0x0421,
        name: "result-04",
        bytes: include_str!("fixtures/spec_060/result-04.hex"),
        canonical_bytes: None,
    },
    ServerFixture {
        opcode: 0x0421,
        name: "result-05",
        bytes: include_str!("fixtures/spec_060/result-05.hex"),
        canonical_bytes: None,
    },
    ServerFixture {
        opcode: 0x0421,
        name: "result-06",
        bytes: include_str!("fixtures/spec_060/result-06.hex"),
        canonical_bytes: None,
    },
    ServerFixture {
        opcode: 0x0421,
        name: "result-07",
        bytes: include_str!("fixtures/spec_060/result-07.hex"),
        canonical_bytes: None,
    },
    ServerFixture {
        opcode: 0x0421,
        name: "no-target",
        bytes: include_str!("fixtures/spec_060/no-target.hex"),
        canonical_bytes: None,
    },
    ServerFixture {
        opcode: 0x0421,
        name: "not-in-group",
        bytes: include_str!("fixtures/spec_060/not-in-group.hex"),
        canonical_bytes: None,
    },
    ServerFixture {
        opcode: 0x0421,
        name: "result-0A",
        bytes: include_str!("fixtures/spec_060/result-0A.hex"),
        canonical_bytes: None,
    },
    ServerFixture {
        opcode: 0x0421,
        name: "result-0B",
        bytes: include_str!("fixtures/spec_060/result-0B.hex"),
        canonical_bytes: None,
    },
    ServerFixture {
        opcode: 0x0421,
        name: "result-0C",
        bytes: include_str!("fixtures/spec_060/result-0C.hex"),
        canonical_bytes: None,
    },
    ServerFixture {
        opcode: 0x0421,
        name: "result-0D",
        bytes: include_str!("fixtures/spec_060/result-0D.hex"),
        canonical_bytes: None,
    },
    ServerFixture {
        opcode: 0x0421,
        name: "not-in-group-empty-name",
        bytes: include_str!("fixtures/spec_060/not-in-group-empty-name.hex"),
        canonical_bytes: None,
    },
    ServerFixture {
        opcode: 0x0421,
        name: "not-in-group-nonutf8",
        bytes: include_str!("fixtures/spec_060/not-in-group-nonutf8.hex"),
        canonical_bytes: None,
    },
    ServerFixture {
        opcode: 0x0421,
        name: "not-in-group-name-47-content",
        bytes: include_str!("fixtures/spec_060/not-in-group-name-47-content.hex"),
        canonical_bytes: None,
    },
    ServerFixture {
        opcode: 0x0421,
        name: "not-in-group-name-48-content-over-destination-capacity",
        bytes: include_str!(
            "fixtures/spec_060/not-in-group-name-48-content-over-destination-capacity.hex"
        ),
        canonical_bytes: None,
    },
];

#[expect(
    clippy::expect_used,
    reason = "checked-in independent hexadecimal fixture literals are valid"
)]
fn fixture_bytes(text: &str) -> Vec<u8> {
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture octet is hexadecimal"))
        .collect()
}

fn client_variant_matches(opcode: u32, message: &ClientWorldMessage) -> bool {
    match opcode {
        0x040D => matches!(message, ClientWorldMessage::GrantLevel(_)),
        0x0420 => matches!(message, ClientWorldMessage::AcceptLevelGrant(_)),
        _ => false,
    }
}

fn server_variant_matches(opcode: u16, payload: &ServerWorldPayload) -> bool {
    match opcode {
        0x001E => matches!(payload, ServerWorldPayload::SmsgReferAFriendExpired(_)),
        0x041F => matches!(payload, ServerWorldPayload::SmsgProposeLevelGrant(_)),
        0x0421 => matches!(payload, ServerWorldPayload::SmsgReferAFriendFailure(_)),
        _ => false,
    }
}

#[test]
fn admitted_referral_client_directions_route_owner_fixtures() {
    let limits = WorldDecodeLimits::new(usize::MAX);
    for case in CLIENT_FIXTURES {
        let opcode = ClientOpcode::new(case.opcode);
        let body = fixture_bytes(case.bytes);
        let decoded = decode_client_body(opcode, &body, &limits)
            .expect("SPEC-060 client fixture decodes through canonical owner");
        assert!(
            client_variant_matches(case.opcode, &decoded),
            "{}",
            case.name
        );
        assert_eq!(decoded.opcode(), opcode, "{}", case.name);
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed SPEC-060 client body encodes"),
            body,
            "{}",
            case.name
        );
    }
}

#[test]
fn admitted_referral_server_directions_route_fixtures_and_compound_siblings() {
    let limits = WorldDecodeLimits::new(usize::MAX);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };
    for case in SERVER_FIXTURES {
        let opcode = ServerOpcode::new(case.opcode);
        let body = fixture_bytes(case.bytes);
        let decoded = decode_server_body(opcode, &body, &limits, &context)
            .expect("SPEC-060 server fixture decodes through canonical owner");
        assert_eq!(decoded.opcode(), opcode, "{}", case.name);
        let ServerWorldMessage::Payload(payload) = &decoded else {
            panic!("SPEC-060 leaf fixture decodes as one typed payload");
        };
        assert!(
            server_variant_matches(case.opcode, payload),
            "{}",
            case.name
        );
        let expected_encoding = case
            .canonical_bytes
            .map_or_else(|| body.clone(), fixture_bytes);
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed SPEC-060 server body encodes"),
            expected_encoding,
            "{}",
            case.name
        );

        let mut compound_body = Vec::with_capacity(body.len().saturating_add(4));
        compound_body.extend_from_slice(&case.opcode.to_le_bytes());
        compound_body.extend_from_slice(&body);
        compound_body.extend_from_slice(&SmsgLogoutComplete::OPCODE.to_le_bytes());
        let compound = SmsgMultiplePackets::decode_body(&compound_body)
            .expect("referral owner parser stops before following compound sibling");
        let sequence = compound.sequence(0).expect("compound root sequence exists");
        assert_eq!(sequence.len(), 2, "{}", case.name);
        assert!(
            server_variant_matches(
                case.opcode,
                sequence.first().expect("referral child exists")
            ),
            "{}",
            case.name
        );
        assert!(matches!(
            sequence.get(1),
            Some(ServerWorldPayload::SmsgLogoutComplete(_))
        ));
    }
}

proptest! {
    #[test]
    fn arbitrary_referral_client_bodies_never_panic(body in proptest::collection::vec(any::<u8>(), 0..256)) {
        let limits = WorldDecodeLimits::new(usize::MAX);
        for opcode in [0x040D, 0x0420] {
            let _result = decode_client_body(ClientOpcode::new(opcode), &body, &limits);
        }
    }

    #[test]
    fn arbitrary_referral_server_bodies_never_panic(body in proptest::collection::vec(any::<u8>(), 0..256)) {
        let limits = WorldDecodeLimits::new(usize::MAX);
        let context = ServerDecodeContext {
            expected_addon_counts: &[],
            kick_reason_contexts: &[],
        };
        for opcode in [0x001E, 0x041F, 0x0421] {
            let _result = decode_server_body(ServerOpcode::new(opcode), &body, &limits, &context);
        }
    }
}
