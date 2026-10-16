//! Independent build-12340 taxi/mount fixtures and public boundary regressions.

use std::error::Error;
use std::fmt::Debug;

use proptest::{collection, proptest};
use wrath_protocol::types::Guid;
use wrath_protocol::world::framing::{
    PreparedClientFrame, PreparedServerFrame, decode_client_frame, decode_server_frame,
};
use wrath_protocol::world::messages::taxi::{
    ActivateTaxiReply, CmsgActivatetaxiexpress, CmsgCancelMountAura, CmsgEnabletaxi,
    CmsgMountspecialAnim, CmsgSetTaxiBenchmarkMode, CmsgTaxinodeStatusQuery,
    CmsgTaxiqueryavailablenodes, DismountResult, MountResult, SmsgActivatetaxireply, SmsgDismount,
    SmsgDismountresult, SmsgMountresult, SmsgMountspecialAnim, SmsgNewTaxiPath, SmsgShowtaxinodes,
    SmsgTaxinodeStatus, TaxiActivation, TaxiError, TaxiMenu, TaxiNodeMask, TaxiPath,
};
use wrath_protocol::world::opcode::{
    ClientOpcode, CodecStatus, EvidenceStatus, ServerOpcode, opcode_info, resolve_client_opcode,
    resolve_server_opcode,
};

type TestResult = Result<(), Box<dyn Error>>;
type Codec<T> = (
    fn(&[u8]) -> Result<T, TaxiError>,
    fn(&T) -> Result<Vec<u8>, TaxiError>,
    fn(&T) -> Result<usize, TaxiError>,
);

fn fixture(id: &str) -> Result<Vec<u8>, Box<dyn Error>> {
    let (_, value) = include_str!("fixtures/spec_023/bodies.tsv")
        .lines()
        .filter_map(|line| line.split_once('|'))
        .find(|(name, _)| *name == id)
        .ok_or("missing independent fixture")?;
    value
        .split_whitespace()
        .map(|word| u8::from_str_radix(word, 16).map_err(Into::into))
        .collect()
}
fn check<T: Debug + Eq>(
    id: &str,
    opcode: u16,
    client: bool,
    value: T,
    codec: Codec<T>,
) -> TestResult {
    let bytes = fixture(id)?;
    let (decode, encode, length) = codec;
    assert_eq!(decode(&bytes)?, value, "{id} READ");
    assert_eq!(encode(&value)?, bytes, "{id} WRITE");
    assert_eq!(length(&value)?, bytes.len(), "{id} LENGTH");
    for end in 0..bytes.len() {
        assert!(
            decode(bytes.get(..end).ok_or("prefix")?).is_err(),
            "{id} PREFIX {end}"
        );
    }
    let mut tail = bytes.clone();
    tail.push(0xee);
    assert!(decode(&tail).is_err(), "{id} TRAIL");
    assert_eq!(decode(&bytes)?, value, "{id} AFTER FAILURE");
    if client {
        resolve_client_opcode(ClientOpcode::new(u32::from(opcode)))?;
        assert!(resolve_server_opcode(ServerOpcode::new(opcode)).is_err());
        let frame = PreparedClientFrame::new(ClientOpcode::new(u32::from(opcode)), &bytes)?;
        assert_eq!(
            frame.as_bytes().len(),
            bytes.len().checked_add(6).ok_or("length")?
        );
        assert_eq!(decode_client_frame(frame.as_bytes())?.body(), bytes);
    } else {
        resolve_server_opcode(ServerOpcode::new(opcode))?;
        assert!(resolve_client_opcode(ClientOpcode::new(u32::from(opcode))).is_err());
        let frame = PreparedServerFrame::new(ServerOpcode::new(opcode), &bytes)?;
        assert_eq!(
            frame.as_bytes().len(),
            bytes.len().checked_add(4).ok_or("length")?
        );
        assert_eq!(decode_server_frame(frame.as_bytes())?.body(), bytes);
    }
    drop(value);
    Ok(())
}
const GUID: Guid = Guid::new(0x8877_6655_4433_2211);

