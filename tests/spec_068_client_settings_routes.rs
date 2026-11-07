//! SPEC-068 dispatch coverage for SPEC-056 client-settings/account-data bodies.

use proptest::prelude::{any, proptest};
use wrath_protocol::compression::{CompressionError, ZlibCompressionLevel};
use wrath_protocol::world::envelope::server_payload::{ServerPayloadError, ServerWorldPayload};
use wrath_protocol::world::envelope::{
    EnvelopeError, ServerDecodeContext, SmsgMultiplePackets, WorldDecodeLimits,
};
use wrath_protocol::world::framing::{
    ClientWorldMessage, DispatchError, ServerWorldMessage, decode_client_body, decode_server_body,
};
use wrath_protocol::world::messages::client_settings::ClientSettingsError;
use wrath_protocol::world::opcode::{ClientOpcode, ServerOpcode};

struct ClientCase {
    opcode: u32,
    name: &'static str,
    body: &'static str,
}

struct ServerCase {
    opcode: u16,
    name: &'static str,
    body: &'static str,
}

#[expect(
    clippy::expect_used,
    reason = "fixture hex is checked in as valid UTF-8 byte pairs"
)]
fn bytes(text: &str) -> Vec<u8> {
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture octet is hexadecimal"))
        .collect()
}

fn client_cases() -> [ClientCase; 14] {
    [
        ClientCase {
            opcode: 0x00FE,
            name: "tutorial raw u32",
            body: include_str!("fixtures/spec_056/tutorial-flag-raw.hex"),
        },
        ClientCase {
            opcode: 0x00FF,
            name: "tutorial clear empty",
            body: include_str!("fixtures/spec_056/tutorial-clear-empty.hex"),
        },
        ClientCase {
            opcode: 0x0100,
            name: "tutorial reset empty",
            body: include_str!("fixtures/spec_056/tutorial-reset-empty.hex"),
        },
        ClientCase {
            opcode: 0x0128,
            name: "packed action button",
            body: include_str!("fixtures/spec_056/set-action-button-packed.hex"),
        },
        ClientCase {
            opcode: 0x013D,
            name: "full selection GUID",
            body: include_str!("fixtures/spec_056/selection-full-guid.hex"),
        },
        ClientCase {
            opcode: 0x013E,
            name: "packed equipment-set GUID",
            body: include_str!("fixtures/spec_056/equipment-set-guid-mixed.hex"),
        },
        ClientCase {
            opcode: 0x015A,
            name: "raw repop byte",
            body: include_str!("fixtures/spec_056/repop-request-raw.hex"),
        },
        ClientCase {
            opcode: 0x01E0,
            name: "raw sheathed u32",
            body: include_str!("fixtures/spec_056/sheath-state-raw.hex"),
        },
        ClientCase {
            opcode: 0x01F4,
            name: "raw zone u32",
            body: include_str!("fixtures/spec_056/zone-update-raw.hex"),
        },
        ClientCase {
            opcode: 0x020A,
            name: "raw account-data type",
            body: include_str!("fixtures/spec_056/request-type-raw.hex"),
        },
        ClientCase {
            opcode: 0x020B,
            name: "compressed account upload",
            body: include_str!("fixtures/spec_056/upload-abc.hex"),
        },
        ClientCase {
            opcode: 0x020B,
            name: "zero-size account upload opaque tail",
            body: include_str!("fixtures/spec_056/upload-zero-opaque-tail.hex"),
        },
        ClientCase {
            opcode: 0x02BF,
            name: "raw actionbar toggles",
            body: include_str!("fixtures/spec_056/actionbar-toggles-raw.hex"),
        },
        ClientCase {
            opcode: 0x04FF,
            name: "ready for account times empty",
            body: include_str!("fixtures/spec_056/ready-empty.hex"),
        },
    ]
}

