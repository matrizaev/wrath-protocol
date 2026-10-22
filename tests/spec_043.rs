//! SPEC-043 byte fixtures, conditional layouts, and arbitrary-input checks.

use std::fmt::Debug;

use proptest::collection;
use proptest::prelude::any;
use proptest::proptest;
use wrath_protocol::codec::ReadError;
use wrath_protocol::types::{Guid, WireCString};
use wrath_protocol::world::messages::social::{
    CmsgAddFriend, CmsgAddIgnore, CmsgContactList, CmsgDelFriend, CmsgDelIgnore, CmsgPlayedTime,
    CmsgSetContactNotes, CmsgSetPlayerDeclinedNames, CmsgSetTitle, CmsgStandStateChange, CmsgWho,
    CmsgWhois, ContactFriendDetails, ContactFriendState, ContactRelation, FriendStatusPayload,
    MAX_WHO_GUILD_NAME_BYTES, MAX_WHO_PLAYER_NAME_BYTES, MAX_WHO_SEARCH_STRINGS, MAX_WHO_ZONES,
    MAX_WHOIS_RESPONSE_BYTES, RWhoisAccount, RWhoisResponse, SmsgContactList,
    SmsgCrossedInebriationThreshold, SmsgFeatureSystemStatus, SmsgFriendStatus,
    SmsgInvalidatePlayer, SmsgPlayedTime, SmsgRWhois, SmsgSetPlayerDeclinedNamesResult,
    SmsgStandStateUpdate, SmsgTitleEarned, SmsgWho, SmsgWhois, SocialError, WhoFilters, WhoPlayer,
};
use wrath_protocol::world::opcode::{
    ClientOpcode, CodecStatus, ServerOpcode, resolve_client_opcode, resolve_server_opcode,
};

const FIXTURES: &str = include_str!("fixtures/spec_043/social-codecs.hex");

#[expect(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "checked-in fixture text and fixture-derived constructors are test data"
)]
fn fixture(id: &str) -> Vec<u8> {
    let line = FIXTURES
        .lines()
        .find(|line| line.split_once(':').is_some_and(|(name, _)| name == id))
        .expect("fixture ID exists");
    let (_, text) = line.split_once(':').expect("fixture has separator");
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).unwrap())
        .collect()
}

#[expect(
    clippy::expect_used,
    reason = "test constants are validated protocol values"
)]
fn checked<T, E: Debug>(result: Result<T, E>) -> T {
    result.expect("test value must satisfy its constructor")
}

fn wire(bytes: &[u8]) -> WireCString {
    checked(WireCString::try_from_bytes(bytes))
}

#[test]
fn opcode_constants_use_directional_widths_and_catalog_resolves_social_codecs() {
    let client_opcodes: [u32; 12] = [
        CmsgWho::OPCODE,
        CmsgWhois::OPCODE,
        CmsgContactList::OPCODE,
        CmsgAddFriend::OPCODE,
        CmsgDelFriend::OPCODE,
        CmsgSetContactNotes::OPCODE,
        CmsgAddIgnore::OPCODE,
        CmsgDelIgnore::OPCODE,
        CmsgStandStateChange::OPCODE,
        CmsgPlayedTime::OPCODE,
        CmsgSetTitle::OPCODE,
        CmsgSetPlayerDeclinedNames::OPCODE,
    ];
    let server_opcodes: [u16; 12] = [
        SmsgWho::OPCODE,
        SmsgWhois::OPCODE,
        SmsgContactList::OPCODE,
        SmsgFriendStatus::OPCODE,
        SmsgPlayedTime::OPCODE,
        SmsgRWhois::OPCODE,
        SmsgStandStateUpdate::OPCODE,
        SmsgInvalidatePlayer::OPCODE,
        SmsgTitleEarned::OPCODE,
        SmsgCrossedInebriationThreshold::OPCODE,
        SmsgFeatureSystemStatus::OPCODE,
        SmsgSetPlayerDeclinedNamesResult::OPCODE,
    ];

    for opcode in client_opcodes {
        let info = resolve_client_opcode(ClientOpcode::new(opcode))
            .expect("SPEC-043 client codec must resolve from catalog");
        assert_eq!(
            info.codec_status(),
            CodecStatus::Implemented,
            "{opcode:#06X}"
        );
    }
    for opcode in server_opcodes {
        let info = resolve_server_opcode(ServerOpcode::new(opcode))
            .expect("SPEC-043 server codec must resolve from catalog");
        assert_eq!(
            info.codec_status(),
            CodecStatus::Implemented,
            "{opcode:#06X}"
        );
    }
}

