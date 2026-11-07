use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::world::envelope::server_payload::ServerWorldPayload;
use wrath_protocol::world::envelope::{
    ServerDecodeContext, SmsgMultiplePackets, WorldDecodeLimits,
};
use wrath_protocol::world::framing::{ServerWorldMessage, decode_client_body, decode_server_body};
use wrath_protocol::world::messages::liveness::SmsgLogoutComplete;
use wrath_protocol::world::messages::query::{
    CmsgAreaSpiritHealerQuery, CmsgCorpseMapPositionQuery, CmsgCorpseQuery, CmsgCreatureQuery,
    CmsgGameobjectQuery, CmsgItemNameQuery, CmsgItemQuerySingle, CmsgItemTextQuery, CmsgNameQuery,
    CmsgNpcTextQuery, CmsgPageTextQuery, CmsgQueryTime, CmsgWorldStateUiTimerUpdate,
    SmsgCorpseMapPositionQueryResponse, SmsgCorpseQuery, SmsgCreatureQueryResponse,
    SmsgGameobjectQueryResponse, SmsgInspectResultsUpdate, SmsgInstanceLockWarningQuery,
    SmsgItemNameQueryResponse, SmsgItemQueryMultipleResponse, SmsgItemQuerySingleResponse,
    SmsgItemTextQueryResponse, SmsgNameQueryResponse, SmsgPageTextQueryResponse,
    SmsgQueryTimeResponse, SmsgWorldStateUiTimerUpdate,
};
use wrath_protocol::world::opcode::{ClientOpcode, ServerOpcode};

use super::fixture;

#[test]
fn public_client_dispatch_routes_spec017_query_requests_through_owner_codecs() {
    let limits = WorldDecodeLimits::new(1024);
    let cases = [
        (
            CmsgAreaSpiritHealerQuery::OPCODE,
            fixture(include_str!(
                "../fixtures/spec_017/area-spirit-healer-request.hex"
            )),
        ),
        (
            CmsgCorpseMapPositionQuery::OPCODE,
            fixture(include_str!("../fixtures/spec_017/corpse-map-request.hex")),
        ),
        (CmsgCorpseQuery::OPCODE, Vec::new()),
        (
            CmsgCreatureQuery::OPCODE,
            fixture(include_str!("../fixtures/spec_017/creature-request.hex")),
        ),
        (
            CmsgGameobjectQuery::OPCODE,
            fixture(include_str!("../fixtures/spec_017/gameobject-request.hex")),
        ),
        (
            CmsgItemNameQuery::OPCODE,
            fixture(include_str!("../fixtures/spec_017/item-name-request.hex")),
        ),
        (
            CmsgItemQuerySingle::OPCODE,
            fixture(include_str!("../fixtures/spec_017/item-request.hex")),
        ),
        (
            CmsgItemTextQuery::OPCODE,
            fixture(include_str!("../fixtures/spec_017/item-text-request.hex")),
        ),
        (
            CmsgNameQuery::OPCODE,
            fixture(include_str!("../fixtures/spec_017/name-request.hex")),
        ),
        (
            CmsgNpcTextQuery::OPCODE,
            fixture(include_str!("../fixtures/spec_017/npc-text-request.hex")),
        ),
        (
            CmsgPageTextQuery::OPCODE,
            fixture(include_str!("../fixtures/spec_017/page-text-request.hex")),
        ),
        (CmsgQueryTime::OPCODE, Vec::new()),
        (CmsgWorldStateUiTimerUpdate::OPCODE, Vec::new()),
    ];

    for (raw_opcode, body) in cases {
        let opcode = ClientOpcode::new(raw_opcode);
        let decoded = decode_client_body(opcode, &body, &limits)
            .expect("SPEC-017 request routes through its typed owner codec");
        assert_eq!(decoded.opcode(), opcode);
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed request re-encodes"),
            body
        );
    }
}

