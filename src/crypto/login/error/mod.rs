//! Typed, secret-safe errors for login cryptography adaptation.

use thiserror::Error;
use wow_srp::error::InvalidPublicKeyError;

/// Credential field rejected by published SRP string normalization.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum CredentialField {
    /// Login account name.
    Username,
    /// Login password.
    Password,
}

/// Safe category for a credential normalization failure.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum CredentialErrorKind {
    /// Credential is empty or exceeds the published 16-byte limit.
    Length,
    /// Credential contains non-ASCII or control characters.
    DisallowedCharacter,
}

/// Context in which a public-key validation error occurred.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum PublicKeyContext {
    /// Server public key received by a client.
    Server,
    /// Client public key received by a server.
    Client,
}

/// Errors returned by this crate's login cryptography boundary.
///
/// Diagnostics never contain credentials or proof bytes. Dependency panics are
/// not converted to this error type.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum LoginCryptoError {
    /// Username or password failed published SRP string normalization.
    #[error("invalid {field:?} credential ({kind:?})")]
    InvalidCredential {
        /// Credential role that failed validation.
        field: CredentialField,
        /// Secret-safe normalization failure category.
        kind: CredentialErrorKind,
    },
    /// Generator or prime differs from fixed build-12340 SRP parameters.
    #[error("unsupported SRP parameters for build 12340")]
    UnsupportedParameters,
    /// Public key failed `wow_srp`'s published public-key validation.
    #[error("invalid {context:?} public key")]
    InvalidPublicKey {
        /// Public-key role that failed validation.
        context: PublicKeyContext,
        /// Safe typed validation cause from `wow_srp`.
        #[source]
        source: InvalidPublicKeyError,
    },
    /// Supplied SRP proof did not match the expected proof.
    #[error("SRP proof mismatch")]
    ProofMismatch,
}
