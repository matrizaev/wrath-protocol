//! SPEC-068 typed dispatch coverage for SPEC-048 petition and tabard messages.

use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::world::envelope::{ServerWorldPayload, SmsgMultiplePackets};
use wrath_protocol::world::framing::{
    ClientWorldMessage, ServerDecodeContext, ServerWorldMessage, WorldDecodeLimits,
    decode_client_body, decode_server_body,
};
use wrath_protocol::world::messages::liveness::SmsgLogoutComplete;
use wrath_protocol::world::opcode::{ClientOpcode, ServerOpcode};

const CLIENT_FIXTURES: [(u32, &str, &str); 13] = [
    (
        0x01BB,
        "CMSG_PETITION_SHOWLIST",
        include_str!("fixtures/spec_048/cmsg-showlist.hex"),
    ),
    (
        0x01BD,
        "CMSG_PETITION_BUY full record",
        include_str!("fixtures/spec_048/cmsg-petition-buy.hex"),
    ),
    (
        0x01BD,
        "CMSG_PETITION_BUY minimum record",
        include_str!("fixtures/spec_048/cmsg-petition-buy-empty-record.hex"),
    ),
    (
        0x01BE,
        "CMSG_PETITION_SHOW_SIGNATURES",
        include_str!("fixtures/spec_048/cmsg-show-signatures.hex"),
    ),
    (
        0x01C0,
        "CMSG_PETITION_SIGN",
        include_str!("fixtures/spec_048/cmsg-petition-sign.hex"),
    ),
    (
        0x01C2,
        "MSG_PETITION_DECLINE C→S",
        include_str!("fixtures/spec_048/msg-petition-decline.hex"),
    ),
    (
        0x01C3,
        "CMSG_OFFER_PETITION",
        include_str!("fixtures/spec_048/cmsg-offer-petition.hex"),
    ),
    (
        0x01C4,
        "CMSG_TURN_IN_PETITION GUID only",
        include_str!("fixtures/spec_048/cmsg-turn-in-guild.hex"),
    ),
    (
        0x01C4,
        "CMSG_TURN_IN_PETITION emblem words",
        include_str!("fixtures/spec_048/cmsg-turn-in-emblem.hex"),
    ),
    (
        0x01C4,
        "CMSG_TURN_IN_PETITION sentinel words",
        include_str!("fixtures/spec_048/cmsg-turn-in-sentinel.hex"),
    ),
    (
        0x01C6,
        "CMSG_PETITION_QUERY",
        include_str!("fixtures/spec_048/cmsg-petition-query.hex"),
    ),
    (
        0x01F2,
        "MSG_TABARDVENDOR_ACTIVATE C→S",
        include_str!("fixtures/spec_048/msg-tabard-activate.hex"),
    ),
    (
        0x02C1,
        "MSG_PETITION_RENAME C→S",
        include_str!("fixtures/spec_048/msg-petition-rename.hex"),
    ),
];

const SERVER_FIXTURES: [(u16, &str, &str); 15] = [
    (
        0x01BC,
        "SMSG_PETITION_SHOWLIST empty",
        include_str!("fixtures/spec_048/smsg-showlist-empty.hex"),
    ),
    (
        0x01BC,
        "SMSG_PETITION_SHOWLIST two entries",
        include_str!("fixtures/spec_048/smsg-showlist-two.hex"),
    ),
    (
        0x01BC,
        "SMSG_PETITION_SHOWLIST maximum safe count",
        include_str!("fixtures/spec_048/smsg-showlist-maximum-10.hex"),
    ),
    (
        0x01BF,
        "SMSG_PETITION_SHOW_SIGNATURES empty",
        include_str!("fixtures/spec_048/smsg-signatures-empty.hex"),
    ),
    (
        0x01BF,
        "SMSG_PETITION_SHOW_SIGNATURES two signatures",
        include_str!("fixtures/spec_048/smsg-signatures-two.hex"),
    ),
    (
        0x01BF,
        "SMSG_PETITION_SHOW_SIGNATURES maximum count",
        include_str!("fixtures/spec_048/smsg-signatures-maximum-255.hex"),
    ),
    (
        0x01C1,
        "SMSG_PETITION_SIGN_RESULTS",
        include_str!("fixtures/spec_048/smsg-sign-results.hex"),
    ),
    (
        0x01C2,
        "MSG_PETITION_DECLINE S→C",
        include_str!("fixtures/spec_048/msg-petition-decline.hex"),
    ),
    (
        0x01C5,
        "SMSG_TURN_IN_PETITION_RESULTS",
        include_str!("fixtures/spec_048/smsg-turn-in-results.hex"),
    ),
    (
        0x01C7,
        "SMSG_PETITION_QUERY_RESPONSE populated choices",
        include_str!("fixtures/spec_048/smsg-petition-query-response.hex"),
    ),
    (
        0x01C7,
        "SMSG_PETITION_QUERY_RESPONSE minimum record",
        include_str!("fixtures/spec_048/smsg-petition-query-response-empty-record.hex"),
    ),
    (
        0x01C7,
        "SMSG_PETITION_QUERY_RESPONSE maximum strings",
        include_str!("fixtures/spec_048/smsg-petition-query-response-max-strings.hex"),
    ),
    (
        0x01F2,
        "MSG_TABARDVENDOR_ACTIVATE S→C",
        include_str!("fixtures/spec_048/msg-tabard-activate.hex"),
    ),
    (
        0x02C1,
        "MSG_PETITION_RENAME S→C",
        include_str!("fixtures/spec_048/msg-petition-rename.hex"),
    ),
    (
        0x038F,
        "SMSG_OFFER_PETITION_ERROR",
        include_str!("fixtures/spec_048/smsg-offer-petition-error.hex"),
    ),
];

