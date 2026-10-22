//! SPEC-040 quest message codec and evidence regressions.

use proptest::{collection, prop_assert, prop_assert_eq, proptest};
use wrath_protocol::codec::ReadError;
use wrath_protocol::types::{F32Bits, Guid, PrimitiveError, Vector2, WireCString};
use wrath_protocol::world::messages::quest::{
    CmsgPushQuestToParty, CmsgQueryQuestsCompleted, CmsgQuestConfirmAccept, CmsgQuestPoiQuery,
    CmsgQuestPushResult, CmsgQuestQuery, CmsgQuestgiverAcceptQuest, CmsgQuestgiverChooseReward,
    CmsgQuestgiverCompleteQuest, CmsgQuestgiverHello, CmsgQuestgiverQueryQuest,
    CmsgQuestgiverRequestReward, CmsgQuestgiverStatusMultipleQuery, CmsgQuestgiverStatusQuery,
    QuestDetailsEmote, QuestError, QuestGiverReward, QuestGiverStatusReport, QuestItemRequirement,
    QuestItemReward, QuestListEntry, QuestObjective, QuestOfferEmote, QuestPoi, QuestPoiList,
    QuestPoiPoint, QuestRequiredItem, SmsgQueryQuestsCompletedResponse, SmsgQuestConfirmAccept,
    SmsgQuestForceRemove, SmsgQuestLogFull, SmsgQuestPoiQueryResponse, SmsgQuestPushResult,
    SmsgQuestQueryResponse, SmsgQuestUpdateAddKill, SmsgQuestUpdateComplete, SmsgQuestUpdateFailed,
    SmsgQuestUpdateFailedTimer, SmsgQuestgiverOfferReward, SmsgQuestgiverQuestComplete,
    SmsgQuestgiverQuestDetails, SmsgQuestgiverQuestFailed, SmsgQuestgiverQuestInvalid,
    SmsgQuestgiverQuestList, SmsgQuestgiverRequestItems, SmsgQuestgiverStatus,
    SmsgQuestgiverStatusMultiple,
};
use wrath_protocol::world::opcode::{CodecStatus, opcode_info};

#[expect(
    clippy::unwrap_used,
    reason = "checked-in fixture literals contain valid hexadecimal octets"
)]
fn fixture(text: &str) -> Vec<u8> {
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).unwrap())
        .collect()
}

fn is_incomplete(error: &QuestError) -> bool {
    matches!(
        error,
        QuestError::Read(ReadError::Truncated { .. } | ReadError::MissingTerminator { .. })
            | QuestError::CountInfeasible { .. }
            | QuestError::Primitive(PrimitiveError::Read(
                ReadError::Truncated { .. } | ReadError::MissingTerminator { .. }
            ))
    )
}

#[expect(
    clippy::unwrap_used,
    reason = "fixture string literals are checked for NUL exclusion by constructor"
)]
fn wire_string(bytes: &[u8]) -> WireCString {
    WireCString::try_from_bytes(bytes).unwrap()
}

#[expect(
    clippy::unwrap_used,
    reason = "fixture prefix slices are bounded by their explicit lengths"
)]
fn assert_quest_query_boundaries(bytes: &[u8]) {
    for end in 0..bytes.len() {
        let prefix = bytes.get(..end).unwrap();
        assert!(
            SmsgQuestQueryResponse::decode_body(prefix).is_err_and(|error| is_incomplete(&error)),
            "prefix {end}"
        );
    }
    let mut trailing = bytes.to_vec();
    trailing.push(0xEE);
    assert!(matches!(
        SmsgQuestQueryResponse::decode_body(&trailing),
        Err(QuestError::Read(ReadError::TrailingBytes { .. }))
    ));
}

#[expect(
    clippy::unwrap_used,
    reason = "fixture prefix slices are bounded by their explicit lengths"
)]
fn assert_fixed_boundaries<T>(bytes: &[u8], decode: fn(&[u8]) -> Result<T, QuestError>) {
    for end in 0..bytes.len() {
        let prefix = bytes.get(..end).unwrap();
        assert!(
            decode(prefix).is_err_and(|error| is_incomplete(&error)),
            "prefix {end}"
        );
    }
    let mut trailing = bytes.to_vec();
    trailing.push(0xEE);
    assert!(matches!(
        decode(&trailing),
        Err(QuestError::Read(ReadError::TrailingBytes { .. }))
    ));
}

#[test]
fn questgiver_request_items_preserves_candidate_signed_count_branch_and_fields() {
    let bytes = fixture(include_str!(
        "fixtures/spec_040/questgiver-request-items-one-record.hex"
    ));
    let expected = SmsgQuestgiverRequestItems::try_new(
        Guid::new(0x1122_3344_5566_7788),
        0xAABB_CCDD,
        wire_string(b"Hi"),
        wire_string(b"Need"),
        0x0102_0304,
        0x1122_3344,
        0xFEDC_BA98,
        0xA1B2_C3D4,
        0x5566_7788,
        0x0A0B_0C0D,
        1,
        vec![QuestItemRequirement {
            item_id: 0x1234_5678,
            item_count: 0x9ABC_DEF0,
            item_display_id: 0x8765_4321,
        }],
        3,
        4,
        8,
        0x10,
    )
    .unwrap();
    let decoded = SmsgQuestgiverRequestItems::decode_body(&bytes).unwrap();
    assert_eq!(SmsgQuestgiverRequestItems::OPCODE, 0x018B);
    assert_eq!(decoded, expected);
    assert_eq!(decoded.npc(), Guid::new(0x1122_3344_5566_7788));
    assert_eq!(decoded.quest_id(), 0xAABB_CCDD);
    assert_eq!(decoded.title().as_bytes(), b"Hi");
    assert_eq!(decoded.request_items_text().as_bytes(), b"Need");
    assert_eq!(decoded.auto_finish(), 0xFEDC_BA98);
    assert_eq!(decoded.flags1(), 0xA1B2_C3D4);
    assert_eq!(decoded.required_items().len(), 1);
    assert_eq!(decoded.trailing_flags(), [4, 8, 0x10]);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_fixed_boundaries(&bytes, SmsgQuestgiverRequestItems::decode_body);

    let zero_count = fixture(include_str!(
        "fixtures/spec_040/questgiver-request-items-zero-records.hex"
    ));
    let zero_decoded = SmsgQuestgiverRequestItems::decode_body(&zero_count).unwrap();
    assert_eq!(zero_decoded.required_item_count(), 0);
    assert_eq!(zero_decoded.required_items(), []);
    assert_eq!(zero_decoded.encode_body().unwrap(), zero_count);

    let highbit_count = fixture(include_str!(
        "fixtures/spec_040/questgiver-request-items-highbit-count.hex"
    ));
    let highbit_decoded = SmsgQuestgiverRequestItems::decode_body(&highbit_count).unwrap();
    assert_eq!(highbit_decoded.required_item_count(), 0x8000_0000);
    assert_eq!(highbit_decoded.required_items(), []);
    assert_eq!(highbit_decoded.completable(), 0x4433_2211);
    assert_eq!(
        highbit_decoded.trailing_flags(),
        [0x8877_6655, 0xCCBB_AA99, 0x10FF_EEDD]
    );
    assert_eq!(highbit_decoded.encode_body().unwrap(), highbit_count);

    let infeasible = fixture(include_str!(
        "fixtures/spec_040/questgiver-request-items-count-max-no-records.hex"
    ));
    assert!(matches!(
        SmsgQuestgiverRequestItems::decode_body(&infeasible),
        Err(QuestError::CountInfeasible {
            count: 0x7FFF_FFFF,
            ..
        })
    ));
    assert!(matches!(
        SmsgQuestgiverRequestItems::try_new(
            Guid::new(1),
            1,
            wire_string(b""),
            wire_string(b""),
            0,
            0,
            0,
            0,
            0,
            0,
            0x8000_0000,
            vec![QuestItemRequirement::default()],
            0,
            0,
            0,
            0,
        ),
        Err(QuestError::CountContentMismatch { .. })
    ));
}

