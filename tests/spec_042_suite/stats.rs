use super::support::{
    CodecStatus, GroupError, GroupListMember, GroupLootSettings, Guid, PartyAura, PartyAuraSet,
    PartyMemberStats, PartyMemberStatsFields, RaidInstanceInfo, ReadError, ServerOpcode,
    SmsgGroupList, SmsgPartyMemberStats, SmsgPartyMemberStatsFull, SmsgRaidInstanceInfo,
    WireCString, fixture, resolve_server_opcode,
};

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one table-driven test audits each of twenty independent mask fixtures"
)]
fn party_stats_every_known_mask_bit_has_independent_literal() {
    let cases = [
        (
            0x0000_0001,
            include_str!("../fixtures/spec_042/party-stats-mask-status.hex"),
        ),
        (
            0x0000_0002,
            include_str!("../fixtures/spec_042/party-stats-mask-current-health.hex"),
        ),
        (
            0x0000_0004,
            include_str!("../fixtures/spec_042/party-stats-mask-maximum-health.hex"),
        ),
        (
            0x0000_0008,
            include_str!("../fixtures/spec_042/party-stats-mask-power-type.hex"),
        ),
        (
            0x0000_0010,
            include_str!("../fixtures/spec_042/party-stats-mask-current-power.hex"),
        ),
        (
            0x0000_0020,
            include_str!("../fixtures/spec_042/party-stats-mask-maximum-power.hex"),
        ),
        (
            0x0000_0040,
            include_str!("../fixtures/spec_042/party-stats-mask-level.hex"),
        ),
        (
            0x0000_0080,
            include_str!("../fixtures/spec_042/party-stats-mask-zone.hex"),
        ),
        (
            0x0000_0100,
            include_str!("../fixtures/spec_042/party-stats-mask-position.hex"),
        ),
        (
            0x0000_0200,
            include_str!("../fixtures/spec_042/party-stats-mask-auras.hex"),
        ),
        (
            0x0000_0400,
            include_str!("../fixtures/spec_042/party-stats-mask-pet-guid.hex"),
        ),
        (
            0x0000_0800,
            include_str!("../fixtures/spec_042/party-stats-mask-pet-name.hex"),
        ),
        (
            0x0000_1000,
            include_str!("../fixtures/spec_042/party-stats-mask-pet-model.hex"),
        ),
        (
            0x0000_2000,
            include_str!("../fixtures/spec_042/party-stats-mask-pet-current-health.hex"),
        ),
        (
            0x0000_4000,
            include_str!("../fixtures/spec_042/party-stats-mask-pet-maximum-health.hex"),
        ),
        (
            0x0000_8000,
            include_str!("../fixtures/spec_042/party-stats-mask-pet-power-type.hex"),
        ),
        (
            0x0001_0000,
            include_str!("../fixtures/spec_042/party-stats-mask-pet-current-power.hex"),
        ),
        (
            0x0002_0000,
            include_str!("../fixtures/spec_042/party-stats-mask-pet-maximum-power.hex"),
        ),
        (
            0x0004_0000,
            include_str!("../fixtures/spec_042/party-stats-mask-pet-auras.hex"),
        ),
        (
            0x0008_0000,
            include_str!("../fixtures/spec_042/party-stats-mask-vehicle-seat.hex"),
        ),
    ];

    assert_eq!(SmsgPartyMemberStats::OPCODE, 0x007E);
    assert_eq!(
        resolve_server_opcode(ServerOpcode::new(SmsgPartyMemberStats::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    for (mask, fixture_text) in cases {
        let bytes = fixture(fixture_text);
        let decoded = SmsgPartyMemberStats::decode_body(&bytes).unwrap();
        assert_eq!(decoded.payload.mask(), mask);
        assert_eq!(decoded.encode_body().unwrap(), bytes);
        for end in 0..bytes.len() {
            assert!(SmsgPartyMemberStats::decode_body(&bytes[..end]).is_err());
        }
        let mut trailing = bytes;
        trailing.push(0xEE);
        assert!(SmsgPartyMemberStats::decode_body(&trailing).is_err());
    }
}

#[test]
fn party_stats_aura_mask_population_zero_and_sixty_four_match_independent_literals() {
    let zero_bytes = fixture(include_str!(
        "../fixtures/spec_042/party-stats-aura-count-zero.hex"
    ));
    let maximum_bytes = fixture(include_str!(
        "../fixtures/spec_042/party-stats-aura-count-64.hex"
    ));
    let maximum_entries = (0_u8..64)
        .map(|index| PartyAura {
            spell_id: 0x0102_0300 | u32::from(index),
            flags: index ^ 0xA5,
        })
        .collect::<Vec<_>>();
    let cases = [
        (zero_bytes, 0_u64, Vec::new()),
        (maximum_bytes, u64::MAX, maximum_entries),
    ];

    for (bytes, aura_mask, entries) in cases {
        let auras = PartyAuraSet::try_new(aura_mask, entries).unwrap();
        let payload = PartyMemberStats::try_new(
            Guid::new(0),
            0x0000_0200,
            PartyMemberStatsFields {
                auras: Some(auras),
                ..PartyMemberStatsFields::default()
            },
        )
        .unwrap();
        let expected = SmsgPartyMemberStats { payload };
        let decoded = SmsgPartyMemberStats::decode_body(&bytes).unwrap();

        assert_eq!(decoded, expected);
        assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
        assert_eq!(expected.encode_body().unwrap(), bytes);
        for end in 0..bytes.len() {
            assert!(SmsgPartyMemberStats::decode_body(&bytes[..end]).is_err());
        }
        let mut trailing = bytes;
        trailing.push(0xEE);
        assert!(SmsgPartyMemberStats::decode_body(&trailing).is_err());
    }
}

#[expect(
    clippy::unwrap_used,
    reason = "static test fixture values satisfy aura-count and wire-string invariants"
)]
fn all_party_stats_fields() -> PartyMemberStatsFields {
    PartyMemberStatsFields {
        status: Some(0x1234),
        current_health: Some(0x0403_0201),
        maximum_health: Some(0x4433_2211),
        power_type: Some(0x06),
        current_power: Some(0x6655),
        maximum_power: Some(0x8877),
        level: Some(0xAA99),
        zone: Some(0xCCBB),
        position: Some((0xDDEE, 0x1234)),
        auras: Some(
            PartyAuraSet::try_new(
                0x8000_0000_0000_0001,
                vec![
                    PartyAura {
                        spell_id: 0xAABB_CCDD,
                        flags: 0x5A,
                    },
                    PartyAura {
                        spell_id: 0x0102_0304,
                        flags: 0x6B,
                    },
                ],
            )
            .unwrap(),
        ),
        pet_guid: Some(Guid::new(0x8877_6655_4433_2211)),
        pet_name: Some(WireCString::try_from_bytes(b"Moth").unwrap()),
        pet_model_id: Some(0x1357),
        pet_current_health: Some(0x1122_3344),
        pet_maximum_health: Some(0x5566_7788),
        pet_power_type: Some(0x9A),
        pet_current_power: Some(0xBCDE),
        pet_maximum_power: Some(0xF012),
        pet_auras: Some(
            PartyAuraSet::try_new(
                0x2,
                vec![PartyAura {
                    spell_id: 0xDEAD_BEEF,
                    flags: 0xC3,
                }],
            )
            .unwrap(),
        ),
        vehicle_seat: Some(0xCAFE_BABE),
    }
}

#[test]
fn party_stats_all_fields_preserve_widths_order_and_unknown_mask_bits() {
    let bytes = fixture(include_str!(
        "../fixtures/spec_042/party-stats-all-fields-unknown-mask-bits.hex"
    ));
    let expected = PartyMemberStats::try_new(
        Guid::new(0x1122_3344_5566_7788),
        u32::MAX,
        all_party_stats_fields(),
    )
    .unwrap();

    let decoded = SmsgPartyMemberStats::decode_body(&bytes).unwrap();
    assert_eq!(decoded.payload, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    for end in 0..bytes.len() {
        assert!(SmsgPartyMemberStats::decode_body(&bytes[..end]).is_err());
    }
    let mut trailing = bytes;
    trailing.push(0xEE);
    assert!(SmsgPartyMemberStats::decode_body(&trailing).is_err());
}

#[test]
fn party_stats_full_variant_consumes_raw_leading_byte() {
    let bytes = fixture(include_str!(
        "../fixtures/spec_042/party-stats-full-leading-byte-all-fields.hex"
    ));
    let payload = PartyMemberStats::try_new(
        Guid::new(0x1122_3344_5566_7788),
        u32::MAX,
        all_party_stats_fields(),
    )
    .unwrap();
    let expected = SmsgPartyMemberStatsFull {
        leading_byte: 0xA5,
        payload,
    };

    assert_eq!(SmsgPartyMemberStatsFull::OPCODE, 0x02F2);
    assert_eq!(
        resolve_server_opcode(ServerOpcode::new(SmsgPartyMemberStatsFull::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    let decoded = SmsgPartyMemberStatsFull::decode_body(&bytes).unwrap();
    assert_eq!(decoded.leading_byte, 0xA5);
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    for end in 0..bytes.len() {
        assert!(SmsgPartyMemberStatsFull::decode_body(&bytes[..end]).is_err());
    }
    let mut trailing = bytes;
    trailing.push(0xEE);
    assert!(SmsgPartyMemberStatsFull::decode_body(&trailing).is_err());
}

#[test]
fn party_stats_reject_mask_and_aura_count_mismatches() {
    assert!(
        PartyMemberStats::try_new(
            Guid::new(0),
            0,
            PartyMemberStatsFields {
                status: Some(0),
                ..PartyMemberStatsFields::default()
            },
        )
        .is_err()
    );
    assert!(PartyAuraSet::try_new(1, Vec::new()).is_err());
}

#[test]
fn group_list_empty_roster_matches_conditional_native_layout() {
    let bytes = fixture(include_str!(
        "../fixtures/spec_042/group-list-empty-roster.hex"
    ));
    let expected = SmsgGroupList::try_new(
        0x10,
        0,
        0,
        0,
        None,
        Guid::new(0x1122_3344_5566_7788),
        0xA1B2_C3D4,
        Vec::new(),
        Guid::new(0x0102_0304_0506_0708),
        None,
    )
    .unwrap();

    assert_eq!(SmsgGroupList::OPCODE, 0x007D);
    assert_eq!(
        resolve_server_opcode(ServerOpcode::new(SmsgGroupList::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    let decoded = SmsgGroupList::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    for end in 0..bytes.len() {
        assert!(SmsgGroupList::decode_body(&bytes[..end]).is_err());
    }
    let mut trailing = bytes;
    trailing.push(0xEE);
    assert!(SmsgGroupList::decode_body(&trailing).is_err());
}

#[test]
fn group_list_lfg_member_and_loot_tails_match_native_literal() {
    let bytes = fixture(include_str!(
        "../fixtures/spec_042/group-list-lfg-one-member-loot.hex"
    ));
    let expected = SmsgGroupList::try_new(
        0x08,
        2,
        3,
        4,
        Some((0xA5, 0x1122_3344)),
        Guid::new(0x1122_3344_5566_7788),
        0xAABB_CCDD,
        vec![GroupListMember {
            name: WireCString::try_from_bytes(&[0x80]).unwrap(),
            guid: Guid::new(0xFFEE_DDCC_BBAA_9988),
            online_status: 0xFE,
            subgroup: 0xA1,
            assignments: 0xB2,
            roles: 0xC3,
        }],
        Guid::new(0x0102_0304_0506_0708),
        Some(GroupLootSettings {
            method: 0x09,
            master_looter: Guid::new(0x8877_6655_4433_2211),
            threshold: 0x07,
            dungeon_difficulty: 0x08,
            raid_difficulty: 0x09,
            dynamic_difficulty: 0xFF,
        }),
    )
    .unwrap();

    let decoded = SmsgGroupList::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.members().len(), 1);
    assert_eq!(decoded.lfg(), Some((0xA5, 0x1122_3344)));
    assert_eq!(decoded.loot(), expected.loot());
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    for end in 0..bytes.len() {
        assert!(SmsgGroupList::decode_body(&bytes[..end]).is_err());
    }
    let mut trailing = bytes;
    trailing.push(0xEE);
    assert!(SmsgGroupList::decode_body(&trailing).is_err());
}

#[test]
fn group_list_multiple_members_preserve_order_and_distinct_guids() {
    let bytes = fixture(include_str!(
        "../fixtures/spec_042/group-list-lfg-two-members-loot.hex"
    ));
    let expected = SmsgGroupList::try_new(
        0x08,
        2,
        3,
        4,
        Some((0xA5, 0x1122_3344)),
        Guid::new(0x1122_3344_5566_7788),
        0xAABB_CCDD,
        vec![
            GroupListMember {
                name: WireCString::try_from_bytes(&[0x80]).unwrap(),
                guid: Guid::new(0xFFEE_DDCC_BBAA_9988),
                online_status: 0xFE,
                subgroup: 0xA1,
                assignments: 0xB2,
                roles: 0xC3,
            },
            GroupListMember {
                name: WireCString::try_from_bytes(b"Bo").unwrap(),
                guid: Guid::new(0x0102_0304_0506_0708),
                online_status: 0,
                subgroup: 1,
                assignments: 2,
                roles: 3,
            },
        ],
        Guid::new(0x0A0B_0C0D_0E0F_1011),
        Some(GroupLootSettings {
            method: 9,
            master_looter: Guid::new(0x8877_6655_4433_2211),
            threshold: 7,
            dungeon_difficulty: 8,
            raid_difficulty: 9,
            dynamic_difficulty: 0xFF,
        }),
    )
    .unwrap();
    let decoded = SmsgGroupList::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.members().len(), 2);
    assert_ne!(decoded.members()[0].guid, decoded.members()[1].guid);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    for end in 0..bytes.len() {
        assert!(SmsgGroupList::decode_body(&bytes[..end]).is_err());
    }
    let mut trailing = bytes;
    trailing.push(0xEE);
    assert!(SmsgGroupList::decode_body(&trailing).is_err());
}

#[test]
fn group_list_loot_mismatch_reports_member_count_selector() {
    let loot = Some(GroupLootSettings {
        method: 1,
        master_looter: Guid::new(0),
        threshold: 2,
        dungeon_difficulty: 3,
        raid_difficulty: 4,
        dynamic_difficulty: 5,
    });
    let empty_roster = SmsgGroupList::try_new(
        0,
        0,
        0,
        0,
        None,
        Guid::new(0),
        0,
        Vec::new(),
        Guid::new(0),
        loot,
    );
    assert!(matches!(
        empty_roster,
        Err(GroupError::ConditionalFieldMismatch {
            field: "group-list loot tail",
            selector: 0,
        })
    ));

    let member = GroupListMember {
        name: WireCString::try_from_bytes(b"A").unwrap(),
        guid: Guid::new(1),
        online_status: 0,
        subgroup: 0,
        assignments: 0,
        roles: 0,
    };
    let missing_loot = SmsgGroupList::try_new(
        0,
        0,
        0,
        0,
        None,
        Guid::new(0),
        0,
        vec![member],
        Guid::new(0),
        None,
    );
    assert!(matches!(
        missing_loot,
        Err(GroupError::ConditionalFieldMismatch {
            field: "group-list loot tail",
            selector: 1,
        })
    ));
}

#[test]
fn group_list_rejects_impossible_member_count_before_iteration() {
    let mut bytes = vec![0; 20];
    bytes[16] = 0xFF;
    bytes[17] = 0xFF;
    bytes[18] = 0xFF;
    bytes[19] = 0xFF;
    assert!(matches!(
        SmsgGroupList::decode_body(&bytes),
        Err(GroupError::Read(ReadError::Truncated { .. }))
    ));
    assert!(
        SmsgGroupList::try_new(
            0,
            0,
            0,
            0,
            Some((0, 0)),
            Guid::new(0),
            0,
            Vec::new(),
            Guid::new(0),
            None,
        )
        .is_err()
    );
}

#[test]
fn raid_instance_info_preserves_counted_raw_records() {
    let empty = fixture(include_str!(
        "../fixtures/spec_042/raid-instance-info-empty.hex"
    ));
    let empty_message = SmsgRaidInstanceInfo::try_new(Vec::new()).unwrap();
    assert_eq!(SmsgRaidInstanceInfo::OPCODE, 0x02CC);
    assert_eq!(
        resolve_server_opcode(ServerOpcode::new(SmsgRaidInstanceInfo::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    let decoded_empty = SmsgRaidInstanceInfo::decode_body(&empty).unwrap();
    assert_eq!(decoded_empty, empty_message);
    assert_eq!(decoded_empty.encoded_body_len().unwrap(), empty.len());
    assert_eq!(decoded_empty.encode_body().unwrap(), empty);
    for end in 0..empty.len() {
        assert!(SmsgRaidInstanceInfo::decode_body(&empty[..end]).is_err());
    }
    let mut empty_trailing = empty;
    empty_trailing.push(0xEE);
    assert!(SmsgRaidInstanceInfo::decode_body(&empty_trailing).is_err());

    let bytes = fixture(include_str!(
        "../fixtures/spec_042/raid-instance-info-two-raw-records.hex"
    ));
    let expected = SmsgRaidInstanceInfo::try_new(vec![
        RaidInstanceInfo {
            map_id: 0x1122_3344,
            difficulty: 0xA1B2_C3D4,
            instance_id: 0x0102_0304_0506_0708,
            expired: 0xA5,
            extended: 0x5A,
            time_until_reset: 0xF0E0_D0C0,
        },
        RaidInstanceInfo {
            map_id: u32::MAX,
            difficulty: 0,
            instance_id: 0x8877_6655_4433_2211,
            expired: 0,
            extended: 0xFF,
            time_until_reset: 0x1020_3040,
        },
    ])
    .unwrap();
    let decoded = SmsgRaidInstanceInfo::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.entries().len(), 2);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    for end in 0..bytes.len() {
        assert!(SmsgRaidInstanceInfo::decode_body(&bytes[..end]).is_err());
    }
    let mut trailing = bytes;
    trailing.push(0xEE);
    assert!(SmsgRaidInstanceInfo::decode_body(&trailing).is_err());

    assert!(matches!(
        SmsgRaidInstanceInfo::decode_body(&[0xFF, 0xFF, 0xFF, 0xFF]),
        Err(GroupError::Read(ReadError::Truncated { .. }))
    ));
}
