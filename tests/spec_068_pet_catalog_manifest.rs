//! Manifest-driven SPEC-048/SPEC-049 public-dispatch witnesses.

#![expect(
    clippy::expect_used,
    reason = "manifest rows and fixture literals are checked-in test data"
)]

use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::world::envelope::{ServerDecodeContext, WorldDecodeLimits};
use wrath_protocol::world::framing::{decode_client_body, decode_server_body};
use wrath_protocol::world::opcode::{ClientOpcode, ServerOpcode};

const MANIFEST: &str = include_str!("fixtures/spec_068/dispatch-manifest.tsv");
const HEADER: &str = "protocol_family\topcode_wire_width\topcode_value\tdirection\tpublic_payload_type\tdispatch_variant\towner_spec\tdecode_context\tencode_options\tfixture_refs";

struct Case {
    owner: &'static str,
    opcode: u16,
    direction: &'static str,
    module: &'static str,
    payload: &'static str,
    variant: &'static str,
    fixture_id: &'static str,
    fixture_path: &'static str,
    body: &'static str,
}

#[expect(
    clippy::too_many_arguments,
    reason = "fixture case keeps owner, direction, route, and literal mapping explicit"
)]
const fn case(
    owner: &'static str,
    opcode: u16,
    direction: &'static str,
    module: &'static str,
    payload: &'static str,
    variant: &'static str,
    fixture_id: &'static str,
    fixture_path: &'static str,
    body: &'static str,
) -> Case {
    Case {
        owner,
        opcode,
        direction,
        module,
        payload,
        variant,
        fixture_id,
        fixture_path,
        body,
    }
}

