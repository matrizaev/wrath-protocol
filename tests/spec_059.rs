//! SPEC-059 native-layout regressions for `CMSG_GMTICKET_CREATE`.

use wrath_protocol::codec::ReadError;
use wrath_protocol::compression::CompressionError;
use wrath_protocol::world::envelope::EnvelopeError;
use wrath_protocol::world::messages::gamemaster::{CmsgGmTicketCreate, GameMasterError};

#[expect(
    clippy::unwrap_used,
    reason = "checked-in literals contain valid hexadecimal octets"
)]
fn fixture(text: &str) -> Vec<u8> {
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).unwrap())
        .collect()
}

#[test]
fn ticket_create_rejects_timestamp_rows_without_chat_log() {
    let bytes = fixture(include_str!(
        "fixtures/spec_059/ticket-create-empty-chat.hex"
    ));
    assert_eq!(CmsgGmTicketCreate::OPCODE, 0x0205);
    assert_eq!(bytes.len(), 47);
    assert!(matches!(
        CmsgGmTicketCreate::decode_body(&bytes, 64),
        Err(GameMasterError::ChatLogPresenceMismatch {
            timestamp_count: 2,
            expanded_size: 0
        })
    ));

    for length in 0..bytes.len() {
        assert!(
            CmsgGmTicketCreate::decode_body(bytes.get(..length).unwrap(), 64).is_err(),
            "synthetic count/chat mismatch prefix {length}"
        );
    }
}

#[test]
fn ticket_create_counted_chat_log_matches_timestamp_and_nested_cstring() {
    let bytes = fixture(include_str!(
        "fixtures/spec_059/ticket-create-chat-log-one-row.hex"
    ));
    assert_eq!(bytes.len(), 49);
    let ticket = CmsgGmTicketCreate::decode_body(&bytes, 4).unwrap();

    assert_eq!(ticket.map_id(), 571);
    assert_eq!(ticket.position().components()[0].bits(), 0x3F80_0000);
    assert_eq!(ticket.position().components()[1].bits(), 0x4000_0000);
    assert_eq!(ticket.position().components()[2].bits(), 0x4040_0000);
    assert_eq!(ticket.message().as_bytes(), []);
    assert_eq!(ticket.needs_response_value(), 17);
    assert!(ticket.needs_more_help());
    assert_eq!(ticket.times(), [0x1122_3344]);
    assert_eq!(ticket.chat_log().unwrap().as_bytes(), b"abc");

    for length in 0..bytes.len() {
        assert!(
            CmsgGmTicketCreate::decode_body(bytes.get(..length).unwrap(), 4).is_err(),
            "counted chat-log prefix {length}"
        );
    }
}

#[test]
fn ticket_create_minimum_is_thirty_bytes_and_has_no_unproven_body_cap() {
    let minimum = fixture(include_str!("fixtures/spec_059/ticket-create-minimum.hex"));
    assert_eq!(minimum.len(), 30);
    let ticket = CmsgGmTicketCreate::decode_body(&minimum, 64).unwrap();
    assert_eq!(ticket.needs_response_value(), 17);
    assert_eq!(ticket.message().as_bytes(), []);
    assert!(ticket.chat_log().is_none());

    let mut long_message = minimum.get(..16).unwrap().to_vec();
    long_message.extend(vec![b'x'; 10_241]);
    long_message.push(0);
    long_message.extend_from_slice(minimum.get(17..).unwrap());
    assert!(long_message.len() > 10_240);
    let ticket = CmsgGmTicketCreate::decode_body(&long_message, 64).unwrap();
    assert_eq!(ticket.message().as_bytes().len(), 10_241);
}

#[test]
fn ticket_create_preserves_raw_strings_and_response_words() {
    let minimum = fixture(include_str!("fixtures/spec_059/ticket-create-minimum.hex"));
    let mut response_one = minimum.clone();
    response_one
        .get_mut(17..21)
        .unwrap()
        .copy_from_slice(&1_u32.to_le_bytes());
    assert_eq!(
        CmsgGmTicketCreate::decode_body(&response_one, 64)
            .unwrap()
            .needs_response_value(),
        1
    );

    let mut raw_message = minimum.clone();
    raw_message.insert(16, 0xFF);
    let ticket = CmsgGmTicketCreate::decode_body(&raw_message, 64).unwrap();
    assert_eq!(ticket.message().as_bytes(), [0xFF]);

    let mut raw_response = minimum;
    raw_response
        .get_mut(17..21)
        .unwrap()
        .copy_from_slice(&u32::MAX.to_le_bytes());
    let ticket = CmsgGmTicketCreate::decode_body(&raw_response, 64).unwrap();
    assert_eq!(ticket.needs_response_value(), u32::MAX);
}