#[expect(
    clippy::unwrap_used,
    reason = "fixture assertions deliberately fail if codec operations reject known-valid test data"
)]
fn check_fixture<T>(
    id: &str,
    expected: &T,
    decode: impl Fn(&[u8]) -> Result<T, SocialError>,
    encode: impl Fn(&T) -> Result<Vec<u8>, SocialError>,
    encoded_len: impl Fn(&T) -> Result<usize, SocialError>,
) where
    T: Debug + PartialEq,
{
    let bytes = fixture(id);
    let decoded = decode(&bytes).unwrap();
    assert_eq!(&decoded, expected, "{id}: decoded value");
    assert_eq!(
        encoded_len(expected).unwrap(),
        bytes.len(),
        "{id}: exact length"
    );
    assert_eq!(encode(expected).unwrap(), bytes, "{id}: exact output bytes");

    for end in 0..bytes.len() {
        if let Some(prefix) = bytes.get(..end)
            && decode(prefix).is_ok()
        {
            if id == "S043-0067-SMSG-CONTACT-LIST-MIXED-KEY" {
                assert_eq!(
                    bytes.len().checked_sub(16),
                    Some(end),
                    "keyless prefix ends after relations"
                );
            } else if id == "S043-041a-SMSG-DECLINED-NAMES-ERROR" {
                assert_eq!(end, 4, "error result may omit unread GUID");
            } else {
                assert_eq!(
                    id, "S043-0067-SMSG-CONTACT-LIST-MIXED-KEY",
                    "only optional contact key or declined-name error GUID may be omitted"
                );
            }
        }
    }

    let mut trailing = bytes;
    trailing.push(0xEE);
    assert!(
        matches!(
            decode(&trailing),
            Err(SocialError::Read(
                ReadError::TrailingBytes { .. } | ReadError::Truncated { .. }
            ))
        ),
        "{id}: complete body rejects trailing or incomplete extension bytes"
    );
}

#[expect(
    clippy::unwrap_used,
    reason = "arbitrary-input test verifies successful public codec round trips"
)]
fn check_arbitrary_success<T>(
    input: &[u8],
    decode: impl Fn(&[u8]) -> Result<T, SocialError>,
    encode: impl Fn(&T) -> Result<Vec<u8>, SocialError>,
    encoded_len: impl Fn(&T) -> Result<usize, SocialError>,
) where
    T: Debug + PartialEq,
{
    if let Ok(message) = decode(input) {
        assert_eq!(encoded_len(&message).unwrap(), input.len());
        assert_eq!(encode(&message).unwrap(), input);
    }
}

#[test]
fn contact_request_and_identity_requests_match_literal_bodies() {
    let add = CmsgAddFriend {
        name: wire(b"Alice"),
        note: wire(b"Note"),
    };
    let del = CmsgDelFriend {
        guid: Guid::new(0x0123_4567_89AB_CDEF),
    };
    let notes = CmsgSetContactNotes {
        guid: Guid::new(0x0123_4567_89AB_CDEF),
        note: wire(b"N"),
    };
    let add_ignore = CmsgAddIgnore {
        name: wire(b"Nobody"),
    };
    let del_ignore = CmsgDelIgnore {
        guid: Guid::new(0x0123_4567_89AB_CDEF),
    };
    let contact_request = CmsgContactList { flags: 0x8000_0005 };

    assert_eq!(CmsgAddFriend::OPCODE, 0x0069);
    assert_eq!(CmsgDelFriend::OPCODE, 0x006A);
    assert_eq!(CmsgSetContactNotes::OPCODE, 0x006B);
    assert_eq!(CmsgAddIgnore::OPCODE, 0x006C);
    assert_eq!(CmsgDelIgnore::OPCODE, 0x006D);
    assert_eq!(CmsgContactList::OPCODE, 0x0066);

    check_fixture(
        "S043-0069-CMSG-ADD-FRIEND",
        &add,
        CmsgAddFriend::decode_body,
        CmsgAddFriend::encode_body,
        CmsgAddFriend::encoded_body_len,
    );
    check_fixture(
        "S043-006a-CMSG-DEL-FRIEND",
        &del,
        CmsgDelFriend::decode_body,
        CmsgDelFriend::encode_body,
        |message| Ok(message.encoded_body_len()),
    );
    check_fixture(
        "S043-006b-CMSG-SET-CONTACT-NOTES",
        &notes,
        CmsgSetContactNotes::decode_body,
        CmsgSetContactNotes::encode_body,
        CmsgSetContactNotes::encoded_body_len,
    );
    check_fixture(
        "S043-006c-CMSG-ADD-IGNORE",
        &add_ignore,
        CmsgAddIgnore::decode_body,
        CmsgAddIgnore::encode_body,
        CmsgAddIgnore::encoded_body_len,
    );
    check_fixture(
        "S043-006d-CMSG-DEL-IGNORE",
        &del_ignore,
        CmsgDelIgnore::decode_body,
        CmsgDelIgnore::encode_body,
        |message| Ok(message.encoded_body_len()),
    );
    check_fixture(
        "S043-0066-CMSG-CONTACT-LIST",
        &contact_request,
        CmsgContactList::decode_body,
        CmsgContactList::encode_body,
        |message| Ok(message.encoded_body_len()),
    );
}

