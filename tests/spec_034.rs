//! SPEC-034 inventory, equipment, item-message and evidence-review regressions.

use std::num::NonZeroU32;

use proptest::{collection, prop_assert_eq, proptest};
use wrath_protocol::codec::ReadError;
use wrath_protocol::types::{F32Bits, Guid, PrimitiveError, Vector4, WireCString};
use wrath_protocol::world::messages::inventory::{
    CmsgAutoEquipItem, CmsgAutoEquipItemSlot, CmsgAutoStoreBagItem, CmsgAutoStoreGroundItem,
    CmsgDestroyItem, CmsgEquipmentSetSave, CmsgEquipmentSetUse, CmsgInspect, CmsgItemRefund,
    CmsgItemRefundInfo, CmsgOpenItem, CmsgReadItem, CmsgSetAmmo, CmsgSocketGems, CmsgSplitItem,
    CmsgSwapInvItem, CmsgSwapItem, CmsgToggleCloak, CmsgToggleHelm, CmsgUseItem, CmsgUseItemFields,
    CmsgWrapItem, EquipmentSetIconName, EquipmentSetListItem, EquipmentSetName,
    EquipmentSetUseEntry, InventoryChangeFailureFields, InventoryError, InventoryFailureDetails,
    InventoryFailureExtra, ItemRefundExtra, ItemRefundResult, ItemRefundSuccess, SmsgBuyFailed,
    SmsgEquipmentSetList, SmsgEquipmentSetSaved, SmsgEquipmentSetUseResult,
    SmsgInventoryChangeFailure, SmsgItemCooldown, SmsgItemEnchantTimeUpdate, SmsgItemPushResult,
    SmsgItemRefundInfoResponse, SmsgItemRefundResult, SmsgItemTimeUpdate, SmsgOpenContainer,
    SmsgReadItemFailed, SmsgReadItemOk, SmsgSocketGemsResult,
};
use wrath_protocol::world::messages::query::{
    QueryError, SmsgItemQueryMultipleResponse, SmsgItemQuerySingleResponse,
};
use wrath_protocol::world::messages::spell_cast::{
    CastMovementUpdate, CastTrajectory, SpellCastError, SpellCastTargets, SpellId, SpellTargetFlags,
};
use wrath_protocol::world::movement::info::{
    ExtraMovementFlags, MovementFlags, MovementInfo, MovementInfoError, MovementInfoFields,
};
use wrath_protocol::world::opcode::{
    ClientOpcode, CodecStatus, ServerOpcode, resolve_client_opcode, resolve_server_opcode,
};

#[expect(
    clippy::unwrap_used,
    reason = "checked-in fixture literals contain valid hexadecimal octets"
)]
fn fixture(text: &str) -> Vec<u8> {
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).unwrap())
        .collect()
}

fn is_truncated(error: &InventoryError) -> bool {
    matches!(
        error,
        InventoryError::Read(ReadError::Truncated { .. } | ReadError::MissingTerminator { .. })
            | InventoryError::Primitive(PrimitiveError::Read(
                ReadError::Truncated { .. } | ReadError::MissingTerminator { .. },
            ))
            | InventoryError::SpellCast(
                SpellCastError::Read(ReadError::Truncated { .. })
                    | SpellCastError::Primitive(PrimitiveError::Read(ReadError::Truncated { .. }))
                    | SpellCastError::MovementInfo(MovementInfoError::Read(
                        ReadError::Truncated { .. }
                    )),
            )
    )
}

#[expect(
    clippy::unwrap_used,
    reason = "fixture prefix slices are bounded by their explicit lengths"
)]
fn assert_body_boundaries<T>(bytes: &[u8], decode: fn(&[u8]) -> Result<T, InventoryError>) {
    for end in 0..bytes.len() {
        let prefix = bytes.get(..end).unwrap();
        assert!(
            decode(prefix).is_err_and(|error| is_truncated(&error)),
            "prefix {end}"
        );
    }
    let mut trailing = bytes.to_vec();
    trailing.push(0xEE);
    assert!(matches!(
        decode(&trailing),
        Err(InventoryError::Read(ReadError::TrailingBytes { .. }))
    ));
}

#[expect(
    clippy::unwrap_used,
    reason = "empty target fixture has no selector-dependent fields"
)]
fn empty_spell_targets() -> SpellCastTargets {
    SpellCastTargets::try_new(SpellTargetFlags::from_bits(0), None, None, None, None, None).unwrap()
}

#[expect(
    clippy::unwrap_used,
    reason = "checked item-use fixture values satisfy message invariants"
)]
fn item_use_message(
    cast_flags: u8,
    targets: SpellCastTargets,
    trajectory: Option<CastTrajectory>,
) -> CmsgUseItem {
    CmsgUseItem::try_new(CmsgUseItemFields {
        bag_index: 0xFF,
        bag_slot: 0x18,
        cast_count: 0x05,
        spell_id: SpellId::new(0x1122_3344),
        item_guid: Guid::new(0x0807_0605_0403_0201),
        glyph_index: 0xAABB_CCDD,
        cast_flags,
        targets,
        trajectory,
    })
    .unwrap()
}

#[expect(
    clippy::unwrap_used,
    reason = "fixture movement fields satisfy native movement-mask invariants"
)]
fn item_use_movement_info() -> MovementInfo {
    MovementInfo::try_from(MovementInfoFields {
        flags: MovementFlags::from_bits(0),
        extra_flags: ExtraMovementFlags::from_bits(0),
        timestamp: 0x1122_3344,
        position: Vector4::new([
            F32Bits::from_bits(0x3F80_0000),
            F32Bits::from_bits(0x4000_0000),
            F32Bits::from_bits(0x4040_0000),
            F32Bits::from_bits(0x4080_0000),
        ]),
        transport: None,
        pitch: None,
        fall_time: 0x0102_0304,
        jump: None,
        spline_elevation: None,
    })
    .unwrap()
}