#[test]
fn queries_are_full_guid_with_distinct_opcodes() -> TestResult {
    check(
        "S023-01AA-CS-FULL",
        0x1aa,
        true,
        CmsgTaxinodeStatusQuery::new(GUID),
        (
            CmsgTaxinodeStatusQuery::decode_body,
            CmsgTaxinodeStatusQuery::encode_body,
            CmsgTaxinodeStatusQuery::encoded_body_len,
        ),
    )?;
    check(
        "S023-01AC-CS-FULL",
        0x1ac,
        true,
        CmsgTaxiqueryavailablenodes::new(GUID),
        (
            CmsgTaxiqueryavailablenodes::decode_body,
            CmsgTaxiqueryavailablenodes::encode_body,
            CmsgTaxiqueryavailablenodes::encoded_body_len,
        ),
    )?;
    check(
        "S023-0493-CS-FULL",
        0x493,
        true,
        CmsgEnabletaxi::new(GUID),
        (
            CmsgEnabletaxi::decode_body,
            CmsgEnabletaxi::encode_body,
            CmsgEnabletaxi::encoded_body_len,
        ),
    )?;
    assert_eq!(
        CmsgTaxinodeStatusQuery::decode_body(&fixture("S023-01AA-CS-FULL")?)?.guid(),
        GUID
    );
    assert_eq!(CmsgTaxiqueryavailablenodes::new(GUID).guid(), GUID);
    assert_eq!(CmsgEnabletaxi::new(GUID).guid(), GUID);
    Ok(())
}

#[test]
fn single_hop_and_express_have_distinct_counts_no_old_total_cost() -> TestResult {
    let single = TaxiActivation::new(GUID, 257, 0x0102_0304);
    assert_eq!(
        (
            single.guid(),
            single.source_node(),
            single.destination_node()
        ),
        (GUID, 257, 0x0102_0304)
    );
    check(
        "S023-01AD-CS-SINGLE",
        0x1ad,
        true,
        single,
        (
            TaxiActivation::decode_body,
            TaxiActivation::encode_body,
            TaxiActivation::encoded_body_len,
        ),
    )?;
    for (id, nodes) in [
        ("S023-0312-CS-THREE", vec![1, 257, 0x0102_0304]),
        ("S023-0312-CS-ZERO", vec![]),
    ] {
        let value = CmsgActivatetaxiexpress::new(GUID, TaxiPath::try_new(nodes.clone())?);
        assert_eq!(value.guid(), GUID);
        assert_eq!(value.path().nodes(), nodes);
        check(
            id,
            0x312,
            true,
            value,
            (
                CmsgActivatetaxiexpress::decode_body,
                CmsgActivatetaxiexpress::encode_body,
                CmsgActivatetaxiexpress::encoded_body_len,
            ),
        )?;
    }
    for count in [1_u32, 4, 0x8000_0000, u32::MAX] {
        let mut bytes = fixture("S023-0312-CS-ZERO")?;
        bytes[8..12].copy_from_slice(&count.to_le_bytes());
        assert!(
            matches!(CmsgActivatetaxiexpress::decode_body(&bytes), Err(TaxiError::NodeCount { count: raw, remaining: 0 }) if raw == count)
        );
    }
    let mut bytes = fixture("S023-0312-CS-THREE")?;
    bytes[8..12].copy_from_slice(&2_u32.to_le_bytes());
    assert!(CmsgActivatetaxiexpress::decode_body(&bytes).is_err());
    // No reference 10240-byte application cap.
    let large =
        CmsgActivatetaxiexpress::new(Guid::new(0), TaxiPath::try_new(vec![u32::MAX; 3000])?);
    assert_eq!(large.encoded_body_len()?, 12012);
    assert_eq!(
        CmsgActivatetaxiexpress::decode_body(&large.encode_body()?)?,
        large
    );
    Ok(())
}

