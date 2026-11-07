//! SPEC-068 typed dispatch coverage for admitted SPEC-059 support messages.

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
        opcode: 0x01CA,
        name: "bug-sized-strings",
        bytes: include_str!("fixtures/spec_059/bug-sized-strings.hex"),
    },
    ClientFixture {
        opcode: 0x0205,
        name: "ticket-create-minimum",
        bytes: include_str!("fixtures/spec_059/ticket-create-minimum.hex"),
    },
    ClientFixture {
        opcode: 0x0205,
        name: "ticket-create-chat-log-one-row",
        bytes: include_str!("fixtures/spec_059/ticket-create-chat-log-one-row.hex"),
    },
    ClientFixture {
        opcode: 0x0207,
        name: "ticket-update-text",
        bytes: include_str!("fixtures/spec_059/ticket-update-text.hex"),
    },
    ClientFixture {
        opcode: 0x0211,
        name: "ticket-get-empty",
        bytes: include_str!("fixtures/spec_059/ticket-get-empty.hex"),
    },
    ClientFixture {
        opcode: 0x0217,
        name: "ticket-delete-empty",
        bytes: include_str!("fixtures/spec_059/ticket-delete-empty.hex"),
    },
    ClientFixture {
        opcode: 0x021A,
        name: "ticket-system-status-empty",
        bytes: include_str!("fixtures/spec_059/ticket-system-status-empty.hex"),
    },
    ClientFixture {
        opcode: 0x032A,
        name: "survey-zero-answers",
        bytes: include_str!("fixtures/spec_059/survey-zero-answers.hex"),
    },
    ClientFixture {
        opcode: 0x032A,
        name: "survey-one-answer",
        bytes: include_str!("fixtures/spec_059/survey-one-answer.hex"),
    },
    ClientFixture {
        opcode: 0x032A,
        name: "survey-ten-answers",
        bytes: include_str!("fixtures/spec_059/survey-ten-answers.hex"),
    },
    ClientFixture {
        opcode: 0x03C7,
        name: "complain-chat",
        bytes: include_str!("fixtures/spec_059/complain-chat.hex"),
    },
    ClientFixture {
        opcode: 0x03C7,
        name: "complain-mail",
        bytes: include_str!("fixtures/spec_059/complain-mail.hex"),
    },
    ClientFixture {
        opcode: 0x0446,
        name: "calendar-complain",
        bytes: include_str!("fixtures/spec_059/calendar-complain.hex"),
    },
    ClientFixture {
        opcode: 0x04F0,
        name: "gmresponse-resolve-empty",
        bytes: include_str!("fixtures/spec_059/gmresponse-resolve-empty.hex"),
    },
    ClientFixture {
        opcode: 0x0502,
        name: "gm-report-lag",
        bytes: include_str!("fixtures/spec_059/gm-report-lag.hex"),
    },
];

struct ServerFixture {
    opcode: u16,
    name: &'static str,
    bytes: &'static str,
}

const SERVER_FIXTURES: &[ServerFixture] = &[
    ServerFixture {
        opcode: 0x0206,
        name: "ticket-create-response",
        bytes: include_str!("fixtures/spec_059/ticket-create-response.hex"),
    },
    ServerFixture {
        opcode: 0x0208,
        name: "ticket-update-response",
        bytes: include_str!("fixtures/spec_059/ticket-update-response.hex"),
    },
    ServerFixture {
        opcode: 0x0212,
        name: "ticket-get-status-zero",
        bytes: include_str!("fixtures/spec_059/ticket-get-status-zero.hex"),
    },
    ServerFixture {
        opcode: 0x0212,
        name: "ticket-get-status-unknown",
        bytes: include_str!("fixtures/spec_059/ticket-get-status-unknown.hex"),
    },
    ServerFixture {
        opcode: 0x0212,
        name: "ticket-get-status-text",
        bytes: include_str!("fixtures/spec_059/ticket-get-status-text.hex"),
    },
    ServerFixture {
        opcode: 0x0218,
        name: "ticket-delete-response",
        bytes: include_str!("fixtures/spec_059/ticket-delete-response.hex"),
    },
    ServerFixture {
        opcode: 0x021B,
        name: "ticket-system-status-response",
        bytes: include_str!("fixtures/spec_059/ticket-system-status-response.hex"),
    },
    ServerFixture {
        opcode: 0x0328,
        name: "ticket-status-update",
        bytes: include_str!("fixtures/spec_059/ticket-status-update.hex"),
    },
    ServerFixture {
        opcode: 0x0328,
        name: "ticket-status-update-unknown",
        bytes: include_str!("fixtures/spec_059/ticket-status-update-unknown.hex"),
    },
    ServerFixture {
        opcode: 0x03C8,
        name: "complain-result",
        bytes: include_str!("fixtures/spec_059/complain-result.hex"),
    },
    ServerFixture {
        opcode: 0x04EE,
        name: "gmresponse-db-error-empty",
        bytes: include_str!("fixtures/spec_059/gmresponse-db-error-empty.hex"),
    },
    ServerFixture {
        opcode: 0x04EF,
        name: "gmresponse-received",
        bytes: include_str!("fixtures/spec_059/gmresponse-received.hex"),
    },
    ServerFixture {
        opcode: 0x04F1,
        name: "gmresponse-status-zero",
        bytes: include_str!("fixtures/spec_059/gmresponse-status-zero.hex"),
    },
    ServerFixture {
        opcode: 0x04F1,
        name: "gmresponse-status-one",
        bytes: include_str!("fixtures/spec_059/gmresponse-status-one.hex"),
    },
    ServerFixture {
        opcode: 0x04F1,
        name: "gmresponse-status-raw",
        bytes: include_str!("fixtures/spec_059/gmresponse-status-raw.hex"),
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
        0x01CA => matches!(message, ClientWorldMessage::Bug(_)),
        0x0205 => matches!(message, ClientWorldMessage::GmTicketCreate(_)),
        0x0207 => matches!(message, ClientWorldMessage::GmTicketUpdateText(_)),
        0x0211 => matches!(message, ClientWorldMessage::GmTicketGetTicket(_)),
        0x0217 => matches!(message, ClientWorldMessage::GmTicketDeleteTicket(_)),
        0x021A => matches!(message, ClientWorldMessage::GmTicketSystemStatus(_)),
        0x032A => matches!(message, ClientWorldMessage::GmSurveySubmit(_)),
        0x03C7 => matches!(message, ClientWorldMessage::Complain(_)),
        0x0446 => matches!(message, ClientWorldMessage::CalendarComplain(_)),
        0x04F0 => matches!(message, ClientWorldMessage::GmResponseResolve(_)),
        0x0502 => matches!(message, ClientWorldMessage::GmReportLag(_)),
        _ => false,
    }
}