#[expect(
    clippy::unwrap_used,
    reason = "expected values satisfy reviewed cast and movement invariants"
)]
fn item_use_fixture_cases() -> [(&'static str, &'static str, CmsgUseItem); 5] {
    let empty = empty_spell_targets();
    let trajectory_with_movement = CastTrajectory::new(
        F32Bits::from_bits(0x3F80_0000),
        F32Bits::from_bits(0x4000_0000),
        Some(CastMovementUpdate::new(
            0xB7,
            Guid::new(0),
            item_use_movement_info(),
        )),
    );
    let noncanonical_trajectory = CastTrajectory::try_new_with_selector(
        F32Bits::from_bits(0x3F80_0000),
        F32Bits::from_bits(0x4000_0000),
        0x02,
        trajectory_with_movement.movement(),
    )
    .unwrap();
    let targeted = SpellCastTargets::try_new(
        SpellTargetFlags::from_bits(0x02),
        Some(Guid::new(0x0807_0605_0403_0201)),
        None,
        None,
        None,
        None,
    )
    .unwrap();
    [
        (
            "zero target, no trajectory",
            include_str!("fixtures/spec_034/use-base.hex"),
            item_use_message(0, empty, None),
        ),
        (
            "zero target, trajectory without movement",
            include_str!("fixtures/spec_034/use-trajectory.hex"),
            item_use_message(
                0x02,
                empty,
                Some(CastTrajectory::new(
                    F32Bits::from_bits(0x3F80_0000),
                    F32Bits::from_bits(0x4000_0000),
                    None,
                )),
            ),
        ),
        (
            "zero target, trajectory with movement",
            include_str!("fixtures/spec_034/use-movement.hex"),
            item_use_message(0x02, empty, Some(trajectory_with_movement)),
        ),
        (
            "unknown cast bit and noncanonical movement selector",
            include_str!("fixtures/spec_034/use-movement-unknown-selectors.hex"),
            item_use_message(0x82, empty, Some(noncanonical_trajectory)),
        ),
        (
            "target fields precede selected trajectory",
            include_str!("fixtures/spec_034/use-target-and-trajectory.hex"),
            item_use_message(
                0x02,
                targeted,
                Some(CastTrajectory::new(
                    F32Bits::from_bits(0x3F80_0000),
                    F32Bits::from_bits(0x4000_0000),
                    None,
                )),
            ),
        ),
    ]
}

#[test]
fn item_use_native_body_matches_prefix_target_and_trajectory_fixtures() {
    for (label, literal, expected) in item_use_fixture_cases() {
        let bytes = fixture(literal);
        let decoded = CmsgUseItem::decode_body(&bytes).unwrap();
        assert_eq!(decoded, expected, "{label}");
        assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len(), "{label}");
        assert_eq!(decoded.encode_body().unwrap(), bytes, "{label}");
        assert_body_boundaries(&bytes, CmsgUseItem::decode_body);
    }
}

#[test]
fn item_use_rejects_trailing_bytes_and_constructor_selector_mismatch() {
    let trailing = fixture(include_str!("fixtures/spec_034/use-trailing.hex"));
    assert!(matches!(
        CmsgUseItem::decode_body(&trailing),
        Err(InventoryError::Read(ReadError::TrailingBytes {
            offset: 24,
            remaining: 1
        }))
    ));
    assert!(matches!(
        CmsgUseItem::try_new(CmsgUseItemFields {
            bag_index: 0,
            bag_slot: 0,
            cast_count: 0,
            spell_id: SpellId::new(0),
            item_guid: Guid::new(0),
            glyph_index: 0,
            cast_flags: 0,
            targets: empty_spell_targets(),
            trajectory: Some(CastTrajectory::new(
                F32Bits::from_bits(0),
                F32Bits::from_bits(0),
                None,
            )),
        }),
        Err(InventoryError::ConditionalFieldMismatch {
            field: "trajectory",
            ..
        })
    ));
}

#[test]
fn item_query_multiple_mixed_fixture_matches_native_batch_layout() {
    assert_eq!(SmsgItemQueryMultipleResponse::OPCODE, 0x0059);
    let bytes = fixture(include_str!(
        "fixtures/spec_034/item-query-multiple-mixed-results.hex"
    ));
    let expected_missing = SmsgItemQuerySingleResponse::missing(0x1234_5678).unwrap();
    let item_bytes = fixture(include_str!("fixtures/spec_017/item-present.hex"));
    let expected_present = SmsgItemQuerySingleResponse::decode_body(&item_bytes).unwrap();
    let expected =
        SmsgItemQueryMultipleResponse::new(vec![expected_missing, expected_present]).unwrap();

    let decoded = SmsgItemQueryMultipleResponse::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.entries().len(), 2);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    for end in 0..bytes.len() {
        assert!(
            SmsgItemQueryMultipleResponse::decode_body(bytes.get(..end).unwrap()).is_err(),
            "prefix {end}"
        );
    }
    let mut trailing = bytes;
    trailing.push(0xEE);
    assert!(matches!(
        SmsgItemQueryMultipleResponse::decode_body(&trailing),
        Err(QueryError::Read(ReadError::TrailingBytes { .. }))
    ));
}

#[test]
fn item_query_multiple_count_boundaries_are_explicit() {
    let empty = SmsgItemQueryMultipleResponse::decode_body(&[0]).unwrap();
    assert_eq!(empty.entries(), []);
    assert_eq!(empty.encode_body().unwrap(), [0]);

    let maximum = (0..u32::from(u8::MAX))
        .map(|entry| SmsgItemQuerySingleResponse::missing(entry).unwrap())
        .collect();
    let maximum = SmsgItemQueryMultipleResponse::new(maximum).unwrap();
    let bytes = maximum.encode_body().unwrap();
    assert_eq!(bytes.len(), 1 + usize::from(u8::MAX) * 4);
    assert_eq!(
        SmsgItemQueryMultipleResponse::decode_body(&bytes).unwrap(),
        maximum
    );

    let over_limit = (0..=u32::from(u8::MAX))
        .map(|entry| SmsgItemQuerySingleResponse::missing(entry).unwrap())
        .collect();
    assert!(matches!(
        SmsgItemQueryMultipleResponse::new(over_limit),
        Err(QueryError::TooManyMultipleItems { count: 256 })
    ));

    let key_count = usize::from(u8::MAX);
    let mut infeasible = vec![u8::MAX];
    infeasible.extend(std::iter::repeat_n(0, key_count.checked_mul(4).unwrap()));
    assert!(matches!(
        SmsgItemQueryMultipleResponse::decode_body(&infeasible),
        Err(QueryError::Read(ReadError::Truncated { .. }))
    ));
}

