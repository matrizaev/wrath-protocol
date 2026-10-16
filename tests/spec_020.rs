//! Public SPEC-020 assigned fixed-body request fixtures.

use std::fmt::Debug;
use std::num::ParseIntError;

use proptest::{collection, prop_assert_eq, proptest};
use wrath_protocol::codec::ReadError;
use wrath_protocol::types::Guid;
use wrath_protocol::world::framing::{PreparedClientFrame, decode_client_frame};
use wrath_protocol::world::messages::movement_control::{
    CmsgAuctionRemoveItem, CmsgQuestlogRemoveQuest, CmsgRemoveGlyph, CmsgSetActiveMover,
    MovementControlError,
};
use wrath_protocol::world::opcode::{
    ClientOpcode, CodecStatus, OpcodeError, ServerOpcode, resolve_client_opcode,
    resolve_server_opcode,
};

fn fixture(text: &str) -> Result<Vec<u8>, ParseIntError> {
    text.split_whitespace()
        .map(|byte| u8::from_str_radix(byte, 16))
        .collect()
}

fn boundaries<T: Debug>(bytes: &[u8], decode: impl Fn(&[u8]) -> Result<T, MovementControlError>) {
    for prefix in (0..bytes.len()).filter_map(|end| bytes.get(..end)) {
        assert!(
            matches!(
                decode(prefix),
                Err(MovementControlError::Read(ReadError::Truncated { .. }))
            ),
            "prefix {}",
            prefix.len()
        );
    }
    let mut extra = bytes.to_vec();
    extra.push(0xEE);
    assert!(matches!(
        decode(&extra),
        Err(MovementControlError::Read(ReadError::TrailingBytes { offset, remaining: 1 }))
        if offset == bytes.len()
    ));
    // Failed parse cannot alter future operations or borrowed bytes.
    assert!(decode(bytes).is_ok());
}

#[test]
fn questlog_remove_quest_client_literal_preserves_policy_invalid_slot() {
    let bytes = fixture(include_str!("fixtures/spec_020/quest-remove.hex")).unwrap();
    let read = CmsgQuestlogRemoveQuest::decode_body(&bytes).unwrap();
    assert_eq!(read.slot(), 0xFE);
    let built = CmsgQuestlogRemoveQuest::try_new(0xFE).unwrap();
    assert_eq!(built.encode_body().unwrap(), bytes);
    assert_eq!(built.encoded_body_len().unwrap(), 1);
    boundaries(&bytes, CmsgQuestlogRemoveQuest::decode_body);
    for slot in u8::MIN..=u8::MAX {
        let expected = [slot];
        assert_eq!(
            CmsgQuestlogRemoveQuest::decode_body(&expected)
                .unwrap()
                .slot(),
            slot
        );
        assert_eq!(
            CmsgQuestlogRemoveQuest::try_new(slot)
                .unwrap()
                .encode_body()
                .unwrap(),
            expected
        );
    }
}

#[test]
fn auction_remove_item_client_full_guid_precedes_full_width_auction_id() {
    let bytes = fixture(include_str!("fixtures/spec_020/auction-remove.hex")).unwrap();
    let read = CmsgAuctionRemoveItem::decode_body(&bytes).unwrap();
    assert_eq!(read.auctioneer(), Guid::new(0xA123_4567_89AB_CDEF));
    assert_eq!(read.auction_id(), 0x8765_4321);
    let built =
        CmsgAuctionRemoveItem::try_new(Guid::new(0xA123_4567_89AB_CDEF), 0x8765_4321).unwrap();
    assert_eq!(built.encode_body().unwrap(), bytes);
    assert_eq!(built.encoded_body_len().unwrap(), 12);
    boundaries(&bytes, CmsgAuctionRemoveItem::decode_body);
    for (label, guid, id, expected) in [
        ("zero", 0, 0, [0; 12]),
        ("maximum", u64::MAX, u32::MAX, [0xFF; 12]),
    ] {
        let value = CmsgAuctionRemoveItem::try_new(Guid::new(guid), id).unwrap();
        assert_eq!(value.encode_body().unwrap(), expected, "{label}");
        let decoded = CmsgAuctionRemoveItem::decode_body(&expected).unwrap();
        assert_eq!(decoded.auctioneer().value(), guid, "{label}");
        assert_eq!(decoded.auction_id(), id, "{label}");
        boundaries(&expected, CmsgAuctionRemoveItem::decode_body);
    }
}

#[test]
fn set_active_mover_client_is_full_guid_not_packed_or_movement_record() {
    let bytes = fixture(include_str!("fixtures/spec_020/active-mover.hex")).unwrap();
    let read = CmsgSetActiveMover::decode_body(&bytes).unwrap();
    assert_eq!(read.guid(), Guid::new(0xA123_4567_89AB_CDEF));
    let built = CmsgSetActiveMover::try_new(Guid::new(0xA123_4567_89AB_CDEF)).unwrap();
    assert_eq!(built.encode_body().unwrap(), bytes);
    assert_eq!(built.encoded_body_len().unwrap(), 8);
    boundaries(&bytes, CmsgSetActiveMover::decode_body);
    for (label, guid, expected) in [
        ("zero still eight bytes", 0, [0; 8]),
        ("maximum", u64::MAX, [0xFF; 8]),
        (
            "sparse still eight bytes",
            0xA100_0000_0000_0023,
            [0x23, 0, 0, 0, 0, 0, 0, 0xA1],
        ),
    ] {
        let value = CmsgSetActiveMover::try_new(Guid::new(guid)).unwrap();
        assert_eq!(value.encode_body().unwrap(), expected, "{label}");
        assert_eq!(
            CmsgSetActiveMover::decode_body(&expected)
                .unwrap()
                .guid()
                .value(),
            guid,
            "{label}"
        );
        boundaries(&expected, CmsgSetActiveMover::decode_body);
    }
    assert!(CmsgSetActiveMover::decode_body(&[0x81, 0x23, 0xA1]).is_err());
}

