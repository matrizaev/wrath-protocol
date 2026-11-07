//! SPEC-068 typed dispatch coverage for SPEC-049 pet and stable messages.

use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::world::envelope::{ServerWorldPayload, SmsgMultiplePackets};
use wrath_protocol::world::framing::{
    ClientWorldMessage, ServerDecodeContext, ServerWorldMessage, WorldDecodeLimits,
    decode_client_body, decode_server_body,
};
use wrath_protocol::world::messages::liveness::SmsgLogoutComplete;
use wrath_protocol::world::opcode::{ClientOpcode, ServerOpcode};

const CLIENT_FIXTURES: [(u32, &str, &str); 19] = [
    (
        0x0052,
        "pet name query",
        include_str!("fixtures/spec_049/pet-name-query-full-guid.hex"),
    ),
    (
        0x0174,
        "pet set action single",
        include_str!("fixtures/spec_049/pet-set-action-single-zero.hex"),
    ),
    (
        0x0174,
        "pet set action double",
        include_str!("fixtures/spec_049/pet-set-action-double-raw.hex"),
    ),
    (
        0x0175,
        "pet action",
        include_str!("fixtures/spec_049/pet-action-packed-target.hex"),
    ),
    (
        0x0176,
        "pet abandon",
        include_str!("fixtures/spec_049/pet-abandon-guid.hex"),
    ),
    (
        0x0177,
        "pet rename with declined names",
        include_str!("fixtures/spec_049/pet-rename-included.hex"),
    ),
    (
        0x026B,
        "pet cancel aura",
        include_str!("fixtures/spec_049/pet-cancel-aura-raw.hex"),
    ),
    (
        0x026F,
        "list stabled pets request",
        include_str!("fixtures/spec_049/stable-list-client.hex"),
    ),
    (
        0x0270,
        "stable pet",
        include_str!("fixtures/spec_049/stable-pet-request.hex"),
    ),
    (
        0x0271,
        "unstable pet",
        include_str!("fixtures/spec_049/stable-unstable-pet.hex"),
    ),
    (
        0x0272,
        "buy stable slot",
        include_str!("fixtures/spec_049/stable-buy-slot.hex"),
    ),
    (
        0x0275,
        "stable swap pet",
        include_str!("fixtures/spec_049/stable-swap-pet.hex"),
    ),
    (
        0x0279,
        "request pet info",
        include_str!("fixtures/spec_049/cmsg-request-pet-info-empty.hex"),
    ),
    (
        0x02EA,
        "pet stop attack",
        include_str!("fixtures/spec_049/pet-stop-attack-guid.hex"),
    ),
    (
        0x02F3,
        "pet spell autocast true",
        include_str!("fixtures/spec_049/pet-spell-autocast-true.hex"),
    ),
    (
        0x02F3,
        "pet spell autocast false",
        include_str!("fixtures/spec_049/pet-spell-autocast-false.hex"),
    ),
    (
        0x047A,
        "pet learn talent",
        include_str!("fixtures/spec_049/pet-learn-talent-raw.hex"),
    ),
    (
        0x048D,
        "dismiss critter",
        include_str!("fixtures/spec_049/dismiss-critter-guid.hex"),
    ),
    (
        0x0177,
        "pet rename without declined names",
        include_str!("fixtures/spec_049/pet-rename-single.hex"),
    ),
];

