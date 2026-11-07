//! Build-12340 world compression composition and compound envelopes.
//!
//! `SMSG_COMPRESSED_UPDATE_OBJECT` (`0x01F6`) exposes its inflated update-body
//! bytes for the separately owned object-update codec. `SMSG_MULTIPLE_MOVES`
//! (`0x051E`) and `SMSG_COMPRESSED_MOVES` (`0x02FB`) validate mini-message
//! boundaries and preserve each raw server opcode/body; ordinary child payload
//! interpretation remains with the owning message codecs. This module also
//! mediates single zlib streams used by compressed fields in world messages.

use std::collections::TryReserveError;

pub use self::error::EnvelopeError;
pub use self::multiple_packets::SmsgMultiplePackets;
pub use self::server_payload::ServerWorldPayload;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
pub use crate::compression::ZlibCompressionLevel;
use crate::compression::{CompressionError, compress_zlib, decompress_zlib};
use crate::world::messages::lfg::KickReasonContext;
use crate::world::opcode::ServerOpcode;

mod error;
pub mod multiple_packets;
pub mod server_payload;

/// Caller-selected limits for world body decoding.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct WorldDecodeLimits {
    /// Maximum number of bytes produced by one compressed world payload.
    pub decompressed_output_limit: usize,
}

impl WorldDecodeLimits {
    /// Creates limits with the caller's maximum decompressed byte count.
    pub const fn new(decompressed_output_limit: usize) -> Self {
        Self {
            decompressed_output_limit,
        }
    }
}

/// Caller-supplied ordered context required by selected server payloads.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct ServerDecodeContext<'a> {
    /// Expected addon-record count for each `SMSG_ADDON_INFO`, in wire order.
    pub expected_addon_counts: &'a [usize],
    /// Native glue state for each `SMSG_KICK_REASON`, in wire order.
    pub kick_reason_contexts: &'a [KickReasonContext],
}

/// One length-delimited child in a movement envelope.
///
/// The u8 length covers the two-byte little-endian server opcode and body, but
/// excludes its own prefix. The body remains raw here; this type does not imply
/// that a child payload codec has been implemented.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct MiniMoveMessage {
    opcode: ServerOpcode,
    body: Vec<u8>,
    wire_length: u8,
}

impl MiniMoveMessage {
    /// Creates one child, rejecting payloads that cannot fit its u8 length.
    ///
    /// The native envelope permits any u16 opcode; it does not use the
    /// incomplete four-value reference enum as an allowlist.
    ///
    /// # Errors
    ///
    /// Returns [`EnvelopeError::MiniMoveTooLong`] when opcode plus body exceeds
    /// the u8 child-length field, or a checked-length error.
    pub fn new(opcode: ServerOpcode, body: Vec<u8>) -> Result<Self, EnvelopeError> {
        let wire_length = body
            .len()
            .checked_add(2)
            .ok_or(EnvelopeError::LengthOverflow {
                field: "mini-message opcode and body length",
            })?;
        let maximum_body_length =
            usize::from(u8::MAX)
                .checked_sub(2)
                .ok_or(EnvelopeError::LengthOverflow {
                    field: "mini-message maximum body length",
                })?;
        let wire_length =
            u8::try_from(wire_length).map_err(|_| EnvelopeError::MiniMoveTooLong {
                body_length: body.len(),
                maximum: maximum_body_length,
            })?;
        Ok(Self {
            opcode,
            body,
            wire_length,
        })
    }

    /// Returns the raw little-endian u16 child opcode value.
    pub const fn opcode(&self) -> ServerOpcode {
        self.opcode
    }

    /// Borrows the opcode-specific child body, excluding its opcode.
    #[must_use]
    pub fn body(&self) -> &[u8] {
        &self.body
    }

    /// Returns the child wire length, excluding its one-byte length prefix.
    #[must_use]
    pub const fn wire_length(&self) -> u8 {
        self.wire_length
    }

    fn encoded_length(&self) -> Result<usize, EnvelopeError> {
        usize::from(self.wire_length)
            .checked_add(1)
            .ok_or(EnvelopeError::LengthOverflow {
                field: "mini-message encoded length",
            })
    }
}

/// `SMSG_MULTIPLE_MOVES` (`0x051E`) body with exact mini-message boundaries.
///
/// The leading little-endian u32 is the byte length of all mini records after
/// the word. Each record has a u8 length excluding itself, a u16 server opcode,
/// and that opcode's ordinary body. Record opcodes are preserved without an
/// allowlist; unknown child bodies remain uninterpreted.
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct MultipleMoves {
    moves: Vec<MiniMoveMessage>,
    region_length: u32,
    body_length: usize,
}

