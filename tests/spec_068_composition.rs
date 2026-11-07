//! SPEC-068 dispatch coverage for SPEC-013 composed server bodies.

use wrath_protocol::compression::{CompressionError, ZlibCompressionLevel};
use wrath_protocol::world::envelope::server_payload::{ServerPayloadError, ServerWorldPayload};
use wrath_protocol::world::envelope::{
    CompressedMoves, EnvelopeError, MiniMoveMessage, MultipleMoves, ServerDecodeContext,
    SmsgMultiplePackets, WorldDecodeLimits,
};
use wrath_protocol::world::framing::{
    DispatchError, MiniMoveDispatch, ServerWorldMessage, decode_mini_move_envelope,
    decode_mini_moves, decode_server_body, encode_mini_moves,
};
use wrath_protocol::world::messages::authentication::SmsgAddonInfo;
use wrath_protocol::world::messages::liveness::SmsgTriggerMovie;
use wrath_protocol::world::messages::object_update::SmsgUpdateObject;
use wrath_protocol::world::messages::warden::SmsgWardenData;
use wrath_protocol::world::opcode::{OpcodeError, ServerOpcode};

#[expect(
    clippy::unwrap_used,
    reason = "checked-in SPEC-068 literal fixtures contain valid hexadecimal octets"
)]
fn fixture(text: &str) -> Vec<u8> {
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).unwrap())
        .collect()
}

fn empty_context() -> ServerDecodeContext<'static> {
    ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    }
}

#[test]
fn compressed_update_object_dispatch_prepares_one_exact_server_body() {
    let body = fixture(include_str!(
        "fixtures/spec_013/compressed-update-empty.hex"
    ));
    let update_body = fixture(include_str!("fixtures/spec_013/update-empty.hex"));
    let limits = WorldDecodeLimits::new(update_body.len());
    let opcode = ServerOpcode::new(0x01F6);
    let decoded = decode_server_body(opcode, &body, &limits, &empty_context())
        .expect("SPEC-013 compressed object body routes into SPEC-026 codec");
    assert_eq!(
        decoded,
        ServerWorldMessage::Payload(ServerWorldPayload::SmsgCompressedUpdateObject(
            SmsgUpdateObject::decode_body(&update_body).expect("update fixture is valid"),
        ))
    );

    let prepared = decoded
        .prepare_body(ZlibCompressionLevel::None)
        .expect("typed compressed update prepares once");
    assert_eq!(prepared.opcode(), opcode);
    assert_eq!(prepared.body_len(), body.len());
    assert_eq!(prepared.body(), body);
    assert_eq!(prepared.into_body(), body);

    let too_small = WorldDecodeLimits::new(update_body.len() - 1);
    assert!(matches!(
        decode_server_body(opcode, &body, &too_small, &empty_context()),
        Err(DispatchError::ServerPayload(ServerPayloadError::Envelope(
            EnvelopeError::Compression(CompressionError::OutputLimitExceeded { limit: 3 })
        )))
    ));
}

#[test]
fn compressed_moves_dispatch_preserves_owner_records_and_output_limit() {
    let body = fixture(include_str!(
        "fixtures/spec_013/compressed-moves-packed-guid-boundaries.hex"
    ));
    let limits = WorldDecodeLimits::new(25);
    let opcode = ServerOpcode::new(0x02FB);
    let decoded = decode_server_body(opcode, &body, &limits, &empty_context())
        .expect("compressed movement body routes into bounded mini records");
    let ServerWorldMessage::Payload(ServerWorldPayload::SmsgCompressedMoves(moves)) = &decoded
    else {
        panic!("compressed-moves opcode retains its owning typed envelope");
    };
    assert_eq!(moves.moves().len(), 2);
    let prepared = decoded
        .prepare_body(ZlibCompressionLevel::None)
        .expect("compressed movement body prepares once");
    assert_eq!(prepared.opcode(), opcode);
    assert_eq!(prepared.body(), body);

    let too_small = WorldDecodeLimits::new(24);
    assert!(matches!(
        decode_server_body(opcode, &body, &too_small, &empty_context()),
        Err(DispatchError::ServerPayload(ServerPayloadError::Envelope(
            EnvelopeError::Compression(CompressionError::OutputLimitExceeded { limit: 24 })
        )))
    ));
}

