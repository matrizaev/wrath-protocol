use std::error::Error;

use proptest::prelude::any;
use proptest::{prop_assert, proptest};
use wow_srp::normalized_string::NormalizedString;
use wow_srp::server::SrpVerifier;
use wow_srp::{LARGE_SAFE_PRIME_LITTLE_ENDIAN, error::InvalidPublicKeyError};

use super::{
    ClientChallenge, ClientSession, CredentialErrorKind, CredentialField, LoginCryptoError,
    PublicKeyContext, ServerChallenge, ServerSession, ServerVerifier,
};

fn fixture(text: &str) -> Vec<u8> {
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).unwrap())
        .collect()
}

fn fixed_generator() -> Vec<u8> {
    fixture(include_str!(
        "../../../tests/fixtures/spec_008/generator.hex"
    ))
}

fn fixed_prime() -> Vec<u8> {
    fixture(include_str!("../../../tests/fixtures/spec_008/prime.hex"))
}

fn make_server_verifier(username: &str, password: &str) -> ServerVerifier {
    let generated = SrpVerifier::from_username_and_password(
        NormalizedString::new(username).unwrap(),
        NormalizedString::new(password).unwrap(),
    );
    ServerVerifier::from_database(username, *generated.password_verifier(), *generated.salt())
        .unwrap()
}

fn make_client_challenge(server_challenge: &ServerChallenge) -> ClientChallenge {
    ClientChallenge::new(
        "test",
        "password123",
        &fixed_generator(),
        &fixed_prime(),
        *server_challenge.server_public_key(),
        *server_challenge.salt(),
    )
    .unwrap()
}

fn authenticated_pair() -> (ClientSession, ServerSession) {
    let server_challenge = make_server_verifier("TEST", "PASSWORD123").challenge();
    let client_challenge = make_client_challenge(&server_challenge);
    let (server_session, server_proof) = server_challenge
        .verify(
            *client_challenge.client_public_key(),
            *client_challenge.client_proof(),
        )
        .unwrap();
    let client_session = client_challenge.verify(server_proof).unwrap();
    (client_session, server_session)
}

#[test]
fn public_key_boundary_literals_follow_published_validation() {
    let generator = fixed_generator();
    let prime = fixed_prime();
    let public_one = fixture(include_str!(
        "../../../tests/fixtures/spec_008/public-one.hex"
    ));
    let public_prime = fixture(include_str!(
        "../../../tests/fixtures/spec_008/public-prime.hex"
    ));
    let public_zero = fixture(include_str!(
        "../../../tests/fixtures/spec_008/public-zero.hex"
    ));
    let public_prime_plus_one = fixture(include_str!(
        "../../../tests/fixtures/spec_008/public-prime-plus-one.hex"
    ));
    let one = <[u8; 32]>::try_from(public_one.as_slice()).unwrap();
    let prime_key = <[u8; 32]>::try_from(public_prime).unwrap();
    let zero_key = <[u8; 32]>::try_from(public_zero).unwrap();
    let prime_plus_one = <[u8; 32]>::try_from(public_prime_plus_one).unwrap();

    for (label, key) in [
        ("C008-PUBLIC-ZERO", zero_key),
        ("C008-PUBLIC-PRIME", prime_key),
    ] {
        let error = ClientChallenge::new("TEST", "PASSWORD123", &generator, &prime, key, [0; 32])
            .unwrap_err();
        assert!(
            matches!(
                error,
                LoginCryptoError::InvalidPublicKey {
                    context: PublicKeyContext::Server,
                    ..
                }
            ),
            "{label}: {error:?}"
        );
        assert!(
            Error::source(&error)
                .and_then(|source| source.downcast_ref::<InvalidPublicKeyError>())
                .is_some()
        );
    }

    for (label, key) in [
        ("C008-PUBLIC-ONE", one),
        ("C008-PUBLIC-PRIME-PLUS-ONE", prime_plus_one),
    ] {
        assert!(
            ClientChallenge::new("TEST", "PASSWORD123", &generator, &prime, key, [0; 32],).is_ok(),
            "{label} must pass public-key validation"
        );
    }
    assert_eq!(one.as_slice(), public_one.as_slice());
}

