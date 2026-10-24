//! SPEC-054 independent achievement bodies, sentinel streams, and bounds.

use std::fmt::Debug;

use proptest::collection;
use proptest::prelude::any;
use proptest::{prop_assert_eq, proptest};
use wrath_protocol::codec::ReadError;
use wrath_protocol::types::{Guid, PackedCalendarTime, WireCString};
use wrath_protocol::world::messages::achievement::{
    AchievementData, AchievementError, AchievementId, AchievementRecord,
    AchievementStreamTerminator, CmsgQueryInspectAchievements, CriteriaId, CriteriaProgress,
    SERVER_FIRST_NAME_MAXIMUM_BYTES, SmsgAchievementDeleted, SmsgAchievementEarned,
    SmsgAllAchievementData, SmsgCriteriaDeleted, SmsgCriteriaUpdate,
    SmsgRespondInspectAchievements, SmsgServerFirstAchievement,
};
use wrath_protocol::world::opcode::{
    ClientOpcode, CodecStatus, OpcodeInfo, ServerOpcode, opcode_info, resolve_client_opcode,
    resolve_server_opcode,
};

#[expect(
    clippy::unwrap_used,
    reason = "checked-in fixture files contain valid hexadecimal octets"
)]
#[expect(
    clippy::panic,
    reason = "unknown fixture ID is a test-definition failure"
)]
fn fixture(name: &str) -> Vec<u8> {
    let hex = match name {
        "S054-0468-SC-EARNED-RAW" => {
            include_str!("fixtures/spec_054/S054-0468-SC-EARNED-RAW.hex")
        }
        "S054-046A-SC-CRITERIA-RAW" => {
            include_str!("fixtures/spec_054/S054-046A-SC-CRITERIA-RAW.hex")
        }
        "S054-046B-CS-QUERY-INSPECT" => {
            include_str!("fixtures/spec_054/S054-046B-CS-QUERY-INSPECT.hex")
        }
        "S054-047D-SC-ALL-EMPTY" => {
            include_str!("fixtures/spec_054/S054-047D-SC-ALL-EMPTY.hex")
        }
        "S054-047D-SC-ALL-ONE-ZERO-COUNTER" => {
            include_str!("fixtures/spec_054/S054-047D-SC-ALL-ONE-ZERO-COUNTER.hex")
        }
        "S054-047D-SC-ALL-MULTIPLE-RAW" => {
            include_str!("fixtures/spec_054/S054-047D-SC-ALL-MULTIPLE-RAW.hex")
        }
        "S054-046C-SC-INSPECT-ONE-RAW" => {
            include_str!("fixtures/spec_054/S054-046C-SC-INSPECT-ONE-RAW.hex")
        }
        "S054-0498-SC-SERVER-FIRST-LINK-ZERO" => {
            include_str!("fixtures/spec_054/S054-0498-SC-SERVER-FIRST-LINK-ZERO.hex")
        }
        "S054-0498-SC-SERVER-FIRST-LINK-ONE" => {
            include_str!("fixtures/spec_054/S054-0498-SC-SERVER-FIRST-LINK-ONE.hex")
        }
        "S054-0498-SC-SERVER-FIRST-U32-LINK" => {
            include_str!("fixtures/spec_054/S054-0498-SC-SERVER-FIRST-U32-LINK.hex")
        }
        "S054-0498-SC-SERVER-FIRST-MAXIMUM-NAME" => {
            include_str!("fixtures/spec_054/S054-0498-SC-SERVER-FIRST-MAXIMUM-NAME.hex")
        }
        "S054-049E-SC-CRITERIA-DELETED-RAW" => {
            include_str!("fixtures/spec_054/S054-049E-SC-CRITERIA-DELETED-RAW.hex")
        }
        "S054-049F-SC-ACHIEVEMENT-DELETED-RAW" => {
            include_str!("fixtures/spec_054/S054-049F-SC-ACHIEVEMENT-DELETED-RAW.hex")
        }
        "S054-BAD-ALL-MISSING-COMPLETED-TERMINATOR" => {
            include_str!("fixtures/spec_054/S054-BAD-ALL-MISSING-COMPLETED-TERMINATOR.hex")
        }
        "S054-BAD-ALL-MISSING-PROGRESS-TERMINATOR" => {
            include_str!("fixtures/spec_054/S054-BAD-ALL-MISSING-PROGRESS-TERMINATOR.hex")
        }
        "S054-BAD-ALL-MISPLACED-COMPLETED-TERMINATOR" => {
            include_str!("fixtures/spec_054/S054-BAD-ALL-MISPLACED-COMPLETED-TERMINATOR.hex")
        }
        "S054-BAD-ALL-TRUNCATED-PROGRESS-COUNTER-MINIMUM" => {
            include_str!("fixtures/spec_054/S054-BAD-ALL-TRUNCATED-PROGRESS-COUNTER-MINIMUM.hex")
        }
        "S054-BAD-ALL-TRUNCATED-PROGRESS-TIMING-MINIMUM" => {
            include_str!("fixtures/spec_054/S054-BAD-ALL-TRUNCATED-PROGRESS-TIMING-MINIMUM.hex")
        }
        "S054-BAD-ALL-TRAILING-AFTER-TERMINATORS" => {
            include_str!("fixtures/spec_054/S054-BAD-ALL-TRAILING-AFTER-TERMINATORS.hex")
        }
        "S054-BAD-0498-SERVER-FIRST-NAME-96-BYTES" => {
            include_str!("fixtures/spec_054/S054-BAD-0498-SERVER-FIRST-NAME-96-BYTES.hex")
        }
        _ => panic!("unknown fixture {name}"),
    };
    hex.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).unwrap())
        .collect()
}

