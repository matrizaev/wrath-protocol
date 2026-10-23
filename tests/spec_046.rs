//! SPEC-046 independent guild payload literals, bounds, and arbitrary-input checks.

use std::convert::TryFrom;

use proptest::collection;
use proptest::prelude::any;
use proptest::{prop_assert_eq, proptest};
use wrath_protocol::codec::ReadError;
use wrath_protocol::types::{F32Bits, Guid, PackedCalendarTime, WireCString};
use wrath_protocol::world::messages::guild::{
    CmsgGuildAccept, CmsgGuildAddRank, CmsgGuildDecline, CmsgGuildDelRank, CmsgGuildDisband,
    CmsgGuildEventLogQuery, CmsgGuildInfo, CmsgGuildInfoText, CmsgGuildInvite, CmsgGuildLeader,
    CmsgGuildLeave, CmsgGuildMotd, CmsgGuildPermissions, CmsgGuildPromote, CmsgGuildQuery,
    CmsgGuildRank, CmsgGuildRemove, CmsgGuildRoster, CmsgGuildSetOfficerNote,
    CmsgGuildSetPublicNote, CmsgSaveGuildEmblem, GUILD_BANK_TAB_COUNT, GUILD_MAX_RANKS,
    GuildBankRights, GuildError, GuildEvent, GuildInfoRecord, GuildLogEvent, GuildMemberActivity,
    GuildPermissions, GuildRank, GuildRankPermissions, GuildRoster, GuildRosterMember,
    SmsgGuildCommandResult, SmsgGuildDecline, SmsgGuildEvent, SmsgGuildEventLogQuery,
    SmsgGuildInfo, SmsgGuildInvite, SmsgGuildPermissions, SmsgGuildQueryResponse, SmsgGuildRoster,
    SmsgSaveGuildEmblem,
};
use wrath_protocol::world::opcode::{
    ClientOpcode, CodecStatus, DirectionClaim, ServerOpcode, opcode_info, resolve_client_opcode,
    resolve_server_opcode,
};

const GUILD_C2S_OPCODES: [u32; 21] = [
    CmsgGuildQuery::OPCODE,
    CmsgGuildInvite::OPCODE,
    CmsgGuildAccept::OPCODE,
    CmsgGuildDecline::OPCODE,
    CmsgGuildInfo::OPCODE,
    CmsgGuildRoster::OPCODE,
    CmsgGuildPromote::OPCODE,
    CmsgGuildLeave::OPCODE,
    CmsgGuildRemove::OPCODE,
    CmsgGuildDisband::OPCODE,
    CmsgGuildLeader::OPCODE,
    CmsgGuildMotd::OPCODE,
    CmsgSaveGuildEmblem::OPCODE,
    CmsgGuildRank::OPCODE,
    CmsgGuildAddRank::OPCODE,
    CmsgGuildDelRank::OPCODE,
    CmsgGuildSetPublicNote::OPCODE,
    CmsgGuildSetOfficerNote::OPCODE,
    CmsgGuildInfoText::OPCODE,
    CmsgGuildPermissions::OPCODE,
    CmsgGuildEventLogQuery::OPCODE,
];

const GUILD_S2C_OPCODES: [u16; 10] = [
    SmsgGuildQueryResponse::OPCODE,
    SmsgGuildInvite::OPCODE,
    SmsgGuildDecline::OPCODE,
    SmsgGuildInfo::OPCODE,
    SmsgGuildRoster::OPCODE,
    SmsgGuildEvent::OPCODE,
    SmsgGuildCommandResult::OPCODE,
    SmsgSaveGuildEmblem::OPCODE,
    SmsgGuildPermissions::OPCODE,
    SmsgGuildEventLogQuery::OPCODE,
];

macro_rules! check_arbitrary_decode {
    ($message:ty, $input:expr) => {{
        if let Ok(decoded) = <$message>::decode_body($input) {
            let encoded = decoded
                .encode_body()
                .expect("a successfully decoded body must re-encode");
            prop_assert_eq!(encoded.as_slice(), $input);
            let decoded_again =
                <$message>::decode_body(&encoded).expect("canonical encoded body must decode");
            prop_assert_eq!(decoded_again, decoded);
        }
    }};
}

#[expect(
    clippy::unwrap_used,
    reason = "checked-in independent hexadecimal fixtures contain valid octets"
)]
fn fixture(text: &str) -> Vec<u8> {
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).unwrap())
        .collect()
}

#[expect(
    clippy::unwrap_used,
    reason = "test strings are explicitly constructed without interior NUL bytes"
)]
fn cstring(bytes: &[u8]) -> WireCString {
    WireCString::try_from_bytes(bytes).unwrap()
}

fn append_cstring(body: &mut Vec<u8>, content: &[u8]) {
    body.extend_from_slice(content);
    body.push(0);
}

fn roster_member_string_body(name: &[u8], public_note: &[u8], officer_note: &[u8]) -> Vec<u8> {
    let mut body = vec![1, 0, 0, 0];
    append_cstring(&mut body, b"");
    append_cstring(&mut body, b"");
    body.extend_from_slice(&[0; 4]);
    body.extend_from_slice(&[0; 8]);
    body.push(1);
    append_cstring(&mut body, name);
    body.extend_from_slice(&[0; 4]);
    body.extend_from_slice(&[0; 3]);
    body.extend_from_slice(&[0; 4]);
    append_cstring(&mut body, public_note);
    append_cstring(&mut body, officer_note);
    body
}

fn assert_string_decode_limit<T>(
    label: &str,
    maximum: usize,
    build_body: impl Fn(&[u8]) -> Vec<u8>,
    decode_body: fn(&[u8]) -> Result<T, GuildError>,
) {
    let maximum_content = vec![b'x'; maximum];
    let maximum_body = build_body(&maximum_content);
    assert!(
        decode_body(&maximum_body).is_ok(),
        "{label} decoder rejected maximum native content length {maximum}"
    );

    let overlong = vec![b'x'; maximum.saturating_add(1)];
    let overlong_body = build_body(&overlong);
    assert!(
        decode_body(&overlong_body).is_err(),
        "{label} decoder accepted native content length above {maximum}"
    );
}

