//! Pure world-frame readers, plaintext preparation, and encrypted-header integration.
//!
//! Client frames use a six-byte header and server frames use four- or five-byte
//! headers. This module owns framing and header-crypto composition only: opcodes
//! remain raw protocol values, payload interpretation and sockets stay outside.

pub use self::dispatch::{
    ClientWorldMessage, DispatchError, MiniMoveDispatch, PreparedServerBody, ServerDecodeContext,
    ServerWorldMessage, WorldDecodeLimits, decode_client_body, decode_mini_move_envelope,
    decode_mini_moves, decode_server_body, encode_mini_moves,
};
pub use self::encrypted::{
    ClientHeaderProgress, EncryptedFrameError, PendingEncryptedHeader, SealedClientFrame,
    SealedServerFrame, ServerHeaderProgress, seal_client_frame, seal_server_frame,
};
pub use self::error::FrameError;
pub use self::header::{ClientFrameHeader, ServerFrameHeader};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::world::opcode::{ClientOpcode, ServerOpcode};

mod dispatch;
mod encrypted;
mod error;
mod header;

const CLIENT_HEADER_LENGTH: usize = 6;
const CLIENT_OPCODE_LENGTH: u16 = 4;
const SERVER_SMALL_HEADER_LENGTH: usize = 4;
const SERVER_EXTENDED_HEADER_LENGTH: usize = 5;
const SERVER_OPCODE_LENGTH: u32 = 2;
const SERVER_SMALL_SIZE_MAXIMUM: u32 = 0x7FFF;
const SERVER_SIZE_MAXIMUM: u32 = 0x7F_FFFF;
const CLIENT_BODY_MAXIMUM: usize = 65_531;
const SERVER_BODY_MAXIMUM: usize = 8_388_605;

/// Result of inspecting one frame prefix.
///
/// Incomplete input consumes nothing. Complete input reports exactly how much
/// belongs to the first frame; following bytes remain available to the caller.
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub enum FramePrefix<T> {
    /// More input is required before this frame boundary can be completed.
    Incomplete {
        /// Total input length needed for the next header/body parsing step.
        minimum_total: usize,
    },
    /// One complete frame decoded from the beginning of the input.
    Complete {
        /// Borrowed frame metadata and payload.
        frame: T,
        /// Number of input bytes occupied by this frame.
        consumed: usize,
    },
}

/// Borrowed client-to-server frame with an unencrypted six-byte header.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[must_use]
pub struct ClientFrame<'a> {
    opcode: ClientOpcode,
    body: &'a [u8],
    wire_len: usize,
}

impl<'a> ClientFrame<'a> {
    /// Returns the raw little-endian `u32` client opcode.
    pub const fn opcode(self) -> ClientOpcode {
        self.opcode
    }

    /// Borrows the payload, excluding the six-byte header.
    #[must_use]
    pub const fn body(self) -> &'a [u8] {
        self.body
    }

    /// Returns the header length, always six bytes.
    #[must_use]
    pub const fn header_len(self) -> usize {
        CLIENT_HEADER_LENGTH
    }

    /// Returns the exact frame length, including header and body.
    #[must_use]
    pub const fn wire_len(self) -> usize {
        self.wire_len
    }
}

/// Borrowed server-to-client frame with a small or extended unencrypted header.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[must_use]
pub struct ServerFrame<'a> {
    opcode: ServerOpcode,
    body: &'a [u8],
    header_len: usize,
    wire_len: usize,
}

impl<'a> ServerFrame<'a> {
    /// Returns the raw little-endian `u16` server opcode.
    pub const fn opcode(self) -> ServerOpcode {
        self.opcode
    }

    /// Borrows the payload, excluding the header.
    #[must_use]
    pub const fn body(self) -> &'a [u8] {
        self.body
    }

    /// Returns the observed header length: four or five bytes.
    #[must_use]
    pub const fn header_len(self) -> usize {
        self.header_len
    }

    /// Returns the exact frame length, including header and body.
    #[must_use]
    pub const fn wire_len(self) -> usize {
        self.wire_len
    }
}

/// Owned, fully serialized plaintext client frame.
///
/// Construction validates the u16 size bound and allocates before returning.
/// No cipher state or caller-owned output is modified by this type.
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct PreparedClientFrame {
    opcode: ClientOpcode,
    bytes: Vec<u8>,
    body_len: usize,
}