#[expect(
    clippy::expect_used,
    reason = "accepted fixture literals are independently reviewed valid layouts"
)]
fn verify<T, D, E, L>(fixture_id: &str, decode: D, encode: E, encoded_len: L)
where
    T: Debug,
    D: Fn(&[u8]) -> Result<T, AchievementError>,
    E: Fn(&T) -> Result<Vec<u8>, AchievementError>,
    L: Fn(&T) -> Result<usize, AchievementError>,
{
    let body = fixture(fixture_id);
    let decoded = decode(&body).expect("independent fixture matches reviewed native layout");
    assert_eq!(
        encoded_len(&decoded).expect("encoded size is representable"),
        body.len(),
        "encoded body length for {fixture_id}"
    );
    assert_eq!(
        encode(&decoded).expect("decoded message encodes"),
        body,
        "encoded bytes match independent fixture {fixture_id}"
    );

    for end in 0..body.len() {
        let prefix = body.get(..end).expect("prefix end is within fixture");
        assert!(
            decode(prefix).is_err(),
            "truncated {fixture_id} prefix of {end} bytes unexpectedly decoded"
        );
    }
    let mut trailing = body;
    trailing.extend_from_slice(&[0xEE]);
    assert!(
        decode(&trailing).is_err(),
        "complete-body decoder accepted suffix for {fixture_id}"
    );
}