#[test]
fn opcodes_match_each_native_direction() {
    assert_eq!(CmsgAutoEquipItem::OPCODE, 0x010A);
    assert_eq!(CmsgOpenItem::OPCODE, 0x00AC);
    assert_eq!(CmsgReadItem::OPCODE, 0x00AD);
    assert_eq!(CmsgUseItem::OPCODE, 0x00AB);
    assert_eq!(CmsgWrapItem::OPCODE, 0x01D3);
    assert_eq!(CmsgToggleHelm::OPCODE, 0x02B9);
    assert_eq!(CmsgToggleCloak::OPCODE, 0x02BA);
    assert_eq!(CmsgSocketGems::OPCODE, 0x0347);
    assert_eq!(CmsgEquipmentSetSave::OPCODE, 0x04BD);
    assert_eq!(CmsgEquipmentSetUse::OPCODE, 0x04D5);
    assert_eq!(CmsgSetAmmo::OPCODE, 0x0268);
    assert_eq!(SmsgItemRefundInfoResponse::OPCODE, 0x04B2);
    assert_eq!(CmsgItemRefundInfo::OPCODE, 0x04B3);
    assert_eq!(CmsgItemRefund::OPCODE, 0x04B4);
    assert_eq!(SmsgItemRefundResult::OPCODE, 0x04B5);
    assert_eq!(SmsgReadItemOk::OPCODE, 0x00AE);
    assert_eq!(SmsgReadItemFailed::OPCODE, 0x00AF);
    assert_eq!(SmsgItemCooldown::OPCODE, 0x00B0);
    assert_eq!(SmsgItemTimeUpdate::OPCODE, 0x01EA);
    assert_eq!(SmsgItemEnchantTimeUpdate::OPCODE, 0x01EB);
    assert_eq!(CmsgInspect::OPCODE, 0x0114);
    assert_eq!(CmsgAutoStoreGroundItem::OPCODE, 0x0107);
    assert_eq!(CmsgAutoStoreBagItem::OPCODE, 0x010B);
    assert_eq!(CmsgSwapItem::OPCODE, 0x010C);
    assert_eq!(CmsgSwapInvItem::OPCODE, 0x010D);
    assert_eq!(CmsgSplitItem::OPCODE, 0x010E);
    assert_eq!(CmsgAutoEquipItemSlot::OPCODE, 0x010F);
    assert_eq!(CmsgDestroyItem::OPCODE, 0x0111);
    assert_eq!(SmsgInventoryChangeFailure::OPCODE, 0x0112);
    assert_eq!(SmsgOpenContainer::OPCODE, 0x0113);
    assert_eq!(SmsgEquipmentSetSaved::OPCODE, 0x0137);
    assert_eq!(SmsgEquipmentSetList::OPCODE, 0x04BC);
    assert_eq!(SmsgEquipmentSetUseResult::OPCODE, 0x04D6);
    assert_eq!(SmsgSocketGemsResult::OPCODE, 0x050B);
    assert_eq!(SmsgItemPushResult::OPCODE, 0x0166);
    assert_eq!(SmsgBuyFailed::OPCODE, 0x01A5);

    let client_codecs = [
        0x00AB_u16, 0x00AC, 0x00AD, 0x0107, 0x010A, 0x010B, 0x010C, 0x010D, 0x010E, 0x010F, 0x0111,
        0x0114, 0x01D3, 0x0268, 0x02B9, 0x02BA, 0x0347, 0x04B3, 0x04B4, 0x04BD, 0x04D5,
    ];
    for opcode in client_codecs {
        let info = resolve_client_opcode(ClientOpcode::new(u32::from(opcode))).unwrap();
        assert_eq!(
            info.codec_status(),
            CodecStatus::Implemented,
            "{opcode:#06X}"
        );
        assert!(
            resolve_server_opcode(ServerOpcode::new(opcode)).is_err(),
            "{opcode:#06X}"
        );
    }

    let server_codecs = [
        0x0059_u16, 0x00AE, 0x00AF, 0x00B0, 0x0112, 0x0113, 0x0137, 0x0166, 0x01A5, 0x01EA, 0x01EB,
        0x04B2, 0x04B5, 0x04BC, 0x04D6, 0x050B,
    ];
    for opcode in server_codecs {
        let info = resolve_server_opcode(ServerOpcode::new(opcode)).unwrap();
        assert_eq!(
            info.codec_status(),
            CodecStatus::Implemented,
            "{opcode:#06X}"
        );
        assert!(
            resolve_client_opcode(ClientOpcode::new(u32::from(opcode))).is_err(),
            "{opcode:#06X}"
        );
    }
}

#[test]
fn set_ammo_literal_matches_native_raw_item_id() {
    let bytes = fixture(include_str!("fixtures/spec_034/set-ammo-raw-item-id.hex"));
    let expected = CmsgSetAmmo {
        item_id: 0x1122_3344,
    };
    let decoded = CmsgSetAmmo::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), 4);
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, CmsgSetAmmo::decode_body);
}

#[test]
fn refund_result_success_literal_matches_native_u32_branch() {
    let bytes = fixture(include_str!(
        "fixtures/spec_034/item-refund-result-success-full-tail.hex"
    ));
    let expected = SmsgItemRefundResult {
        item_guid: Guid::new(0x0807_0605_0403_0201),
        result: ItemRefundResult::Success(ItemRefundSuccess {
            money_cost: 0x1122_3344,
            honor_point_cost: 0x5566_7788,
            arena_point_cost: 0x99AA_BBCC,
            extra_items: [
                ItemRefundExtra {
                    item_id: 0x0102_0304,
                    amount: 0x1112_1314,
                },
                ItemRefundExtra {
                    item_id: 0x2122_2324,
                    amount: 0x3132_3334,
                },
                ItemRefundExtra {
                    item_id: 0x4142_4344,
                    amount: 0x5152_5354,
                },
                ItemRefundExtra {
                    item_id: 0x6162_6364,
                    amount: 0x7172_7374,
                },
                ItemRefundExtra {
                    item_id: 0x8182_8384,
                    amount: 0x9192_9394,
                },
            ],
        }),
    };
    let decoded = SmsgItemRefundResult::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), 64);
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, SmsgItemRefundResult::decode_body);
}

#[test]
fn refund_result_nonzero_literals_preserve_full_u32_codes() {
    let cases = [
        (
            "known failure 10",
            fixture(include_str!(
                "fixtures/spec_034/item-refund-result-failure-code-10-u32.hex"
            )),
            SmsgItemRefundResult {
                item_guid: Guid::new(0x8877_6655_4433_2211),
                result: ItemRefundResult::Failure(NonZeroU32::new(10).unwrap()),
            },
        ),
        (
            "unknown nonzero status",
            fixture(include_str!(
                "fixtures/spec_034/item-refund-result-unknown-nonzero-u32.hex"
            )),
            SmsgItemRefundResult {
                item_guid: Guid::new(0x1020_3040_5060_7080),
                result: ItemRefundResult::Failure(NonZeroU32::new(0xA1B2_C3D4).unwrap()),
            },
        ),
    ];
    for (label, bytes, expected) in cases {
        let decoded = SmsgItemRefundResult::decode_body(&bytes).unwrap();
        assert_eq!(decoded, expected, "{label}");
        assert_eq!(decoded.encoded_body_len().unwrap(), 12, "{label}");
        assert_eq!(decoded.encode_body().unwrap(), bytes, "{label}");
        assert_body_boundaries(&bytes, SmsgItemRefundResult::decode_body);
    }
}

#[test]
fn item_refund_request_literal_matches_native_full_guid() {
    let bytes = fixture(include_str!(
        "fixtures/spec_034/item-refund-request-full-guid.hex"
    ));
    let expected = CmsgItemRefund {
        item_guid: Guid::new(0x0123_4567_89AB_CDEF),
    };
    let decoded = CmsgItemRefund::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), 8);
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, CmsgItemRefund::decode_body);
}