#[expect(
    clippy::panic,
    reason = "Corrupt literals and failed expected-success codecs must fail with contextual diagnostics"
)]
#[expect(
    clippy::expect_used,
    reason = "Fixture prefix slicing and successful-codec stages are checked test invariants"
)]
fn check_fixture<T>(
    label: &str,
    wire: &[u8],
    decode: fn(&[u8]) -> Result<T, GuildError>,
    encode: fn(&T) -> Result<Vec<u8>, GuildError>,
    encoded_len: fn(&T) -> Result<usize, GuildError>,
) where
    T: std::fmt::Debug + Eq,
{
    let decoded = decode(wire).unwrap_or_else(|error| panic!("{label} fixture rejected: {error}"));
    let encoded = encode(&decoded).unwrap_or_else(|error| panic!("{label} encode failed: {error}"));
    assert_eq!(
        encoded, wire,
        "{label} must match independent fixture bytes"
    );
    assert_eq!(
        encoded_len(&decoded).expect("decoded fixture length must be representable"),
        wire.len(),
        "{label} encoded length must match fixture length"
    );

    for prefix_len in 0..wire.len() {
        let prefix = wire
            .get(..prefix_len)
            .expect("fixture prefix endpoint is in range");
        assert!(
            decode(prefix).is_err(),
            "{label} accepted truncated prefix of {prefix_len} bytes"
        );
    }

    let mut suffixed = wire.to_vec();
    suffixed.push(0);
    assert!(
        decode(&suffixed).is_err(),
        "{label} accepted a trailing byte"
    );
}

macro_rules! fixture_codec {
    ($message:ty, $literal:literal) => {{
        let wire = fixture(include_str!($literal));
        check_fixture(
            stringify!($message),
            &wire,
            <$message>::decode_body,
            <$message>::encode_body,
            <$message>::encoded_body_len,
        );
        wire
    }};
}

macro_rules! independent_write_fixture {
    ($message:ty, $value:expr, $literal:literal) => {{
        let value: $message = $value;
        let expected = fixture(include_str!($literal));
        let encoded = value
            .encode_body()
            .expect("separately constructed message encodes");
        assert_eq!(
            encoded,
            expected,
            "{} independent write bytes",
            stringify!($message)
        );
        assert_eq!(
            value
                .encoded_body_len()
                .expect("separately constructed message has a body length"),
            expected.len(),
            "{} independent write length",
            stringify!($message)
        );
    }};
}

#[test]
fn independently_constructed_messages_match_write_fixtures() {
    write_query_invite_decline_and_info_fixtures();
    write_roster_and_basic_guild_fixtures();
    write_guild_event_fixtures();
    write_command_emblem_and_rank_fixtures();
    write_rank_note_and_permission_fixtures();
    write_event_log_fixtures();
}

#[expect(
    clippy::expect_used,
    reason = "independent fixture values must be validated before comparing exact output bytes"
)]
fn write_query_invite_decline_and_info_fixtures() {
    independent_write_fixture!(
        CmsgGuildQuery,
        CmsgGuildQuery::new(0x1234_5678),
        "fixtures/spec_046/cmsg-guild-query.hex"
    );
    independent_write_fixture!(
        SmsgGuildQueryResponse,
        SmsgGuildQueryResponse::try_new(
            0x0102_0304,
            cstring(b"G"),
            [
                cstring(b"a"),
                cstring(b"b"),
                cstring(b"c"),
                cstring(b"d"),
                cstring(b"e"),
                cstring(b"f"),
                cstring(b"g"),
                cstring(b"h"),
                cstring(b"i"),
                cstring(b"j"),
            ],
            0x1122_3344,
            0x5566_7788,
            0x99AA_BBCC,
            0xDDEE_FF00,
            0x1020_3040,
            0x0506_0708,
        )
        .expect("query-response fields fit native buffers"),
        "fixtures/spec_046/smsg-guild-query-response.hex"
    );
    independent_write_fixture!(
        CmsgGuildInvite,
        CmsgGuildInvite::try_new(cstring(b"x")).expect("invite name fits"),
        "fixtures/spec_046/cstring-x.hex"
    );
    independent_write_fixture!(
        SmsgGuildInvite,
        SmsgGuildInvite::try_new(cstring(b"I"), cstring(b"G")).expect("invitation names fit"),
        "fixtures/spec_046/smsg-guild-invite.hex"
    );
    independent_write_fixture!(
        CmsgGuildAccept,
        CmsgGuildAccept,
        "fixtures/spec_046/empty.hex"
    );
    independent_write_fixture!(
        CmsgGuildDecline,
        CmsgGuildDecline,
        "fixtures/spec_046/empty.hex"
    );
    independent_write_fixture!(
        SmsgGuildDecline,
        SmsgGuildDecline::try_new(cstring(b"x")).expect("decline name fits"),
        "fixtures/spec_046/cstring-x.hex"
    );
    independent_write_fixture!(CmsgGuildInfo, CmsgGuildInfo, "fixtures/spec_046/empty.hex");
    independent_write_fixture!(
        SmsgGuildInfo,
        SmsgGuildInfo::try_new(
            cstring(b"Guild"),
            PackedCalendarTime::from_bits(0x1122_3344),
            0x5566_7788,
            0x99AA_BBCC,
        )
        .expect("guild-info name fits"),
        "fixtures/spec_046/smsg-guild-info.hex"
    );
    independent_write_fixture!(
        CmsgGuildRoster,
        CmsgGuildRoster,
        "fixtures/spec_046/empty.hex"
    );
}

#[expect(
    clippy::expect_used,
    reason = "independent fixture values must be validated before comparing exact output bytes"
)]
fn write_roster_and_basic_guild_fixtures() {
    let bank_tabs = [
        GuildBankRights {
            rights: 0x1100_0000,
            slots_per_day: 0x2200_0000,
        },
        GuildBankRights {
            rights: 0x1100_0001,
            slots_per_day: 0x2200_0001,
        },
        GuildBankRights {
            rights: 0x1100_0002,
            slots_per_day: 0x2200_0002,
        },
        GuildBankRights {
            rights: 0x1100_0003,
            slots_per_day: 0x2200_0003,
        },
        GuildBankRights {
            rights: 0x1100_0004,
            slots_per_day: 0x2200_0004,
        },
        GuildBankRights {
            rights: 0x1100_0005,
            slots_per_day: 0x2200_0005,
        },
    ];
    let rank = GuildRankPermissions {
        rights: 0x1122_3344,
        money_per_day: 0x5566_7788,
        bank_tabs,
    };
    let online = GuildRosterMember::try_new(
        Guid::new(0x0123_4567_89AB_CDEF),
        GuildMemberActivity::try_new(0x7F, None).expect("nonzero status has no offline time"),
        cstring(b"A"),
        0x0102_0304,
        0x11,
        0x22,
        0x33,
        0x4455_6677,
        cstring(b"p"),
        cstring(b"o"),
    )
    .expect("online member fields fit native buffers");
    let offline = GuildRosterMember::try_new(
        Guid::new(0xFEDC_BA98_7654_3210),
        GuildMemberActivity::try_new(0, Some(F32Bits::from_bits(0x7FC0_1234)))
            .expect("status zero carries offline time"),
        cstring(b"B"),
        0xA0B0_C0D0,
        0x44,
        0x55,
        0x66,
        0x1020_3040,
        cstring(b"P"),
        cstring(b"O"),
    )
    .expect("offline member fields fit native buffers");
    let roster = GuildRoster::try_new(
        cstring(b"M"),
        cstring(b"I"),
        vec![rank],
        vec![online, offline],
    )
    .expect("roster contents fit native bounds");
    independent_write_fixture!(
        SmsgGuildRoster,
        SmsgGuildRoster::new(roster),
        "fixtures/spec_046/smsg-guild-roster-mixed.hex"
    );
    independent_write_fixture!(
        CmsgGuildPromote,
        CmsgGuildPromote::try_new(cstring(b"x")).expect("promote name fits"),
        "fixtures/spec_046/cstring-x.hex"
    );
    independent_write_fixture!(
        CmsgGuildLeave,
        CmsgGuildLeave,
        "fixtures/spec_046/empty.hex"
    );
    independent_write_fixture!(
        CmsgGuildRemove,
        CmsgGuildRemove::try_new(cstring(b"x")).expect("remove name fits"),
        "fixtures/spec_046/cstring-x.hex"
    );
    independent_write_fixture!(
        CmsgGuildDisband,
        CmsgGuildDisband,
        "fixtures/spec_046/empty.hex"
    );
    independent_write_fixture!(
        CmsgGuildLeader,
        CmsgGuildLeader::try_new(cstring(b"x")).expect("leader name fits"),
        "fixtures/spec_046/cstring-x.hex"
    );
    independent_write_fixture!(
        CmsgGuildMotd,
        CmsgGuildMotd::try_new(cstring(b"M")).expect("MOTD fits native buffer"),
        "fixtures/spec_046/cmsg-motd.hex"
    );
}