#[test]
fn every_admitted_direction_matches_independent_bytes_and_length() {
    verify::<SmsgAchievementEarned, _, _, _>(
        "S054-0468-SC-EARNED-RAW",
        SmsgAchievementEarned::decode_body,
        SmsgAchievementEarned::encode_body,
        SmsgAchievementEarned::encoded_body_len,
    );
    verify::<SmsgCriteriaUpdate, _, _, _>(
        "S054-046A-SC-CRITERIA-RAW",
        SmsgCriteriaUpdate::decode_body,
        SmsgCriteriaUpdate::encode_body,
        SmsgCriteriaUpdate::encoded_body_len,
    );
    verify::<CmsgQueryInspectAchievements, _, _, _>(
        "S054-046B-CS-QUERY-INSPECT",
        CmsgQueryInspectAchievements::decode_body,
        CmsgQueryInspectAchievements::encode_body,
        CmsgQueryInspectAchievements::encoded_body_len,
    );
    verify::<SmsgAllAchievementData, _, _, _>(
        "S054-047D-SC-ALL-EMPTY",
        SmsgAllAchievementData::decode_body,
        SmsgAllAchievementData::encode_body,
        SmsgAllAchievementData::encoded_body_len,
    );
    verify::<SmsgAllAchievementData, _, _, _>(
        "S054-047D-SC-ALL-ONE-ZERO-COUNTER",
        SmsgAllAchievementData::decode_body,
        SmsgAllAchievementData::encode_body,
        SmsgAllAchievementData::encoded_body_len,
    );
    verify::<SmsgAllAchievementData, _, _, _>(
        "S054-047D-SC-ALL-MULTIPLE-RAW",
        SmsgAllAchievementData::decode_body,
        SmsgAllAchievementData::encode_body,
        SmsgAllAchievementData::encoded_body_len,
    );
    verify::<SmsgRespondInspectAchievements, _, _, _>(
        "S054-046C-SC-INSPECT-ONE-RAW",
        SmsgRespondInspectAchievements::decode_body,
        SmsgRespondInspectAchievements::encode_body,
        SmsgRespondInspectAchievements::encoded_body_len,
    );
    verify::<SmsgServerFirstAchievement, _, _, _>(
        "S054-0498-SC-SERVER-FIRST-LINK-ZERO",
        SmsgServerFirstAchievement::decode_body,
        SmsgServerFirstAchievement::encode_body,
        SmsgServerFirstAchievement::encoded_body_len,
    );
    verify::<SmsgServerFirstAchievement, _, _, _>(
        "S054-0498-SC-SERVER-FIRST-LINK-ONE",
        SmsgServerFirstAchievement::decode_body,
        SmsgServerFirstAchievement::encode_body,
        SmsgServerFirstAchievement::encoded_body_len,
    );
    verify::<SmsgServerFirstAchievement, _, _, _>(
        "S054-0498-SC-SERVER-FIRST-U32-LINK",
        SmsgServerFirstAchievement::decode_body,
        SmsgServerFirstAchievement::encode_body,
        SmsgServerFirstAchievement::encoded_body_len,
    );
    verify::<SmsgServerFirstAchievement, _, _, _>(
        "S054-0498-SC-SERVER-FIRST-MAXIMUM-NAME",
        SmsgServerFirstAchievement::decode_body,
        SmsgServerFirstAchievement::encode_body,
        SmsgServerFirstAchievement::encoded_body_len,
    );
    verify::<SmsgCriteriaDeleted, _, _, _>(
        "S054-049E-SC-CRITERIA-DELETED-RAW",
        SmsgCriteriaDeleted::decode_body,
        SmsgCriteriaDeleted::encode_body,
        SmsgCriteriaDeleted::encoded_body_len,
    );
    verify::<SmsgAchievementDeleted, _, _, _>(
        "S054-049F-SC-ACHIEVEMENT-DELETED-RAW",
        SmsgAchievementDeleted::decode_body,
        SmsgAchievementDeleted::encode_body,
        SmsgAchievementDeleted::encoded_body_len,
    );
}

#[test]
fn opcode_width_direction_and_reviewed_catalog_only_status_are_retained() {
    assert_eq!(CmsgQueryInspectAchievements::OPCODE, 0x046B_u32);
    assert_eq!(SmsgAchievementEarned::OPCODE, 0x0468_u16);
    assert_eq!(SmsgCriteriaUpdate::OPCODE, 0x046A_u16);
    assert_eq!(SmsgRespondInspectAchievements::OPCODE, 0x046C_u16);
    assert_eq!(SmsgAllAchievementData::OPCODE, 0x047D_u16);
    assert_eq!(SmsgServerFirstAchievement::OPCODE, 0x0498_u16);
    assert_eq!(SmsgCriteriaDeleted::OPCODE, 0x049E_u16);
    assert_eq!(SmsgAchievementDeleted::OPCODE, 0x049F_u16);
    assert!(resolve_client_opcode(ClientOpcode::new(CmsgQueryInspectAchievements::OPCODE)).is_ok());

    for opcode in [
        SmsgAchievementEarned::OPCODE,
        SmsgCriteriaUpdate::OPCODE,
        SmsgRespondInspectAchievements::OPCODE,
        SmsgAllAchievementData::OPCODE,
        SmsgServerFirstAchievement::OPCODE,
        SmsgCriteriaDeleted::OPCODE,
        SmsgAchievementDeleted::OPCODE,
    ] {
        let info = resolve_server_opcode(ServerOpcode::new(opcode))
            .expect("reviewed server-to-client opcode resolves");
        assert_eq!(info.codec_status(), CodecStatus::Implemented);
    }

    assert_eq!(
        opcode_info(0x04A2).map(OpcodeInfo::codec_status),
        Some(CodecStatus::Unimplemented),
        "reviewed catalog-only row has metadata but no codec"
    );
    assert!(resolve_client_opcode(ClientOpcode::new(0x04A2)).is_err());
    assert!(resolve_server_opcode(ServerOpcode::new(0x046B)).is_err());
}

