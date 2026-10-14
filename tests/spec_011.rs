//! Public byte-level acceptance tests for SPEC-011 world framing.

use std::fmt::Debug;

use proptest::prelude::any;
use proptest::{prop_assert, prop_assert_eq, proptest};
use wrath_protocol::world::framing::{
    ClientFrame, FrameError, FramePrefix, PreparedClientFrame, PreparedServerFrame, ServerFrame,
    decode_client_frame, decode_client_prefix, decode_server_frame, decode_server_prefix,
};
use wrath_protocol::world::opcode::{ClientOpcode, ServerOpcode};

const CLIENT_CHAR_ENUM: &str = include_str!("fixtures/spec_011/client-char-enum.hex");
const CLIENT_HIGH_OPCODE: &str = include_str!("fixtures/spec_011/client-high-opcode.hex");
const CLIENT_MAX_HEADER: &str = include_str!("fixtures/spec_011/client-max-header.hex");
const SERVER_LOGOUT_COMPLETE: &str = include_str!("fixtures/spec_011/server-logout-complete.hex");
const SERVER_EXTENDED_8000: &str = include_str!("fixtures/spec_011/server-extended-8000.hex");
const SERVER_EXTENDED_NONMINIMAL: &str =
    include_str!("fixtures/spec_011/server-extended-nonminimal.hex");
const SERVER_EXTENDED_BODY: &str = include_str!("fixtures/spec_011/server-extended-body.hex");
const SERVER_SMALL_MAX_HEADER: &str = include_str!("fixtures/spec_011/server-small-max-header.hex");
const SERVER_EXTENDED_MAX_HEADER: &str =
    include_str!("fixtures/spec_011/server-extended-max-header.hex");
const CLIENT_SIZE_UNDERFLOW: &str = include_str!("fixtures/spec_011/client-size-underflow.hex");
const SERVER_SIZE_UNDERFLOW: &str = include_str!("fixtures/spec_011/server-size-underflow.hex");
const SERVER_EXTENDED_SIZE_UNDERFLOW: &str =
    include_str!("fixtures/spec_011/server-extended-size-underflow.hex");

#[expect(
    clippy::expect_used,
    reason = "checked-in independent fixtures contain valid hexadecimal octets"
)]
fn fixture(text: &str) -> Vec<u8> {
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture octet is hexadecimal"))
        .collect()
}

#[expect(
    clippy::expect_used,
    reason = "positive fixture operations must succeed for accepted literal bytes"
)]
fn must<T, E: Debug>(result: Result<T, E>) -> T {
    result.expect("fixture operation succeeds")
}

fn client_opcode_and_consumed(prefix: &FramePrefix<ClientFrame<'_>>) -> Option<(u32, usize)> {
    match prefix {
        FramePrefix::Complete { frame, consumed } => Some((frame.opcode().value(), *consumed)),
        FramePrefix::Incomplete { .. } => None,
    }
}

fn server_opcode_and_consumed(prefix: &FramePrefix<ServerFrame<'_>>) -> Option<(u16, usize)> {
    match prefix {
        FramePrefix::Complete { frame, consumed } => Some((frame.opcode().value(), *consumed)),
        FramePrefix::Incomplete { .. } => None,
    }
}

#[expect(
    clippy::expect_used,
    reason = "fixture stream contains a complete first frame by construction"
)]
fn must_some<T>(value: Option<T>) -> T {
    value.expect("complete fixture prefix")
}

#[test]
fn client_fixture_read_write_length_and_raw_opcode_are_exact() {
    let bytes = fixture(CLIENT_CHAR_ENUM);
    let frame = must(decode_client_frame(&bytes));
    assert_eq!(frame.opcode().value(), 0x37);
    assert_eq!(frame.body().len(), 0);
    assert_eq!(frame.header_len(), 6);
    assert_eq!(frame.wire_len(), 6);

    let prepared = must(PreparedClientFrame::new(ClientOpcode::new(0x37), &[]));
    assert_eq!(prepared.as_bytes(), bytes);
    assert_eq!(prepared.body_len(), 0);
    assert_eq!(prepared.header_len(), 6);
    assert_eq!(prepared.wire_len(), 6);
    assert!(prepared.storage_capacity() >= prepared.wire_len());
}

#[test]
fn client_high_opcode_bits_are_preserved_without_catalog_policy() {
    let bytes = fixture(CLIENT_HIGH_OPCODE);
    let frame = must(decode_client_frame(&bytes));
    assert_eq!(frame.opcode().value(), 0x0001_0000);
    let prepared = must(PreparedClientFrame::new(frame.opcode(), frame.body()));
    assert_eq!(prepared.as_bytes(), bytes);
}

