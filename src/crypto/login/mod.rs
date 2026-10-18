//! Public wow_srp-backed boundary for login protocol ingredients.
//!
//! Wire arrays stay in their native little-endian byte representation. This
//! module validates crypto-specific credentials and fixed parameters, but does
//! not own packet codecs, account storage, login policy, or session orchestration.

use std::fmt;

use wow_srp::client::{SrpClient, SrpClientChallenge};
use wow_srp::normalized_string::NormalizedString;
use wow_srp::server::{SrpProof, SrpServer, SrpVerifier};
use wow_srp::{
    GENERATOR, LARGE_SAFE_PRIME_LITTLE_ENDIAN, PublicKey, error::MatchProofsError,
    error::NormalizedStringError,
};

pub use self::error::{CredentialErrorKind, CredentialField, LoginCryptoError, PublicKeyContext};

mod error;
#[cfg(test)]
mod tests;

/// Canonical account identity accepted by build-12340 SRP credential rules.
///
/// The value contains a 1–16-byte, noncontrol ASCII username in uppercase. It
/// does not contain a password or SRP state. Matching uses canonical spelling;
/// wire account names remain case-preserving and are validated independently.
/// Its `Debug` output shows canonical spelling only.
///
/// ```
/// use std::error::Error;
///
/// use wrath_protocol::crypto::login::{CanonicalUsername, ServerVerifier};
/// use wrath_protocol::login::messages::logon_challenge_reply::{
///     SmsgLogonChallengeReply, LogonChallengeSuccess, SecurityChallenge,
/// };
///
/// # fn main() -> Result<(), Box<dyn Error>> {
/// let provisioned = ServerVerifier::from_credentials("Alice", "secret")?;
/// let account_name = CanonicalUsername::try_from(provisioned.username())?;
/// let verifier = *provisioned.password_verifier();
/// let salt = *provisioned.salt();
///
/// let incoming_name = CanonicalUsername::try_from("aLiCe")?;
/// if incoming_name.as_ref() == account_name.as_ref() {
///     let challenge = ServerVerifier::from_database(account_name.as_ref(), verifier, salt)?
///         .challenge();
///     let success = LogonChallengeSuccess::try_new(
///         *challenge.server_public_key(),
///         vec![challenge.generator()],
///         challenge.large_safe_prime().to_vec(),
///         *challenge.salt(),
///         [0; 16],
///         SecurityChallenge::try_new(None, None, None, 0)?,
///     )?;
///     let _packet = SmsgLogonChallengeReply::Success(success).encode_packet()?;
/// }
/// # Ok(())
/// # }
/// ```
#[derive(Clone, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[must_use]
pub struct CanonicalUsername(NormalizedString);

impl TryFrom<&str> for CanonicalUsername {
    type Error = LoginCryptoError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        normalize_credential(value, CredentialField::Username).map(Self)
    }
}

impl AsRef<str> for CanonicalUsername {
    fn as_ref(&self) -> &str {
        self.0.as_ref()
    }
}

impl CanonicalUsername {
    pub(crate) const fn as_normalized(&self) -> &NormalizedString {
        &self.0
    }
}

impl fmt::Debug for CanonicalUsername {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_tuple("CanonicalUsername")
            .field(&self.as_ref())
            .finish()
    }
}

/// Server-side verifier prepared from stored build-12340 account ingredients.
///
/// This owns a normalized username and opaque verifier/salt values. Stored
/// verifier bytes are not public keys and receive no public-key validation.
#[must_use]
pub struct ServerVerifier(SrpVerifier);