#[test]
fn fixed_quest_requests_match_independent_literals() {
    let bytes = fixture(include_str!("fixtures/spec_040/quest-query-request.hex"));
    let expected = CmsgQuestQuery {
        quest_id: 0x1234_5678,
    };
    let decoded = CmsgQuestQuery::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_fixed_boundaries(&bytes, CmsgQuestQuery::decode_body);

    let bytes = fixture(include_str!(
        "fixtures/spec_040/questgiver-status-query.hex"
    ));
    let expected = CmsgQuestgiverStatusQuery {
        guid: Guid::new(0x1122_3344_5566_7788),
    };
    let decoded = CmsgQuestgiverStatusQuery::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_fixed_boundaries(&bytes, CmsgQuestgiverStatusQuery::decode_body);

    let bytes = fixture(include_str!("fixtures/spec_040/questgiver-hello.hex"));
    let expected = CmsgQuestgiverHello {
        guid: Guid::new(0x8877_6655_4433_2211),
    };
    let decoded = CmsgQuestgiverHello::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_fixed_boundaries(&bytes, CmsgQuestgiverHello::decode_body);

    let bytes = fixture(include_str!(
        "fixtures/spec_040/questgiver-query-quest-raw-byte.hex"
    ));
    let expected = CmsgQuestgiverQueryQuest {
        guid: Guid::new(0x0102_0304_0506_0708),
        quest_id: 0xA1B2_C3D4,
        unknown: 0xFE,
    };
    let decoded = CmsgQuestgiverQueryQuest::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_fixed_boundaries(&bytes, CmsgQuestgiverQueryQuest::decode_body);

    let bytes = fixture(include_str!(
        "fixtures/spec_040/questgiver-accept-raw-word.hex"
    ));
    let expected = CmsgQuestgiverAcceptQuest {
        guid: Guid::new(0x0102_0304_0506_0708),
        quest_id: 0x1122_3344,
        unknown: 0xDEAD_BEEF,
    };
    let decoded = CmsgQuestgiverAcceptQuest::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_fixed_boundaries(&bytes, CmsgQuestgiverAcceptQuest::decode_body);

    let bytes = fixture(include_str!(
        "fixtures/spec_040/questgiver-complete-request.hex"
    ));
    let expected = CmsgQuestgiverCompleteQuest {
        guid: Guid::new(0x1122_3344_5566_7788),
        quest_id: 0x5566_7788,
    };
    let decoded = CmsgQuestgiverCompleteQuest::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_fixed_boundaries(&bytes, CmsgQuestgiverCompleteQuest::decode_body);

    let bytes = fixture(include_str!(
        "fixtures/spec_040/questgiver-request-reward.hex"
    ));
    let expected = CmsgQuestgiverRequestReward {
        guid: Guid::new(0x8877_6655_4433_2211),
        quest_id: 0xA1B2_C3D4,
    };
    let decoded = CmsgQuestgiverRequestReward::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_fixed_boundaries(&bytes, CmsgQuestgiverRequestReward::decode_body);

    let bytes = fixture(include_str!(
        "fixtures/spec_040/questgiver-choose-reward-raw-index.hex"
    ));
    let expected = CmsgQuestgiverChooseReward {
        guid: Guid::new(0x0102_0304_0506_0708),
        quest_id: 0x1122_3344,
        reward: u32::MAX,
    };
    let decoded = CmsgQuestgiverChooseReward::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_fixed_boundaries(&bytes, CmsgQuestgiverChooseReward::decode_body);
}

#[test]
fn confirm_accept_push_party_and_directional_push_results_match_native_bodies() {
    let bytes = fixture(include_str!(
        "fixtures/spec_040/quest-confirm-accept-request.hex"
    ));
    let expected = CmsgQuestConfirmAccept {
        quest_id: 0xDEAD_BEEF,
    };
    let decoded = CmsgQuestConfirmAccept::decode_body(&bytes).unwrap();
    assert_eq!(CmsgQuestConfirmAccept::OPCODE, 0x019B);
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_fixed_boundaries(&bytes, CmsgQuestConfirmAccept::decode_body);

    let bytes = fixture(include_str!(
        "fixtures/spec_040/quest-confirm-accept-response.hex"
    ));
    let expected = SmsgQuestConfirmAccept {
        quest_id: 0x1234_5678,
        quest_title: wire_string(&[b'Q', 0xFF]),
        player_guid: Guid::new(0x0123_4567_89AB_CDEF),
    };
    let decoded = SmsgQuestConfirmAccept::decode_body(&bytes).unwrap();
    assert_eq!(SmsgQuestConfirmAccept::OPCODE, 0x019C);
    assert_eq!(decoded, expected);
    assert_eq!(decoded.quest_title.as_bytes(), [b'Q', 0xFF]);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_fixed_boundaries(&bytes, SmsgQuestConfirmAccept::decode_body);

    let bytes = fixture(include_str!(
        "fixtures/spec_040/quest-push-to-party-request.hex"
    ));
    let expected = CmsgPushQuestToParty {
        quest_id: 0x89AB_CDEF,
    };
    let decoded = CmsgPushQuestToParty::decode_body(&bytes).unwrap();
    assert_eq!(CmsgPushQuestToParty::OPCODE, 0x019D);
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_fixed_boundaries(&bytes, CmsgPushQuestToParty::decode_body);

    let bytes = fixture(include_str!(
        "fixtures/spec_040/quest-push-result-client-to-server.hex"
    ));
    let expected = CmsgQuestPushResult {
        guid: Guid::new(0x1122_3344_5566_7788),
        quest_id: 0xA1B2_C3D4,
        result: 0xFE,
    };
    let decoded = CmsgQuestPushResult::decode_body(&bytes).unwrap();
    assert_eq!(CmsgQuestPushResult::OPCODE, 0x0276);
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_fixed_boundaries(&bytes, CmsgQuestPushResult::decode_body);

    let bytes = fixture(include_str!(
        "fixtures/spec_040/quest-push-result-server-to-client.hex"
    ));
    let expected = SmsgQuestPushResult {
        guid: Guid::new(0x8877_6655_4433_2211),
        result: 0x0B,
    };
    let decoded = SmsgQuestPushResult::decode_body(&bytes).unwrap();
    assert_eq!(SmsgQuestPushResult::OPCODE, 0x0276);
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_fixed_boundaries(&bytes, SmsgQuestPushResult::decode_body);
}

#[test]
fn quest_confirm_accept_title_respects_native_1024_byte_buffer() {
    let title_bytes = vec![b'Q'; 1023];
    let expected = SmsgQuestConfirmAccept {
        quest_id: 0x1234_5678,
        quest_title: wire_string(&title_bytes),
        player_guid: Guid::new(0x0123_4567_89AB_CDEF),
    };
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&expected.quest_id.to_le_bytes());
    bytes.extend_from_slice(&title_bytes);
    bytes.push(0);
    bytes.extend_from_slice(&expected.player_guid.value().to_le_bytes());
    let decoded = SmsgQuestConfirmAccept::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), 1036);
    assert_eq!(decoded.encode_body().unwrap(), bytes);

    let oversized_title = vec![b'Q'; 1024];
    let oversized = SmsgQuestConfirmAccept {
        quest_id: 0x1234_5678,
        quest_title: wire_string(&oversized_title),
        player_guid: Guid::new(0x0123_4567_89AB_CDEF),
    };
    assert!(matches!(
        oversized.encoded_body_len(),
        Err(QuestError::StringTooLong {
            field: "quest-confirm title",
            length: 1024,
            maximum: 1023,
        })
    ));
    assert!(matches!(
        oversized.encode_body(),
        Err(QuestError::StringTooLong {
            field: "quest-confirm title",
            length: 1024,
            maximum: 1023,
        })
    ));

    let mut oversized_bytes = Vec::new();
    oversized_bytes.extend_from_slice(&oversized.quest_id.to_le_bytes());
    oversized_bytes.extend_from_slice(&oversized_title);
    oversized_bytes.push(0);
    oversized_bytes.extend_from_slice(&oversized.player_guid.value().to_le_bytes());
    assert!(matches!(
        SmsgQuestConfirmAccept::decode_body(&oversized_bytes),
        Err(QuestError::StringTooLong {
            field: "quest-confirm title",
            length: 1024,
            maximum: 1023,
        })
    ));
}