#[test]
fn refund_info_request_literal_matches_native_full_guid() {
    let bytes = fixture(include_str!(
        "fixtures/spec_034/item-refund-info-request-full-guid.hex"
    ));
    let expected = CmsgItemRefundInfo {
        item_guid: Guid::new(0x8877_6655_4433_2211),
    };
    let decoded = CmsgItemRefundInfo::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), 8);
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, CmsgItemRefundInfo::decode_body);
}

#[test]
fn refund_info_literal_matches_native_fixed_cost_layout() {
    let bytes = fixture(include_str!(
        "fixtures/spec_034/item-refund-info-response-full-layout.hex"
    ));
    let expected = SmsgItemRefundInfoResponse {
        item_guid: Guid::new(0x0807_0605_0403_0201),
        money_cost: 0x1122_3344,
        honor_point_cost: 0x5566_7788,
        arena_point_cost: 0x99AA_BBCC,
        extra_items: [
            ItemRefundExtra {
                item_id: 0x0102_0304,
                amount: 0x1112_1314,
            },
            ItemRefundExtra {
                item_id: 0x2122_2324,
                amount: 0x3132_3334,
            },
            ItemRefundExtra {
                item_id: 0x4142_4344,
                amount: 0x5152_5354,
            },
            ItemRefundExtra {
                item_id: 0x6162_6364,
                amount: 0x7172_7374,
            },
            ItemRefundExtra {
                item_id: 0x8182_8384,
                amount: 0x9192_9394,
            },
        ],
        unknown1: 0xA1A2_A3A4,
        time_since_loss: 0xB1B2_B3B4,
    };
    let decoded = SmsgItemRefundInfoResponse::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), 68);
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, SmsgItemRefundInfoResponse::decode_body);
}

#[test]
fn socket_gems_literal_matches_native_full_guid_array() {
    let bytes = fixture(include_str!(
        "fixtures/spec_034/socket-gems-full-guid-array.hex"
    ));
    let expected = CmsgSocketGems {
        item_guid: Guid::new(0x0807_0605_0403_0201),
        gem_guids: [
            Guid::new(0x1817_1615_1413_1211),
            Guid::new(0x2827_2625_2423_2221),
            Guid::new(0x3837_3635_3433_3231),
        ],
    };
    let decoded = CmsgSocketGems::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), 32);
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, CmsgSocketGems::decode_body);
}

#[test]
fn socket_gems_result_four_word_literal_matches_native_and_writer() {
    let bytes = fixture(include_str!(
        "fixtures/spec_034/socket-gems-result-four-enchantments.hex"
    ));
    let expected = SmsgSocketGemsResult::new(
        Guid::new(0x0102_0304_0506_0708),
        [0x1122_3344, 0x5566_7788, 0x99AA_BBCC, 0xDDEE_FF00],
    );
    let decoded = SmsgSocketGemsResult::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), 24);
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, SmsgSocketGemsResult::decode_body);
}

#[test]
fn helm_visibility_native_literals_are_one_raw_octet() {
    let cases = [
        (
            include_str!("fixtures/spec_034/toggle-helm-hide.hex"),
            CmsgToggleHelm { show_helm: 0 },
        ),
        (
            include_str!("fixtures/spec_034/toggle-helm-show.hex"),
            CmsgToggleHelm { show_helm: 1 },
        ),
    ];
    for (literal, expected) in cases {
        let bytes = fixture(literal);
        let decoded = CmsgToggleHelm::decode_body(&bytes).unwrap();
        assert_eq!(decoded, expected);
        assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
        assert_eq!(decoded.encode_body().unwrap(), bytes);
        assert_body_boundaries(&bytes, CmsgToggleHelm::decode_body);
    }
}

#[test]
fn cloak_visibility_native_literals_are_one_raw_octet() {
    let cases = [
        (
            include_str!("fixtures/spec_034/toggle-cloak-hide.hex"),
            CmsgToggleCloak { show_cloak: 0 },
        ),
        (
            include_str!("fixtures/spec_034/toggle-cloak-show.hex"),
            CmsgToggleCloak { show_cloak: 1 },
        ),
    ];
    for (literal, expected) in cases {
        let bytes = fixture(literal);
        let decoded = CmsgToggleCloak::decode_body(&bytes).unwrap();
        assert_eq!(decoded, expected);
        assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
        assert_eq!(decoded.encode_body().unwrap(), bytes);
        assert_body_boundaries(&bytes, CmsgToggleCloak::decode_body);
    }
}

#[test]
fn wrap_item_literal_matches_native_four_octet_body() {
    let bytes = fixture(include_str!(
        "fixtures/spec_034/wrap-item-four-raw-octets.hex"
    ));
    let expected = CmsgWrapItem {
        gift_bag_index: 0xFF,
        gift_slot: 0x17,
        item_bag_index: 0xFE,
        item_slot: 0x80,
    };
    let decoded = CmsgWrapItem::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), 4);
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, CmsgWrapItem::decode_body);
}

#[test]
fn item_action_literals_match_fields_lengths_and_complete_boundaries() {
    let bytes = fixture(include_str!("fixtures/spec_034/autoequip-item.hex"));
    let expected = CmsgAutoEquipItem {
        source_bag: 0xFF,
        source_slot: 0x18,
    };
    let decoded = CmsgAutoEquipItem::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, CmsgAutoEquipItem::decode_body);

    let bytes = fixture(include_str!("fixtures/spec_034/autostore-bag-item.hex"));
    let expected = CmsgAutoStoreBagItem {
        source_bag: 0xFE,
        source_slot: 0x81,
        destination_bag: 0x02,
    };
    let decoded = CmsgAutoStoreBagItem::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, CmsgAutoStoreBagItem::decode_body);

    let bytes = fixture(include_str!("fixtures/spec_034/swap-item.hex"));
    let expected = CmsgSwapItem {
        destination_bag: 1,
        destination_slot: 2,
        source_bag: 3,
        source_slot: 4,
    };
    let decoded = CmsgSwapItem::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, CmsgSwapItem::decode_body);

    let bytes = fixture(include_str!("fixtures/spec_034/swap-inventory-item.hex"));
    let expected = CmsgSwapInvItem {
        destination_slot: 0xFF,
        source_slot: 0x80,
    };
    let decoded = CmsgSwapInvItem::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, CmsgSwapInvItem::decode_body);

    let bytes = fixture(include_str!("fixtures/spec_034/split-item-u32-count.hex"));
    let expected = CmsgSplitItem {
        source_bag: 0xFE,
        source_slot: 0x81,
        destination_bag: 2,
        destination_slot: 3,
        amount: 0x1234_5678,
    };
    let decoded = CmsgSplitItem::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, CmsgSplitItem::decode_body);

    let bytes = fixture(include_str!(
        "fixtures/spec_034/autoequip-item-slot-full-guid.hex"
    ));
    let expected = CmsgAutoEquipItemSlot {
        item_guid: Guid::new(0x8000_0000_0000_0001),
        destination_slot: 0xFD,
    };
    let decoded = CmsgAutoEquipItemSlot::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, CmsgAutoEquipItemSlot::decode_body);

    let bytes = fixture(include_str!(
        "fixtures/spec_034/destroy-item-six-octets.hex"
    ));
    let expected = CmsgDestroyItem {
        bag: 0x10,
        slot: 0x20,
        amount: 0x30,
        unknown1: 0x40,
        unknown2: 0x50,
        unknown3: 0x60,
    };
    let decoded = CmsgDestroyItem::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, CmsgDestroyItem::decode_body);
}