#[test]
fn achievement_data_preserves_order_zero_counter_and_exact_signed_terminators() {
    let one = fixture("S054-047D-SC-ALL-ONE-ZERO-COUNTER");
    let decoded_one = SmsgAllAchievementData::decode_body(&one)
        .expect("zero-valued counter is record payload, not stream end");
    let completed = decoded_one.data.completed();
    assert_eq!(completed.len(), 1);
    assert_eq!(
        completed.first().map(|record| record.id.value()),
        Some(0x1020_3040)
    );
    assert_eq!(
        completed.first().map(|record| record.completed_at.bits()),
        Some(0xFFEE_DDCC)
    );
    let progress = decoded_one.data.in_progress();
    assert_eq!(progress.len(), 1);
    assert_eq!(progress.first().map(|record| record.id.value()), Some(0));
    assert_eq!(
        progress.first().map(|record| record.counter),
        Some(Guid::new(0))
    );
    assert_eq!(
        progress.first().map(|record| record.player),
        Some(Guid::new(0x1122_3300))
    );
    assert_eq!(
        progress.first().map(|record| record.flags),
        Some(0xA5A5_A5A5)
    );

    let multiple = fixture("S054-047D-SC-ALL-MULTIPLE-RAW");
    let decoded_multiple = SmsgAllAchievementData::decode_body(&multiple)
        .expect("multiple ordered records and noncanonical negative marker are valid");
    assert_eq!(decoded_multiple.data.completed().len(), 2);
    assert_eq!(decoded_multiple.data.in_progress().len(), 2);
    assert_eq!(
        decoded_multiple.data.completed_terminator().bits(),
        0x8000_0000,
        "native signed-negative check accepts and preserves exact marker"
    );
    assert_eq!(decoded_multiple.data.progress_terminator().bits(), u32::MAX);
    assert_eq!(
        decoded_multiple
            .data
            .in_progress()
            .first()
            .map(|record| record.counter),
        Some(Guid::new(0xF0E0_D0C0_B0A0_9080))
    );
    assert_eq!(
        decoded_multiple
            .data
            .in_progress()
            .get(1)
            .map(|record| record.time_elapsed_2),
        Some(0x8000_0000)
    );
}

#[test]
fn inspect_response_places_player_before_completed_then_progress_streams() {
    let body = fixture("S054-046C-SC-INSPECT-ONE-RAW");
    let response = SmsgRespondInspectAchievements::decode_body(&body)
        .expect("inspect response has packed player then both sentinel lists");
    assert_eq!(response.player, Guid::new(0xAABB_0000_0000_0001));
    assert_eq!(response.data.completed().len(), 1);
    assert_eq!(response.data.in_progress().len(), 1);
    assert_eq!(
        response
            .data
            .in_progress()
            .first()
            .map(|record| record.flags),
        Some(0)
    );
}