#[expect(
    clippy::expect_used,
    reason = "independent event branches must be validated before comparing exact output bytes"
)]
fn write_guild_event_fixtures() {
    independent_write_fixture!(
        SmsgGuildEvent,
        SmsgGuildEvent::new(
            GuildEvent::try_new(0, vec![cstring(b"A"), cstring(b"B"), cstring(b"C")], None,)
                .expect("selector zero has no GUID tail"),
        ),
        "fixtures/spec_046/smsg-guild-event-promotion.hex"
    );
    independent_write_fixture!(
        SmsgGuildEvent,
        SmsgGuildEvent::new(
            GuildEvent::try_new(
                3,
                vec![cstring(b"J")],
                Some(Guid::new(0x0123_4567_89AB_CDEF)),
            )
            .expect("joined selector carries a GUID"),
        ),
        "fixtures/spec_046/smsg-guild-event-joined.hex"
    );
    independent_write_fixture!(
        SmsgGuildEvent,
        SmsgGuildEvent::new(
            GuildEvent::try_new(
                4,
                vec![cstring(b"L")],
                Some(Guid::new(0xFEDC_BA98_7654_3210)),
            )
            .expect("left selector carries a GUID"),
        ),
        "fixtures/spec_046/smsg-guild-event-left.hex"
    );
    independent_write_fixture!(
        SmsgGuildEvent,
        SmsgGuildEvent::new(
            GuildEvent::try_new(
                12,
                vec![cstring(b"O")],
                Some(Guid::new(0xFEDC_BA98_7654_3210)),
            )
            .expect("signed-on selector carries a GUID"),
        ),
        "fixtures/spec_046/smsg-guild-event-signed-on.hex"
    );
    independent_write_fixture!(
        SmsgGuildEvent,
        SmsgGuildEvent::new(
            GuildEvent::try_new(
                13,
                vec![cstring(b"F")],
                Some(Guid::new(0xFEDC_BA98_7654_3210)),
            )
            .expect("signed-off selector carries a GUID"),
        ),
        "fixtures/spec_046/smsg-guild-event-signed-off.hex"
    );
    independent_write_fixture!(
        SmsgGuildEvent,
        SmsgGuildEvent::new(
            GuildEvent::try_new(0xFE, Vec::new(), None)
                .expect("unknown selector has no native GUID tail"),
        ),
        "fixtures/spec_046/smsg-guild-event-unknown-empty.hex"
    );
}

#[expect(
    clippy::expect_used,
    reason = "independent fixture values must be validated before comparing exact output bytes"
)]
fn write_command_emblem_and_rank_fixtures() {
    independent_write_fixture!(
        SmsgGuildCommandResult,
        SmsgGuildCommandResult::try_new(0x1234_5678, cstring(b"N"), 0x9ABC_DEF0)
            .expect("command result name fits"),
        "fixtures/spec_046/smsg-guild-command-result.hex"
    );
    independent_write_fixture!(
        CmsgSaveGuildEmblem,
        CmsgSaveGuildEmblem::new(
            Guid::new(0x0123_4567_89AB_CDEF),
            0x1122_3344,
            0x5566_7788,
            0x99AA_BBCC,
            0xDDEE_FF00,
            0x1020_3040,
        ),
        "fixtures/spec_046/msg-save-guild-emblem-client.hex"
    );
    independent_write_fixture!(
        SmsgSaveGuildEmblem,
        SmsgSaveGuildEmblem::new(0x89AB_CDEF),
        "fixtures/spec_046/msg-save-guild-emblem-server.hex"
    );
    independent_write_fixture!(
        CmsgGuildRank,
        CmsgGuildRank::new(
            GuildRank::try_new(
                0x1112_1314,
                0x2122_2324,
                cstring(b"R"),
                0x3132_3334,
                [
                    GuildBankRights {
                        rights: 0x4100_0000,
                        slots_per_day: 0x5200_0000
                    },
                    GuildBankRights {
                        rights: 0x4100_0001,
                        slots_per_day: 0x5200_0001
                    },
                    GuildBankRights {
                        rights: 0x4100_0002,
                        slots_per_day: 0x5200_0002
                    },
                    GuildBankRights {
                        rights: 0x4100_0003,
                        slots_per_day: 0x5200_0003
                    },
                    GuildBankRights {
                        rights: 0x4100_0004,
                        slots_per_day: 0x5200_0004
                    },
                    GuildBankRights {
                        rights: 0x4100_0005,
                        slots_per_day: 0x5200_0005
                    },
                ],
            )
            .expect("rank name fits native buffer"),
        ),
        "fixtures/spec_046/cmsg-guild-rank.hex"
    );
}