#[test]
fn ticket_create_rejects_chat_data_without_timestamp_rows() {
    let bytes = fixture(include_str!(
        "fixtures/spec_059/ticket-create-chat-log-abc.hex"
    ));
    assert!(matches!(
        CmsgGmTicketCreate::decode_body(&bytes, 64),
        Err(GameMasterError::ChatLogPresenceMismatch {
            timestamp_count: 0,
            expanded_size: 3
        })
    ));
}

#[test]
fn ticket_create_validates_chat_log_cstring_and_nonempty_rows() {
    let unterminated = fixture(include_str!(
        "fixtures/spec_059/ticket-create-chat-log-unterminated.hex"
    ));
    assert!(matches!(
        CmsgGmTicketCreate::decode_body(&unterminated, 64),
        Err(GameMasterError::Read(ReadError::MissingTerminator {
            offset: 0
        }))
    ));

    let empty = fixture(include_str!(
        "fixtures/spec_059/ticket-create-chat-log-empty-with-row.hex"
    ));
    assert!(matches!(
        CmsgGmTicketCreate::decode_body(&empty, 64),
        Err(GameMasterError::EmptyChatLogWithTimestamps { timestamp_count: 1 })
    ));

    let trailing = fixture(include_str!(
        "fixtures/spec_059/ticket-create-chat-log-trailing-data.hex"
    ));
    assert!(matches!(
        CmsgGmTicketCreate::decode_body(&trailing, 64),
        Err(GameMasterError::Read(ReadError::TrailingBytes {
            offset: 4,
            remaining: 1
        }))
    ));
}

#[test]
fn ticket_create_chat_log_is_bounded_and_declared_length_is_checked() {
    let bytes = fixture(include_str!(
        "fixtures/spec_059/ticket-create-chat-log-one-row.hex"
    ));
    let ticket = CmsgGmTicketCreate::decode_body(&bytes, 4).unwrap();
    assert_eq!(ticket.chat_log().unwrap().as_bytes(), b"abc");
    assert!(matches!(
        CmsgGmTicketCreate::decode_body(&bytes, 3),
        Err(GameMasterError::Envelope(EnvelopeError::Compression(
            CompressionError::OutputLimitExceeded { limit: 3 }
        )))
    ));

    let mut mismatch = bytes.clone();
    mismatch
        .get_mut(30..34)
        .unwrap()
        .copy_from_slice(&5_u32.to_le_bytes());
    assert!(matches!(
        CmsgGmTicketCreate::decode_body(&mismatch, 64),
        Err(GameMasterError::ExpandedSizeMismatch {
            declared: 5,
            actual: 4
        })
    ));

    let mut truncated_stream = bytes.clone();
    truncated_stream.pop();
    assert!(matches!(
        CmsgGmTicketCreate::decode_body(&truncated_stream, 64),
        Err(GameMasterError::Envelope(EnvelopeError::Compression(
            CompressionError::IncompleteStream
        )))
    ));

    let mut trailing_stream = bytes;
    trailing_stream.push(0xEE);
    assert!(matches!(
        CmsgGmTicketCreate::decode_body(&trailing_stream, 64),
        Err(GameMasterError::Envelope(EnvelopeError::Compression(
            CompressionError::TrailingInput { .. }
        )))
    ));
}

#[test]
fn ticket_create_rejects_zero_size_tail_invalid_more_help_and_infeasible_count() {
    let minimum = fixture(include_str!("fixtures/spec_059/ticket-create-minimum.hex"));
    let mut zero_size_tail = minimum.clone();
    zero_size_tail.push(0xEE);
    assert!(matches!(
        CmsgGmTicketCreate::decode_body(&zero_size_tail, 64),
        Err(GameMasterError::Read(ReadError::TrailingBytes {
            offset: 30,
            remaining: 1
        }))
    ));

    let mut invalid_more_help = fixture(include_str!(
        "fixtures/spec_059/ticket-create-empty-chat.hex"
    ));
    invalid_more_help[30] = 2;
    assert!(matches!(
        CmsgGmTicketCreate::decode_body(&invalid_more_help, 64),
        Err(GameMasterError::InvalidBoolean {
            field: "needs_more_help",
            value: 2
        })
    ));

    let mut infeasible_count = minimum;
    infeasible_count
        .get_mut(22..26)
        .unwrap()
        .copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(CmsgGmTicketCreate::decode_body(&infeasible_count, 64).is_err());
}