#[test]
fn open_read_and_cooldown_literals_match_native_bodies() {
    let bytes = fixture(include_str!("fixtures/spec_034/open-item-raw-bag-slot.hex"));
    let expected = CmsgOpenItem {
        bag_index: 0xFE,
        slot: 0x81,
    };
    let decoded = CmsgOpenItem::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, CmsgOpenItem::decode_body);

    let bytes = fixture(include_str!("fixtures/spec_034/read-item-raw-bag-slot.hex"));
    let expected = CmsgReadItem {
        bag_index: 0xFF,
        slot: 0x17,
    };
    let decoded = CmsgReadItem::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, CmsgReadItem::decode_body);

    let bytes = fixture(include_str!("fixtures/spec_034/read-item-ok-full-guid.hex"));
    let expected = SmsgReadItemOk {
        item_guid: Guid::new(0x0807_0605_0403_0201),
    };
    let decoded = SmsgReadItemOk::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, SmsgReadItemOk::decode_body);

    let bytes = fixture(include_str!(
        "fixtures/spec_034/item-cooldown-full-guid-spell.hex"
    ));
    let expected = SmsgItemCooldown {
        item_guid: Guid::new(0x0807_0605_0403_0201),
        spell_id: 0x1122_3344,
    };
    let decoded = SmsgItemCooldown::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, SmsgItemCooldown::decode_body);
}

#[test]
fn read_item_failed_literal_matches_reviewed_guid_only_contract() {
    let bytes = fixture(include_str!(
        "fixtures/spec_034/read-item-failed-full-guid.hex"
    ));
    let expected = SmsgReadItemFailed {
        item_guid: Guid::new(0x0807_0605_0403_0201),
    };
    let decoded = SmsgReadItemFailed::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), 8);
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, SmsgReadItemFailed::decode_body);
}

#[test]
fn inspect_literal_matches_native_full_guid_body() {
    let bytes = fixture(include_str!("fixtures/spec_034/inspect-full-guid.hex"));
    let expected = CmsgInspect {
        target_guid: Guid::new(0x8000_0000_0000_0001),
    };
    let decoded = CmsgInspect::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, CmsgInspect::decode_body);
}

#[test]
fn item_time_update_literals_match_native_bodies() {
    let bytes = fixture(include_str!(
        "fixtures/spec_034/item-time-update-full-guid-duration.hex"
    ));
    let expected = SmsgItemTimeUpdate {
        item_guid: Guid::new(0x0807_0605_0403_0201),
        duration: 0x1122_3344,
    };
    let decoded = SmsgItemTimeUpdate::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, SmsgItemTimeUpdate::decode_body);

    let bytes = fixture(include_str!(
        "fixtures/spec_034/enchant-time-update-full-layout.hex"
    ));
    let expected = SmsgItemEnchantTimeUpdate {
        item_guid: Guid::new(0x0102_0304_0506_0708),
        slot: 0x1122_3344,
        duration: 0x5566_7788,
        player_guid: Guid::new(0x8877_6655_4433_2211),
    };
    let decoded = SmsgItemEnchantTimeUpdate::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, SmsgItemEnchantTimeUpdate::decode_body);
}

#[test]
fn ground_item_container_and_equipment_set_literals_match_native_bodies() {
    let bytes = fixture(include_str!(
        "fixtures/spec_034/autostore-ground-item-full-guid.hex"
    ));
    let expected = CmsgAutoStoreGroundItem {
        item_guid: Guid::new(0x0807_0605_0403_0201),
    };
    let decoded = CmsgAutoStoreGroundItem::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, CmsgAutoStoreGroundItem::decode_body);

    let bytes = fixture(include_str!(
        "fixtures/spec_034/open-container-full-guid.hex"
    ));
    let expected = SmsgOpenContainer {
        container_guid: Guid::new(0x0807_0605_0403_0201),
    };
    let decoded = SmsgOpenContainer::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, SmsgOpenContainer::decode_body);

    let bytes = fixture(include_str!(
        "fixtures/spec_034/equipment-set-saved-packed-guid.hex"
    ));
    let expected = SmsgEquipmentSetSaved {
        index: 0x1122_3344,
        guid: Guid::new(0x0807_0605_0403_0201),
    };
    let decoded = SmsgEquipmentSetSaved::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, SmsgEquipmentSetSaved::decode_body);
}

#[test]
fn equipment_set_list_literals_match_native_packed_records() {
    let empty_bytes = fixture(include_str!(
        "fixtures/spec_034/equipment-set-list-empty.hex"
    ));
    let empty = SmsgEquipmentSetList::decode_body(&empty_bytes).unwrap();
    assert_eq!(empty.equipment_sets(), []);
    assert_eq!(empty.encoded_body_len().unwrap(), empty_bytes.len());
    assert_eq!(empty.encode_body().unwrap(), empty_bytes);
    assert_body_boundaries(&empty_bytes, SmsgEquipmentSetList::decode_body);

    let bytes = fixture(include_str!(
        "fixtures/spec_034/equipment-set-list-packed-record.hex"
    ));
    let equipment = [
        Guid::new(0x0102_0304_0506_0708),
        Guid::new(0),
        Guid::new(0xAB),
        Guid::new(0xCD00),
        Guid::new(0xEF00_0000),
        Guid::new(0x1234_0000),
        Guid::new(0x5678),
        Guid::new(0x00AA_0000_0000),
        Guid::new(0xBB00_0000_0000),
        Guid::new(0xCC00_0000_0000_0000),
        Guid::new(0x1122_3344),
        Guid::new(0x5566_7788_0000),
        Guid::new(0x1234_0000_0000),
        Guid::new(0x5678_0000_0000),
        Guid::new(0x1234_0000_0000_0000),
        Guid::new(0x8000_0000_0000_0001),
        Guid::new(0x1122_3344_5566_7788),
        Guid::new(0x0100_0000_0000_0000),
        Guid::new(0xFF00),
    ];
    let item = EquipmentSetListItem::new(
        Guid::new(0x8877_6655_4433_2211),
        0x1122_3344,
        EquipmentSetName::try_new(WireCString::try_from_bytes(b"Set A").unwrap()).unwrap(),
        EquipmentSetIconName::try_new(WireCString::try_from_bytes(b"IconOne").unwrap()).unwrap(),
        equipment,
    );
    let expected = SmsgEquipmentSetList::try_new(vec![item]).unwrap();
    let decoded = SmsgEquipmentSetList::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, SmsgEquipmentSetList::decode_body);
}