#[expect(
    clippy::expect_used,
    reason = "independent fixture values must be validated before comparing exact output bytes"
)]
fn write_rank_note_and_permission_fixtures() {
    independent_write_fixture!(
        CmsgGuildAddRank,
        CmsgGuildAddRank::try_new(cstring(b"x")).expect("rank name fits"),
        "fixtures/spec_046/cstring-x.hex"
    );
    independent_write_fixture!(
        CmsgGuildDelRank,
        CmsgGuildDelRank,
        "fixtures/spec_046/empty.hex"
    );
    independent_write_fixture!(
        CmsgGuildSetPublicNote,
        CmsgGuildSetPublicNote::try_new(cstring(b"N"), cstring(b"x"))
            .expect("public-note fields fit"),
        "fixtures/spec_046/cmsg-public-note.hex"
    );
    independent_write_fixture!(
        CmsgGuildSetOfficerNote,
        CmsgGuildSetOfficerNote::try_new(cstring(b"N"), cstring(b"o"))
            .expect("officer-note fields fit"),
        "fixtures/spec_046/cmsg-officer-note.hex"
    );
    independent_write_fixture!(
        CmsgGuildInfoText,
        CmsgGuildInfoText::try_new(cstring(b"I")).expect("guild-info text fits"),
        "fixtures/spec_046/cmsg-info-text.hex"
    );
    independent_write_fixture!(
        CmsgGuildPermissions,
        CmsgGuildPermissions,
        "fixtures/spec_046/empty.hex"
    );
    independent_write_fixture!(
        SmsgGuildPermissions,
        SmsgGuildPermissions::new(GuildPermissions {
            rank_id: 0x1122_3344,
            rights: 0x5566_7788,
            money_per_day: 0x99AA_BBCC,
            purchased_bank_tabs: 0xFE,
            bank_tabs: [
                GuildBankRights {
                    rights: 0x1100_0000,
                    slots_per_day: 0x2200_0000
                },
                GuildBankRights {
                    rights: 0x1100_0001,
                    slots_per_day: 0x2200_0001
                },
                GuildBankRights {
                    rights: 0x1100_0002,
                    slots_per_day: 0x2200_0002
                },
                GuildBankRights {
                    rights: 0x1100_0003,
                    slots_per_day: 0x2200_0003
                },
                GuildBankRights {
                    rights: 0x1100_0004,
                    slots_per_day: 0x2200_0004
                },
                GuildBankRights {
                    rights: 0x1100_0005,
                    slots_per_day: 0x2200_0005
                },
            ],
        }),
        "fixtures/spec_046/msg-guild-permissions-server.hex"
    );
    independent_write_fixture!(
        CmsgGuildEventLogQuery,
        CmsgGuildEventLogQuery,
        "fixtures/spec_046/empty.hex"
    );
    independent_write_fixture!(
        SmsgGuildEventLogQuery,
        SmsgGuildEventLogQuery::try_new(Vec::new()).expect("empty event log fits"),
        "fixtures/spec_046/msg-guild-event-log-empty.hex"
    );
}

#[expect(
    clippy::expect_used,
    reason = "independent event records must be validated before comparing exact output bytes"
)]
fn write_event_log_fixtures() {
    let join = GuildLogEvent::try_new(2, Guid::new(0x0123_4567_89AB_CDEF), None, None, 0x1122_3344)
        .expect("join event has no second GUID or rank");
    let promotion = GuildLogEvent::try_new(
        3,
        Guid::new(0xFEDC_BA98_7654_3210),
        Some(Guid::new(0x0F1E_2D3C_4B5A_6978)),
        Some(0xA5),
        0x5566_7788,
    )
    .expect("promotion event carries second GUID and rank");
    let unknown = GuildLogEvent::try_new(
        0xFE,
        Guid::new(0x8877_6655_4433_2211),
        Some(Guid::new(0x1020_3040_5060_7080)),
        None,
        0x99AA_BBCC,
    )
    .expect("unknown log event uses default second-GUID layout");
    let leave =
        GuildLogEvent::try_new(6, Guid::new(0x1112_1314_1516_1718), None, None, 0xA1A2_A3A4)
            .expect("leave event has no second GUID or rank");
    let demotion = GuildLogEvent::try_new(
        4,
        Guid::new(0x2122_2324_2526_2728),
        Some(Guid::new(0x3132_3334_3536_3738)),
        Some(0xB6),
        0xC1C2_C3C4,
    )
    .expect("demotion event carries second GUID and rank");
    independent_write_fixture!(
        SmsgGuildEventLogQuery,
        SmsgGuildEventLogQuery::try_new(vec![join, promotion, unknown, leave, demotion])
            .expect("five log records fit u8 count"),
        "fixtures/spec_046/msg-guild-event-log-server.hex"
    );
}

#[test]
fn guild_query_invite_decline_and_info_fixtures_are_exact() {
    fixture_codec!(CmsgGuildQuery, "fixtures/spec_046/cmsg-guild-query.hex");
    let query = fixture_codec!(
        SmsgGuildQueryResponse,
        "fixtures/spec_046/smsg-guild-query-response.hex"
    );
    let query = SmsgGuildQueryResponse::decode_body(&query).expect("query fixture decodes");
    assert_eq!(query.guild_id(), 0x0102_0304);
    assert_eq!(query.rank_count(), 0x0506_0708);
    assert_eq!(query.emblem_style(), 0x1122_3344);

    fixture_codec!(CmsgGuildInvite, "fixtures/spec_046/cstring-x.hex");
    fixture_codec!(SmsgGuildInvite, "fixtures/spec_046/smsg-guild-invite.hex");
    fixture_codec!(CmsgGuildAccept, "fixtures/spec_046/empty.hex");
    fixture_codec!(CmsgGuildDecline, "fixtures/spec_046/empty.hex");
    fixture_codec!(SmsgGuildDecline, "fixtures/spec_046/cstring-x.hex");
    fixture_codec!(CmsgGuildInfo, "fixtures/spec_046/empty.hex");
    let info = fixture_codec!(SmsgGuildInfo, "fixtures/spec_046/smsg-guild-info.hex");
    let info = SmsgGuildInfo::decode_body(&info).expect("guild-info fixture decodes");
    assert_eq!(info.info().created.bits(), 0x1122_3344);
    assert_eq!(info.info().members, 0x5566_7788);
    assert_eq!(info.info().accounts, 0x99AA_BBCC);
}

#[test]
fn roster_fixtures_preserve_rank_bits_and_both_activity_branches() {
    fixture_codec!(CmsgGuildRoster, "fixtures/spec_046/empty.hex");
    let roster = fixture_codec!(
        SmsgGuildRoster,
        "fixtures/spec_046/smsg-guild-roster-mixed.hex"
    );
    let roster = SmsgGuildRoster::decode_body(&roster).expect("roster fixture decodes");
    assert_eq!(roster.roster().members().len(), 2);
    assert_eq!(roster.roster().ranks().len(), 1);
    assert_eq!(roster.roster().ranks()[0].rights, 0x1122_3344);
    assert_eq!(
        roster.roster().ranks()[0].bank_tabs[5].slots_per_day,
        0x2200_0005
    );
    assert_eq!(roster.roster().members()[0].activity().raw_status(), 0x7F);
    assert_eq!(
        roster.roster().members()[0].guid().value(),
        0x0123_4567_89AB_CDEF
    );
    assert_eq!(roster.roster().members()[1].activity().raw_status(), 0);
    assert_eq!(
        roster.roster().members()[1]
            .activity()
            .time_offline()
            .expect("offline record has raw time bits")
            .bits(),
        0x7FC0_1234
    );
}

