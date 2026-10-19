//! Partial SPEC-017 public fixture tests: page-text, server-time and UI-time bodies.

use std::num::{NonZeroU8, ParseIntError};

use proptest::{collection, prop_assert_eq, proptest};
use wrath_protocol::codec::ReadError;
use wrath_protocol::types::{F32Bits, Guid, PrimitiveError, WireCString};
use wrath_protocol::world::framing::{PreparedClientFrame, PreparedServerFrame};
use wrath_protocol::world::messages::query::{
    CmsgAreaSpiritHealerQuery, CmsgCorpseMapPositionQuery, CmsgCorpseQuery, CmsgCreatureQuery,
    CmsgGameobjectQuery, CmsgItemNameQuery, CmsgItemQuerySingle, CmsgItemTextQuery, CmsgNameQuery,
    CmsgNpcTextQuery, CmsgPageTextQuery, CmsgQueryTime, CmsgWorldStateUiTimerUpdate,
    CreatureTemplate, GameObjectTemplate, ItemDamage, ItemRequirements, ItemSocket, ItemSpell,
    ItemStat, ItemStats, ItemTemplate, ItemTextLinks, NameQueryFields, QueryError,
    SmsgCorpseMapPositionQueryResponse, SmsgCorpseQuery, SmsgCreatureQueryResponse,
    SmsgGameobjectQueryResponse, SmsgInstanceLockWarningQuery, SmsgItemNameQueryResponse,
    SmsgItemQuerySingleResponse, SmsgItemTextQueryResponse, SmsgNameQueryResponse,
    SmsgPageTextQueryResponse, SmsgQueryTimeResponse, SmsgWorldStateUiTimerUpdate,
};
use wrath_protocol::world::opcode::{
    ClientOpcode, CodecStatus, OpcodeError, ServerOpcode, resolve_client_opcode,
    resolve_server_opcode,
};

fn response_fixture(text: &str) -> Result<Vec<u8>, ParseIntError> {
    text.split_whitespace()
        .map(|word| u8::from_str_radix(word, 16))
        .collect()
}

fn item_links() -> ItemTextLinks {
    ItemTextLinks {
        page_text: 0x1001,
        language: 0x1002,
        page_material: 0x1003,
        start_quest: 0x1004,
        lock: 0x1005,
        material: -1,
        sheathe: 0x1007,
        random_property: 0x1008,
        random_suffix: 0x1009,
        block: 0x100a,
        item_set: 0x100b,
        max_durability: 0x100c,
        area: 0x100d,
        map: 0x100e,
        bag_family: 0x100f,
        totem_category: 0x1010,
    }
}

fn item_template() -> Result<ItemTemplate, QueryError> {
    Ok(ItemTemplate {
        class: u32::MAX,
        subclass: 0x1234_5678,
        sound_override_subclass: 0x8000_0000,
        names: response_names()?,
        display_id: 0x8102_0301,
        quality: 0x8102_0302,
        flags: 0x8102_0303,
        flags2: 0x8102_0304,
        buy_price: 0x8102_0305,
        sell_price: 0x8102_0306,
        inventory_type: 0x8102_0307,
        requirements: ItemRequirements {
            allowed_class: 0x8102_0308,
            allowed_race: 0x8102_0309,
            item_level: 0x8102_030a,
            level: 0x8102_030b,
            skill: 0x8102_030c,
            skill_rank: 0x8102_030d,
            spell: 0x8102_030e,
            honor_rank: 0x8102_030f,
            city_rank: 0x8102_0310,
            faction: 0x8102_0311,
            faction_rank: 0x8102_0312,
        },
        max_count: -1,
        stackable: i32::MIN,
        container_slots: u32::MAX,
        stats: ItemStats::try_from(vec![
            ItemStat {
                kind: u32::MAX,
                value: -7,
            },
            ItemStat {
                kind: 0x89ab_cdef,
                value: i32::MIN,
            },
        ])?,
        scaling: [0x1111_1111, 0x2222_2222],
        damages: [
            ItemDamage {
                minimum: F32Bits::from_bits(0x7fc0_0001),
                maximum: F32Bits::from_bits(0x8000_0000),
                school: 0x89ab_cdef,
            },
            ItemDamage {
                minimum: F32Bits::from_bits(0x3f80_0000),
                maximum: F32Bits::from_bits(0xff80_0000),
                school: u32::MAX,
            },
        ],
        resistances: [-1, -2, -3, -4, -5, -6, i32::MIN],
        delay: u32::MAX,
        ammo_type: 0x89ab_cdef,
        ranged_range_modifier: F32Bits::from_bits(0x7f80_0001),
        spells: [(0_u32, 0_i32), (1, 1), (2, 2), (3, 3), (4, 4)].map(|(index, signed)| ItemSpell {
            spell: 0x100_u32.wrapping_add(index),
            trigger: 0x8100_0000_u32.wrapping_add(index),
            charges: (-1_i32).wrapping_sub(signed),
            cooldown: (-100_i32).wrapping_sub(signed),
            category: 0x900_u32.wrapping_add(index),
            category_cooldown: (-1000_i32).wrapping_sub(signed),
        }),
        bonding: 0x89ab_cdef,
        description: WireCString::try_from_bytes(&[0xff, b'D'])?,
        links: item_links(),
        sockets: [
            ItemSocket {
                color: 1,
                content: 2,
            },
            ItemSocket {
                color: 4,
                content: 8,
            },
            ItemSocket {
                color: 16,
                content: 32,
            },
        ],
        socket_bonus: 0xabcd_ef01,
        gem_properties: 0xabcd_ef02,
        disenchant_skill: 0xabcd_ef03,
        armor_damage_modifier: F32Bits::from_bits(0x7fc0_1234),
        duration: u32::MAX,
        limit_category: 0xabcd_ef06,
        holiday: 0xabcd_ef07,
    })
}