#[test]
fn remove_glyph_client_preserves_full_width_socket_slot_without_six_slot_cap() {
    let bytes = fixture(include_str!("fixtures/spec_020/glyph-remove.hex")).unwrap();
    assert_eq!(
        CmsgRemoveGlyph::decode_body(&bytes).unwrap().slot(),
        0x8765_4321
    );
    let built = CmsgRemoveGlyph::try_new(0x8765_4321).unwrap();
    assert_eq!(built.encode_body().unwrap(), bytes);
    assert_eq!(built.encoded_body_len().unwrap(), 4);
    boundaries(&bytes, CmsgRemoveGlyph::decode_body);
    for (label, slot, expected) in [
        ("zero", 0, [0; 4]),
        ("native UI maximum plus one remains syntax", 6, [6, 0, 0, 0]),
        ("high octet", 0x0100_0000, [0, 0, 0, 1]),
        ("maximum", u32::MAX, [0xFF; 4]),
    ] {
        assert_eq!(
            CmsgRemoveGlyph::try_new(slot)
                .unwrap()
                .encode_body()
                .unwrap(),
            expected,
            "{label}"
        );
        assert_eq!(
            CmsgRemoveGlyph::decode_body(&expected).unwrap().slot(),
            slot,
            "{label}"
        );
        boundaries(&expected, CmsgRemoveGlyph::decode_body);
    }
}

#[test]
fn assigned_requests_have_client_direction_distinct_opcodes_and_frame_boundaries() {
    let cases = [
        (
            CmsgQuestlogRemoveQuest::OPCODE,
            0x0194,
            [0x00, 0x05, 0x94, 0x01, 0, 0].as_slice(),
            fixture(include_str!("fixtures/spec_020/quest-remove.hex")).unwrap(),
        ),
        (
            CmsgAuctionRemoveItem::OPCODE,
            0x0257,
            [0x00, 0x10, 0x57, 0x02, 0, 0].as_slice(),
            fixture(include_str!("fixtures/spec_020/auction-remove.hex")).unwrap(),
        ),
        (
            CmsgSetActiveMover::OPCODE,
            0x026A,
            [0x00, 0x0C, 0x6A, 0x02, 0, 0].as_slice(),
            fixture(include_str!("fixtures/spec_020/active-mover.hex")).unwrap(),
        ),
        (
            CmsgRemoveGlyph::OPCODE,
            0x048A,
            [0x00, 0x08, 0x8A, 0x04, 0, 0].as_slice(),
            fixture(include_str!("fixtures/spec_020/glyph-remove.hex")).unwrap(),
        ),
    ];
    for (opcode, expected_opcode, header, body) in cases {
        assert_eq!(opcode, u32::from(expected_opcode));
        let info = resolve_client_opcode(ClientOpcode::new(opcode)).unwrap();
        assert_eq!(info.codec_status(), CodecStatus::Implemented);
        assert!(matches!(
            resolve_server_opcode(ServerOpcode::new(expected_opcode)),
            Err(OpcodeError::WrongDirection { .. })
        ));
        let frame = PreparedClientFrame::new(ClientOpcode::new(opcode), &body).unwrap();
        let expected = [header, body.as_slice()].concat();
        assert_eq!(frame.as_bytes(), expected);
        let decoded = decode_client_frame(&expected).unwrap();
        assert_eq!(decoded.body(), body);
        assert_eq!(decoded.opcode().value(), opcode);
    }
}

proptest! {
    #[test]
    fn arbitrary_inputs_use_checked_fixed_boundaries(bytes in collection::vec(proptest::num::u8::ANY, 0..100)) {
        prop_assert_eq!(CmsgQuestlogRemoveQuest::decode_body(&bytes).is_ok(), bytes.len() == 1);
        prop_assert_eq!(CmsgAuctionRemoveItem::decode_body(&bytes).is_ok(), bytes.len() == 12);
        prop_assert_eq!(CmsgSetActiveMover::decode_body(&bytes).is_ok(), bytes.len() == 8);
        prop_assert_eq!(CmsgRemoveGlyph::decode_body(&bytes).is_ok(), bytes.len() == 4);
    }

    #[test]
    fn structured_raw_scalars_keep_widths_and_independent_order(guid in proptest::num::u64::ANY, id in proptest::num::u32::ANY, slot in proptest::num::u8::ANY) {
        let auction = CmsgAuctionRemoveItem::try_new(Guid::new(guid), id).unwrap();
        let expected = [guid.to_le_bytes().as_slice(), id.to_le_bytes().as_slice()].concat();
        prop_assert_eq!(&auction.encode_body().unwrap(), &expected);
        let read = CmsgAuctionRemoveItem::decode_body(&expected).unwrap();
        prop_assert_eq!(read.auctioneer().value(), guid);
        prop_assert_eq!(read.auction_id(), id);
        let mover = CmsgSetActiveMover::try_new(Guid::new(guid)).unwrap();
        prop_assert_eq!(mover.encode_body().unwrap(), guid.to_le_bytes());
        let glyph = CmsgRemoveGlyph::try_new(id).unwrap();
        prop_assert_eq!(glyph.encode_body().unwrap(), id.to_le_bytes());
        let quest = CmsgQuestlogRemoveQuest::try_new(slot).unwrap();
        prop_assert_eq!(quest.encode_body().unwrap(), [slot]);
    }
}
