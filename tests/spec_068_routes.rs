//! SPEC-068 static dispatch coverage for death and resurrection codecs.

use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::world::envelope::server_payload::ServerWorldPayload;
use wrath_protocol::world::envelope::{
    ServerDecodeContext, SmsgMultiplePackets, WorldDecodeLimits,
};
use wrath_protocol::world::framing::{
    ClientWorldMessage, ServerWorldMessage, decode_client_body, decode_server_body,
};
use wrath_protocol::world::messages::death::{
    CmsgHearthAndResurrect, CmsgReclaimCorpse, CmsgResurrectResponse, CmsgSelfRes,
    CmsgSpiritHealerActivate, SmsgCorpseNotInInstance, SmsgCorpseReclaimDelay, SmsgDeathReleaseLoc,
    SmsgForcedDeathUpdate, SmsgPlayerBindError, SmsgPreResurrect, SmsgResurrectFailed,
    SmsgResurrectRequest, SmsgSpiritHealerConfirm,
};
use wrath_protocol::world::messages::liveness::SmsgLogoutComplete;
use wrath_protocol::world::opcode::{ClientOpcode, ServerOpcode};

#[expect(
    clippy::unwrap_used,
    reason = "checked-in owner fixtures contain valid hexadecimal octets"
)]
fn fixture(text: &str) -> Vec<u8> {
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).unwrap())
        .collect()
}

#[test]
fn client_death_and_resurrection_opcodes_use_owner_codecs() {
    let cases = [
        (
            CmsgResurrectResponse::OPCODE,
            fixture(include_str!(
                "fixtures/spec_029/resurrect-response-full-guid-raw-status.hex"
            )),
            ClientWorldMessage::ResurrectResponse(
                CmsgResurrectResponse::decode_body(&fixture(include_str!(
                    "fixtures/spec_029/resurrect-response-full-guid-raw-status.hex"
                )))
                .expect("SPEC-029 resurrect response fixture is valid"),
            ),
        ),
        (
            CmsgReclaimCorpse::OPCODE,
            fixture(include_str!(
                "fixtures/spec_029/reclaim-corpse-full-guid.hex"
            )),
            ClientWorldMessage::ReclaimCorpse(
                CmsgReclaimCorpse::decode_body(&fixture(include_str!(
                    "fixtures/spec_029/reclaim-corpse-full-guid.hex"
                )))
                .expect("SPEC-029 reclaim-corpse fixture is valid"),
            ),
        ),
        (
            CmsgSpiritHealerActivate::OPCODE,
            fixture(include_str!(
                "fixtures/spec_029/spirit-healer-activate-full-guid.hex"
            )),
            ClientWorldMessage::SpiritHealerActivate(
                CmsgSpiritHealerActivate::decode_body(&fixture(include_str!(
                    "fixtures/spec_029/spirit-healer-activate-full-guid.hex"
                )))
                .expect("SPEC-029 spirit-healer fixture is valid"),
            ),
        ),
        (
            CmsgSelfRes::OPCODE,
            fixture(include_str!("fixtures/spec_029/self-res-empty.hex")),
            ClientWorldMessage::SelfRes(
                CmsgSelfRes::decode_body(&fixture(include_str!(
                    "fixtures/spec_029/self-res-empty.hex"
                )))
                .expect("SPEC-029 self-res fixture is valid"),
            ),
        ),
        (
            CmsgHearthAndResurrect::OPCODE,
            fixture(include_str!(
                "fixtures/spec_029/hearth-and-resurrect-empty.hex"
            )),
            ClientWorldMessage::HearthAndResurrect(
                CmsgHearthAndResurrect::decode_body(&fixture(include_str!(
                    "fixtures/spec_029/hearth-and-resurrect-empty.hex"
                )))
                .expect("SPEC-029 hearth-and-resurrect fixture is valid"),
            ),
        ),
    ];
    let limits = WorldDecodeLimits::new(1024);

    for (raw_opcode, body, expected) in cases {
        let opcode = ClientOpcode::new(raw_opcode);
        let decoded = decode_client_body(opcode, &body, &limits)
            .expect("admitted C→S death message resolves and decodes");
        assert_eq!(decoded, expected);
        assert_eq!(decoded.opcode(), opcode);
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed owner body encodes"),
            body
        );
    }
}