#[test]
fn membership_rank_and_note_fixtures_are_exact() {
    fixture_codec!(CmsgGuildPromote, "fixtures/spec_046/cstring-x.hex");
    fixture_codec!(CmsgGuildLeave, "fixtures/spec_046/empty.hex");
    fixture_codec!(CmsgGuildRemove, "fixtures/spec_046/cstring-x.hex");
    fixture_codec!(CmsgGuildDisband, "fixtures/spec_046/empty.hex");
    fixture_codec!(CmsgGuildLeader, "fixtures/spec_046/cstring-x.hex");
    fixture_codec!(CmsgGuildMotd, "fixtures/spec_046/cmsg-motd.hex");
    fixture_codec!(CmsgGuildRank, "fixtures/spec_046/cmsg-guild-rank.hex");
    fixture_codec!(CmsgGuildAddRank, "fixtures/spec_046/cstring-x.hex");
    fixture_codec!(CmsgGuildDelRank, "fixtures/spec_046/empty.hex");
    fixture_codec!(
        CmsgGuildSetPublicNote,
        "fixtures/spec_046/cmsg-public-note.hex"
    );
    fixture_codec!(
        CmsgGuildSetOfficerNote,
        "fixtures/spec_046/cmsg-officer-note.hex"
    );
    fixture_codec!(CmsgGuildInfoText, "fixtures/spec_046/cmsg-info-text.hex");
}

#[test]
fn guild_events_results_emblems_and_permissions_match_independent_bytes() {
    fixture_codec!(
        SmsgGuildEvent,
        "fixtures/spec_046/smsg-guild-event-promotion.hex"
    );
    let joined = fixture_codec!(
        SmsgGuildEvent,
        "fixtures/spec_046/smsg-guild-event-joined.hex"
    );
    let joined = SmsgGuildEvent::decode_body(&joined).expect("joined-event fixture decodes");
    assert_eq!(joined.event().event(), 3);
    assert_eq!(
        joined
            .event()
            .guid()
            .expect("selector 3 carries GUID")
            .value(),
        0x0123_4567_89AB_CDEF
    );
    fixture_codec!(
        SmsgGuildEvent,
        "fixtures/spec_046/smsg-guild-event-left.hex"
    );
    fixture_codec!(
        SmsgGuildEvent,
        "fixtures/spec_046/smsg-guild-event-signed-on.hex"
    );
    fixture_codec!(
        SmsgGuildEvent,
        "fixtures/spec_046/smsg-guild-event-signed-off.hex"
    );
    fixture_codec!(
        SmsgGuildEvent,
        "fixtures/spec_046/smsg-guild-event-unknown-empty.hex"
    );
    fixture_codec!(
        SmsgGuildCommandResult,
        "fixtures/spec_046/smsg-guild-command-result.hex"
    );
    fixture_codec!(
        CmsgSaveGuildEmblem,
        "fixtures/spec_046/msg-save-guild-emblem-client.hex"
    );
    fixture_codec!(
        SmsgSaveGuildEmblem,
        "fixtures/spec_046/msg-save-guild-emblem-server.hex"
    );
    fixture_codec!(CmsgGuildPermissions, "fixtures/spec_046/empty.hex");
    fixture_codec!(
        SmsgGuildPermissions,
        "fixtures/spec_046/msg-guild-permissions-server.hex"
    );
    fixture_codec!(CmsgGuildEventLogQuery, "fixtures/spec_046/empty.hex");
    fixture_codec!(
        SmsgGuildEventLogQuery,
        "fixtures/spec_046/msg-guild-event-log-empty.hex"
    );
    let log = fixture_codec!(
        SmsgGuildEventLogQuery,
        "fixtures/spec_046/msg-guild-event-log-server.hex"
    );
    let log = SmsgGuildEventLogQuery::decode_body(&log).expect("event-log fixture decodes");
    assert_eq!(log.events().len(), 5);
    assert_eq!(log.events()[0].event(), 2);
    assert_eq!(log.events()[0].other_player(), None);
    assert_eq!(log.events()[1].new_rank(), Some(0xA5));
    assert_eq!(log.events()[2].event(), 0xFE);
    assert_eq!(log.events()[3].event(), 6);
    assert_eq!(log.events()[3].other_player(), None);
    assert_eq!(log.events()[4].new_rank(), Some(0xB6));
}

#[test]
fn every_owned_opcode_resolves_only_in_its_implemented_directions() {
    for opcode in GUILD_C2S_OPCODES {
        let raw = opcode;
        let info = resolve_client_opcode(ClientOpcode::new(raw))
            .expect("implemented guild client direction resolves");
        assert_eq!(info.codec_status(), CodecStatus::Implemented);
        assert_eq!(
            info.direction().client_to_server(),
            DirectionClaim::Catalogued
        );
    }
    for opcode in GUILD_S2C_OPCODES {
        let info = resolve_server_opcode(ServerOpcode::new(opcode))
            .expect("implemented guild server direction resolves");
        assert_eq!(info.codec_status(), CodecStatus::Implemented);
        assert_eq!(
            info.direction().server_to_client(),
            DirectionClaim::Catalogued
        );
    }
    let unresolved_create = opcode_info(0x0081).expect("guild-create catalog row exists");
    assert_eq!(unresolved_create.codec_status(), CodecStatus::Unimplemented);
    assert_eq!(
        unresolved_create.direction().client_to_server(),
        DirectionClaim::Catalogued
    );
}

#[test]
fn researched_string_count_and_conditional_bounds_are_enforced() {
    guild_name_fields_obey_native_buffer_limits();
    guild_note_and_rank_names_obey_native_buffer_limits();
    guild_event_selectors_and_descriptions_obey_native_bounds();
    roster_rank_member_and_count_bounds_are_enforced();
    event_log_count_field_accepts_full_u8_range();
}

fn guild_name_fields_obey_native_buffer_limits() {
    let name47 = vec![b'x'; 47];
    let name48 = vec![b'x'; 48];
    let name49 = vec![b'x'; 49];
    assert!(CmsgGuildInvite::try_new(cstring(&name48)).is_ok());
    assert!(CmsgGuildInvite::try_new(cstring(&name49)).is_err());

    assert!(SmsgGuildInvite::try_new(cstring(&name47), cstring(&[b'g'; 95])).is_ok());
    assert!(SmsgGuildInvite::try_new(cstring(&name47), cstring(&[b'g'; 96])).is_err());
    assert!(SmsgGuildInvite::try_new(cstring(&[b'i'; 48]), cstring(b"g")).is_err());
    assert!(SmsgGuildDecline::try_new(cstring(&[b'd'; 47])).is_ok());
    assert!(SmsgGuildDecline::try_new(cstring(&[b'd'; 48])).is_err());

    let empty_rank_names = std::array::from_fn(|_| cstring(b""));
    assert!(
        SmsgGuildQueryResponse::try_new(
            0,
            cstring(&[b'g'; 95]),
            empty_rank_names,
            0,
            0,
            0,
            0,
            0,
            0,
        )
        .is_ok()
    );
    let overlong_rank_names = std::array::from_fn(|_| cstring(&[b'r'; 64]));
    assert!(
        SmsgGuildQueryResponse::try_new(0, cstring(b"g"), overlong_rank_names, 0, 0, 0, 0, 0, 0,)
            .is_err()
    );
    assert!(SmsgGuildCommandResult::try_new(0, cstring(&[b'n'; 95]), 0).is_ok());
    assert!(SmsgGuildCommandResult::try_new(0, cstring(&[b'n'; 96]), 0).is_err());

    guild_name_request_decoder_limits();
    guild_name_response_decoder_limits();
}