#[test]
fn server_first_link_is_raw_u32_and_name_uses_native_buffer_boundary() {
    let raw = fixture("S054-0498-SC-SERVER-FIRST-U32-LINK");
    let message = SmsgServerFirstAchievement::decode_body(&raw)
        .expect("native handler reads a 32-bit link value");
    assert_eq!(message.link_type(), 0xFEDC_BA98);
    assert_eq!(message.player(), Guid::new(0x0102_0304_0506_0708));

    let maximum_body = fixture("S054-0498-SC-SERVER-FIRST-MAXIMUM-NAME");
    assert_eq!(
        maximum_body.len(),
        112,
        "96-byte name field plus 16-byte suffix"
    );
    let decoded_maximum = SmsgServerFirstAchievement::decode_body(&maximum_body)
        .expect("independent 95-byte name fixture fits native buffer");
    assert_eq!(
        decoded_maximum.name().as_bytes(),
        &[b'a'; SERVER_FIRST_NAME_MAXIMUM_BYTES],
        "decoder retains all 95 content bytes before required NUL"
    );
    assert_eq!(decoded_maximum.player(), Guid::new(0x0102_0304_0506_0708));
    assert_eq!(decoded_maximum.achievement_id(), 0x89AB_CDEF);
    assert_eq!(decoded_maximum.link_type(), 0xFEDC_BA98);

    let maximum_name = WireCString::try_from_bytes(&[b'a'; SERVER_FIRST_NAME_MAXIMUM_BYTES])
        .expect("test name contains no NUL");
    let independently_constructed = SmsgServerFirstAchievement::try_new(
        maximum_name,
        Guid::new(0x0102_0304_0506_0708),
        0x89AB_CDEF,
        0xFEDC_BA98,
    )
    .expect("95 content bytes plus NUL fit native 96-byte buffer");
    assert_eq!(
        independently_constructed
            .encoded_body_len()
            .expect("maximum native name body length is representable"),
        maximum_body.len()
    );
    assert_eq!(
        independently_constructed
            .encode_body()
            .expect("independently constructed maximum name encodes"),
        maximum_body,
        "writer output matches independent maximum-boundary fixture"
    );

    assert!(
        SmsgServerFirstAchievement::decode_body(&fixture(
            "S054-BAD-0498-SERVER-FIRST-NAME-96-BYTES"
        ))
        .is_err(),
        "decoder must reject 96 name bytes even when later terminator and full suffix exist"
    );

    let too_long = WireCString::try_from_bytes(&[b'a'; 96]).expect("test name has no NUL");
    assert!(matches!(
        SmsgServerFirstAchievement::try_new(too_long, Guid::new(0), 0, 0),
        Err(AchievementError::NameTooLong {
            actual: 96,
            maximum: 95
        })
    ));
}

#[test]
fn native_signed_id_rules_reject_only_stream_record_sentinel_values() {
    assert!(AchievementId::try_from(0x7FFF_FFFF).is_ok());
    assert!(CriteriaId::try_from(0x7FFF_FFFF).is_ok());
    assert!(matches!(
        AchievementId::try_from(0x8000_0000),
        Err(AchievementError::InvalidRecordId { .. })
    ));
    assert!(matches!(
        CriteriaId::try_from(u32::MAX),
        Err(AchievementError::InvalidRecordId { .. })
    ));
    assert_eq!(
        AchievementStreamTerminator::try_from(0x8000_0000)
            .expect("any signed-negative value terminates native stream")
            .bits(),
        0x8000_0000
    );
}

