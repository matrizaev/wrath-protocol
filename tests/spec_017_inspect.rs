//! SPEC-017 inspect-update independent fixtures and bounded mask properties.

use std::num::ParseIntError;

use proptest::{collection, prop_assert_eq, proptest};
use wrath_protocol::types::Guid;
use wrath_protocol::world::framing::PreparedServerFrame;
use wrath_protocol::world::messages::query::{InspectItem, QueryError, SmsgInspectResultsUpdate};
use wrath_protocol::world::opcode::{
    ClientOpcode, CodecStatus, EvidenceStatus, ServerOpcode, opcode_info, resolve_client_opcode,
    resolve_server_opcode,
};

fn fixture(text: &str) -> Result<Vec<u8>, ParseIntError> {
    text.split_whitespace()
        .map(|word| u8::from_str_radix(word, 16))
        .collect()
}

#[test]
fn reviewed_query_catalog_rows_remain_metadata_without_guessed_codecs() {
    for opcode in [
        0x0004, 0x0005, 0x0006, 0x0007, 0x04a0, 0x04a1, 0x04f4, 0x04f5,
    ] {
        let info = opcode_info(opcode).unwrap();
        assert_eq!(info.evidence_status(), EvidenceStatus::ReviewedCatalogOnly);
        assert_eq!(info.codec_status(), CodecStatus::Unimplemented);
        assert!(resolve_client_opcode(ClientOpcode::new(opcode)).is_err());
        assert!(resolve_server_opcode(ServerOpcode::new(u16::try_from(opcode).unwrap())).is_err());
    }
}

fn sparse_message() -> Result<SmsgInspectResultsUpdate, QueryError> {
    let mut slots = std::array::from_fn(|_| None);
    let mut enchantments = [None; 16];
    enchantments[0] = Some(0x1234);
    enchantments[15] = Some(0xabcd);
    slots[0] = Some(InspectItem {
        item: -1,
        enchantments,
        unknown: 0xbeef,
        creator: Guid::new(0x0300_0000_0000_0002),
        unknown_word: 0x1234_5678,
    });
    let mut enchantments = [None; 16];
    enchantments[1] = Some(0);
    slots[18] = Some(InspectItem {
        item: i32::MIN,
        enchantments,
        unknown: 0x4321,
        creator: Guid::new(0),
        unknown_word: 0x89ab_cdef,
    });
    SmsgInspectResultsUpdate::try_new(Guid::new(0x0100_0000_0000_0008), 0x8000_0000, slots)
}

#[test]
fn inspect_sparse_slots_and_high_enchantment_bit_exact_bytes() {
    let bytes = fixture(include_str!("fixtures/spec_017/inspect-sparse.hex")).unwrap();
    let expected = sparse_message().unwrap();
    let decoded = SmsgInspectResultsUpdate::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.guid().value(), 0x0100_0000_0000_0008);
    assert_eq!(decoded.mask(), 0x8004_0001);
    assert_eq!(decoded.high_mask_bits(), 0x8000_0000);
    assert_eq!(
        decoded.slots()[0].as_ref().unwrap().enchantments[15],
        Some(0xabcd)
    );
    assert_eq!(decoded.slots()[18].as_ref().unwrap().item, i32::MIN);
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_eq!(expected.encoded_body_len().unwrap(), 41);
    assert_eq!(bytes.len(), 41);
    for end in 0..bytes.len() {
        assert!(
            SmsgInspectResultsUpdate::decode_body(&bytes[..end]).is_err(),
            "prefix {end}"
        );
    }
    let mut trailing = bytes;
    trailing.push(0);
    assert!(SmsgInspectResultsUpdate::decode_body(&trailing).is_err());
    let frame = PreparedServerFrame::new(
        ServerOpcode::new(SmsgInspectResultsUpdate::OPCODE),
        &expected.encode_body().unwrap(),
    )
    .unwrap();
    assert_eq!(frame.wire_len(), 45);
    assert_eq!(
        resolve_server_opcode(ServerOpcode::new(0x115))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    assert!(resolve_client_opcode(ClientOpcode::new(0x115)).is_err());
}

#[test]
fn inspect_high_outer_bits_do_not_select_nonexistent_slots() {
    for (label, bits, literal) in [
        (
            "empty",
            0,
            include_str!("fixtures/spec_017/inspect-empty.hex"),
        ),
        (
            "high",
            0xfff8_0000,
            include_str!("fixtures/spec_017/inspect-high-mask.hex"),
        ),
    ] {
        let bytes = fixture(literal).unwrap();
        let expected =
            SmsgInspectResultsUpdate::try_new(Guid::new(0), bits, std::array::from_fn(|_| None))
                .unwrap();
        assert_eq!(
            SmsgInspectResultsUpdate::decode_body(&bytes).unwrap(),
            expected,
            "{label}"
        );
        assert_eq!(expected.encode_body().unwrap(), bytes, "{label}");
        assert_eq!(expected.encoded_body_len().unwrap(), 5);
        for end in 0..bytes.len() {
            assert!(SmsgInspectResultsUpdate::decode_body(&bytes[..end]).is_err());
        }
        let mut trailing = bytes;
        trailing.push(0);
        assert!(SmsgInspectResultsUpdate::decode_body(&trailing).is_err());
    }
    for bit in 0..19 {
        assert!(matches!(
            SmsgInspectResultsUpdate::try_new(
                Guid::new(0),
                1 << bit,
                std::array::from_fn(|_| None)
            ),
            Err(QueryError::InspectLowMaskBits { .. })
        ));
    }
    // A packed GUID alone is not a valid body, even though native GUID mismatch
    // or absent local cache can skip parsing. Those are application discard paths.
    assert!(SmsgInspectResultsUpdate::decode_body(&[0]).is_err());
}