fn guild_name_request_decoder_limits() {
    assert_string_decode_limit(
        "CMSG_GUILD_INVITE target",
        48,
        |content| {
            let mut body = Vec::new();
            append_cstring(&mut body, content);
            body
        },
        CmsgGuildInvite::decode_body,
    );
    assert_string_decode_limit(
        "CMSG_GUILD_PROMOTE target",
        48,
        |content| {
            let mut body = Vec::new();
            append_cstring(&mut body, content);
            body
        },
        CmsgGuildPromote::decode_body,
    );
    assert_string_decode_limit(
        "CMSG_GUILD_REMOVE target",
        48,
        |content| {
            let mut body = Vec::new();
            append_cstring(&mut body, content);
            body
        },
        CmsgGuildRemove::decode_body,
    );
    assert_string_decode_limit(
        "CMSG_GUILD_LEADER target",
        48,
        |content| {
            let mut body = Vec::new();
            append_cstring(&mut body, content);
            body
        },
        CmsgGuildLeader::decode_body,
    );
}

fn guild_name_response_decoder_limits() {
    assert_string_decode_limit(
        "SMSG_GUILD_INVITE inviter",
        47,
        |content| {
            let mut body = Vec::new();
            append_cstring(&mut body, content);
            append_cstring(&mut body, b"");
            body
        },
        SmsgGuildInvite::decode_body,
    );
    assert_string_decode_limit(
        "SMSG_GUILD_INVITE guild name",
        95,
        |content| {
            let mut body = Vec::new();
            append_cstring(&mut body, b"");
            append_cstring(&mut body, content);
            body
        },
        SmsgGuildInvite::decode_body,
    );
    assert_string_decode_limit(
        "SMSG_GUILD_DECLINE player name",
        47,
        |content| {
            let mut body = Vec::new();
            append_cstring(&mut body, content);
            body
        },
        SmsgGuildDecline::decode_body,
    );
    assert_string_decode_limit(
        "SMSG_GUILD_INFO guild name",
        95,
        |content| {
            let mut body = Vec::new();
            append_cstring(&mut body, content);
            body.extend_from_slice(&[0; 12]);
            body
        },
        SmsgGuildInfo::decode_body,
    );
    assert_string_decode_limit(
        "SMSG_GUILD_QUERY_RESPONSE guild name",
        95,
        |content| {
            let mut body = Vec::new();
            body.extend_from_slice(&[0; 4]);
            append_cstring(&mut body, content);
            for _ in 0..10 {
                append_cstring(&mut body, b"");
            }
            body.extend_from_slice(&[0; 24]);
            body
        },
        SmsgGuildQueryResponse::decode_body,
    );
    assert_string_decode_limit(
        "SMSG_GUILD_QUERY_RESPONSE rank name",
        63,
        |content| {
            let mut body = Vec::new();
            body.extend_from_slice(&[0; 4]);
            append_cstring(&mut body, b"");
            append_cstring(&mut body, content);
            for _ in 1..10 {
                append_cstring(&mut body, b"");
            }
            body.extend_from_slice(&[0; 24]);
            body
        },
        SmsgGuildQueryResponse::decode_body,
    );
    assert_string_decode_limit(
        "SMSG_GUILD_COMMAND_RESULT name",
        95,
        |content| {
            let mut body = Vec::new();
            body.extend_from_slice(&[0; 4]);
            append_cstring(&mut body, content);
            body.extend_from_slice(&[0; 4]);
            body
        },
        SmsgGuildCommandResult::decode_body,
    );
}

fn guild_note_and_rank_names_obey_native_buffer_limits() {
    assert!(CmsgGuildAddRank::try_new(cstring(&[b'r'; 63])).is_ok());
    assert!(CmsgGuildAddRank::try_new(cstring(&[b'r'; 64])).is_err());
    assert!(CmsgGuildMotd::try_new(cstring(&[b'm'; 515])).is_ok());
    assert!(CmsgGuildMotd::try_new(cstring(&[b'm'; 516])).is_err());
    assert!(CmsgGuildInfoText::try_new(cstring(&[b'i'; 2_003])).is_ok());
    assert!(CmsgGuildInfoText::try_new(cstring(&[b'i'; 2_004])).is_err());
    assert!(CmsgGuildSetPublicNote::try_new(cstring(b"n"), cstring(&[b'p'; 127])).is_ok());
    assert!(CmsgGuildSetPublicNote::try_new(cstring(&[b't'; 48]), cstring(b"n")).is_err());
    assert!(CmsgGuildSetOfficerNote::try_new(cstring(b"n"), cstring(&[b'o'; 127])).is_ok());
    assert!(CmsgGuildSetOfficerNote::try_new(cstring(b"n"), cstring(&[b'o'; 128])).is_err());

    guild_rank_and_add_rank_decoder_limits();
    guild_text_decoder_limits();
    guild_note_decoder_limits();
    guild_roster_string_decoder_limits();
}

fn guild_rank_and_add_rank_decoder_limits() {
    assert_string_decode_limit(
        "CMSG_GUILD_ADD_RANK name",
        63,
        |content| {
            let mut body = Vec::new();
            append_cstring(&mut body, content);
            body
        },
        CmsgGuildAddRank::decode_body,
    );
    assert_string_decode_limit(
        "CMSG_GUILD_RANK name",
        63,
        |content| {
            let mut body = Vec::new();
            body.extend_from_slice(&[0; 8]);
            append_cstring(&mut body, content);
            body.extend_from_slice(&[0; 52]);
            body
        },
        CmsgGuildRank::decode_body,
    );
}

fn guild_text_decoder_limits() {
    assert_string_decode_limit(
        "CMSG_GUILD_MOTD text",
        515,
        |content| {
            let mut body = Vec::new();
            append_cstring(&mut body, content);
            body
        },
        CmsgGuildMotd::decode_body,
    );
    assert_string_decode_limit(
        "CMSG_GUILD_INFO_TEXT text",
        2_003,
        |content| {
            let mut body = Vec::new();
            append_cstring(&mut body, content);
            body
        },
        CmsgGuildInfoText::decode_body,
    );
}