const SERVER_FIXTURES: [(u16, &str, &str); 23] = [
    (
        0x001D,
        "pet godmode",
        include_str!("fixtures/spec_049/pet-godmode-raw.hex"),
    ),
    (
        0x0053,
        "pet name query response empty names",
        include_str!("fixtures/spec_049/pet-name-query-response-empty.hex"),
    ),
    (
        0x0053,
        "pet name query response declined names",
        include_str!("fixtures/spec_049/pet-name-query-response-raw-included.hex"),
    ),
    (
        0x0173,
        "pet tame failure",
        include_str!("fixtures/spec_049/pet-tame-failure-raw.hex"),
    ),
    (
        0x0178,
        "pet name invalid declined names",
        include_str!("fixtures/spec_049/pet-name-invalid-raw-included.hex"),
    ),
    (
        0x0179,
        "pet spells removal",
        include_str!("fixtures/spec_049/pet-spells-remove-zero.hex"),
    ),
    (
        0x0179,
        "pet spells active arrays",
        include_str!("fixtures/spec_049/pet-spells-active-raw-arrays.hex"),
    ),
    (
        0x017A,
        "pet mode",
        include_str!("fixtures/spec_049/pet-mode-raw.hex"),
    ),
    (
        0x026F,
        "stable list empty",
        include_str!("fixtures/spec_049/stable-list-server-empty.hex"),
    ),
    (
        0x026F,
        "stable list nested records",
        include_str!("fixtures/spec_049/stable-list-server-multiple.hex"),
    ),
    (
        0x0273,
        "stable result",
        include_str!("fixtures/spec_049/stable-result-raw.hex"),
    ),
    (
        0x02AF,
        "pet broken empty",
        include_str!("fixtures/spec_049/smsg-pet-broken-empty.hex"),
    ),
    (
        0x02C6,
        "pet action feedback with spell",
        include_str!("fixtures/spec_049/pet-action-feedback-spell-max.hex"),
    ),
    (
        0x0324,
        "pet action sound",
        include_str!("fixtures/spec_049/pet-action-sound-raw.hex"),
    ),
    (
        0x0325,
        "pet dismiss sound raw float words",
        include_str!("fixtures/spec_049/pet-dismiss-sound-float-bits.hex"),
    ),
    (
        0x0475,
        "pet renameable empty",
        include_str!("fixtures/spec_049/pet-renameable-empty.hex"),
    ),
    (
        0x0492,
        "pet combo points packed GUIDs",
        include_str!("fixtures/spec_049/pet-combo-points-multiple.hex"),
    ),
    (
        0x0499,
        "pet learned spell",
        include_str!("fixtures/spec_049/pet-learned-spell-raw.hex"),
    ),
    (
        0x049A,
        "pet unlearned spell",
        include_str!("fixtures/spec_049/pet-unlearned-spell-max.hex"),
    ),
    (
        0x04AA,
        "pet GUID list",
        include_str!("fixtures/spec_049/pet-guids-multiple.hex"),
    ),
    (
        0x026F,
        "stable list active reuse",
        include_str!("fixtures/spec_049/stable-list-server-active-reuse.hex"),
    ),
    (
        0x026F,
        "stable list maximum row count",
        include_str!("fixtures/spec_049/stable-list-server-count-u8-max-active-reuse.hex"),
    ),
    (
        0x0053,
        "pet name query response maximum",
        include_str!("fixtures/spec_049/pet-name-query-response-max.hex"),
    ),
];

#[expect(
    clippy::expect_used,
    reason = "checked-in SPEC-049 fixture octets are valid hexadecimal"
)]
fn fixture(hex: &str) -> Vec<u8> {
    hex.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture octet is hexadecimal"))
        .collect()
}

fn client_variant_matches(opcode: u32, message: &ClientWorldMessage) -> bool {
    match opcode {
        0x0052 => matches!(message, ClientWorldMessage::PetNameQuery(_)),
        0x0174 => matches!(message, ClientWorldMessage::PetSetAction(_)),
        0x0175 => matches!(message, ClientWorldMessage::PetAction(_)),
        0x0176 => matches!(message, ClientWorldMessage::PetAbandon(_)),
        0x0177 => matches!(message, ClientWorldMessage::PetRename(_)),
        0x026B => matches!(message, ClientWorldMessage::PetCancelAura(_)),
        0x026F => matches!(message, ClientWorldMessage::ListStabledPetsClient(_)),
        0x0270 => matches!(message, ClientWorldMessage::StablePet(_)),
        0x0271 => matches!(message, ClientWorldMessage::UnstablePet(_)),
        0x0272 => matches!(message, ClientWorldMessage::BuyStableSlot(_)),
        0x0275 => matches!(message, ClientWorldMessage::StableSwapPet(_)),
        0x0279 => matches!(message, ClientWorldMessage::RequestPetInfo(_)),
        0x02EA => matches!(message, ClientWorldMessage::PetStopAttack(_)),
        0x02F3 => matches!(message, ClientWorldMessage::PetSpellAutocast(_)),
        0x047A => matches!(message, ClientWorldMessage::PetLearnTalent(_)),
        0x048D => matches!(message, ClientWorldMessage::DismissCritter(_)),
        _ => false,
    }
}