fn mask() -> TaxiNodeMask {
    TaxiNodeMask::new([
        1,
        0x8000_0000,
        0,
        0,
        0,
        0,
        0,
        0x0102_0304,
        0,
        0,
        0,
        0,
        0,
        0x8000_0001,
    ])
}
#[test]
fn show_nodes_native_zero_branch_still_has_fixed_fourteen_word_mask_regression() -> TestResult {
    for (id, display, menu, length) in [
        ("S023-01A9-SC-ZERO", 0, None, 60),
        (
            "S023-01A9-SC-MENU",
            0x8000_0002,
            Some(TaxiMenu::new(GUID, 0x0102_0304)),
            72,
        ),
    ] {
        let value = SmsgShowtaxinodes::try_new(display, menu, mask())?;
        assert_eq!(value.display(), display);
        assert_eq!(value.menu(), menu);
        assert_eq!(value.mask(), &mask());
        assert_eq!(value.encoded_body_len()?, length);
        check(
            id,
            0x1a9,
            false,
            value,
            (
                SmsgShowtaxinodes::decode_body,
                SmsgShowtaxinodes::encode_body,
                SmsgShowtaxinodes::encoded_body_len,
            ),
        )?;
    }
    assert!(matches!(
        SmsgShowtaxinodes::try_new(0, Some(TaxiMenu::new(GUID, 0)), mask()),
        Err(TaxiError::MenuPresence {
            display: 0,
            menu_present: true
        })
    ));
    assert!(matches!(
        SmsgShowtaxinodes::try_new(u32::MAX, None, mask()),
        Err(TaxiError::MenuPresence {
            display: u32::MAX,
            menu_present: false
        })
    ));
    for words in [[0; 14], [u32::MAX; 14]] {
        let value = SmsgShowtaxinodes::try_new(
            1,
            Some(TaxiMenu::new(Guid::new(0), u32::MAX)),
            TaxiNodeMask::new(words),
        )?;
        assert_eq!(
            SmsgShowtaxinodes::decode_body(&value.encode_body()?)?
                .mask()
                .words(),
            &words
        );
    }
    Ok(())
}

#[test]
fn result_words_no_selected_tails_and_native_dismountresult_admission_regression() -> TestResult {
    check(
        "S023-016E-SC-RAW",
        0x16e,
        false,
        SmsgMountresult::new(MountResult::from_raw(0x8122_3344)),
        (
            SmsgMountresult::decode_body,
            SmsgMountresult::encode_body,
            SmsgMountresult::encoded_body_len,
        ),
    )?;
    check(
        "S023-016F-SC-RAW",
        0x16f,
        false,
        SmsgDismountresult::new(DismountResult::from_raw(0x9566_7788)),
        (
            SmsgDismountresult::decode_body,
            SmsgDismountresult::encode_body,
            SmsgDismountresult::encoded_body_len,
        ),
    )?;
    check(
        "S023-01AE-SC-RAW",
        0x1ae,
        false,
        SmsgActivatetaxireply::new(ActivateTaxiReply::from_raw(0x8102_0304)),
        (
            SmsgActivatetaxireply::decode_body,
            SmsgActivatetaxireply::encode_body,
            SmsgActivatetaxireply::encoded_body_len,
        ),
    )?;
    for raw in (0..=12).chain([13, 257, 0x8000_0000, u32::MAX]) {
        let bytes = raw.to_le_bytes();
        assert_eq!(SmsgMountresult::decode_body(&bytes)?.result().raw(), raw);
        assert_eq!(SmsgDismountresult::decode_body(&bytes)?.result().raw(), raw);
        assert_eq!(
            SmsgActivatetaxireply::decode_body(&bytes)?.reply().raw(),
            raw
        );
        assert_eq!(
            SmsgMountresult::new(MountResult::from_raw(raw)).encode_body()?,
            bytes
        );
        assert_eq!(
            SmsgDismountresult::new(DismountResult::from_raw(raw)).encode_body()?,
            bytes
        );
        assert_eq!(
            SmsgActivatetaxireply::new(ActivateTaxiReply::from_raw(raw)).encode_body()?,
            bytes
        );
    }
    Ok(())
}

#[test]
fn status_and_benchmark_preserve_all_noncanonical_octets() -> TestResult {
    check(
        "S023-01AB-SC-RAW",
        0x1ab,
        false,
        SmsgTaxinodeStatus::new(GUID, 0xfe),
        (
            SmsgTaxinodeStatus::decode_body,
            SmsgTaxinodeStatus::encode_body,
            SmsgTaxinodeStatus::encoded_body_len,
        ),
    )?;
    check(
        "S023-0389-CS-RAW",
        0x389,
        true,
        CmsgSetTaxiBenchmarkMode::new(0xfe),
        (
            CmsgSetTaxiBenchmarkMode::decode_body,
            CmsgSetTaxiBenchmarkMode::encode_body,
            CmsgSetTaxiBenchmarkMode::encoded_body_len,
        ),
    )?;
    for raw in 0..=u8::MAX {
        let mut bytes = fixture("S023-0172-SC-FULL")?;
        bytes.push(raw);
        let decoded = SmsgTaxinodeStatus::decode_body(&bytes)?;
        assert_eq!((decoded.guid(), decoded.known()), (GUID, raw));
        assert_eq!(SmsgTaxinodeStatus::new(GUID, raw).encode_body()?, bytes);
        assert_eq!(CmsgSetTaxiBenchmarkMode::decode_body(&[raw])?.mode(), raw);
        assert_eq!(CmsgSetTaxiBenchmarkMode::new(raw).encode_body()?, [raw]);
    }
    Ok(())
}

