//! SPEC-068 dispatch coverage for admitted SPEC-023 taxi and mount bodies.

use proptest::prelude::*;
use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::world::envelope::{
    ServerDecodeContext, ServerWorldPayload, SmsgMultiplePackets, WorldDecodeLimits,
};
use wrath_protocol::world::framing::{
    ClientWorldMessage, ServerWorldMessage, decode_client_body, decode_server_body,
};
use wrath_protocol::world::messages::liveness::SmsgLogoutComplete;
use wrath_protocol::world::opcode::{ClientOpcode, ServerOpcode};

#[expect(
    clippy::expect_used,
    reason = "checked-in independent SPEC-023 TSV literals are valid"
)]
fn fixture(id: &str) -> Vec<u8> {
    let (_, bytes) = include_str!("fixtures/spec_023/bodies.tsv")
        .lines()
        .filter_map(|line| line.split_once('|'))
        .find(|(fixture_id, _)| *fixture_id == id)
        .expect("fixture ID exists in independent SPEC-023 dossier");
    bytes
        .split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture octet is hexadecimal"))
        .collect()
}

#[test]
fn all_eight_client_taxi_and_mount_directions_route_owner_fixtures() {
    let cases = [
        (0x0171, "S023-0171-CS-EMPTY"),
        (0x01AA, "S023-01AA-CS-FULL"),
        (0x01AC, "S023-01AC-CS-FULL"),
        (0x01AD, "S023-01AD-CS-SINGLE"),
        (0x0312, "S023-0312-CS-THREE"),
        (0x0312, "S023-0312-CS-ZERO"),
        (0x0375, "S023-0375-CS-EMPTY"),
        (0x0389, "S023-0389-CS-RAW"),
        (0x0493, "S023-0493-CS-FULL"),
    ];
    let limits = WorldDecodeLimits::new(usize::MAX);

    for (raw_opcode, fixture_id) in cases {
        let body = fixture(fixture_id);
        let opcode = ClientOpcode::new(raw_opcode);
        let decoded = decode_client_body(opcode, &body, &limits)
            .expect("SPEC-023 client body routes through canonical owner codec");
        assert_eq!(decoded.opcode(), opcode, "{fixture_id}");
        match raw_opcode {
            0x0171 => assert!(matches!(
                decoded,
                ClientWorldMessage::MountSpecialAnimation(_)
            )),
            0x01AA => assert!(matches!(
                decoded,
                ClientWorldMessage::TaxiNodeStatusQuery(_)
            )),
            0x01AC => assert!(matches!(
                decoded,
                ClientWorldMessage::TaxiAvailableNodesQuery(_)
            )),
            0x01AD => assert!(matches!(decoded, ClientWorldMessage::ActivateTaxi(_))),
            0x0312 => assert!(matches!(
                decoded,
                ClientWorldMessage::ActivateTaxiExpress(_)
            )),
            0x0375 => assert!(matches!(decoded, ClientWorldMessage::CancelMountAura(_))),
            0x0389 => assert!(matches!(
                decoded,
                ClientWorldMessage::SetTaxiBenchmarkMode(_)
            )),
            0x0493 => assert!(matches!(decoded, ClientWorldMessage::EnableTaxi(_))),
            _ => panic!("fixture opcode is an admitted SPEC-023 client direction"),
        }
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed taxi/mount request encodes"),
            body,
            "{fixture_id}"
        );
    }
}

#[test]
fn all_eight_server_taxi_and_mount_directions_preserve_compound_siblings() {
    let cases = [
        (0x016E, "S023-016E-SC-RAW"),
        (0x016F, "S023-016F-SC-RAW"),
        (0x0172, "S023-0172-SC-FULL"),
        (0x01A9, "S023-01A9-SC-MENU"),
        (0x01A9, "S023-01A9-SC-ZERO"),
        (0x01AB, "S023-01AB-SC-RAW"),
        (0x01AE, "S023-01AE-SC-RAW"),
        (0x01AF, "S023-01AF-SC-EMPTY"),
        (0x03AC, "S023-03AC-SC-SPARSE"),
        (0x03AC, "S023-03AC-SC-ZERO"),
        (0x03AC, "S023-03AC-SC-FULL"),
    ];
    let limits = WorldDecodeLimits::new(usize::MAX);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };

    for (raw_opcode, fixture_id) in cases {
        let body = fixture(fixture_id);
        let opcode = ServerOpcode::new(raw_opcode);
        let decoded = decode_server_body(opcode, &body, &limits, &context)
            .expect("SPEC-023 server body routes through canonical owner codec");
        assert_eq!(decoded.opcode(), opcode, "{fixture_id}");
        let ServerWorldMessage::Payload(payload) = &decoded else {
            panic!("SPEC-023 body decodes as typed server payload");
        };
        match raw_opcode {
            0x016E => assert!(matches!(payload, ServerWorldPayload::SmsgMountResult(_))),
            0x016F => assert!(matches!(payload, ServerWorldPayload::SmsgDismountResult(_))),
            0x0172 => assert!(matches!(
                payload,
                ServerWorldPayload::SmsgMountSpecialAnimation(_)
            )),
            0x01A9 => assert!(matches!(payload, ServerWorldPayload::SmsgShowTaxiNodes(_))),
            0x01AB => assert!(matches!(payload, ServerWorldPayload::SmsgTaxiNodeStatus(_))),
            0x01AE => assert!(matches!(
                payload,
                ServerWorldPayload::SmsgActivateTaxiReply(_)
            )),
            0x01AF => assert!(matches!(payload, ServerWorldPayload::SmsgNewTaxiPath(_))),
            0x03AC => assert!(matches!(payload, ServerWorldPayload::SmsgDismount(_))),
            _ => panic!("fixture opcode is an admitted SPEC-023 server direction"),
        }
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed taxi/mount notification encodes"),
            body,
            "{fixture_id}"
        );

        let mut compound_body = Vec::with_capacity(body.len().saturating_add(4));
        compound_body.extend_from_slice(&raw_opcode.to_le_bytes());
        compound_body.extend_from_slice(&body);
        compound_body.extend_from_slice(&SmsgLogoutComplete::OPCODE.to_le_bytes());
        let compound = SmsgMultiplePackets::decode_body(&compound_body)
            .expect("taxi/mount body parser stops before logout sibling");
        let sequence = compound.sequence(0).expect("compound root sequence exists");
        assert_eq!(sequence.len(), 2, "{fixture_id}");
        assert!(matches!(
            sequence.get(1),
            Some(ServerWorldPayload::SmsgLogoutComplete(_))
        ));
    }
}

proptest! {
    #[test]
    fn arbitrary_spec023_taxi_and_mount_dispatch_bodies_never_panic(body in proptest::collection::vec(any::<u8>(), 0..512)) {
        let limits = WorldDecodeLimits::new(usize::MAX);
        for opcode in [0x0171, 0x01AA, 0x01AC, 0x01AD, 0x0312, 0x0375, 0x0389, 0x0493] {
            let _result = decode_client_body(ClientOpcode::new(opcode), &body, &limits);
        }
        let context = ServerDecodeContext {
            expected_addon_counts: &[],
            kick_reason_contexts: &[],
        };
        for opcode in [0x016E, 0x016F, 0x0172, 0x01A9, 0x01AB, 0x01AE, 0x01AF, 0x03AC] {
            let _result = decode_server_body(ServerOpcode::new(opcode), &body, &limits, &context);
        }
    }
}
