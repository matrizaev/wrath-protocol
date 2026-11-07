//! SPEC-068 dispatch coverage for admitted SPEC-039 mail directions.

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
    reason = "checked-in independent SPEC-039 fixture octets are valid"
)]
fn hex_bytes(text: &str) -> Vec<u8> {
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture octet is hexadecimal"))
        .collect()
}

#[test]
fn all_nine_client_mail_directions_route_owner_fixtures() {
    let cases = [
        (
            0x0238,
            hex_bytes(include_str!(
                "fixtures/spec_039/send-mail-zero-attachments.hex"
            )),
        ),
        (
            0x0238,
            hex_bytes(include_str!(
                "fixtures/spec_039/send-mail-one-attachment.hex"
            )),
        ),
        (
            0x023A,
            hex_bytes(include_str!("fixtures/spec_039/get-mail-list.hex")),
        ),
        (
            0x0245,
            hex_bytes(include_str!("fixtures/spec_039/mail-take-money.hex")),
        ),
        (
            0x0246,
            hex_bytes(include_str!("fixtures/spec_039/mail-take-item.hex")),
        ),
        (
            0x0247,
            hex_bytes(include_str!("fixtures/spec_039/mail-mark-as-read.hex")),
        ),
        (
            0x0248,
            hex_bytes(include_str!("fixtures/spec_039/mail-return-to-sender.hex")),
        ),
        (
            0x0249,
            hex_bytes(include_str!("fixtures/spec_039/mail-delete.hex")),
        ),
        (
            0x024A,
            hex_bytes(include_str!("fixtures/spec_039/mail-create-text-item.hex")),
        ),
        (
            0x0284,
            hex_bytes(include_str!(
                "fixtures/spec_039/query-next-mail-time-client.hex"
            )),
        ),
    ];
    let limits = WorldDecodeLimits::new(usize::MAX);

    for (raw_opcode, body) in cases {
        let opcode = ClientOpcode::new(raw_opcode);
        let decoded = decode_client_body(opcode, &body, &limits)
            .expect("SPEC-039 client body routes through canonical owner codec");
        assert_eq!(decoded.opcode(), opcode);
        match raw_opcode {
            0x0238 => assert!(matches!(decoded, ClientWorldMessage::SendMail(_))),
            0x023A => assert!(matches!(decoded, ClientWorldMessage::GetMailList(_))),
            0x0245 => assert!(matches!(decoded, ClientWorldMessage::MailTakeMoney(_))),
            0x0246 => assert!(matches!(decoded, ClientWorldMessage::MailTakeItem(_))),
            0x0247 => assert!(matches!(decoded, ClientWorldMessage::MailMarkAsRead(_))),
            0x0248 => assert!(matches!(decoded, ClientWorldMessage::MailReturnToSender(_))),
            0x0249 => assert!(matches!(decoded, ClientWorldMessage::MailDelete(_))),
            0x024A => assert!(matches!(decoded, ClientWorldMessage::MailCreateTextItem(_))),
            0x0284 => assert!(matches!(decoded, ClientWorldMessage::QueryNextMailTime(_))),
            _ => panic!("fixture opcode is an admitted SPEC-039 client direction"),
        }
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed mail request encodes"),
            body
        );
    }
}

#[test]
fn all_five_server_mail_directions_route_and_stop_before_siblings() {
    let cases = [
        (
            0x0239,
            hex_bytes(include_str!(
                "fixtures/spec_039/send-mail-result-item-success.hex"
            )),
        ),
        (
            0x023B,
            hex_bytes(include_str!(
                "fixtures/spec_039/mail-list-normal-two-attachments.hex"
            )),
        ),
        (
            0x0284,
            hex_bytes(include_str!(
                "fixtures/spec_039/query-next-mail-time-server-one-record.hex"
            )),
        ),
        (
            0x0285,
            hex_bytes(include_str!("fixtures/spec_039/received-mail.hex")),
        ),
        (
            0x0297,
            hex_bytes(include_str!("fixtures/spec_039/show-mailbox.hex")),
        ),
    ];
    let limits = WorldDecodeLimits::new(usize::MAX);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };

    for (raw_opcode, body) in &cases {
        let opcode = ServerOpcode::new(*raw_opcode);
        let decoded = decode_server_body(opcode, body, &limits, &context)
            .expect("SPEC-039 server body routes through canonical owner codec");
        assert_eq!(decoded.opcode(), opcode);
        let ServerWorldMessage::Payload(payload) = &decoded else {
            panic!("SPEC-039 body decodes as typed server payload");
        };
        assert_eq!(payload.opcode(), opcode);
        match *raw_opcode {
            0x0239 => assert!(matches!(payload, ServerWorldPayload::SmsgSendMailResult(_))),
            0x023B => assert!(matches!(payload, ServerWorldPayload::SmsgMailListResult(_))),
            0x0284 => assert!(matches!(
                payload,
                ServerWorldPayload::SmsgQueryNextMailTime(_)
            )),
            0x0285 => assert!(matches!(payload, ServerWorldPayload::SmsgReceivedMail(_))),
            0x0297 => assert!(matches!(payload, ServerWorldPayload::SmsgShowMailbox(_))),
            _ => panic!("fixture opcode is an admitted SPEC-039 server direction"),
        }
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed mail notification encodes"),
            *body,
            "opcode {raw_opcode:04X}"
        );
    }

    let mut compound_body = Vec::new();
    for (opcode, body) in &cases {
        compound_body.extend_from_slice(&opcode.to_le_bytes());
        compound_body.extend_from_slice(body);
    }
    compound_body.extend_from_slice(&SmsgLogoutComplete::OPCODE.to_le_bytes());
    let compound = SmsgMultiplePackets::decode_body(&compound_body)
        .expect("mail readers consume exact selector/count/string boundaries");
    let sequence = compound.sequence(0).expect("compound root sequence exists");
    assert_eq!(sequence.len(), 6);
    for (index, (opcode, _)) in cases.iter().enumerate() {
        let child = sequence
            .get(index)
            .expect("every mail fixture yields a child");
        assert_eq!(child.opcode().value(), *opcode);
    }
    assert!(matches!(
        sequence.get(5),
        Some(ServerWorldPayload::SmsgLogoutComplete(_))
    ));
}

proptest! {
    #[test]
    fn arbitrary_spec039_dispatch_bodies_never_panic(body in proptest::collection::vec(any::<u8>(), 0..512)) {
        let limits = WorldDecodeLimits::new(usize::MAX);
        for opcode in [0x0238, 0x023A, 0x0245, 0x0246, 0x0247, 0x0248, 0x0249, 0x024A, 0x0284] {
            let _result = decode_client_body(ClientOpcode::new(opcode), &body, &limits);
        }
        let context = ServerDecodeContext {
            expected_addon_counts: &[],
            kick_reason_contexts: &[],
        };
        for opcode in [0x0239, 0x023B, 0x0284, 0x0285, 0x0297] {
            let _result = decode_server_body(ServerOpcode::new(opcode), &body, &limits, &context);
        }
    }
}