impl PreparedClientFrame {
    /// Builds one client-to-server frame from raw opcode and payload bytes.
    ///
    /// Client size is a big-endian `u16` including the four-byte little-endian
    /// opcode. Its maximum payload is 65,531 bytes. The output buffer is
    /// prepared privately and returned only after complete serialization.
    ///
    /// # Errors
    ///
    /// Returns [`FrameError::ClientFrameTooLarge`], checked length failure, or
    /// a shared fallible-allocation error. Failure returns no partial frame.
    #[must_use = "handle frame preparation errors"]
    pub fn new(opcode: ClientOpcode, body: &[u8]) -> Result<Self, FrameError> {
        let size = body
            .len()
            .checked_add(usize::from(CLIENT_OPCODE_LENGTH))
            .ok_or(FrameError::LengthOverflow {
                field: "client declared size",
            })?;
        let size = u16::try_from(size).map_err(|_| FrameError::ClientFrameTooLarge {
            body_length: body.len(),
            maximum: CLIENT_BODY_MAXIMUM,
        })?;
        let wire_len =
            CLIENT_HEADER_LENGTH
                .checked_add(body.len())
                .ok_or(FrameError::LengthOverflow {
                    field: "client wire length",
                })?;
        let mut writer = Writer::with_capacity(wire_len)?;
        writer.write_bytes(&size.to_be_bytes())?;
        writer.write_bytes(&opcode.value().to_le_bytes())?;
        writer.write_bytes(body)?;
        Ok(Self {
            opcode,
            bytes: writer.finish(),
            body_len: body.len(),
        })
    }

    /// Returns the raw client opcode stored in the frame.
    pub const fn opcode(&self) -> ClientOpcode {
        self.opcode
    }

    /// Borrows the complete serialized plaintext frame.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// Returns the six-byte header length.
    #[must_use]
    pub const fn header_len(&self) -> usize {
        CLIENT_HEADER_LENGTH
    }

    /// Returns exact serialized frame length.
    #[must_use]
    pub fn wire_len(&self) -> usize {
        self.bytes.len()
    }

    /// Returns serialized payload length.
    #[must_use]
    pub const fn body_len(&self) -> usize {
        self.body_len
    }

    /// Returns the current owned buffer capacity for caller storage accounting.
    #[must_use]
    pub fn storage_capacity(&self) -> usize {
        self.bytes.capacity()
    }

    /// Consumes the prepared frame and returns its complete plaintext bytes.
    #[must_use]
    pub fn into_bytes(self) -> Vec<u8> {
        self.bytes
    }
}

impl AsRef<[u8]> for PreparedClientFrame {
    fn as_ref(&self) -> &[u8] {
        self.as_bytes()
    }
}

/// Owned, fully serialized plaintext server frame.
///
/// Construction uses canonical framing: sizes through `0x7FFF` use a four-byte
/// header; larger sizes use a five-byte header. Decoders also accept a marked
/// extended header whose decoded size is at most `0x7FFF`.
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct PreparedServerFrame {
    opcode: ServerOpcode,
    bytes: Vec<u8>,
    header_len: usize,
    body_len: usize,
}

impl PreparedServerFrame {
    /// Builds one server-to-client frame from raw opcode and payload bytes.
    ///
    /// Server size includes its two-byte opcode and is limited to 23 bits, so
    /// maximum payload length is 8,388,605 bytes. The output is canonical and
    /// is exposed only after complete serialization.
    ///
    /// # Errors
    ///
    /// Returns [`FrameError::ServerFrameTooLarge`], checked length failure, or
    /// a shared fallible-allocation error. Failure returns no partial frame.
    #[must_use = "handle frame preparation errors"]
    pub fn new(opcode: ServerOpcode, body: &[u8]) -> Result<Self, FrameError> {
        let size = body
            .len()
            .checked_add(usize::try_from(SERVER_OPCODE_LENGTH).map_err(|_| {
                FrameError::LengthOverflow {
                    field: "server opcode length",
                }
            })?)
            .ok_or(FrameError::LengthOverflow {
                field: "server declared size",
            })?;
        let size_u32 = u32::try_from(size).map_err(|_| FrameError::ServerFrameTooLarge {
            body_length: body.len(),
            maximum: SERVER_BODY_MAXIMUM,
        })?;
        if size_u32 > SERVER_SIZE_MAXIMUM {
            return Err(FrameError::ServerFrameTooLarge {
                body_length: body.len(),
                maximum: SERVER_BODY_MAXIMUM,
            });
        }
        let header_len = if size_u32 <= SERVER_SMALL_SIZE_MAXIMUM {
            SERVER_SMALL_HEADER_LENGTH
        } else {
            SERVER_EXTENDED_HEADER_LENGTH
        };
        let wire_len = header_len
            .checked_add(body.len())
            .ok_or(FrameError::LengthOverflow {
                field: "server wire length",
            })?;
        let mut writer = Writer::with_capacity(wire_len)?;
        if size_u32 <= SERVER_SMALL_SIZE_MAXIMUM {
            let small_size = u16::try_from(size_u32).map_err(|_| FrameError::LengthOverflow {
                field: "server small size narrowing",
            })?;
            writer.write_bytes(&small_size.to_be_bytes())?;
        } else {
            let [_, first_size, second_size, third_size] = size_u32.to_be_bytes();
            let first = first_size | 0x80;
            writer.write_bytes(&[first, second_size, third_size])?;
        }
        writer.write_bytes(&opcode.value().to_le_bytes())?;
        writer.write_bytes(body)?;
        Ok(Self {
            opcode,
            bytes: writer.finish(),
            header_len,
            body_len: body.len(),
        })
    }