#[test]
fn fixed_quest_result_literals_match_native_widths() {
    let bytes = fixture(include_str!(
        "fixtures/spec_040/questgiver-status-raw-byte.hex"
    ));
    let expected = SmsgQuestgiverStatus {
        guid: Guid::new(0x1122_3344_5566_7788),
        status: 0xFE,
    };
    let decoded = SmsgQuestgiverStatus::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_fixed_boundaries(&bytes, SmsgQuestgiverStatus::decode_body);

    for (name, text, expected) in [
        (
            "zero",
            include_str!("fixtures/spec_040/questgiver-quest-complete-zero.hex"),
            SmsgQuestgiverQuestComplete {
                quest_id: 0,
                failure_reason: 0,
            },
        ),
        (
            "raw-words",
            include_str!("fixtures/spec_040/questgiver-quest-complete-raw-words.hex"),
            SmsgQuestgiverQuestComplete {
                quest_id: 0x0102_0304,
                failure_reason: 0xDEAD_BEEF,
            },
        ),
        (
            "maximum",
            include_str!("fixtures/spec_040/questgiver-quest-complete-max.hex"),
            SmsgQuestgiverQuestComplete {
                quest_id: u32::MAX,
                failure_reason: u32::MAX,
            },
        ),
    ] {
        let bytes = fixture(text);
        let decoded = SmsgQuestgiverQuestComplete::decode_body(&bytes).unwrap();
        assert_eq!(decoded, expected, "{name}");
        assert_eq!(expected.encoded_body_len().unwrap(), bytes.len(), "{name}");
        assert_eq!(expected.encode_body().unwrap(), bytes, "{name}");
        assert_fixed_boundaries(&bytes, SmsgQuestgiverQuestComplete::decode_body);
    }

    let source_shaped = fixture(include_str!(
        "fixtures/spec_040/questgiver-quest-complete-azerothcore-six-u32.hex"
    ));
    assert!(matches!(
        SmsgQuestgiverQuestComplete::decode_body(&source_shaped),
        Err(QuestError::Read(ReadError::TrailingBytes { .. }))
    ));

    let bytes = fixture(include_str!("fixtures/spec_040/quest-update-complete.hex"));
    let expected = SmsgQuestUpdateComplete {
        quest_id: 0x1234_5678,
    };
    let decoded = SmsgQuestUpdateComplete::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_fixed_boundaries(&bytes, SmsgQuestUpdateComplete::decode_body);

    let bytes = fixture(include_str!("fixtures/spec_040/quest-update-add-kill.hex"));
    let expected = SmsgQuestUpdateAddKill {
        quest_id: 0x0102_0304,
        creature_id: 0x1122_3344,
        kill_count: 2,
        required_kill_count: 5,
        guid: Guid::new(0x1122_3344_5566_7788),
    };
    let decoded = SmsgQuestUpdateAddKill::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_fixed_boundaries(&bytes, SmsgQuestUpdateAddKill::decode_body);
}

#[test]
fn start_quest_is_reviewed_catalog_only_for_build_12340() {
    let info = opcode_info(0x0489).unwrap();
    assert_eq!(info.codec_status(), CodecStatus::Unimplemented);
}

#[test]
fn quest_rows_without_an_admitted_body_have_no_codec() {
    for opcode in [
        0x002A, 0x002B, 0x002C, 0x0187, 0x0190, 0x0193, 0x0195, 0x019A, 0x0489,
    ] {
        assert_eq!(
            opcode_info(opcode).unwrap().codec_status(),
            CodecStatus::Unimplemented,
            "opcode {opcode:#06x}"
        );
    }
}

#[test]
fn quest_force_remove_preserves_raw_u32_and_exact_four_byte_body() {
    for (label, text, quest_id) in [
        (
            "zero",
            include_str!("fixtures/spec_040/quest-force-remove-zero.hex"),
            0,
        ),
        (
            "raw",
            include_str!("fixtures/spec_040/quest-force-remove-raw.hex"),
            0xDEAD_BEEF,
        ),
        (
            "maximum",
            include_str!("fixtures/spec_040/quest-force-remove-max.hex"),
            u32::MAX,
        ),
    ] {
        let bytes = fixture(text);
        let expected = SmsgQuestForceRemove::new(quest_id);
        let decoded = SmsgQuestForceRemove::decode_body(&bytes).unwrap();
        assert_eq!(SmsgQuestForceRemove::OPCODE, 0x021E, "{label}");
        assert_eq!(decoded, expected, "{label}");
        assert_eq!(decoded.quest_id(), quest_id, "{label}");
        assert_eq!(decoded.encoded_body_len(), bytes.len(), "{label}");
        assert_eq!(decoded.encode_body().unwrap(), bytes, "{label}");
        assert_fixed_boundaries(&bytes, SmsgQuestForceRemove::decode_body);
    }
}

#[test]
fn quest_poi_response_matches_nested_counted_layouts() {
    let empty_poi = QuestPoiList::new(0x1122_3344, Vec::new()).unwrap();
    let point_poi = QuestPoi::new(
        0x0102_0304,
        u32::MAX,
        0x1122_3344,
        0x5566_7788,
        0x99AA_BBCC,
        0xDEAD_BEEF,
        0x8765_4321,
        vec![
            QuestPoiPoint::new(1, 0x8000_0000),
            QuestPoiPoint::new(u32::MAX, 0x0123_4567),
        ],
    )
    .unwrap();
    let point_list = QuestPoiList::new(0xAABB_CCDD, vec![point_poi]).unwrap();
    let mixed_zero_poi = QuestPoi::new(0, 0, 0, 0, 0, 0, 0, Vec::new()).unwrap();
    let mixed_point_poi = QuestPoi::new(
        0xABCD_EF01,
        0x1020_3040,
        0,
        0x10,
        0xFFFF_FFF0,
        0x8000_0000,
        0x7FFF_FFFF,
        vec![QuestPoiPoint::new(0x100, 0x200)],
    )
    .unwrap();
    let mixed_response = vec![
        QuestPoiList::new(0, Vec::new()).unwrap(),
        QuestPoiList::new(0x0BAD_CAFE, vec![mixed_zero_poi, mixed_point_poi]).unwrap(),
    ];
    let cases = [
        (
            "empty",
            include_str!("fixtures/spec_040/quest-poi-response-empty.hex"),
            Vec::new(),
        ),
        (
            "empty-list",
            include_str!("fixtures/spec_040/quest-poi-response-empty-list.hex"),
            vec![empty_poi],
        ),
        (
            "single-two-points",
            include_str!("fixtures/spec_040/quest-poi-response-single-two-points.hex"),
            vec![point_list],
        ),
        (
            "mixed-nesting",
            include_str!("fixtures/spec_040/quest-poi-response-mixed-nesting.hex"),
            mixed_response,
        ),
    ];
    for (label, text, quests) in cases {
        let bytes = fixture(text);
        let expected = SmsgQuestPoiQueryResponse::new(quests).unwrap();
        let decoded = SmsgQuestPoiQueryResponse::decode_body(&bytes).unwrap();
        assert_eq!(SmsgQuestPoiQueryResponse::OPCODE, 0x01E4, "{label}");
        assert_eq!(decoded, expected, "{label}");
        assert_eq!(decoded.quests(), expected.quests(), "{label}");
        assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len(), "{label}");
        assert_eq!(decoded.encode_body().unwrap(), bytes, "{label}");
        assert_fixed_boundaries(&bytes, SmsgQuestPoiQueryResponse::decode_body);
    }
}

#[test]
fn quest_poi_response_rejects_infeasible_nested_counts_before_allocation() {
    for (label, text, expected_field) in [
        (
            "quest-count",
            include_str!("fixtures/spec_040/quest-poi-response-quest-count-max-no-lists.hex"),
            "quest POI quest lists",
        ),
        (
            "poi-count",
            include_str!("fixtures/spec_040/quest-poi-response-poi-count-max-no-records.hex"),
            "quest POI records and remaining quest headers",
        ),
        (
            "point-count",
            include_str!("fixtures/spec_040/quest-poi-response-point-count-max-no-points.hex"),
            "quest POI points and remaining records",
        ),
    ] {
        let bytes = fixture(text);
        assert!(
            matches!(
                SmsgQuestPoiQueryResponse::decode_body(&bytes),
                Err(QuestError::CountInfeasible { field, .. }) if field == expected_field
            ),
            "{label}"
        );
    }
}

#[test]
fn completed_quests_query_matches_empty_body_fixture() {
    let bytes = fixture(include_str!(
        "fixtures/spec_040/query-quests-completed-empty.hex"
    ));
    let expected = CmsgQueryQuestsCompleted::new();
    let decoded = CmsgQueryQuestsCompleted::decode_body(&bytes).unwrap();
    assert_eq!(CmsgQueryQuestsCompleted::OPCODE, 0x0500);
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), 0);
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert!(matches!(
        CmsgQueryQuestsCompleted::decode_body(&[0xEE]),
        Err(QuestError::Read(ReadError::TrailingBytes { .. }))
    ));
}