#[test]
fn equipment_set_list_enforces_native_string_widths_and_bounds_counts() {
    let bytes = fixture(include_str!(
        "fixtures/spec_034/equipment-set-list-capped-strings.hex"
    ));
    assert_eq!(bytes.len(), 412);
    let decoded = SmsgEquipmentSetList::decode_body(&bytes).unwrap();
    assert_eq!(decoded.equipment_sets().len(), 1);
    let record = decoded.equipment_sets().first().unwrap();
    assert_eq!(
        record.name.as_bytes(),
        &[0x41; EquipmentSetName::MAX_CONTENT_LEN]
    );
    assert_eq!(
        record.icon_name.as_bytes(),
        &[0x42; EquipmentSetIconName::MAX_CONTENT_LEN]
    );
    assert_eq!(record.equipment, [Guid::new(0); 19]);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, SmsgEquipmentSetList::decode_body);

    let too_long_name = WireCString::try_from_bytes(&[b'A'; 128]).unwrap();
    assert!(matches!(
        EquipmentSetName::try_new(too_long_name),
        Err(InventoryError::InvalidEquipmentSetString { .. })
    ));
    let too_long_icon = WireCString::try_from_bytes(&[b'B'; 256]).unwrap();
    assert!(matches!(
        EquipmentSetIconName::try_new(too_long_icon),
        Err(InventoryError::InvalidEquipmentSetString { .. })
    ));
    let mut overlong_name = vec![1, 0, 0, 0, 0, 0, 0, 0, 0];
    overlong_name.extend_from_slice(&[b'A'; EquipmentSetName::MAX_WIRE_LEN]);
    assert!(matches!(
        SmsgEquipmentSetList::decode_body(&overlong_name),
        Err(InventoryError::Read(ReadError::MissingTerminator { .. }))
    ));

    let mut overlong_icon = vec![1, 0, 0, 0, 0, 0, 0, 0, 0, b'n', 0];
    overlong_icon.extend_from_slice(&[b'B'; EquipmentSetIconName::MAX_WIRE_LEN]);
    assert!(matches!(
        SmsgEquipmentSetList::decode_body(&overlong_icon),
        Err(InventoryError::Read(ReadError::MissingTerminator { .. }))
    ));

    let huge_count = [0xFF; 4];
    assert!(matches!(
        SmsgEquipmentSetList::decode_body(&huge_count),
        Err(InventoryError::Read(ReadError::Truncated { .. })
            | InventoryError::LengthOverflow { .. })
    ));
}

#[test]
fn equipment_set_save_literals_match_native_packed_fields() {
    let empty_bytes = fixture(include_str!(
        "fixtures/spec_034/equipment-set-save-empty-strings.hex"
    ));
    let empty = CmsgEquipmentSetSave::new(
        Guid::new(0),
        0,
        WireCString::try_from_bytes(b"").unwrap(),
        WireCString::try_from_bytes(b"").unwrap(),
        [Guid::new(0); 19],
    );
    let decoded_empty = CmsgEquipmentSetSave::decode_body(&empty_bytes).unwrap();
    assert_eq!(decoded_empty, empty);
    assert_eq!(decoded_empty.encoded_body_len().unwrap(), 26);
    assert_eq!(decoded_empty.encode_body().unwrap(), empty_bytes);
    assert_body_boundaries(&empty_bytes, CmsgEquipmentSetSave::decode_body);

    let bytes = fixture(include_str!(
        "fixtures/spec_034/equipment-set-save-packed-fields.hex"
    ));
    let equipment = [
        Guid::new(0x0102_0304_0506_0708),
        Guid::new(0),
        Guid::new(0xAB),
        Guid::new(0xCD00),
        Guid::new(0xEF00_0000),
        Guid::new(0x1234_0000),
        Guid::new(0x5678),
        Guid::new(0x00AA_0000_0000),
        Guid::new(0xBB00_0000_0000),
        Guid::new(0xCC00_0000_0000_0000),
        Guid::new(0x1122_3344),
        Guid::new(0x5566_7788_0000),
        Guid::new(0x1234_0000_0000),
        Guid::new(0x5678_0000_0000),
        Guid::new(0x1234_0000_0000_0000),
        Guid::new(0x8000_0000_0000_0001),
        Guid::new(0x1122_3344_5566_7788),
        Guid::new(0x0100_0000_0000_0000),
        Guid::new(0xFF00),
    ];
    let expected = CmsgEquipmentSetSave::new(
        Guid::new(0x8877_6655_4433_2211),
        0x1122_3344,
        WireCString::try_from_bytes(b"abcdefghijklmnop\xFF").unwrap(),
        WireCString::try_from_bytes(&[b'I'; 101]).unwrap(),
        equipment,
    );
    let decoded = CmsgEquipmentSetSave::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.name.as_bytes().len(), 17);
    assert_eq!(decoded.icon_name.as_bytes().len(), 101);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, CmsgEquipmentSetSave::decode_body);
}