fn guild_note_decoder_limits() {
    assert_string_decode_limit(
        "CMSG_GUILD_SET_PUBLIC_NOTE target",
        47,
        |content| {
            let mut body = Vec::new();
            append_cstring(&mut body, content);
            append_cstring(&mut body, b"");
            body
        },
        CmsgGuildSetPublicNote::decode_body,
    );
    assert_string_decode_limit(
        "CMSG_GUILD_SET_OFFICER_NOTE target",
        47,
        |content| {
            let mut body = Vec::new();
            append_cstring(&mut body, content);
            append_cstring(&mut body, b"");
            body
        },
        CmsgGuildSetOfficerNote::decode_body,
    );
    assert_string_decode_limit(
        "CMSG_GUILD_SET_PUBLIC_NOTE note",
        127,
        |content| {
            let mut body = Vec::new();
            append_cstring(&mut body, b"");
            append_cstring(&mut body, content);
            body
        },
        CmsgGuildSetPublicNote::decode_body,
    );
    assert_string_decode_limit(
        "CMSG_GUILD_SET_OFFICER_NOTE note",
        127,
        |content| {
            let mut body = Vec::new();
            append_cstring(&mut body, b"");
            append_cstring(&mut body, content);
            body
        },
        CmsgGuildSetOfficerNote::decode_body,
    );
}

fn guild_roster_string_decoder_limits() {
    assert_string_decode_limit(
        "SMSG_GUILD_ROSTER MOTD",
        515,
        |content| {
            let mut body = Vec::new();
            body.extend_from_slice(&[0; 4]);
            append_cstring(&mut body, content);
            append_cstring(&mut body, b"");
            body.extend_from_slice(&[0; 4]);
            body
        },
        SmsgGuildRoster::decode_body,
    );
    assert_string_decode_limit(
        "SMSG_GUILD_ROSTER guild info",
        2_003,
        |content| {
            let mut body = Vec::new();
            body.extend_from_slice(&[0; 4]);
            append_cstring(&mut body, b"");
            append_cstring(&mut body, content);
            body.extend_from_slice(&[0; 4]);
            body
        },
        SmsgGuildRoster::decode_body,
    );
    assert_string_decode_limit(
        "SMSG_GUILD_ROSTER member name",
        47,
        |content| roster_member_string_body(content, b"", b""),
        SmsgGuildRoster::decode_body,
    );
    assert_string_decode_limit(
        "SMSG_GUILD_ROSTER public note",
        127,
        |content| roster_member_string_body(b"", content, b""),
        SmsgGuildRoster::decode_body,
    );
    assert_string_decode_limit(
        "SMSG_GUILD_ROSTER officer note",
        127,
        |content| roster_member_string_body(b"", b"", content),
        SmsgGuildRoster::decode_body,
    );
}

fn guild_event_selectors_and_descriptions_obey_native_bounds() {
    assert!(GuildEvent::try_new(0xFE, Vec::new(), None).is_ok());
    assert!(GuildEvent::try_new(0xFE, vec![cstring(b"a"); 3], None).is_ok());
    assert!(GuildEvent::try_new(0xFE, vec![cstring(b"a"); 4], None).is_err());
    assert!(GuildEvent::try_new(0, vec![cstring(&[b'e'; 1_023])], None).is_ok());
    assert!(GuildEvent::try_new(0, vec![cstring(&[b'e'; 1_024])], None).is_err());
    assert!(GuildEvent::try_new(3, Vec::new(), None).is_err());
    assert!(GuildEvent::try_new(0, Vec::new(), Some(Guid::new(1))).is_err());

    assert_string_decode_limit(
        "SMSG_GUILD_EVENT description",
        1_023,
        |content| {
            let mut body = vec![0, 1];
            append_cstring(&mut body, content);
            body
        },
        SmsgGuildEvent::decode_body,
    );
}

#[expect(
    clippy::expect_used,
    reason = "Test constructor rejects impossible conditional activity data"
)]
fn roster_rank_member_and_count_bounds_are_enforced() {
    let bank_tabs = [GuildBankRights::default(); GUILD_BANK_TAB_COUNT];
    assert!(GuildRank::try_new(0, 0, cstring(&[b'r'; 63]), 0, bank_tabs).is_ok());
    assert!(GuildRank::try_new(0, 0, cstring(&[b'r'; 64]), 0, bank_tabs).is_err());
    let rank = GuildRankPermissions {
        rights: 0xFFFF_FFFF,
        money_per_day: 0,
        bank_tabs,
    };
    assert!(
        GuildRoster::try_new(
            cstring(&[b'm'; 515]),
            cstring(&[b'i'; 2_003]),
            vec![rank; GUILD_MAX_RANKS],
            Vec::new(),
        )
        .is_ok()
    );
    assert!(
        GuildRoster::try_new(cstring(&[b'm'; 516]), cstring(b""), Vec::new(), Vec::new(),).is_err()
    );
    assert!(
        GuildRoster::try_new(
            cstring(b""),
            cstring(b""),
            vec![rank; GUILD_MAX_RANKS + 1],
            Vec::new()
        )
        .is_err()
    );

    let online = GuildMemberActivity::try_new(1, None).expect("nonzero status is online");
    let member = GuildRosterMember::try_new(
        Guid::new(1),
        online,
        cstring(&[b'n'; 47]),
        0,
        0,
        0,
        0,
        0,
        cstring(&[b'p'; 127]),
        cstring(&[b'o'; 127]),
    );
    assert!(member.is_ok());
    assert!(
        GuildRosterMember::try_new(
            Guid::new(1),
            online,
            cstring(&[b'n'; 48]),
            0,
            0,
            0,
            0,
            0,
            cstring(b""),
            cstring(b""),
        )
        .is_err()
    );
}

#[expect(
    clippy::expect_used,
    reason = "Test event fixture uses a validated join-record shape"
)]
fn event_log_count_field_accepts_full_u8_range() {
    let join = GuildLogEvent::try_new(2, Guid::new(1), None, None, 0).expect("join shape is valid");
    assert!(SmsgGuildEventLogQuery::try_new(vec![join; usize::from(u8::MAX)]).is_ok());
    assert!(SmsgGuildEventLogQuery::try_new(vec![join; usize::from(u8::MAX) + 1]).is_err());
}