#[test]
fn contact_list_covers_empty_mixed_statuses_unknown_bits_and_optional_key() {
    let empty = checked(SmsgContactList::new(0x8000_0005, Vec::new(), None));
    check_fixture(
        "S043-0067-SMSG-CONTACT-LIST-EMPTY",
        &empty,
        SmsgContactList::decode_body,
        SmsgContactList::encode_body,
        SmsgContactList::encoded_body_len,
    );

    let offline_friend = checked(ContactFriendState::new(0, None));
    let online_friend = checked(ContactFriendState::new(
        0xFE,
        Some(ContactFriendDetails {
            area: 0x0102_0304,
            level: 0x1122_3344,
            class: 0x5566_7788,
        }),
    ));
    let entries = vec![
        checked(ContactRelation::new(
            Guid::new(0x0102_0304_0506_0708),
            0x0000_0003,
            wire(b"A"),
            Some(offline_friend),
        )),
        checked(ContactRelation::new(
            Guid::new(0x1122_3344_5566_7788),
            0x8000_0002,
            wire(b"B"),
            None,
        )),
        checked(ContactRelation::new(
            Guid::new(0xFFEE_DDCC_BBAA_9988),
            0x8000_0001,
            wire(b""),
            Some(online_friend),
        )),
    ];
    let module_key = [
        0xA0, 0xA1, 0xA2, 0xA3, 0xA4, 0xA5, 0xA6, 0xA7, 0xA8, 0xA9, 0xAA, 0xAB, 0xAC, 0xAD, 0xAE,
        0xAF,
    ];
    let mixed = checked(SmsgContactList::new(0x8000_0005, entries, Some(module_key)));
    assert!(mixed.has_module_key());
    let debug = format!("{mixed:?}");
    assert!(debug.contains("module_key_present: true"));
    assert!(!debug.contains("160, 161, 162"));
    check_fixture(
        "S043-0067-SMSG-CONTACT-LIST-MIXED-KEY",
        &mixed,
        SmsgContactList::decode_body,
        SmsgContactList::encode_body,
        SmsgContactList::encoded_body_len,
    );

    let partial_key = [
        &fixture("S043-0067-SMSG-CONTACT-LIST-EMPTY")[..],
        &[0xAA][..],
    ]
    .concat();
    assert!(matches!(
        SmsgContactList::decode_body(&partial_key),
        Err(SocialError::Read(ReadError::Truncated { .. }))
    ));
    let mut trailing_after_key = fixture("S043-0067-SMSG-CONTACT-LIST-EMPTY");
    trailing_after_key.extend_from_slice(&[0xA5; 17]);
    assert!(matches!(
        SmsgContactList::decode_body(&trailing_after_key),
        Err(SocialError::Read(ReadError::TrailingBytes { .. }))
    ));
    assert!(matches!(
        ContactFriendState::new(
            0,
            Some(ContactFriendDetails {
                area: 0,
                level: 0,
                class: 0
            })
        ),
        Err(SocialError::InvalidFriendState { status: 0 })
    ));
    assert!(matches!(
        ContactRelation::new(Guid::new(0), 0, wire(b""), Some(offline_friend)),
        Err(SocialError::InvalidContactRelation { flags: 0 })
    ));
}

