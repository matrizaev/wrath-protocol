//! SPEC-068 static dispatch coverage for admitted SPEC-033 spellbook routes.

use proptest::arbitrary::any;
use proptest::{collection, prop_assert_eq, proptest};
use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::world::envelope::server_payload::ServerWorldPayload;
use wrath_protocol::world::envelope::{ServerDecodeContext, SmsgMultiplePackets};
use wrath_protocol::world::framing::{
    ClientWorldMessage, ServerWorldMessage, WorldDecodeLimits, decode_client_body,
    decode_server_body,
};
use wrath_protocol::world::messages::liveness::SmsgLogoutComplete;
use wrath_protocol::world::messages::spellbook::{
    CmsgLearnPreviewTalents, CmsgLearnPreviewTalentsPet, CmsgLearnTalent, CmsgSkillBuyRank,
    CmsgSkillBuyStep, CmsgTalentWipeConfirmClient, CmsgUnlearnSkill, SmsgInitialSpells,
    SmsgInspectTalent, SmsgLearnedSpell, SmsgRemovedSpell, SmsgSendUnlearnSpells,
    SmsgSetProficiency, SmsgSupercededSpell, SmsgTalentWipeConfirmServer, SmsgTalentsInfo,
};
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

fn server_context() -> ServerDecodeContext<'static> {
    ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    }
}

#[expect(
    clippy::expect_used,
    reason = "admitted dispatch fixtures must decode and encode through owner codecs"
)]
fn assert_client_route(raw_opcode: u32, body: &[u8], expected: &ClientWorldMessage) {
    let opcode = ClientOpcode::new(raw_opcode);
    let decoded = decode_client_body(opcode, body, &WorldDecodeLimits::new(1024))
        .expect("admitted C→S spellbook message resolves and decodes");
    assert_eq!(&decoded, expected);
    assert_eq!(decoded.opcode(), opcode);
    assert_eq!(
        decoded
            .encode_body(ZlibCompressionLevel::None)
            .expect("typed owner body encodes"),
        body
    );
}

#[expect(
    clippy::expect_used,
    reason = "admitted dispatch fixtures must decode and encode through owner codecs"
)]
fn assert_server_route(raw_opcode: u16, body: &[u8], expected: ServerWorldPayload) {
    let opcode = ServerOpcode::new(raw_opcode);
    let decoded = decode_server_body(
        opcode,
        body,
        &WorldDecodeLimits::new(1024),
        &server_context(),
    )
    .expect("admitted S→C spellbook message resolves and decodes");
    assert_eq!(decoded, ServerWorldMessage::Payload(expected));
    assert_eq!(decoded.opcode(), opcode);
    assert_eq!(
        decoded
            .encode_body(ZlibCompressionLevel::None)
            .expect("typed owner body encodes"),
        body
    );
}