#[test]
fn server_death_and_resurrection_opcodes_use_owner_codecs() {
    let cases = [
        (
            SmsgResurrectRequest::OPCODE,
            fixture(include_str!(
                "fixtures/spec_029/resurrect-request-name-and-raw-flags.hex"
            )),
            ServerWorldPayload::SmsgResurrectRequest(
                SmsgResurrectRequest::decode_body(&fixture(include_str!(
                    "fixtures/spec_029/resurrect-request-name-and-raw-flags.hex"
                )))
                .expect("SPEC-029 resurrect-request fixture is valid"),
            ),
        ),
        (
            SmsgCorpseReclaimDelay::OPCODE,
            fixture(include_str!(
                "fixtures/spec_029/corpse-reclaim-delay-raw-milliseconds.hex"
            )),
            ServerWorldPayload::SmsgCorpseReclaimDelay(
                SmsgCorpseReclaimDelay::decode_body(&fixture(include_str!(
                    "fixtures/spec_029/corpse-reclaim-delay-raw-milliseconds.hex"
                )))
                .expect("SPEC-029 corpse-delay fixture is valid"),
            ),
        ),
        (
            SmsgPreResurrect::OPCODE,
            fixture(include_str!(
                "fixtures/spec_029/pre-resurrect-packed-guid.hex"
            )),
            ServerWorldPayload::SmsgPreResurrect(
                SmsgPreResurrect::decode_body(&fixture(include_str!(
                    "fixtures/spec_029/pre-resurrect-packed-guid.hex"
                )))
                .expect("SPEC-029 pre-resurrect fixture is valid"),
            ),
        ),
        (
            SmsgDeathReleaseLoc::OPCODE,
            fixture(include_str!(
                "fixtures/spec_029/death-release-location-raw-f32-words.hex"
            )),
            ServerWorldPayload::SmsgDeathReleaseLoc(
                SmsgDeathReleaseLoc::decode_body(&fixture(include_str!(
                    "fixtures/spec_029/death-release-location-raw-f32-words.hex"
                )))
                .expect("SPEC-029 release-location fixture is valid"),
            ),
        ),
        (
            SmsgSpiritHealerConfirm::OPCODE,
            fixture(include_str!(
                "fixtures/spec_029/spirit-healer-confirm-full-guid.hex"
            )),
            ServerWorldPayload::SmsgSpiritHealerConfirm(
                SmsgSpiritHealerConfirm::decode_body(&fixture(include_str!(
                    "fixtures/spec_029/spirit-healer-confirm-full-guid.hex"
                )))
                .expect("SPEC-029 spirit-healer-confirm fixture is valid"),
            ),
        ),
    ];
    let limits = WorldDecodeLimits::new(1024);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };

    for (raw_opcode, body, payload) in cases {
        let opcode = ServerOpcode::new(raw_opcode);
        let decoded = decode_server_body(opcode, &body, &limits, &context)
            .expect("admitted S→C death message resolves and decodes");
        assert_eq!(decoded, ServerWorldMessage::Payload(payload));
        assert_eq!(decoded.opcode(), opcode);
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed owner body encodes"),
            body
        );
    }
}