fn server_cases() -> [ServerCase; 13] {
    [
        ServerCase {
            opcode: 0x00FD,
            name: "variable tutorial remainder",
            body: include_str!("fixtures/spec_056/tutorial-flags-33-bytes.hex"),
        },
        ServerCase {
            opcode: 0x00FD,
            name: "empty tutorial remainder",
            body: include_str!("fixtures/spec_056/tutorial-flags-empty.hex"),
        },
        ServerCase {
            opcode: 0x0129,
            name: "action buttons behavior zero",
            body: include_str!("fixtures/spec_056/action-buttons-initial-144.hex"),
        },
        ServerCase {
            opcode: 0x0129,
            name: "action buttons behavior one",
            body: include_str!("fixtures/spec_056/action-buttons-set-144.hex"),
        },
        ServerCase {
            opcode: 0x0129,
            name: "action buttons clear behavior",
            body: include_str!("fixtures/spec_056/action-buttons-clear.hex"),
        },
        ServerCase {
            opcode: 0x0129,
            name: "unknown action-buttons selector",
            body: include_str!("fixtures/spec_056/action-buttons-unknown-selector.hex"),
        },
        ServerCase {
            opcode: 0x0209,
            name: "all account timestamp bits",
            body: include_str!("fixtures/spec_056/times-all-eight.hex"),
        },
        ServerCase {
            opcode: 0x0209,
            name: "upper mask bits preserved",
            body: include_str!("fixtures/spec_056/times-high-mask-one-timestamp.hex"),
        },
        ServerCase {
            opcode: 0x0209,
            name: "zero account timestamp mask",
            body: include_str!("fixtures/spec_056/times-zero-mask.hex"),
        },
        ServerCase {
            opcode: 0x020C,
            name: "compressed account response",
            body: include_str!("fixtures/spec_056/update-response-abc.hex"),
        },
        ServerCase {
            opcode: 0x020C,
            name: "zero-size response opaque tail",
            body: include_str!("fixtures/spec_056/update-response-zero-opaque-tail.hex"),
        },
        ServerCase {
            opcode: 0x0463,
            name: "account update completion",
            body: include_str!("fixtures/spec_056/update-complete-raw.hex"),
        },
        ServerCase {
            opcode: 0x04AB,
            name: "raw cache version",
            body: include_str!("fixtures/spec_056/clientcache-version-mixed.hex"),
        },
    ]
}

fn client_variant_matches(message: &ClientWorldMessage, opcode: u32) -> bool {
    match opcode {
        0x00FE => matches!(message, ClientWorldMessage::TutorialFlag(_)),
        0x00FF => matches!(message, ClientWorldMessage::TutorialClear(_)),
        0x0100 => matches!(message, ClientWorldMessage::TutorialReset(_)),
        0x0128 => matches!(message, ClientWorldMessage::SetActionButton(_)),
        0x013D => matches!(message, ClientWorldMessage::SetSelection(_)),
        0x013E => matches!(message, ClientWorldMessage::DeleteEquipmentSet(_)),
        0x015A => matches!(message, ClientWorldMessage::RepopRequest(_)),
        0x01E0 => matches!(message, ClientWorldMessage::SetSheathed(_)),
        0x01F4 => matches!(message, ClientWorldMessage::ZoneUpdate(_)),
        0x020A => matches!(message, ClientWorldMessage::RequestAccountData(_)),
        0x020B => matches!(message, ClientWorldMessage::UpdateAccountData(_)),
        0x02BF => matches!(message, ClientWorldMessage::SetActionbarToggles(_)),
        0x04FF => matches!(message, ClientWorldMessage::ReadyForAccountDataTimes(_)),
        _ => false,
    }
}

fn server_variant_matches(payload: &ServerWorldPayload, opcode: u16) -> bool {
    match opcode {
        0x00FD => matches!(payload, ServerWorldPayload::SmsgTutorialFlags(_)),
        0x0129 => matches!(payload, ServerWorldPayload::SmsgActionButtons(_)),
        0x0209 => matches!(payload, ServerWorldPayload::SmsgAccountDataTimes(_)),
        0x020C => matches!(payload, ServerWorldPayload::SmsgUpdateAccountData(_)),
        0x0463 => matches!(
            payload,
            ServerWorldPayload::SmsgUpdateAccountDataComplete(_)
        ),
        0x04AB => matches!(payload, ServerWorldPayload::SmsgClientcacheVersion(_)),
        _ => false,
    }
}