#[test]
fn public_server_dispatch_routes_spec017_fixed_and_branching_replies() {
    let limits = WorldDecodeLimits::new(1024);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };
    let cases = [
        (
            SmsgInstanceLockWarningQuery::OPCODE,
            fixture(include_str!(
                "../fixtures/spec_017/instance-lock-warning.hex"
            )),
        ),
        (
            SmsgQueryTimeResponse::OPCODE,
            fixture(include_str!("../fixtures/spec_017/query-time-response.hex")),
        ),
        (
            SmsgCorpseQuery::OPCODE,
            fixture(include_str!("../fixtures/spec_017/corpse-missing.hex")),
        ),
        (
            SmsgCorpseQuery::OPCODE,
            fixture(include_str!("../fixtures/spec_017/corpse-found.hex")),
        ),
        (
            SmsgCorpseMapPositionQueryResponse::OPCODE,
            fixture(include_str!("../fixtures/spec_017/corpse-map-response.hex")),
        ),
        (
            SmsgWorldStateUiTimerUpdate::OPCODE,
            fixture(include_str!("../fixtures/spec_017/ui-time-response.hex")),
        ),
        (
            SmsgPageTextQueryResponse::OPCODE,
            fixture(include_str!("../fixtures/spec_017/page-text-present.hex")),
        ),
        (
            SmsgPageTextQueryResponse::OPCODE,
            fixture(include_str!("../fixtures/spec_017/page-text-missing.hex")),
        ),
        (
            SmsgNameQueryResponse::OPCODE,
            fixture(include_str!("../fixtures/spec_017/name-present.hex")),
        ),
        (
            SmsgNameQueryResponse::OPCODE,
            fixture(include_str!("../fixtures/spec_017/name-declined.hex")),
        ),
        (
            SmsgNameQueryResponse::OPCODE,
            fixture(include_str!("../fixtures/spec_017/name-missing.hex")),
        ),
        (
            SmsgItemNameQueryResponse::OPCODE,
            fixture(include_str!("../fixtures/spec_017/item-name-present.hex")),
        ),
        (
            SmsgItemNameQueryResponse::OPCODE,
            fixture(include_str!("../fixtures/spec_017/template-missing.hex")),
        ),
        (
            SmsgItemTextQueryResponse::OPCODE,
            fixture(include_str!("../fixtures/spec_017/item-text-present.hex")),
        ),
        (
            SmsgItemTextQueryResponse::OPCODE,
            fixture(include_str!("../fixtures/spec_017/item-text-missing.hex")),
        ),
        (
            SmsgGameobjectQueryResponse::OPCODE,
            fixture(include_str!("../fixtures/spec_017/gameobject-present.hex")),
        ),
        (
            SmsgGameobjectQueryResponse::OPCODE,
            fixture(include_str!("../fixtures/spec_017/template-missing.hex")),
        ),
        (
            SmsgCreatureQueryResponse::OPCODE,
            fixture(include_str!("../fixtures/spec_017/creature-present.hex")),
        ),
        (
            SmsgCreatureQueryResponse::OPCODE,
            fixture(include_str!("../fixtures/spec_017/template-missing.hex")),
        ),
    ];
    for (raw_opcode, body) in cases {
        let opcode = ServerOpcode::new(raw_opcode);
        let decoded = decode_server_body(opcode, &body, &limits, &context)
            .expect("SPEC-017 reply routes through its typed owner codec");
        assert_eq!(decoded.opcode(), opcode);
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed reply re-encodes"),
            body
        );
    }
}

