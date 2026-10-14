use thiserror::Error;

use crate::world::framing::FrameError;

/// Failure while sealing or incrementally decrypting one world header.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum EncryptedFrameError {
    /// Pending header was used with decrypter for opposite direction.
    #[error("pending encrypted header direction does not match operation")]
    WrongDirection,
    /// Header parser was already completed; create a fresh pending header.
    #[error("encrypted header is already complete")]
    AlreadyComplete,
    /// Header parser reached malformed input after irreversible decryption.
    #[error(
        "malformed encrypted header after consuming {input_consumed} input octets ({header_octets_consumed} total header octets); discard stream"
    )]
    InvalidHeader {
        /// Encrypted input octets consumed by the failing `push` call.
        input_consumed: usize,
        /// Total ciphertext octets consumed for this header across all calls.
        header_octets_consumed: usize,
        /// Checked plaintext frame-header failure.
        #[source]
        source: FrameError,
    },
    /// Header parser was made terminal by an earlier malformed complete header.
    #[error("encrypted header parser is terminal; discard stream")]
    Terminal,
    /// A private prepared-frame invariant failed before cipher advancement.
    #[error("prepared frame has invalid header length {header_len}")]
    PreparedHeaderInvariant {
        /// Header length stored by the prepared frame.
        header_len: usize,
    },
    /// A checked internal header-buffer region could not be obtained.
    #[error(
        "encrypted header buffer state is inconsistent after consuming {input_consumed} input octets ({header_octets_consumed} total header octets)"
    )]
    InternalState {
        /// Encrypted input octets consumed by the failing `push` call.
        input_consumed: usize,
        /// Total ciphertext octets consumed for this header across all calls.
        header_octets_consumed: usize,
    },
}