#[test]
fn admitted_client_settings_routes_match_owner_fixtures() {
    let limits = WorldDecodeLimits::new(1_048_576);
    for case in client_cases() {
        let body = bytes(case.body);
        let decoded = decode_client_body(ClientOpcode::new(case.opcode), &body, &limits)
            .expect("SPEC-056 client fixture routes through owner codec");
        assert_eq!(decoded.opcode().value(), case.opcode);
        assert!(
            client_variant_matches(&decoded, case.opcode),
            "{}",
            case.name
        );
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed client payload prepares through owner codec"),
            body,
            "client route preserves {} fixture bytes",
            case.name
        );
    }
}

#[test]
fn admitted_server_settings_routes_match_owner_fixtures() {
    let limits = WorldDecodeLimits::new(1_048_576);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };
    for case in server_cases() {
        let body = bytes(case.body);
        let decoded = decode_server_body(ServerOpcode::new(case.opcode), &body, &limits, &context)
            .expect("SPEC-056 server fixture routes through owner codec");
        let ServerWorldMessage::Payload(payload) = &decoded else {
            panic!("ordinary client-settings opcode became compound payload");
        };
        assert_eq!(decoded.opcode().value(), case.opcode);
        assert!(
            server_variant_matches(payload, case.opcode),
            "{}",
            case.name
        );
        let prepared = decoded
            .prepare_body(ZlibCompressionLevel::None)
            .expect("typed server payload prepares through owner codec");
        assert_eq!(prepared.opcode().value(), case.opcode);
        assert_eq!(prepared.body_len(), body.len());
        assert_eq!(
            prepared.body(),
            body,
            "server route preserves {}",
            case.name
        );
    }
}

#[test]
fn fixed_settings_server_bodies_stop_before_compound_siblings() {
    let limits = WorldDecodeLimits::new(1_048_576);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };
    for case in server_cases()
        .into_iter()
        .filter(|case| matches!(case.opcode, 0x0129 | 0x0209 | 0x0463 | 0x04AB))
    {
        let body = bytes(case.body);
        let mut compound = case.opcode.to_le_bytes().to_vec();
        compound.extend_from_slice(&body);
        compound.extend_from_slice(&[0x4D, 0x00]);
        let decoded = decode_server_body(
            ServerOpcode::new(SmsgMultiplePackets::OPCODE),
            &compound,
            &limits,
            &context,
        )
        .expect("owner parser stops at fixed/count-bounded body boundary");
        let ServerWorldMessage::MultiplePackets(messages) = &decoded else {
            panic!("0x04CD did not decode as typed compound body");
        };
        let root = messages.sequence(0).expect("compound has root sequence");
        assert_eq!(root.len(), 2, "{}", case.name);
        assert!(
            server_variant_matches(&root[0], case.opcode),
            "{}",
            case.name
        );
        assert!(matches!(
            root.get(1),
            Some(ServerWorldPayload::SmsgLogoutComplete(_))
        ));
        let prepared = decoded
            .prepare_body(ZlibCompressionLevel::None)
            .expect("compound body prepares through owner encoders");
        assert_eq!(prepared.body(), compound);
    }
}

#[test]
fn compressed_account_data_output_limits_are_enforced() {
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };
    let upload = bytes(include_str!("fixtures/spec_056/upload-abc.hex"));
    assert!(matches!(
        decode_client_body(
            ClientOpcode::new(0x020B),
            &upload,
            &WorldDecodeLimits::new(2),
        ),
        Err(DispatchError::ClientSettings(
            ClientSettingsError::OutputLimitExceeded {
                declared: 3,
                limit: 2
            }
        ))
    ));

    let response = bytes(include_str!("fixtures/spec_056/update-response-abc.hex"));
    assert!(matches!(
        decode_server_body(
            ServerOpcode::new(0x020C),
            &response,
            &WorldDecodeLimits::new(2),
            &context,
        ),
        Err(DispatchError::ServerPayload(
            ServerPayloadError::ClientSettings(ClientSettingsError::OutputLimitExceeded {
                declared: 3,
                limit: 2
            })
        ))
    ));
}

