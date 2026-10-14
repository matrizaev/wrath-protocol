//! Public byte-level acceptance tests for SPEC-012 Wrath header crypto.

use std::fmt::Debug;

use proptest::prelude::any;
use proptest::{prop_assert, prop_assert_eq, proptest};
use wrath_protocol::crypto::header::{
    ClientHeaderCrypto, ClientHeaderDecrypter, ClientHeaderEncrypter, ServerHeaderDecrypter,
    ServerHeaderEncrypter, ServerHeaderSeed,
};
use wrath_protocol::crypto::login::CanonicalUsername;
use wrath_protocol::world::framing::{
    ClientHeaderProgress, EncryptedFrameError, PendingEncryptedHeader, PreparedClientFrame,
    PreparedServerFrame, ServerHeaderProgress, seal_client_frame, seal_server_frame,
};
use wrath_protocol::world::opcode::{ClientOpcode, ServerOpcode};

const SESSION_KEY: &str = include_str!("fixtures/spec_012/session-key.hex");
const CLIENT_PLAIN: &str = include_str!("fixtures/spec_012/client-plain.hex");
const CLIENT_CIPHER: &str = include_str!("fixtures/spec_012/client-cipher.hex");
const SERVER_PLAIN: &str = include_str!("fixtures/spec_012/server-plain.hex");
const SERVER_CIPHER: &str = include_str!("fixtures/spec_012/server-cipher.hex");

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

#[expect(
    clippy::expect_used,
    reason = "fixture slices are created at reviewed fixed header boundaries"
)]
fn array<const N: usize>(bytes: &[u8]) -> [u8; N] {
    bytes.try_into().expect("fixture has expected fixed width")
}

#[expect(
    clippy::expect_used,
    reason = "fixture slices are created at reviewed fixed header boundaries"
)]
fn array_mut<const N: usize>(bytes: &mut [u8]) -> &mut [u8; N] {
    bytes.try_into().expect("fixture has expected fixed width")
}

fn crypto_halves() -> (
    ClientHeaderEncrypter,
    ClientHeaderDecrypter,
    ServerHeaderEncrypter,
    ServerHeaderDecrypter,
) {
    let username = must(CanonicalUsername::try_from("TEST"));
    let key = array::<40>(&fixture(SESSION_KEY));
    let server_seed = ServerHeaderSeed::new();
    let server_seed_value = server_seed.value();
    let (client_proof, client_crypto) = ClientHeaderCrypto::new(&username, key, server_seed_value);
    let server_crypto = must(server_seed.verify(
        &username,
        key,
        *client_proof.proof(),
        client_proof.client_seed(),
    ));
    let (client_encrypter, client_decrypter) = client_crypto.split();
    let (server_encrypter, server_decrypter) = server_crypto.split();
    (
        client_encrypter,
        client_decrypter,
        server_encrypter,
        server_decrypter,
    )
}