const CASES: [Case; 52] = [
    case(
        "SPEC-048",
        0x01BB,
        "C2S",
        "guild",
        "CmsgPetitionShowlist",
        "PetitionShowlist",
        "S048-01BB-CS-SHOWLIST",
        "tests/fixtures/spec_048/cmsg-showlist.hex",
        include_str!("fixtures/spec_048/cmsg-showlist.hex"),
    ),
    case(
        "SPEC-048",
        0x01BD,
        "C2S",
        "guild",
        "CmsgPetitionBuy",
        "PetitionBuy",
        "S048-01BD-CS-BUY-RECORD",
        "tests/fixtures/spec_048/cmsg-petition-buy.hex",
        include_str!("fixtures/spec_048/cmsg-petition-buy.hex"),
    ),
    case(
        "SPEC-048",
        0x01BE,
        "C2S",
        "guild",
        "CmsgPetitionShowSignatures",
        "PetitionShowSignatures",
        "S048-01BE-CS-SHOW-SIGNATURES",
        "tests/fixtures/spec_048/cmsg-show-signatures.hex",
        include_str!("fixtures/spec_048/cmsg-show-signatures.hex"),
    ),
    case(
        "SPEC-048",
        0x01C0,
        "C2S",
        "guild",
        "CmsgPetitionSign",
        "PetitionSign",
        "S048-01C0-CS-SIGN-RAW-SLOT",
        "tests/fixtures/spec_048/cmsg-petition-sign.hex",
        include_str!("fixtures/spec_048/cmsg-petition-sign.hex"),
    ),
    case(
        "SPEC-048",
        0x01C2,
        "C2S",
        "guild",
        "MsgPetitionDecline",
        "PetitionDeclineClient",
        "S048-01C2-MSG-DECLINE",
        "tests/fixtures/spec_048/msg-petition-decline.hex",
        include_str!("fixtures/spec_048/msg-petition-decline.hex"),
    ),
    case(
        "SPEC-048",
        0x01C3,
        "C2S",
        "guild",
        "CmsgOfferPetition",
        "OfferPetition",
        "S048-01C3-CS-OFFER-RAW-WORD",
        "tests/fixtures/spec_048/cmsg-offer-petition.hex",
        include_str!("fixtures/spec_048/cmsg-offer-petition.hex"),
    ),
    case(
        "SPEC-048",
        0x01C4,
        "C2S",
        "guild",
        "CmsgTurnInPetition",
        "TurnInPetition",
        "S048-01C4-CS-TURN-IN-GUID-ONLY",
        "tests/fixtures/spec_048/cmsg-turn-in-guild.hex",
        include_str!("fixtures/spec_048/cmsg-turn-in-guild.hex"),
    ),
    case(
        "SPEC-048",
        0x01C6,
        "C2S",
        "guild",
        "CmsgPetitionQuery",
        "PetitionQuery",
        "S048-01C6-CS-QUERY-RAW-KEY",
        "tests/fixtures/spec_048/cmsg-petition-query.hex",
        include_str!("fixtures/spec_048/cmsg-petition-query.hex"),
    ),
    case(
        "SPEC-048",
        0x01F2,
        "C2S",
        "guild",
        "MsgTabardVendorActivate",
        "TabardVendorActivateClient",
        "S048-01F2-MSG-TABARD-ACTIVATE",
        "tests/fixtures/spec_048/msg-tabard-activate.hex",
        include_str!("fixtures/spec_048/msg-tabard-activate.hex"),
    ),
    case(
        "SPEC-048",
        0x02C1,
        "C2S",
        "guild",
        "MsgPetitionRename",
        "PetitionRenameClient",
        "S048-02C1-MSG-RENAME-RAW-BYTES",
        "tests/fixtures/spec_048/msg-petition-rename.hex",
        include_str!("fixtures/spec_048/msg-petition-rename.hex"),
    ),
    case(
        "SPEC-048",
        0x01BC,
        "S2C",
        "guild",
        "SmsgPetitionShowlist",
        "SmsgPetitionShowlist",
        "S048-01BC-SC-SHOWLIST-EMPTY",
        "tests/fixtures/spec_048/smsg-showlist-empty.hex",
        include_str!("fixtures/spec_048/smsg-showlist-empty.hex"),
    ),
    case(
        "SPEC-048",
        0x01BF,
        "S2C",
        "guild",
        "SmsgPetitionShowSignatures",
        "SmsgPetitionShowSignatures",
        "S048-01BF-SC-SIGNATURES-EMPTY",
        "tests/fixtures/spec_048/smsg-signatures-empty.hex",
        include_str!("fixtures/spec_048/smsg-signatures-empty.hex"),
    ),
    case(
        "SPEC-048",
        0x01C1,
        "S2C",
        "guild",
        "SmsgPetitionSignResults",
        "SmsgPetitionSignResults",
        "S048-01C1-SC-SIGN-UNKNOWN-RESULT",
        "tests/fixtures/spec_048/smsg-sign-results.hex",
        include_str!("fixtures/spec_048/smsg-sign-results.hex"),
    ),
    case(
        "SPEC-048",
        0x01C2,
        "S2C",
        "guild",
        "MsgPetitionDecline",
        "SmsgPetitionDecline",
        "S048-01C2-MSG-DECLINE",
        "tests/fixtures/spec_048/msg-petition-decline.hex",
        include_str!("fixtures/spec_048/msg-petition-decline.hex"),
    ),
    case(
        "SPEC-048",
        0x01C5,
        "S2C",
        "guild",
        "SmsgTurnInPetitionResults",
        "SmsgTurnInPetitionResults",
        "S048-01C5-SC-TURN-IN-UNKNOWN-RESULT",
        "tests/fixtures/spec_048/smsg-turn-in-results.hex",
        include_str!("fixtures/spec_048/smsg-turn-in-results.hex"),
    ),
    case(
        "SPEC-048",
        0x01C7,
        "S2C",
        "guild",
        "SmsgPetitionQueryResponse",
        "SmsgPetitionQueryResponse",
        "S048-01C7-SC-QUERY-CHOICE-STRINGS",
        "tests/fixtures/spec_048/smsg-petition-query-response.hex",
        include_str!("fixtures/spec_048/smsg-petition-query-response.hex"),
    ),
    case(
        "SPEC-048",
        0x01F2,
        "S2C",
        "guild",
        "MsgTabardVendorActivate",
        "SmsgTabardVendorActivate",
        "S048-01F2-MSG-TABARD-ACTIVATE",
        "tests/fixtures/spec_048/msg-tabard-activate.hex",
        include_str!("fixtures/spec_048/msg-tabard-activate.hex"),
    ),
    case(
        "SPEC-048",
        0x02C1,
        "S2C",
        "guild",
        "MsgPetitionRename",
        "SmsgPetitionRename",
        "S048-02C1-MSG-RENAME-RAW-BYTES",
        "tests/fixtures/spec_048/msg-petition-rename.hex",
        include_str!("fixtures/spec_048/msg-petition-rename.hex"),
    ),
    case(
        "SPEC-048",
        0x038F,
        "S2C",
        "guild",
        "SmsgOfferPetitionError",
        "SmsgOfferPetitionError",
        "S048-038F-SC-OFFER-ERROR-GUID",
        "tests/fixtures/spec_048/smsg-offer-petition-error.hex",
        include_str!("fixtures/spec_048/smsg-offer-petition-error.hex"),
    ),
    case(
        "SPEC-049",
        0x0052,
        "C2S",
        "pet",
        "CmsgPetNameQuery",
        "PetNameQuery",
        "S049-0052-CS-PET-NAME-QUERY-FULL-GUID-READ",
        "tests/fixtures/spec_049/pet-name-query-full-guid.hex",
        include_str!("fixtures/spec_049/pet-name-query-full-guid.hex"),
    ),
    case(
        "SPEC-049",
        0x0174,
        "C2S",
        "pet",
        "CmsgPetSetAction",
        "PetSetAction",
        "S049-0174-CS-PET-SET-ACTION-SINGLE-ZERO-READ",
        "tests/fixtures/spec_049/pet-set-action-single-zero.hex",
        include_str!("fixtures/spec_049/pet-set-action-single-zero.hex"),
    ),
    case(
        "SPEC-049",
        0x0175,
        "C2S",
        "pet",
        "CmsgPetAction",
        "PetAction",
        "S049-0175-CS-PET-ACTION-PACKED-TARGET-READ",
        "tests/fixtures/spec_049/pet-action-packed-target.hex",
        include_str!("fixtures/spec_049/pet-action-packed-target.hex"),
    ),
    case(
        "SPEC-049",
        0x0176,
        "C2S",
        "pet",
        "CmsgPetAbandon",
        "PetAbandon",
        "S049-0176-CS-PET-ABANDON-GUID-READ",
        "tests/fixtures/spec_049/pet-abandon-guid.hex",
        include_str!("fixtures/spec_049/pet-abandon-guid.hex"),
    ),
    case(
        "SPEC-049",
        0x0177,
        "C2S",
        "pet",
        "CmsgPetRename",
        "PetRename",
        "S049-0177-CS-PET-RENAME-INCLUDED-READ",
        "tests/fixtures/spec_049/pet-rename-included.hex",
        include_str!("fixtures/spec_049/pet-rename-included.hex"),
    ),
    case(
        "SPEC-049",
        0x026B,
        "C2S",
        "pet",
        "CmsgPetCancelAura",
        "PetCancelAura",
        "S049-026B-CS-PET-CANCEL-AURA-RAW-READ",
        "tests/fixtures/spec_049/pet-cancel-aura-raw.hex",
        include_str!("fixtures/spec_049/pet-cancel-aura-raw.hex"),
    ),
    case(
        "SPEC-049",
        0x026F,
        "C2S",
        "pet",
        "CmsgListStabledPets",
        "ListStabledPetsClient",
        "S049-026F-CS-STABLE-LIST-CLIENT-READ",
        "tests/fixtures/spec_049/stable-list-client.hex",
        include_str!("fixtures/spec_049/stable-list-client.hex"),
    ),
    case(
        "SPEC-049",
        0x0270,
        "C2S",
        "pet",
        "CmsgStablePet",
        "StablePet",
        "S049-0270-CS-STABLE-PET-REQUEST-READ",
        "tests/fixtures/spec_049/stable-pet-request.hex",
        include_str!("fixtures/spec_049/stable-pet-request.hex"),
    ),
    case(
        "SPEC-049",
        0x0271,
        "C2S",
        "pet",
        "CmsgUnstablePet",
        "UnstablePet",
        "S049-0271-CS-STABLE-UNSTABLE-PET-READ",
        "tests/fixtures/spec_049/stable-unstable-pet.hex",
        include_str!("fixtures/spec_049/stable-unstable-pet.hex"),
    ),
    case(
        "SPEC-049",
        0x0272,
        "C2S",
        "pet",
        "CmsgBuyStableSlot",
        "BuyStableSlot",
        "S049-0272-CS-STABLE-BUY-SLOT-READ",
        "tests/fixtures/spec_049/stable-buy-slot.hex",
        include_str!("fixtures/spec_049/stable-buy-slot.hex"),
    ),
    case(
        "SPEC-049",
        0x0275,
        "C2S",
        "pet",
        "CmsgStableSwapPet",
        "StableSwapPet",
        "S049-0275-CS-STABLE-SWAP-PET-READ",
        "tests/fixtures/spec_049/stable-swap-pet.hex",
        include_str!("fixtures/spec_049/stable-swap-pet.hex"),
    ),
    case(
        "SPEC-049",
        0x0279,
        "C2S",
        "pet",
        "CmsgRequestPetInfo",
        "RequestPetInfo",
        "S049-0279-CS-CMSG-REQUEST-PET-INFO-EMPTY-READ",
        "tests/fixtures/spec_049/cmsg-request-pet-info-empty.hex",
        include_str!("fixtures/spec_049/cmsg-request-pet-info-empty.hex"),
    ),
    case(
        "SPEC-049",
        0x02EA,
        "C2S",
        "pet",
        "CmsgPetStopAttack",
        "PetStopAttack",
        "S049-02EA-CS-PET-STOP-ATTACK-GUID-READ",
        "tests/fixtures/spec_049/pet-stop-attack-guid.hex",
        include_str!("fixtures/spec_049/pet-stop-attack-guid.hex"),
    ),
    case(
        "SPEC-049",
        0x02F3,
        "C2S",
        "pet",
        "CmsgPetSpellAutocast",
        "PetSpellAutocast",
        "S049-02F3-CS-PET-SPELL-AUTOCAST-TRUE-READ",
        "tests/fixtures/spec_049/pet-spell-autocast-true.hex",
        include_str!("fixtures/spec_049/pet-spell-autocast-true.hex"),
    ),
    case(
        "SPEC-049",
        0x047A,
        "C2S",
        "pet",
        "CmsgPetLearnTalent",
        "PetLearnTalent",
        "S049-047A-CS-PET-LEARN-TALENT-RAW-READ",
        "tests/fixtures/spec_049/pet-learn-talent-raw.hex",
        include_str!("fixtures/spec_049/pet-learn-talent-raw.hex"),
    ),
    case(
        "SPEC-049",
        0x048D,
        "C2S",
        "pet",
        "CmsgDismissCritter",
        "DismissCritter",
        "S049-048D-CS-DISMISS-CRITTER-GUID-READ",
        "tests/fixtures/spec_049/dismiss-critter-guid.hex",
        include_str!("fixtures/spec_049/dismiss-critter-guid.hex"),
    ),
    case(
        "SPEC-049",
        0x001D,
        "S2C",
        "pet",
        "SmsgPetGodMode",
        "SmsgPetGodMode",
        "S049-001D-SC-PET-GODMODE-RAW-READ",
        "tests/fixtures/spec_049/pet-godmode-raw.hex",
        include_str!("fixtures/spec_049/pet-godmode-raw.hex"),
    ),
    case(
        "SPEC-049",
        0x0053,
        "S2C",
        "pet",
        "SmsgPetNameQueryResponse",
        "SmsgPetNameQueryResponse",
        "S049-0053-SC-PET-NAME-QUERY-RESPONSE-EMPTY-READ",
        "tests/fixtures/spec_049/pet-name-query-response-empty.hex",
        include_str!("fixtures/spec_049/pet-name-query-response-empty.hex"),
    ),
    case(
        "SPEC-049",
        0x0173,
        "S2C",
        "pet",
        "SmsgPetTameFailure",
        "SmsgPetTameFailure",
        "S049-0173-SC-PET-TAME-FAILURE-RAW-READ",
        "tests/fixtures/spec_049/pet-tame-failure-raw.hex",
        include_str!("fixtures/spec_049/pet-tame-failure-raw.hex"),
    ),
    case(
        "SPEC-049",
        0x0178,
        "S2C",
        "pet",
        "SmsgPetNameInvalid",
        "SmsgPetNameInvalid",
        "S049-0178-SC-PET-NAME-INVALID-RAW-INCLUDED-READ",
        "tests/fixtures/spec_049/pet-name-invalid-raw-included.hex",
        include_str!("fixtures/spec_049/pet-name-invalid-raw-included.hex"),
    ),
    case(
        "SPEC-049",
        0x0179,
        "S2C",
        "pet",
        "SmsgPetSpells",
        "SmsgPetSpells",
        "S049-0179-SC-PET-SPELLS-REMOVE-ZERO-READ",
        "tests/fixtures/spec_049/pet-spells-remove-zero.hex",
        include_str!("fixtures/spec_049/pet-spells-remove-zero.hex"),
    ),
    case(
        "SPEC-049",
        0x017A,
        "S2C",
        "pet",
        "SmsgPetMode",
        "SmsgPetMode",
        "S049-017A-SC-PET-MODE-RAW-READ",
        "tests/fixtures/spec_049/pet-mode-raw.hex",
        include_str!("fixtures/spec_049/pet-mode-raw.hex"),
    ),
    case(
        "SPEC-049",
        0x026F,
        "S2C",
        "pet",
        "SmsgListStabledPets",
        "SmsgListStabledPets",
        "S049-026F-SC-STABLE-LIST-SERVER-EMPTY-READ",
        "tests/fixtures/spec_049/stable-list-server-empty.hex",
        include_str!("fixtures/spec_049/stable-list-server-empty.hex"),
    ),
    case(
        "SPEC-049",
        0x0273,
        "S2C",
        "pet",
        "SmsgStableResult",
        "SmsgStableResult",
        "S049-0273-SC-STABLE-RESULT-RAW-READ",
        "tests/fixtures/spec_049/stable-result-raw.hex",
        include_str!("fixtures/spec_049/stable-result-raw.hex"),
    ),
    case(
        "SPEC-049",
        0x02AF,
        "S2C",
        "pet",
        "SmsgPetBroken",
        "SmsgPetBroken",
        "S049-02AF-SC-SMSG-PET-BROKEN-EMPTY-READ",
        "tests/fixtures/spec_049/smsg-pet-broken-empty.hex",
        include_str!("fixtures/spec_049/smsg-pet-broken-empty.hex"),
    ),
    case(
        "SPEC-049",
        0x02C6,
        "S2C",
        "pet",
        "SmsgPetActionFeedback",
        "SmsgPetActionFeedback",
        "S049-02C6-SC-PET-ACTION-FEEDBACK-SPELL-MAX-READ",
        "tests/fixtures/spec_049/pet-action-feedback-spell-max.hex",
        include_str!("fixtures/spec_049/pet-action-feedback-spell-max.hex"),
    ),
    case(
        "SPEC-049",
        0x0324,
        "S2C",
        "pet",
        "SmsgPetActionSound",
        "SmsgPetActionSound",
        "S049-0324-SC-PET-ACTION-SOUND-RAW-READ",
        "tests/fixtures/spec_049/pet-action-sound-raw.hex",
        include_str!("fixtures/spec_049/pet-action-sound-raw.hex"),
    ),
    case(
        "SPEC-049",
        0x0325,
        "S2C",
        "pet",
        "SmsgPetDismissSound",
        "SmsgPetDismissSound",
        "S049-0325-SC-PET-DISMISS-SOUND-FLOAT-BITS-READ",
        "tests/fixtures/spec_049/pet-dismiss-sound-float-bits.hex",
        include_str!("fixtures/spec_049/pet-dismiss-sound-float-bits.hex"),
    ),
    case(
        "SPEC-049",
        0x0475,
        "S2C",
        "pet",
        "SmsgPetRenameable",
        "SmsgPetRenameable",
        "S049-0475-SC-PET-RENAMEABLE-EMPTY-READ",
        "tests/fixtures/spec_049/pet-renameable-empty.hex",
        include_str!("fixtures/spec_049/pet-renameable-empty.hex"),
    ),
    case(
        "SPEC-049",
        0x0492,
        "S2C",
        "pet",
        "SmsgPetUpdateComboPoints",
        "SmsgPetUpdateComboPoints",
        "S049-0492-SC-PET-COMBO-POINTS-MULTIPLE-READ",
        "tests/fixtures/spec_049/pet-combo-points-multiple.hex",
        include_str!("fixtures/spec_049/pet-combo-points-multiple.hex"),
    ),
    case(
        "SPEC-049",
        0x0499,
        "S2C",
        "pet",
        "SmsgPetLearnedSpell",
        "SmsgPetLearnedSpell",
        "S049-0499-SC-PET-LEARNED-SPELL-RAW-READ",
        "tests/fixtures/spec_049/pet-learned-spell-raw.hex",
        include_str!("fixtures/spec_049/pet-learned-spell-raw.hex"),
    ),
    case(
        "SPEC-049",
        0x049A,
        "S2C",
        "pet",
        "SmsgPetUnlearnedSpell",
        "SmsgPetUnlearnedSpell",
        "S049-049A-SC-PET-UNLEARNED-SPELL-MAX-READ",
        "tests/fixtures/spec_049/pet-unlearned-spell-max.hex",
        include_str!("fixtures/spec_049/pet-unlearned-spell-max.hex"),
    ),
    case(
        "SPEC-049",
        0x04AA,
        "S2C",
        "pet",
        "SmsgPetGuids",
        "SmsgPetGuids",
        "S049-04AA-SC-PET-GUIDS-MULTIPLE-READ",
        "tests/fixtures/spec_049/pet-guids-multiple.hex",
        include_str!("fixtures/spec_049/pet-guids-multiple.hex"),
    ),
];