#[test]
fn equipment_set_use_literals_match_native_packed_records() {
    let minimum_bytes = fixture(include_str!(
        "fixtures/spec_034/equipment-set-use-minimum.hex"
    ));
    let minimum = CmsgEquipmentSetUse::new([EquipmentSetUseEntry::new(Guid::new(0), 0, 0); 19]);
    let decoded_minimum = CmsgEquipmentSetUse::decode_body(&minimum_bytes).unwrap();
    assert_eq!(decoded_minimum, minimum);
    assert_eq!(minimum_bytes.len(), CmsgEquipmentSetUse::MIN_BODY_LEN);
    assert_eq!(
        decoded_minimum.encoded_body_len().unwrap(),
        minimum_bytes.len()
    );
    assert_eq!(decoded_minimum.encode_body().unwrap(), minimum_bytes);
    assert_body_boundaries(&minimum_bytes, CmsgEquipmentSetUse::decode_body);

    let bytes = fixture(include_str!(
        "fixtures/spec_034/equipment-set-use-packed-records.hex"
    ));
    let entries = [
        EquipmentSetUseEntry::new(Guid::new(0x0102_0304_0506_0708), 0xFE, 0x81),
        EquipmentSetUseEntry::new(Guid::new(0), 0x00, 0xFF),
        EquipmentSetUseEntry::new(Guid::new(1), 0xFF, 0x01),
        EquipmentSetUseEntry::new(Guid::new(0xAB), 0x80, 0x00),
        EquipmentSetUseEntry::new(Guid::new(0xCD00), 0x7F, 0x20),
        EquipmentSetUseEntry::new(Guid::new(0xEF00_0000), 0x10, 0x40),
        EquipmentSetUseEntry::new(Guid::new(0x1234_0000), 0x11, 0x60),
        EquipmentSetUseEntry::new(Guid::new(0x5678), 0x12, 0x80),
        EquipmentSetUseEntry::new(Guid::new(0x00AA_0000_0000), 0x13, 0xA0),
        EquipmentSetUseEntry::new(Guid::new(0xBB00_0000_0000), 0x14, 0xC0),
        EquipmentSetUseEntry::new(Guid::new(0xCC00_0000_0000_0000), 0x15, 0xE0),
        EquipmentSetUseEntry::new(Guid::new(0x1122_3344), 0x16, 0xFE),
        EquipmentSetUseEntry::new(Guid::new(0x5566_7788_0000), 0x17, 0xFD),
        EquipmentSetUseEntry::new(Guid::new(0x1234_0000_0000), 0x18, 0xFC),
        EquipmentSetUseEntry::new(Guid::new(0x5678_0000_0000), 0x19, 0xFB),
        EquipmentSetUseEntry::new(Guid::new(0x1234_0000_0000_0000), 0x1A, 0xFA),
        EquipmentSetUseEntry::new(Guid::new(0x8000_0000_0000_0001), 0x1B, 0xF9),
        EquipmentSetUseEntry::new(Guid::new(0x1122_3344_5566_7788), 0x1C, 0xF8),
        EquipmentSetUseEntry::new(Guid::new(0xFF00), 0x1D, 0xF7),
    ];
    let expected = CmsgEquipmentSetUse::new(entries);
    let decoded = CmsgEquipmentSetUse::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, CmsgEquipmentSetUse::decode_body);

    let maximum_bytes = fixture(include_str!(
        "fixtures/spec_034/equipment-set-use-max-packed-guids.hex"
    ));
    let maximum =
        CmsgEquipmentSetUse::new([EquipmentSetUseEntry::new(Guid::new(u64::MAX), 0, 0); 19]);
    let decoded_maximum = CmsgEquipmentSetUse::decode_body(&maximum_bytes).unwrap();
    assert_eq!(decoded_maximum, maximum);
    assert_eq!(maximum_bytes.len(), CmsgEquipmentSetUse::MAX_BODY_LEN);
    assert_eq!(
        decoded_maximum.encoded_body_len().unwrap(),
        maximum_bytes.len()
    );
    assert_eq!(decoded_maximum.encode_body().unwrap(), maximum_bytes);
    assert_body_boundaries(&maximum_bytes, CmsgEquipmentSetUse::decode_body);
}

#[test]
fn equipment_set_use_result_literals_preserve_raw_octets() {
    let cases = [
        (
            "success-selector",
            include_str!("fixtures/spec_034/equipment-set-use-result-zero.hex"),
            0,
        ),
        (
            "known-failure-selector",
            include_str!("fixtures/spec_034/equipment-set-use-result-failure-4.hex"),
            4,
        ),
        (
            "unknown-selector",
            include_str!("fixtures/spec_034/equipment-set-use-result-unknown-u8.hex"),
            0xFF,
        ),
    ];
    for (label, literal, result) in cases {
        let bytes = fixture(literal);
        let expected = SmsgEquipmentSetUseResult::new(result);
        let decoded = SmsgEquipmentSetUseResult::decode_body(&bytes).unwrap();
        assert_eq!(decoded, expected, "{label}");
        assert_eq!(decoded.encoded_body_len(), 1, "{label}");
        assert_eq!(decoded.encode_body().unwrap(), bytes, "{label}");
        assert_body_boundaries(&bytes, SmsgEquipmentSetUseResult::decode_body);
    }
}

#[test]
fn server_item_notifications_preserve_raw_values() {
    let bytes = fixture(include_str!(
        "fixtures/spec_034/item-push-result-raw-enums.hex"
    ));
    let expected = SmsgItemPushResult {
        player_guid: Guid::new(0x8000_0000_0000_0001),
        source: 0x8000_0001,
        creation_type: 0xFEDC_BA98,
        alert_chat: 0x0102_0304,
        bag_slot: 0xFD,
        item_slot: u32::MAX,
        item_id: 0x1122_3344,
        item_suffix_factor: 0x5566_7788,
        item_random_property_id: 0x99AA_BBCC,
        item_count: 0x0102_0304,
        item_count_in_inventory: 0xAABB_CCDD,
    };
    let decoded = SmsgItemPushResult::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, SmsgItemPushResult::decode_body);

    let bytes = fixture(include_str!("fixtures/spec_034/buy-failed-raw-result.hex"));
    let expected = SmsgBuyFailed {
        vendor_guid: Guid::new(0x8000_0000_0000_0001),
        item_id: 0x1122_3344,
        result: 0xFE,
    };
    let decoded = SmsgBuyFailed::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, SmsgBuyFailed::decode_body);
}

fn inventory_failure_fields(
    result: u8,
    extra: InventoryFailureExtra,
) -> InventoryChangeFailureFields {
    let details = if result == 0 {
        None
    } else {
        Some(InventoryFailureDetails {
            item1: Guid::new(0x8000_0000_0000_0001),
            item2: Guid::new(0x0102_0304_0506_0708),
            bag_type_subclass: 0xFD,
            extra,
        })
    };
    InventoryChangeFailureFields { result, details }
}

#[test]
fn inventory_failure_literals_cover_all_native_result_tails() {
    let cases = [
        (
            "success has no details",
            include_str!("fixtures/spec_034/inventory-failure-success.hex"),
            0,
            InventoryFailureExtra::None,
        ),
        (
            "unknown nonzero result has base details only",
            include_str!("fixtures/spec_034/inventory-failure-unknown-result.hex"),
            0xFE,
            InventoryFailureExtra::None,
        ),
        (
            "cant equip level tail",
            include_str!("fixtures/spec_034/inventory-failure-required-level.hex"),
            1,
            InventoryFailureExtra::RequiredLevel(0xAABB_CCDD),
        ),
        (
            "purchase level tail",
            include_str!("fixtures/spec_034/inventory-failure-purchase-level.hex"),
            87,
            InventoryFailureExtra::RequiredLevel(0x0102_0304),
        ),
        (
            "bind confirmation tail",
            include_str!("fixtures/spec_034/inventory-failure-bind-confirm.hex"),
            81,
            InventoryFailureExtra::AutoEquipBindConfirm {
                first_item: Guid::new(0xFEDC_BA98_7654_3210),
                slot: 0x1122_3344,
                second_item: Guid::new(0x0F1E_2D3C_4B5A_6978),
            },
        ),
        (
            "limit category count tail",
            include_str!("fixtures/spec_034/inventory-failure-limit-count.hex"),
            84,
            InventoryFailureExtra::LimitCategory(0xAABB_CCDD),
        ),
        (
            "limit category socketed tail",
            include_str!("fixtures/spec_034/inventory-failure-limit-socketed.hex"),
            85,
            InventoryFailureExtra::LimitCategory(0x0102_0304),
        ),
        (
            "limit category equipped tail",
            include_str!("fixtures/spec_034/inventory-failure-limit-equipped.hex"),
            89,
            InventoryFailureExtra::LimitCategory(0x8000_0000),
        ),
    ];
    for (label, literal, result, extra) in cases {
        let bytes = fixture(literal);
        let expected =
            SmsgInventoryChangeFailure::try_new(inventory_failure_fields(result, extra)).unwrap();
        let decoded = SmsgInventoryChangeFailure::decode_body(&bytes).unwrap();
        assert_eq!(decoded, expected, "{label}");
        assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len(), "{label}");
        assert_eq!(decoded.encode_body().unwrap(), bytes, "{label}");
        assert_body_boundaries(&bytes, SmsgInventoryChangeFailure::decode_body);
    }
}