#[test]
fn mount_empty_requests_are_not_guid_notifications() -> TestResult {
    check(
        "S023-0171-CS-EMPTY",
        0x171,
        true,
        CmsgMountspecialAnim::new(),
        (
            CmsgMountspecialAnim::decode_body,
            CmsgMountspecialAnim::encode_body,
            CmsgMountspecialAnim::encoded_body_len,
        ),
    )?;
    check(
        "S023-0375-CS-EMPTY",
        0x375,
        true,
        CmsgCancelMountAura::new(),
        (
            CmsgCancelMountAura::decode_body,
            CmsgCancelMountAura::encode_body,
            CmsgCancelMountAura::encoded_body_len,
        ),
    )?;
    check(
        "S023-01AF-SC-EMPTY",
        0x1af,
        false,
        SmsgNewTaxiPath::new(),
        (
            SmsgNewTaxiPath::decode_body,
            SmsgNewTaxiPath::encode_body,
            SmsgNewTaxiPath::encoded_body_len,
        ),
    )?;
    check(
        "S023-0172-SC-FULL",
        0x172,
        false,
        SmsgMountspecialAnim::new(GUID),
        (
            SmsgMountspecialAnim::decode_body,
            SmsgMountspecialAnim::encode_body,
            SmsgMountspecialAnim::encoded_body_len,
        ),
    )?;
    assert_eq!(
        SmsgMountspecialAnim::decode_body(&fixture("S023-0172-SC-FULL")?)?.guid(),
        GUID
    );
    Ok(())
}

#[test]
fn dismount_packed_guid_zero_full_noncanonical_and_all_masks() -> TestResult {
    for (id, guid) in [
        ("S023-03AC-SC-SPARSE", Guid::new(0x8800_0000_0033_0011)),
        ("S023-03AC-SC-ZERO", Guid::new(0)),
        ("S023-03AC-SC-FULL", GUID),
    ] {
        check(
            id,
            0x3ac,
            false,
            SmsgDismount::new(guid),
            (
                SmsgDismount::decode_body,
                SmsgDismount::encode_body,
                SmsgDismount::encoded_body_len,
            ),
        )?;
    }
    let value = SmsgDismount::decode_body(&[0x81, 0, 0x88])?;
    assert_eq!(value.guid(), Guid::new(0x8800_0000_0000_0000));
    assert_eq!(value.encode_body()?, [0x80, 0x88]);
    assert_eq!(value.encoded_body_len()?, 2);
    for bits in 0..=u8::MAX {
        let mut bytes = vec![bits];
        bytes.extend(std::iter::repeat_n(0, usize::try_from(bits.count_ones())?));
        assert_eq!(SmsgDismount::decode_body(&bytes)?.guid(), Guid::new(0));
        for end in 0..bytes.len() {
            assert!(SmsgDismount::decode_body(&bytes[..end]).is_err());
        }
    }
    Ok(())
}

