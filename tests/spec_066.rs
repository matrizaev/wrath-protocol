//! SPEC-066 exact-byte, resolver, and encrypted-frame tests for redirect/control bodies.

use wrath_protocol::codec::ReadError;
use wrath_protocol::crypto::header::{
    ClientHeaderCrypto, ClientHeaderEncrypter, ServerHeaderEncrypter, ServerHeaderSeed,
};
use wrath_protocol::crypto::login::CanonicalUsername;
use wrath_protocol::types::{PrimitiveError, WireCString};
use wrath_protocol::world::framing::{
    FrameError, PreparedClientFrame, PreparedServerFrame, seal_client_frame, seal_server_frame,
};
use wrath_protocol::world::messages::redirection::{
    CmsgRedirectionAuthProof, CmsgRedirectionFailed, CmsgSuspendCommsAck, RedirectionError,
    SmsgForceSendQueuedPackets, SmsgRedirectClient, SmsgSuspendComms,
};
use wrath_protocol::world::opcode::{
    ClientOpcode, CodecStatus, DirectionClaim, OpcodeError, OpcodeValue, PacketDirection,
    ServerOpcode, opcode_info, resolve_client_opcode, resolve_server_opcode,
};

#[expect(
    clippy::unwrap_used,
    reason = "checked-in SPEC-066 fixture text contains valid hexadecimal octets"
)]
fn fixture(text: &str) -> Vec<u8> {
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).unwrap())
        .collect()
}

#[expect(
    clippy::expect_used,
    reason = "prefix lengths are constructed within the fixture boundary"
)]
fn assert_truncated_prefixes<T>(
    bytes: &[u8],
    decode: impl Fn(&[u8]) -> Result<T, RedirectionError>,
) {
    for prefix_length in 0..bytes.len() {
        let prefix = bytes
            .get(..prefix_length)
            .expect("prefix length is bounded by fixture length");
        assert!(matches!(
            decode(prefix),
            Err(RedirectionError::Read(ReadError::Truncated { .. }))
        ));
    }
}

#[expect(
    clippy::expect_used,
    reason = "each auth prefix length is bounded by its fixture"
)]
fn assert_auth_truncated_prefixes(bytes: &[u8]) {
    for prefix_length in 0..bytes.len() {
        let prefix = bytes
            .get(..prefix_length)
            .expect("auth prefix length stays within fixture");
        let result = CmsgRedirectionAuthProof::decode_body(prefix);
        assert!(
            matches!(
                result,
                Err(RedirectionError::Primitive(PrimitiveError::Read(
                    ReadError::Truncated { .. } | ReadError::MissingTerminator { .. }
                )) | RedirectionError::Read(ReadError::Truncated { .. }))
            ),
            "auth prefix length {prefix_length}: {result:?}"
        );
    }
}

fn assert_trailing_byte<T>(bytes: &[u8], decode: impl Fn(&[u8]) -> Result<T, RedirectionError>) {
    let mut with_trailing_byte = bytes.to_vec();
    with_trailing_byte.push(0xEE);
    assert!(matches!(
        decode(&with_trailing_byte),
        Err(RedirectionError::Read(ReadError::TrailingBytes { .. }))
    ));
}