#[test]
fn server_empty_death_opcodes_use_owner_codecs() {
    let cases = [
        (
            SmsgCorpseNotInInstance::OPCODE,
            fixture(include_str!(
                "fixtures/spec_042/corpse-not-in-instance-empty.hex"
            )),
            ServerWorldPayload::SmsgCorpseNotInInstance(
                SmsgCorpseNotInInstance::decode_body(&fixture(include_str!(
                    "fixtures/spec_042/corpse-not-in-instance-empty.hex"
                )))
                .expect("SPEC-042 corpse-not-in-instance fixture is valid"),
            ),
        ),
        (
            SmsgForcedDeathUpdate::OPCODE,
            fixture(include_str!(
                "fixtures/spec_029/forced-death-update-empty.hex"
            )),
            ServerWorldPayload::SmsgForcedDeathUpdate(
                SmsgForcedDeathUpdate::decode_body(&fixture(include_str!(
                    "fixtures/spec_029/forced-death-update-empty.hex"
                )))
                .expect("SPEC-029 forced-death fixture is valid"),
            ),
        ),
        (
            SmsgResurrectFailed::OPCODE,
            fixture(include_str!("fixtures/spec_029/resurrect-failed-empty.hex")),
            ServerWorldPayload::SmsgResurrectFailed(
                SmsgResurrectFailed::decode_body(&fixture(include_str!(
                    "fixtures/spec_029/resurrect-failed-empty.hex"
                )))
                .expect("SPEC-029 resurrect-failed fixture is valid"),
            ),
        ),
        (
            SmsgPlayerBindError::OPCODE,
            fixture(include_str!(
                "fixtures/spec_041/player-bind-error-empty.hex"
            )),
            ServerWorldPayload::SmsgPlayerBindError(
                SmsgPlayerBindError::decode_body(&fixture(include_str!(
                    "fixtures/spec_041/player-bind-error-empty.hex"
                )))
                .expect("SPEC-041 player-bind-error fixture is valid"),
            ),
        ),
    ];
    let limits = WorldDecodeLimits::new(1024);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };

    for (raw_opcode, body, payload) in cases {
        let opcode = ServerOpcode::new(raw_opcode);
        let decoded = decode_server_body(opcode, &body, &limits, &context)
            .expect("admitted empty S→C death message resolves and decodes");
        assert_eq!(decoded, ServerWorldMessage::Payload(payload));
        assert_eq!(decoded.opcode(), opcode);
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed owner body encodes"),
            body
        );
    }
}

#[test]
fn compound_resurrect_request_parser_leaves_following_sibling_boundary() {
    let body = fixture(include_str!(
        "fixtures/spec_068/smsg-multiple-packets-resurrect-request-with-logout-complete.hex"
    ));
    let request_body = fixture(include_str!(
        "fixtures/spec_029/request-native-normal-15.hex"
    ));
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };
    let decoded_without_context = SmsgMultiplePackets::decode_body(&body)
        .expect("owner-only compound route decodes without caller context");
    let decoded = SmsgMultiplePackets::decode_body_with_context(
        &body,
        &WorldDecodeLimits::new(1024),
        &context,
    )
    .expect("sized-NUL resurrect request leaves following opcode as sibling");
    assert_eq!(decoded_without_context, decoded);
    assert_eq!(
        decoded.sequence(0),
        Some(
            [
                ServerWorldPayload::SmsgResurrectRequest(
                    SmsgResurrectRequest::decode_body(&request_body)
                        .expect("SPEC-029 owner fixture is valid"),
                ),
                ServerWorldPayload::SmsgLogoutComplete(SmsgLogoutComplete::new()),
            ]
            .as_slice()
        )
    );
    assert_eq!(
        decoded
            .encode_body(ZlibCompressionLevel::None)
            .expect("compound route encodes exact bytes"),
        body
    );
    let request_only = SmsgMultiplePackets::decode_body_with_context(
        body.get(..17)
            .expect("request-only boundary is within fixture"),
        &WorldDecodeLimits::new(1024),
        &context,
    )
    .expect("complete request without its optional following sibling is valid");
    assert_eq!(
        request_only.sequence(0).map(<[ServerWorldPayload]>::len),
        Some(1)
    );
    for end in 1..body.len() {
        if end == 17 {
            continue;
        }
        assert!(
            SmsgMultiplePackets::decode_body_with_context(
                body.get(..end)
                    .expect("prefix is bounded by fixture length"),
                &WorldDecodeLimits::new(1024),
                &context,
            )
            .is_err(),
            "compound fixture prefix of length {end} is truncated"
        );
    }
}