#[test]
fn client_spellbook_opcodes_use_owner_codecs() {
    let body = fixture(include_str!("fixtures/spec_033/unlearn-skill.hex"));
    assert_client_route(
        CmsgUnlearnSkill::OPCODE,
        &body,
        &ClientWorldMessage::UnlearnSkill(
            CmsgUnlearnSkill::decode_body(&body).expect("unlearn-skill fixture is valid"),
        ),
    );

    let body = fixture(include_str!("fixtures/spec_033/skill-buy-step.hex"));
    assert_client_route(
        CmsgSkillBuyStep::OPCODE,
        &body,
        &ClientWorldMessage::SkillBuyStep(
            CmsgSkillBuyStep::decode_body(&body).expect("skill-buy-step fixture is valid"),
        ),
    );

    let body = fixture(include_str!("fixtures/spec_033/skill-buy-rank.hex"));
    assert_client_route(
        CmsgSkillBuyRank::OPCODE,
        &body,
        &ClientWorldMessage::SkillBuyRank(
            CmsgSkillBuyRank::decode_body(&body).expect("skill-buy-rank fixture is valid"),
        ),
    );

    let body = fixture(include_str!("fixtures/spec_033/learn-talent.hex"));
    assert_client_route(
        CmsgLearnTalent::OPCODE,
        &body,
        &ClientWorldMessage::LearnTalent(
            CmsgLearnTalent::decode_body(&body).expect("learn-talent fixture is valid"),
        ),
    );

    let body = fixture(include_str!("fixtures/spec_033/talent-wipe-client.hex"));
    assert_client_route(
        CmsgTalentWipeConfirmClient::OPCODE,
        &body,
        &ClientWorldMessage::TalentWipeConfirm(
            CmsgTalentWipeConfirmClient::decode_body(&body)
                .expect("client talent-wipe fixture is valid"),
        ),
    );

    let body = fixture(include_str!("fixtures/spec_033/preview-talents-player.hex"));
    assert_client_route(
        CmsgLearnPreviewTalents::OPCODE,
        &body,
        &ClientWorldMessage::LearnPreviewTalents(
            CmsgLearnPreviewTalents::decode_body(&body)
                .expect("player preview-talents fixture is valid"),
        ),
    );

    let body = fixture(include_str!("fixtures/spec_033/preview-talents-pet.hex"));
    assert_client_route(
        CmsgLearnPreviewTalentsPet::OPCODE,
        &body,
        &ClientWorldMessage::LearnPreviewTalentsPet(
            CmsgLearnPreviewTalentsPet::decode_body(&body)
                .expect("pet preview-talents fixture is valid"),
        ),
    );
}

#[test]
fn server_spellbook_opcodes_use_owner_codecs_and_selectors() {
    let body = fixture(include_str!(
        "fixtures/spec_033/initial-spells-one-each.hex"
    ));
    assert_server_route(
        SmsgInitialSpells::OPCODE,
        &body,
        ServerWorldPayload::SmsgInitialSpells(
            SmsgInitialSpells::decode_body(&body).expect("initial-spells fixture is valid"),
        ),
    );

    let body = fixture(include_str!(
        "fixtures/spec_033/set-proficiency-unknown-class.hex"
    ));
    assert_server_route(
        SmsgSetProficiency::OPCODE,
        &body,
        ServerWorldPayload::SmsgSetProficiency(
            SmsgSetProficiency::decode_body(&body).expect("proficiency fixture is valid"),
        ),
    );

    let body = fixture(include_str!("fixtures/spec_033/learned-spell.hex"));
    assert_server_route(
        SmsgLearnedSpell::OPCODE,
        &body,
        ServerWorldPayload::SmsgLearnedSpell(
            SmsgLearnedSpell::decode_body(&body).expect("learned-spell fixture is valid"),
        ),
    );

    let body = fixture(include_str!("fixtures/spec_033/superceded-spell.hex"));
    assert_server_route(
        SmsgSupercededSpell::OPCODE,
        &body,
        ServerWorldPayload::SmsgSupercededSpell(
            SmsgSupercededSpell::decode_body(&body).expect("superceded-spell fixture is valid"),
        ),
    );

    let body = fixture(include_str!("fixtures/spec_033/removed-spell.hex"));
    assert_server_route(
        SmsgRemovedSpell::OPCODE,
        &body,
        ServerWorldPayload::SmsgRemovedSpell(
            SmsgRemovedSpell::decode_body(&body).expect("removed-spell fixture is valid"),
        ),
    );

    let body = fixture(include_str!("fixtures/spec_033/talent-wipe-server.hex"));
    assert_server_route(
        SmsgTalentWipeConfirmServer::OPCODE,
        &body,
        ServerWorldPayload::SmsgTalentWipeConfirm(
            SmsgTalentWipeConfirmServer::decode_body(&body)
                .expect("server talent-wipe fixture is valid"),
        ),
    );

    let body = fixture(include_str!(
        "fixtures/spec_033/inspect-talent-multiple.hex"
    ));
    assert_server_route(
        SmsgInspectTalent::OPCODE,
        &body,
        ServerWorldPayload::SmsgInspectTalent(
            SmsgInspectTalent::decode_body(&body).expect("inspect-talent fixture is valid"),
        ),
    );

    let body = fixture(include_str!("fixtures/spec_033/send-unlearn-spells.hex"));
    assert_server_route(
        SmsgSendUnlearnSpells::OPCODE,
        &body,
        ServerWorldPayload::SmsgSendUnlearnSpells(
            SmsgSendUnlearnSpells::decode_body(&body)
                .expect("send-unlearn-spells fixture is valid"),
        ),
    );

    for fixture_text in [
        include_str!("fixtures/spec_033/talents-info-player.hex"),
        include_str!("fixtures/spec_033/talents-info-pet.hex"),
    ] {
        let body = fixture(fixture_text);
        assert_server_route(
            SmsgTalentsInfo::OPCODE,
            &body,
            ServerWorldPayload::SmsgTalentsInfo(
                SmsgTalentsInfo::decode_body(&body).expect("talents-info selector fixture valid"),
            ),
        );
    }
}