#[test]
fn compound_spec017_fixed_and_branching_replies_leave_following_siblings() {
    let limits = WorldDecodeLimits::new(1024);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };
    let cases = [
        (
            fixture(include_str!(
                "../fixtures/spec_068/smsg-multiple-packets-query-time-with-logout-complete.hex"
            )),
            SmsgQueryTimeResponse::OPCODE,
        ),
        (
            fixture(include_str!(
                "../fixtures/spec_068/smsg-multiple-packets-corpse-missing-with-logout-complete.hex"
            )),
            SmsgCorpseQuery::OPCODE,
        ),
        (
            fixture(include_str!(
                "../fixtures/spec_068/smsg-multiple-packets-corpse-found-with-logout-complete.hex"
            )),
            SmsgCorpseQuery::OPCODE,
        ),
        (
            fixture(include_str!(
                "../fixtures/spec_068/smsg-multiple-packets-page-text-with-logout-complete.hex"
            )),
            SmsgPageTextQueryResponse::OPCODE,
        ),
        (
            fixture(include_str!(
                "../fixtures/spec_068/smsg-multiple-packets-name-declined-with-logout-complete.hex"
            )),
            SmsgNameQueryResponse::OPCODE,
        ),
        (
            fixture(include_str!(
                "../fixtures/spec_068/smsg-multiple-packets-item-name-with-logout-complete.hex"
            )),
            SmsgItemNameQueryResponse::OPCODE,
        ),
        (
            fixture(include_str!(
                "../fixtures/spec_068/smsg-multiple-packets-item-text-with-logout-complete.hex"
            )),
            SmsgItemTextQueryResponse::OPCODE,
        ),
    ];

    for (body, first_opcode) in cases {
        let decoded = decode_server_body(
            ServerOpcode::new(SmsgMultiplePackets::OPCODE),
            &body,
            &limits,
            &context,
        )
        .expect("fixed and selector-bounded query child leaves following sibling");
        let ServerWorldMessage::MultiplePackets(parsed) = decoded else {
            panic!("SMSG_MULTIPLE_PACKETS decodes to its composition variant");
        };
        let sequence = parsed.sequence(0).expect("root sequence exists");
        assert_eq!(sequence.len(), 2);
        assert_eq!(
            sequence.first().map(ServerWorldPayload::opcode),
            Some(ServerOpcode::new(first_opcode))
        );
        assert_eq!(
            sequence.last().map(ServerWorldPayload::opcode),
            Some(ServerOpcode::new(SmsgLogoutComplete::OPCODE))
        );
        assert_eq!(
            parsed
                .encode_body(ZlibCompressionLevel::None)
                .expect("query siblings re-encode"),
            body
        );
    }
}

#[test]
fn public_server_dispatch_routes_spec017_item_and_inspect_replies() {
    let limits = WorldDecodeLimits::new(1024);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };
    let cases = [
        (
            SmsgItemQuerySingleResponse::OPCODE,
            fixture(include_str!("../fixtures/spec_017/item-present.hex")),
        ),
        (
            SmsgItemQuerySingleResponse::OPCODE,
            fixture(include_str!("../fixtures/spec_017/item-zero.hex")),
        ),
        (
            SmsgItemQuerySingleResponse::OPCODE,
            fixture(include_str!("../fixtures/spec_017/item-negative.hex")),
        ),
        (
            SmsgItemQuerySingleResponse::OPCODE,
            fixture(include_str!("../fixtures/spec_017/template-missing.hex")),
        ),
        (
            SmsgInspectResultsUpdate::OPCODE,
            fixture(include_str!("../fixtures/spec_017/inspect-empty.hex")),
        ),
        (
            SmsgInspectResultsUpdate::OPCODE,
            fixture(include_str!("../fixtures/spec_017/inspect-high-mask.hex")),
        ),
        (
            SmsgInspectResultsUpdate::OPCODE,
            fixture(include_str!("../fixtures/spec_017/inspect-sparse.hex")),
        ),
    ];
    for (raw_opcode, body) in cases {
        let opcode = ServerOpcode::new(raw_opcode);
        let decoded = decode_server_body(opcode, &body, &limits, &context)
            .expect("SPEC-017 item or inspect reply routes through typed owner codec");
        assert_eq!(decoded.opcode(), opcode);
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("typed reply re-encodes"),
            body
        );
    }
}