#[test]
fn server_small_fixture_read_write_and_exact_metadata_are_independent() {
    let bytes = fixture(SERVER_LOGOUT_COMPLETE);
    let frame = must(decode_server_frame(&bytes));
    assert_eq!(frame.opcode().value(), 0x004D);
    assert_eq!(frame.body().len(), 0);
    assert_eq!(frame.header_len(), 4);
    assert_eq!(frame.wire_len(), 4);

    let prepared = must(PreparedServerFrame::new(ServerOpcode::new(0x004D), &[]));
    assert_eq!(prepared.as_bytes(), bytes);
    assert_eq!(prepared.body_len(), 0);
    assert_eq!(prepared.header_len(), 4);
    assert_eq!(prepared.wire_len(), 4);
    assert!(prepared.storage_capacity() >= prepared.wire_len());
}

#[test]
fn extended_server_header_clears_marker_and_matches_literal() {
    let header = fixture(SERVER_EXTENDED_8000);
    assert!(matches!(
        decode_server_prefix(&header),
        Ok(FramePrefix::Incomplete {
            minimum_total: 0x8003
        })
    ));

    let body = vec![0; 0x7FFE];
    let prepared = must(PreparedServerFrame::new(ServerOpcode::new(0x1234), &body));
    assert_eq!(prepared.as_bytes().get(..5), Some(header.as_slice()));
    assert_eq!(prepared.as_bytes().get(5..), Some(body.as_slice()));
    assert_eq!(prepared.header_len(), 5);
    assert_eq!(prepared.wire_len(), 0x8003);
    let frame = must(decode_server_frame(prepared.as_bytes()));
    assert_eq!(frame.opcode().value(), 0x1234);
    assert_eq!(frame.body(), body.as_slice());
    assert_eq!(frame.wire_len(), 0x8003);
}

#[test]
fn marked_nonminimal_server_header_is_accepted_but_writer_is_canonical() {
    let bytes = fixture(SERVER_EXTENDED_NONMINIMAL);
    let frame = must(decode_server_frame(&bytes));
    assert_eq!(frame.opcode().value(), 0x004D);
    assert_eq!(frame.header_len(), 5);
    assert_eq!(frame.body().len(), 0);
    assert_eq!(frame.wire_len(), 5);

    let prepared = must(PreparedServerFrame::new(ServerOpcode::new(0x004D), &[]));
    assert_eq!(prepared.header_len(), 4);
    assert_eq!(prepared.as_bytes(), fixture(SERVER_LOGOUT_COMPLETE));
}

#[test]
fn extended_nonempty_body_fixture_decodes_with_exact_metadata() {
    let bytes = fixture(SERVER_EXTENDED_BODY);
    let frame = must(decode_server_frame(&bytes));
    assert_eq!(frame.opcode().value(), 0x1234);
    assert_eq!(frame.header_len(), 5);
    assert_eq!(frame.body().len(), 3);
    assert_eq!(
        frame.body(),
        bytes.get(5..).expect("fixture body follows header")
    );
    assert_eq!(frame.wire_len(), 8);
}

#[test]
fn every_header_and_body_split_returns_incomplete_without_consumption() {
    let client = fixture(CLIENT_CHAR_ENUM);
    for split in 0..client.len() {
        let prefix = client.get(..split).expect("split is within fixture");
        let result = must(decode_client_prefix(prefix));
        assert!(
            matches!(result, FramePrefix::Incomplete { minimum_total } if minimum_total > split)
        );
    }

    let server = fixture(SERVER_LOGOUT_COMPLETE);
    for split in 0..server.len() {
        let prefix = server.get(..split).expect("split is within fixture");
        let result = must(decode_server_prefix(prefix));
        assert!(
            matches!(result, FramePrefix::Incomplete { minimum_total } if minimum_total > split)
        );
    }

    let extended = fixture(SERVER_EXTENDED_NONMINIMAL);
    for split in 0..extended.len() {
        let prefix = extended.get(..split).expect("split is within fixture");
        let result = must(decode_server_prefix(prefix));
        assert!(
            matches!(result, FramePrefix::Incomplete { minimum_total } if minimum_total > split)
        );
    }

    let extended_body = fixture(SERVER_EXTENDED_BODY);
    for split in 0..extended_body.len() {
        let prefix = extended_body
            .get(..split)
            .expect("split is within extended-body fixture");
        let result = must(decode_server_prefix(prefix));
        assert!(
            matches!(result, FramePrefix::Incomplete { minimum_total } if minimum_total > split)
        );
    }

    let client_body = must(PreparedClientFrame::new(
        ClientOpcode::new(0x1234),
        &[1, 2, 3],
    ));
    for split in 0..client_body.wire_len() {
        let prefix = client_body
            .as_bytes()
            .get(..split)
            .expect("split is within prepared client frame");
        assert!(matches!(
            must(decode_client_prefix(prefix)),
            FramePrefix::Incomplete { minimum_total } if minimum_total > split
        ));
    }

    let server_body = must(PreparedServerFrame::new(
        ServerOpcode::new(0x1234),
        &[1, 2, 3],
    ));
    for split in 0..server_body.wire_len() {
        let prefix = server_body
            .as_bytes()
            .get(..split)
            .expect("split is within prepared server frame");
        assert!(matches!(
            must(decode_server_prefix(prefix)),
            FramePrefix::Incomplete { minimum_total } if minimum_total > split
        ));
    }
}