#[test]
fn redirect_client_independent_fixtures_preserve_field_order_and_raw_proof() {
    let bytes = fixture(include_str!("fixtures/spec_066/redirect-client.hex"));
    let decoded = SmsgRedirectClient::decode_body(&bytes).unwrap();
    assert_eq!(decoded.ip_address, 0x1234_5678);
    assert_eq!(decoded.port, 0x9ABC);
    assert_eq!(decoded.redirect_key, 0xD3E4_F5A6);
    let expected_proof = [
        0x01, 0x23, 0x45, 0x67, 0x89, 0xAB, 0xCD, 0xEF, 0x10, 0x32, 0x54, 0x76, 0x98, 0xBA, 0xDC,
        0xFE, 0x0F, 0x1E, 0x2D, 0x3C,
    ];
    assert_eq!(decoded.proof, expected_proof);
    assert_eq!(decoded.encoded_body_len().unwrap(), 30);
    assert_eq!(decoded.encode_body().unwrap(), bytes);

    let independently_constructed = SmsgRedirectClient {
        ip_address: 0x1234_5678,
        port: 0x9ABC,
        redirect_key: 0xD3E4_F5A6,
        proof: expected_proof,
    };
    assert_eq!(independently_constructed.encode_body().unwrap(), bytes);
    assert_eq!(
        independently_constructed.encoded_body_len().unwrap(),
        bytes.len()
    );

    let max_bytes = fixture(include_str!(
        "fixtures/spec_066/redirect-client-all-max.hex"
    ));
    let max_decoded = SmsgRedirectClient::decode_body(&max_bytes).unwrap();
    assert_eq!(max_decoded.ip_address, u32::MAX);
    assert_eq!(max_decoded.port, u16::MAX);
    assert_eq!(max_decoded.redirect_key, u32::MAX);
    assert_eq!(max_decoded.proof, [u8::MAX; 20]);
    assert_eq!(max_decoded.encoded_body_len().unwrap(), 30);
    assert_eq!(max_decoded.encode_body().unwrap(), max_bytes);
    assert_eq!(
        SmsgRedirectClient {
            ip_address: u32::MAX,
            port: u16::MAX,
            redirect_key: u32::MAX,
            proof: [u8::MAX; 20],
        }
        .encode_body()
        .unwrap(),
        max_bytes
    );

    assert_truncated_prefixes(&bytes, SmsgRedirectClient::decode_body);
    assert_truncated_prefixes(&max_bytes, SmsgRedirectClient::decode_body);
    assert_trailing_byte(&bytes, SmsgRedirectClient::decode_body);
    assert_trailing_byte(&max_bytes, SmsgRedirectClient::decode_body);
}

#[test]
fn redirection_failed_fixture_preserves_raw_key_and_exact_body() {
    let bytes = fixture(include_str!("fixtures/spec_066/redirection-failed.hex"));
    let decoded = CmsgRedirectionFailed::decode_body(&bytes).unwrap();
    assert_eq!(decoded.redirect_key, 0xD3E4_F5A6);
    assert_eq!(decoded.encoded_body_len().unwrap(), 4);
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_eq!(
        CmsgRedirectionFailed {
            redirect_key: 0xD3E4_F5A6,
        }
        .encode_body()
        .unwrap(),
        bytes
    );
    assert_truncated_prefixes(&bytes, CmsgRedirectionFailed::decode_body);
    assert_trailing_byte(&bytes, CmsgRedirectionFailed::decode_body);
}

#[test]
fn suspend_comms_fixture_preserves_zero_serial_and_exact_body() {
    let bytes = fixture(include_str!("fixtures/spec_066/suspend-comms-zero.hex"));
    let decoded = SmsgSuspendComms::decode_body(&bytes).unwrap();
    assert_eq!(decoded.serial, 0);
    assert_eq!(decoded.encoded_body_len().unwrap(), 4);
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_eq!(SmsgSuspendComms { serial: 0 }.encode_body().unwrap(), bytes);
    assert_truncated_prefixes(&bytes, SmsgSuspendComms::decode_body);
    assert_trailing_byte(&bytes, SmsgSuspendComms::decode_body);
}

#[test]
fn suspend_comms_ack_fixture_preserves_max_serial_and_exact_body() {
    let bytes = fixture(include_str!("fixtures/spec_066/suspend-comms-ack-max.hex"));
    let decoded = CmsgSuspendCommsAck::decode_body(&bytes).unwrap();
    assert_eq!(decoded.serial, u32::MAX);
    assert_eq!(decoded.encoded_body_len().unwrap(), 4);
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_eq!(
        CmsgSuspendCommsAck { serial: u32::MAX }
            .encode_body()
            .unwrap(),
        bytes
    );
    assert_truncated_prefixes(&bytes, CmsgSuspendCommsAck::decode_body);
    assert_trailing_byte(&bytes, CmsgSuspendCommsAck::decode_body);
}

#[test]
fn force_send_queued_packets_is_active_empty_body_only() {
    let bytes = fixture(include_str!(
        "fixtures/spec_066/force-send-queued-empty.hex"
    ));
    let decoded = SmsgForceSendQueuedPackets::decode_body(&bytes).unwrap();
    assert_eq!(decoded.encoded_body_len().unwrap(), 0);
    assert_eq!(decoded.encode_body().unwrap(), Vec::<u8>::new());
    assert_eq!(
        SmsgForceSendQueuedPackets.encode_body().unwrap(),
        Vec::<u8>::new()
    );
    assert!(matches!(
        SmsgForceSendQueuedPackets::decode_body(&[0xEE]),
        Err(RedirectionError::Read(ReadError::TrailingBytes {
            offset: 0,
            remaining: 1
        }))
    ));
}