#[test]
fn inventory_failure_constructor_rejects_selector_mismatches() {
    assert!(matches!(
        SmsgInventoryChangeFailure::try_new(InventoryChangeFailureFields {
            result: 0,
            details: Some(InventoryFailureDetails {
                item1: Guid::new(0),
                item2: Guid::new(0),
                bag_type_subclass: 0,
                extra: InventoryFailureExtra::None,
            }),
        }),
        Err(InventoryError::ConditionalFieldMismatch {
            field: "nonzero-result base fields",
            ..
        })
    ));
    assert!(matches!(
        SmsgInventoryChangeFailure::try_new(inventory_failure_fields(
            1,
            InventoryFailureExtra::None,
        )),
        Err(InventoryError::ConditionalFieldMismatch {
            field: "required-level word",
            expected: true,
            present: false,
            ..
        })
    ));
    assert!(matches!(
        SmsgInventoryChangeFailure::try_new(inventory_failure_fields(
            0xFE,
            InventoryFailureExtra::RequiredLevel(1),
        )),
        Err(InventoryError::ConditionalFieldMismatch {
            field: "no result-specific tail",
            ..
        })
    ));
}

proptest! {
    #[test]
    fn arbitrary_inventory_bodies_remain_bounded(bytes in collection::vec(proptest::prelude::any::<u8>(), 0..128)) {
        if let Ok(value) = SmsgInventoryChangeFailure::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgInventoryChangeFailure::decode_body(&encoded).unwrap(), value);
        }
        if let Ok(value) = CmsgEquipmentSetSave::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(CmsgEquipmentSetSave::decode_body(&encoded).unwrap(), value);
        }
        if let Ok(value) = CmsgEquipmentSetUse::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(CmsgEquipmentSetUse::decode_body(&encoded).unwrap(), value);
        }
        if let Ok(value) = SmsgEquipmentSetUseResult::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len(), encoded.len());
            prop_assert_eq!(SmsgEquipmentSetUseResult::decode_body(&encoded).unwrap(), value);
        }
        if let Ok(value) = SmsgSocketGemsResult::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgSocketGemsResult::decode_body(&encoded).unwrap(), value);
        }
        if let Ok(value) = SmsgEquipmentSetList::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgEquipmentSetList::decode_body(&encoded).unwrap(), value);
        }
        if let Ok(value) = SmsgItemPushResult::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgItemPushResult::decode_body(&encoded).unwrap(), value);
        }
        if let Ok(value) = SmsgBuyFailed::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgBuyFailed::decode_body(&encoded).unwrap(), value);
        }
        if let Ok(value) = CmsgInspect::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(CmsgInspect::decode_body(&encoded).unwrap(), value);
        }
        if let Ok(value) = SmsgItemTimeUpdate::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgItemTimeUpdate::decode_body(&encoded).unwrap(), value);
        }
        if let Ok(value) = SmsgItemEnchantTimeUpdate::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgItemEnchantTimeUpdate::decode_body(&encoded).unwrap(), value);
        }
        if let Ok(value) = CmsgOpenItem::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(CmsgOpenItem::decode_body(&encoded).unwrap(), value);
        }
        if let Ok(value) = CmsgReadItem::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(CmsgReadItem::decode_body(&encoded).unwrap(), value);
        }
        if let Ok(value) = SmsgReadItemOk::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgReadItemOk::decode_body(&encoded).unwrap(), value);
        }
        if let Ok(value) = SmsgReadItemFailed::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgReadItemFailed::decode_body(&encoded).unwrap(), value);
        }
        if let Ok(value) = SmsgItemCooldown::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgItemCooldown::decode_body(&encoded).unwrap(), value);
        }
        if let Ok(value) = CmsgAutoStoreGroundItem::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(CmsgAutoStoreGroundItem::decode_body(&encoded).unwrap(), value);
        }
        if let Ok(value) = SmsgOpenContainer::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgOpenContainer::decode_body(&encoded).unwrap(), value);
        }
        if let Ok(value) = SmsgEquipmentSetSaved::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgEquipmentSetSaved::decode_body(&encoded).unwrap(), value);
        }
        if let Ok(value) = SmsgItemQueryMultipleResponse::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgItemQueryMultipleResponse::decode_body(&encoded).unwrap(), value);
        }
        if let Ok(value) = CmsgUseItem::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(CmsgUseItem::decode_body(&encoded).unwrap(), value);
        }
        if let Ok(value) = CmsgWrapItem::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(CmsgWrapItem::decode_body(&encoded).unwrap(), value);
        }
        if let Ok(value) = CmsgToggleHelm::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(CmsgToggleHelm::decode_body(&encoded).unwrap(), value);
        }
        if let Ok(value) = CmsgToggleCloak::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(CmsgToggleCloak::decode_body(&encoded).unwrap(), value);
        }
        if let Ok(value) = CmsgSocketGems::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(CmsgSocketGems::decode_body(&encoded).unwrap(), value);
        }
        if let Ok(value) = CmsgSetAmmo::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(CmsgSetAmmo::decode_body(&encoded).unwrap(), value);
        }
        if let Ok(value) = CmsgItemRefund::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(CmsgItemRefund::decode_body(&encoded).unwrap(), value);
        }
        if let Ok(value) = CmsgItemRefundInfo::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(CmsgItemRefundInfo::decode_body(&encoded).unwrap(), value);
        }
        if let Ok(value) = SmsgItemRefundInfoResponse::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgItemRefundInfoResponse::decode_body(&encoded).unwrap(), value);
        }
        if let Ok(value) = SmsgItemRefundResult::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgItemRefundResult::decode_body(&encoded).unwrap(), value);
        }
    }
}