impl ServerVerifier {
    /// Validates credentials and provisions randomized SRP verifier and salt.
    ///
    /// Username is validated before password; both must be 1–16-byte,
    /// noncontrol ASCII and use published SRP uppercase normalization. The
    /// password is not retained in the returned wrapper. Returned verifier
    /// material is sensitive and should not be logged; callers own its storage
    /// and protection. Transient dependency values are not promised to be erased.
    ///
    /// # Errors
    ///
    /// Returns [`LoginCryptoError::InvalidCredential`] for the first invalid
    /// field, with username taking priority over password.
    ///
    /// # Panics
    ///
    /// Propagates `wow_srp` panics if randomized salt generation fails. No
    /// rollback or recovery is promised after a dependency panic; see this
    /// crate's `wow_srp` trust policy.
    pub fn from_credentials(username: &str, password: &str) -> Result<Self, LoginCryptoError> {
        let username = normalize_credential(username, CredentialField::Username)?;
        let password = normalize_credential(password, CredentialField::Password)?;
        Ok(Self(SrpVerifier::from_username_and_password(
            username, password,
        )))
    }

    /// Borrows this verifier's canonical uppercase username.
    #[must_use]
    pub fn username(&self) -> &str {
        self.0.username()
    }

    /// Borrows the 32-byte stored password verifier in native little-endian order.
    ///
    /// Verifier material is sensitive even though it is not a public key; callers
    /// should not log it.
    #[must_use]
    pub const fn password_verifier(&self) -> &[u8; 32] {
        self.0.password_verifier()
    }

    /// Borrows the 32-byte salt in native little-endian order.
    #[must_use]
    pub const fn salt(&self) -> &[u8; 32] {
        self.0.salt()
    }

    /// Validates username for SRP and wraps stored verifier and salt bytes.
    ///
    /// `verifier` and `salt` are preserved as fixed 32-byte little-endian arrays.
    /// The caller owns their persistence and account eligibility.
    ///
    /// # Errors
    ///
    /// Returns [`LoginCryptoError::InvalidCredential`] if username cannot be
    /// normalized by `wow_srp`'s published 1–16 byte ASCII rules.
    pub fn from_database(
        username: &str,
        verifier: [u8; 32],
        salt: [u8; 32],
    ) -> Result<Self, LoginCryptoError> {
        let username = normalize_credential(username, CredentialField::Username)?;
        Ok(Self(SrpVerifier::from_database_values(
            username, verifier, salt,
        )))
    }

    /// Consumes verifier and creates a randomized server challenge.
    ///
    /// # Panics
    ///
    /// Propagates `wow_srp` panics on RNG failure or an invalid randomly
    /// generated server public key. No rollback or recovery is promised after
    /// a dependency panic; see this crate's `wow_srp` trust policy.
    pub fn challenge(self) -> ServerChallenge {
        ServerChallenge(self.0.into_proof())
    }
}

impl fmt::Debug for ServerVerifier {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ServerVerifier")
            .finish_non_exhaustive()
    }
}

/// Server's one-use SRP challenge and proof verifier.
///
/// The wrapped `wow_srp` proof is secret-bearing and intentionally not cloneable
/// or exposed through `Debug`.
#[must_use]
pub struct ServerChallenge(SrpProof);

impl ServerChallenge {
    /// Returns the fixed build-12340 SRP generator `7`.
    #[must_use]
    pub const fn generator(&self) -> u8 {
        GENERATOR
    }

    /// Borrows the fixed build-12340 32-byte prime in native little-endian order.
    #[must_use]
    pub const fn large_safe_prime(&self) -> &[u8; 32] {
        &LARGE_SAFE_PRIME_LITTLE_ENDIAN
    }

    /// Borrows the 32-byte server public key B without byte reversal.
    #[must_use]
    pub const fn server_public_key(&self) -> &[u8; 32] {
        self.0.server_public_key()
    }

    /// Borrows the 32-byte salt without byte reversal.
    #[must_use]
    pub const fn salt(&self) -> &[u8; 32] {
        self.0.salt()
    }