    /// Returns the raw server opcode stored in the frame.
    pub const fn opcode(&self) -> ServerOpcode {
        self.opcode
    }

    /// Borrows the complete serialized plaintext frame.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// Returns the canonical header length: four or five bytes.
    #[must_use]
    pub const fn header_len(&self) -> usize {
        self.header_len
    }

    /// Returns exact serialized frame length.
    #[must_use]
    pub fn wire_len(&self) -> usize {
        self.bytes.len()
    }

    /// Returns serialized payload length.
    #[must_use]
    pub const fn body_len(&self) -> usize {
        self.body_len
    }

    /// Returns the current owned buffer capacity for caller storage accounting.
    #[must_use]
    pub fn storage_capacity(&self) -> usize {
        self.bytes.capacity()
    }

    /// Consumes the prepared frame and returns its complete plaintext bytes.
    #[must_use]
    pub fn into_bytes(self) -> Vec<u8> {
        self.bytes
    }
}

impl AsRef<[u8]> for PreparedServerFrame {
    fn as_ref(&self) -> &[u8] {
        self.as_bytes()
    }
}

/// Decodes one client frame prefix without consuming following frames.
///
/// The client size field is a big-endian `u16` including the four-byte opcode;
/// the opcode is retained losslessly as little-endian `u32`. This raw framing
/// API does not resolve catalog entries or impose `AzerothCore`'s opcode and
/// packet-policy checks.
///
/// # Errors
///
/// Returns typed malformed-size or checked-reader errors. Incomplete headers
/// and bodies are successful [`FramePrefix::Incomplete`] results.
#[must_use = "handle malformed-frame errors and incomplete prefixes"]
pub fn decode_client_prefix(input: &[u8]) -> Result<FramePrefix<ClientFrame<'_>>, FrameError> {
    if input.len() < 2 {
        return Ok(FramePrefix::Incomplete { minimum_total: 2 });
    }
    let mut size_reader = Reader::new(input);
    let size = u16::from_be_bytes(size_reader.read_array::<2>()?);
    if size < CLIENT_OPCODE_LENGTH {
        return Err(FrameError::ClientSizeUnderflow { size });
    }
    if input.len() < CLIENT_HEADER_LENGTH {
        return Ok(FramePrefix::Incomplete {
            minimum_total: CLIENT_HEADER_LENGTH,
        });
    }
    let header_bytes = input
        .get(..CLIENT_HEADER_LENGTH)
        .ok_or(FrameError::LengthOverflow {
            field: "client header boundary",
        })?;
    let header = header::parse_client_header(header_bytes)?;
    if input.len() < header.wire_len() {
        return Ok(FramePrefix::Incomplete {
            minimum_total: header.wire_len(),
        });
    }
    let mut reader = Reader::new(input);
    reader.take(CLIENT_HEADER_LENGTH)?;
    let body = reader.take(header.body_len())?;
    Ok(FramePrefix::Complete {
        frame: ClientFrame {
            opcode: header.opcode(),
            body,
            wire_len: header.wire_len(),
        },
        consumed: header.wire_len(),
    })
}