#[test]
fn malformed_stream_markers_ordering_and_truncated_record_minima_fail() {
    for fixture_id in [
        "S054-BAD-ALL-MISSING-COMPLETED-TERMINATOR",
        "S054-BAD-ALL-MISSING-PROGRESS-TERMINATOR",
        "S054-BAD-ALL-MISPLACED-COMPLETED-TERMINATOR",
        "S054-BAD-ALL-TRUNCATED-PROGRESS-COUNTER-MINIMUM",
        "S054-BAD-ALL-TRUNCATED-PROGRESS-TIMING-MINIMUM",
        "S054-BAD-ALL-TRAILING-AFTER-TERMINATORS",
    ] {
        assert!(
            SmsgAllAchievementData::decode_body(&fixture(fixture_id)).is_err(),
            "malformed stream fixture {fixture_id} unexpectedly decoded"
        );
    }

    assert!(matches!(
        SmsgAllAchievementData::decode_body(&fixture(
            "S054-BAD-ALL-TRUNCATED-PROGRESS-COUNTER-MINIMUM"
        )),
        Err(AchievementError::Read(ReadError::Truncated { .. }))
    ));
    assert!(matches!(
        SmsgAllAchievementData::decode_body(&fixture("S054-BAD-ALL-TRAILING-AFTER-TERMINATORS")),
        Err(AchievementError::Read(ReadError::TrailingBytes { .. }))
    ));
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one registry explicitly constructs each direction and compares independent literal bytes"
)]
fn independently_constructed_messages_write_literal_expected_bytes() {
    let earned = SmsgAchievementEarned {
        player: Guid::new(0x0102_0304_0506_0708),
        achievement_id: 0x89AB_CDEF,
        completed_at: PackedCalendarTime::from_bits(0xFEDC_BA98),
        flags: 0x1020_3040,
    };
    assert_eq!(
        earned
            .encoded_body_len()
            .expect("earned size is representable"),
        fixture("S054-0468-SC-EARNED-RAW").len()
    );
    assert_eq!(
        earned.encode_body().expect("earned body encodes"),
        fixture("S054-0468-SC-EARNED-RAW")
    );

    let criteria = SmsgCriteriaUpdate {
        criteria_id: 0x89AB_CDEF,
        counter: Guid::new(0xFEDC_BA98_7654_3210),
        player: Guid::new(0x0102_0304_0506_0708),
        flags: 0x8123_4567,
        occurred_at: PackedCalendarTime::from_bits(0x7FFF_FFFF),
        time_elapsed: 0x0102_0304,
        time_elapsed_2: 0xAABB_CCDD,
    };
    assert_eq!(
        criteria.encode_body().expect("criteria body encodes"),
        fixture("S054-046A-SC-CRITERIA-RAW")
    );

    let query = CmsgQueryInspectAchievements {
        player: Guid::new(0x0102),
    };
    assert_eq!(
        query.encode_body().expect("inspect query encodes"),
        fixture("S054-046B-CS-QUERY-INSPECT")
    );

    let all_empty = SmsgAllAchievementData {
        data: AchievementData::default(),
    };
    assert_eq!(
        all_empty.encode_body().expect("empty data streams encode"),
        fixture("S054-047D-SC-ALL-EMPTY")
    );

    let completed_one = AchievementRecord::new(
        AchievementId::try_from(0x1020_3040).expect("ID is nonnegative signed i32"),
        PackedCalendarTime::from_bits(0xFFEE_DDCC),
    );
    let progress_one = CriteriaProgress::new(
        CriteriaId::try_from(0).expect("zero is a record ID"),
        Guid::new(0),
        Guid::new(0x1122_3300),
        0xA5A5_A5A5,
        PackedCalendarTime::from_bits(u32::MAX),
        0,
        u32::MAX,
    );
    let all_one = SmsgAllAchievementData {
        data: AchievementData::new(vec![completed_one], vec![progress_one]),
    };
    assert_eq!(
        all_one.encode_body().expect("one-record streams encode"),
        fixture("S054-047D-SC-ALL-ONE-ZERO-COUNTER")
    );

    let multiple_data = AchievementData::with_terminators(
        vec![
            AchievementRecord::new(
                AchievementId::try_from(1).expect("ID is nonnegative signed i32"),
                PackedCalendarTime::from_bits(0),
            ),
            AchievementRecord::new(
                AchievementId::try_from(0x7FFF_FFFF).expect("maximum signed ID is valid"),
                PackedCalendarTime::from_bits(0x1234_5678),
            ),
        ],
        AchievementStreamTerminator::try_from(0x8000_0000)
            .expect("native accepts every negative i32 terminator"),
        vec![
            CriteriaProgress::new(
                CriteriaId::try_from(0x0102_0304).expect("ID is nonnegative signed i32"),
                Guid::new(0xF0E0_D0C0_B0A0_9080),
                Guid::new(1),
                1,
                PackedCalendarTime::from_bits(0),
                1,
                2,
            ),
            CriteriaProgress::new(
                CriteriaId::try_from(0x7FFF_FFFF).expect("maximum signed ID is valid"),
                Guid::new(0x1122_3344_5566_7788),
                Guid::new(0),
                u32::MAX,
                PackedCalendarTime::from_bits(0x1234_5678),
                0x8765_4321,
                0x8000_0000,
            ),
        ],
        AchievementStreamTerminator::END,
    );
    let all_multiple = SmsgAllAchievementData {
        data: multiple_data,
    };
    assert_eq!(
        all_multiple.encode_body().expect("multiple streams encode"),
        fixture("S054-047D-SC-ALL-MULTIPLE-RAW")
    );

    let inspect = SmsgRespondInspectAchievements::new(
        Guid::new(0xAABB_0000_0000_0001),
        AchievementData::new(
            vec![AchievementRecord::new(
                AchievementId::try_from(0x1111_1111).expect("ID is nonnegative signed i32"),
                PackedCalendarTime::from_bits(0x2222_2222),
            )],
            vec![CriteriaProgress::new(
                CriteriaId::try_from(0x3333_3333).expect("ID is nonnegative signed i32"),
                Guid::new(0x0100_0000_0000_0000),
                Guid::new(1),
                0,
                PackedCalendarTime::from_bits(u32::MAX),
                0x0102_0304,
                0xAABB_CCDD,
            )],
        ),
    );
    assert_eq!(
        inspect.encode_body().expect("inspect response encodes"),
        fixture("S054-046C-SC-INSPECT-ONE-RAW")
    );

    for (fixture_id, link_type) in [
        ("S054-0498-SC-SERVER-FIRST-LINK-ZERO", 0),
        ("S054-0498-SC-SERVER-FIRST-LINK-ONE", 1),
        ("S054-0498-SC-SERVER-FIRST-U32-LINK", 0xFEDC_BA98),
    ] {
        let name = WireCString::try_from_bytes(b"Guild").expect("test name has no NUL");
        let server_first = SmsgServerFirstAchievement::try_new(
            name,
            Guid::new(0x0102_0304_0506_0708),
            0x89AB_CDEF,
            link_type,
        )
        .expect("test server-first values satisfy name bound");
        assert_eq!(
            server_first
                .encode_body()
                .expect("server-first body encodes"),
            fixture(fixture_id)
        );
    }

    assert_eq!(
        SmsgCriteriaDeleted {
            criteria_id: 0xF123_4567,
        }
        .encode_body()
        .expect("criteria deletion encodes"),
        fixture("S054-049E-SC-CRITERIA-DELETED-RAW")
    );
    assert_eq!(
        SmsgAchievementDeleted {
            achievement_id: 0x89AB_CDEF,
        }
        .encode_body()
        .expect("achievement deletion encodes"),
        fixture("S054-049F-SC-ACHIEVEMENT-DELETED-RAW")
    );
}