#[test]
fn quest_log_full_is_valid_empty_body_message() {
    let bytes = fixture(include_str!("fixtures/spec_040/questlog-full-empty.hex"));
    let expected = SmsgQuestLogFull::new();
    let decoded = SmsgQuestLogFull::decode_body(&bytes).unwrap();

    assert_eq!(bytes, Vec::<u8>::new());
    assert_eq!(SmsgQuestLogFull::OPCODE, 0x0195);
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len(), 0);
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_eq!(
        opcode_info(0x0195).unwrap().codec_status(),
        CodecStatus::Implemented
    );
    assert!(matches!(
        SmsgQuestLogFull::decode_body(&[0xEE]),
        Err(QuestError::Read(ReadError::TrailingBytes {
            offset: 0,
            remaining: 1
        }))
    ));
}

#[test]
fn completed_quests_response_preserves_counted_raw_ids() {
    for (label, text, quest_ids) in [
        (
            "empty",
            include_str!("fixtures/spec_040/query-quests-completed-response-empty.hex"),
            Vec::new(),
        ),
        (
            "ids",
            include_str!("fixtures/spec_040/query-quests-completed-response-ids.hex"),
            vec![u32::MAX, 0x0123_4567, 0xDEAD_BEEF],
        ),
    ] {
        let bytes = fixture(text);
        let expected = SmsgQueryQuestsCompletedResponse::new(quest_ids).unwrap();
        let decoded = SmsgQueryQuestsCompletedResponse::decode_body(&bytes).unwrap();
        assert_eq!(SmsgQueryQuestsCompletedResponse::OPCODE, 0x0501, "{label}");
        assert_eq!(decoded, expected, "{label}");
        assert_eq!(decoded.quest_ids(), expected.quest_ids(), "{label}");
        assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len(), "{label}");
        assert_eq!(decoded.encode_body().unwrap(), bytes, "{label}");
        assert_fixed_boundaries(&bytes, SmsgQueryQuestsCompletedResponse::decode_body);
    }
}

#[test]
fn completed_quests_response_checks_count_before_allocation() {
    let bytes = fixture(include_str!(
        "fixtures/spec_040/query-quests-completed-response-count-max-no-ids.hex"
    ));
    assert!(matches!(
        SmsgQueryQuestsCompletedResponse::decode_body(&bytes),
        Err(QuestError::CountInfeasible {
            field: "completed quest IDs",
            count,
            needed,
            remaining: 0,
        }) if count == usize::try_from(u32::MAX).unwrap()
            && needed == count.checked_mul(4).unwrap()
    ));
}

#[test]
fn questgiver_status_multiple_matches_counted_guid_octet_records() {
    let cases = [
        (
            "empty",
            include_str!("fixtures/spec_040/questgiver-status-multiple-empty.hex"),
            Vec::new(),
        ),
        (
            "single-raw",
            include_str!("fixtures/spec_040/questgiver-status-multiple-single-raw.hex"),
            vec![QuestGiverStatusReport::new(
                Guid::new(0x0123_4567_89AB_CDEF),
                0xE3,
            )],
        ),
        (
            "multiple",
            include_str!("fixtures/spec_040/questgiver-status-multiple-records.hex"),
            vec![
                QuestGiverStatusReport::new(Guid::new(0), 0),
                QuestGiverStatusReport::new(Guid::new(u64::MAX), u8::MAX),
            ],
        ),
    ];
    for (label, text, reports) in cases {
        let bytes = fixture(text);
        let expected = SmsgQuestgiverStatusMultiple::new(reports).unwrap();
        let decoded = SmsgQuestgiverStatusMultiple::decode_body(&bytes).unwrap();
        assert_eq!(SmsgQuestgiverStatusMultiple::OPCODE, 0x0418, "{label}");
        assert_eq!(decoded, expected, "{label}");
        assert_eq!(decoded.statuses(), expected.statuses(), "{label}");
        assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len(), "{label}");
        assert_eq!(decoded.encode_body().unwrap(), bytes, "{label}");
        assert_fixed_boundaries(&bytes, SmsgQuestgiverStatusMultiple::decode_body);
    }
}

#[test]
fn questgiver_status_multiple_checks_count_feasibility_before_allocation() {
    let bytes = fixture(include_str!(
        "fixtures/spec_040/questgiver-status-multiple-count-max-no-records.hex"
    ));
    assert!(matches!(
        SmsgQuestgiverStatusMultiple::decode_body(&bytes),
        Err(QuestError::CountInfeasible {
            field: "quest-giver status reports",
            count,
            needed,
            remaining: 0,
        }) if count == usize::try_from(u32::MAX).unwrap()
            && needed == count.checked_mul(9).unwrap()
    ));
}

#[test]
fn questgiver_status_multiple_query_matches_empty_fixture() {
    let bytes = fixture(include_str!(
        "fixtures/spec_040/questgiver-status-multiple-query-empty.hex"
    ));
    let expected = CmsgQuestgiverStatusMultipleQuery::new();
    let decoded = CmsgQuestgiverStatusMultipleQuery::decode_body(&bytes).unwrap();
    assert_eq!(CmsgQuestgiverStatusMultipleQuery::OPCODE, 0x0417);
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), 0);
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert!(matches!(
        CmsgQuestgiverStatusMultipleQuery::decode_body(&[0xEE]),
        Err(QuestError::Read(ReadError::TrailingBytes { .. }))
    ));
}

#[test]
fn quest_poi_query_preserves_counted_raw_ids_and_duplicates() {
    for (label, text, ids) in [
        (
            "empty",
            include_str!("fixtures/spec_040/quest-poi-query-empty.hex"),
            Vec::new(),
        ),
        (
            "duplicates",
            include_str!("fixtures/spec_040/quest-poi-query-duplicates.hex"),
            vec![0x100, 0x200, 0x100],
        ),
    ] {
        let bytes = fixture(text);
        let expected = CmsgQuestPoiQuery::new(ids).unwrap();
        let decoded = CmsgQuestPoiQuery::decode_body(&bytes).unwrap();
        assert_eq!(CmsgQuestPoiQuery::OPCODE, 0x01E3, "{label}");
        assert_eq!(decoded, expected, "{label}");
        assert_eq!(decoded.quest_ids(), expected.quest_ids(), "{label}");
        assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len(), "{label}");
        assert_eq!(decoded.encode_body().unwrap(), bytes, "{label}");
        assert_fixed_boundaries(&bytes, CmsgQuestPoiQuery::decode_body);
    }
}

#[test]
fn quest_poi_query_checks_count_feasibility_before_allocation() {
    let bytes = fixture(include_str!(
        "fixtures/spec_040/quest-poi-query-count-max-no-ids.hex"
    ));
    assert!(matches!(
        CmsgQuestPoiQuery::decode_body(&bytes),
        Err(QuestError::CountInfeasible {
            field: "quest POI query IDs",
            count,
            needed,
            remaining: 0,
        }) if count == usize::try_from(u32::MAX).unwrap() && needed == count * 4
    ));
}

#[test]
fn questgiver_invalid_preserves_raw_reason_word() {
    for (label, text, reason) in [
        (
            "zero",
            include_str!("fixtures/spec_040/questgiver-invalid-zero.hex"),
            0,
        ),
        (
            "raw",
            include_str!("fixtures/spec_040/questgiver-invalid-raw.hex"),
            0x0BAD_CAFE,
        ),
        (
            "maximum",
            include_str!("fixtures/spec_040/questgiver-invalid-max.hex"),
            u32::MAX,
        ),
    ] {
        let bytes = fixture(text);
        let expected = SmsgQuestgiverQuestInvalid::new(reason);
        let decoded = SmsgQuestgiverQuestInvalid::decode_body(&bytes).unwrap();
        assert_eq!(SmsgQuestgiverQuestInvalid::OPCODE, 0x018F, "{label}");
        assert_eq!(decoded, expected, "{label}");
        assert_eq!(decoded.reason(), reason, "{label}");
        assert_eq!(decoded.encoded_body_len().unwrap(), 4, "{label}");
        assert_eq!(decoded.encode_body().unwrap(), bytes, "{label}");
        assert_fixed_boundaries(&bytes, SmsgQuestgiverQuestInvalid::decode_body);
    }
}

#[test]
fn quest_update_failed_preserves_raw_quest_id() {
    for (label, text, quest_id) in [
        (
            "zero",
            include_str!("fixtures/spec_040/quest-update-failed-zero.hex"),
            0,
        ),
        (
            "raw",
            include_str!("fixtures/spec_040/quest-update-failed-raw.hex"),
            0x1234_5678,
        ),
        (
            "maximum",
            include_str!("fixtures/spec_040/quest-update-failed-max.hex"),
            u32::MAX,
        ),
    ] {
        let bytes = fixture(text);
        let expected = SmsgQuestUpdateFailed::new(quest_id);
        let decoded = SmsgQuestUpdateFailed::decode_body(&bytes).unwrap();
        assert_eq!(SmsgQuestUpdateFailed::OPCODE, 0x0196, "{label}");
        assert_eq!(decoded, expected, "{label}");
        assert_eq!(decoded.quest_id(), quest_id, "{label}");
        assert_eq!(decoded.encoded_body_len().unwrap(), 4, "{label}");
        assert_eq!(decoded.encode_body().unwrap(), bytes, "{label}");
        assert_fixed_boundaries(&bytes, SmsgQuestUpdateFailed::decode_body);
    }
}