#[test]
fn prefix_decode_consumes_one_of_concatenated_frames_and_exact_decode_rejects_tail() {
    let client = fixture(CLIENT_CHAR_ENUM);
    let mut client_stream = client.clone();
    client_stream.extend_from_slice(&client);
    let client_prefix = must(decode_client_prefix(&client_stream));
    let (client_opcode, consumed) = must_some(client_opcode_and_consumed(&client_prefix));
    assert_eq!(consumed, client.len());
    assert_eq!(client_opcode, 0x37);
    assert!(matches!(
        decode_client_frame(&client_stream),
        Err(FrameError::TrailingBytes {
            offset: 6,
            remaining: 6
        })
    ));

    let server = fixture(SERVER_LOGOUT_COMPLETE);
    let mut server_stream = server.clone();
    server_stream.extend_from_slice(&server);
    let server_prefix = must(decode_server_prefix(&server_stream));
    let (server_opcode, consumed) = must_some(server_opcode_and_consumed(&server_prefix));
    assert_eq!(consumed, server.len());
    assert_eq!(server_opcode, 0x004D);
    assert!(matches!(
        decode_server_frame(&server_stream),
        Err(FrameError::TrailingBytes {
            offset: 4,
            remaining: 4
        })
    ));

    let extended = fixture(SERVER_EXTENDED_BODY);
    let mut extended_stream = extended.clone();
    extended_stream.extend_from_slice(&server);
    let extended_prefix = must(decode_server_prefix(&extended_stream));
    let (extended_opcode, extended_consumed) =
        must_some(server_opcode_and_consumed(&extended_prefix));
    assert_eq!(extended_opcode, 0x1234);
    assert_eq!(extended_consumed, extended.len());
    assert!(matches!(
        decode_server_frame(&extended_stream),
        Err(FrameError::TrailingBytes {
            offset: 8,
            remaining: 4
        })
    ));
}

#[test]
fn malformed_declared_sizes_are_rejected_before_body_reads() {
    for size in 0..4_u16 {
        let mut bytes = fixture(CLIENT_SIZE_UNDERFLOW);
        let [high, low] = size.to_be_bytes();
        *bytes.get_mut(0).expect("client size high byte exists") = high;
        *bytes.get_mut(1).expect("client size low byte exists") = low;
        assert!(matches!(
            decode_client_prefix(&bytes),
            Err(FrameError::ClientSizeUnderflow { size: raw }) if raw == size
        ));
    }
    for size in 0..2_u16 {
        let mut bytes = fixture(SERVER_SIZE_UNDERFLOW);
        let [high, low] = size.to_be_bytes();
        *bytes.get_mut(0).expect("server size high byte exists") = high;
        *bytes.get_mut(1).expect("server size low byte exists") = low;
        assert!(matches!(
            decode_server_prefix(&bytes),
            Err(FrameError::ServerSizeUnderflow { size: raw }) if raw == u32::from(size)
        ));

        let mut extended = fixture(SERVER_EXTENDED_SIZE_UNDERFLOW);
        *extended.get_mut(2).expect("extended size low byte exists") =
            u8::try_from(size).expect("underflow test size fits u8");
        assert!(matches!(
            decode_server_prefix(&extended),
            Err(FrameError::ServerSizeUnderflow { size: raw }) if raw == u32::from(size)
        ));
    }

    assert!(matches!(
        decode_client_frame(&[0, 4]),
        Err(FrameError::Incomplete {
            minimum_total: 6,
            available: 2
        })
    ));
    assert!(matches!(
        decode_server_frame(&[0, 3, 0, 0]),
        Err(FrameError::Incomplete {
            minimum_total: 5,
            available: 4
        })
    ));
}