impl MultipleMoves {
    /// Creates a compound movement body after checking its u32 region length.
    ///
    /// # Errors
    ///
    /// Returns a checked-length error if mini records exceed the u32 region
    /// field or host addressable body length.
    pub fn new(moves: Vec<MiniMoveMessage>) -> Result<Self, EnvelopeError> {
        let region_length = records_length(&moves)?;
        let region_length =
            u32::try_from(region_length).map_err(|_| EnvelopeError::LengthOverflow {
                field: "multiple-moves region u32",
            })?;
        let body_length = usize::try_from(region_length)
            .map_err(|_| EnvelopeError::LengthOverflow {
                field: "multiple-moves region host length",
            })?
            .checked_add(4)
            .ok_or(EnvelopeError::LengthOverflow {
                field: "multiple-moves body length",
            })?;
        Ok(Self {
            moves,
            region_length,
            body_length,
        })
    }

    /// Decodes one complete `SMSG_MULTIPLE_MOVES` body.
    ///
    /// # Errors
    ///
    /// Returns truncation, declared-region mismatch, invalid child-length,
    /// allocation, or checked-length errors. Trailing bytes are rejected.
    pub fn decode_body(body: &[u8]) -> Result<Self, EnvelopeError> {
        let mut reader = Reader::new(body);
        let region_length = reader.read_u32_le()?;
        let available = reader.remaining()?;
        let declared =
            usize::try_from(region_length).map_err(|_| EnvelopeError::LengthOverflow {
                field: "multiple-moves declared region",
            })?;
        if declared != available {
            return Err(EnvelopeError::RegionLengthMismatch {
                declared: region_length,
                available,
            });
        }
        let message = Self::decode_region(&mut reader, region_length)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, EnvelopeError> {
        let region_length = reader.read_u32_le()?;
        Self::decode_region(reader, region_length)
    }

    fn decode_region(reader: &mut Reader<'_>, region_length: u32) -> Result<Self, EnvelopeError> {
        let declared =
            usize::try_from(region_length).map_err(|_| EnvelopeError::LengthOverflow {
                field: "multiple-moves declared region",
            })?;
        let records = reader.take(declared)?;
        let moves = decode_records(records)?;
        Self::new(moves)
    }

    /// Encodes the complete body, including the u32 size word.
    ///
    /// # Errors
    ///
    /// Returns checked-length or fallible-allocation errors without exposing a
    /// partial body.
    #[must_use = "handle world envelope encoding errors"]
    pub fn encode_body(&self) -> Result<Vec<u8>, EnvelopeError> {
        let mut writer = Writer::with_capacity(self.body_length)?;
        writer.write_u32_le(self.region_length)?;
        write_records(&self.moves, &mut writer)?;
        Ok(writer.finish())
    }

    /// Borrows all parsed mini-message records in wire order.
    #[must_use]
    pub fn moves(&self) -> &[MiniMoveMessage] {
        &self.moves
    }

    pub(crate) fn into_moves(self) -> Vec<MiniMoveMessage> {
        self.moves
    }
}

/// `SMSG_COMPRESSED_MOVES` (`0x02FB`) after bounded zlib inflation.
///
/// Its leading u32 is the inflated mini-record byte length. Inflated bytes begin
/// directly with mini records; there is no nested u32 region-size word.
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct CompressedMoves {
    moves: Vec<MiniMoveMessage>,
    inflated_length: u32,
}

impl CompressedMoves {
    /// Creates compressed movement content after checking its inflated u32 size.
    ///
    /// # Errors
    ///
    /// Returns a checked-length error if mini records exceed the inflated u32
    /// field.
    pub fn new(moves: Vec<MiniMoveMessage>) -> Result<Self, EnvelopeError> {
        let inflated_length = records_length(&moves)?;
        let inflated_length =
            u32::try_from(inflated_length).map_err(|_| EnvelopeError::LengthOverflow {
                field: "compressed-moves inflated u32",
            })?;
        Ok(Self {
            moves,
            inflated_length,
        })
    }

