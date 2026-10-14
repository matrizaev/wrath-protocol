//! Stateful encrypted-header progress and send-order frame sealing.
//!
//! This layer owns only header-byte cipher progression. It never encrypts or
//! decrypts payloads, consumes socket buffers, selects plaintext transitions, or
//! owns connection recovery.

use std::fmt;

pub use self::error::EncryptedFrameError;
use super::header::{
    ClientFrameHeader, ServerFrameHeader, parse_client_header, parse_server_header,
};
use super::{PreparedClientFrame, PreparedServerFrame};
use crate::crypto::header::{
    ClientHeaderDecrypter, ClientHeaderEncrypter, ServerHeaderDecrypter, ServerHeaderEncrypter,
};

mod error;

/// Progress while decrypting one client-to-server header.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[must_use]
pub enum ClientHeaderProgress {
    /// Header remains incomplete; input bytes consumed by this call are reported.
    Incomplete {
        /// Encrypted octets consumed from this call; following bytes are untouched.
        input_consumed: usize,
        /// Additional encrypted octets needed to finish the six-byte header.
        additional_octets: usize,
    },
    /// Header parsed; payload and following frames remain untouched.
    Complete {
        /// Parsed client header metadata.
        header: ClientFrameHeader,
        /// Encrypted octets consumed from this call.
        input_consumed: usize,
    },
}

/// Progress while decrypting one server-to-client header.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[must_use]
pub enum ServerHeaderProgress {
    /// Header remains incomplete; input bytes consumed by this call are reported.
    Incomplete {
        /// Encrypted octets consumed from this call; following bytes are untouched.
        input_consumed: usize,
        /// Additional encrypted octets needed to finish the header.
        additional_octets: usize,
    },
    /// Header parsed; payload and following frames remain untouched.
    Complete {
        /// Parsed server header metadata.
        header: ServerFrameHeader,
        /// Encrypted octets consumed from this call.
        input_consumed: usize,
    },
}

#[derive(Debug)]
enum ClientPhase {
    Collecting,
    Complete,
    Failed,
}

#[derive(Debug)]
enum ServerPhase {
    Prefix,
    Extension,
    Complete,
    Failed,
}

enum PendingState {
    Client {
        bytes: [u8; 6],
        received: usize,
        phase: ClientPhase,
    },
    Server {
        bytes: [u8; 5],
        received: usize,
        phase: ServerPhase,
    },
}

/// Fixed-storage incremental owner for one encrypted world header.
///
/// Construct in matching direction, retain same value across incomplete
/// results, then create fresh value for next frame. A malformed complete header
/// is terminal because decryption already advanced the stream; discard that
/// connection's corresponding cipher state. No payload octet is consumed.
#[must_use]
pub struct PendingEncryptedHeader {
    state: PendingState,
}

impl PendingEncryptedHeader {
    /// Creates parser for one encrypted client-to-server six-byte header.
    pub const fn client_to_server() -> Self {
        Self {
            state: PendingState::Client {
                bytes: [0; 6],
                received: 0,
                phase: ClientPhase::Collecting,
            },
        }
    }

    /// Creates parser for one encrypted server-to-client four-/five-byte header.
    pub const fn server_to_client() -> Self {
        Self {
            state: PendingState::Server {
                bytes: [0; 5],
                received: 0,
                phase: ServerPhase::Prefix,
            },
        }
    }

    /// Adds bytes for a client-to-server header and decrypts six octets once.
    ///
    /// Incomplete calls do not advance cipher state. Completion stops exactly
    /// at the header; payload bytes in `input` are not consumed. Retain this
    /// parser after an incomplete result. Wrong-direction and already-complete
    /// errors consume no input. A malformed decrypted header returns terminal
    /// error with exact progress; discard stream and decrypter.
    ///
    /// # Errors
    ///
    /// Returns wrong-direction, completed/terminal-state, internal-state, or
    /// malformed-header errors. Malformed-header errors report consumed input
    /// and require discarding the stream.
    ///
    /// # Panics
    ///
    /// Propagates any `wow_srp` panic. No rollback or recovery is promised after
    /// a dependency panic.
    pub fn push_client_to_server(
        &mut self,
        input: &[u8],
        decrypter: &mut ServerHeaderDecrypter,
    ) -> Result<ClientHeaderProgress, EncryptedFrameError> {
        let PendingState::Client {
            bytes,
            received,
            phase,
        } = &mut self.state
        else {
            return Err(EncryptedFrameError::WrongDirection);
        };
        match phase {
            ClientPhase::Complete => return Err(EncryptedFrameError::AlreadyComplete),
            ClientPhase::Failed => return Err(EncryptedFrameError::Terminal),
            ClientPhase::Collecting => {}
        }

        let input_consumed = collect(bytes.as_mut_slice(), received, 6, input).map_err(|()| {
            EncryptedFrameError::InternalState {
                input_consumed: 0,
                header_octets_consumed: *received,
            }
        })?;
        if *received < 6 {
            return Ok(ClientHeaderProgress::Incomplete {
                input_consumed,
                additional_octets: 6_usize.checked_sub(*received).ok_or(
                    EncryptedFrameError::InternalState {
                        input_consumed,
                        header_octets_consumed: *received,
                    },
                )?,
            });
        }

        decrypter.decrypt_client_header(bytes);
        match parse_client_header(bytes.as_slice()) {
            Ok(header) => {
                *phase = ClientPhase::Complete;
                Ok(ClientHeaderProgress::Complete {
                    header,
                    input_consumed,
                })
            }
            Err(source) => {
                *phase = ClientPhase::Failed;
                Err(EncryptedFrameError::InvalidHeader {
                    input_consumed,
                    header_octets_consumed: *received,
                    source,
                })
            }
        }
    }