#[test]
fn inspect_all_slots_and_all_submask_bits_independent_maximum_fixture() {
    // Independent literal pieces, not bytes from production encoder.
    let item_bytes = fixture("00 00 00 80 ff ff 00 00 01 00 02 00 03 00 04 00 05 00 06 00 07 00 08 00 09 00 0a 00 0b 00 0c 00 0d 00 0e 00 0f 00 fe dc ff 08 07 06 05 04 03 02 01 ef cd ab 89").unwrap();
    assert_eq!(item_bytes.len(), 53);
    let mut bytes = fixture("ff 08 07 06 05 04 03 02 01 ff ff ff ff").unwrap();
    for _ in 0..19 {
        bytes.extend_from_slice(&item_bytes);
    }
    let item = InspectItem {
        item: i32::MIN,
        enchantments: std::array::from_fn(|bit| u16::try_from(bit).ok()),
        unknown: 0xdcfe,
        creator: Guid::new(0x0102_0304_0506_0708),
        unknown_word: 0x89ab_cdef,
    };
    let expected = SmsgInspectResultsUpdate::try_new(
        Guid::new(0x0102_0304_0506_0708),
        0xfff8_0000,
        std::array::from_fn(|_| Some(item.clone())),
    )
    .unwrap();
    assert_eq!(bytes.len(), 1020);
    assert_eq!(expected.encoded_body_len().unwrap(), 1020);
    assert_eq!(
        SmsgInspectResultsUpdate::decode_body(&bytes).unwrap(),
        expected
    );
    assert_eq!(expected.encode_body().unwrap(), bytes);
    for end in 0..bytes.len() {
        assert!(
            SmsgInspectResultsUpdate::decode_body(&bytes[..end]).is_err(),
            "prefix {end}"
        );
    }
    bytes.push(0);
    assert!(SmsgInspectResultsUpdate::decode_body(&bytes).is_err());
}

#[test]
fn inspect_selected_zero_guid_octets_canonicalize_without_losing_mask_bits() {
    let noncanonical = fixture("01 00 00 00 f8 ff").unwrap();
    let canonical = fixture(include_str!("fixtures/spec_017/inspect-high-mask.hex")).unwrap();
    let decoded = SmsgInspectResultsUpdate::decode_body(&noncanonical).unwrap();
    assert_eq!(decoded.encode_body().unwrap(), canonical);
    assert_eq!(decoded.high_mask_bits(), 0xfff8_0000);
    // Slot0 with empty submask, selected-zero creator, and nonzero terminal word.
    let noncanonical = fixture("00 01 00 00 00 00 00 00 00 00 00 00 00 01 00 78 56 34 12").unwrap();
    let decoded = SmsgInspectResultsUpdate::decode_body(&noncanonical).unwrap();
    let canonical = fixture("00 01 00 00 00 00 00 00 00 00 00 00 00 00 78 56 34 12").unwrap();
    assert_eq!(decoded.encode_body().unwrap(), canonical);
    assert_eq!(
        decoded.slots()[0].as_ref().unwrap().unknown_word,
        0x1234_5678
    );
}

proptest! {
    #[test]
    fn inspect_arbitrary_bytes_are_bounded(input in collection::vec(proptest::num::u8::ANY, 0..1100)) {
        if let Ok(message) = SmsgInspectResultsUpdate::decode_body(&input) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(message.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgInspectResultsUpdate::decode_body(&encoded).unwrap(), message);
        }
    }

    #[test]
    fn inspect_structured_independent_masks(
        guid in proptest::num::u64::ANY, creator in proptest::num::u64::ANY,
        mask in proptest::num::u32::ANY, submask in proptest::num::u16::ANY,
        item in proptest::num::i32::ANY, unknown in proptest::num::u16::ANY,
        word in proptest::num::u32::ANY,
    ) {
        let record = InspectItem {
            item,
            enchantments: std::array::from_fn(|bit| if submask & (1 << bit) != 0 { Some(unknown) } else { None }),
            unknown, creator: Guid::new(creator), unknown_word: word,
        };
        let slots = std::array::from_fn(|bit| if mask & (1 << bit) != 0 { Some(record.clone()) } else { None });
        let expected = SmsgInspectResultsUpdate::try_new(Guid::new(guid), mask & 0xfff8_0000, slots).unwrap();
        prop_assert_eq!(expected.mask(), mask);
        let bytes = expected.encode_body().unwrap();
        prop_assert_eq!(bytes.len(), expected.encoded_body_len().unwrap());
        prop_assert_eq!(SmsgInspectResultsUpdate::decode_body(&bytes).unwrap(), expected);
    }
}