    /// Decodes one complete body with caller-selected maximum inflated output.
    ///
    /// # Errors
    ///
    /// Returns truncation, malformed/trailing zlib, output-limit, inflated-size,
    /// invalid child-length, allocation, or checked-length errors.
    pub fn decode_body(body: &[u8], output_limit: usize) -> Result<Self, EnvelopeError> {
        let mut reader = Reader::new(body);
        let inflated_length = reader.read_u32_le()?;
        let compressed_length = reader.remaining()?;
        let compressed = reader.take(compressed_length)?;
        reader.finish()?;
        let inflated = inflate_declared(compressed, inflated_length, output_limit)?;
        let moves = decode_records(&inflated)?;
        Self::new(moves)
    }

    /// Compresses mini records into one body using caller-selected zlib effort.
    ///
    /// # Errors
    ///
    /// Returns zlib, checked-length, or fallible-allocation errors without
    /// exposing a partial body.
    #[must_use = "handle world envelope encoding errors"]
    pub fn encode_body(&self, level: ZlibCompressionLevel) -> Result<Vec<u8>, EnvelopeError> {
        let inflated = encode_records(&self.moves, records_length(&self.moves)?)?;
        let compressed = compress_zlib(&inflated, level)?;
        let capacity = compressed
            .len()
            .checked_add(4)
            .ok_or(EnvelopeError::LengthOverflow {
                field: "compressed-moves body length",
            })?;
        let mut writer = Writer::with_capacity(capacity)?;
        writer.write_u32_le(self.inflated_length)?;
        writer.write_bytes(&compressed)?;
        Ok(writer.finish())
    }

    /// Borrows all parsed mini-message records in wire order.
    #[must_use]
    pub fn moves(&self) -> &[MiniMoveMessage] {
        &self.moves
    }

    pub(crate) fn into_moves(self) -> Vec<MiniMoveMessage> {
        self.moves
    }
}

/// `SMSG_COMPRESSED_UPDATE_OBJECT` (`0x01F6`) inflated object-update body.
///
/// The envelope owns the leading u32 inflated length and one complete zlib
/// stream. The returned bytes are not parsed as `SMSG_UPDATE_OBJECT`; that
/// structured payload belongs to SPEC-026.
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct CompressedUpdateObject {
    update_body: Vec<u8>,
    inflated_length: u32,
}

impl CompressedUpdateObject {
    /// Creates an envelope value for one inflated object-update body.
    ///
    /// # Errors
    ///
    /// Returns a checked-length error if the inflated body exceeds the u32 size
    /// field.
    pub fn new(update_body: Vec<u8>) -> Result<Self, EnvelopeError> {
        let inflated_length =
            u32::try_from(update_body.len()).map_err(|_| EnvelopeError::LengthOverflow {
                field: "compressed-update inflated u32",
            })?;
        Ok(Self {
            update_body,
            inflated_length,
        })
    }

    /// Decodes one complete body under caller-selected maximum inflated output.
    ///
    /// # Errors
    ///
    /// Returns truncation, malformed/trailing zlib, output-limit, inflated-size,
    /// allocation, or checked-length errors.
    pub fn decode_body(body: &[u8], output_limit: usize) -> Result<Self, EnvelopeError> {
        let mut reader = Reader::new(body);
        let inflated_length = reader.read_u32_le()?;
        let compressed_length = reader.remaining()?;
        let compressed = reader.take(compressed_length)?;
        reader.finish()?;
        let update_body = inflate_declared(compressed, inflated_length, output_limit)?;
        Self::new(update_body)
    }

    /// Compresses the inflated update body using caller-selected zlib effort.
    ///
    /// # Errors
    ///
    /// Returns zlib, checked-length, or fallible-allocation errors without
    /// exposing a partial body.
    #[must_use = "handle world envelope encoding errors"]
    pub fn encode_body(&self, level: ZlibCompressionLevel) -> Result<Vec<u8>, EnvelopeError> {
        let compressed = compress_zlib(&self.update_body, level)?;
        let capacity = compressed
            .len()
            .checked_add(4)
            .ok_or(EnvelopeError::LengthOverflow {
                field: "compressed-update body length",
            })?;
        let mut writer = Writer::with_capacity(capacity)?;
        writer.write_u32_le(self.inflated_length)?;
        writer.write_bytes(&compressed)?;
        Ok(writer.finish())
    }

    /// Borrows inflated bytes of the ordinary object-update body.
    #[must_use]
    pub fn update_body(&self) -> &[u8] {
        &self.update_body
    }