    /// Adds bytes for server-to-client header; decrypts four first and, only
    /// when its plaintext marker is set, decrypts exactly one extension octet.
    ///
    /// Completion stops exactly at the header; payload bytes remain untouched.
    /// The four-byte prefix is decrypted once even when an extended header's
    /// fifth octet arrives in a later call. Retain this parser after incomplete
    /// results. A malformed decrypted header is terminal; discard stream and
    /// decrypter. Wrong-direction and already-complete errors consume no input.
    ///
    /// # Errors
    ///
    /// Returns wrong-direction, completed/terminal-state, internal-state, or
    /// malformed-header errors. Malformed-header errors report consumed input
    /// and require discarding the stream.
    ///
    /// # Panics
    ///
    /// Propagates any `wow_srp` panic. No rollback or recovery is promised after
    /// a dependency panic.
    pub fn push_server_to_client(
        &mut self,
        input: &[u8],
        decrypter: &mut ClientHeaderDecrypter,
    ) -> Result<ServerHeaderProgress, EncryptedFrameError> {
        let PendingState::Server {
            bytes,
            received,
            phase,
        } = &mut self.state
        else {
            return Err(EncryptedFrameError::WrongDirection);
        };
        match phase {
            ServerPhase::Complete => return Err(EncryptedFrameError::AlreadyComplete),
            ServerPhase::Failed => return Err(EncryptedFrameError::Terminal),
            ServerPhase::Prefix | ServerPhase::Extension => {}
        }

        let prefix_consumed = if matches!(phase, ServerPhase::Prefix) {
            match decrypt_server_prefix(input, bytes, received, phase, decrypter)? {
                ServerPrefixProgress::Ready(progress) => return Ok(progress),
                ServerPrefixProgress::Extended { input_consumed } => input_consumed,
            }
        } else {
            0
        };
        decrypt_server_extension(input, prefix_consumed, bytes, received, phase, decrypter)
    }
}

impl fmt::Debug for PendingEncryptedHeader {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.state {
            PendingState::Client {
                received, phase, ..
            } => formatter
                .debug_struct("PendingEncryptedHeader")
                .field("direction", &"client-to-server")
                .field("received", received)
                .field("phase", phase)
                .finish(),
            PendingState::Server {
                received, phase, ..
            } => formatter
                .debug_struct("PendingEncryptedHeader")
                .field("direction", &"server-to-client")
                .field("received", received)
                .field("phase", phase)
                .finish(),
        }
    }
}

enum ServerPrefixProgress {
    Ready(ServerHeaderProgress),
    Extended { input_consumed: usize },
}

fn decrypt_server_prefix(
    input: &[u8],
    bytes: &mut [u8; 5],
    received: &mut usize,
    phase: &mut ServerPhase,
    decrypter: &mut ClientHeaderDecrypter,
) -> Result<ServerPrefixProgress, EncryptedFrameError> {
    let input_consumed = collect(bytes.as_mut_slice(), received, 4, input).map_err(|()| {
        EncryptedFrameError::InternalState {
            input_consumed: 0,
            header_octets_consumed: *received,
        }
    })?;
    if *received < 4 {
        return Ok(ServerPrefixProgress::Ready(
            ServerHeaderProgress::Incomplete {
                input_consumed,
                additional_octets: 4_usize.checked_sub(*received).ok_or(
                    EncryptedFrameError::InternalState {
                        input_consumed,
                        header_octets_consumed: *received,
                    },
                )?,
            },
        ));
    }
    let prefix = bytes
        .get_mut(..4)
        .ok_or(EncryptedFrameError::InternalState {
            input_consumed,
            header_octets_consumed: *received,
        })?;
    let prefix: &mut [u8; 4] =
        prefix
            .try_into()
            .map_err(|_| EncryptedFrameError::InternalState {
                input_consumed,
                header_octets_consumed: *received,
            })?;
    decrypter.decrypt_server_header_prefix(prefix);
    let first = bytes
        .first()
        .copied()
        .ok_or(EncryptedFrameError::InternalState {
            input_consumed,
            header_octets_consumed: *received,
        })?;
    if first & 0x80 != 0 {
        *phase = ServerPhase::Extension;
        return Ok(ServerPrefixProgress::Extended { input_consumed });
    }
    let header = bytes.get(..4).ok_or(EncryptedFrameError::InternalState {
        input_consumed,
        header_octets_consumed: *received,
    })?;
    parse_server_result(header, phase, input_consumed, *received).map(ServerPrefixProgress::Ready)
}