fn body(hex: &str) -> Vec<u8> {
    hex.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture octet is hexadecimal"))
        .collect()
}

#[test]
fn every_spec_048_and_spec_049_manifest_direction_dispatches_its_owner_fixture() {
    let limits = WorldDecodeLimits::new(usize::MAX);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };
    let mut lines = MANIFEST
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'));
    assert_eq!(lines.next(), Some(HEADER));
    let rows: Vec<Vec<&str>> = lines.map(|line| line.split('\t').collect()).collect();

    for case in &CASES {
        let expected_opcode = format!("0x{:04X}", case.opcode);
        let expected_payload = format!(
            "wrath_protocol::world::messages::{}::{}",
            case.module, case.payload
        );
        let expected_variant = match case.direction {
            "C2S" => format!(
                "wrath_protocol::world::framing::ClientWorldMessage::{}",
                case.variant
            ),
            "S2C" => format!(
                "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::{}",
                case.variant
            ),
            direction => panic!("unexpected direction {direction}"),
        };
        let matching_rows: Vec<_> = rows
            .iter()
            .filter(|row| {
                row.len() == 10
                    && row[6] == case.owner
                    && row[2] == expected_opcode
                    && row[3] == case.direction
            })
            .collect();
        assert_eq!(matching_rows.len(), 1, "{} {expected_opcode}", case.owner);
        let row = matching_rows[0];
        assert_eq!(row[0], "world");
        assert_eq!(row[1], if case.direction == "C2S" { "32" } else { "16" });
        assert_eq!(row[4], expected_payload);
        assert_eq!(row[5], expected_variant);
        assert_eq!(row[7], "none");
        assert_eq!(row[8], "ZlibCompressionLevel::None");
        assert_eq!(row[9], format!("{}@{}", case.fixture_id, case.fixture_path));

        let bytes = body(case.body);
        match case.direction {
            "C2S" => {
                let opcode = ClientOpcode::new(u32::from(case.opcode));
                let message = decode_client_body(opcode, &bytes, &limits)
                    .expect("manifest client fixture dispatches");
                assert_eq!(message.opcode(), opcode);
                assert!(format!("{message:?}").starts_with(&format!("{}(", case.variant)));
                assert_eq!(
                    message
                        .encode_body(ZlibCompressionLevel::None)
                        .expect("manifest client message encodes"),
                    bytes
                );
            }
            "S2C" => {
                let opcode = ServerOpcode::new(case.opcode);
                let message = decode_server_body(opcode, &bytes, &limits, &context)
                    .expect("manifest server fixture dispatches");
                assert_eq!(message.opcode(), opcode);
                let wrath_protocol::world::framing::ServerWorldMessage::Payload(payload) = &message
                else {
                    panic!("owner fixture decodes as one typed payload");
                };
                assert!(format!("{payload:?}").starts_with(&format!("{}(", case.variant)));
                assert_eq!(
                    message
                        .encode_body(ZlibCompressionLevel::None)
                        .expect("manifest server message encodes"),
                    bytes
                );
            }
            direction => panic!("unexpected direction {direction}"),
        }
    }
    assert_eq!(CASES.len(), 52);
}