#[expect(
    clippy::expect_used,
    clippy::unwrap_used,
    reason = "test inputs name known catalog rows and their admitted direction"
)]
fn assert_catalogued_client_codec(opcode: u32, canonical_name: &str) {
    let info = opcode_info(opcode).expect("SPEC-066 opcode remains in catalog");
    assert_eq!(info.canonical_name(), canonical_name);
    assert_eq!(info.codec_status(), CodecStatus::Implemented);
    assert_eq!(
        info.direction().client_to_server(),
        DirectionClaim::Catalogued
    );
    assert_eq!(
        info.direction().server_to_client(),
        DirectionClaim::NotIndicated
    );
    assert_eq!(
        resolve_client_opcode(ClientOpcode::new(opcode)).unwrap(),
        info
    );
    let server_opcode = u16::try_from(opcode).unwrap();
    assert!(matches!(
        resolve_server_opcode(ServerOpcode::new(server_opcode)),
        Err(OpcodeError::WrongDirection {
            opcode: OpcodeValue::Server(raw),
            canonical_name: found_name,
            direction: PacketDirection::ServerToClient,
            evidence,
        }) if raw.value() == server_opcode
            && found_name == canonical_name
            && evidence == info.direction()
    ));
}

#[expect(
    clippy::expect_used,
    clippy::unwrap_used,
    reason = "test inputs name known catalog rows and their admitted direction"
)]
fn assert_catalogued_server_codec(opcode: u16, canonical_name: &str) {
    let info = opcode_info(u32::from(opcode)).expect("SPEC-066 opcode remains in catalog");
    assert_eq!(info.canonical_name(), canonical_name);
    assert_eq!(info.codec_status(), CodecStatus::Implemented);
    assert_eq!(
        info.direction().server_to_client(),
        DirectionClaim::Catalogued
    );
    assert_eq!(
        info.direction().client_to_server(),
        DirectionClaim::NotIndicated
    );
    assert_eq!(
        resolve_server_opcode(ServerOpcode::new(opcode)).unwrap(),
        info
    );
    assert!(matches!(
        resolve_client_opcode(ClientOpcode::new(u32::from(opcode))),
        Err(OpcodeError::WrongDirection {
            opcode: OpcodeValue::Client(raw),
            canonical_name: found_name,
            direction: PacketDirection::ClientToServer,
            evidence,
        }) if raw.value() == u32::from(opcode)
            && found_name == canonical_name
            && evidence == info.direction()
    ));
}

#[test]
fn redirect_and_control_opcodes_resolve_only_in_native_body_directions() {
    assert_catalogued_server_codec(SmsgRedirectClient::OPCODE, "SMSG_REDIRECT_CLIENT");
    assert_catalogued_client_codec(CmsgRedirectionFailed::OPCODE, "CMSG_REDIRECTION_FAILED");
    assert_catalogued_server_codec(SmsgSuspendComms::OPCODE, "SMSG_SUSPEND_COMMS");
    assert_catalogued_client_codec(CmsgSuspendCommsAck::OPCODE, "CMSG_SUSPEND_COMMS_ACK");
    assert_catalogued_client_codec(
        CmsgRedirectionAuthProof::OPCODE,
        "CMSG_REDIRECTION_AUTH_PROOF",
    );
    assert_catalogued_server_codec(
        SmsgForceSendQueuedPackets::OPCODE,
        "SMSG_FORCE_SEND_QUEUED_PACKETS",
    );
}