#[test]
fn public_crypto_halves_match_independent_client_and_server_vectors() {
    let mut client_plain = fixture(CLIENT_PLAIN);
    let client_cipher = fixture(CLIENT_CIPHER);
    let (mut client_encrypter, _, _, _) = crypto_halves();
    let mut offset = 0_usize;
    while offset < client_plain.len() {
        let end = offset.checked_add(6).expect("header offset fits");
        let header = client_plain
            .get_mut(offset..end)
            .expect("fixture contains full client header");
        client_encrypter.encrypt_client_header(array_mut::<6>(header));
        offset = end;
    }
    assert_eq!(client_plain, client_cipher);

    let mut client_decoded = fixture(CLIENT_CIPHER);
    let (_, _, _, mut server_decrypter_from_peer) = crypto_halves();
    let mut offset = 0_usize;
    while offset < client_decoded.len() {
        let end = offset.checked_add(6).expect("header offset fits");
        let header = client_decoded
            .get_mut(offset..end)
            .expect("fixture contains full client header");
        server_decrypter_from_peer.decrypt_client_header(array_mut::<6>(header));
        offset = end;
    }
    assert_eq!(client_decoded, fixture(CLIENT_PLAIN));

    let mut server_plain = fixture(SERVER_PLAIN);
    let server_cipher = fixture(SERVER_CIPHER);
    let (_, _, mut server_encrypter, _) = crypto_halves();
    let mut offset = 0_usize;
    for header_len in [4_usize, 5, 4] {
        let end = offset.checked_add(header_len).expect("fixture offset fits");
        let header = server_plain
            .get_mut(offset..end)
            .expect("server vector contains complete header");
        if header_len == 4 {
            server_encrypter.encrypt_small_server_header(array_mut::<4>(header));
        } else {
            server_encrypter.encrypt_extended_server_header(array_mut::<5>(header));
        }
        offset = end;
    }
    assert_eq!(server_plain, server_cipher);

    let mut server_decoded = fixture(SERVER_CIPHER);
    let (_, mut client_decrypter, _, _) = crypto_halves();
    let mut offset = 0_usize;
    for header_len in [4_usize, 5, 4] {
        let end = offset.checked_add(header_len).expect("fixture offset fits");
        let header = server_decoded
            .get_mut(offset..end)
            .expect("server vector contains complete header");
        if header_len == 4 {
            client_decrypter.decrypt_server_header_prefix(array_mut::<4>(header));
        } else {
            let prefix = header
                .get_mut(..4)
                .expect("extended header has four-byte prefix");
            client_decrypter.decrypt_server_header_prefix(array_mut::<4>(prefix));
            let extension = header
                .get_mut(4..5)
                .expect("extended header has one-byte extension");
            client_decrypter.decrypt_server_header_extension(array_mut::<1>(extension));
        }
        offset = end;
    }
    assert_eq!(server_decoded, fixture(SERVER_PLAIN));
}

#[test]
fn sealing_encrypts_only_prepared_headers_and_preserves_metadata_and_payload() {
    let client_expected = fixture(CLIENT_CIPHER);
    let (mut client_encrypter, _, _, _) = crypto_halves();
    let client_cases = [
        (0x0000_01DC, vec![0xA1; 4]),
        (0x1234_5678, vec![0xA2; 65_531]),
        (u32::MAX, Vec::new()),
    ];
    let mut expected_offset = 0_usize;
    for (opcode, body) in client_cases {
        let frame = must(PreparedClientFrame::new(ClientOpcode::new(opcode), &body));
        let sealed = must(seal_client_frame(frame, &mut client_encrypter));
        let end = expected_offset.checked_add(6).expect("fixture offset fits");
        assert_eq!(
            sealed.as_bytes().get(..6),
            client_expected.get(expected_offset..end)
        );
        assert_eq!(sealed.opcode().value(), opcode);
        assert_eq!(sealed.body_len(), body.len());
        assert_eq!(
            sealed.wire_len(),
            6_usize.checked_add(body.len()).expect("length fits")
        );
        assert_eq!(sealed.as_bytes().get(6..), Some(body.as_slice()));
        assert_eq!(sealed.header_len(), 6);
        assert!(sealed.storage_capacity() >= sealed.wire_len());
        expected_offset = end;
    }
    assert_eq!(expected_offset, client_expected.len());

    let server_expected = fixture(SERVER_CIPHER);
    let (_, _, mut server_encrypter, _) = crypto_halves();
    let server_cases = [
        (0x00DD, vec![0xB1; 2]),
        (0x01F4, vec![0xB2; 32_766]),
        (0x02EE, Vec::new()),
    ];
    let mut expected_offset = 0_usize;
    for (opcode, body) in server_cases {
        let frame = must(PreparedServerFrame::new(ServerOpcode::new(opcode), &body));
        let header_len = frame.header_len();
        let sealed = must(seal_server_frame(frame, &mut server_encrypter));
        let end = expected_offset
            .checked_add(header_len)
            .expect("fixture offset fits");
        assert_eq!(
            sealed.as_bytes().get(..header_len),
            server_expected.get(expected_offset..end)
        );
        assert_eq!(sealed.opcode().value(), opcode);
        assert_eq!(sealed.body_len(), body.len());
        assert_eq!(sealed.header_len(), header_len);
        assert_eq!(sealed.as_bytes().get(header_len..), Some(body.as_slice()));
        assert!(sealed.storage_capacity() >= sealed.wire_len());
        expected_offset = end;
    }
    assert_eq!(expected_offset, server_expected.len());
}