#[test]
fn achievement_data_length_counts_full_records_and_both_terminators() {
    let empty = SmsgAllAchievementData {
        data: AchievementData::default(),
    };
    assert_eq!(
        empty
            .encoded_body_len()
            .expect("empty stream length is representable"),
        8,
        "each of two empty sentinel streams contributes four bytes"
    );
    assert_eq!(
        empty.encode_body().expect("empty achievement data encodes"),
        fixture("S054-047D-SC-ALL-EMPTY")
    );

    let one_record_bytes = fixture("S054-047D-SC-ALL-ONE-ZERO-COUNTER");
    assert_eq!(one_record_bytes.len(), 41);
    let one_record = SmsgAllAchievementData::decode_body(&one_record_bytes)
        .expect("independent one-record body decodes");
    assert_eq!(
        one_record
            .encoded_body_len()
            .expect("one-record stream length is representable"),
        one_record_bytes.len(),
        "completed date, progress record, and both sentinels count toward size"
    );

    let inspect_bytes = fixture("S054-046C-SC-INSPECT-ONE-RAW");
    assert_eq!(inspect_bytes.len(), 44);
    let inspect = SmsgRespondInspectAchievements::decode_body(&inspect_bytes)
        .expect("independent inspect body decodes");
    assert_eq!(
        inspect
            .encoded_body_len()
            .expect("inspect response length is representable"),
        inspect_bytes.len(),
        "inspect-player GUID and both complete streams count toward size"
    );
}

#[test]
fn standalone_data_constructor_emits_two_canonical_terminators() {
    let completed = AchievementRecord::new(
        AchievementId::try_from(0).expect("zero is a valid record ID"),
        PackedCalendarTime::from_bits(u32::MAX),
    );
    let progress = CriteriaProgress::new(
        CriteriaId::try_from(0).expect("zero is a valid criterion ID"),
        Guid::new(0),
        Guid::new(0),
        u32::MAX,
        PackedCalendarTime::from_bits(0x8765_4321),
        0,
        u32::MAX,
    );
    let data = AchievementData::new(vec![completed], vec![progress]);
    let message = SmsgAllAchievementData { data };
    let encoded = message.encode_body().expect("validated lists encode");
    assert_eq!(
        encoded
            .get(encoded.len().saturating_sub(8)..)
            .expect("both stream terminators occupy final eight bytes"),
        &[0xFF; 8]
    );
    assert_eq!(
        SmsgAllAchievementData::decode_body(&encoded).expect("encoded valid lists decode"),
        message
    );
}