fn decrypt_server_extension(
    input: &[u8],
    prefix_consumed: usize,
    bytes: &mut [u8; 5],
    received: &mut usize,
    phase: &mut ServerPhase,
    decrypter: &mut ClientHeaderDecrypter,
) -> Result<ServerHeaderProgress, EncryptedFrameError> {
    let extension_input =
        input
            .get(prefix_consumed..)
            .ok_or(EncryptedFrameError::InternalState {
                input_consumed: prefix_consumed,
                header_octets_consumed: *received,
            })?;
    let extension_consumed =
        collect(bytes.as_mut_slice(), received, 5, extension_input).map_err(|()| {
            EncryptedFrameError::InternalState {
                input_consumed: prefix_consumed,
                header_octets_consumed: *received,
            }
        })?;
    let input_consumed = prefix_consumed.checked_add(extension_consumed).ok_or(
        EncryptedFrameError::InternalState {
            input_consumed: prefix_consumed,
            header_octets_consumed: *received,
        },
    )?;
    if *received < 5 {
        return Ok(ServerHeaderProgress::Incomplete {
            input_consumed,
            additional_octets: 5_usize.checked_sub(*received).ok_or(
                EncryptedFrameError::InternalState {
                    input_consumed,
                    header_octets_consumed: *received,
                },
            )?,
        });
    }
    let extension = bytes
        .get_mut(4..5)
        .ok_or(EncryptedFrameError::InternalState {
            input_consumed,
            header_octets_consumed: *received,
        })?;
    let extension: &mut [u8; 1] =
        extension
            .try_into()
            .map_err(|_| EncryptedFrameError::InternalState {
                input_consumed,
                header_octets_consumed: *received,
            })?;
    decrypter.decrypt_server_header_extension(extension);
    parse_server_result(bytes.as_slice(), phase, input_consumed, *received)
}

fn parse_server_result(
    bytes: &[u8],
    phase: &mut ServerPhase,
    input_consumed: usize,
    header_octets_consumed: usize,
) -> Result<ServerHeaderProgress, EncryptedFrameError> {
    match parse_server_header(bytes) {
        Ok(header) => {
            *phase = ServerPhase::Complete;
            Ok(ServerHeaderProgress::Complete {
                header,
                input_consumed,
            })
        }
        Err(source) => {
            *phase = ServerPhase::Failed;
            Err(EncryptedFrameError::InvalidHeader {
                input_consumed,
                header_octets_consumed,
                source,
            })
        }
    }
}

fn collect(
    destination: &mut [u8],
    received: &mut usize,
    target_length: usize,
    input: &[u8],
) -> Result<usize, ()> {
    let remaining = target_length.checked_sub(*received).ok_or(())?;
    let input_consumed = input.len().min(remaining);
    let end = received.checked_add(input_consumed).ok_or(())?;
    let source = input.get(..input_consumed).ok_or(())?;
    let target = destination.get_mut(*received..end).ok_or(())?;
    target.copy_from_slice(source);
    *received = end;
    Ok(input_consumed)
}

/// Owned client-to-server frame with encrypted header and unchanged body.
#[derive(Debug, Eq, PartialEq)]
#[must_use]
pub struct SealedClientFrame(PreparedClientFrame);

impl SealedClientFrame {
    /// Returns the original raw client opcode.
    pub const fn opcode(&self) -> crate::world::opcode::ClientOpcode {
        self.0.opcode()
    }

    /// Borrows complete sealed frame bytes; payload remains plaintext.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        self.0.as_bytes()
    }

    /// Returns the six-byte encrypted-header length.
    #[must_use]
    pub const fn header_len(&self) -> usize {
        self.0.header_len()
    }

    /// Returns exact frame length including header and unchanged payload.
    #[must_use]
    pub fn wire_len(&self) -> usize {
        self.0.wire_len()
    }

    /// Returns payload length.
    #[must_use]
    pub const fn body_len(&self) -> usize {
        self.0.body_len()
    }

    /// Returns owned-buffer capacity for caller storage accounting.
    #[must_use]
    pub fn storage_capacity(&self) -> usize {
        self.0.storage_capacity()
    }
}