#[test]
fn friend_status_literal_fixtures_cover_every_native_payload_branch() {
    let guid = Guid::new(0x0102_0304_0506_0708);
    let cases = [
        (
            "S043-0068-SMSG-FRIEND-STATUS-ONLINE",
            checked(SmsgFriendStatus::new(
                2,
                guid,
                FriendStatusPayload::Online {
                    flags: 0xA5,
                    area: 0x0102_0304,
                    level: 0x1122_3344,
                    class: 0x5566_7788,
                },
            )),
        ),
        (
            "S043-0068-SMSG-FRIEND-STATUS-ADDED-ONLINE",
            checked(SmsgFriendStatus::new(
                6,
                guid,
                FriendStatusPayload::AddedOnline {
                    note: wire(b"N"),
                    flags: 0x80,
                    area: 0x0102_0304,
                    level: 0x1122_3344,
                    class: 0x5566_7788,
                },
            )),
        ),
        (
            "S043-0068-SMSG-FRIEND-STATUS-ADDED-OFFLINE",
            checked(SmsgFriendStatus::new(
                7,
                guid,
                FriendStatusPayload::AddedOffline { note: wire(b"Z") },
            )),
        ),
        (
            "S043-0068-SMSG-FRIEND-STATUS-UPDATED-FLAGS",
            checked(SmsgFriendStatus::new(
                26,
                guid,
                FriendStatusPayload::UpdatedFlags { flags: 0xFE },
            )),
        ),
        (
            "S043-0068-SMSG-FRIEND-STATUS-UPDATED-AREA",
            checked(SmsgFriendStatus::new(
                27,
                guid,
                FriendStatusPayload::UpdatedArea { area: 0x0102_0304 },
            )),
        ),
        (
            "S043-0068-SMSG-FRIEND-STATUS-UNKNOWN",
            checked(SmsgFriendStatus::new(0xFD, guid, FriendStatusPayload::None)),
        ),
    ];

    assert_eq!(SmsgFriendStatus::OPCODE, 0x0068);
    for (id, expected) in cases {
        check_fixture(
            id,
            &expected,
            SmsgFriendStatus::decode_body,
            SmsgFriendStatus::encode_body,
            SmsgFriendStatus::encoded_body_len,
        );
    }
    assert!(matches!(
        SmsgFriendStatus::new(2, guid, FriendStatusPayload::None),
        Err(SocialError::InvalidFriendStatusPayload { status: 2 })
    ));
}

#[test]
fn who_requests_results_and_filters_match_literal_bodies() {
    let filters = checked(WhoFilters::new(
        0x8000_0005,
        0x0102_0304,
        vec![0x1122_3344, 0xAABB_CCDD],
        vec![wire(b"mage"), wire(b"Human")],
    ));
    let request = CmsgWho::new(1, 80, wire(b"Al"), wire(b"G"), filters);
    let result = SmsgWho {
        total_matches: 9,
        players: vec![
            WhoPlayer {
                name: wire(b"Ann"),
                guild: wire(b"A"),
                level: 70,
                class: 7,
                race: 1,
                gender: 2,
                zone: 0x0102_0304,
            },
            WhoPlayer {
                name: wire(b"Bo"),
                guild: wire(b""),
                level: 0x100,
                class: 0x20,
                race: 0x80,
                gender: 0xFE,
                zone: 0xAABB_CCDD,
            },
        ],
    };

    assert_eq!(CmsgWho::OPCODE, 0x0062);
    assert_eq!(SmsgWho::OPCODE, 0x0063);
    check_fixture(
        "S043-0062-CMSG-WHO",
        &request,
        CmsgWho::decode_body,
        CmsgWho::encode_body,
        CmsgWho::encoded_body_len,
    );
    check_fixture(
        "S043-0063-SMSG-WHO",
        &result,
        SmsgWho::decode_body,
        SmsgWho::encode_body,
        SmsgWho::encoded_body_len,
    );

    let maximum_filters = checked(WhoFilters::new(
        0,
        0,
        (0_u32..10).collect(),
        vec![wire(b""); 4],
    ));
    let maximum_request = CmsgWho::new(0, 0, wire(b""), wire(b""), maximum_filters);
    check_fixture(
        "S043-0062-CMSG-WHO-MAX-FILTERS",
        &maximum_request,
        CmsgWho::decode_body,
        CmsgWho::encode_body,
        CmsgWho::encoded_body_len,
    );
    assert_eq!(MAX_WHO_ZONES, 10);
    assert_eq!(MAX_WHO_SEARCH_STRINGS, 4);

    assert!(matches!(
        WhoFilters::new(0, 0, vec![0; 11], Vec::new()),
        Err(SocialError::InvalidCount { maximum: 10, .. })
    ));
    assert!(matches!(
        WhoFilters::new(0, 0, Vec::new(), vec![wire(b""); 5]),
        Err(SocialError::InvalidCount { maximum: 4, .. })
    ));

    let mut excessive_zones = vec![0_u8; 18];
    excessive_zones.extend_from_slice(&11_u32.to_le_bytes());
    assert!(matches!(
        CmsgWho::decode_body(&excessive_zones),
        Err(SocialError::InvalidCount { maximum: 10, .. })
    ));
    let mut excessive_strings = vec![0_u8; 18];
    excessive_strings.extend_from_slice(&0_u32.to_le_bytes());
    excessive_strings.extend_from_slice(&5_u32.to_le_bytes());
    assert!(matches!(
        CmsgWho::decode_body(&excessive_strings),
        Err(SocialError::InvalidCount { maximum: 4, .. })
    ));
    assert!(matches!(
        SmsgWho::decode_body(&[0xFF; 8]),
        Err(SocialError::Read(ReadError::Truncated { .. }))
    ));
}