#[test]
fn quest_update_failed_timer_preserves_raw_quest_id() {
    for (label, text, quest_id) in [
        (
            "zero",
            include_str!("fixtures/spec_040/quest-update-failedtimer-zero.hex"),
            0,
        ),
        (
            "raw",
            include_str!("fixtures/spec_040/quest-update-failedtimer-raw.hex"),
            0x1234_5678,
        ),
        (
            "maximum",
            include_str!("fixtures/spec_040/quest-update-failedtimer-max.hex"),
            u32::MAX,
        ),
    ] {
        let bytes = fixture(text);
        let expected = SmsgQuestUpdateFailedTimer::new(quest_id);
        let decoded = SmsgQuestUpdateFailedTimer::decode_body(&bytes).unwrap();
        assert_eq!(SmsgQuestUpdateFailedTimer::OPCODE, 0x0197, "{label}");
        assert_eq!(decoded, expected, "{label}");
        assert_eq!(decoded.quest_id(), quest_id, "{label}");
        assert_eq!(decoded.encoded_body_len().unwrap(), 4, "{label}");
        assert_eq!(decoded.encode_body().unwrap(), bytes, "{label}");
        assert_fixed_boundaries(&bytes, SmsgQuestUpdateFailedTimer::decode_body);
    }
}

#[test]
fn questgiver_failed_preserves_unknown_raw_reason_word() {
    for (label, text, quest_id, reason) in [
        (
            "zero",
            include_str!("fixtures/spec_040/questgiver-quest-failed-zero.hex"),
            0,
            0,
        ),
        (
            "maximum",
            include_str!("fixtures/spec_040/questgiver-quest-failed-max.hex"),
            u32::MAX,
            u32::MAX,
        ),
        (
            "unknown-reason",
            include_str!("fixtures/spec_040/questgiver-quest-failed-raw-reason.hex"),
            0x1234_5678,
            u32::MAX,
        ),
    ] {
        let bytes = fixture(text);
        let expected = SmsgQuestgiverQuestFailed::new(quest_id, reason);
        let decoded = SmsgQuestgiverQuestFailed::decode_body(&bytes).unwrap();
        assert_eq!(SmsgQuestgiverQuestFailed::OPCODE, 0x0192, "{label}");
        assert_eq!(decoded, expected, "{label}");
        assert_eq!(decoded.quest_id(), quest_id, "{label}");
        assert_eq!(decoded.reason(), reason, "{label}");
        assert_eq!(decoded.encoded_body_len().unwrap(), 8, "{label}");
        assert_eq!(decoded.encode_body().unwrap(), bytes, "{label}");
        assert_fixed_boundaries(&bytes, SmsgQuestgiverQuestFailed::decode_body);
    }
}

