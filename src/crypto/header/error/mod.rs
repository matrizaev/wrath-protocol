use thiserror::Error;

/// Safe failure from Wrath header proof adaptation.
///
/// Proof bytes and session keys are never retained or exposed. Dependency panics
/// propagate and are not converted to this error.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum HeaderCryptoError {
    /// The client header proof did not match the expected server proof.
    #[error("world header proof mismatch")]
    ProofMismatch,
}