#[test]
fn whois_and_reverse_whois_cover_cstrings_sentinels_and_nested_records() {
    let request = CmsgWhois {
        character_name: wire(b"Sam"),
    };
    let response = SmsgWhois {
        message: wire(b"not found"),
    };
    assert_eq!(CmsgWhois::OPCODE, 0x0064);
    assert_eq!(SmsgWhois::OPCODE, 0x0065);
    check_fixture(
        "S043-0064-CMSG-WHOIS",
        &request,
        CmsgWhois::decode_body,
        CmsgWhois::encode_body,
        CmsgWhois::encoded_body_len,
    );
    check_fixture(
        "S043-0065-SMSG-WHOIS",
        &response,
        SmsgWhois::decode_body,
        SmsgWhois::encode_body,
        SmsgWhois::encoded_body_len,
    );

    let cases = [
        (
            "S043-01fe-SMSG-RWHOIS-FAILURE",
            checked(SmsgRWhois::new(RWhoisResponse::Failure)),
        ),
        (
            "S043-01fe-SMSG-RWHOIS-NOT-FOUND",
            checked(SmsgRWhois::new(RWhoisResponse::NotFound)),
        ),
        (
            "S043-01fe-SMSG-RWHOIS-ACCOUNTS",
            checked(SmsgRWhois::new(RWhoisResponse::Accounts(vec![
                RWhoisAccount {
                    account_name: wire(b"Acct"),
                    current_character: 1,
                    characters: vec![wire(b"Ann"), wire(b"Bob")],
                },
            ]))),
        ),
    ];
    assert_eq!(SmsgRWhois::OPCODE, 0x01FE);
    for (id, expected) in cases {
        check_fixture(
            id,
            &expected,
            SmsgRWhois::decode_body,
            SmsgRWhois::encode_body,
            SmsgRWhois::encoded_body_len,
        );
    }
    assert!(matches!(
        SmsgRWhois::new(RWhoisResponse::Accounts(Vec::new())),
        Err(SocialError::EmptyRWhoisAccounts)
    ));
    assert!(matches!(
        SmsgRWhois::decode_body(&[0xFE, 0xFF, 0xFF, 0xFF]),
        Err(SocialError::Read(ReadError::Truncated { .. }))
    ));
}

#[test]
fn who_response_strings_respect_native_destination_capacities() {
    let build_who = |name_length: usize, guild_length: usize| {
        let name_bytes = vec![b'N'; name_length];
        let guild_bytes = vec![b'G'; guild_length];
        let response = SmsgWho {
            total_matches: 1,
            players: vec![WhoPlayer {
                name: wire(&name_bytes),
                guild: wire(&guild_bytes),
                level: 0x1122_3344,
                class: 0x5566_7788,
                race: 0x99AA_BBCC,
                gender: 0xFE,
                zone: 0xDDEE_FF00,
            }],
        };
        let mut expected = Vec::new();
        expected.extend_from_slice(&1_u32.to_le_bytes());
        expected.extend_from_slice(&1_u32.to_le_bytes());
        expected.extend_from_slice(&name_bytes);
        expected.push(0);
        expected.extend_from_slice(&guild_bytes);
        expected.push(0);
        expected.extend_from_slice(&0x1122_3344_u32.to_le_bytes());
        expected.extend_from_slice(&0x5566_7788_u32.to_le_bytes());
        expected.extend_from_slice(&0x99AA_BBCC_u32.to_le_bytes());
        expected.push(0xFE);
        expected.extend_from_slice(&0xDDEE_FF00_u32.to_le_bytes());
        (response, expected)
    };

    assert_eq!(MAX_WHO_PLAYER_NAME_BYTES, 47);
    assert_eq!(MAX_WHO_GUILD_NAME_BYTES, 95);
    let (at_capacity, at_capacity_bytes) = build_who(47, 95);
    assert_eq!(
        checked(at_capacity.encoded_body_len()),
        at_capacity_bytes.len(),
        "WHO C strings whose NUL occupies last native buffer byte fit"
    );
    assert_eq!(checked(at_capacity.encode_body()), at_capacity_bytes);
    assert_eq!(
        checked(SmsgWho::decode_body(&at_capacity_bytes)),
        at_capacity
    );

    for (over_capacity, expected_maximum) in [(build_who(48, 0), 47), (build_who(0, 96), 95)] {
        let (message, bytes) = over_capacity;
        assert!(matches!(
            SmsgWho::decode_body(&bytes),
            Err(SocialError::Read(ReadError::MissingTerminator { .. }))
        ));
        assert!(matches!(
            message.encoded_body_len(),
            Err(SocialError::InvalidStringLength {
                maximum,
                ..
            }) if maximum == expected_maximum
        ));
        assert!(matches!(
            message.encode_body(),
            Err(SocialError::InvalidStringLength {
                maximum,
                ..
            }) if maximum == expected_maximum
        ));
    }

    assert_eq!(MAX_WHOIS_RESPONSE_BYTES, 255);
    let text_at_capacity = vec![b'W'; 255];
    let at_capacity_response = SmsgWhois {
        message: wire(&text_at_capacity),
    };
    let mut at_capacity_bytes = text_at_capacity;
    at_capacity_bytes.push(0);
    assert_eq!(checked(at_capacity_response.encoded_body_len()), 256);
    assert_eq!(
        checked(at_capacity_response.encode_body()),
        at_capacity_bytes
    );
    assert_eq!(
        checked(SmsgWhois::decode_body(&at_capacity_bytes)),
        at_capacity_response
    );

    let over_capacity_text = vec![b'W'; 256];
    let over_capacity_response = SmsgWhois {
        message: wire(&over_capacity_text),
    };
    let mut over_capacity_bytes = over_capacity_text;
    over_capacity_bytes.push(0);
    assert!(matches!(
        SmsgWhois::decode_body(&over_capacity_bytes),
        Err(SocialError::Read(ReadError::MissingTerminator { .. }))
    ));
    assert!(matches!(
        over_capacity_response.encode_body(),
        Err(SocialError::InvalidStringLength { maximum: 255, .. })
    ));
}