#[test]
fn auth_continued_session_fixtures_preserve_raw_account_proof_and_digest() {
    let bytes = fixture(include_str!("fixtures/spec_066/auth-continued-session.hex"));
    let decoded = CmsgRedirectionAuthProof::decode_body(&bytes).unwrap();
    assert_eq!(decoded.account.as_bytes(), b"AqZ-7");
    assert_eq!(decoded.proof_of_work, 0x0123_4567_89AB_CDEF);
    assert_eq!(
        decoded.digest,
        [
            0x11, 0x32, 0x53, 0x74, 0x95, 0xB6, 0xD7, 0xF8, 0x19, 0x3A, 0x5B, 0x7C, 0x9D, 0xBE,
            0xDF, 0xF0, 0x10, 0x31, 0x52, 0x73,
        ]
    );
    assert_eq!(decoded.encoded_body_len().unwrap(), 34);
    assert_eq!(decoded.encode_body().unwrap(), bytes);

    let independently_constructed = CmsgRedirectionAuthProof {
        account: WireCString::try_from_bytes(b"AqZ-7").unwrap(),
        proof_of_work: 0x0123_4567_89AB_CDEF,
        digest: [
            0x11, 0x32, 0x53, 0x74, 0x95, 0xB6, 0xD7, 0xF8, 0x19, 0x3A, 0x5B, 0x7C, 0x9D, 0xBE,
            0xDF, 0xF0, 0x10, 0x31, 0x52, 0x73,
        ],
    };
    assert_eq!(independently_constructed.encode_body().unwrap(), bytes);
    assert_eq!(
        independently_constructed.encoded_body_len().unwrap(),
        bytes.len()
    );
    assert_auth_truncated_prefixes(&bytes);

    let empty_bytes = fixture(include_str!("fixtures/spec_066/auth-empty-account.hex"));
    let empty_decoded = CmsgRedirectionAuthProof::decode_body(&empty_bytes).unwrap();
    assert_eq!(empty_decoded.account.as_bytes(), b"");
    assert_eq!(empty_decoded.proof_of_work, 0);
    assert_eq!(empty_decoded.digest, [0; 20]);
    assert_eq!(empty_decoded.encoded_body_len().unwrap(), 29);
    assert_eq!(empty_decoded.encode_body().unwrap(), empty_bytes);
    assert_eq!(
        CmsgRedirectionAuthProof {
            account: WireCString::default(),
            proof_of_work: 0,
            digest: [0; 20],
        }
        .encode_body()
        .unwrap(),
        empty_bytes
    );
    assert_auth_truncated_prefixes(&empty_bytes);
}

#[test]
fn auth_continued_session_rejects_missing_terminator_short_suffix_and_trailing_data() {
    let no_terminator = fixture(include_str!("fixtures/spec_066/auth-no-terminator.hex"));
    assert!(matches!(
        CmsgRedirectionAuthProof::decode_body(&no_terminator),
        Err(RedirectionError::Primitive(PrimitiveError::Read(
            ReadError::MissingTerminator { offset: 0 }
        )))
    ));

    let short_suffix = fixture(include_str!("fixtures/spec_066/auth-short-suffix.hex"));
    assert!(matches!(
        CmsgRedirectionAuthProof::decode_body(&short_suffix),
        Err(RedirectionError::Primitive(PrimitiveError::Read(
            ReadError::Truncated {
                offset: 0,
                needed: 29,
                remaining: 28
            }
        )))
    ));

    let trailing = fixture(include_str!("fixtures/spec_066/auth-trailing-byte.hex"));
    assert!(matches!(
        CmsgRedirectionAuthProof::decode_body(&trailing),
        Err(RedirectionError::Read(ReadError::TrailingBytes {
            offset: 34,
            remaining: 1
        }))
    ));
    assert!(matches!(
        WireCString::try_from_bytes(b"acct\0suffix"),
        Err(PrimitiveError::InteriorNul { offset: 4 })
    ));
}

#[test]
fn auth_continued_session_preserves_non_utf8_account_bytes() {
    let message = CmsgRedirectionAuthProof {
        account: WireCString::try_from_bytes(&[0xFF, 0x80, b'X']).unwrap(),
        proof_of_work: u64::MAX,
        digest: [0xA5; 20],
    };
    let body = message.encode_body().unwrap();
    assert_eq!(body.get(..4), Some(&[0xFF, 0x80, b'X', 0][..]));
    let decoded = CmsgRedirectionAuthProof::decode_body(&body).unwrap();
    assert_eq!(decoded.account.as_bytes(), [0xFF, 0x80, b'X']);
    assert_eq!(decoded.proof_of_work, u64::MAX);
    assert_eq!(decoded.digest, [0xA5; 20]);
    assert_eq!(decoded.encode_body().unwrap(), body);
}