    /// Consumes challenge, validates client key, and verifies client proof M1.
    ///
    /// On ordinary validation or proof mismatch error, challenge is consumed.
    /// On success returns server session and the 20-byte server proof M2 in
    /// native byte order.
    ///
    /// # Errors
    ///
    /// Returns a contextual public-key error or redacted
    /// [`LoginCryptoError::ProofMismatch`].
    ///
    /// # Panics
    ///
    /// Propagates `wow_srp` panics if session-key calculation encounters an
    /// all-zero intermediate, or if reconnect-data RNG fails after a
    /// matching client proof. The `Result` does not cover these panics; no
    /// rollback or recovery is promised after one.
    pub fn verify(
        self,
        client_public_key: [u8; 32],
        proof: [u8; 20],
    ) -> Result<(ServerSession, [u8; 20]), LoginCryptoError> {
        let client_public_key = PublicKey::from_le_bytes(client_public_key).map_err(|source| {
            LoginCryptoError::InvalidPublicKey {
                context: PublicKeyContext::Client,
                source,
            }
        })?;
        let (session, server_proof) = self
            .0
            .into_server(client_public_key, proof)
            .map_err(|_source: MatchProofsError| LoginCryptoError::ProofMismatch)?;
        Ok((ServerSession(session), server_proof))
    }
}

impl fmt::Debug for ServerChallenge {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ServerChallenge")
            .finish_non_exhaustive()
    }
}

/// Client's one-use SRP challenge, including its 32-byte public key A and M1.
///
/// Password, private-key material, session key, public key, and proof remain
/// inside `wow_srp` and are hidden from `Debug`.
#[must_use]
pub struct ClientChallenge(SrpClientChallenge);

impl ClientChallenge {
    /// Validates fixed build-12340 parameters and credentials, then creates SRP
    /// client challenge from server public key and salt.
    ///
    /// `generator` must be exactly `[0x07]`; `prime` must exactly equal the
    /// published 32-byte little-endian build-12340 prime. These checks do not
    /// narrow structurally valid packet arrays. Server public key B is validated
    /// by `PublicKey::from_le_bytes` after credential normalization.
    ///
    /// # Errors
    ///
    /// Returns unsupported-parameter, secret-safe credential, or contextual
    /// public-key validation error. SRP calculation starts only after all
    /// boundary checks pass.
    ///
    /// # Panics
    ///
    /// Propagates `wow_srp` panics on RNG failure, an invalid randomly generated
    /// client public key, or an all-zero intermediate during session-key
    /// interleaving. No rollback or
    /// recovery is promised after a dependency panic.
    pub fn new(
        username: &str,
        password: &str,
        generator: &[u8],
        prime: &[u8],
        server_public_key: [u8; 32],
        salt: [u8; 32],
    ) -> Result<Self, LoginCryptoError> {
        if generator != [GENERATOR] || prime != LARGE_SAFE_PRIME_LITTLE_ENDIAN {
            return Err(LoginCryptoError::UnsupportedParameters);
        }
        let username = normalize_credential(username, CredentialField::Username)?;
        let password = normalize_credential(password, CredentialField::Password)?;
        let server_public_key = PublicKey::from_le_bytes(server_public_key).map_err(|source| {
            LoginCryptoError::InvalidPublicKey {
                context: PublicKeyContext::Server,
                source,
            }
        })?;
        Ok(Self(SrpClientChallenge::new(
            username,
            password,
            GENERATOR,
            LARGE_SAFE_PRIME_LITTLE_ENDIAN,
            server_public_key,
            salt,
        )))
    }

    /// Borrows client public key A as its 32 wire bytes.
    #[must_use]
    pub const fn client_public_key(&self) -> &[u8; 32] {
        self.0.client_public_key()
    }

    /// Borrows client proof M1 as its 20 wire bytes.
    #[must_use]
    pub const fn client_proof(&self) -> &[u8; 20] {
        self.0.client_proof()
    }

    /// Consumes challenge and verifies server proof M2.
    ///
    /// Ordinary mismatch consumes this challenge and returns only a redacted
    /// proof error; dependency proof values are never retained or exposed.
    ///
    /// # Errors
    ///
    /// Returns [`LoginCryptoError::ProofMismatch`] if M2 does not match.
    pub fn verify(self, proof: [u8; 20]) -> Result<ClientSession, LoginCryptoError> {
        self.0
            .verify_server_proof(proof)
            .map(ClientSession)
            .map_err(|_source: MatchProofsError| LoginCryptoError::ProofMismatch)
    }
}