#[test]
fn credential_boundary_literals_map_to_safe_categories() {
    let mixed = String::from_utf8(fixture(include_str!(
        "../../../tests/fixtures/spec_008/credential-mixed.hex"
    )))
    .unwrap();
    let max = String::from_utf8(fixture(include_str!(
        "../../../tests/fixtures/spec_008/credential-max.hex"
    )))
    .unwrap();
    for (label, username) in [
        ("C008-CREDENTIAL-MIXED", mixed.as_str()),
        ("C008-CREDENTIAL-MAX", max.as_str()),
    ] {
        assert!(
            ServerVerifier::from_database(username, [0; 32], [0; 32]).is_ok(),
            "{label}"
        );
    }

    for (label, input, expected_kind) in [
        (
            "C008-CREDENTIAL-EMPTY",
            fixture(include_str!(
                "../../../tests/fixtures/spec_008/credential-empty.hex"
            )),
            CredentialErrorKind::Length,
        ),
        (
            "C008-CREDENTIAL-TOO-LONG",
            fixture(include_str!(
                "../../../tests/fixtures/spec_008/credential-too-long.hex"
            )),
            CredentialErrorKind::Length,
        ),
        (
            "C008-CREDENTIAL-NUL",
            fixture(include_str!(
                "../../../tests/fixtures/spec_008/credential-nul.hex"
            )),
            CredentialErrorKind::DisallowedCharacter,
        ),
        (
            "C008-CREDENTIAL-UTF8",
            fixture(include_str!(
                "../../../tests/fixtures/spec_008/credential-utf8.hex"
            )),
            CredentialErrorKind::DisallowedCharacter,
        ),
    ] {
        let username = String::from_utf8(input).unwrap();
        assert!(
            matches!(
                ServerVerifier::from_database(&username, [0; 32], [0; 32]),
                Err(LoginCryptoError::InvalidCredential {
                    field: CredentialField::Username,
                    kind,
                }) if kind == expected_kind
            ),
            "{label}"
        );
    }
}

#[test]
fn generator_validation_is_independent_of_prime_and_credentials() {
    let prime = fixed_prime();
    for (label, generator) in [
        ("wrong generator value", &[0x08][..]),
        ("wrong generator length", &[0x07, 0x00][..]),
    ] {
        let error =
            ClientChallenge::new("TEST", "PASSWORD123", generator, &prime, [0; 32], [0; 32])
                .unwrap_err();
        assert!(
            matches!(error, LoginCryptoError::UnsupportedParameters),
            "{label}: {error:?}"
        );
    }
}

#[test]
fn prime_validation_is_independent_of_generator_and_credentials() {
    let mut wrong_prime = LARGE_SAFE_PRIME_LITTLE_ENDIAN;
    wrong_prime[0] ^= 1;
    let error = ClientChallenge::new(
        "TEST",
        "PASSWORD123",
        &[0x07],
        &wrong_prime,
        [0; 32],
        [0; 32],
    )
    .unwrap_err();
    assert!(matches!(error, LoginCryptoError::UnsupportedParameters));
}

#[test]
fn password_normalization_errors_identify_field_without_secret_source() {
    let error = ClientChallenge::new(
        "TEST",
        "Secret\0x",
        &fixed_generator(),
        &fixed_prime(),
        [0; 32],
        [0; 32],
    )
    .unwrap_err();
    assert!(matches!(
        error,
        LoginCryptoError::InvalidCredential {
            field: CredentialField::Password,
            kind: CredentialErrorKind::DisallowedCharacter,
        }
    ));
    let diagnostic = format!("{error:?} {error}");
    assert!(!diagnostic.contains("Secret"));
    assert!(Error::source(&error).is_none());
}

#[test]
fn mixed_case_credentials_complete_role_exchange_and_preserve_session_key() {
    let server_challenge = make_server_verifier("tEsT", "pAsSwOrD123").challenge();
    let client_challenge = make_client_challenge(&server_challenge);
    let (server_session, server_proof) = server_challenge
        .verify(
            *client_challenge.client_public_key(),
            *client_challenge.client_proof(),
        )
        .unwrap();
    let client_session = client_challenge.verify(server_proof).unwrap();
    assert_eq!(client_session.session_key(), server_session.session_key());
    assert!(!format!("{client_session:?}").contains("PASSWORD123"));
    assert!(!format!("{server_session:?}").contains("PASSWORD123"));
}