#[test]
fn update_account_data_is_terminal_and_owns_compound_remainder() {
    let limits = WorldDecodeLimits::new(1_048_576);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };
    let response = bytes(include_str!("fixtures/spec_056/update-response-abc.hex"));
    let response_message =
        decode_server_body(ServerOpcode::new(0x020C), &response, &limits, &context)
            .expect("valid compressed response fixture decodes");
    let ServerWorldMessage::Payload(ServerWorldPayload::SmsgUpdateAccountData(message)) =
        response_message
    else {
        panic!("account response did not route to its typed payload");
    };
    let terminal_payload = ServerWorldPayload::SmsgUpdateAccountData(message);
    let logout_message = decode_server_body(ServerOpcode::new(0x004D), &[], &limits, &context)
        .expect("empty logout-complete body decodes");
    let ServerWorldMessage::Payload(logout) = logout_message else {
        panic!("logout-complete became compound payload");
    };
    let nested_payload = terminal_payload.clone();
    assert!(matches!(
        SmsgMultiplePackets::try_new(vec![vec![terminal_payload, logout]]),
        Err(EnvelopeError::SuffixConsumerNotLast { opcode, .. }) if opcode.value() == 0x020C
    ));
    assert!(matches!(
        SmsgMultiplePackets::try_new(vec![vec![nested_payload], Vec::new()]),
        Err(EnvelopeError::SuffixConsumerNotLast { opcode, .. }) if opcode.value() == 0x020C
    ));

    let mut trailing_child = 0x020C_u16.to_le_bytes().to_vec();
    trailing_child.extend_from_slice(&response);
    trailing_child.extend_from_slice(&[0x4D, 0x00]);
    let error = decode_server_body(
        ServerOpcode::new(SmsgMultiplePackets::OPCODE),
        &trailing_child,
        &limits,
        &context,
    );
    assert!(matches!(
        error,
        Err(DispatchError::Envelope(EnvelopeError::MultiplePacketsChild {
            source,
            ..
        })) if matches!(
            source.as_ref(),
            ServerPayloadError::ClientSettings(ClientSettingsError::Envelope(
                EnvelopeError::Compression(CompressionError::TrailingInput { trailing_bytes: 2 })
            ))
        )
    ));

    let zero_size = bytes(include_str!(
        "fixtures/spec_056/update-response-zero-opaque-tail.hex"
    ));
    let mut zero_size_child = 0x020C_u16.to_le_bytes().to_vec();
    zero_size_child.extend_from_slice(&zero_size);
    zero_size_child.extend_from_slice(&[0x4D, 0x00]);
    let decoded = decode_server_body(
        ServerOpcode::new(SmsgMultiplePackets::OPCODE),
        &zero_size_child,
        &limits,
        &context,
    )
    .expect("zero-size opaque branch owns all remaining compound bytes");
    let ServerWorldMessage::MultiplePackets(compound) = decoded else {
        panic!("zero-size update did not remain a compound body");
    };
    let root = compound.sequence(0).expect("compound has root sequence");
    assert_eq!(root.len(), 1);
    let Some(ServerWorldPayload::SmsgUpdateAccountData(zero_response)) = root.first() else {
        panic!("zero-size account response did not route to owner variant");
    };
    assert!(
        zero_response
            .opaque_zero_remainder()
            .ends_with(&[0x4D, 0x00])
    );
}

#[test]
fn client_settings_dispatchers_accept_arbitrary_inputs_without_panicking() {
    proptest!(|(body in proptest::collection::vec(any::<u8>(), 0..=640))| {
        let limits = WorldDecodeLimits::new(1_048_576);
        let context = ServerDecodeContext {
            expected_addon_counts: &[],
            kick_reason_contexts: &[],
        };
        for opcode in [
            0x00FE_u32, 0x00FF, 0x0100, 0x0128, 0x013D, 0x013E, 0x015A,
            0x01E0, 0x01F4, 0x020A, 0x020B, 0x02BF, 0x04FF,
        ] {
            let _decoded = decode_client_body(ClientOpcode::new(opcode), &body, &limits);
        }
        for opcode in [0x00FD_u16, 0x0129, 0x0209, 0x020C, 0x0463, 0x04AB] {
            let _decoded = decode_server_body(ServerOpcode::new(opcode), &body, &limits, &context);
        }
    });
}
