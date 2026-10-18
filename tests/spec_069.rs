//! Public login-account credential API acceptance tests for SPEC-069.

use std::collections::hash_map::DefaultHasher;
use std::error::Error;
use std::hash::{Hash, Hasher};

use proptest::prelude::any;
use proptest::{collection, prop_assert, prop_assert_eq, proptest};
use wrath_protocol::crypto::login::{
    CanonicalUsername, ClientChallenge, CredentialErrorKind, CredentialField, LoginCryptoError,
    ServerChallenge, ServerVerifier,
};
use wrath_protocol::login::messages::logon_challenge_reply::{
    LogonChallengeSuccess, SecurityChallenge, SmsgLogonChallengeReply,
};

fn parse_hex_fixture(text: &str) -> Result<Vec<u8>, std::num::ParseIntError> {
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16))
        .collect()
}

fn make_client_challenge(
    server_challenge: &ServerChallenge,
    username: &str,
    password: &str,
) -> Result<ClientChallenge, LoginCryptoError> {
    ClientChallenge::new(
        username,
        password,
        &[server_challenge.generator()],
        server_challenge.large_safe_prime(),
        *server_challenge.server_public_key(),
        *server_challenge.salt(),
    )
}

#[test]
fn canonical_username_has_independent_expected_spelling_and_identity_traits() {
    let cases = [
        ("a", "A"),
        ("aLiCe", "ALICE"),
        ("a !09-z", "A !09-Z"),
        ("abcdefghijklmnop", "ABCDEFGHIJKLMNOP"),
    ];

    for (input, expected) in cases {
        let username = CanonicalUsername::try_from(input).unwrap();
        assert_eq!(username.as_ref(), expected, "{input}");
    }

    let lowercase = CanonicalUsername::try_from("alice").unwrap();
    let mixed_case = CanonicalUsername::try_from("aLiCe").unwrap();
    let mut lowercase_hash = DefaultHasher::new();
    let mut mixed_case_hash = DefaultHasher::new();
    lowercase.hash(&mut lowercase_hash);
    mixed_case.hash(&mut mixed_case_hash);
    assert_eq!(lowercase, mixed_case);
    assert_eq!(lowercase.cmp(&mixed_case), std::cmp::Ordering::Equal);
    assert_eq!(lowercase_hash.finish(), mixed_case_hash.finish());
    assert_eq!(format!("{lowercase:?}"), "CanonicalUsername(\"ALICE\")");
}

#[test]
fn canonical_username_rejects_invalid_input_with_safe_categories_and_priority() {
    let cases = [
        ("empty", "", CredentialErrorKind::Length),
        (
            "overlength",
            "ABCDEFGHIJKLMNOPQ",
            CredentialErrorKind::Length,
        ),
        ("NUL", "A\0B", CredentialErrorKind::DisallowedCharacter),
        ("tab", "A\tB", CredentialErrorKind::DisallowedCharacter),
        ("newline", "A\nB", CredentialErrorKind::DisallowedCharacter),
        ("DEL", "A\u{7f}B", CredentialErrorKind::DisallowedCharacter),
        ("non-ASCII", "ÉA", CredentialErrorKind::DisallowedCharacter),
        (
            "overlength plus non-ASCII",
            "AAAAAAAAAAAAAAAAÉ",
            CredentialErrorKind::Length,
        ),
        (
            "overlength plus control",
            "AAAAAAAAAAAAAAAA\0",
            CredentialErrorKind::Length,
        ),
    ];

    for (label, input, expected_kind) in cases {
        let error = CanonicalUsername::try_from(input).unwrap_err();
        assert!(
            matches!(
                &error,
                LoginCryptoError::InvalidCredential { field, kind }
                    if *field == CredentialField::Username && *kind == expected_kind
            ),
            "{label}"
        );
        if !input.is_empty() {
            assert!(!format!("{error:?} {error}").contains(input), "{label}");
        }
        assert!(Error::source(&error).is_none(), "{label}");
    }
}