fn server_variant_matches(opcode: u16, payload: &ServerWorldPayload) -> bool {
    match opcode {
        0x001D => matches!(payload, ServerWorldPayload::SmsgPetGodMode(_)),
        0x0053 => matches!(payload, ServerWorldPayload::SmsgPetNameQueryResponse(_)),
        0x0173 => matches!(payload, ServerWorldPayload::SmsgPetTameFailure(_)),
        0x0178 => matches!(payload, ServerWorldPayload::SmsgPetNameInvalid(_)),
        0x0179 => matches!(payload, ServerWorldPayload::SmsgPetSpells(_)),
        0x017A => matches!(payload, ServerWorldPayload::SmsgPetMode(_)),
        0x026F => matches!(payload, ServerWorldPayload::SmsgListStabledPets(_)),
        0x0273 => matches!(payload, ServerWorldPayload::SmsgStableResult(_)),
        0x02AF => matches!(payload, ServerWorldPayload::SmsgPetBroken(_)),
        0x02C6 => matches!(payload, ServerWorldPayload::SmsgPetActionFeedback(_)),
        0x0324 => matches!(payload, ServerWorldPayload::SmsgPetActionSound(_)),
        0x0325 => matches!(payload, ServerWorldPayload::SmsgPetDismissSound(_)),
        0x0475 => matches!(payload, ServerWorldPayload::SmsgPetRenameable(_)),
        0x0492 => matches!(payload, ServerWorldPayload::SmsgPetUpdateComboPoints(_)),
        0x0499 => matches!(payload, ServerWorldPayload::SmsgPetLearnedSpell(_)),
        0x049A => matches!(payload, ServerWorldPayload::SmsgPetUnlearnedSpell(_)),
        0x04AA => matches!(payload, ServerWorldPayload::SmsgPetGuids(_)),
        _ => false,
    }
}

#[test]
fn admitted_pet_client_directions_route_exact_fixture_bodies() {
    let limits = WorldDecodeLimits::new(usize::MAX);
    for (raw_opcode, label, literal) in CLIENT_FIXTURES {
        let opcode = ClientOpcode::new(raw_opcode);
        let body = fixture(literal);
        let decoded = decode_client_body(opcode, &body, &limits)
            .expect("SPEC-049 client fixture routes through its owner codec");
        assert!(client_variant_matches(raw_opcode, &decoded), "{label}");
        assert_eq!(decoded.opcode(), opcode, "{label}");
        let encoded = decoded
            .encode_body(ZlibCompressionLevel::None)
            .expect("typed pet client body re-encodes");
        assert_eq!(encoded.len(), body.len(), "{label} exact body length");
        assert_eq!(encoded, body, "{label} exact body bytes");
    }
}

#[test]
fn admitted_pet_server_directions_route_and_preserve_compound_siblings() {
    let limits = WorldDecodeLimits::new(usize::MAX);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };
    for (raw_opcode, label, literal) in SERVER_FIXTURES {
        let opcode = ServerOpcode::new(raw_opcode);
        let body = fixture(literal);
        let decoded = decode_server_body(opcode, &body, &limits, &context)
            .expect("SPEC-049 server fixture routes through its owner codec");
        assert_eq!(decoded.opcode(), opcode, "{label}");
        let ServerWorldMessage::Payload(payload) = &decoded else {
            panic!("pet fixture decodes as one typed payload");
        };
        assert!(server_variant_matches(raw_opcode, payload), "{label}");
        let encoded = decoded
            .encode_body(ZlibCompressionLevel::None)
            .expect("typed pet server body re-encodes");
        assert_eq!(encoded.len(), body.len(), "{label} exact body length");
        assert_eq!(encoded, body, "{label} exact body bytes");

        let mut compound_body = Vec::with_capacity(body.len().saturating_add(4));
        compound_body.extend_from_slice(&raw_opcode.to_le_bytes());
        compound_body.extend_from_slice(&body);
        compound_body.extend_from_slice(&SmsgLogoutComplete::OPCODE.to_le_bytes());
        let compound = SmsgMultiplePackets::decode_body(&compound_body)
            .expect("pet codec ends at owner-defined compound boundary");
        let sequence = compound.sequence(0).expect("root compound sequence exists");
        assert_eq!(sequence.len(), 2, "{label}");
        assert!(
            server_variant_matches(raw_opcode, sequence.first().expect("pet child exists")),
            "{label}"
        );
        assert!(matches!(
            sequence.get(1),
            Some(ServerWorldPayload::SmsgLogoutComplete(_))
        ));
    }
}