#[test]
fn item_template_full_wrath_tail_and_full_width_catalog_regression() {
    let bytes = response_fixture(include_str!("fixtures/spec_017/item-present.hex")).unwrap();
    let expected =
        SmsgItemQuerySingleResponse::present(0x1234_5678, item_template().unwrap()).unwrap();
    let decoded = SmsgItemQuerySingleResponse::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_eq!(expected.encoded_body_len().unwrap(), 443);
    assert_eq!(bytes.len(), 443);
    let template = decoded.template().unwrap();
    assert_eq!(template.requirements.level, 0x8102_030b);
    assert_eq!(template.spells[4].category_cooldown, -1004);
    assert_eq!(template.sockets[2].content, 32);
    assert_eq!(template.holiday, 0xabcd_ef07);
    for end in 0..bytes.len() {
        assert!(
            SmsgItemQuerySingleResponse::decode_body(&bytes[..end]).is_err(),
            "prefix {end}"
        );
    }
    let mut trailing = bytes;
    trailing.push(0);
    assert!(matches!(
        SmsgItemQuerySingleResponse::decode_body(&trailing),
        Err(QueryError::Read(ReadError::TrailingBytes { .. }))
    ));
    let frame = PreparedServerFrame::new(
        ServerOpcode::new(SmsgItemQuerySingleResponse::OPCODE),
        &expected.encode_body().unwrap(),
    )
    .unwrap();
    assert_eq!(frame.wire_len(), 447);
    assert_eq!(
        resolve_server_opcode(ServerOpcode::new(0x58))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    assert!(resolve_client_opcode(ClientOpcode::new(0x58)).is_err());
}

#[test]
fn item_template_missing_is_key_selected_not_length_selected() {
    let bytes = response_fixture(include_str!("fixtures/spec_017/template-missing.hex")).unwrap();
    let expected = SmsgItemQuerySingleResponse::missing(0x1234_5678).unwrap();
    assert_eq!(
        SmsgItemQuerySingleResponse::decode_body(&bytes).unwrap(),
        expected
    );
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_eq!(expected.encoded_body_len().unwrap(), 4);
    for end in 0..4 {
        assert!(SmsgItemQuerySingleResponse::decode_body(&bytes[..end]).is_err());
    }
    assert!(SmsgItemQuerySingleResponse::decode_body(&[0x34, 0x12, 0, 0]).is_err());
    let mut trailing = bytes;
    trailing.push(0);
    assert!(SmsgItemQuerySingleResponse::decode_body(&trailing).is_err());
    assert!(SmsgItemQuerySingleResponse::missing(0x8000_0000).is_err());
    assert!(SmsgItemQuerySingleResponse::present(u32::MAX, item_template().unwrap()).is_err());
    for entry in [0, 0x7fff_ffff] {
        let missing = SmsgItemQuerySingleResponse::missing(entry).unwrap();
        assert_eq!(
            SmsgItemQuerySingleResponse::decode_body(&missing.encode_body().unwrap()).unwrap(),
            missing
        );
        let present =
            SmsgItemQuerySingleResponse::present(entry, item_template().unwrap()).unwrap();
        assert_eq!(
            SmsgItemQuerySingleResponse::decode_body(&present.encode_body().unwrap()).unwrap(),
            present
        );
    }
}

#[test]
fn item_template_signed_nonpositive_stat_counts_skip_records() {
    for (label, count, literal) in [
        ("zero", 0, include_str!("fixtures/spec_017/item-zero.hex")),
        (
            "negative",
            i32::MIN,
            include_str!("fixtures/spec_017/item-negative.hex"),
        ),
    ] {
        let bytes = response_fixture(literal).unwrap();
        let mut template = item_template().unwrap();
        template.stats = ItemStats::empty(count).unwrap();
        let expected = SmsgItemQuerySingleResponse::present(0x1234_5678, template).unwrap();
        assert_eq!(
            SmsgItemQuerySingleResponse::decode_body(&bytes).unwrap(),
            expected,
            "{label}"
        );
        assert_eq!(expected.encode_body().unwrap(), bytes, "{label}");
        assert_eq!(expected.encoded_body_len().unwrap(), 427, "{label}");
        assert_eq!(expected.template().unwrap().stats.count(), count);
        assert_eq!(expected.template().unwrap().stats.records(), []);
        for end in 0..bytes.len() {
            assert!(
                SmsgItemQuerySingleResponse::decode_body(&bytes[..end]).is_err(),
                "{label} prefix {end}"
            );
        }
        let mut trailing = bytes;
        trailing.push(0);
        assert!(
            SmsgItemQuerySingleResponse::decode_body(&trailing).is_err(),
            "{label}"
        );
    }
    assert!(matches!(
        ItemStats::empty(1),
        Err(QueryError::PositiveEmptyStatCount { count: 1 })
    ));
    assert_eq!(ItemStats::try_from(Vec::new()).unwrap().count(), 0);
    let mut minimum = item_template().unwrap();
    minimum.stats = ItemStats::empty(0).unwrap();
    minimum.names = std::array::from_fn(|_| WireCString::try_from_bytes(b"").unwrap());
    minimum.description = WireCString::try_from_bytes(b"").unwrap();
    let minimum = SmsgItemQuerySingleResponse::present(0, minimum).unwrap();
    assert_eq!(minimum.encoded_body_len().unwrap(), 421);
    assert_eq!(minimum.encode_body().unwrap().len(), 421);
    assert_eq!(
        SmsgItemQuerySingleResponse::decode_body(&minimum.encode_body().unwrap()).unwrap(),
        minimum
    );
    // Native fixed storage has ten slots, but count-driven wire loop has no cap.
    let mut template = item_template().unwrap();
    template.stats = ItemStats::try_from(vec![
        ItemStat {
            kind: u32::MAX,
            value: i32::MIN
        };
        11
    ])
    .unwrap();
    let expected = SmsgItemQuerySingleResponse::present(0, template).unwrap();
    assert_eq!(
        SmsgItemQuerySingleResponse::decode_body(&expected.encode_body().unwrap()).unwrap(),
        expected
    );
}

#[test]
fn item_template_count_feasibility_includes_suffix_before_reservation() {
    let bytes = response_fixture(include_str!("fixtures/spec_017/item-zero.hex")).unwrap();
    for count in [1_i32, 11, i32::MAX] {
        let mut malformed = bytes.clone();
        malformed[108..112].copy_from_slice(&count.to_le_bytes());
        assert!(
            matches!(
                SmsgItemQuerySingleResponse::decode_body(&malformed),
                Err(QueryError::Read(ReadError::Truncated { .. }))
            ),
            "count {count}"
        );
    }
    for count in [-1_i32, -2, i32::MIN] {
        let mut changed = bytes.clone();
        changed[108..112].copy_from_slice(&count.to_le_bytes());
        let decoded = SmsgItemQuerySingleResponse::decode_body(&changed).unwrap();
        assert_eq!(decoded.template().unwrap().stats.count(), count);
        assert_eq!(decoded.encode_body().unwrap(), changed);
    }
    // Unterminated first name, no accidental later NUL can terminate it.
    let malformed = [
        0x78, 0x56, 0x34, 0x12, 0xff, 0xff, 0xff, 0xff, 0x78, 0x56, 0x34, 0x12, 0xff, 0xff, 0xff,
        0xff, b'A',
    ];
    assert!(matches!(
        SmsgItemQuerySingleResponse::decode_body(&malformed),
        Err(QueryError::Read(ReadError::MissingTerminator { .. }))
    ));
}

proptest! {
    #[test]
    fn arbitrary_item_template_input_is_bounded(input in collection::vec(proptest::num::u8::ANY, 0..2048)) {
        if let Ok(message) = SmsgItemQuerySingleResponse::decode_body(&input) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), input.as_slice());
            prop_assert_eq!(message.encoded_body_len().unwrap(), input.len());
        }
    }

    #[test]
    fn structured_item_template_stats_and_raw_words(
        entry in 0_u32..=0x7fff_ffff,
        words in proptest::array::uniform6(proptest::num::u32::ANY),
        values in collection::vec((proptest::num::u32::ANY, proptest::num::i32::ANY), 0..24),
        empty_count in i32::MIN..=0_i32,
        raw_name in collection::vec(1_u8..=255, 0..512),
    ) {
        let mut template = item_template().unwrap();
        template.class = words[0];
        template.quality = words[1];
        template.inventory_type = words[2];
        template.requirements.level = words[3];
        template.damages[1].school = words[4];
        template.armor_damage_modifier = F32Bits::from_bits(words[5]);
        template.names[3] = WireCString::try_from_bytes(&raw_name).unwrap();
        template.stats = if values.is_empty() { ItemStats::empty(empty_count).unwrap() } else {
            ItemStats::try_from(values.into_iter().map(|(kind, value)| ItemStat { kind, value }).collect::<Vec<_>>()).unwrap()
        };
        let expected = SmsgItemQuerySingleResponse::present(entry, template).unwrap();
        let bytes = expected.encode_body().unwrap();
        prop_assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
        prop_assert_eq!(SmsgItemQuerySingleResponse::decode_body(&bytes).unwrap(), expected);
    }
}

fn response_names() -> Result<[WireCString; 4], PrimitiveError> {
    Ok([
        WireCString::try_from_bytes(b"A")?,
        WireCString::try_from_bytes(b"BB")?,
        WireCString::try_from_bytes(b"")?,
        WireCString::try_from_bytes(&[0xff])?,
    ])
}

fn gameobject_template() -> Result<GameObjectTemplate, PrimitiveError> {
    Ok(GameObjectTemplate {
        object_type: u32::MAX,
        display_id: 0x1020_3040,
        names: response_names()?,
        icon_name: WireCString::try_from_bytes(b"I")?,
        cast_bar_caption: WireCString::try_from_bytes(b"C")?,
        unknown: WireCString::try_from_bytes(b"U")?,
        data: [
            0x0102_0301,
            0x0102_0302,
            0x0102_0303,
            0x0102_0304,
            0x0102_0305,
            0x0102_0306,
            0x0102_0307,
            0x0102_0308,
            0x0102_0309,
            0x0102_030a,
            0x0102_030b,
            0x0102_030c,
            0x0102_030d,
            0x0102_030e,
            0x0102_030f,
            0x0102_0310,
            0x0102_0311,
            0x0102_0312,
            0x0102_0313,
            0x0102_0314,
            0x0102_0315,
            0x0102_0316,
            0x0102_0317,
            0x0102_0318,
        ],
        size: F32Bits::from_bits(0x7fc0_0001),
        quest_items: [0x11, 0x22, 0x33, 0x44, 0x55, u32::MAX],
    })
}

fn creature_template() -> Result<CreatureTemplate, PrimitiveError> {
    Ok(CreatureTemplate {
        names: response_names()?,
        sub_name: WireCString::try_from_bytes(b"S")?,
        icon_name: WireCString::try_from_bytes(b"I")?,
        type_flags: 0x8000_0001,
        creature_type: u32::MAX,
        family: 0x89ab_cdef,
        rank: 0x1020_3040,
        kill_credit: [0x11, 0x22],
        display_ids: [0x33, 0x44, 0x55, 0x66],
        health_multiplier: F32Bits::from_bits(0x7fc0_0001),
        mana_multiplier: F32Bits::from_bits(0x8000_0000),
        racial_leader: 0xfe,
        quest_items: [0x77, 0x88, 0x99, 0xaa, 0xbb, 0xcc],
        movement_id: 0x98ba_dcfe,
    })
}

#[test]
fn item_name_response_inventory_is_u32_not_u8() {
    let bytes = response_fixture(include_str!("fixtures/spec_017/item-name-present.hex")).unwrap();
    let name = WireCString::try_from_bytes(&[0xff, b'A']).unwrap();
    let decoded = SmsgItemNameQueryResponse::decode_body(&bytes).unwrap();
    assert_eq!(decoded.item_id(), 0x1234_5678);
    assert_eq!(decoded.present_fields(), Some(&(name.clone(), 0x89ab_cdef)));
    let independent = SmsgItemNameQueryResponse::present(0x1234_5678, name, 0x89ab_cdef).unwrap();
    assert_eq!(independent.encode_body().unwrap(), bytes);
    assert_eq!(independent.encoded_body_len().unwrap(), 11);
    for end in 0..bytes.len() {
        assert!(
            SmsgItemNameQueryResponse::decode_body(&bytes[..end]).is_err(),
            "prefix {end}"
        );
    }
    assert!(matches!(
        SmsgItemNameQueryResponse::decode_body(&[bytes.as_slice(), &[0]].concat()),
        Err(QueryError::Read(ReadError::TrailingBytes { .. }))
    ));
    let mut no_nul = bytes.clone();
    no_nul[6] = 0xff;
    assert!(SmsgItemNameQueryResponse::decode_body(&no_nul).is_err());
    assert_eq!(SmsgItemNameQueryResponse::OPCODE, 0x2c5);
    let frame =
        PreparedServerFrame::new(ServerOpcode::new(SmsgItemNameQueryResponse::OPCODE), &bytes)
            .unwrap();
    assert_eq!(&frame.as_bytes()[..4], &[0, 13, 0xc5, 2]);
}

#[test]
fn gameobject_response_has_twenty_four_data_words_and_full_wrath_tail() {
    let bytes = response_fixture(include_str!("fixtures/spec_017/gameobject-present.hex")).unwrap();
    let decoded = SmsgGameobjectQueryResponse::decode_body(&bytes).unwrap();
    assert_eq!(decoded.entry(), 0x1234_5678);
    assert_eq!(decoded.template(), Some(&gameobject_template().unwrap()));
    let independent =
        SmsgGameobjectQueryResponse::present(0x1234_5678, gameobject_template().unwrap()).unwrap();
    assert_eq!(independent.encode_body().unwrap(), bytes);
    assert_eq!(independent.encoded_body_len().unwrap(), 150);
    for end in 0..bytes.len() {
        assert!(
            SmsgGameobjectQueryResponse::decode_body(&bytes[..end]).is_err(),
            "prefix {end}"
        );
    }
    assert!(matches!(
        SmsgGameobjectQueryResponse::decode_body(&[bytes.as_slice(), &[0]].concat()),
        Err(QueryError::Read(ReadError::TrailingBytes { .. }))
    ));
    assert_eq!(SmsgGameobjectQueryResponse::OPCODE, 0x5f);
    let frame = PreparedServerFrame::new(
        ServerOpcode::new(SmsgGameobjectQueryResponse::OPCODE),
        &bytes,
    )
    .unwrap();
    assert_eq!(&frame.as_bytes()[..4], &[0, 152, 0x5f, 0]);
}