#[test]
fn compound_spec017_template_replies_leave_following_siblings() {
    let limits = WorldDecodeLimits::new(1024);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };
    let cases = [
        (
            SmsgGameobjectQueryResponse::OPCODE,
            fixture(include_str!("../fixtures/spec_017/gameobject-present.hex")),
        ),
        (
            SmsgCreatureQueryResponse::OPCODE,
            fixture(include_str!("../fixtures/spec_017/creature-present.hex")),
        ),
    ];
    for (child_opcode, child_body) in cases {
        let mut body = Vec::new();
        body.extend_from_slice(&child_opcode.to_le_bytes());
        body.extend_from_slice(&child_body);
        body.extend_from_slice(&SmsgLogoutComplete::OPCODE.to_le_bytes());
        let decoded = decode_server_body(
            ServerOpcode::new(SmsgMultiplePackets::OPCODE),
            &body,
            &limits,
            &context,
        )
        .expect("fixed template footer leaves following sibling");
        let ServerWorldMessage::MultiplePackets(parsed) = decoded else {
            panic!("SMSG_MULTIPLE_PACKETS decodes to its composition variant");
        };
        let sequence = parsed.sequence(0).expect("root sequence exists");
        assert_eq!(sequence.len(), 2);
        assert_eq!(
            sequence.first().map(ServerWorldPayload::opcode),
            Some(ServerOpcode::new(child_opcode))
        );
        assert_eq!(
            sequence.last().map(ServerWorldPayload::opcode),
            Some(ServerOpcode::new(SmsgLogoutComplete::OPCODE))
        );
    }
}

#[test]
fn public_server_dispatch_routes_spec034_multiple_item_reply() {
    let limits = WorldDecodeLimits::new(1024);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };
    let body = fixture(include_str!(
        "../fixtures/spec_034/item-query-multiple-mixed-results.hex"
    ));
    let opcode = ServerOpcode::new(SmsgItemQueryMultipleResponse::OPCODE);
    let decoded = decode_server_body(opcode, &body, &limits, &context)
        .expect("SPEC-034 multiple-item response uses its query-owned codec");
    assert_eq!(decoded.opcode(), opcode);
    assert_eq!(
        decoded
            .encode_body(ZlibCompressionLevel::None)
            .expect("counted multiple-item reply re-encodes"),
        body
    );
}

#[test]
fn compound_item_query_and_inspect_replies_leave_following_siblings() {
    let limits = WorldDecodeLimits::new(1024);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };
    let cases = [
        (
            SmsgItemQuerySingleResponse::OPCODE,
            fixture(include_str!("../fixtures/spec_017/item-present.hex")),
        ),
        (
            SmsgInspectResultsUpdate::OPCODE,
            fixture(include_str!("../fixtures/spec_017/inspect-sparse.hex")),
        ),
        (
            SmsgItemQueryMultipleResponse::OPCODE,
            fixture(include_str!(
                "../fixtures/spec_034/item-query-multiple-mixed-results.hex"
            )),
        ),
    ];
    for (child_opcode, child_body) in cases {
        let mut body = Vec::new();
        body.extend_from_slice(&child_opcode.to_le_bytes());
        body.extend_from_slice(&child_body);
        body.extend_from_slice(&SmsgLogoutComplete::OPCODE.to_le_bytes());
        let decoded = decode_server_body(
            ServerOpcode::new(SmsgMultiplePackets::OPCODE),
            &body,
            &limits,
            &context,
        )
        .expect("counted item and inspect layouts leave following sibling");
        let ServerWorldMessage::MultiplePackets(parsed) = decoded else {
            panic!("SMSG_MULTIPLE_PACKETS decodes to its composition variant");
        };
        let sequence = parsed.sequence(0).expect("root sequence exists");
        assert_eq!(sequence.len(), 2);
        assert_eq!(
            sequence.first().map(ServerWorldPayload::opcode),
            Some(ServerOpcode::new(child_opcode))
        );
        assert_eq!(
            sequence.last().map(ServerWorldPayload::opcode),
            Some(ServerOpcode::new(SmsgLogoutComplete::OPCODE))
        );
    }
}