#[test]
fn played_time_title_and_player_metadata_match_raw_wire_fixtures() {
    let played_request = CmsgPlayedTime {
        trigger_script_event: 0xFE,
    };
    let played_response = SmsgPlayedTime {
        total_time: 0x0123_4567,
        level_time: 0x89AB_CDEF,
        trigger_script_event: 0xFE,
    };
    let set_title = CmsgSetTitle { title: 0xFEDC_BA98 };
    let title_earned = SmsgTitleEarned {
        title: 0x1122_3344,
        status: 0xAABB_CCDD,
    };
    let crossed = SmsgCrossedInebriationThreshold {
        guid: Guid::new(0x0102_0304_0506_0708),
        threshold: 0x1122_3344,
        item_id: 0xAABB_CCDD,
    };
    let feature = SmsgFeatureSystemStatus {
        complaint_status: 0xFE,
        voice_chat_status: 0x80,
    };
    let invalidate = SmsgInvalidatePlayer {
        guid: Guid::new(0x0123_4567_89AB_CDEF),
    };
    assert_eq!(CmsgPlayedTime::OPCODE, 0x01CC);
    assert_eq!(SmsgPlayedTime::OPCODE, 0x01CD);
    assert_eq!(CmsgSetTitle::OPCODE, 0x0374);
    assert_eq!(SmsgTitleEarned::OPCODE, 0x0373);
    assert_eq!(SmsgCrossedInebriationThreshold::OPCODE, 0x03C1);
    assert_eq!(SmsgFeatureSystemStatus::OPCODE, 0x03C9);
    assert_eq!(SmsgInvalidatePlayer::OPCODE, 0x031C);

    check_fixture(
        "S043-01cc-CMSG-PLAYED-TIME",
        &played_request,
        CmsgPlayedTime::decode_body,
        CmsgPlayedTime::encode_body,
        |message| Ok(message.encoded_body_len()),
    );
    check_fixture(
        "S043-01cd-SMSG-PLAYED-TIME",
        &played_response,
        SmsgPlayedTime::decode_body,
        SmsgPlayedTime::encode_body,
        |message| Ok(message.encoded_body_len()),
    );
    check_fixture(
        "S043-0374-CMSG-SET-TITLE",
        &set_title,
        CmsgSetTitle::decode_body,
        CmsgSetTitle::encode_body,
        |message| Ok(message.encoded_body_len()),
    );
    check_fixture(
        "S043-0373-SMSG-TITLE-EARNED",
        &title_earned,
        SmsgTitleEarned::decode_body,
        SmsgTitleEarned::encode_body,
        |message| Ok(message.encoded_body_len()),
    );
    check_fixture(
        "S043-03c1-SMSG-CROSSED-INEBRIATION",
        &crossed,
        SmsgCrossedInebriationThreshold::decode_body,
        SmsgCrossedInebriationThreshold::encode_body,
        |message| Ok(message.encoded_body_len()),
    );
    check_fixture(
        "S043-03c9-SMSG-FEATURE-STATUS",
        &feature,
        SmsgFeatureSystemStatus::decode_body,
        SmsgFeatureSystemStatus::encode_body,
        |message| Ok(message.encoded_body_len()),
    );
    check_fixture(
        "S043-031c-SMSG-INVALIDATE-PLAYER",
        &invalidate,
        SmsgInvalidatePlayer::decode_body,
        SmsgInvalidatePlayer::encode_body,
        |message| Ok(message.encoded_body_len()),
    );
}