#[test]
fn creature_response_preserves_family_word_leader_octet_and_final_movement() {
    let bytes = response_fixture(include_str!("fixtures/spec_017/creature-present.hex")).unwrap();
    let decoded = SmsgCreatureQueryResponse::decode_body(&bytes).unwrap();
    assert_eq!(decoded.entry(), 0x1234_5678);
    assert_eq!(decoded.template(), Some(&creature_template().unwrap()));
    let independent =
        SmsgCreatureQueryResponse::present(0x1234_5678, creature_template().unwrap()).unwrap();
    assert_eq!(independent.encode_body().unwrap(), bytes);
    assert_eq!(independent.encoded_body_len().unwrap(), 93);
    for end in 0..bytes.len() {
        assert!(
            SmsgCreatureQueryResponse::decode_body(&bytes[..end]).is_err(),
            "prefix {end}"
        );
    }
    assert!(matches!(
        SmsgCreatureQueryResponse::decode_body(&[bytes.as_slice(), &[0]].concat()),
        Err(QueryError::Read(ReadError::TrailingBytes { .. }))
    ));
    assert_eq!(SmsgCreatureQueryResponse::OPCODE, 0x61);
    let frame =
        PreparedServerFrame::new(ServerOpcode::new(SmsgCreatureQueryResponse::OPCODE), &bytes)
            .unwrap();
    assert_eq!(&frame.as_bytes()[..4], &[0, 95, 0x61, 0]);
}

#[test]
fn template_response_high_bit_not_remaining_length_selects_missing() {
    let bytes = response_fixture(include_str!("fixtures/spec_017/template-missing.hex")).unwrap();
    let name = SmsgItemNameQueryResponse::decode_body(&bytes).unwrap();
    let go = SmsgGameobjectQueryResponse::decode_body(&bytes).unwrap();
    let creature = SmsgCreatureQueryResponse::decode_body(&bytes).unwrap();
    assert_eq!(name.item_id(), 0x1234_5678);
    assert!(name.present_fields().is_none());
    assert_eq!(go.entry(), 0x1234_5678);
    assert!(go.template().is_none());
    assert_eq!(creature.entry(), 0x1234_5678);
    assert!(creature.template().is_none());
    assert_eq!(
        SmsgItemNameQueryResponse::missing(0x1234_5678)
            .unwrap()
            .encode_body()
            .unwrap(),
        bytes
    );
    assert_eq!(
        SmsgGameobjectQueryResponse::missing(0x1234_5678)
            .unwrap()
            .encode_body()
            .unwrap(),
        bytes
    );
    assert_eq!(
        SmsgCreatureQueryResponse::missing(0x1234_5678)
            .unwrap()
            .encode_body()
            .unwrap(),
        bytes
    );
    assert_eq!(name.encoded_body_len().unwrap(), 4);
    assert_eq!(go.encoded_body_len().unwrap(), 4);
    assert_eq!(creature.encoded_body_len().unwrap(), 4);
    for end in 0..4 {
        assert!(SmsgItemNameQueryResponse::decode_body(&bytes[..end]).is_err());
        assert!(SmsgGameobjectQueryResponse::decode_body(&bytes[..end]).is_err());
        assert!(SmsgCreatureQueryResponse::decode_body(&bytes[..end]).is_err());
    }
    for invalid in [&[0, 0, 0, 0][..], &[0, 0, 0, 0x80, 0]] {
        assert!(SmsgItemNameQueryResponse::decode_body(invalid).is_err());
        assert!(SmsgGameobjectQueryResponse::decode_body(invalid).is_err());
        assert!(SmsgCreatureQueryResponse::decode_body(invalid).is_err());
    }
    for entry in [0, 0x7fff_ffff] {
        for encoded in [
            SmsgItemNameQueryResponse::missing(entry)
                .unwrap()
                .encode_body()
                .unwrap(),
            SmsgGameobjectQueryResponse::missing(entry)
                .unwrap()
                .encode_body()
                .unwrap(),
            SmsgCreatureQueryResponse::missing(entry)
                .unwrap()
                .encode_body()
                .unwrap(),
        ] {
            assert_eq!(encoded, (entry | 0x8000_0000).to_le_bytes());
        }
    }
    for entry in [0x8000_0000, u32::MAX] {
        assert!(matches!(
            SmsgItemNameQueryResponse::missing(entry),
            Err(QueryError::InvalidTemplateKey { .. })
        ));
        assert!(matches!(
            SmsgGameobjectQueryResponse::missing(entry),
            Err(QueryError::InvalidTemplateKey { .. })
        ));
        assert!(matches!(
            SmsgCreatureQueryResponse::missing(entry),
            Err(QueryError::InvalidTemplateKey { .. })
        ));
        assert!(
            SmsgItemNameQueryResponse::present(entry, WireCString::try_from_bytes(b"").unwrap(), 0)
                .is_err()
        );
        assert!(
            SmsgGameobjectQueryResponse::present(entry, gameobject_template().unwrap()).is_err()
        );
        assert!(SmsgCreatureQueryResponse::present(entry, creature_template().unwrap()).is_err());
    }
    for opcode in [0x2c5, 0x5f, 0x61] {
        assert_eq!(
            resolve_server_opcode(ServerOpcode::new(opcode))
                .unwrap()
                .codec_status(),
            CodecStatus::Implemented
        );
        assert!(matches!(
            resolve_client_opcode(ClientOpcode::new(u32::from(opcode))),
            Err(OpcodeError::WrongDirection { .. })
        ));
    }
}

#[test]
fn template_response_present_empty_strings_and_raw_long_names() {
    for length in [0, 1, 1025, 4097] {
        let text = WireCString::try_from_bytes(&vec![0xff; length]).unwrap();
        let name = SmsgItemNameQueryResponse::present(0, text.clone(), u32::MAX).unwrap();
        let bytes = name.encode_body().unwrap();
        assert_eq!(bytes.len(), 9 + length);
        assert_eq!(
            SmsgItemNameQueryResponse::decode_body(&bytes).unwrap(),
            name
        );
        let mut go = gameobject_template().unwrap();
        go.names = std::array::from_fn(|_| text.clone());
        go.icon_name = text.clone();
        go.cast_bar_caption = text.clone();
        go.unknown = text.clone();
        let go = SmsgGameobjectQueryResponse::present(0x7fff_ffff, go).unwrap();
        let bytes = go.encode_body().unwrap();
        assert_eq!(bytes.len(), 143 + 7 * length);
        assert_eq!(
            SmsgGameobjectQueryResponse::decode_body(&bytes).unwrap(),
            go
        );
        let mut creature = creature_template().unwrap();
        creature.names = std::array::from_fn(|_| text.clone());
        creature.sub_name = text.clone();
        creature.icon_name = text;
        let creature = SmsgCreatureQueryResponse::present(0, creature).unwrap();
        let bytes = creature.encode_body().unwrap();
        assert_eq!(bytes.len(), 87 + 6 * length);
        assert_eq!(
            SmsgCreatureQueryResponse::decode_body(&bytes).unwrap(),
            creature
        );
    }
}

proptest! {
    #[test]
    fn remaining_template_decoders_arbitrary_input(bytes in collection::vec(proptest::num::u8::ANY, 0..1024)) {
        if let Ok(value) = SmsgItemNameQueryResponse::decode_body(&bytes) { prop_assert_eq!(value.encode_body().unwrap(), bytes.clone()); }
        if let Ok(value) = SmsgGameobjectQueryResponse::decode_body(&bytes) { prop_assert_eq!(value.encode_body().unwrap(), bytes.clone()); }
        if let Ok(value) = SmsgCreatureQueryResponse::decode_body(&bytes) { prop_assert_eq!(value.encode_body().unwrap(), bytes); }
    }

    #[test]
    fn remaining_templates_structured_raw_words(entry in 0..=0x7fff_ffff_u32, words in proptest::array::uniform24(proptest::num::u32::ANY), leader in proptest::num::u8::ANY, text in collection::vec(1_u8..=255, 0..1024)) {
        let name = SmsgItemNameQueryResponse::present(entry, WireCString::try_from_bytes(&text).unwrap(), words[0]).unwrap();
        let bytes = name.encode_body().unwrap();
        prop_assert_eq!(name.encoded_body_len().unwrap(), bytes.len());
        prop_assert_eq!(SmsgItemNameQueryResponse::decode_body(&bytes).unwrap(), name);
        let mut template = gameobject_template().unwrap(); template.data = words; template.size = F32Bits::from_bits(words[1]); template.names[2] = WireCString::try_from_bytes(&text).unwrap();
        let value = SmsgGameobjectQueryResponse::present(entry, template).unwrap();
        let bytes = value.encode_body().unwrap();
        prop_assert_eq!(value.encoded_body_len().unwrap(), bytes.len());
        prop_assert_eq!(SmsgGameobjectQueryResponse::decode_body(&bytes).unwrap(), value);
        let mut template = creature_template().unwrap(); template.family = words[2]; template.racial_leader = leader; template.health_multiplier = F32Bits::from_bits(words[3]); template.names[1] = WireCString::try_from_bytes(&text).unwrap();
        let value = SmsgCreatureQueryResponse::present(entry, template).unwrap();
        let bytes = value.encode_body().unwrap();
        prop_assert_eq!(value.encoded_body_len().unwrap(), bytes.len());
        prop_assert_eq!(SmsgCreatureQueryResponse::decode_body(&bytes).unwrap(), value);
    }
}

#[test]
fn delivered_query_codec_catalog_status_and_direction_agree() {
    for opcode in [
        0x0050_u16, 0x0056, 0x005a, 0x005e, 0x0060, 0x017f, 0x01ce, 0x0243, 0x02e2, 0x04b6, 0x04f6,
    ] {
        let info = resolve_client_opcode(ClientOpcode::new(u32::from(opcode))).unwrap();
        assert_eq!(
            info.codec_status(),
            CodecStatus::Implemented,
            "client {opcode:#x}"
        );
        assert!(
            matches!(
                resolve_server_opcode(ServerOpcode::new(opcode)),
                Err(OpcodeError::WrongDirection { .. })
            ),
            "opposite {opcode:#x}"
        );
    }
    for opcode in [0x005b, 0x0147, 0x01cf, 0x0244, 0x04b7, 0x04f7] {
        let info = resolve_server_opcode(ServerOpcode::new(opcode)).unwrap();
        assert_eq!(
            info.codec_status(),
            CodecStatus::Implemented,
            "server {opcode:#x}"
        );
        assert!(
            matches!(
                resolve_client_opcode(ClientOpcode::new(u32::from(opcode))),
                Err(OpcodeError::WrongDirection { .. })
            ),
            "opposite {opcode:#x}"
        );
    }
}