#[test]
fn auth_body_length_is_unbounded_by_frame_limit_but_preparation_enforces_it() {
    let maximum_account = WireCString::try_from(vec![b'a'; 65_502]).unwrap();
    let maximum_message = CmsgRedirectionAuthProof {
        account: maximum_account,
        proof_of_work: 0,
        digest: [0; 20],
    };
    let maximum_body = maximum_message.encode_body().unwrap();
    assert_eq!(maximum_body.len(), 65_531);
    assert_eq!(maximum_message.encoded_body_len().unwrap(), 65_531);
    let prepared = PreparedClientFrame::new(
        ClientOpcode::new(CmsgRedirectionAuthProof::OPCODE),
        &maximum_body,
    )
    .unwrap();
    assert_eq!(prepared.body_len(), 65_531);
    assert_eq!(prepared.wire_len(), 65_537);
    assert_eq!(prepared.as_bytes().get(..2), Some(&[0xFF, 0xFF][..]));

    let over_limit_message = CmsgRedirectionAuthProof {
        account: WireCString::try_from(vec![b'a'; 65_503]).unwrap(),
        proof_of_work: 0,
        digest: [0; 20],
    };
    let over_limit_body = over_limit_message.encode_body().unwrap();
    assert_eq!(over_limit_body.len(), 65_532);
    assert!(matches!(
        PreparedClientFrame::new(
            ClientOpcode::new(CmsgRedirectionAuthProof::OPCODE),
            &over_limit_body
        ),
        Err(FrameError::ClientFrameTooLarge {
            body_length: 65_532,
            maximum: 65_531
        })
    ));
}

#[test]
fn retained_catalog_candidates_resolve_as_unimplemented_or_wrong_direction() {
    for (opcode, name) in [
        (0x0033_u32, "CMSG_AUTH_SRP6_BEGIN"),
        (0x0034, "CMSG_AUTH_SRP6_PROOF"),
        (0x0035, "CMSG_AUTH_SRP6_RECODE"),
        (0x0513, "CMSG_DROP_NEW_CONNECTION"),
    ] {
        let info = opcode_info(opcode).unwrap();
        assert_eq!(info.canonical_name(), name);
        assert_eq!(info.codec_status(), CodecStatus::Unimplemented);
        assert_eq!(
            info.direction().client_to_server(),
            DirectionClaim::Catalogued
        );
        assert_eq!(
            info.direction().server_to_client(),
            DirectionClaim::NotIndicated
        );
        assert!(matches!(
            resolve_client_opcode(ClientOpcode::new(opcode)),
            Err(OpcodeError::KnownUnimplemented {
                opcode: OpcodeValue::Client(raw),
                canonical_name,
                direction: PacketDirection::ClientToServer
            }) if raw.value() == opcode && canonical_name == name
        ));
        let server_opcode = u16::try_from(opcode).unwrap();
        assert!(matches!(
            resolve_server_opcode(ServerOpcode::new(server_opcode)),
            Err(OpcodeError::WrongDirection {
                opcode: OpcodeValue::Server(raw),
                canonical_name,
                direction: PacketDirection::ServerToClient,
                evidence
            }) if raw.value() == server_opcode
                && canonical_name == name
                && evidence == info.direction()
        ));
    }

    let info = opcode_info(0x0039).unwrap();
    assert_eq!(info.canonical_name(), "SMSG_AUTH_SRP6_RESPONSE");
    assert_eq!(info.codec_status(), CodecStatus::Unimplemented);
    assert_eq!(
        info.direction().server_to_client(),
        DirectionClaim::Catalogued
    );
    assert_eq!(
        info.direction().client_to_server(),
        DirectionClaim::NotIndicated
    );
    assert!(matches!(
        resolve_server_opcode(ServerOpcode::new(0x0039)),
        Err(OpcodeError::KnownUnimplemented {
            opcode: OpcodeValue::Server(raw),
            canonical_name: "SMSG_AUTH_SRP6_RESPONSE",
            direction: PacketDirection::ServerToClient
        }) if raw.value() == 0x0039
    ));
    assert!(matches!(
        resolve_client_opcode(ClientOpcode::new(0x0039)),
        Err(OpcodeError::WrongDirection {
            opcode: OpcodeValue::Client(raw),
            canonical_name: "SMSG_AUTH_SRP6_RESPONSE",
            direction: PacketDirection::ClientToServer,
            evidence
        }) if raw.value() == 0x0039 && evidence == info.direction()
    ));
}