#[test]
fn client_and_server_size_boundaries_and_maximums_are_checked() {
    let client_body = vec![0xA5; 65_531];
    let client = must(PreparedClientFrame::new(
        ClientOpcode::new(u32::MAX),
        &client_body,
    ));
    assert_eq!(client.wire_len(), 65_537);
    assert_eq!(
        client.as_bytes().get(..6),
        Some(fixture(CLIENT_MAX_HEADER).as_slice())
    );
    let decoded_client = must(decode_client_frame(client.as_bytes()));
    assert_eq!(decoded_client.opcode().value(), u32::MAX);
    assert_eq!(decoded_client.body().len(), 65_531);
    assert!(matches!(
        PreparedClientFrame::new(ClientOpcode::new(0), &vec![0; 65_532]),
        Err(FrameError::ClientFrameTooLarge {
            body_length: 65_532,
            maximum: 65_531
        })
    ));

    let small_server_body = vec![0x5A; 32_765];
    let small = must(PreparedServerFrame::new(
        ServerOpcode::new(0x1234),
        &small_server_body,
    ));
    assert_eq!(small.header_len(), 4);
    assert_eq!(small.wire_len(), 32_769);
    assert_eq!(
        small.as_bytes().get(..4),
        Some(fixture(SERVER_SMALL_MAX_HEADER).as_slice())
    );
    let decoded_small = must(decode_server_frame(small.as_bytes()));
    assert_eq!(decoded_small.body().len(), 32_765);

    let threshold_body = vec![0; 32_766];
    let extended = must(PreparedServerFrame::new(
        ServerOpcode::new(0x1234),
        &threshold_body,
    ));
    assert_eq!(extended.header_len(), 5);
    assert_eq!(
        extended.as_bytes().get(..5),
        Some(fixture(SERVER_EXTENDED_8000).as_slice())
    );

    let maximum_body = vec![0; 8_388_605];
    let maximum = must(PreparedServerFrame::new(
        ServerOpcode::new(u16::MAX),
        &maximum_body,
    ));
    assert_eq!(maximum.wire_len(), 8_388_610);
    assert_eq!(
        maximum.as_bytes().get(..5),
        Some(fixture(SERVER_EXTENDED_MAX_HEADER).as_slice())
    );
    let decoded_maximum = must(decode_server_frame(maximum.as_bytes()));
    assert_eq!(decoded_maximum.opcode().value(), u16::MAX);
    assert_eq!(decoded_maximum.body().len(), 8_388_605);
    assert!(matches!(
        PreparedServerFrame::new(ServerOpcode::new(0), &vec![0; 8_388_606]),
        Err(FrameError::ServerFrameTooLarge {
            body_length: 8_388_606,
            maximum: 8_388_605
        })
    ));
}

proptest! {
    #[test]
    fn arbitrary_frame_prefixes_are_deterministic_and_never_overconsume(input in proptest::collection::vec(any::<u8>(), 0..256)) {
        let client_first = decode_client_prefix(&input);
        let client_second = decode_client_prefix(&input);
        prop_assert_eq!(format!("{client_first:?}"), format!("{client_second:?}"));
        if let Ok(FramePrefix::Complete { frame, consumed }) = client_first {
            prop_assert!(consumed <= input.len());
            prop_assert_eq!(frame.wire_len(), consumed);
            prop_assert_eq!(frame.header_len().checked_add(frame.body().len()), Some(consumed));
        }

        let server_first = decode_server_prefix(&input);
        let server_second = decode_server_prefix(&input);
        prop_assert_eq!(format!("{server_first:?}"), format!("{server_second:?}"));
        if let Ok(FramePrefix::Complete { frame, consumed }) = server_first {
            prop_assert!(consumed <= input.len());
            prop_assert_eq!(frame.wire_len(), consumed);
            prop_assert_eq!(frame.header_len().checked_add(frame.body().len()), Some(consumed));
        }
    }

    #[test]
    fn prepared_frames_decode_to_their_independently_supplied_fields(
        client_opcode in any::<u32>(),
        server_opcode in any::<u16>(),
        body in proptest::collection::vec(any::<u8>(), 0..512),
    ) {
        let client = must(PreparedClientFrame::new(ClientOpcode::new(client_opcode), &body));
        let decoded_client = must(decode_client_frame(client.as_bytes()));
        prop_assert_eq!(decoded_client.opcode().value(), client_opcode);
        prop_assert_eq!(decoded_client.body(), body.as_slice());
        prop_assert_eq!(decoded_client.wire_len(), client.wire_len());

        let server = must(PreparedServerFrame::new(ServerOpcode::new(server_opcode), &body));
        let decoded_server = must(decode_server_frame(server.as_bytes()));
        prop_assert_eq!(decoded_server.opcode().value(), server_opcode);
        prop_assert_eq!(decoded_server.body(), body.as_slice());
        prop_assert_eq!(decoded_server.wire_len(), server.wire_len());
    }
}