#[test]
fn multiple_moves_dispatches_typed_children_and_encodes_inverse_records() {
    let body = fixture(include_str!(
        "fixtures/spec_068/smsg-multiple-moves-one-movie.hex"
    ));
    let limits = WorldDecodeLimits::new(1024);
    let decoded = decode_server_body(ServerOpcode::new(0x051E), &body, &limits, &empty_context())
        .expect("bounded movement envelope decodes");
    let children = decode_mini_move_envelope(decoded, &limits, &empty_context())
        .expect("known trigger-movie mini child routes to its typed codec");
    assert_eq!(
        children,
        [MiniMoveDispatch::Typed(ServerWorldMessage::Payload(
            ServerWorldPayload::SmsgTriggerMovie(SmsgTriggerMovie {
                movie_id: 0x1234_5678,
            }),
        ))]
    );

    let records = encode_mini_moves(children, ZlibCompressionLevel::None)
        .expect("typed mini child encodes to a bounded record");
    assert_eq!(
        MultipleMoves::new(records)
            .expect("one typed record fits movement envelope")
            .encode_body()
            .expect("movement envelope encodes exact bytes"),
        body
    );
}

#[test]
fn movement_child_context_cursor_spans_nested_and_sibling_records() {
    let addon_body = ServerWorldPayload::SmsgAddonInfo(SmsgAddonInfo::new(Vec::new(), Vec::new()))
        .encode_body(ZlibCompressionLevel::None)
        .expect("empty addon response encodes");
    let nested = SmsgMultiplePackets::try_new(vec![vec![ServerWorldPayload::SmsgAddonInfo(
        SmsgAddonInfo::new(Vec::new(), Vec::new()),
    )]])
    .expect("addon payload fits compound envelope")
    .encode_body(ZlibCompressionLevel::None)
    .expect("nested addon envelope encodes");
    let movement_body = fixture(include_str!(
        "fixtures/spec_068/smsg-multiple-moves-context-addons.hex"
    ));
    let movement = decode_server_body(
        ServerOpcode::new(0x051E),
        &movement_body,
        &WorldDecodeLimits::new(1024),
        &empty_context(),
    )
    .expect("movement fixture envelope decodes");
    let context = ServerDecodeContext {
        expected_addon_counts: &[0, 0],
        kick_reason_contexts: &[],
    };
    let children = decode_mini_move_envelope(movement, &WorldDecodeLimits::new(1024), &context)
        .expect("nested and sibling records share one ordered context cursor");
    assert_eq!(children.len(), 2);
    assert!(matches!(
        children.first(),
        Some(MiniMoveDispatch::Typed(
            ServerWorldMessage::MultiplePackets(_)
        ))
    ));
    assert!(matches!(
        children.get(1),
        Some(MiniMoveDispatch::Typed(ServerWorldMessage::Payload(
            ServerWorldPayload::SmsgAddonInfo(_)
        )))
    ));

    let records = encode_mini_moves(children, ZlibCompressionLevel::None)
        .expect("nested and sibling typed children encode");
    assert_eq!(records.len(), 2);
    assert_eq!(
        records.first().map(MiniMoveMessage::body),
        Some(nested.as_slice())
    );
    assert_eq!(
        records.get(1).map(MiniMoveMessage::body),
        Some(addon_body.as_slice())
    );
}