#[test]
fn questgiver_list_literal_covers_empty_and_counted_variable_entries() {
    let bytes = fixture(include_str!("fixtures/spec_040/questgiver-list-empty.hex"));
    let empty = SmsgQuestgiverQuestList {
        npc_guid: Guid::new(0x1122_3344_5566_7788),
        title: wire_string(b"Quest menu"),
        emote_delay: 0x1122_3344,
        emote: 0x5566_7788,
        entries: Vec::new(),
    };
    let decoded = SmsgQuestgiverQuestList::decode_body(&bytes).unwrap();
    assert_eq!(decoded, empty);
    assert_eq!(empty.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(empty.encode_body().unwrap(), bytes);
    assert_fixed_boundaries(&bytes, SmsgQuestgiverQuestList::decode_body);

    let bytes = fixture(include_str!(
        "fixtures/spec_040/questgiver-list-two-entries.hex"
    ));
    let two = SmsgQuestgiverQuestList {
        npc_guid: Guid::new(0x0102_0304_0506_0708),
        title: wire_string(b"Menu\xFF"),
        emote_delay: 0x1111_1111,
        emote: 0x2222_2222,
        entries: vec![
            QuestListEntry {
                quest_id: 0x1000_0001,
                icon: 1,
                level: u32::MAX,
                flags: 0x8000_0000,
                repeatable: 0xFE,
                title: wire_string(b"First"),
            },
            QuestListEntry {
                quest_id: 2,
                icon: 3,
                level: 4,
                flags: 5,
                repeatable: 0,
                title: wire_string(b""),
            },
        ],
    };
    let decoded = SmsgQuestgiverQuestList::decode_body(&bytes).unwrap();
    assert_eq!(decoded, two);
    assert_eq!(two.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(two.encode_body().unwrap(), bytes);
    assert_fixed_boundaries(&bytes, SmsgQuestgiverQuestList::decode_body);

    let mut infeasible = bytes;
    infeasible.truncate(23);
    if let Some(count) = infeasible.last_mut() {
        *count = u8::MAX;
    }
    assert!(matches!(
        SmsgQuestgiverQuestList::decode_body(&infeasible),
        Err(QuestError::CountInfeasible {
            field: "quest-menu entries",
            count: 255,
            ..
        })
    ));
}

#[test]
fn questgiver_list_accepts_maximum_u8_entry_count() {
    let bytes = fixture(include_str!(
        "fixtures/spec_040/questgiver-list-count-255-empty-entries.hex"
    ));
    assert_eq!(bytes.len(), 4608);
    assert_eq!(bytes.get(17), Some(&u8::MAX));

    let entry = QuestListEntry {
        quest_id: 0,
        icon: 0,
        level: 0,
        flags: 0,
        repeatable: 0,
        title: wire_string(b""),
    };
    let expected = SmsgQuestgiverQuestList {
        npc_guid: Guid::new(0),
        title: wire_string(b""),
        emote_delay: 0,
        emote: 0,
        entries: vec![entry.clone(); usize::from(u8::MAX)],
    };
    assert_eq!(expected.encoded_body_len().unwrap(), 4608);
    assert_eq!(expected.encode_body().unwrap(), bytes);

    let decoded = SmsgQuestgiverQuestList::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.entries.len(), usize::from(u8::MAX));

    let too_many = SmsgQuestgiverQuestList {
        npc_guid: Guid::new(0),
        title: wire_string(b""),
        emote_delay: 0,
        emote: 0,
        entries: vec![entry; 256],
    };
    assert!(matches!(
        too_many.encoded_body_len(),
        Err(QuestError::CountTooLarge {
            field: "quest-menu entries",
            count: 256,
            maximum: 255,
        })
    ));
    assert!(matches!(
        too_many.encode_body(),
        Err(QuestError::CountTooLarge {
            field: "quest-menu entries",
            count: 256,
            maximum: 255,
        })
    ));
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "explicitly compare every field across empty and populated independent detail fixtures"
)]
fn questgiver_details_empty_and_populated_literals_match_native_shape() {
    let bytes = fixture(include_str!(
        "fixtures/spec_040/questgiver-details-empty.hex"
    ));
    let empty = SmsgQuestgiverQuestDetails {
        guid: Guid::new(0),
        guid2: Guid::new(0),
        quest_id: 0,
        title: wire_string(b""),
        details: wire_string(b""),
        objectives: wire_string(b""),
        auto_finish: false,
        quest_flags: 0,
        suggested_players: 0,
        is_finished: 0,
        choice_item_rewards: Vec::new(),
        item_rewards: Vec::new(),
        money_reward: 0,
        experience_reward: 0,
        honor_reward: 0,
        honor_reward_multiplier: F32Bits::from_bits(0),
        reward_spell: 0,
        casted_spell: 0,
        title_reward: 0,
        talent_reward: 0,
        arena_point_reward: 0,
        unknown2: 0,
        reward_factions: [0; 5],
        reward_reputations: [0; 5],
        reward_reputations_override: [0; 5],
        emotes: Vec::new(),
    };
    let decoded = SmsgQuestgiverQuestDetails::decode_body(&bytes).unwrap();
    assert_eq!(decoded, empty);
    assert_eq!(empty.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(empty.encode_body().unwrap(), bytes);
    assert_fixed_boundaries(&bytes, SmsgQuestgiverQuestDetails::decode_body);

    let bytes = fixture(include_str!(
        "fixtures/spec_040/questgiver-details-all-fields.hex"
    ));
    let populated = SmsgQuestgiverQuestDetails {
        guid: Guid::new(0x0102_0304_0506_0708),
        guid2: Guid::new(0xFEDC_BA98_7654_3210),
        quest_id: 0x1122_3344,
        title: wire_string(b"Quest\xFF"),
        details: wire_string(b"Details"),
        objectives: wire_string(b"Obj\x80"),
        auto_finish: true,
        quest_flags: 0x8000_0001,
        suggested_players: u32::MAX,
        is_finished: 0xFE,
        choice_item_rewards: vec![QuestGiverReward {
            item_id: 0xA000_0001,
            item_count: 0xB000_0002,
            display_id: 0xC000_0003,
        }],
        item_rewards: vec![
            QuestGiverReward {
                item_id: 0xD000_0001,
                item_count: 2,
                display_id: 3,
            },
            QuestGiverReward {
                item_id: 0xE000_0001,
                item_count: 2,
                display_id: 3,
            },
        ],
        money_reward: 0x1122_3344,
        experience_reward: 0x2233_4455,
        honor_reward: 0x3344_5566,
        honor_reward_multiplier: F32Bits::from_bits(0x7FC1_2345),
        reward_spell: 0xFEDC_BA98,
        casted_spell: 0x89AB_CDEF,
        title_reward: 0x1020_3040,
        talent_reward: 0x5060_7080,
        arena_point_reward: 0x90A0_B0C0,
        unknown2: u32::MAX,
        reward_factions: [
            0x1100_0001,
            0x1100_0002,
            0x1100_0003,
            0x1100_0004,
            0x1100_0005,
        ],
        reward_reputations: [
            0x2200_0001,
            0x2200_0002,
            0x2200_0003,
            0x2200_0004,
            0x2200_0005,
        ],
        reward_reputations_override: [
            0x3300_0001,
            0x3300_0002,
            0x3300_0003,
            0x3300_0004,
            0x3300_0005,
        ],
        emotes: vec![QuestDetailsEmote {
            emote: 0x0102_0304,
            delay: 0x0506_0708,
        }],
    };
    let decoded = SmsgQuestgiverQuestDetails::decode_body(&bytes).unwrap();
    assert_eq!(decoded, populated);
    assert_eq!(populated.encoded_body_len().unwrap(), 206);
    assert_eq!(populated.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(populated.encode_body().unwrap(), bytes);
    assert_fixed_boundaries(&bytes, SmsgQuestgiverQuestDetails::decode_body);

    let mut invalid_boolean = bytes;
    if let Some(value) = invalid_boolean.get_mut(40) {
        *value = 2;
    }
    assert!(matches!(
        SmsgQuestgiverQuestDetails::decode_body(&invalid_boolean),
        Err(QuestError::InvalidBoolean {
            field: "auto_finish",
            value: 2
        })
    ));

    let mut infeasible = fixture(include_str!(
        "fixtures/spec_040/questgiver-details-empty.hex"
    ));
    infeasible.truncate(37);
    if let Some(count) = infeasible.get_mut(33..37) {
        count.copy_from_slice(&100_u32.to_le_bytes());
    }
    assert!(matches!(
        SmsgQuestgiverQuestDetails::decode_body(&infeasible),
        Err(QuestError::CountInfeasible {
            field: "choice_item_rewards",
            count: 100,
            ..
        })
    ));
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "explicitly compare every field across empty and populated independent offer fixtures"
)]
fn questgiver_offer_empty_and_populated_literals_match_native_shape() {
    let bytes = fixture(include_str!("fixtures/spec_040/questgiver-offer-empty.hex"));
    let empty = SmsgQuestgiverOfferReward {
        npc: Guid::new(0),
        quest_id: 0,
        title: wire_string(b""),
        offer_reward_text: wire_string(b""),
        auto_finish: false,
        flags1: 0,
        suggested_players: 0,
        emotes: Vec::new(),
        choice_item_rewards: Vec::new(),
        item_rewards: Vec::new(),
        money_reward: 0,
        experience_reward: 0,
        honor_reward: 0,
        honor_reward_multiplier: F32Bits::from_bits(0),
        unknown1: 0,
        reward_spell: 0,
        reward_spell_cast: 0,
        title_reward: 0,
        reward_talents: 0,
        reward_arena_points: 0,
        reward_reputation_mask: 0,
        reward_factions: [0; 5],
        reward_reputations: [0; 5],
        reward_reputations_override: [0; 5],
    };
    let decoded = SmsgQuestgiverOfferReward::decode_body(&bytes).unwrap();
    assert_eq!(decoded, empty);
    assert_eq!(empty.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(empty.encode_body().unwrap(), bytes);
    assert_fixed_boundaries(&bytes, SmsgQuestgiverOfferReward::decode_body);

    let bytes = fixture(include_str!(
        "fixtures/spec_040/questgiver-offer-all-fields.hex"
    ));
    let populated = SmsgQuestgiverOfferReward {
        npc: Guid::new(0x1122_3344_5566_7788),
        quest_id: 0x99AA_BBCC,
        title: wire_string(b"Offer\xFF"),
        offer_reward_text: wire_string(b"Text\xFF"),
        auto_finish: true,
        flags1: 0x8000_0000,
        suggested_players: u32::MAX,
        emotes: vec![
            QuestOfferEmote {
                delay: 0x1000_0001,
                emote: 0x2000_0002,
            },
            QuestOfferEmote {
                delay: 0x3000_0003,
                emote: 0x4000_0004,
            },
        ],
        choice_item_rewards: vec![QuestItemRequirement {
            item_id: 0x5000_0001,
            item_count: 2,
            item_display_id: 3,
        }],
        item_rewards: vec![
            QuestItemRequirement {
                item_id: 0x6000_0001,
                item_count: 2,
                item_display_id: 3,
            },
            QuestItemRequirement {
                item_id: 0x7000_0001,
                item_count: 4,
                item_display_id: 5,
            },
        ],
        money_reward: 0x1122_3344,
        experience_reward: 0x2233_4455,
        honor_reward: 0x3344_5566,
        honor_reward_multiplier: F32Bits::from_bits(0x7FC0_00AB),
        unknown1: u32::MAX,
        reward_spell: 0xDEAD_BEEF,
        reward_spell_cast: 0xFEDC_BA98,
        title_reward: 0x1020_3040,
        reward_talents: 0x5060_7080,
        reward_arena_points: 0x90A0_B0C0,
        reward_reputation_mask: 0xF0F1_F2F3,
        reward_factions: [
            0x1100_0001,
            0x1100_0002,
            0x1100_0003,
            0x1100_0004,
            0x1100_0005,
        ],
        reward_reputations: [
            0x2200_0001,
            0x2200_0002,
            0x2200_0003,
            0x2200_0004,
            0x2200_0005,
        ],
        reward_reputations_override: [
            0x3300_0001,
            0x3300_0002,
            0x3300_0003,
            0x3300_0004,
            0x3300_0005,
        ],
    };
    let decoded = SmsgQuestgiverOfferReward::decode_body(&bytes).unwrap();
    assert_eq!(decoded, populated);
    assert_eq!(populated.encoded_body_len().unwrap(), 202);
    assert_eq!(populated.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(populated.encode_body().unwrap(), bytes);
    assert_fixed_boundaries(&bytes, SmsgQuestgiverOfferReward::decode_body);

    let mut invalid_boolean = bytes;
    if let Some(value) = invalid_boolean.get_mut(25) {
        *value = 2;
    }
    assert!(matches!(
        SmsgQuestgiverOfferReward::decode_body(&invalid_boolean),
        Err(QuestError::InvalidBoolean {
            field: "auto_finish",
            value: 2
        })
    ));

    let mut infeasible = fixture(include_str!("fixtures/spec_040/questgiver-offer-empty.hex"));
    infeasible.truncate(27);
    if let Some(count) = infeasible.get_mut(23..27) {
        count.copy_from_slice(&100_u32.to_le_bytes());
    }
    assert!(matches!(
        SmsgQuestgiverOfferReward::decode_body(&infeasible),
        Err(QuestError::CountInfeasible {
            field: "emotes",
            count: 100,
            ..
        })
    ));

    let mut five_emotes = populated;
    five_emotes.emotes = vec![QuestOfferEmote { delay: 1, emote: 2 }; 5];
    let encoded = five_emotes.encode_body().unwrap();
    assert_eq!(
        SmsgQuestgiverOfferReward::decode_body(&encoded).unwrap(),
        five_emotes
    );
}

#[test]
fn quest_opcode_directions_are_fixed() {
    assert_eq!(CmsgQuestQuery::OPCODE, 0x005C);
    assert_eq!(SmsgQuestQueryResponse::OPCODE, 0x005D);
    assert_eq!(CmsgQuestgiverStatusQuery::OPCODE, 0x0182);
    assert_eq!(SmsgQuestgiverStatus::OPCODE, 0x0183);
    assert_eq!(CmsgQuestgiverHello::OPCODE, 0x0184);
    assert_eq!(SmsgQuestgiverQuestList::OPCODE, 0x0185);
    assert_eq!(CmsgQuestgiverQueryQuest::OPCODE, 0x0186);
    assert_eq!(SmsgQuestgiverQuestDetails::OPCODE, 0x0188);
    assert_eq!(CmsgQuestgiverAcceptQuest::OPCODE, 0x0189);
    assert_eq!(CmsgQuestgiverCompleteQuest::OPCODE, 0x018A);
    assert_eq!(CmsgQuestgiverRequestReward::OPCODE, 0x018C);
    assert_eq!(CmsgQuestgiverChooseReward::OPCODE, 0x018E);
    assert_eq!(SmsgQuestgiverOfferReward::OPCODE, 0x018D);
    let _: u32 = CmsgQuestQuery::OPCODE;
    let _: u32 = CmsgQuestgiverStatusQuery::OPCODE;
    let _: u32 = CmsgQuestgiverHello::OPCODE;
    let _: u32 = CmsgQuestgiverQueryQuest::OPCODE;
    let _: u32 = CmsgQuestgiverAcceptQuest::OPCODE;
    let _: u32 = CmsgQuestgiverCompleteQuest::OPCODE;
    let _: u32 = CmsgQuestgiverRequestReward::OPCODE;
    let _: u32 = CmsgQuestgiverChooseReward::OPCODE;
    let _: u32 = CmsgQuestConfirmAccept::OPCODE;
    let _: u32 = CmsgPushQuestToParty::OPCODE;
    let _: u32 = CmsgQuestPushResult::OPCODE;
    let _: u32 = CmsgQuestPoiQuery::OPCODE;
    let _: u32 = CmsgQuestgiverStatusMultipleQuery::OPCODE;
    let _: u32 = CmsgQueryQuestsCompleted::OPCODE;
    let _: u16 = SmsgQuestPushResult::OPCODE;
    assert_eq!(SmsgQuestgiverQuestComplete::OPCODE, 0x0191);
    assert_eq!(SmsgQuestUpdateComplete::OPCODE, 0x0198);
    assert_eq!(SmsgQuestUpdateAddKill::OPCODE, 0x0199);
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "explicit field-by-field expectation covers all independent fixed-array and string bytes"
)]
fn quest_query_response_literal_matches_all_fixed_arrays_strings_and_raw_words() {
    let bytes = fixture(include_str!(
        "fixtures/spec_040/quest-query-response-full-fields.hex"
    ));
    let expected = SmsgQuestQueryResponse {
        quest_id: 747,
        quest_method: u32::MAX,
        quest_level: 0xFFFF_FFFE,
        minimum_quest_level: u32::MAX,
        zone_or_sort: 0x8000_0001,
        quest_type: 0xFEDC_BA98,
        suggested_players: 0x0102_0304,
        reputation_objective_faction: u32::MAX,
        reputation_objective_value: 0x8000_0000,
        required_opposite_faction: u32::MAX,
        required_opposite_reputation_value: 0x7FFF_FFFF,
        next_quest_in_chain: 0x1122_3344,
        xp_id: 0x5566_7788,
        money_reward: 0x99AA_BBCC,
        max_level_money_reward: 0xDDEE_FF00,
        reward_spell: 0xAABB_CCDD,
        casted_reward_spell: 0x1020_3040,
        honor_reward: 0x5060_7080,
        honor_reward_multiplier: F32Bits::from_bits(0x7FC1_2345),
        source_item_id: 0x89AB_CDEF,
        quest_flags: 0xF0F1_F2F3,
        title_reward: 0x1357_9BDF,
        players_slain: 0x2468_ACE0,
        bonus_talents: 0x0101_0101,
        bonus_arena_points: 0x0202_0202,
        unknown: 0x0303_0303,
        rewards: [
            QuestItemReward {
                item_id: 0xA000_0001,
                item_count: 0xB000_0001,
            },
            QuestItemReward {
                item_id: 0xA000_0002,
                item_count: 0xB000_0002,
            },
            QuestItemReward {
                item_id: 0xA000_0003,
                item_count: 0xB000_0003,
            },
            QuestItemReward {
                item_id: 0xA000_0004,
                item_count: 0xB000_0004,
            },
        ],
        choice_rewards: [
            QuestItemReward {
                item_id: 0xA100_0001,
                item_count: 0xB100_0001,
            },
            QuestItemReward {
                item_id: 0xA100_0002,
                item_count: 0xB100_0002,
            },
            QuestItemReward {
                item_id: 0xA100_0003,
                item_count: 0xB100_0003,
            },
            QuestItemReward {
                item_id: 0xA100_0004,
                item_count: 0xB100_0004,
            },
            QuestItemReward {
                item_id: 0xA100_0005,
                item_count: 0xB100_0005,
            },
            QuestItemReward {
                item_id: 0xA100_0006,
                item_count: 0xB100_0006,
            },
        ],
        reputation_rewards: [
            0xC100_0001,
            0xC100_0002,
            0xC100_0003,
            0xC100_0004,
            0xC100_0005,
        ],
        reputation_reward_amounts: [
            0xC200_0001,
            0xC200_0002,
            0xC200_0003,
            0xC200_0004,
            0xC200_0005,
        ],
        reputation_reward_overrides: [
            0xC300_0001,
            0xC300_0002,
            0xC300_0003,
            0xC300_0004,
            0xC300_0005,
        ],
        point_map_id: 0x1122_3344,
        position: Vector2::new([
            F32Bits::from_bits(0x8000_0000),
            F32Bits::from_bits(0x7FC0_0001),
        ]),
        point_option: 0x99AA_BBCC,
        title: wire_string(b"Quest\xFF"),
        objective_text: wire_string(b"Obj\x80"),
        details: wire_string(b"Details"),
        end_text: wire_string(b"End"),
        completed_text: wire_string(b"Completed"),
        objectives: [
            QuestObjective {
                creature_id: 0xD100_0001,
                kill_count: 0xD100_0002,
                required_item_id: 0xD100_0003,
                required_item_count: 0xD100_0004,
            },
            QuestObjective {
                creature_id: 0xD200_0001,
                kill_count: 0xD200_0002,
                required_item_id: 0xD200_0003,
                required_item_count: 0xD200_0004,
            },
            QuestObjective {
                creature_id: 0xD300_0001,
                kill_count: 0xD300_0002,
                required_item_id: 0xD300_0003,
                required_item_count: 0xD300_0004,
            },
            QuestObjective {
                creature_id: 0xD400_0001,
                kill_count: 0xD400_0002,
                required_item_id: 0xD400_0003,
                required_item_count: 0xD400_0004,
            },
        ],
        item_requirements: [
            QuestRequiredItem {
                item_id: 4739,
                item_count: 7,
            },
            QuestRequiredItem {
                item_id: 4740,
                item_count: 7,
            },
            QuestRequiredItem::default(),
            QuestRequiredItem::default(),
            QuestRequiredItem::default(),
            QuestRequiredItem::default(),
        ],
        objective_texts: [
            wire_string(b"feather"),
            wire_string(b"second item"),
            wire_string(b"three\xFE"),
            wire_string(b""),
        ],
    };

    let decoded = SmsgQuestQueryResponse::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(expected.encoded_body_len().unwrap(), 434);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_quest_query_boundaries(&bytes);
}

#[test]
fn quest_747_required_item_pairs_preserve_following_objective_text_alignment() {
    let bytes = fixture(include_str!(
        "fixtures/spec_040/quest-query-response-full-fields.hex"
    ));
    let decoded = SmsgQuestQueryResponse::decode_body(&bytes).unwrap();

    assert_eq!(decoded.quest_id, 747);
    assert_eq!(QuestRequiredItem::ENCODED_LEN, 8);
    assert_eq!(QuestItemRequirement::ENCODED_LEN, 12);
    assert_eq!(QuestGiverReward::ENCODED_LEN, 12);
    assert_eq!(decoded.item_requirements[0].item_id, 4739);
    assert_eq!(decoded.item_requirements[0].item_count, 7);
    assert_eq!(decoded.item_requirements[1].item_id, 4740);
    assert_eq!(decoded.item_requirements[1].item_count, 7);
    assert_eq!(decoded.objective_texts[0], wire_string(b"feather"));
    assert_eq!(decoded.objective_texts[1], wire_string(b"second item"));
    assert_eq!(decoded.objective_texts[2], wire_string(b"three\xFE"));
    assert_eq!(decoded.objective_texts[3], wire_string(b""));
}

#[test]
fn quest_query_response_rejects_missing_final_terminator() {
    let mut bytes = fixture(include_str!(
        "fixtures/spec_040/quest-query-response-full-fields.hex"
    ));
    if let Some(last) = bytes.last_mut() {
        *last = 0x01;
    }
    assert!(matches!(
        SmsgQuestQueryResponse::decode_body(&bytes),
        Err(QuestError::Primitive(PrimitiveError::Read(
            ReadError::MissingTerminator { .. }
        )))
    ));
}

proptest! {
    #[test]
    fn arbitrary_quest_log_full_bodies_remain_bounded(bytes in collection::vec(proptest::arbitrary::any::<u8>(), 0..512)) {
        if let Ok(value) = SmsgQuestLogFull::decode_body(&bytes) {
            prop_assert!(bytes.is_empty());
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
            prop_assert_eq!(value.encoded_body_len(), bytes.len());
        }
    }

    #[test]
    fn arbitrary_quest_confirm_accept_request_bodies_do_not_panic(bytes in collection::vec(proptest::arbitrary::any::<u8>(), 0..512)) {
        if let Ok(value) = CmsgQuestConfirmAccept::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
            prop_assert_eq!(value.encoded_body_len().unwrap(), bytes.len());
        }
    }

    #[test]
    fn arbitrary_quest_confirm_accept_response_bodies_do_not_panic(bytes in collection::vec(proptest::arbitrary::any::<u8>(), 0..512)) {
        if let Ok(value) = SmsgQuestConfirmAccept::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
            prop_assert_eq!(value.encoded_body_len().unwrap(), bytes.len());
        }
    }

    #[test]
    fn arbitrary_quest_push_to_party_bodies_do_not_panic(bytes in collection::vec(proptest::arbitrary::any::<u8>(), 0..512)) {
        if let Ok(value) = CmsgPushQuestToParty::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
            prop_assert_eq!(value.encoded_body_len().unwrap(), bytes.len());
        }
    }

    #[test]
    fn arbitrary_quest_push_result_client_bodies_do_not_panic(bytes in collection::vec(proptest::arbitrary::any::<u8>(), 0..512)) {
        if let Ok(value) = CmsgQuestPushResult::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
            prop_assert_eq!(value.encoded_body_len().unwrap(), bytes.len());
        }
    }

    #[test]
    fn arbitrary_quest_push_result_server_bodies_do_not_panic(bytes in collection::vec(proptest::arbitrary::any::<u8>(), 0..512)) {
        if let Ok(value) = SmsgQuestPushResult::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
            prop_assert_eq!(value.encoded_body_len().unwrap(), bytes.len());
        }
    }

    #[test]
    fn arbitrary_quest_query_response_bodies_remain_bounded(bytes in collection::vec(proptest::arbitrary::any::<u8>(), 0..512)) {
        if let Ok(value) = SmsgQuestQueryResponse::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
            prop_assert_eq!(value.encoded_body_len().unwrap(), bytes.len());
        }
    }

    #[test]
    fn arbitrary_quest_poi_query_bodies_remain_bounded(bytes in collection::vec(proptest::arbitrary::any::<u8>(), 0..512)) {
        if let Ok(value) = CmsgQuestPoiQuery::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
            prop_assert_eq!(value.encoded_body_len().unwrap(), bytes.len());
        }
    }

    #[test]
    fn arbitrary_quest_force_remove_bodies_remain_bounded(bytes in collection::vec(proptest::arbitrary::any::<u8>(), 0..512)) {
        if let Ok(value) = SmsgQuestForceRemove::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
            prop_assert_eq!(value.encoded_body_len(), bytes.len());
        }
    }

    #[test]
    fn arbitrary_quest_poi_response_bodies_remain_bounded(bytes in collection::vec(proptest::arbitrary::any::<u8>(), 0..512)) {
        if let Ok(value) = SmsgQuestPoiQueryResponse::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
            prop_assert_eq!(value.encoded_body_len().unwrap(), bytes.len());
        }
    }

    #[test]
    fn arbitrary_completed_quests_query_bodies_remain_bounded(bytes in collection::vec(proptest::arbitrary::any::<u8>(), 0..512)) {
        if let Ok(value) = CmsgQueryQuestsCompleted::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
            prop_assert_eq!(value.encoded_body_len().unwrap(), bytes.len());
        }
    }

    #[test]
    fn arbitrary_completed_quests_response_bodies_remain_bounded(bytes in collection::vec(proptest::arbitrary::any::<u8>(), 0..512)) {
        if let Ok(value) = SmsgQueryQuestsCompletedResponse::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
            prop_assert_eq!(value.encoded_body_len().unwrap(), bytes.len());
        }
    }

    #[test]
    fn arbitrary_questgiver_status_multiple_bodies_remain_bounded(bytes in collection::vec(proptest::arbitrary::any::<u8>(), 0..512)) {
        if let Ok(value) = SmsgQuestgiverStatusMultiple::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
            prop_assert_eq!(value.encoded_body_len().unwrap(), bytes.len());
        }
    }

    #[test]
    fn arbitrary_questgiver_status_multiple_query_bodies_remain_bounded(bytes in collection::vec(proptest::arbitrary::any::<u8>(), 0..512)) {
        if let Ok(value) = CmsgQuestgiverStatusMultipleQuery::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
            prop_assert_eq!(value.encoded_body_len().unwrap(), bytes.len());
        }
    }

    #[test]
    fn arbitrary_quest_update_failed_bodies_remain_bounded(bytes in collection::vec(proptest::arbitrary::any::<u8>(), 0..512)) {
        if let Ok(value) = SmsgQuestUpdateFailed::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
            prop_assert_eq!(value.encoded_body_len().unwrap(), bytes.len());
        }
    }

    #[test]
    fn arbitrary_quest_failed_timer_bodies_remain_bounded(bytes in collection::vec(proptest::arbitrary::any::<u8>(), 0..512)) {
        if let Ok(value) = SmsgQuestUpdateFailedTimer::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
            prop_assert_eq!(value.encoded_body_len().unwrap(), bytes.len());
        }
    }

    #[test]
    fn arbitrary_questgiver_invalid_bodies_remain_bounded(bytes in collection::vec(proptest::arbitrary::any::<u8>(), 0..512)) {
        if let Ok(value) = SmsgQuestgiverQuestInvalid::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
            prop_assert_eq!(value.encoded_body_len().unwrap(), bytes.len());
        }
    }

    #[test]
    fn arbitrary_questgiver_failed_bodies_remain_bounded(bytes in collection::vec(proptest::arbitrary::any::<u8>(), 0..512)) {
        if let Ok(value) = SmsgQuestgiverQuestFailed::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
            prop_assert_eq!(value.encoded_body_len().unwrap(), bytes.len());
        }
    }

    #[test]
    fn arbitrary_questgiver_list_bodies_remain_bounded(bytes in collection::vec(proptest::arbitrary::any::<u8>(), 0..512)) {
        if let Ok(value) = SmsgQuestgiverQuestList::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
            prop_assert_eq!(value.encoded_body_len().unwrap(), bytes.len());
        }
    }

    #[test]
    fn arbitrary_questgiver_request_items_bodies_remain_bounded(bytes in collection::vec(proptest::arbitrary::any::<u8>(), 0..512)) {
        if let Ok(value) = SmsgQuestgiverRequestItems::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
            prop_assert_eq!(value.encoded_body_len().unwrap(), bytes.len());
        }
    }

    #[test]
    fn arbitrary_questgiver_details_bodies_remain_bounded(bytes in collection::vec(proptest::arbitrary::any::<u8>(), 0..512)) {
        if let Ok(value) = SmsgQuestgiverQuestDetails::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
            prop_assert_eq!(value.encoded_body_len().unwrap(), bytes.len());
        }
    }

    #[test]
    fn arbitrary_questgiver_offer_bodies_remain_bounded(bytes in collection::vec(proptest::arbitrary::any::<u8>(), 0..512)) {
        if let Ok(value) = SmsgQuestgiverOfferReward::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
            prop_assert_eq!(value.encoded_body_len().unwrap(), bytes.len());
        }
    }
}