#[expect(
    clippy::expect_used,
    reason = "checked-in SPEC-048 fixture octets are valid hexadecimal"
)]
fn fixture(hex: &str) -> Vec<u8> {
    hex.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture octet is hexadecimal"))
        .collect()
}

fn client_variant_matches(opcode: u32, message: &ClientWorldMessage) -> bool {
    match opcode {
        0x01BB => matches!(message, ClientWorldMessage::PetitionShowlist(_)),
        0x01BD => matches!(message, ClientWorldMessage::PetitionBuy(_)),
        0x01BE => matches!(message, ClientWorldMessage::PetitionShowSignatures(_)),
        0x01C0 => matches!(message, ClientWorldMessage::PetitionSign(_)),
        0x01C2 => matches!(message, ClientWorldMessage::PetitionDeclineClient(_)),
        0x01C3 => matches!(message, ClientWorldMessage::OfferPetition(_)),
        0x01C4 => matches!(message, ClientWorldMessage::TurnInPetition(_)),
        0x01C6 => matches!(message, ClientWorldMessage::PetitionQuery(_)),
        0x01F2 => matches!(message, ClientWorldMessage::TabardVendorActivateClient(_)),
        0x02C1 => matches!(message, ClientWorldMessage::PetitionRenameClient(_)),
        _ => false,
    }
}

fn server_variant_matches(opcode: u16, payload: &ServerWorldPayload) -> bool {
    match opcode {
        0x01BC => matches!(payload, ServerWorldPayload::SmsgPetitionShowlist(_)),
        0x01BF => matches!(payload, ServerWorldPayload::SmsgPetitionShowSignatures(_)),
        0x01C1 => matches!(payload, ServerWorldPayload::SmsgPetitionSignResults(_)),
        0x01C2 => matches!(payload, ServerWorldPayload::SmsgPetitionDecline(_)),
        0x01C5 => matches!(payload, ServerWorldPayload::SmsgTurnInPetitionResults(_)),
        0x01C7 => matches!(payload, ServerWorldPayload::SmsgPetitionQueryResponse(_)),
        0x01F2 => matches!(payload, ServerWorldPayload::SmsgTabardVendorActivate(_)),
        0x02C1 => matches!(payload, ServerWorldPayload::SmsgPetitionRename(_)),
        0x038F => matches!(payload, ServerWorldPayload::SmsgOfferPetitionError(_)),
        _ => false,
    }
}

#[test]
fn admitted_petition_client_directions_route_exact_fixture_bodies() {
    let limits = WorldDecodeLimits::new(usize::MAX);
    for (raw_opcode, fixture_name, literal) in CLIENT_FIXTURES {
        let opcode = ClientOpcode::new(raw_opcode);
        let body = fixture(literal);
        let decoded = decode_client_body(opcode, &body, &limits)
            .expect("SPEC-048 client fixture routes through its owner codec");
        assert!(
            client_variant_matches(raw_opcode, &decoded),
            "{fixture_name}"
        );
        assert_eq!(decoded.opcode(), opcode, "{fixture_name}");
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed petition client body re-encodes"),
            body,
            "{fixture_name}"
        );
    }
}

#[test]
fn admitted_petition_server_directions_route_and_preserve_compound_siblings() {
    let limits = WorldDecodeLimits::new(usize::MAX);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };
    for (raw_opcode, fixture_name, literal) in SERVER_FIXTURES {
        let opcode = ServerOpcode::new(raw_opcode);
        let body = fixture(literal);
        let decoded = decode_server_body(opcode, &body, &limits, &context)
            .expect("SPEC-048 server fixture routes through its owner codec");
        assert_eq!(decoded.opcode(), opcode, "{fixture_name}");
        let ServerWorldMessage::Payload(payload) = &decoded else {
            panic!("petition fixture decodes as one typed payload");
        };
        assert!(
            server_variant_matches(raw_opcode, payload),
            "{fixture_name}"
        );
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed petition server body re-encodes"),
            body,
            "{fixture_name}"
        );

        let mut compound_body = Vec::with_capacity(body.len().saturating_add(4));
        compound_body.extend_from_slice(&raw_opcode.to_le_bytes());
        compound_body.extend_from_slice(&body);
        compound_body.extend_from_slice(&SmsgLogoutComplete::OPCODE.to_le_bytes());
        let compound = SmsgMultiplePackets::decode_body(&compound_body)
            .expect("petition body ends at owner-defined compound boundary");
        let sequence = compound.sequence(0).expect("root compound sequence exists");
        assert_eq!(sequence.len(), 2, "{fixture_name}");
        assert!(
            server_variant_matches(raw_opcode, sequence.first().expect("petition child exists")),
            "{fixture_name}"
        );
        assert!(matches!(
            sequence.get(1),
            Some(ServerWorldPayload::SmsgLogoutComplete(_))
        ));
    }
}
