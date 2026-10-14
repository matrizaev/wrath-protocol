//! Public wow_srp-backed Wrath world-header cryptography.
//!
//! This boundary owns proof adaptation and direction-specific header cipher
//! halves. Callers choose plaintext/encrypted transitions and retain connection
//! state; payload bytes are never transformed here.

use std::fmt;

use wow_srp::normalized_string::NormalizedString;
use wow_srp::wrath_header::{
    ClientCrypto, ClientDecrypterHalf, ClientEncrypterHalf, ProofSeed, ServerCrypto,
    ServerDecrypterHalf, ServerEncrypterHalf,
};

pub use self::error::HeaderCryptoError;
use crate::crypto::login::CanonicalUsername;

mod error;

/// Client endpoint's independent world-header encryption and decryption state.
#[must_use]
pub struct ClientHeaderCrypto(ClientCrypto);

impl ClientHeaderCrypto {
    /// Generates client world proof and header state for server seed.
    ///
    /// The 40-byte session key is consumed by the approved dependency. The
    /// returned proof carries the generated client seed needed by the caller's
    /// auth-session message. Encryption begins only when caller explicitly uses
    /// the returned encrypter.
    ///
    /// # Panics
    ///
    /// Propagates `wow_srp` random-seed panics. No rollback or recovery is
    /// promised after a dependency panic.
    pub fn new(
        username: &CanonicalUsername,
        session_key: [u8; 40],
        server_seed: u32,
    ) -> (ClientHeaderProof, Self) {
        let seed = ProofSeed::new();
        let client_seed = seed.seed();
        let (proof, crypto) =
            seed.into_client_header_crypto(normalized_username(username), session_key, server_seed);
        (ClientHeaderProof { client_seed, proof }, Self(crypto))
    }

    /// Splits client outgoing and incoming cipher progress exactly once.
    pub fn split(self) -> (ClientHeaderEncrypter, ClientHeaderDecrypter) {
        let (encrypter, decrypter) = self.0.split();
        (
            ClientHeaderEncrypter(encrypter),
            ClientHeaderDecrypter(decrypter),
        )
    }
}

impl fmt::Debug for ClientHeaderCrypto {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ClientHeaderCrypto")
            .finish_non_exhaustive()
    }
}

/// Client seed and 20-byte world proof for `CMSG_AUTH_SESSION`.
///
/// Debug output omits proof bytes. The proof is an authentication value and
/// should not be written to diagnostics.
#[must_use]
pub struct ClientHeaderProof {
    client_seed: u32,
    proof: [u8; 20],
}

impl ClientHeaderProof {
    /// Returns client seed in its native `u32` value form.
    #[must_use]
    pub const fn client_seed(&self) -> u32 {
        self.client_seed
    }

    /// Borrows the 20-byte proof in native wire order.
    #[must_use]
    pub const fn proof(&self) -> &[u8; 20] {
        &self.proof
    }
}

impl fmt::Debug for ClientHeaderProof {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ClientHeaderProof")
            .field("client_seed", &self.client_seed)
            .finish_non_exhaustive()
    }
}

/// One-use server seed retained from the outgoing world auth challenge.
///
/// Keep this value until matching client proof verification. It cannot be
/// reconstructed from its public `u32` after consumption because `wow_srp` exposes
/// no public seed-import API.
#[must_use]
pub struct ServerHeaderSeed(ProofSeed);

impl ServerHeaderSeed {
    /// Creates random seed for the server's world auth challenge.
    ///
    /// # Panics
    ///
    /// Propagates `wow_srp` random-seed panics. No rollback or recovery is
    /// promised after a dependency panic.
    pub fn new() -> Self {
        Self(ProofSeed::new())
    }

    /// Returns seed value to serialize in the server's world auth challenge.
    #[must_use]
    pub const fn value(&self) -> u32 {
        self.0.seed()
    }