#[test]
fn credential_provisioning_validates_fields_before_randomized_provisioning() {
    assert!(matches!(
        ServerVerifier::from_credentials("Bad\0Name", "Bad\nPassword"),
        Err(LoginCryptoError::InvalidCredential {
            field: CredentialField::Username,
            kind: CredentialErrorKind::DisallowedCharacter,
        })
    ));
    assert!(matches!(
        ServerVerifier::from_credentials("Alice", "Bad\nPassword"),
        Err(LoginCryptoError::InvalidCredential {
            field: CredentialField::Password,
            kind: CredentialErrorKind::DisallowedCharacter,
        })
    ));
    assert!(matches!(
        ServerVerifier::from_credentials("", "ABCDEFGHIJKLMNOPQ"),
        Err(LoginCryptoError::InvalidCredential {
            field: CredentialField::Username,
            kind: CredentialErrorKind::Length,
        })
    ));

    for (label, password) in [("one byte", "x"), ("sixteen bytes", "abcdefghijklmnop")] {
        assert!(
            ServerVerifier::from_credentials("Alice", password).is_ok(),
            "{label}"
        );
    }

    for (label, password, expected_kind) in [
        ("empty", "", CredentialErrorKind::Length),
        (
            "seventeen bytes",
            "abcdefghijklmnopq",
            CredentialErrorKind::Length,
        ),
        (
            "non-ASCII",
            "passwörd",
            CredentialErrorKind::DisallowedCharacter,
        ),
        (
            "control",
            "pass\0word",
            CredentialErrorKind::DisallowedCharacter,
        ),
        (
            "overlength plus control",
            "abcdefghijklmnop\0",
            CredentialErrorKind::Length,
        ),
    ] {
        let error = ServerVerifier::from_credentials("Alice", password).unwrap_err();
        assert!(
            matches!(
                error,
                LoginCryptoError::InvalidCredential {
                    field: CredentialField::Password,
                    kind,
                } if kind == expected_kind
            ),
            "{label}"
        );
        if !password.is_empty() {
            assert!(!format!("{error:?} {error}").contains(password), "{label}");
        }
        assert!(Error::source(&error).is_none(), "{label}");
    }
}

#[test]
fn stored_verifier_observations_preserve_independent_little_endian_bytes() {
    let verifier_bytes = [
        0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e,
        0x0f, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x1b, 0x1c, 0x1d,
        0x1e, 0x1f,
    ];
    let salt_bytes = [
        0x80, 0x81, 0x82, 0x83, 0x84, 0x85, 0x86, 0x87, 0x88, 0x89, 0x8a, 0x8b, 0x8c, 0x8d, 0x8e,
        0x8f, 0x90, 0x91, 0x92, 0x93, 0x94, 0x95, 0x96, 0x97, 0x98, 0x99, 0x9a, 0x9b, 0x9c, 0x9d,
        0x9e, 0x9f,
    ];
    let restored = ServerVerifier::from_database("Alice", verifier_bytes, salt_bytes).unwrap();
    assert_eq!(restored.username(), "ALICE");
    assert_eq!(restored.password_verifier(), &verifier_bytes);
    assert_eq!(restored.salt(), &salt_bytes);

    for (label, verifier, salt) in [
        ("all-zero", [0; 32], [0; 32]),
        ("all-FF", [u8::MAX; 32], [u8::MAX; 32]),
    ] {
        let restored = ServerVerifier::from_database("Alice", verifier, salt).unwrap();
        assert_eq!(restored.password_verifier(), &verifier, "{label}");
        assert_eq!(restored.salt(), &salt, "{label}");
    }
}

#[test]
fn challenge_parameters_match_spec_008_literals_and_build_typed_reply() {
    let server_challenge = ServerVerifier::from_credentials("Alice", "secret")
        .unwrap()
        .challenge();
    let generator = parse_hex_fixture(include_str!("fixtures/spec_008/generator.hex")).unwrap();
    let prime = parse_hex_fixture(include_str!("fixtures/spec_008/prime.hex")).unwrap();

    assert_eq!(vec![server_challenge.generator()], generator);
    assert_eq!(server_challenge.large_safe_prime().to_vec(), prime);

    let success = LogonChallengeSuccess::try_new(
        *server_challenge.server_public_key(),
        vec![server_challenge.generator()],
        server_challenge.large_safe_prime().to_vec(),
        *server_challenge.salt(),
        [0; 16],
        SecurityChallenge::try_new(None, None, None, 0).unwrap(),
    )
    .unwrap();
    let packet = SmsgLogonChallengeReply::Success(success)
        .encode_packet()
        .unwrap();
    let decoded = SmsgLogonChallengeReply::decode_packet(&packet).unwrap();
    let SmsgLogonChallengeReply::Success(decoded) = decoded else {
        panic!("constructed success reply decoded as failure");
    };
    assert_eq!(decoded.generator(), generator);
    assert_eq!(decoded.large_safe_prime(), prime);
}

#[test]
fn provisioned_account_material_restores_two_independent_logon_exchanges() {
    let provisioned = ServerVerifier::from_credentials("aLiCe", "pAssword-123").unwrap();
    assert_eq!(provisioned.username(), "ALICE");
    let account_name = CanonicalUsername::try_from(provisioned.username()).unwrap();
    let verifier = *provisioned.password_verifier();
    let salt = *provisioned.salt();
    let incoming_name = CanonicalUsername::try_from("alice").unwrap();
    assert_eq!(incoming_name.as_ref(), provisioned.username());
    assert_eq!(incoming_name, account_name);

    for attempt in ["first", "second"] {
        let restored =
            ServerVerifier::from_database(account_name.as_ref(), verifier, salt).unwrap();
        assert_eq!(restored.password_verifier(), &verifier, "{attempt}");
        assert_eq!(restored.salt(), &salt, "{attempt}");
        let server_challenge = restored.challenge();
        let client_challenge =
            make_client_challenge(&server_challenge, "ALICE", "PASSWORD-123").unwrap();
        let (server_session, server_proof) = server_challenge
            .verify(
                *client_challenge.client_public_key(),
                *client_challenge.client_proof(),
            )
            .unwrap();
        let client_session = client_challenge.verify(server_proof).unwrap();
        assert_eq!(
            client_session.session_key(),
            server_session.session_key(),
            "{attempt}"
        );
    }
}