/// Owned server-to-client frame with encrypted header and unchanged body.
#[derive(Debug, Eq, PartialEq)]
#[must_use]
pub struct SealedServerFrame(PreparedServerFrame);

impl SealedServerFrame {
    /// Returns the original raw server opcode.
    pub const fn opcode(&self) -> crate::world::opcode::ServerOpcode {
        self.0.opcode()
    }

    /// Borrows complete sealed frame bytes; payload remains plaintext.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        self.0.as_bytes()
    }

    /// Returns the four- or five-byte encrypted-header length.
    #[must_use]
    pub const fn header_len(&self) -> usize {
        self.0.header_len()
    }

    /// Returns exact frame length including header and unchanged payload.
    #[must_use]
    pub fn wire_len(&self) -> usize {
        self.0.wire_len()
    }

    /// Returns payload length.
    #[must_use]
    pub const fn body_len(&self) -> usize {
        self.0.body_len()
    }

    /// Returns owned-buffer capacity for caller storage accounting.
    #[must_use]
    pub fn storage_capacity(&self) -> usize {
        self.0.storage_capacity()
    }
}

/// Encrypts only the six-byte header of an already prepared client frame.
///
/// Frame validation, size arithmetic, and allocation must precede this call.
/// On returned failure, cipher state remains unchanged. On success, retain the
/// sealed frame and retry remaining bytes after partial socket writes; never
/// seal it again. Preparation failure before this call cannot advance cipher.
///
/// # Errors
///
/// Returns [`EncryptedFrameError::PreparedHeaderInvariant`] before cipher
/// advancement if private prepared-frame metadata is inconsistent.
///
/// # Panics
///
/// Propagates any `wow_srp` panic. No rollback or recovery is promised after a
/// dependency panic.
#[must_use = "retain sealed frame and handle invariant errors"]
pub fn seal_client_frame(
    mut frame: PreparedClientFrame,
    encrypter: &mut ClientHeaderEncrypter,
) -> Result<SealedClientFrame, EncryptedFrameError> {
    if frame.header_len() != 6 {
        return Err(EncryptedFrameError::PreparedHeaderInvariant {
            header_len: frame.header_len(),
        });
    }
    let header = frame
        .bytes
        .get_mut(..6)
        .ok_or(EncryptedFrameError::PreparedHeaderInvariant { header_len: 6 })?;
    let header: &mut [u8; 6] = header
        .try_into()
        .map_err(|_| EncryptedFrameError::PreparedHeaderInvariant { header_len: 6 })?;
    encrypter.encrypt_client_header(header);
    Ok(SealedClientFrame(frame))
}

/// Encrypts only the four-/five-byte header of an already prepared server frame.
///
/// Frame validation, size arithmetic, and allocation must precede this call.
/// On returned failure, cipher state remains unchanged. On success, retain the
/// sealed frame and retry remaining bytes after partial socket writes; never
/// seal it again. Preparation failure before this call cannot advance cipher.
///
/// # Errors
///
/// Returns [`EncryptedFrameError::PreparedHeaderInvariant`] before cipher
/// advancement if private prepared-frame metadata is inconsistent.
///
/// # Panics
///
/// Propagates any `wow_srp` panic. No rollback or recovery is promised after a
/// dependency panic.
#[must_use = "retain sealed frame and handle invariant errors"]
pub fn seal_server_frame(
    mut frame: PreparedServerFrame,
    encrypter: &mut ServerHeaderEncrypter,
) -> Result<SealedServerFrame, EncryptedFrameError> {
    match frame.header_len {
        4 => {
            let header =
                frame
                    .bytes
                    .get_mut(..4)
                    .ok_or(EncryptedFrameError::PreparedHeaderInvariant {
                        header_len: frame.header_len,
                    })?;
            let header: &mut [u8; 4] =
                header
                    .try_into()
                    .map_err(|_| EncryptedFrameError::PreparedHeaderInvariant {
                        header_len: frame.header_len,
                    })?;
            encrypter.encrypt_small_server_header(header);
        }
        5 => {
            let header =
                frame
                    .bytes
                    .get_mut(..5)
                    .ok_or(EncryptedFrameError::PreparedHeaderInvariant {
                        header_len: frame.header_len,
                    })?;
            let header: &mut [u8; 5] =
                header
                    .try_into()
                    .map_err(|_| EncryptedFrameError::PreparedHeaderInvariant {
                        header_len: frame.header_len,
                    })?;
            encrypter.encrypt_extended_server_header(header);
        }
        header_len => {
            return Err(EncryptedFrameError::PreparedHeaderInvariant { header_len });
        }
    }
    Ok(SealedServerFrame(frame))
}