#[test]
fn taxi_catalog_statuses_keep_five_exclusions_visible() {
    for opcode in [0x1a6, 0x1a7, 0x1a8, 0x241, 0x242] {
        let info = opcode_info(opcode).expect("catalog slot");
        assert_eq!(info.evidence_status(), EvidenceStatus::ReviewedCatalogOnly);
        assert_eq!(info.codec_status(), CodecStatus::Unimplemented);
    }
    for opcode in [
        0x16e, 0x16f, 0x171, 0x172, 0x1a9, 0x1aa, 0x1ab, 0x1ac, 0x1ad, 0x1ae, 0x1af, 0x312, 0x375,
        0x389, 0x3ac, 0x493,
    ] {
        assert_eq!(
            opcode_info(opcode).expect("catalog slot").codec_status(),
            CodecStatus::Implemented
        );
    }
    assert_eq!(CmsgTaxinodeStatusQuery::OPCODE, 0x1aa);
    assert_eq!(CmsgTaxiqueryavailablenodes::OPCODE, 0x1ac);
    assert_eq!(CmsgEnabletaxi::OPCODE, 0x493);
    assert_eq!(TaxiActivation::OPCODE, 0x1ad);
    assert_eq!(CmsgActivatetaxiexpress::OPCODE, 0x312);
    assert_eq!(SmsgMountresult::OPCODE, 0x16e);
    assert_eq!(SmsgDismountresult::OPCODE, 0x16f);
    assert_eq!(SmsgActivatetaxireply::OPCODE, 0x1ae);
    assert_eq!(SmsgShowtaxinodes::OPCODE, 0x1a9);
    assert_eq!(SmsgTaxinodeStatus::OPCODE, 0x1ab);
    assert_eq!(CmsgSetTaxiBenchmarkMode::OPCODE, 0x389);
    assert_eq!(CmsgMountspecialAnim::OPCODE, 0x171);
    assert_eq!(CmsgCancelMountAura::OPCODE, 0x375);
    assert_eq!(SmsgNewTaxiPath::OPCODE, 0x1af);
    assert_eq!(SmsgMountspecialAnim::OPCODE, 0x172);
    assert_eq!(SmsgDismount::OPCODE, 0x3ac);
}

proptest! {
    #[test]
    fn arbitrary_bodies_use_all_production_decoders(bytes in collection::vec(proptest::num::u8::ANY, 0..200)) {
        let _query = CmsgTaxinodeStatusQuery::decode_body(&bytes);
        let _available = CmsgTaxiqueryavailablenodes::decode_body(&bytes);
        let _enable = CmsgEnabletaxi::decode_body(&bytes);
        let _benchmark = CmsgSetTaxiBenchmarkMode::decode_body(&bytes);
        let _activation = TaxiActivation::decode_body(&bytes);
        let _cancel = CmsgCancelMountAura::decode_body(&bytes);
        let _special_request = CmsgMountspecialAnim::decode_body(&bytes);
        let _new_path = SmsgNewTaxiPath::decode_body(&bytes);
        let _special = SmsgMountspecialAnim::decode_body(&bytes);
        let _dismount = SmsgDismount::decode_body(&bytes);
        let _mount_result = SmsgMountresult::decode_body(&bytes);
        let _dismount_result = SmsgDismountresult::decode_body(&bytes);
        let _reply = SmsgActivatetaxireply::decode_body(&bytes);
        let _status = SmsgTaxinodeStatus::decode_body(&bytes);
        if let Ok(value) = SmsgShowtaxinodes::decode_body(&bytes) {
            assert_eq!(value.encode_body().expect("encode"), bytes);
        }
        if let Ok(value) = CmsgActivatetaxiexpress::decode_body(&bytes) {
            assert_eq!(value.encode_body().expect("encode"), bytes);
        }
    }
    #[test]
    fn structured_paths_masks_and_raw_scalars(guid in proptest::num::u64::ANY, nodes in collection::vec(proptest::num::u32::ANY, 0..100), words in proptest::array::uniform14(proptest::num::u32::ANY), display in proptest::num::u32::ANY, octet in proptest::num::u8::ANY) {
        let guid = Guid::new(guid);
        let path = CmsgActivatetaxiexpress::new(guid, TaxiPath::try_new(nodes).expect("valid path"));
        let bytes = path.encode_body().expect("encode");
        assert_eq!(path.encoded_body_len().expect("length"), bytes.len());
        assert_eq!(CmsgActivatetaxiexpress::decode_body(&bytes).expect("decode"), path);
        let menu = (display != 0).then_some(TaxiMenu::new(guid, u32::MAX));
        let value = SmsgShowtaxinodes::try_new(display, menu, TaxiNodeMask::new(words)).expect("valid selector");
        let bytes = value.encode_body().expect("encode");
        assert_eq!(value.encoded_body_len().expect("length"), bytes.len());
        assert_eq!(SmsgShowtaxinodes::decode_body(&bytes).expect("decode"), value);
        let status = SmsgTaxinodeStatus::new(guid, octet);
        assert_eq!(SmsgTaxinodeStatus::decode_body(&status.encode_body().expect("encode")).expect("decode"), status);
        let packed = SmsgDismount::new(guid);
        assert_eq!(SmsgDismount::decode_body(&packed.encode_body().expect("encode")).expect("decode"), packed);
    }
}