#[test]
fn invalid_client_public_key_is_rejected_before_server_proof_calculation() {
    let server_challenge = make_server_verifier("TEST", "PASSWORD123").challenge();
    let error = server_challenge.verify([0; 32], [0; 20]).unwrap_err();
    assert!(matches!(
        error,
        LoginCryptoError::InvalidPublicKey {
            context: PublicKeyContext::Client,
            source: InvalidPublicKeyError::PublicKeyIsZero,
        }
    ));
}

#[test]
fn wrong_client_and_server_proofs_map_to_redacted_consuming_errors() {
    let server_challenge = make_server_verifier("TEST", "PASSWORD123").challenge();
    let client_challenge = make_client_challenge(&server_challenge);
    let mut wrong_client_proof = *client_challenge.client_proof();
    wrong_client_proof[0] ^= 1;
    let error = server_challenge
        .verify(*client_challenge.client_public_key(), wrong_client_proof)
        .unwrap_err();
    assert!(matches!(error, LoginCryptoError::ProofMismatch));
    assert_eq!(error.to_string(), "SRP proof mismatch");
    assert!(Error::source(&error).is_none());

    let server_challenge = make_server_verifier("TEST", "PASSWORD123").challenge();
    let client_challenge = make_client_challenge(&server_challenge);
    let (_, mut server_proof) = server_challenge
        .verify(
            *client_challenge.client_public_key(),
            *client_challenge.client_proof(),
        )
        .unwrap();
    server_proof[0] ^= 1;
    let error = client_challenge.verify(server_proof).unwrap_err();
    assert!(matches!(error, LoginCryptoError::ProofMismatch));
    assert_eq!(
        format!("{error:?} {error}"),
        "ProofMismatch SRP proof mismatch"
    );
    assert!(Error::source(&error).is_none());
}

#[test]
fn reconnect_refreshes_challenge_after_success_and_mismatch() {
    let (client, mut server) = authenticated_pair();
    let first = client.reconnect(*server.reconnect_challenge());
    assert!(server.verify_reconnect(*first.client_data(), *first.proof()));

    let second = client.reconnect(*server.reconnect_challenge());
    assert!(server.verify_reconnect(*second.client_data(), *second.proof()));

    let wrong = client.reconnect(*server.reconnect_challenge());
    let mut wrong_proof = *wrong.proof();
    wrong_proof[0] ^= 1;
    assert!(!server.verify_reconnect(*wrong.client_data(), wrong_proof));

    let current_challenge = *server.reconnect_challenge();
    let after_mismatch = client.reconnect(current_challenge);
    assert_eq!(format!("{after_mismatch:?}"), "ReconnectValues { .. }");
    assert!(server.verify_reconnect(*after_mismatch.client_data(), *after_mismatch.proof()));
}

#[test]
fn secret_bearing_debug_output_is_opaque() {
    let verifier = make_server_verifier("PrivateName", "PASSWORD123");
    assert_eq!(format!("{verifier:?}"), "ServerVerifier { .. }");
    let server_challenge = make_server_verifier("TEST", "PASSWORD123").challenge();
    let client_challenge = make_client_challenge(&server_challenge);
    let client_debug = format!("{client_challenge:?}");
    let server_debug = format!("{server_challenge:?}");
    assert_eq!(client_debug, "ClientChallenge { .. }");
    assert_eq!(server_debug, "ServerChallenge { .. }");

    let (client, server) = authenticated_pair();
    let values = client.reconnect(*server.reconnect_challenge());
    assert_eq!(format!("{values:?}"), "ReconnectValues { .. }");
    assert_eq!(format!("{client:?}"), "ClientSession { .. }");
    assert_eq!(format!("{server:?}"), "ServerSession { .. }");
}

#[test]
fn database_verifier_bytes_are_not_treated_as_public_keys() {
    assert!(ServerVerifier::from_database("TEST", [0; 32], [0; 32]).is_ok());
}

proptest! {
    #[test]
    fn arbitrary_database_usernames_only_return_secret_safe_boundary_errors(
        username in any::<String>()
    ) {
        let result = ServerVerifier::from_database(&username, [0; 32], [0; 32]);
        if let Err(error) = result {
            let is_username_error = matches!(
                error,
                LoginCryptoError::InvalidCredential {
                    field: CredentialField::Username,
                    ..
                }
            );
            prop_assert!(is_username_error);
            if !username.is_empty() {
                let diagnostic = format!("{error:?} {error}");
                prop_assert!(!diagnostic.contains(&username));
            }
        }
    }
}