#[test]
fn wrong_password_and_m1_m2_map_to_safe_consuming_proof_errors() {
    let verifier = ServerVerifier::from_credentials("Alice", "correct-password").unwrap();
    let server_challenge = verifier.challenge();
    let wrong_password =
        make_client_challenge(&server_challenge, "alice", "wrong-password").unwrap();
    let error = server_challenge
        .verify(
            *wrong_password.client_public_key(),
            *wrong_password.client_proof(),
        )
        .unwrap_err();
    assert!(matches!(error, LoginCryptoError::ProofMismatch));
    assert_eq!(
        format!("{error:?} {error}"),
        "ProofMismatch SRP proof mismatch"
    );
    assert!(Error::source(&error).is_none());

    let server_challenge = ServerVerifier::from_credentials("Alice", "correct-password")
        .unwrap()
        .challenge();
    let client_challenge =
        make_client_challenge(&server_challenge, "Alice", "correct-password").unwrap();
    let wrong_m1 = (*client_challenge.client_proof()).map(|byte| byte ^ 1);
    let error = server_challenge
        .verify(*client_challenge.client_public_key(), wrong_m1)
        .unwrap_err();
    assert!(matches!(error, LoginCryptoError::ProofMismatch));

    let server_challenge = ServerVerifier::from_credentials("Alice", "correct-password")
        .unwrap()
        .challenge();
    let client_challenge =
        make_client_challenge(&server_challenge, "Alice", "correct-password").unwrap();
    let (_, server_proof) = server_challenge
        .verify(
            *client_challenge.client_public_key(),
            *client_challenge.client_proof(),
        )
        .unwrap();
    let wrong_m2 = server_proof.map(|byte| byte ^ 1);
    let error = client_challenge.verify(wrong_m2).unwrap_err();
    assert!(matches!(error, LoginCryptoError::ProofMismatch));
    assert!(Error::source(&error).is_none());
}

#[test]
fn verifier_diagnostics_are_field_free_and_credential_errors_are_redacted() {
    let provisioned = ServerVerifier::from_credentials("SecretName", "SecretPassword").unwrap();
    let provisioned_debug = format!("{provisioned:?}");
    assert_eq!(provisioned_debug, "ServerVerifier { .. }");
    assert!(!provisioned_debug.contains("SecretName"));
    assert!(!provisioned_debug.contains("SecretPassword"));

    let restored = ServerVerifier::from_database(
        provisioned.username(),
        *provisioned.password_verifier(),
        *provisioned.salt(),
    )
    .unwrap();
    assert_eq!(format!("{restored:?}"), "ServerVerifier { .. }");

    let username_error =
        ServerVerifier::from_credentials("Secret\0Name", "SecretPassword").unwrap_err();
    let password_error = ServerVerifier::from_credentials("Alice", "Secret\0Password").unwrap_err();
    let username_diagnostics = format!("{username_error:?} {username_error}");
    assert!(!username_diagnostics.contains("Secret"));
    assert!(!username_diagnostics.contains("Name"));
    assert!(Error::source(&username_error).is_none());

    let password_diagnostics = format!("{password_error:?} {password_error}");
    assert!(!password_diagnostics.contains("Secret"));
    assert!(Error::source(&password_error).is_none());
}

proptest! {
    #[test]
    fn arbitrary_username_validation_preserves_only_canonical_valid_ascii(input in any::<String>()) {
        if let Ok(username) = CanonicalUsername::try_from(input.as_str()) {
            prop_assert!(!input.is_empty());
            prop_assert!(input.len() <= 16);
            prop_assert!(input.bytes().all(|byte| byte.is_ascii() && !byte.is_ascii_control()));
            prop_assert_eq!(username.as_ref(), input.to_ascii_uppercase());

            let normalized_again = CanonicalUsername::try_from(username.as_ref()).unwrap();
            prop_assert_eq!(&normalized_again, &username);
            let lowercase = CanonicalUsername::try_from(input.to_ascii_lowercase().as_str()).unwrap();
            prop_assert_eq!(lowercase, username);
        }
    }

    #[test]
    fn structured_ascii_username_normalization_is_idempotent(
        bytes in collection::vec(0x20_u8..=0x7e_u8, 1..=16)
    ) {
        let input = String::from_utf8(bytes).unwrap();
        let canonical = CanonicalUsername::try_from(input.as_str()).unwrap();
        let expected = input.to_ascii_uppercase();
        prop_assert_eq!(canonical.as_ref(), expected.as_str());
        prop_assert_eq!(
            &CanonicalUsername::try_from(canonical.as_ref()).unwrap(),
            &canonical
        );
        prop_assert_eq!(
            CanonicalUsername::try_from(input.to_ascii_lowercase().as_str()).unwrap(),
            canonical
        );
    }
}