#[test]
fn declined_name_request_and_result_match_literal_bodies() {
    let request = CmsgSetPlayerDeclinedNames {
        guid: Guid::new(0x1020_3040_5060_7080),
        name: wire(b"Base"),
        declined_names: [
            wire(b"One"),
            wire(b"Two"),
            wire(b"Three"),
            wire(b"Four"),
            wire(b"Five"),
        ],
    };
    let error_result = checked(SmsgSetPlayerDeclinedNamesResult::new(
        1,
        Some(Guid::new(0x1020_3040_5060_7080)),
    ));
    let minimal_error_result = checked(SmsgSetPlayerDeclinedNamesResult::new(1, None));
    let success_result = checked(SmsgSetPlayerDeclinedNamesResult::new(
        0,
        Some(Guid::new(0x1020_3040_5060_7080)),
    ));

    assert_eq!(CmsgSetPlayerDeclinedNames::OPCODE, 0x0419);
    assert_eq!(SmsgSetPlayerDeclinedNamesResult::OPCODE, 0x041A);
    check_fixture(
        "S043-0419-CMSG-DECLINED-NAMES",
        &request,
        CmsgSetPlayerDeclinedNames::decode_body,
        CmsgSetPlayerDeclinedNames::encode_body,
        CmsgSetPlayerDeclinedNames::encoded_body_len,
    );
    check_fixture(
        "S043-041a-SMSG-DECLINED-NAMES-ERROR",
        &error_result,
        SmsgSetPlayerDeclinedNamesResult::decode_body,
        SmsgSetPlayerDeclinedNamesResult::encode_body,
        |message| Ok(message.encoded_body_len()),
    );
    check_fixture(
        "S043-041a-SMSG-DECLINED-NAMES-ERROR-MINIMAL",
        &minimal_error_result,
        SmsgSetPlayerDeclinedNamesResult::decode_body,
        SmsgSetPlayerDeclinedNamesResult::encode_body,
        |message| Ok(message.encoded_body_len()),
    );
    check_fixture(
        "S043-041a-SMSG-DECLINED-NAMES-SUCCESS",
        &success_result,
        SmsgSetPlayerDeclinedNamesResult::decode_body,
        SmsgSetPlayerDeclinedNamesResult::encode_body,
        |message| Ok(message.encoded_body_len()),
    );
    assert!(matches!(
        SmsgSetPlayerDeclinedNamesResult::new(0, None),
        Err(SocialError::MissingDeclinedNamesGuid { result: 0 })
    ));
}

#[test]
fn stand_state_literal_fixtures_preserve_raw_values() {
    let request = CmsgStandStateChange {
        animation_state: 0x1122_3344,
    };
    let response = SmsgStandStateUpdate { state: 0xFE };

    assert_eq!(CmsgStandStateChange::OPCODE, 0x0101);
    assert_eq!(SmsgStandStateUpdate::OPCODE, 0x029D);
    check_fixture(
        "S043-0101-CS-STANDSTATECHANGE-U32",
        &request,
        CmsgStandStateChange::decode_body,
        CmsgStandStateChange::encode_body,
        |message| Ok(message.encoded_body_len()),
    );
    check_fixture(
        "S043-029D-SC-STANDSTATE-UPDATE-U8",
        &response,
        SmsgStandStateUpdate::decode_body,
        SmsgStandStateUpdate::encode_body,
        |message| Ok(message.encoded_body_len()),
    );
}

#[test]
fn count_feasibility_precedes_nested_storage_and_iteration() {
    assert!(SmsgContactList::decode_body(&[0; 8]).is_ok()); // zero contacts valid
    assert!(matches!(
        SmsgContactList::decode_body(&[0, 0, 0, 0, 0xFF, 0xFF, 0xFF, 0xFF]),
        Err(SocialError::Read(ReadError::Truncated { .. }))
    ));
    assert!(matches!(
        SmsgWho::decode_body(&[0xFF, 0xFF, 0xFF, 0xFF, 0, 0, 0, 0]),
        Err(SocialError::Read(ReadError::Truncated { .. }))
    ));
    assert!(matches!(
        SmsgRWhois::decode_body(&[0xFE, 0xFF, 0xFF, 0xFF]),
        Err(SocialError::Read(ReadError::Truncated { .. }))
    ));
}