proptest! {
    #[test]
    fn arbitrary_achievement_bodies_never_panic_and_successes_reencode_exactly(
        bytes in collection::vec(any::<u8>(), 0..512)
    ) {
        if let Ok(message) = SmsgAchievementEarned::decode_body(&bytes) {
            let encoded = message.encode_body().expect("decoded earned message encodes");
            let decoded = SmsgAchievementEarned::decode_body(&encoded)
                .expect("canonical output decodes");
            prop_assert_eq!(decoded, message);
            prop_assert_eq!(message.encoded_body_len().expect("length is representable"), encoded.len());
        }
        if let Ok(message) = SmsgCriteriaUpdate::decode_body(&bytes) {
            let encoded = message.encode_body().expect("decoded criteria update encodes");
            let decoded = SmsgCriteriaUpdate::decode_body(&encoded)
                .expect("canonical output decodes");
            prop_assert_eq!(decoded, message);
            prop_assert_eq!(message.encoded_body_len().expect("length is representable"), encoded.len());
        }
        if let Ok(message) = CmsgQueryInspectAchievements::decode_body(&bytes) {
            let encoded = message.encode_body().expect("decoded query encodes");
            let decoded = CmsgQueryInspectAchievements::decode_body(&encoded)
                .expect("canonical output decodes");
            prop_assert_eq!(decoded, message);
            prop_assert_eq!(
                message.encoded_body_len().expect("packed GUID length is bounded"),
                encoded.len()
            );
        }
        if let Ok(message) = SmsgAllAchievementData::decode_body(&bytes) {
            let encoded = message.encode_body().expect("decoded data encodes");
            let decoded = SmsgAllAchievementData::decode_body(&encoded)
                .expect("canonical output decodes");
            prop_assert_eq!(&decoded, &message);
            prop_assert_eq!(message.encoded_body_len().expect("length is representable"), encoded.len());
        }
        if let Ok(message) = SmsgRespondInspectAchievements::decode_body(&bytes) {
            let encoded = message.encode_body().expect("decoded inspect response encodes");
            let decoded = SmsgRespondInspectAchievements::decode_body(&encoded)
                .expect("canonical output decodes");
            prop_assert_eq!(&decoded, &message);
            prop_assert_eq!(message.encoded_body_len().expect("length is representable"), encoded.len());
        }
        if let Ok(message) = SmsgServerFirstAchievement::decode_body(&bytes) {
            let encoded = message.encode_body().expect("decoded server-first message encodes");
            let decoded = SmsgServerFirstAchievement::decode_body(&encoded)
                .expect("canonical output decodes");
            prop_assert_eq!(&decoded, &message);
            prop_assert_eq!(message.encoded_body_len().expect("length is representable"), encoded.len());
        }
        if let Ok(message) = SmsgCriteriaDeleted::decode_body(&bytes) {
            let encoded = message.encode_body().expect("decoded criteria deletion encodes");
            let decoded = SmsgCriteriaDeleted::decode_body(&encoded)
                .expect("canonical output decodes");
            prop_assert_eq!(decoded, message);
            prop_assert_eq!(
                message.encoded_body_len().expect("fixed criteria body length is representable"),
                encoded.len()
            );
        }
        if let Ok(message) = SmsgAchievementDeleted::decode_body(&bytes) {
            let encoded = message.encode_body().expect("decoded achievement deletion encodes");
            let decoded = SmsgAchievementDeleted::decode_body(&encoded)
                .expect("canonical output decodes");
            prop_assert_eq!(decoded, message);
            prop_assert_eq!(
                message.encoded_body_len().expect("fixed achievement body length is representable"),
                encoded.len()
            );
        }
    }
}