    /// Consumes this envelope and returns inflated object-update bytes.
    #[must_use]
    pub fn into_update_body(self) -> Vec<u8> {
        self.update_body
    }
}

/// Validates a declared inflated size against a caller-selected output limit.
///
/// This boundary keeps application-selected resource limits separate from
/// native wire validity while preserving the compression layer's typed error.
///
/// # Errors
///
/// Returns [`EnvelopeError::Compression`] when the declared size exceeds the
/// requested output limit.
pub(crate) fn validate_inflated_output_limit(
    declared_length: usize,
    output_limit: usize,
) -> Result<(), EnvelopeError> {
    if declared_length > output_limit {
        return Err(CompressionError::OutputLimitExceeded {
            limit: output_limit,
        }
        .into());
    }
    Ok(())
}

/// Decompresses one complete zlib stream for a world message composition.
///
/// # Errors
///
/// Returns malformed, incomplete, trailing-input, output-limit, or allocation
/// failures as a typed envelope error.
pub(crate) fn decompress_zlib_stream(
    compressed: &[u8],
    output_limit: usize,
) -> Result<Vec<u8>, EnvelopeError> {
    Ok(decompress_zlib(compressed, output_limit)?)
}

/// Compresses one zlib stream for a world message composition.
///
/// # Errors
///
/// Returns zlib, checked-length, or allocation failures as a typed envelope
/// error.
pub(crate) fn compress_zlib_stream(
    input: &[u8],
    level: ZlibCompressionLevel,
) -> Result<Vec<u8>, EnvelopeError> {
    Ok(compress_zlib(input, level)?)
}

fn inflate_declared(
    compressed: &[u8],
    declared_length: u32,
    output_limit: usize,
) -> Result<Vec<u8>, EnvelopeError> {
    let declared = usize::try_from(declared_length).map_err(|_| EnvelopeError::LengthOverflow {
        field: "declared inflated host length",
    })?;
    if declared > output_limit {
        return Err(CompressionError::OutputLimitExceeded {
            limit: output_limit,
        }
        .into());
    }
    let inflated = decompress_zlib(compressed, output_limit)?;
    if inflated.len() != declared {
        return Err(EnvelopeError::InflatedLengthMismatch {
            declared: declared_length,
            actual: inflated.len(),
        });
    }
    Ok(inflated)
}

fn decode_records(bytes: &[u8]) -> Result<Vec<MiniMoveMessage>, EnvelopeError> {
    let mut reader = Reader::new(bytes);
    let mut moves = Vec::new();
    while reader.remaining()? != 0 {
        let wire_length = reader.read_u8()?;
        if wire_length < 2 {
            return Err(EnvelopeError::MiniMoveLengthTooShort {
                length: wire_length,
            });
        }
        let mut child = reader.subreader(usize::from(wire_length))?;
        let opcode = ServerOpcode::new(child.read_u16_le()?);
        let body_length = child.remaining()?;
        let body_bytes = child.take(body_length)?;
        child.finish()?;
        let body = copy_bytes(body_bytes)?;
        moves
            .try_reserve(1)
            .map_err(|source: TryReserveError| EnvelopeError::MiniMoveAllocation { source })?;
        moves.push(MiniMoveMessage {
            opcode,
            body,
            wire_length,
        });
    }
    reader.finish()?;
    Ok(moves)
}

fn encode_records(moves: &[MiniMoveMessage], capacity: usize) -> Result<Vec<u8>, EnvelopeError> {
    let mut writer = Writer::with_capacity(capacity)?;
    write_records(moves, &mut writer)?;
    Ok(writer.finish())
}

fn write_records(moves: &[MiniMoveMessage], writer: &mut Writer) -> Result<(), EnvelopeError> {
    for message in moves {
        writer.write_u8(message.wire_length)?;
        writer.write_u16_le(message.opcode.value())?;
        writer.write_bytes(&message.body)?;
    }
    Ok(())
}

fn records_length(moves: &[MiniMoveMessage]) -> Result<usize, EnvelopeError> {
    let mut length = 0_usize;
    for message in moves {
        length =
            length
                .checked_add(message.encoded_length()?)
                .ok_or(EnvelopeError::LengthOverflow {
                    field: "mini-message region length",
                })?;
    }
    Ok(length)
}

fn copy_bytes(bytes: &[u8]) -> Result<Vec<u8>, EnvelopeError> {
    let mut owned = Vec::new();
    owned
        .try_reserve_exact(bytes.len())
        .map_err(|source| EnvelopeError::MiniMoveBodyAllocation { source })?;
    owned.extend_from_slice(bytes);
    Ok(owned)
}