impl fmt::Debug for ClientChallenge {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ClientChallenge")
            .finish_non_exhaustive()
    }
}

/// Authenticated client SRP state with borrowed session-key access.
///
/// Session key bytes are not copied by the accessor; callers own their secure
/// retention and protection.
#[must_use]
pub struct ClientSession(SrpClient);

impl ClientSession {
    /// Borrows the 40-byte session key in its native byte order.
    #[must_use]
    pub const fn session_key(&self) -> &[u8; 40] {
        self.0.session_key()
    }

    /// Calculates client reconnect data and 20-byte proof for server challenge.
    ///
    /// The client session is unchanged on normal return. Returned bytes are
    /// preserved exactly and are not endian-reversed.
    ///
    /// # Panics
    ///
    /// Propagates `wow_srp` RNG panics while creating reconnect client data. No
    /// rollback or recovery is promised after a dependency panic.
    pub fn reconnect(&self, server_data: [u8; 16]) -> ReconnectValues {
        let values = self.0.calculate_reconnect_values(server_data);
        ReconnectValues {
            client_data: values.challenge_data,
            proof: values.proof,
        }
    }
}

impl fmt::Debug for ClientSession {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ClientSession")
            .finish_non_exhaustive()
    }
}

/// Client reconnect data and its proof, each retained in native wire order.
#[must_use]
pub struct ReconnectValues {
    client_data: [u8; 16],
    proof: [u8; 20],
}

impl ReconnectValues {
    /// Borrows the 16-byte client reconnect data.
    #[must_use]
    pub const fn client_data(&self) -> &[u8; 16] {
        &self.client_data
    }

    /// Borrows the 20-byte reconnect proof.
    #[must_use]
    pub const fn proof(&self) -> &[u8; 20] {
        &self.proof
    }
}

impl fmt::Debug for ReconnectValues {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ReconnectValues")
            .finish_non_exhaustive()
    }
}

/// Authenticated server SRP state with reconnect challenge verification.
///
/// Session key bytes are not copied by the accessor; callers own their secure
/// retention and protection.
#[must_use]
pub struct ServerSession(SrpServer);

impl ServerSession {
    /// Borrows the 40-byte session key in its native byte order.
    #[must_use]
    pub const fn session_key(&self) -> &[u8; 40] {
        self.0.session_key()
    }

    /// Borrows the current 16-byte server reconnect challenge.
    ///
    /// Read this value before each reconnect attempt. Every normal-return
    /// verification refreshes the challenge, whether the proof matches or not;
    /// random bytes are not guaranteed to differ from prior bytes.
    #[must_use]
    pub const fn reconnect_challenge(&self) -> &[u8; 16] {
        self.0.reconnect_challenge_data()
    }

    /// Verifies client reconnect data/proof and refreshes challenge on either
    /// normal `true` or `false` return.
    ///
    /// Callers must read [`Self::reconnect_challenge`] before each attempt.
    ///
    /// # Panics
    ///
    /// Propagates `wow_srp` RNG panics while refreshing the challenge, including
    /// after either proof outcome. No rollback, retry-safety, or recovery is
    /// promised after a dependency panic.
    #[must_use]
    pub fn verify_reconnect(&mut self, client_data: [u8; 16], proof: [u8; 20]) -> bool {
        self.0.verify_reconnection_attempt(client_data, proof)
    }
}

impl fmt::Debug for ServerSession {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ServerSession")
            .finish_non_exhaustive()
    }
}

fn normalize_credential(
    value: &str,
    field: CredentialField,
) -> Result<NormalizedString, LoginCryptoError> {
    NormalizedString::new(value).map_err(|error| {
        let kind = match error {
            NormalizedStringError::StringTooLong => CredentialErrorKind::Length,
            NormalizedStringError::CharacterNotAllowed(_) => {
                CredentialErrorKind::DisallowedCharacter
            }
        };
        LoginCryptoError::InvalidCredential { field, kind }
    })
}