#[test]
fn mini_move_unknowns_preserve_bytes_and_known_failures_stay_typed() {
    let unknown_body = fixture(include_str!(
        "fixtures/spec_068/smsg-multiple-moves-unknown-child.hex"
    ));
    let unknown = decode_server_body(
        ServerOpcode::new(0x051E),
        &unknown_body,
        &WorldDecodeLimits::new(1024),
        &empty_context(),
    )
    .expect("movement envelope with unknown child remains decodable");
    let direct_records = match &unknown {
        ServerWorldMessage::Payload(ServerWorldPayload::SmsgMultipleMoves(moves)) => {
            moves.moves().to_vec()
        }
        _ => Vec::new(),
    };
    let direct_children = decode_mini_moves(
        direct_records,
        &WorldDecodeLimits::new(1024),
        &empty_context(),
    )
    .expect("raw-record dispatch returns unknown child");
    let children =
        decode_mini_move_envelope(unknown, &WorldDecodeLimits::new(1024), &empty_context())
            .expect("unknown child retains bounded raw record");
    assert_eq!(direct_children, children);
    assert!(matches!(
        children.as_slice(),
        [MiniMoveDispatch::Unknown(_)]
    ));
    let records = encode_mini_moves(children, ZlibCompressionLevel::None)
        .expect("unknown child record is preserved exactly");
    assert_eq!(
        MultipleMoves::new(records)
            .expect("unknown record remains representable")
            .encode_body()
            .expect("unknown movement envelope encodes"),
        unknown_body
    );

    for child_opcode in [0x0003, 0x043D, 0x01ED] {
        let record = MiniMoveMessage::new(ServerOpcode::new(child_opcode), Vec::new())
            .expect("empty child body fits mini-record width");
        let body = MultipleMoves::new(vec![record])
            .expect("known child fits movement envelope")
            .encode_body()
            .expect("movement envelope encodes");
        let movement = decode_server_body(
            ServerOpcode::new(0x051E),
            &body,
            &WorldDecodeLimits::new(1024),
            &empty_context(),
        )
        .expect("outer movement envelope decodes independently of child routing");
        let error =
            decode_mini_move_envelope(movement, &WorldDecodeLimits::new(1024), &empty_context())
                .expect_err("known child errors are not silently raw-forwarded");
        if child_opcode == 0x0003 {
            assert!(matches!(
                error,
                DispatchError::MiniMoveChild {
                    opcode,
                    source,
                    ..
                } if opcode.value() == child_opcode
                    && matches!(source.as_ref(), DispatchError::Opcode(OpcodeError::KnownUnimplemented { .. }))
            ));
        } else if child_opcode == 0x043D {
            assert!(matches!(
                error,
                DispatchError::MiniMoveChild {
                    opcode,
                    source,
                    ..
                } if opcode.value() == child_opcode
                    && matches!(source.as_ref(), DispatchError::ServerPayload(ServerPayloadError::Calendar(_)))
            ));
        } else {
            assert!(matches!(
                error,
                DispatchError::MiniMoveChild {
                    opcode,
                    source,
                    ..
                } if opcode.value() == child_opcode
                    && matches!(source.as_ref(), DispatchError::Opcode(OpcodeError::WrongDirection { .. }))
            ));
        }
    }
}