#[test]
fn sealed_frame_bytes_remain_stable_for_partial_write_retries() {
    let frame = must(PreparedClientFrame::new(
        ClientOpcode::new(0x1DC),
        &[0xD1, 0xD2, 0xD3, 0xD4],
    ));
    let (mut encrypter, _, _, _) = crypto_halves();
    let sealed = must(seal_client_frame(frame, &mut encrypter));
    let mut expected = fixture(CLIENT_CIPHER)
        .get(..6)
        .expect("client vector starts with six-byte header")
        .to_vec();
    expected.extend_from_slice(&[0xD1, 0xD2, 0xD3, 0xD4]);

    for written in [0_usize, 2, 6, 7, 10] {
        assert_eq!(sealed.as_bytes().get(written..), expected.get(written..));
    }
}

#[test]
fn preparation_errors_happen_before_header_cipher_progress() {
    let too_large_client_body = vec![0; 65_532];
    let (mut client_encrypter, _, _, _) = crypto_halves();
    assert!(PreparedClientFrame::new(ClientOpcode::new(0x1DC), &too_large_client_body).is_err());
    let first_client = must(PreparedClientFrame::new(
        ClientOpcode::new(0x1DC),
        &[0xA1; 4],
    ));
    let first_client = must(seal_client_frame(first_client, &mut client_encrypter));
    assert_eq!(
        first_client.as_bytes().get(..6),
        fixture(CLIENT_CIPHER).get(..6)
    );

    let too_large_server_body = vec![0; 8_388_606];
    let (_, _, mut server_encrypter, _) = crypto_halves();
    assert!(PreparedServerFrame::new(ServerOpcode::new(0xDD), &too_large_server_body).is_err());
    let first_server = must(PreparedServerFrame::new(
        ServerOpcode::new(0xDD),
        &[0xB1; 2],
    ));
    let first_server = must(seal_server_frame(first_server, &mut server_encrypter));
    assert_eq!(
        first_server.as_bytes().get(..4),
        fixture(SERVER_CIPHER).get(..4)
    );
}

#[test]
fn client_header_incremental_splits_consume_no_body_and_decrypt_once() {
    let encrypted = fixture(CLIENT_CIPHER);
    let mut frame_bytes = encrypted
        .get(..6)
        .expect("first client header is six bytes")
        .to_vec();
    frame_bytes.extend_from_slice(&[0xA1, 0xA2, 0xA3, 0xA4]);

    for split in 0..=6 {
        let (_, _, _, mut decrypter) = crypto_halves();
        let mut pending = PendingEncryptedHeader::client_to_server();
        let first = frame_bytes.get(..split).expect("split is in frame");
        let first_progress = must(pending.push_client_to_server(first, &mut decrypter));
        if split < 6 {
            assert_eq!(
                first_progress,
                ClientHeaderProgress::Incomplete {
                    input_consumed: split,
                    additional_octets: 6 - split,
                }
            );
            let rest = frame_bytes.get(split..).expect("remaining frame exists");
            let second_progress = must(pending.push_client_to_server(rest, &mut decrypter));
            assert!(matches!(
                second_progress,
                ClientHeaderProgress::Complete {
                    header,
                    input_consumed: remaining,
                } if header.opcode().value() == 0x1DC
                    && header.body_len() == 4
                    && header.header_len() == 6
                    && header.wire_len() == 10
                    && remaining == 6 - split
            ));
        } else {
            assert!(matches!(
                first_progress,
                ClientHeaderProgress::Complete {
                    header,
                    input_consumed: 6,
                } if header.opcode().value() == 0x1DC
                    && header.body_len() == 4
                    && header.wire_len() == 10
            ));
        }
        assert_eq!(frame_bytes.get(6..), Some(&[0xA1, 0xA2, 0xA3, 0xA4][..]));
        assert!(matches!(
            pending.push_client_to_server(&[], &mut decrypter),
            Err(EncryptedFrameError::AlreadyComplete)
        ));
    }
}