#[test]
fn flat_permission_and_info_records_expose_independent_wire_fields() {
    let bank_tab = GuildBankRights {
        rights: 0x8123_4567,
        slots_per_day: 0xFEDC_BA98,
    };
    let bank_tabs = [bank_tab; GUILD_BANK_TAB_COUNT];
    let rank = GuildRankPermissions {
        rights: 0x89AB_CDEF,
        money_per_day: 0x7654_3210,
        bank_tabs,
    };
    let info = GuildInfoRecord {
        created: PackedCalendarTime::from_bits(0xA1B2_C3D4),
        members: 0x1020_3040,
        accounts: 0x5060_7080,
    };
    let permissions = GuildPermissions {
        rank_id: 0x1122_3344,
        rights: 0x5566_7788,
        money_per_day: 0x99AA_BBCC,
        purchased_bank_tabs: 0xFE,
        bank_tabs,
    };

    assert_eq!(bank_tab.rights, 0x8123_4567);
    assert_eq!(bank_tab.slots_per_day, 0xFEDC_BA98);
    assert_eq!(rank.rights, 0x89AB_CDEF);
    assert_eq!(rank.money_per_day, 0x7654_3210);
    assert_eq!(rank.bank_tabs[5], bank_tab);
    assert_eq!(info.created.bits(), 0xA1B2_C3D4);
    assert_eq!(info.members, 0x1020_3040);
    assert_eq!(info.accounts, 0x5060_7080);
    assert_eq!(permissions.rank_id, 0x1122_3344);
    assert_eq!(permissions.rights, 0x5566_7788);
    assert_eq!(permissions.money_per_day, 0x99AA_BBCC);
    assert_eq!(permissions.purchased_bank_tabs, 0xFE);
    assert_eq!(permissions.bank_tabs[5], bank_tab);
}

#[test]
fn maximum_event_log_count_accepts_all_wire_representable_records() {
    let record = [
        0x02, 0xEF, 0xCD, 0xAB, 0x89, 0x67, 0x45, 0x23, 0x01, 0x44, 0x33, 0x22, 0x11,
    ];
    let mut maximum_body = Vec::with_capacity(1 + usize::from(u8::MAX) * record.len());
    maximum_body.push(u8::MAX);
    for _ in 0..u8::MAX {
        maximum_body.extend_from_slice(&record);
    }
    let decoded = SmsgGuildEventLogQuery::decode_body(&maximum_body)
        .expect("all 255 wire-representable records decode");
    assert_eq!(decoded.events().len(), usize::from(u8::MAX));
    let repeated =
        GuildLogEvent::try_new(2, Guid::new(0x0123_4567_89AB_CDEF), None, None, 0x1122_3344)
            .expect("join record shape is valid");
    let encoded = SmsgGuildEventLogQuery::try_new(vec![repeated; usize::from(u8::MAX)])
        .expect("maximum wire count constructs")
        .encode_body()
        .expect("maximum wire count encodes");
    assert_eq!(encoded, maximum_body);
}

#[test]
fn malformed_counts_fail_before_nested_iteration() {
    let over_rank_count = [0, 0, 0, 0, 0, 0, 11, 0, 0, 0];
    assert!(SmsgGuildRoster::decode_body(&over_rank_count).is_err());
    let mut maximum_ranks = vec![0, 0, 0, 0, 0, 0, 10, 0, 0, 0];
    for _ in 0..GUILD_MAX_RANKS {
        maximum_ranks.extend_from_slice(&[0; 56]);
    }
    let decoded_roster = SmsgGuildRoster::decode_body(&maximum_ranks)
        .expect("native ten-rank array maximum is accepted");
    assert_eq!(decoded_roster.roster().ranks().len(), GUILD_MAX_RANKS);
    assert_eq!(
        decoded_roster.encode_body().expect("max roster encodes"),
        maximum_ranks
    );
    assert!(SmsgGuildEvent::decode_body(&[0x00, 0x04]).is_err());
    assert!(SmsgGuildEventLogQuery::decode_body(&[0xFF]).is_err());
    assert!(SmsgGuildEventLogQuery::decode_body(&[1, 2]).is_err());
    assert!(CmsgGuildQuery::decode_body(&[1, 2, 3, 4, 5]).is_err());
}

#[test]
fn roster_u32_max_member_count_is_rejected_before_allocation() {
    let body = fixture(include_str!(
        "fixtures/spec_046/smsg-guild-roster-u32-max-member-count.hex"
    ));
    let error = SmsgGuildRoster::decode_body(&body)
        .expect_err("u32::MAX members cannot fit in supplied roster body");
    let expected_minimum_bytes = usize::try_from(u32::MAX)
        .ok()
        .and_then(|count| count.checked_mul(23));

    match expected_minimum_bytes {
        Some(expected) => assert!(
            matches!(
                &error,
                GuildError::Read(ReadError::Truncated {
                    offset: 10,
                    needed,
                    remaining: 0,
                }) if *needed == expected
            ),
            "maximum roster count must fail minimum-byte feasibility before allocation: {error:?}"
        ),
        None => assert!(
            matches!(
                &error,
                GuildError::LengthOverflow {
                    field: "guild roster member count" | "guild roster minimum member region",
                }
            ),
            "unrepresentable maximum roster count must fail checked sizing before allocation: {error:?}"
        ),
    }
}

#[test]
fn arbitrary_input_never_panics_and_successful_guild_decodes_reencode_exactly() {
    proptest!(|(input in collection::vec(any::<u8>(), 0..512))| {
        check_arbitrary_decode!(CmsgGuildQuery, &input);
        check_arbitrary_decode!(SmsgGuildQueryResponse, &input);
        check_arbitrary_decode!(CmsgGuildInvite, &input);
        check_arbitrary_decode!(SmsgGuildInvite, &input);
        check_arbitrary_decode!(CmsgGuildAccept, &input);
        check_arbitrary_decode!(CmsgGuildDecline, &input);
        check_arbitrary_decode!(SmsgGuildDecline, &input);
        check_arbitrary_decode!(CmsgGuildInfo, &input);
        check_arbitrary_decode!(SmsgGuildInfo, &input);
        check_arbitrary_decode!(CmsgGuildRoster, &input);
        check_arbitrary_decode!(SmsgGuildRoster, &input);
        check_arbitrary_decode!(CmsgGuildPromote, &input);
        check_arbitrary_decode!(CmsgGuildLeave, &input);
        check_arbitrary_decode!(CmsgGuildRemove, &input);
        check_arbitrary_decode!(CmsgGuildDisband, &input);
        check_arbitrary_decode!(CmsgGuildLeader, &input);
        check_arbitrary_decode!(CmsgGuildMotd, &input);
        check_arbitrary_decode!(SmsgGuildEvent, &input);
        check_arbitrary_decode!(SmsgGuildCommandResult, &input);
        check_arbitrary_decode!(CmsgSaveGuildEmblem, &input);
        check_arbitrary_decode!(SmsgSaveGuildEmblem, &input);
        check_arbitrary_decode!(CmsgGuildRank, &input);
        check_arbitrary_decode!(CmsgGuildAddRank, &input);
        check_arbitrary_decode!(CmsgGuildDelRank, &input);
        check_arbitrary_decode!(CmsgGuildSetPublicNote, &input);
        check_arbitrary_decode!(CmsgGuildSetOfficerNote, &input);
        check_arbitrary_decode!(CmsgGuildInfoText, &input);
        check_arbitrary_decode!(CmsgGuildPermissions, &input);
        check_arbitrary_decode!(SmsgGuildPermissions, &input);
        check_arbitrary_decode!(CmsgGuildEventLogQuery, &input);
        check_arbitrary_decode!(SmsgGuildEventLogQuery, &input);
    });
}