#[expect(
    clippy::expect_used,
    reason = "test crypto setup uses fixed public inputs and dependency public APIs"
)]
fn frame_header_encrypters() -> (ClientHeaderEncrypter, ServerHeaderEncrypter) {
    let username = CanonicalUsername::try_from("TEST").expect("TEST is a valid username");
    let key: [u8; 40] = fixture(include_str!("fixtures/spec_012/session-key.hex"))
        .try_into()
        .expect("SPEC-012 key fixture has 40 bytes");
    let server_seed = ServerHeaderSeed::new();
    let (proof, client_crypto) = ClientHeaderCrypto::new(&username, key, server_seed.value());
    let server_crypto = server_seed
        .verify(&username, key, *proof.proof(), proof.client_seed())
        .expect("matching public proof establishes paired test ciphers");
    let (client_encrypter, _) = client_crypto.split();
    let (server_encrypter, _) = server_crypto.split();
    (client_encrypter, server_encrypter)
}

#[test]
fn sequential_server_frames_seal_only_headers_and_preserve_bodies() {
    let expected_headers = fixture(include_str!(
        "fixtures/spec_066/server-frame-header-cipher.hex"
    ));
    let redirect_body = fixture(include_str!("fixtures/spec_066/redirect-client.hex"));
    let suspend_body = fixture(include_str!("fixtures/spec_066/suspend-comms-zero.hex"));
    let resume_body = fixture(include_str!(
        "fixtures/spec_066/force-send-queued-empty.hex"
    ));
    let cases = [
        (SmsgRedirectClient::OPCODE, redirect_body, 30_usize),
        (SmsgSuspendComms::OPCODE, suspend_body, 4),
        (SmsgForceSendQueuedPackets::OPCODE, resume_body, 0),
    ];
    let (_, mut encrypter) = frame_header_encrypters();
    let mut offset = 0_usize;
    let mut total_wire_len = 0_usize;
    for (opcode, body, expected_body_len) in cases {
        assert_eq!(body.len(), expected_body_len);
        let frame = PreparedServerFrame::new(ServerOpcode::new(opcode), &body).unwrap();
        let header_len = frame.header_len();
        let sealed = seal_server_frame(frame, &mut encrypter).unwrap();
        let end = offset.checked_add(header_len).unwrap();
        assert_eq!(
            sealed.as_bytes().get(..header_len),
            expected_headers.get(offset..end)
        );
        assert_eq!(sealed.opcode().value(), opcode);
        assert_eq!(sealed.body_len(), body.len());
        assert_eq!(sealed.header_len(), header_len);
        assert_eq!(
            sealed.wire_len(),
            header_len.checked_add(body.len()).unwrap()
        );
        assert_eq!(sealed.as_bytes().get(header_len..), Some(body.as_slice()));
        total_wire_len = total_wire_len.checked_add(sealed.wire_len()).unwrap();
        offset = end;
    }
    assert_eq!(offset, expected_headers.len());
    assert_eq!(total_wire_len, 46);
}

#[test]
fn sequential_client_frames_seal_only_headers_and_preserve_bodies() {
    let expected_headers = fixture(include_str!(
        "fixtures/spec_066/client-frame-header-cipher.hex"
    ));
    let failed_body = fixture(include_str!("fixtures/spec_066/redirection-failed.hex"));
    let ack_body = fixture(include_str!("fixtures/spec_066/suspend-comms-ack-max.hex"));
    let cases = [
        (CmsgRedirectionFailed::OPCODE, failed_body, 4_usize),
        (CmsgSuspendCommsAck::OPCODE, ack_body, 4),
    ];
    let (mut encrypter, _) = frame_header_encrypters();
    let mut offset = 0_usize;
    let mut total_wire_len = 0_usize;
    for (opcode, body, expected_body_len) in cases {
        assert_eq!(body.len(), expected_body_len);
        let frame = PreparedClientFrame::new(ClientOpcode::new(opcode), &body).unwrap();
        let sealed = seal_client_frame(frame, &mut encrypter).unwrap();
        let header_len = sealed.header_len();
        let end = offset.checked_add(header_len).unwrap();
        assert_eq!(
            sealed.as_bytes().get(..header_len),
            expected_headers.get(offset..end)
        );
        assert_eq!(sealed.opcode().value(), opcode);
        assert_eq!(sealed.body_len(), body.len());
        assert_eq!(sealed.header_len(), 6);
        assert_eq!(sealed.wire_len(), 6_usize.checked_add(body.len()).unwrap());
        assert_eq!(sealed.as_bytes().get(header_len..), Some(body.as_slice()));
        total_wire_len = total_wire_len.checked_add(sealed.wire_len()).unwrap();
        offset = end;
    }
    assert_eq!(offset, expected_headers.len());
    assert_eq!(total_wire_len, 20);
}

