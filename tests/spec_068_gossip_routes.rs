//! SPEC-068 dispatch coverage for admitted SPEC-041 gossip codecs.

use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::world::envelope::{
    ServerDecodeContext, ServerWorldPayload, SmsgMultiplePackets,
};
use wrath_protocol::world::framing::{
    ClientWorldMessage, ServerWorldMessage, WorldDecodeLimits, decode_client_body,
    decode_server_body,
};
use wrath_protocol::world::messages::gossip::{
    CmsgGossipHello, CmsgGossipSelectOption, SmsgGossipComplete, SmsgGossipMessage, SmsgGossipPoi,
    SmsgNpcTextUpdate,
};
use wrath_protocol::world::messages::liveness::SmsgLogoutComplete;
use wrath_protocol::world::opcode::{ClientOpcode, ServerOpcode};

#[expect(
    clippy::unwrap_used,
    reason = "checked-in fixture literals contain valid hexadecimal octets"
)]
fn fixture(text: &str) -> Vec<u8> {
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).unwrap())
        .collect()
}

fn context() -> ServerDecodeContext<'static> {
    ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    }
}

fn server_variant_matches(opcode: ServerOpcode, message: &ServerWorldMessage) -> bool {
    let ServerWorldMessage::Payload(payload) = message else {
        return false;
    };
    match opcode.value() {
        SmsgGossipMessage::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgGossipMessage(_))
        }
        SmsgGossipComplete::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgGossipComplete(_))
        }
        SmsgNpcTextUpdate::OPCODE => {
            matches!(payload, ServerWorldPayload::SmsgNpcTextUpdate(_))
        }
        SmsgGossipPoi::OPCODE => matches!(payload, ServerWorldPayload::SmsgGossipPoi(_)),
        _ => false,
    }
}

fn with_logout_sibling(opcode: ServerOpcode, body: &[u8]) -> Vec<u8> {
    let mut compound = Vec::new();
    compound.extend_from_slice(&opcode.value().to_le_bytes());
    compound.extend_from_slice(body);
    compound.extend_from_slice(&SmsgLogoutComplete::OPCODE.to_le_bytes());
    compound
}

#[test]
fn client_gossip_requests_route_through_canonical_owner_codecs() {
    let cases = [
        (
            CmsgGossipHello::OPCODE,
            include_str!("fixtures/spec_041/gossip-hello-guid.hex"),
        ),
        (
            CmsgGossipSelectOption::OPCODE,
            include_str!("fixtures/spec_041/gossip-select-option-empty.hex"),
        ),
        (
            CmsgGossipSelectOption::OPCODE,
            include_str!("fixtures/spec_041/gossip-select-option-code.hex"),
        ),
        (
            CmsgGossipSelectOption::OPCODE,
            include_str!("fixtures/spec_041/gossip-select-option-empty-code.hex"),
        ),
    ];
    let limits = WorldDecodeLimits::new(4096);
    for (raw_opcode, text) in cases {
        let opcode = ClientOpcode::new(raw_opcode);
        let body = fixture(text);
        let decoded = decode_client_body(opcode, &body, &limits)
            .expect("admitted gossip client request routes");
        assert_eq!(decoded.opcode(), opcode);
        let variant_matches = match opcode.value() {
            CmsgGossipHello::OPCODE => matches!(&decoded, ClientWorldMessage::GossipHello(_)),
            CmsgGossipSelectOption::OPCODE => {
                matches!(&decoded, ClientWorldMessage::GossipSelectOption(_))
            }
            _ => false,
        };
        assert!(variant_matches, "typed gossip client dispatch variant");
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed gossip request encodes"),
            body
        );
    }
}

#[test]
fn server_gossip_replies_route_and_leave_compound_siblings() {
    let cases = [
        (
            SmsgGossipMessage::OPCODE,
            include_str!("fixtures/spec_041/gossip-message-mixed.hex"),
        ),
        (
            SmsgGossipComplete::OPCODE,
            include_str!("fixtures/spec_041/gossip-complete-empty.hex"),
        ),
        (
            SmsgNpcTextUpdate::OPCODE,
            include_str!("fixtures/spec_041/npc-text-update-eight.hex"),
        ),
        (
            SmsgGossipPoi::OPCODE,
            include_str!("fixtures/spec_041/gossip-poi-asymmetric.hex"),
        ),
    ];
    let limits = WorldDecodeLimits::new(4096);
    let decode_context = context();
    for (raw_opcode, text) in cases {
        let opcode = ServerOpcode::new(raw_opcode);
        let body = fixture(text);
        let decoded = decode_server_body(opcode, &body, &limits, &decode_context)
            .expect("admitted gossip server reply routes");
        assert_eq!(decoded.opcode(), opcode);
        assert!(server_variant_matches(opcode, &decoded));
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed gossip server reply encodes"),
            body
        );

        let compound_body = with_logout_sibling(opcode, &body);
        let compound =
            SmsgMultiplePackets::decode_body_with_context(&compound_body, &limits, &decode_context)
                .expect("gossip server reply preserves logout sibling boundary");
        let children = compound.sequence(0).expect("root sequence exists");
        assert_eq!(children.len(), 2);
        assert_eq!(
            children.first().expect("gossip child exists").opcode(),
            opcode
        );
        assert_eq!(
            children.get(1).expect("logout sibling exists"),
            &ServerWorldPayload::SmsgLogoutComplete(SmsgLogoutComplete)
        );
    }
}