    /// Verifies client proof and creates server world-header crypto.
    ///
    /// Seed is consumed on either normal success or proof mismatch. The
    /// dependency returns only a proof mismatch; diagnostics from this boundary
    /// never expose either proof or the session key.
    ///
    /// # Errors
    ///
    /// Returns [`HeaderCryptoError::ProofMismatch`] when supplied client proof
    /// does not match this seed, username, client seed, and session key.
    pub fn verify(
        self,
        username: &CanonicalUsername,
        session_key: [u8; 40],
        client_proof: [u8; 20],
        client_seed: u32,
    ) -> Result<ServerHeaderCrypto, HeaderCryptoError> {
        self.0
            .into_server_header_crypto(
                normalized_username(username),
                session_key,
                client_proof,
                client_seed,
            )
            .map(ServerHeaderCrypto)
            .map_err(|_source| HeaderCryptoError::ProofMismatch)
    }
}

impl fmt::Debug for ServerHeaderSeed {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ServerHeaderSeed")
            .finish_non_exhaustive()
    }
}

impl Default for ServerHeaderSeed {
    /// Creates a random server seed; propagates dependency RNG panics.
    fn default() -> Self {
        Self::new()
    }
}

/// Server endpoint's independent world-header encryption and decryption state.
#[must_use]
pub struct ServerHeaderCrypto(ServerCrypto);

impl ServerHeaderCrypto {
    /// Splits server outgoing and incoming cipher progress exactly once.
    pub fn split(self) -> (ServerHeaderEncrypter, ServerHeaderDecrypter) {
        let (encrypter, decrypter) = self.0.split();
        (
            ServerHeaderEncrypter(encrypter),
            ServerHeaderDecrypter(decrypter),
        )
    }
}

impl fmt::Debug for ServerHeaderCrypto {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ServerHeaderCrypto")
            .finish_non_exhaustive()
    }
}

/// Client-to-server six-byte header encrypter.
#[must_use]
pub struct ClientHeaderEncrypter(ClientEncrypterHalf);

impl ClientHeaderEncrypter {
    /// Encrypts exactly one six-byte client header, advancing this stream once.
    ///
    /// The slice excludes payload bytes. Encrypting a serialized frame's payload
    /// here would desynchronize the peer.
    pub fn encrypt_client_header(&mut self, header: &mut [u8; 6]) {
        self.0.encrypt(header);
    }
}

impl fmt::Debug for ClientHeaderEncrypter {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ClientHeaderEncrypter")
            .finish_non_exhaustive()
    }
}

/// Server-to-client four-/five-byte header encrypter.
#[must_use]
pub struct ServerHeaderEncrypter(ServerEncrypterHalf);

impl ServerHeaderEncrypter {
    /// Encrypts exactly one four-byte small server header.
    pub fn encrypt_small_server_header(&mut self, header: &mut [u8; 4]) {
        self.0.encrypt(header);
    }

    /// Encrypts exactly one five-byte extended server header.
    pub fn encrypt_extended_server_header(&mut self, header: &mut [u8; 5]) {
        self.0.encrypt(header);
    }
}

impl fmt::Debug for ServerHeaderEncrypter {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ServerHeaderEncrypter")
            .finish_non_exhaustive()
    }
}

/// Client-to-server six-byte header decrypter.
#[must_use]
pub struct ServerHeaderDecrypter(ServerDecrypterHalf);

impl ServerHeaderDecrypter {
    /// Decrypts exactly one six-byte client header, advancing this stream once.
    pub fn decrypt_client_header(&mut self, header: &mut [u8; 6]) {
        self.0.decrypt(header);
    }
}

impl fmt::Debug for ServerHeaderDecrypter {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ServerHeaderDecrypter")
            .finish_non_exhaustive()
    }
}

/// Server-to-client header decrypter.
///
/// For each server header, decrypt four bytes first. Only when the decrypted
/// first size octet has bit `0x80` set, decrypt exactly one extension byte next.
#[must_use]
pub struct ClientHeaderDecrypter(ClientDecrypterHalf);

impl ClientHeaderDecrypter {
    /// Decrypts four initial bytes of one server header.
    pub fn decrypt_server_header_prefix(&mut self, header: &mut [u8; 4]) {
        self.0.decrypt(header);
    }

    /// Decrypts the one extension octet following a marked four-byte prefix.
    pub fn decrypt_server_header_extension(&mut self, extension: &mut [u8; 1]) {
        self.0.decrypt(extension);
    }
}

impl fmt::Debug for ClientHeaderDecrypter {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ClientHeaderDecrypter")
            .finish_non_exhaustive()
    }
}

fn normalized_username(username: &CanonicalUsername) -> &NormalizedString {
    username.as_normalized()
}