#[test]
fn redirection_auth_proof_is_prepared_as_plaintext_before_encryption() {
    let message = CmsgRedirectionAuthProof {
        account: WireCString::try_from_bytes(b"AqZ-7").unwrap(),
        proof_of_work: 0x0123_4567_89AB_CDEF,
        digest: [
            0x11, 0x32, 0x53, 0x74, 0x95, 0xB6, 0xD7, 0xF8, 0x19, 0x3A, 0x5B, 0x7C, 0x9D, 0xBE,
            0xDF, 0xF0, 0x10, 0x31, 0x52, 0x73,
        ],
    };
    let body = message.encode_body().unwrap();
    let expected_body = fixture(include_str!("fixtures/spec_066/auth-continued-session.hex"));
    assert_eq!(body, expected_body);

    let prepared =
        PreparedClientFrame::new(ClientOpcode::new(CmsgRedirectionAuthProof::OPCODE), &body)
            .unwrap();
    let expected_frame = fixture(include_str!(
        "fixtures/spec_066/auth-continued-plaintext-frame.hex"
    ));
    assert_eq!(prepared.as_bytes(), expected_frame);
    assert_eq!(prepared.opcode().value(), CmsgRedirectionAuthProof::OPCODE);
    assert_eq!(prepared.header_len(), 6);
    assert_eq!(prepared.body_len(), 34);
    assert_eq!(prepared.wire_len(), 40);
    assert_eq!(
        prepared.as_bytes().get(..6),
        Some(&[0x00, 0x26, 0x12, 0x05, 0x00, 0x00][..])
    );
    assert_eq!(prepared.as_bytes().get(6..), Some(body.as_slice()));
}

proptest::proptest! {
    #[test]
    fn arbitrary_inputs_never_panic_and_successes_are_complete(bytes in proptest::collection::vec(proptest::prelude::any::<u8>(), 0..128)) {
        if let Ok(message) = SmsgRedirectClient::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            proptest::prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
            proptest::prop_assert_eq!(message.encoded_body_len().unwrap(), 30);
        }
        if let Ok(message) = CmsgRedirectionFailed::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            proptest::prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
            proptest::prop_assert_eq!(message.encoded_body_len().unwrap(), 4);
        }
        if let Ok(message) = SmsgSuspendComms::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            proptest::prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
            proptest::prop_assert_eq!(message.encoded_body_len().unwrap(), 4);
        }
        if let Ok(message) = CmsgSuspendCommsAck::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            proptest::prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
            proptest::prop_assert_eq!(message.encoded_body_len().unwrap(), 4);
        }
        if let Ok(message) = SmsgForceSendQueuedPackets::decode_body(&bytes) {
            proptest::prop_assert!(bytes.is_empty());
            proptest::prop_assert_eq!(message.encoded_body_len().unwrap(), bytes.len());
            let encoded = message.encode_body().unwrap();
            proptest::prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = CmsgRedirectionAuthProof::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            proptest::prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
            proptest::prop_assert_eq!(message.encoded_body_len().unwrap(), bytes.len());
        }
    }

    #[test]
    fn structured_auth_messages_preserve_raw_wire_values(
        account_bytes in proptest::collection::vec(1_u8..=u8::MAX, 0..64),
        proof_of_work in proptest::prelude::any::<u64>(),
        digest in proptest::array::uniform20(proptest::prelude::any::<u8>()),
    ) {
        let message = CmsgRedirectionAuthProof {
            account: WireCString::try_from(account_bytes).unwrap(),
            proof_of_work,
            digest,
        };
        let encoded = message.encode_body().unwrap();
        proptest::prop_assert_eq!(message.encoded_body_len().unwrap(), encoded.len());
        let decoded = CmsgRedirectionAuthProof::decode_body(&encoded).unwrap();
        proptest::prop_assert_eq!(decoded, message);
    }
}