#[test]
fn server_small_and_extended_header_splits_preserve_cipher_progress() {
    let encrypted = fixture(SERVER_CIPHER);
    for (offset, header_len, expected_opcode, expected_body_len) in [
        (0_usize, 4_usize, 0x00DD_u16, 2_usize),
        (4, 5, 0x01F4, 32_766),
    ] {
        let end = offset.checked_add(header_len).expect("fixture offset fits");
        let header_bytes = encrypted
            .get(offset..end)
            .expect("server vector contains complete header");
        let mut frame_bytes = header_bytes.to_vec();
        frame_bytes.extend_from_slice(&[0xC1, 0xC2, 0xC3]);

        for split in 0..=header_len {
            let (_, mut decrypter, _, _) = crypto_halves();
            if offset == 4 {
                let mut prior_header = fixture(SERVER_CIPHER);
                let prior = prior_header
                    .get_mut(..4)
                    .expect("first server header is four bytes");
                decrypter.decrypt_server_header_prefix(array_mut::<4>(prior));
            }
            let mut pending = PendingEncryptedHeader::server_to_client();
            let first = frame_bytes.get(..split).expect("split is in frame");
            let first_progress = must(pending.push_server_to_client(first, &mut decrypter));
            if split < header_len {
                let expected_need = if header_len == 5 && split >= 4 {
                    1
                } else {
                    4 - split
                };
                assert!(matches!(
                    first_progress,
                    ServerHeaderProgress::Incomplete {
                        input_consumed,
                        additional_octets,
                    } if input_consumed == split && additional_octets == expected_need
                ));
                let rest = frame_bytes.get(split..).expect("remaining frame exists");
                let second_progress = must(pending.push_server_to_client(rest, &mut decrypter));
                assert!(
                    matches!(
                        second_progress,
                        ServerHeaderProgress::Complete {
                            header,
                            input_consumed,
                        } if header.opcode().value() == expected_opcode
                            && header.body_len() == expected_body_len
                            && header.header_len() == header_len
                            && input_consumed == header_len - split
                    ),
                    "split {split}: {second_progress:?}"
                );
            } else {
                assert!(matches!(
                    first_progress,
                    ServerHeaderProgress::Complete {
                        header,
                        input_consumed,
                    } if header.opcode().value() == expected_opcode
                        && header.body_len() == expected_body_len
                        && header.header_len() == header_len
                        && input_consumed == header_len
                ));
            }
            assert_eq!(frame_bytes.get(header_len..), Some(&[0xC1, 0xC2, 0xC3][..]));
        }
    }
}

#[test]
fn wrong_direction_calls_leave_pending_parser_and_cipher_usable() {
    let client_cipher = fixture(CLIENT_CIPHER);
    let server_cipher = fixture(SERVER_CIPHER);
    let (_, mut client_decrypter, _, _) = crypto_halves();
    let mut client_pending = PendingEncryptedHeader::client_to_server();
    assert!(matches!(
        client_pending.push_server_to_client(&server_cipher, &mut client_decrypter),
        Err(EncryptedFrameError::WrongDirection)
    ));
    let mut server_pending = PendingEncryptedHeader::server_to_client();
    assert!(matches!(
        server_pending.push_server_to_client(&server_cipher, &mut client_decrypter),
        Ok(ServerHeaderProgress::Complete {
            header,
            input_consumed: 4,
        }) if header.opcode().value() == 0x00DD
    ));

    let (_, _, _, mut server_decrypter) = crypto_halves();
    let mut server_pending = PendingEncryptedHeader::server_to_client();
    assert!(matches!(
        server_pending.push_client_to_server(&client_cipher, &mut server_decrypter),
        Err(EncryptedFrameError::WrongDirection)
    ));
    let mut client_pending = PendingEncryptedHeader::client_to_server();
    assert!(matches!(
        client_pending.push_client_to_server(&client_cipher, &mut server_decrypter),
        Ok(ClientHeaderProgress::Complete {
            header,
            input_consumed: 6,
        }) if header.opcode().value() == 0x1DC
    ));
}