fn server_variant_matches(opcode: u16, payload: &ServerWorldPayload) -> bool {
    match opcode {
        0x0206 => matches!(payload, ServerWorldPayload::SmsgGmTicketCreate(_)),
        0x0208 => matches!(payload, ServerWorldPayload::SmsgGmTicketUpdateText(_)),
        0x0212 => matches!(payload, ServerWorldPayload::SmsgGmTicketGetTicket(_)),
        0x0218 => matches!(payload, ServerWorldPayload::SmsgGmTicketDeleteTicket(_)),
        0x021B => matches!(payload, ServerWorldPayload::SmsgGmTicketSystemStatus(_)),
        0x0328 => matches!(payload, ServerWorldPayload::SmsgGmTicketStatusUpdate(_)),
        0x03C8 => matches!(payload, ServerWorldPayload::SmsgComplainResult(_)),
        0x04EE => matches!(payload, ServerWorldPayload::SmsgGmResponseDbError(_)),
        0x04EF => matches!(payload, ServerWorldPayload::SmsgGmResponseReceived(_)),
        0x04F1 => matches!(payload, ServerWorldPayload::SmsgGmResponseStatusUpdate(_)),
        _ => false,
    }
}

#[test]
fn admitted_support_client_directions_route_independent_owner_fixtures() {
    let limits = WorldDecodeLimits::new(usize::MAX);
    for case in CLIENT_FIXTURES {
        let opcode = ClientOpcode::new(case.opcode);
        let body = fixture_bytes(case.bytes);
        let decoded = decode_client_body(opcode, &body, &limits)
            .expect("SPEC-059 client fixture decodes through canonical owner");
        assert!(
            client_variant_matches(case.opcode, &decoded),
            "{}",
            case.name
        );
        assert_eq!(decoded.opcode(), opcode, "{}", case.name);
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed SPEC-059 client body encodes"),
            body,
            "{}",
            case.name
        );
    }
}

#[test]
fn admitted_support_server_directions_route_fixtures_and_compound_siblings() {
    let limits = WorldDecodeLimits::new(usize::MAX);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };
    for case in SERVER_FIXTURES {
        let opcode = ServerOpcode::new(case.opcode);
        let body = fixture_bytes(case.bytes);
        let decoded = decode_server_body(opcode, &body, &limits, &context)
            .expect("SPEC-059 server fixture decodes through canonical owner");
        assert_eq!(decoded.opcode(), opcode, "{}", case.name);
        let ServerWorldMessage::Payload(payload) = &decoded else {
            panic!("SPEC-059 leaf fixture decodes as one typed payload");
        };
        assert!(
            server_variant_matches(case.opcode, payload),
            "{}",
            case.name
        );
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed SPEC-059 server body encodes"),
            body,
            "{}",
            case.name
        );

        let mut compound_body = Vec::with_capacity(body.len().saturating_add(4));
        compound_body.extend_from_slice(&case.opcode.to_le_bytes());
        compound_body.extend_from_slice(&body);
        compound_body.extend_from_slice(&SmsgLogoutComplete::OPCODE.to_le_bytes());
        let compound = SmsgMultiplePackets::decode_body(&compound_body)
            .expect("owner parser stops before following compound sibling");
        let sequence = compound.sequence(0).expect("compound root sequence exists");
        assert_eq!(sequence.len(), 2, "{}", case.name);
        assert!(
            server_variant_matches(case.opcode, sequence.first().expect("support child exists")),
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
    fn arbitrary_client_support_bodies_never_panic(body in proptest::collection::vec(any::<u8>(), 0..2048)) {
        let limits = WorldDecodeLimits::new(usize::MAX);
        for opcode in [0x01CA, 0x0205, 0x0207, 0x0211, 0x0217, 0x021A, 0x032A, 0x03C7, 0x0446, 0x04F0, 0x0502] {
            let _result = decode_client_body(ClientOpcode::new(opcode), &body, &limits);
        }
    }

    #[test]
    fn arbitrary_server_support_bodies_never_panic(body in proptest::collection::vec(any::<u8>(), 0..2048)) {
        let limits = WorldDecodeLimits::new(usize::MAX);
        let context = ServerDecodeContext {
            expected_addon_counts: &[],
            kick_reason_contexts: &[],
        };
        for opcode in [0x0206, 0x0208, 0x0212, 0x0218, 0x021B, 0x0328, 0x03C8, 0x04EE, 0x04EF, 0x04F1] {
            let _result = decode_server_body(ServerOpcode::new(opcode), &body, &limits, &context);
        }
    }
}