#[test]
fn compressed_compound_children_are_terminal_on_decode_and_construction() {
    let terminal_payloads = [
        (
            0x01F6,
            ServerWorldPayload::SmsgCompressedUpdateObject(
                SmsgUpdateObject::try_new(Vec::new()).expect("empty update is valid"),
            ),
            include_str!("fixtures/spec_013/compressed-update-empty.hex"),
        ),
        (
            0x02FB,
            ServerWorldPayload::SmsgCompressedMoves(
                CompressedMoves::new(Vec::new()).expect("empty movement record list is valid"),
            ),
            include_str!("fixtures/spec_013/compressed-moves-empty.hex"),
        ),
    ];
    let sibling_opcode = ServerWorldPayload::SmsgLogoutComplete(
        wrath_protocol::world::messages::liveness::SmsgLogoutComplete::new(),
    )
    .opcode()
    .value()
    .to_le_bytes();

    for (raw_opcode, payload, compressed_fixture) in terminal_payloads {
        let mut raw_body = ServerOpcode::new(raw_opcode).value().to_le_bytes().to_vec();
        raw_body.extend_from_slice(&fixture(compressed_fixture));
        raw_body.extend_from_slice(&sibling_opcode);
        assert!(matches!(
            SmsgMultiplePackets::decode_body_with_context(
                &raw_body,
                &WorldDecodeLimits::new(1024),
                &empty_context(),
            ),
            Err(EnvelopeError::MultiplePacketsChild {
                opcode,
                source,
                ..
            }) if opcode.value() == raw_opcode
                && matches!(source.as_ref(), ServerPayloadError::Envelope(
                    EnvelopeError::Compression(CompressionError::TrailingInput { trailing_bytes: 2 })
                ))
        ));

        assert!(matches!(
            SmsgMultiplePackets::try_new(vec![
                vec![
                    payload,
                    ServerWorldPayload::SmsgLogoutComplete(
                        wrath_protocol::world::messages::liveness::SmsgLogoutComplete::new(),
                    ),
                ],
            ]),
            Err(EnvelopeError::SuffixConsumerNotLast { opcode, .. })
                if opcode.value() == raw_opcode
        ));
    }
}

#[test]
fn mini_move_encoding_enforces_u8_boundary_and_envelope_adapter_type() {
    let maximum = ServerWorldMessage::Payload(ServerWorldPayload::SmsgWardenData(
        SmsgWardenData::new(vec![0; 253]),
    ));
    let encoded = encode_mini_moves(
        vec![MiniMoveDispatch::Typed(maximum)],
        ZlibCompressionLevel::None,
    )
    .expect("253-byte body and u16 opcode fit maximum u8 record length");
    let maximum_record = encoded.first().expect("one record was prepared");
    assert_eq!(maximum_record.wire_length(), u8::MAX);
    assert_eq!(maximum_record.body().len(), 253);

    let too_long = ServerWorldMessage::Payload(ServerWorldPayload::SmsgWardenData(
        SmsgWardenData::new(vec![0; 254]),
    ));
    assert!(matches!(
        encode_mini_moves(
            vec![MiniMoveDispatch::Typed(too_long)],
            ZlibCompressionLevel::None,
        ),
        Err(DispatchError::MiniMoveEncode {
            opcode,
            source,
            ..
        }) if opcode.value() == 0x02E6
            && matches!(source.as_ref(), DispatchError::Envelope(
                EnvelopeError::MiniMoveTooLong { body_length: 254, maximum: 253 }
            ))
    ));

    assert!(matches!(
        decode_mini_move_envelope(
            ServerWorldMessage::Payload(ServerWorldPayload::SmsgWardenData(
                SmsgWardenData::new(Vec::new()),
            )),
            &WorldDecodeLimits::new(1024),
            &empty_context(),
        ),
        Err(DispatchError::NotMiniMoveEnvelope { opcode }) if opcode.value() == 0x02E6
    ));
}

proptest::proptest! {
    #[test]
    fn arbitrary_valid_mini_records_never_panic(
        records in proptest::collection::vec(
            (
                proptest::arbitrary::any::<u16>(),
                proptest::collection::vec(proptest::arbitrary::any::<u8>(), 0..=253),
            ),
            0..=16,
        ),
    ) {
        let records: Vec<_> = records
            .into_iter()
            .map(|(opcode, body)| {
                MiniMoveMessage::new(ServerOpcode::new(opcode), body)
                    .expect("generated record body fits its u8 wire length")
            })
            .collect();
        let context = empty_context();
        drop(decode_mini_moves(
            records,
            &WorldDecodeLimits::new(1024),
            &context,
        ));
    }
}