#[test]
fn item_name_query_full_guid_exact_bytes_and_boundaries() {
    let bytes = [0x78, 0x56, 0x34, 0x12, 8, 7, 6, 5, 4, 3, 2, 1];
    assert_eq!(
        include_str!("fixtures/spec_017/item-name-request.hex").trim(),
        "78 56 34 12 08 07 06 05 04 03 02 01"
    );
    let decoded = CmsgItemNameQuery::decode_body(&bytes).unwrap();
    assert_eq!(decoded.item_id, 0x1234_5678);
    assert_eq!(decoded.guid, Guid::new(0x0102_0304_0506_0708));
    let independent = CmsgItemNameQuery {
        item_id: 0x1234_5678,
        guid: Guid::new(0x0102_0304_0506_0708),
    };
    assert_eq!(independent.encode_body().unwrap(), bytes);
    assert_eq!(independent.encoded_body_len().unwrap(), 12);
    for end in 0..bytes.len() {
        assert!(
            matches!(
                CmsgItemNameQuery::decode_body(&bytes[..end]),
                Err(QueryError::Read(ReadError::Truncated { .. }))
            ),
            "prefix {end}"
        );
    }
    assert!(matches!(
        CmsgItemNameQuery::decode_body(&[bytes.as_slice(), &[0]].concat()),
        Err(QueryError::Read(ReadError::TrailingBytes {
            offset: 12,
            remaining: 1
        }))
    ));
    for (entry, guid) in [(0, 0), (u32::MAX, u64::MAX)] {
        let value = CmsgItemNameQuery {
            item_id: entry,
            guid: Guid::new(guid),
        };
        assert_eq!(
            CmsgItemNameQuery::decode_body(&value.encode_body().unwrap()).unwrap(),
            value
        );
    }
    assert_eq!(CmsgItemNameQuery::OPCODE, 0x02c4);
    assert_eq!(
        resolve_client_opcode(ClientOpcode::new(CmsgItemNameQuery::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    assert!(matches!(
        resolve_server_opcode(ServerOpcode::new(0x02c4)),
        Err(OpcodeError::WrongDirection { .. })
    ));
    let frame =
        PreparedClientFrame::new(ClientOpcode::new(CmsgItemNameQuery::OPCODE), &bytes).unwrap();
    assert_eq!(
        frame.as_bytes(),
        [
            0, 16, 0xc4, 2, 0, 0, 0x78, 0x56, 0x34, 0x12, 8, 7, 6, 5, 4, 3, 2, 1
        ]
    );
}

#[test]
fn corpse_query_missing_has_no_unconditional_unknown_word() {
    assert_eq!(
        include_str!("fixtures/spec_017/corpse-missing.hex").trim(),
        "00"
    );
    let request = CmsgCorpseQuery::new();
    assert_eq!(CmsgCorpseQuery::OPCODE, 0x0216);
    assert_eq!(SmsgCorpseQuery::OPCODE, 0x0216);
    assert_eq!(request.encode_body().unwrap(), []);
    assert_eq!(request.encoded_body_len().unwrap(), 0);
    assert_eq!(CmsgCorpseQuery::decode_body(&[]).unwrap(), request);
    assert!(CmsgCorpseQuery::decode_body(&[0]).is_err());
    let missing = SmsgCorpseQuery::decode_body(&[0]).unwrap();
    assert_eq!(missing.result(), 0);
    assert_eq!(missing.found_fields(), None);
    assert_eq!(SmsgCorpseQuery::missing().encode_body().unwrap(), [0]);
    assert_eq!(missing.encoded_body_len().unwrap(), 1);
    assert!(SmsgCorpseQuery::decode_body(&[]).is_err());
    assert!(matches!(
        SmsgCorpseQuery::decode_body(&[0, 0, 0, 0, 0]),
        Err(QueryError::Read(ReadError::TrailingBytes {
            offset: 1,
            remaining: 4
        }))
    ));
    let frame = PreparedClientFrame::new(ClientOpcode::new(CmsgCorpseQuery::OPCODE), &[]).unwrap();
    assert_eq!(frame.as_bytes(), [0, 4, 0x16, 2, 0, 0]);
    let frame = PreparedServerFrame::new(ServerOpcode::new(SmsgCorpseQuery::OPCODE), &[0]).unwrap();
    assert_eq!(frame.as_bytes(), [0, 3, 0x16, 2, 0]);
    for info in [
        resolve_client_opcode(ClientOpcode::new(0x216)).unwrap(),
        resolve_server_opcode(ServerOpcode::new(0x216)).unwrap(),
    ] {
        assert_eq!(info.codec_status(), CodecStatus::Implemented);
    }
}

#[test]
fn corpse_query_found_retains_all_words_and_nonzero_selectors() {
    assert_eq!(
        include_str!("fixtures/spec_017/corpse-found.hex").trim(),
        "01 78 56 34 12 00 00 80 3f 00 00 00 80 01 00 c0 7f ef cd ab 89 40 30 20 10"
    );
    let bytes = [
        1, 0x78, 0x56, 0x34, 0x12, 0, 0, 0x80, 0x3f, 0, 0, 0, 0x80, 1, 0, 0xc0, 0x7f, 0xef, 0xcd,
        0xab, 0x89, 0x40, 0x30, 0x20, 0x10,
    ];
    let position = [
        F32Bits::from_bits(0x3f80_0000),
        F32Bits::from_bits(0x8000_0000),
        F32Bits::from_bits(0x7fc0_0001),
    ];
    let decoded = SmsgCorpseQuery::decode_body(&bytes).unwrap();
    assert_eq!(
        decoded.found_fields(),
        Some((0x1234_5678, position, 0x89ab_cdef, 0x1020_3040))
    );
    let independent = SmsgCorpseQuery::found(
        NonZeroU8::new(1).unwrap(),
        0x1234_5678,
        position,
        0x89ab_cdef,
        0x1020_3040,
    );
    assert_eq!(independent.encode_body().unwrap(), bytes);
    assert_eq!(independent.encoded_body_len().unwrap(), 25);
    for end in 0..bytes.len() {
        assert!(
            SmsgCorpseQuery::decode_body(&bytes[..end]).is_err(),
            "prefix {end}"
        );
    }
    assert!(SmsgCorpseQuery::decode_body(&[bytes.as_slice(), &[0]].concat()).is_err());
    for result in 1..=255 {
        let mut raw = bytes;
        raw[0] = result;
        let decoded = SmsgCorpseQuery::decode_body(&raw).unwrap();
        assert_eq!(decoded.result(), result);
        assert_eq!(decoded.encode_body().unwrap(), raw);
    }
}

#[test]
fn name_response_nonzero_results_stop_after_packed_guid() {
    assert_eq!(
        include_str!("fixtures/spec_017/name-missing.hex").trim(),
        "81 08 01 03"
    );
    for result in 1..=255 {
        let bytes = [0x81, 8, 1, result];
        let decoded = SmsgNameQueryResponse::decode_body(&bytes).unwrap();
        assert_eq!(decoded.guid(), Guid::new(0x0100_0000_0000_0008));
        assert_eq!(decoded.result(), result);
        assert!(decoded.present_fields().is_none());
        let independent = SmsgNameQueryResponse::missing(
            Guid::new(0x0100_0000_0000_0008),
            NonZeroU8::new(result).unwrap(),
        );
        assert_eq!(independent.encode_body().unwrap(), bytes);
        assert_eq!(independent.encoded_body_len().unwrap(), 4);
        for end in 0..bytes.len() {
            assert!(
                SmsgNameQueryResponse::decode_body(&bytes[..end]).is_err(),
                "result {result}, prefix {end}"
            );
        }
        assert!(SmsgNameQueryResponse::decode_body(&[bytes.as_slice(), &[0]].concat()).is_err());
    }
    let noncanonical = SmsgNameQueryResponse::decode_body(&[0x81, 0, 1, 3]).unwrap();
    assert_eq!(noncanonical.encode_body().unwrap(), [0x80, 1, 3]);
    assert_eq!(
        SmsgNameQueryResponse::missing(Guid::new(0), NonZeroU8::new(1).unwrap())
            .encode_body()
            .unwrap(),
        [0, 1]
    );
}

#[test]
fn name_response_declined_nonzero_reads_exactly_five_raw_strings() {
    assert_eq!(
        include_str!("fixtures/spec_017/name-present.hex").trim(),
        "81 08 01 00 ff 00 00 fa fb fc 00"
    );
    assert_eq!(
        include_str!("fixtures/spec_017/name-declined.hex").trim(),
        "81 08 01 00 ff 00 00 fa fb fc a5 41 00 00 42 43 00 fe 00 44 00"
    );
    for selector in 0..=255 {
        let mut bytes = vec![0x81, 8, 1, 0, 0xff, 0, 0, 0xfa, 0xfb, 0xfc, selector];
        let declined = if let Some(value) = NonZeroU8::new(selector) {
            bytes.extend_from_slice(&[b'A', 0, 0, b'B', b'C', 0, 0xfe, 0, b'D', 0]);
            Some((
                value,
                [b"A".as_slice(), b"", b"BC", &[0xfe], b"D"]
                    .map(|s| WireCString::try_from_bytes(s).unwrap()),
            ))
        } else {
            None
        };
        let independent = SmsgNameQueryResponse::present(
            Guid::new(0x0100_0000_0000_0008),
            NameQueryFields {
                character_name: WireCString::try_from_bytes(&[0xff]).unwrap(),
                realm_name: WireCString::try_from_bytes(&[]).unwrap(),
                race: 0xfa,
                sex: 0xfb,
                class: 0xfc,
                declined,
            },
        );
        let decoded = SmsgNameQueryResponse::decode_body(&bytes).unwrap();
        assert_eq!(decoded, independent);
        let fields = decoded.present_fields().unwrap();
        assert_eq!(fields.character_name.as_bytes(), &[0xff]);
        assert_eq!((fields.race, fields.sex, fields.class), (0xfa, 0xfb, 0xfc));
        assert_eq!(independent.encode_body().unwrap(), bytes);
        assert_eq!(independent.encoded_body_len().unwrap(), bytes.len());
        for end in 0..bytes.len() {
            assert!(
                SmsgNameQueryResponse::decode_body(&bytes[..end]).is_err(),
                "selector {selector}, prefix {end}"
            );
        }
        assert!(SmsgNameQueryResponse::decode_body(&[bytes.as_slice(), &[0]].concat()).is_err());
    }
    let empty_present = SmsgNameQueryResponse::present(
        Guid::new(0),
        NameQueryFields {
            character_name: WireCString::try_from_bytes(&[]).unwrap(),
            realm_name: WireCString::try_from_bytes(&[]).unwrap(),
            race: 0,
            sex: 0,
            class: 0,
            declined: None,
        },
    );
    assert_eq!(empty_present.encode_body().unwrap(), [0; 8]);
    assert_eq!(empty_present.encoded_body_len().unwrap(), 8);
    assert_eq!(
        SmsgNameQueryResponse::decode_body(&[0; 8]).unwrap(),
        empty_present
    );
    assert_eq!(SmsgNameQueryResponse::OPCODE, 0x0051);
    assert_eq!(
        resolve_server_opcode(ServerOpcode::new(0x51))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    assert!(matches!(
        resolve_client_opcode(ClientOpcode::new(0x51)),
        Err(OpcodeError::WrongDirection { .. })
    ));
    let frame = PreparedServerFrame::new(ServerOpcode::new(SmsgNameQueryResponse::OPCODE), &[0, 1])
        .unwrap();
    assert_eq!(frame.as_bytes(), [0, 4, 0x51, 0, 0, 1]);
}

#[test]
fn name_query_full_guid_exact_bytes_and_boundaries() {
    let bytes = [8, 7, 6, 5, 4, 3, 2, 1];
    assert_eq!(
        include_str!("fixtures/spec_017/name-request.hex").trim(),
        "08 07 06 05 04 03 02 01"
    );
    assert_eq!(CmsgNameQuery::OPCODE, 0x0050);
    let decoded = CmsgNameQuery::decode_body(&bytes).unwrap();
    assert_eq!(decoded.guid, Guid::new(0x0102_0304_0506_0708));
    let independent = CmsgNameQuery {
        guid: Guid::new(0x0102_0304_0506_0708),
    };
    assert_eq!(independent.encoded_body_len().unwrap(), 8);
    assert_eq!(independent.encode_body().unwrap(), bytes);
    for end in 0..bytes.len() {
        assert!(
            matches!(
                CmsgNameQuery::decode_body(&bytes[..end]),
                Err(QueryError::Read(ReadError::Truncated { .. }))
            ),
            "prefix {end}"
        );
    }
    assert!(matches!(
        CmsgNameQuery::decode_body(&[bytes.as_slice(), &[0]].concat()),
        Err(QueryError::Read(ReadError::TrailingBytes {
            offset: 8,
            remaining: 1
        }))
    ));
    for guid in [0, u64::MAX] {
        let message = CmsgNameQuery {
            guid: Guid::new(guid),
        };
        assert_eq!(message.encode_body().unwrap(), guid.to_le_bytes());
    }
    let frame = PreparedClientFrame::new(ClientOpcode::new(CmsgNameQuery::OPCODE), &bytes).unwrap();
    assert_eq!(
        frame.as_bytes(),
        [0, 12, 0x50, 0, 0, 0, 8, 7, 6, 5, 4, 3, 2, 1]
    );
}

#[test]
fn area_spirit_healer_query_full_guid_exact_bytes_and_boundaries() {
    let bytes = [8, 7, 6, 5, 4, 3, 2, 1];
    assert_eq!(
        include_str!("fixtures/spec_017/area-spirit-healer-request.hex").trim(),
        "08 07 06 05 04 03 02 01"
    );
    assert_eq!(CmsgAreaSpiritHealerQuery::OPCODE, 0x02e2);
    let decoded = CmsgAreaSpiritHealerQuery::decode_body(&bytes).unwrap();
    assert_eq!(decoded.guid, Guid::new(0x0102_0304_0506_0708));
    let independent = CmsgAreaSpiritHealerQuery {
        guid: Guid::new(0x0102_0304_0506_0708),
    };
    assert_eq!(decoded, independent);
    assert_eq!(independent.encoded_body_len().unwrap(), 8);
    assert_eq!(independent.encode_body().unwrap(), bytes);
    for end in 0..bytes.len() {
        assert!(
            matches!(
                CmsgAreaSpiritHealerQuery::decode_body(&bytes[..end]),
                Err(QueryError::Read(ReadError::Truncated { .. }))
            ),
            "prefix {end}"
        );
    }
    assert!(matches!(
        CmsgAreaSpiritHealerQuery::decode_body(&[bytes.as_slice(), &[0]].concat()),
        Err(QueryError::Read(ReadError::TrailingBytes {
            offset: 8,
            remaining: 1
        }))
    ));
    for guid in [0, u64::MAX] {
        let message = CmsgAreaSpiritHealerQuery {
            guid: Guid::new(guid),
        };
        assert_eq!(message.encode_body().unwrap(), guid.to_le_bytes());
    }
    let frame =
        PreparedClientFrame::new(ClientOpcode::new(CmsgAreaSpiritHealerQuery::OPCODE), &bytes)
            .unwrap();
    assert_eq!(
        frame.as_bytes(),
        [0, 12, 0xe2, 2, 0, 0, 8, 7, 6, 5, 4, 3, 2, 1]
    );
}

#[test]
fn page_text_request_full_guid_exact_bytes_and_boundaries() {
    let bytes = [0x34, 0x12, 0, 0, 8, 7, 6, 5, 4, 3, 2, 1];
    assert_eq!(
        include_str!("fixtures/spec_017/page-text-request.hex").trim(),
        "34 12 00 00 08 07 06 05 04 03 02 01"
    );
    assert_eq!(CmsgPageTextQuery::OPCODE, 0x005A);
    let parsed = CmsgPageTextQuery::decode_body(&bytes).unwrap();
    assert_eq!(parsed.page_id, 0x1234);
    assert_eq!(parsed.guid, Guid::new(0x0102_0304_0506_0708));
    let independent = CmsgPageTextQuery {
        page_id: 0x1234,
        guid: Guid::new(0x0102_0304_0506_0708),
    };
    assert_eq!(independent.encoded_body_len().unwrap(), 12);
    assert_eq!(independent.encode_body().unwrap(), bytes);
    for end in 0..bytes.len() {
        assert!(
            matches!(
                CmsgPageTextQuery::decode_body(&bytes[..end]),
                Err(QueryError::Read(ReadError::Truncated { .. }))
            ),
            "prefix {end}"
        );
    }
    assert!(matches!(
        CmsgPageTextQuery::decode_body(&[bytes.as_slice(), &[0]].concat()),
        Err(QueryError::Read(ReadError::TrailingBytes {
            offset: 12,
            remaining: 1
        }))
    ));
    let frame =
        PreparedClientFrame::new(ClientOpcode::new(CmsgPageTextQuery::OPCODE), &bytes).unwrap();
    assert_eq!(
        frame.as_bytes(),
        [
            0, 16, 0x5a, 0, 0, 0, 0x34, 0x12, 0, 0, 8, 7, 6, 5, 4, 3, 2, 1
        ]
    );
}

#[test]
fn page_text_high_bit_missing_and_present_empty_regression() {
    let missing = [0x34, 0x12, 0, 0x80];
    let present = [0x34, 0x12, 0, 0, 0, 0x78, 0x56, 0x34, 0x12];
    assert_eq!(
        include_str!("fixtures/spec_017/page-text-missing.hex").trim(),
        "34 12 00 80"
    );
    assert_eq!(
        include_str!("fixtures/spec_017/page-text-present.hex").trim(),
        "34 12 00 00 00 78 56 34 12"
    );
    assert_eq!(SmsgPageTextQueryResponse::OPCODE, 0x005B);
    for (label, bytes, message) in [
        (
            "missing",
            missing.as_slice(),
            SmsgPageTextQueryResponse::missing(0x1234).unwrap(),
        ),
        (
            "present-empty",
            present.as_slice(),
            SmsgPageTextQueryResponse::present(
                0x1234,
                WireCString::try_from_bytes(&[]).unwrap(),
                0x1234_5678,
            )
            .unwrap(),
        ),
    ] {
        let parsed = SmsgPageTextQueryResponse::decode_body(bytes).unwrap();
        assert_eq!(parsed.page_id(), 0x1234, "{label}");
        assert_eq!(parsed, message, "{label}");
        assert_eq!(message.encoded_body_len().unwrap(), bytes.len(), "{label}");
        assert_eq!(message.encode_body().unwrap(), bytes, "{label}");
        for end in 0..bytes.len() {
            assert!(
                SmsgPageTextQueryResponse::decode_body(&bytes[..end]).is_err(),
                "{label} prefix {end}"
            );
        }
        assert!(
            matches!(
                SmsgPageTextQueryResponse::decode_body(&[bytes, &[0]].concat()),
                Err(QueryError::Read(ReadError::TrailingBytes { .. }))
            ),
            "{label}"
        );
    }
    assert!(SmsgPageTextQueryResponse::decode_body(&[0, 0, 0, 0, b'A']).is_err());
    assert!(matches!(
        SmsgPageTextQueryResponse::missing(0x8000_0001),
        Err(QueryError::InvalidPageKey {
            page_id: 0x8000_0001
        })
    ));
    let raw = SmsgPageTextQueryResponse::present(
        0,
        WireCString::try_from_bytes(&[0xff]).unwrap(),
        u32::MAX,
    )
    .unwrap();
    assert_eq!(
        raw.encode_body().unwrap(),
        [0, 0, 0, 0, 0xff, 0, 0xff, 0xff, 0xff, 0xff]
    );
    let frame = PreparedServerFrame::new(
        ServerOpcode::new(SmsgPageTextQueryResponse::OPCODE),
        &missing,
    )
    .unwrap();
    assert_eq!(frame.as_bytes(), [0, 6, 0x5b, 0, 0x34, 0x12, 0, 0x80]);
}

#[test]
fn query_time_request_empty_body_and_direction() {
    let request = CmsgQueryTime::new();
    assert_eq!(CmsgQueryTime::OPCODE, 0x01ce);
    assert_eq!(CmsgQueryTime::decode_body(&[]).unwrap(), request);
    assert_eq!(request.encoded_body_len().unwrap(), 0);
    assert_eq!(request.encode_body().unwrap(), []);
    for tail in [[0].as_slice(), [0xce, 0x01].as_slice()] {
        assert!(matches!(
            CmsgQueryTime::decode_body(tail),
            Err(QueryError::Read(ReadError::TrailingBytes { offset: 0, remaining })) if remaining == tail.len()
        ));
    }
    let frame = PreparedClientFrame::new(ClientOpcode::new(CmsgQueryTime::OPCODE), &[]).unwrap();
    assert_eq!(frame.as_bytes(), [0, 4, 0xce, 1, 0, 0]);
}

#[test]
fn query_time_response_two_words_exact_bytes_and_boundaries() {
    let bytes = [0x78, 0x56, 0x34, 0x12, 0xfe, 0xdc, 0xba, 0x98];
    assert_eq!(
        include_str!("fixtures/spec_017/query-time-response.hex").trim(),
        "78 56 34 12 fe dc ba 98"
    );
    assert_eq!(SmsgQueryTimeResponse::OPCODE, 0x01cf);
    let decoded = SmsgQueryTimeResponse::decode_body(&bytes).unwrap();
    assert_eq!(decoded.server_time, 0x1234_5678);
    assert_eq!(decoded.time_until_daily_reset, 0x98ba_dcfe);
    let separate = SmsgQueryTimeResponse {
        server_time: 0x1234_5678,
        time_until_daily_reset: 0x98ba_dcfe,
    };
    assert_eq!(separate.encoded_body_len().unwrap(), 8);
    assert_eq!(separate.encode_body().unwrap(), bytes);
    for end in 0..bytes.len() {
        assert!(
            matches!(
                SmsgQueryTimeResponse::decode_body(&bytes[..end]),
                Err(QueryError::Read(ReadError::Truncated { .. }))
            ),
            "prefix {end}"
        );
    }
    assert!(matches!(
        SmsgQueryTimeResponse::decode_body(&[bytes.as_slice(), &[0]].concat()),
        Err(QueryError::Read(ReadError::TrailingBytes {
            offset: 8,
            remaining: 1
        }))
    ));
    for (first, second) in [(0, u32::MAX), (u32::MAX, 0), (0, 0)] {
        let m = SmsgQueryTimeResponse {
            server_time: first,
            time_until_daily_reset: second,
        };
        assert_eq!(
            SmsgQueryTimeResponse::decode_body(&m.encode_body().unwrap()).unwrap(),
            m
        );
    }
    let frame =
        PreparedServerFrame::new(ServerOpcode::new(SmsgQueryTimeResponse::OPCODE), &bytes).unwrap();
    assert_eq!(
        frame.as_bytes(),
        [
            0, 10, 0xcf, 1, 0x78, 0x56, 0x34, 0x12, 0xfe, 0xdc, 0xba, 0x98
        ]
    );
}

#[test]
fn instance_lock_warning_raw_mask_and_octet_exact_bytes() {
    let bytes = [0x78, 0x56, 0x34, 0x12, 0xef, 0xcd, 0xab, 0x89, 0xa5];
    assert_eq!(
        include_str!("fixtures/spec_017/instance-lock-warning.hex").trim(),
        "78 56 34 12 ef cd ab 89 a5"
    );
    assert_eq!(SmsgInstanceLockWarningQuery::OPCODE, 0x0147);
    let decoded = SmsgInstanceLockWarningQuery::decode_body(&bytes).unwrap();
    assert_eq!(decoded.milliseconds, 0x1234_5678);
    assert_eq!(decoded.encounter_mask, 0x89ab_cdef);
    assert_eq!(decoded.unknown, 0xa5);
    let independent = SmsgInstanceLockWarningQuery {
        milliseconds: 0x1234_5678,
        encounter_mask: 0x89ab_cdef,
        unknown: 0xa5,
    };
    assert_eq!(decoded, independent);
    assert_eq!(independent.encoded_body_len().unwrap(), 9);
    assert_eq!(independent.encode_body().unwrap(), bytes);
    for end in 0..bytes.len() {
        assert!(
            matches!(
                SmsgInstanceLockWarningQuery::decode_body(&bytes[..end]),
                Err(QueryError::Read(ReadError::Truncated { .. }))
            ),
            "prefix {end}"
        );
    }
    assert!(matches!(
        SmsgInstanceLockWarningQuery::decode_body(&[bytes.as_slice(), &[0]].concat()),
        Err(QueryError::Read(ReadError::TrailingBytes {
            offset: 9,
            remaining: 1
        }))
    ));
    for (time, mask, trailing) in [(0, 0, 0), (u32::MAX, u32::MAX, u8::MAX)] {
        let message = SmsgInstanceLockWarningQuery {
            milliseconds: time,
            encounter_mask: mask,
            unknown: trailing,
        };
        assert_eq!(
            SmsgInstanceLockWarningQuery::decode_body(&message.encode_body().unwrap()).unwrap(),
            message
        );
    }
    let frame = PreparedServerFrame::new(
        ServerOpcode::new(SmsgInstanceLockWarningQuery::OPCODE),
        &bytes,
    )
    .unwrap();
    assert_eq!(
        frame.as_bytes(),
        [
            0, 11, 0x47, 1, 0x78, 0x56, 0x34, 0x12, 0xef, 0xcd, 0xab, 0x89, 0xa5
        ]
    );
}

#[test]
fn ui_time_request_is_exactly_empty() {
    let message = CmsgWorldStateUiTimerUpdate::new();
    assert_eq!(CmsgWorldStateUiTimerUpdate::OPCODE, 0x04F6);
    assert_eq!(
        CmsgWorldStateUiTimerUpdate::decode_body(&[]).unwrap(),
        message
    );
    assert_eq!(message.encoded_body_len().unwrap(), 0);
    assert_eq!(message.encode_body().unwrap(), []);
    for bytes in [&[0x00][..], &[0xF6, 0x04][..]] {
        assert!(matches!(
            CmsgWorldStateUiTimerUpdate::decode_body(bytes),
            Err(QueryError::Read(ReadError::TrailingBytes { offset: 0, remaining })) if remaining == bytes.len()
        ));
    }
    let frame = PreparedClientFrame::new(
        ClientOpcode::new(CmsgWorldStateUiTimerUpdate::OPCODE),
        &message.encode_body().unwrap(),
    )
    .unwrap();
    assert_eq!(frame.as_bytes(), [0x00, 0x04, 0xF6, 0x04, 0x00, 0x00]);
}

#[test]
fn ui_time_response_reads_and_writes_independent_literal() {
    let bytes = [0x78, 0x56, 0x34, 0x12];
    let saved = include_str!("fixtures/spec_017/ui-time-response.hex");
    assert_eq!(saved.trim(), "78 56 34 12");
    assert_eq!(SmsgWorldStateUiTimerUpdate::OPCODE, 0x04F7);
    let decoded = SmsgWorldStateUiTimerUpdate::decode_body(&bytes).unwrap();
    assert_eq!(decoded.time, 0x1234_5678);
    let separate = SmsgWorldStateUiTimerUpdate { time: 0x1234_5678 };
    assert_eq!(separate.encode_body().unwrap(), bytes);
    assert_eq!(separate.encoded_body_len().unwrap(), 4);
    for end in 0..bytes.len() {
        assert!(
            matches!(
                SmsgWorldStateUiTimerUpdate::decode_body(&bytes[..end]),
                Err(QueryError::Read(ReadError::Truncated { .. }))
            ),
            "prefix {end}"
        );
    }
    assert!(matches!(
        SmsgWorldStateUiTimerUpdate::decode_body(&[0x78, 0x56, 0x34, 0x12, 0xEE]),
        Err(QueryError::Read(ReadError::TrailingBytes {
            offset: 4,
            remaining: 1
        }))
    ));
    for time in [0, 1, u32::MAX] {
        let message = SmsgWorldStateUiTimerUpdate { time };
        assert_eq!(
            SmsgWorldStateUiTimerUpdate::decode_body(&time.to_le_bytes()).unwrap(),
            message
        );
        assert_eq!(message.encode_body().unwrap(), time.to_le_bytes());
    }
    let frame = PreparedServerFrame::new(
        ServerOpcode::new(SmsgWorldStateUiTimerUpdate::OPCODE),
        &separate.encode_body().unwrap(),
    )
    .unwrap();
    assert_eq!(
        frame.as_bytes(),
        [0x00, 0x06, 0xF7, 0x04, 0x78, 0x56, 0x34, 0x12]
    );
}

#[test]
fn item_text_response_result_branch_raw_strings_and_all_nonzero_results() {
    let present = [0, 8, 7, 6, 5, 4, 3, 2, 1, 0xff, 0];
    assert_eq!(
        include_str!("fixtures/spec_017/item-text-present.hex").trim(),
        "00 08 07 06 05 04 03 02 01 ff 00"
    );
    assert_eq!(
        include_str!("fixtures/spec_017/item-text-missing.hex").trim(),
        "01"
    );
    let message = SmsgItemTextQueryResponse::HasText {
        guid: Guid::new(0x0102_0304_0506_0708),
        text: WireCString::try_from_bytes(&[0xff]).unwrap(),
    };
    assert_eq!(SmsgItemTextQueryResponse::OPCODE, 0x0244);
    assert_eq!(
        SmsgItemTextQueryResponse::decode_body(&present).unwrap(),
        message
    );
    assert_eq!(message.encoded_body_len().unwrap(), 11);
    assert_eq!(message.encode_body().unwrap(), present);
    for end in 0..present.len() {
        assert!(
            SmsgItemTextQueryResponse::decode_body(&present[..end]).is_err(),
            "present prefix {end}"
        );
    }
    assert!(matches!(
        SmsgItemTextQueryResponse::decode_body(&[present.as_slice(), &[0]].concat()),
        Err(QueryError::Read(ReadError::TrailingBytes { .. }))
    ));
    for result in 1..=255 {
        let missing = SmsgItemTextQueryResponse::NoText {
            result: NonZeroU8::new(result).unwrap(),
        };
        assert_eq!(
            SmsgItemTextQueryResponse::decode_body(&[result]).unwrap(),
            missing
        );
        assert_eq!(missing.encode_body().unwrap(), [result]);
        assert_eq!(missing.encoded_body_len().unwrap(), 1);
        assert!(matches!(
            SmsgItemTextQueryResponse::decode_body(&[result, 0]),
            Err(QueryError::Read(ReadError::TrailingBytes { .. }))
        ));
    }
    for text in [Vec::new(), vec![0xfe; 8001]] {
        let message = SmsgItemTextQueryResponse::HasText {
            guid: Guid::new(0),
            text: WireCString::try_from_bytes(&text).unwrap(),
        };
        let expected = [vec![0; 9], text, vec![0]].concat();
        assert_eq!(message.encode_body().unwrap(), expected);
        assert_eq!(message.encoded_body_len().unwrap(), expected.len());
        assert_eq!(
            SmsgItemTextQueryResponse::decode_body(&expected).unwrap(),
            message
        );
    }
    let frame = PreparedServerFrame::new(
        ServerOpcode::new(SmsgItemTextQueryResponse::OPCODE),
        &present,
    )
    .unwrap();
    assert_eq!(
        frame.as_bytes(),
        [vec![0, 13, 0x44, 2], present.to_vec()].concat()
    );
}

// Fixed-body tests share only assertions, never a second codec path.
macro_rules! fixed_client_fixture {
    ($test:ident, $ty:ty, $opcode:expr, $fixture:literal, $hex:literal, $bytes:expr, $message:expr) => {
        #[test]
        fn $test() {
            let bytes = $bytes;
            assert_eq!(include_str!($fixture).trim(), $hex);
            let message = $message;
            assert_eq!(<$ty>::OPCODE, $opcode);
            assert_eq!(<$ty>::decode_body(&bytes).unwrap(), message);
            assert_eq!(message.encode_body().unwrap(), bytes);
            assert_eq!(message.encoded_body_len().unwrap(), bytes.len());
            for end in 0..bytes.len() {
                assert!(
                    matches!(
                        <$ty>::decode_body(&bytes[..end]),
                        Err(QueryError::Read(ReadError::Truncated { .. }))
                    ),
                    "prefix {end}"
                );
            }
            assert!(matches!(
                <$ty>::decode_body(&[bytes.as_slice(), &[0]].concat()),
                Err(QueryError::Read(ReadError::TrailingBytes { .. }))
            ));
            let frame = PreparedClientFrame::new(ClientOpcode::new(<$ty>::OPCODE), &bytes).unwrap();
            assert_eq!(frame.as_bytes().len(), bytes.len() + 6);
            let mut expected = vec![0, u8::try_from(bytes.len() + 4).unwrap()];
            expected.extend_from_slice(&$opcode.to_le_bytes());
            expected.extend_from_slice(&bytes);
            assert_eq!(frame.as_bytes(), expected);
        }
    };
}

fixed_client_fixture!(
    item_query_single_wrath_omits_vanilla_guid,
    CmsgItemQuerySingle,
    0x0056_u32,
    "fixtures/spec_017/item-request.hex",
    "78 56 34 12",
    [0x78, 0x56, 0x34, 0x12],
    CmsgItemQuerySingle {
        item_id: 0x1234_5678
    }
);
fixed_client_fixture!(
    gameobject_query_full_guid_fixture,
    CmsgGameobjectQuery,
    0x005e_u32,
    "fixtures/spec_017/gameobject-request.hex",
    "78 56 34 12 08 07 06 05 04 03 02 01",
    [0x78, 0x56, 0x34, 0x12, 8, 7, 6, 5, 4, 3, 2, 1],
    CmsgGameobjectQuery {
        entry_id: 0x1234_5678,
        guid: Guid::new(0x0102_0304_0506_0708),
    }
);
fixed_client_fixture!(
    creature_query_full_guid_fixture,
    CmsgCreatureQuery,
    0x0060_u32,
    "fixtures/spec_017/creature-request.hex",
    "78 56 34 12 08 07 06 05 04 03 02 01",
    [0x78, 0x56, 0x34, 0x12, 8, 7, 6, 5, 4, 3, 2, 1],
    CmsgCreatureQuery {
        entry_id: 0x1234_5678,
        guid: Guid::new(0x0102_0304_0506_0708),
    }
);
fixed_client_fixture!(
    npc_text_query_full_guid_fixture,
    CmsgNpcTextQuery,
    0x017f_u32,
    "fixtures/spec_017/npc-text-request.hex",
    "78 56 34 12 08 07 06 05 04 03 02 01",
    [0x78, 0x56, 0x34, 0x12, 8, 7, 6, 5, 4, 3, 2, 1],
    CmsgNpcTextQuery {
        text_id: 0x1234_5678,
        guid: Guid::new(0x0102_0304_0506_0708),
    }
);
fixed_client_fixture!(
    item_text_query_wrath_full_guid_fixture,
    CmsgItemTextQuery,
    0x0243_u32,
    "fixtures/spec_017/item-text-request.hex",
    "08 07 06 05 04 03 02 01",
    [8, 7, 6, 5, 4, 3, 2, 1],
    CmsgItemTextQuery {
        guid: Guid::new(0x0102_0304_0506_0708),
    }
);
fixed_client_fixture!(
    corpse_map_query_raw_word_fixture,
    CmsgCorpseMapPositionQuery,
    0x04b6_u32,
    "fixtures/spec_017/corpse-map-request.hex",
    "78 56 34 12",
    [0x78, 0x56, 0x34, 0x12],
    CmsgCorpseMapPositionQuery {
        unknown: 0x1234_5678
    }
);

#[test]
fn corpse_map_response_preserves_nonfinite_words_and_negative_zero() {
    let bytes = [
        0, 0, 0x80, 0x3f, 0, 0, 0, 0x80, 1, 0, 0xc0, 0x7f, 0, 0, 0x80, 0xff,
    ];
    assert_eq!(
        include_str!("fixtures/spec_017/corpse-map-response.hex").trim(),
        "00 00 80 3f 00 00 00 80 01 00 c0 7f 00 00 80 ff"
    );
    let words = [0x3f80_0000, 0x8000_0000, 0x7fc0_0001, 0xff80_0000].map(F32Bits::from_bits);
    let independent = SmsgCorpseMapPositionQueryResponse { values: words };
    assert_eq!(SmsgCorpseMapPositionQueryResponse::OPCODE, 0x04b7);
    assert_eq!(
        SmsgCorpseMapPositionQueryResponse::decode_body(&bytes)
            .unwrap()
            .values,
        words
    );
    assert_eq!(independent.encode_body().unwrap(), bytes);
    assert_eq!(independent.encoded_body_len().unwrap(), 16);
    for end in 0..bytes.len() {
        assert!(
            matches!(
                SmsgCorpseMapPositionQueryResponse::decode_body(&bytes[..end]),
                Err(QueryError::Read(ReadError::Truncated { .. }))
            ),
            "prefix {end}"
        );
    }
    assert!(matches!(
        SmsgCorpseMapPositionQueryResponse::decode_body(&[bytes.as_slice(), &[0]].concat()),
        Err(QueryError::Read(ReadError::TrailingBytes { .. }))
    ));
    let frame = PreparedServerFrame::new(
        ServerOpcode::new(SmsgCorpseMapPositionQueryResponse::OPCODE),
        &bytes,
    )
    .unwrap();
    assert_eq!(
        frame.as_bytes(),
        [vec![0, 18, 0xb7, 4], bytes.to_vec()].concat()
    );
}

#[test]
fn fixed_request_fields_and_extreme_words() {
    for (entry, guid) in [
        (0, 0),
        (u32::MAX, u64::MAX),
        (0x8000_0001, 0x8000_0000_0000_0001),
    ] {
        let guid = Guid::new(guid);
        let creature = CmsgCreatureQuery {
            entry_id: entry,
            guid,
        };
        let object = CmsgGameobjectQuery {
            entry_id: entry,
            guid,
        };
        let npc = CmsgNpcTextQuery {
            text_id: entry,
            guid,
        };
        assert_eq!((creature.entry_id, creature.guid), (entry, guid));
        assert_eq!((object.entry_id, object.guid), (entry, guid));
        assert_eq!((npc.text_id, npc.guid), (entry, guid));
        let expected = [entry.to_le_bytes().as_slice(), &guid.value().to_le_bytes()].concat();
        assert_eq!(creature.encode_body().unwrap(), expected);
        assert_eq!(object.encode_body().unwrap(), expected);
        assert_eq!(npc.encode_body().unwrap(), expected);
        let item = CmsgItemQuerySingle { item_id: entry };
        assert_eq!(item.item_id, entry);
        assert_eq!(item.encode_body().unwrap(), entry.to_le_bytes());
        let text = CmsgItemTextQuery { guid };
        assert_eq!(text.guid, guid);
        assert_eq!(text.encode_body().unwrap(), guid.value().to_le_bytes());
        let corpse = CmsgCorpseMapPositionQuery { unknown: entry };
        assert_eq!(corpse.unknown, entry);
        assert_eq!(corpse.encode_body().unwrap(), entry.to_le_bytes());
    }
}

proptest! {
    #[test]
    fn item_name_request_arbitrary_bytes(bytes in collection::vec(proptest::prelude::any::<u8>(), 0..64)) {
        prop_assert_eq!(CmsgItemNameQuery::decode_body(&bytes).is_ok(), bytes.len() == 12);
    }
    #[test]
    fn item_name_request_structured_fields(entry in proptest::prelude::any::<u32>(), guid in proptest::prelude::any::<u64>()) {
        let value = CmsgItemNameQuery {
            item_id: entry,
            guid: Guid::new(guid),
        };
        prop_assert_eq!(value.encode_body().unwrap(), [entry.to_le_bytes().as_slice(), guid.to_le_bytes().as_slice()].concat());
        prop_assert_eq!(CmsgItemNameQuery::decode_body(&value.encode_body().unwrap()).unwrap(), value);
    }
    #[test]
    fn name_and_corpse_responses_arbitrary_bytes(bytes in collection::vec(proptest::prelude::any::<u8>(), 0..512)) {
        prop_assert_eq!(CmsgCorpseQuery::decode_body(&bytes).is_ok(), bytes.is_empty());
        if let Ok(value) = SmsgCorpseQuery::decode_body(&bytes) {
            prop_assert_eq!(value.encoded_body_len().unwrap(), bytes.len());
            prop_assert_eq!(value.encode_body().unwrap(), bytes.as_slice());
        }
        if let Ok(value) = SmsgNameQueryResponse::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgNameQueryResponse::decode_body(&encoded).unwrap(), value);
        }
    }
    #[test]
    fn name_response_structured_raw_names(guid in proptest::prelude::any::<u64>(), name in collection::vec(1_u8..=255, 0..2048), selector in 1_u8..=255) {
        let value = SmsgNameQueryResponse::present(Guid::new(guid), NameQueryFields {
            character_name: WireCString::try_from_bytes(&name).unwrap(), realm_name: WireCString::try_from_bytes(&[]).unwrap(), race: 255, sex: 254, class: 253,
            declined: Some((NonZeroU8::new(selector).unwrap(), [b"A".as_slice(), b"", b"BC", &[0xff], b"D"].map(|s| WireCString::try_from_bytes(s).unwrap()))),
        });
        let bytes = value.encode_body().unwrap();
        prop_assert_eq!(value.encoded_body_len().unwrap(), bytes.len());
        prop_assert_eq!(SmsgNameQueryResponse::decode_body(&bytes).unwrap(), value);
    }
    #[test]
    fn corpse_response_structured_words(words in proptest::array::uniform6(proptest::prelude::any::<u32>()), selector in 1_u8..=255) {
        let value = SmsgCorpseQuery::found(NonZeroU8::new(selector).unwrap(), words[0], [F32Bits::from_bits(words[1]), F32Bits::from_bits(words[2]), F32Bits::from_bits(words[3])], words[4], words[5]);
        let bytes = value.encode_body().unwrap();
        prop_assert_eq!(value.encoded_body_len().unwrap(), bytes.len());
        prop_assert_eq!(SmsgCorpseQuery::decode_body(&bytes).unwrap(), value);
    }
    #[test]
    fn additional_fixed_arbitrary_bytes(bytes in collection::vec(proptest::prelude::any::<u8>(), 0..80)) {
        if let Ok(message) = SmsgItemTextQueryResponse::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
            prop_assert_eq!(message.encoded_body_len().unwrap(), bytes.len());
        }
        prop_assert_eq!(CmsgItemQuerySingle::decode_body(&bytes).is_ok(), bytes.len() == 4);
        prop_assert_eq!(CmsgGameobjectQuery::decode_body(&bytes).is_ok(), bytes.len() == 12);
        prop_assert_eq!(CmsgCreatureQuery::decode_body(&bytes).is_ok(), bytes.len() == 12);
        prop_assert_eq!(CmsgNpcTextQuery::decode_body(&bytes).is_ok(), bytes.len() == 12);
        prop_assert_eq!(CmsgItemTextQuery::decode_body(&bytes).is_ok(), bytes.len() == 8);
        prop_assert_eq!(CmsgCorpseMapPositionQuery::decode_body(&bytes).is_ok(), bytes.len() == 4);
        if let Ok(message) = SmsgCorpseMapPositionQueryResponse::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
            prop_assert_eq!(message.encoded_body_len().unwrap(), bytes.len());
        }
        prop_assert_eq!(SmsgCorpseMapPositionQueryResponse::decode_body(&bytes).is_ok(), bytes.len() == 16);
    }
    #[test]
    fn additional_fixed_structured_words(entry in proptest::prelude::any::<u32>(), guid in proptest::prelude::any::<u64>(), words in proptest::prelude::any::<[u32; 4]>()) {
        let guid = Guid::new(guid);
        let creature = CmsgCreatureQuery { entry_id: entry, guid };
        let object = CmsgGameobjectQuery { entry_id: entry, guid };
        let npc = CmsgNpcTextQuery { text_id: entry, guid };
        prop_assert_eq!(CmsgCreatureQuery::decode_body(&creature.encode_body().unwrap()).unwrap(), creature);
        prop_assert_eq!(CmsgGameobjectQuery::decode_body(&object.encode_body().unwrap()).unwrap(), object);
        prop_assert_eq!(CmsgNpcTextQuery::decode_body(&npc.encode_body().unwrap()).unwrap(), npc);
        let item = CmsgItemQuerySingle { item_id: entry };
        prop_assert_eq!(CmsgItemQuerySingle::decode_body(&item.encode_body().unwrap()).unwrap(), item);
        let text = CmsgItemTextQuery { guid };
        prop_assert_eq!(CmsgItemTextQuery::decode_body(&text.encode_body().unwrap()).unwrap(), text);
        let corpse = CmsgCorpseMapPositionQuery { unknown: entry };
        prop_assert_eq!(CmsgCorpseMapPositionQuery::decode_body(&corpse.encode_body().unwrap()).unwrap(), corpse);
        let response = SmsgCorpseMapPositionQueryResponse {
            values: words.map(F32Bits::from_bits),
        };
        prop_assert_eq!(SmsgCorpseMapPositionQueryResponse::decode_body(&response.encode_body().unwrap()).unwrap(), response);
    }
    #[test]
    fn name_query_arbitrary_bytes_obey_boundaries(bytes in collection::vec(proptest::prelude::any::<u8>(), 0..64)) {
        prop_assert_eq!(CmsgNameQuery::decode_body(&bytes).is_ok(), bytes.len() == 8);
    }
    #[test]
    fn name_query_structured_guids(guid in proptest::prelude::any::<u64>()) {
        let message = CmsgNameQuery { guid: Guid::new(guid) };
        prop_assert_eq!(CmsgNameQuery::decode_body(&message.encode_body().unwrap()).unwrap(), message);
    }
    #[test]
    fn area_spirit_healer_query_arbitrary_bytes_obey_boundaries(bytes in collection::vec(proptest::prelude::any::<u8>(), 0..64)) {
        prop_assert_eq!(CmsgAreaSpiritHealerQuery::decode_body(&bytes).is_ok(), bytes.len() == 8);
    }
    #[test]
    fn area_spirit_healer_query_structured_guids(guid in proptest::prelude::any::<u64>()) {
        let message = CmsgAreaSpiritHealerQuery { guid: Guid::new(guid) };
        prop_assert_eq!(CmsgAreaSpiritHealerQuery::decode_body(&message.encode_body().unwrap()).unwrap(), message);
    }
    #[test]
    fn page_text_arbitrary_bytes_never_escape_boundaries(bytes in collection::vec(proptest::prelude::any::<u8>(), 0..128)) {
        let request = CmsgPageTextQuery::decode_body(&bytes);
        prop_assert_eq!(request.is_ok(), bytes.len() == 12);
        if let Ok(response) = SmsgPageTextQueryResponse::decode_body(&bytes) {
            prop_assert_eq!(response.encoded_body_len().unwrap(), bytes.len());
            prop_assert_eq!(SmsgPageTextQueryResponse::decode_body(&response.encode_body().unwrap()).unwrap(), response);
        }
    }
    #[test]
    fn page_text_structured_raw_strings_preserve_octets(content in collection::vec(1_u8..=255, 0..100)) {
        let item_response = SmsgItemTextQueryResponse::HasText { guid: Guid::new(u64::MAX), text: WireCString::try_from_bytes(&content).unwrap() };
        prop_assert_eq!(SmsgItemTextQueryResponse::decode_body(&item_response.encode_body().unwrap()).unwrap(), item_response);
        let response = SmsgPageTextQueryResponse::present(0x1234, WireCString::try_from_bytes(&content).unwrap(), u32::MAX).unwrap();
        let bytes = response.encode_body().unwrap();
        prop_assert_eq!(response.encoded_body_len().unwrap(), bytes.len());
        prop_assert_eq!(SmsgPageTextQueryResponse::decode_body(&bytes).unwrap(), response);
    }
    #[test]
    fn query_time_arbitrary_input_obeys_exact_boundaries(bytes in collection::vec(proptest::prelude::any::<u8>(), 0..64)) {
        prop_assert_eq!(CmsgQueryTime::decode_body(&bytes).is_ok(), bytes.is_empty());
        prop_assert_eq!(SmsgQueryTimeResponse::decode_body(&bytes).is_ok(), bytes.len() == 8);
    }
    #[test]
    fn query_time_raw_words_round_trip(first in proptest::prelude::any::<u32>(), second in proptest::prelude::any::<u32>()) {
        let message = SmsgQueryTimeResponse {
            server_time: first,
            time_until_daily_reset: second,
        };
        let encoded = message.encode_body().unwrap();
        prop_assert_eq!(message.encoded_body_len().unwrap(), encoded.len());
        prop_assert_eq!(SmsgQueryTimeResponse::decode_body(&encoded).unwrap(), message);
    }
    #[test]
    fn instance_lock_warning_arbitrary_bytes_obey_boundaries(bytes in collection::vec(proptest::prelude::any::<u8>(), 0..64)) {
        prop_assert_eq!(SmsgInstanceLockWarningQuery::decode_body(&bytes).is_ok(), bytes.len() == 9);
    }
    #[test]
    fn instance_lock_warning_structured_values(time in proptest::prelude::any::<u32>(), mask in proptest::prelude::any::<u32>(), unknown in proptest::prelude::any::<u8>()) {
        let message = SmsgInstanceLockWarningQuery {
            milliseconds: time,
            encounter_mask: mask,
            unknown,
        };
        prop_assert_eq!(SmsgInstanceLockWarningQuery::decode_body(&message.encode_body().unwrap()).unwrap(), message);
    }
    #[test]
    fn ui_time_arbitrary_input_never_decodes_wrong_length(bytes in collection::vec(proptest::prelude::any::<u8>(), 0..64)) {
        let result = SmsgWorldStateUiTimerUpdate::decode_body(&bytes);
        prop_assert_eq!(result.is_ok(), bytes.len() == 4);
    }
    #[test]
    fn ui_time_all_u32_words_preserved(word in proptest::prelude::any::<u32>()) {
        let message = SmsgWorldStateUiTimerUpdate { time: word };
        prop_assert_eq!(message.encode_body().unwrap(), word.to_le_bytes());
        prop_assert_eq!(SmsgWorldStateUiTimerUpdate::decode_body(&word.to_le_bytes()).unwrap(), message);
    }
}