#[test]
fn server_cipher_small_large_small_sequence_uses_continuous_state() {
    let encrypted = fixture(SERVER_CIPHER);
    let mut offset = 0_usize;
    let (_, mut decrypter, _, _) = crypto_halves();
    for (header_len, opcode, body_len) in [
        (4_usize, 0x00DD_u16, 2_usize),
        (5, 0x01F4, 32_766),
        (4, 0x02EE, 0),
    ] {
        let end = offset.checked_add(header_len).expect("fixture offset fits");
        let cipher_header = encrypted
            .get(offset..end)
            .expect("server vector contains complete header");
        let mut pending = PendingEncryptedHeader::server_to_client();
        let progress = must(pending.push_server_to_client(cipher_header, &mut decrypter));
        assert!(matches!(
            progress,
            ServerHeaderProgress::Complete {
                header,
                input_consumed,
            } if header.opcode().value() == opcode
                && header.body_len() == body_len
                && header.header_len() == header_len
                && input_consumed == header_len
        ));
        offset = end;
    }
    assert_eq!(offset, encrypted.len());
}

#[test]
fn malformed_decrypted_headers_are_terminal_and_report_consumed_progress() {
    let (_, _, _, mut server_decrypter) = crypto_halves();
    let (mut client_encrypter, _, _, _) = crypto_halves();
    let mut malformed_client = [0_u8; 6];
    malformed_client[0] = 0;
    malformed_client[1] = 3;
    client_encrypter.encrypt_client_header(&mut malformed_client);
    let mut pending = PendingEncryptedHeader::client_to_server();
    assert!(matches!(
        pending.push_client_to_server(
            malformed_client
                .get(..2)
                .expect("first two header octets exist"),
            &mut server_decrypter,
        ),
        Ok(ClientHeaderProgress::Incomplete {
            input_consumed: 2,
            additional_octets: 4,
        })
    ));
    assert!(matches!(
        pending.push_client_to_server(
            malformed_client
                .get(2..)
                .expect("remaining header octets exist"),
            &mut server_decrypter,
        ),
        Err(EncryptedFrameError::InvalidHeader {
            input_consumed: 4,
            header_octets_consumed: 6,
            source: wrath_protocol::world::framing::FrameError::ClientSizeUnderflow { size: 3 },
        })
    ));
    assert!(matches!(
        pending.push_client_to_server(&[], &mut server_decrypter),
        Err(EncryptedFrameError::Terminal)
    ));

    let (_, mut client_decrypter, _, _) = crypto_halves();
    let (_, _, mut server_encrypter, _) = crypto_halves();
    let mut malformed_server = [0_u8; 4];
    malformed_server[1] = 1;
    server_encrypter.encrypt_small_server_header(&mut malformed_server);
    let mut pending = PendingEncryptedHeader::server_to_client();
    assert!(matches!(
        pending.push_server_to_client(&malformed_server, &mut client_decrypter),
        Err(EncryptedFrameError::InvalidHeader {
            input_consumed: 4,
            header_octets_consumed: 4,
            source: wrath_protocol::world::framing::FrameError::ServerSizeUnderflow { size: 1 },
        })
    ));

    let (_, mut client_decrypter, mut server_encrypter, _) = crypto_halves();
    let mut malformed_extended = [0x80, 0, 1, 0, 0];
    server_encrypter.encrypt_extended_server_header(&mut malformed_extended);
    let mut pending = PendingEncryptedHeader::server_to_client();
    assert!(matches!(
        pending.push_server_to_client(
            malformed_extended
                .get(..4)
                .expect("extended prefix has four octets"),
            &mut client_decrypter,
        ),
        Ok(ServerHeaderProgress::Incomplete {
            input_consumed: 4,
            additional_octets: 1,
        })
    ));
    assert!(matches!(
        pending.push_server_to_client(
            malformed_extended
                .get(4..)
                .expect("extended header has one octet"),
            &mut client_decrypter,
        ),
        Err(EncryptedFrameError::InvalidHeader {
            input_consumed: 1,
            header_octets_consumed: 5,
            source: wrath_protocol::world::framing::FrameError::ServerSizeUnderflow { size: 1 },
        })
    ));
    assert!(matches!(
        pending.push_server_to_client(&[], &mut client_decrypter),
        Err(EncryptedFrameError::Terminal)
    ));
}