proptest! {
    #[test]
    fn arbitrary_social_bodies_never_panic_and_successes_reencode_exactly(
        bytes in collection::vec(any::<u8>(), 0..128)
    ) {
        check_arbitrary_success(&bytes, CmsgAddFriend::decode_body, CmsgAddFriend::encode_body, CmsgAddFriend::encoded_body_len);
        check_arbitrary_success(&bytes, CmsgDelFriend::decode_body, CmsgDelFriend::encode_body, |m| Ok(m.encoded_body_len()));
        check_arbitrary_success(&bytes, CmsgSetContactNotes::decode_body, CmsgSetContactNotes::encode_body, CmsgSetContactNotes::encoded_body_len);
        check_arbitrary_success(&bytes, CmsgAddIgnore::decode_body, CmsgAddIgnore::encode_body, CmsgAddIgnore::encoded_body_len);
        check_arbitrary_success(&bytes, CmsgDelIgnore::decode_body, CmsgDelIgnore::encode_body, |m| Ok(m.encoded_body_len()));
        check_arbitrary_success(&bytes, CmsgContactList::decode_body, CmsgContactList::encode_body, |m| Ok(m.encoded_body_len()));
        check_arbitrary_success(&bytes, SmsgContactList::decode_body, SmsgContactList::encode_body, SmsgContactList::encoded_body_len);
        check_arbitrary_success(&bytes, SmsgFriendStatus::decode_body, SmsgFriendStatus::encode_body, SmsgFriendStatus::encoded_body_len);
        check_arbitrary_success(&bytes, CmsgWho::decode_body, CmsgWho::encode_body, CmsgWho::encoded_body_len);
        check_arbitrary_success(&bytes, SmsgWho::decode_body, SmsgWho::encode_body, SmsgWho::encoded_body_len);
        check_arbitrary_success(&bytes, CmsgWhois::decode_body, CmsgWhois::encode_body, CmsgWhois::encoded_body_len);
        check_arbitrary_success(&bytes, SmsgWhois::decode_body, SmsgWhois::encode_body, SmsgWhois::encoded_body_len);
        check_arbitrary_success(&bytes, SmsgRWhois::decode_body, SmsgRWhois::encode_body, SmsgRWhois::encoded_body_len);
        check_arbitrary_success(&bytes, CmsgPlayedTime::decode_body, CmsgPlayedTime::encode_body, |m| Ok(m.encoded_body_len()));
        check_arbitrary_success(&bytes, SmsgPlayedTime::decode_body, SmsgPlayedTime::encode_body, |m| Ok(m.encoded_body_len()));
        check_arbitrary_success(&bytes, CmsgSetTitle::decode_body, CmsgSetTitle::encode_body, |m| Ok(m.encoded_body_len()));
        check_arbitrary_success(&bytes, SmsgTitleEarned::decode_body, SmsgTitleEarned::encode_body, |m| Ok(m.encoded_body_len()));
        check_arbitrary_success(&bytes, SmsgCrossedInebriationThreshold::decode_body, SmsgCrossedInebriationThreshold::encode_body, |m| Ok(m.encoded_body_len()));
        check_arbitrary_success(&bytes, SmsgFeatureSystemStatus::decode_body, SmsgFeatureSystemStatus::encode_body, |m| Ok(m.encoded_body_len()));
        check_arbitrary_success(&bytes, SmsgInvalidatePlayer::decode_body, SmsgInvalidatePlayer::encode_body, |m| Ok(m.encoded_body_len()));
        check_arbitrary_success(&bytes, CmsgSetPlayerDeclinedNames::decode_body, CmsgSetPlayerDeclinedNames::encode_body, CmsgSetPlayerDeclinedNames::encoded_body_len);
        check_arbitrary_success(&bytes, SmsgSetPlayerDeclinedNamesResult::decode_body, SmsgSetPlayerDeclinedNamesResult::encode_body, |m| Ok(m.encoded_body_len()));
        check_arbitrary_success(&bytes, CmsgStandStateChange::decode_body, CmsgStandStateChange::encode_body, |m| Ok(m.encoded_body_len()));
        check_arbitrary_success(&bytes, SmsgStandStateUpdate::decode_body, SmsgStandStateUpdate::encode_body, |m| Ok(m.encoded_body_len()));

    }
}