/// Decodes one complete client frame and rejects any following bytes.
///
/// # Errors
///
/// Returns a size/read error, [`FrameError::Incomplete`] for truncated input,
/// or [`FrameError::TrailingBytes`] when input contains another frame or data.
#[must_use = "handle malformed or incomplete frame errors"]
pub fn decode_client_frame(input: &[u8]) -> Result<ClientFrame<'_>, FrameError> {
    match decode_client_prefix(input)? {
        FramePrefix::Incomplete { minimum_total } => Err(FrameError::Incomplete {
            minimum_total,
            available: input.len(),
        }),
        FramePrefix::Complete { frame, consumed } if consumed == input.len() => Ok(frame),
        FramePrefix::Complete { consumed, .. } => Err(FrameError::TrailingBytes {
            offset: consumed,
            remaining: input
                .len()
                .checked_sub(consumed)
                .ok_or(FrameError::LengthOverflow {
                    field: "client trailing length",
                })?,
        }),
    }
}

/// Decodes one server frame prefix without consuming following frames.
///
/// A clear high bit in the first size octet selects the four-byte header. A set
/// high bit selects the five-byte header; that marker is removed before
/// interpreting the 23-bit big-endian size. Marked extended headers with decoded
/// size at or below `0x7FFF` are accepted, while writers always emit canonical
/// small headers for those sizes.
///
/// # Errors
///
/// Returns typed malformed-size or checked-reader errors. Incomplete headers
/// and bodies are successful [`FramePrefix::Incomplete`] results.
#[must_use = "handle malformed-frame errors and incomplete prefixes"]
pub fn decode_server_prefix(input: &[u8]) -> Result<FramePrefix<ServerFrame<'_>>, FrameError> {
    let Some(first) = input.first() else {
        return Ok(FramePrefix::Incomplete { minimum_total: 2 });
    };
    let extended = *first & 0x80 != 0;
    let header_len = if extended {
        SERVER_EXTENDED_HEADER_LENGTH
    } else {
        SERVER_SMALL_HEADER_LENGTH
    };
    let size_width = if extended { 3 } else { 2 };
    if input.len() < size_width {
        return Ok(FramePrefix::Incomplete {
            minimum_total: size_width,
        });
    }
    let mut size_reader = Reader::new(input);
    let size = if extended {
        let [first_size, second_size, third_size] = size_reader.read_array::<3>()?;
        u32::from_be_bytes([0, first_size & 0x7F, second_size, third_size])
    } else {
        u32::from(u16::from_be_bytes(size_reader.read_array::<2>()?))
    };
    if size < SERVER_OPCODE_LENGTH {
        return Err(FrameError::ServerSizeUnderflow { size });
    }
    if input.len() < header_len {
        return Ok(FramePrefix::Incomplete {
            minimum_total: header_len,
        });
    }
    let header_bytes = input.get(..header_len).ok_or(FrameError::LengthOverflow {
        field: "server header boundary",
    })?;
    let header = header::parse_server_header(header_bytes)?;
    if input.len() < header.wire_len() {
        return Ok(FramePrefix::Incomplete {
            minimum_total: header.wire_len(),
        });
    }
    let mut reader = Reader::new(input);
    reader.take(header.header_len())?;
    let body = reader.take(header.body_len())?;
    Ok(FramePrefix::Complete {
        frame: ServerFrame {
            opcode: header.opcode(),
            body,
            header_len: header.header_len(),
            wire_len: header.wire_len(),
        },
        consumed: header.wire_len(),
    })
}

/// Decodes one complete server frame and rejects any following bytes.
///
/// # Errors
///
/// Returns a size/read error, [`FrameError::Incomplete`] for truncated input,
/// or [`FrameError::TrailingBytes`] when input contains another frame or data.
#[must_use = "handle malformed or incomplete frame errors"]
pub fn decode_server_frame(input: &[u8]) -> Result<ServerFrame<'_>, FrameError> {
    match decode_server_prefix(input)? {
        FramePrefix::Incomplete { minimum_total } => Err(FrameError::Incomplete {
            minimum_total,
            available: input.len(),
        }),
        FramePrefix::Complete { frame, consumed } if consumed == input.len() => Ok(frame),
        FramePrefix::Complete { consumed, .. } => Err(FrameError::TrailingBytes {
            offset: consumed,
            remaining: input
                .len()
                .checked_sub(consumed)
                .ok_or(FrameError::LengthOverflow {
                    field: "server trailing length",
                })?,
        }),
    }
}