#[test]
fn proof_mismatch_is_typed_and_redacted() {
    let username = must(CanonicalUsername::try_from("TEST"));
    let key = array::<40>(&fixture(SESSION_KEY));
    let seed = ServerHeaderSeed::new();
    let (proof, _) = ClientHeaderCrypto::new(&username, key, seed.value());
    let mut wrong_proof = *proof.proof();
    let first = wrong_proof
        .first_mut()
        .expect("proof contains a first octet");
    *first = u8::from(*first == 0);
    let error = seed
        .verify(&username, key, wrong_proof, proof.client_seed())
        .expect_err("mutated proof must not verify");
    assert!(matches!(
        error,
        wrath_protocol::crypto::header::HeaderCryptoError::ProofMismatch
    ));
    let diagnostic = format!("{error:?}");
    let display = format!("{error}");
    assert_eq!(diagnostic, "ProofMismatch");
    assert_eq!(display, "world header proof mismatch");
    assert!(!diagnostic.contains("00010203040506070809"));
    assert!(!display.contains("00010203040506070809"));
}

proptest! {
    #[test]
    fn arbitrary_ciphertext_header_input_has_bounded_progress(
        input in proptest::collection::vec(any::<u8>(), 0..64),
    ) {
        let (_, _, _, mut server_decrypter) = crypto_halves();
        let mut client_pending = PendingEncryptedHeader::client_to_server();
        let client_result = client_pending.push_client_to_server(&input, &mut server_decrypter);
        match &client_result {
            Ok(ClientHeaderProgress::Incomplete { input_consumed, additional_octets }) => {
                prop_assert!(*input_consumed <= input.len());
                prop_assert!(*additional_octets > 0);
            }
            Ok(ClientHeaderProgress::Complete { header, input_consumed }) => {
                prop_assert!(*input_consumed <= input.len());
                prop_assert_eq!(header.header_len(), 6);
                prop_assert!(header.wire_len() >= header.header_len());
            }
            Err(EncryptedFrameError::InvalidHeader { input_consumed, header_octets_consumed, .. }) => {
                prop_assert!(*input_consumed <= input.len());
                prop_assert_eq!(*header_octets_consumed, 6);
            }
            Err(_) => {}
        }

        let (_, mut client_decrypter, _, _) = crypto_halves();
        let mut server_pending = PendingEncryptedHeader::server_to_client();
        let server_result = server_pending.push_server_to_client(&input, &mut client_decrypter);
        match &server_result {
            Ok(ServerHeaderProgress::Incomplete { input_consumed, additional_octets }) => {
                prop_assert!(*input_consumed <= input.len());
                prop_assert!(*additional_octets > 0);
            }
            Ok(ServerHeaderProgress::Complete { header, input_consumed }) => {
                prop_assert!(*input_consumed <= input.len());
                prop_assert!(header.header_len() == 4 || header.header_len() == 5);
                prop_assert!(header.wire_len() >= header.header_len());
            }
            Err(EncryptedFrameError::InvalidHeader { input_consumed, header_octets_consumed, .. }) => {
                prop_assert!(*input_consumed <= input.len());
                prop_assert!(*header_octets_consumed == 4 || *header_octets_consumed == 5);
            }
            Err(_) => {}
        }
    }
}