#[test]
fn count_bounded_spellbook_children_leave_compound_siblings() {
    let limits = WorldDecodeLimits::new(1024);
    let context = server_context();
    let cases = [
        (
            "initial spells counted arrays",
            include_str!(
                "fixtures/spec_068/smsg-multiple-packets-spellbook-initial-spells-with-logout.hex"
            ),
            SmsgInitialSpells::OPCODE,
        ),
        (
            "unlearned-spell list",
            include_str!(
                "fixtures/spec_068/smsg-multiple-packets-spellbook-unlearn-list-with-logout.hex"
            ),
            SmsgSendUnlearnSpells::OPCODE,
        ),
        (
            "inspect-talent nested arrays",
            include_str!(
                "fixtures/spec_068/smsg-multiple-packets-spellbook-inspect-with-logout.hex"
            ),
            SmsgInspectTalent::OPCODE,
        ),
        (
            "player talents-info records",
            include_str!(
                "fixtures/spec_068/smsg-multiple-packets-spellbook-talents-info-with-logout.hex"
            ),
            SmsgTalentsInfo::OPCODE,
        ),
    ];

    for (label, fixture_text, raw_opcode) in cases {
        let body = fixture(fixture_text);
        let decoded = SmsgMultiplePackets::decode_body_with_context(&body, &limits, &context)
            .expect("count-bounded spellbook child leaves its fixture sibling");
        let children = decoded.sequence(0).expect("root sequence exists");
        assert_eq!(children.len(), 2, "{label}: exactly two root children");
        let spellbook_child = children.first().expect("first root child exists");
        assert_eq!(
            spellbook_child.opcode(),
            ServerOpcode::new(raw_opcode),
            "{label}: first child opcode is preserved"
        );
        let logout_child = children.get(1).expect("logout sibling exists");
        assert_eq!(
            logout_child,
            &ServerWorldPayload::SmsgLogoutComplete(SmsgLogoutComplete),
            "{label}: following logout child remains independently typed"
        );
    }
}

proptest! {
    #[test]
    fn arbitrary_spellbook_route_inputs_never_panic(
        body in collection::vec(any::<u8>(), 0..128),
    ) {
        let limits = WorldDecodeLimits::new(1024);
        let context = server_context();
        for opcode in [
            SmsgInitialSpells::OPCODE,
            SmsgSetProficiency::OPCODE,
            SmsgLearnedSpell::OPCODE,
            SmsgSupercededSpell::OPCODE,
            SmsgRemovedSpell::OPCODE,
            SmsgTalentWipeConfirmServer::OPCODE,
            SmsgInspectTalent::OPCODE,
            SmsgSendUnlearnSpells::OPCODE,
            SmsgTalentsInfo::OPCODE,
        ] {
            if let Ok(message) = decode_server_body(
                ServerOpcode::new(opcode),
                &body,
                &limits,
                &context,
            ) {
                prop_assert_eq!(message.opcode(), ServerOpcode::new(opcode));
            }
        }
    }
}
