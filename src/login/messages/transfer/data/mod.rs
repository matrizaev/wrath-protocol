//! `CMD_XFER_DATA` (S→C, opcode `0x31`).

use std::collections::TryReserveError;

use super::{
    MAX_TRANSFER_CHUNK_LENGTH, TRANSFER_DATA_FIXED_LENGTH, TRANSFER_DATA_OPCODE, TransferError,
};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// One server-to-client transfer chunk with a derived u16 byte count.
///
/// Complete packet layout: opcode `0x31`, chunk byte count `u16LE`, then exactly
/// that many raw bytes. The native wire range is 0–65535 bytes.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgTransferData {
    data: Vec<u8>,
    data_length: u16,
    encoded_packet_len: usize,
}

impl SmsgTransferData {
    /// Constructs a chunk and derives its checked wire count and packet length.
    ///
    /// # Errors
    ///
    /// Returns [`TransferError::ChunkTooLong`] above 65535 bytes or
    /// [`TransferError::LengthOverflow`] if checked packet-size arithmetic fails.
    pub fn try_new(data: Vec<u8>) -> Result<Self, TransferError> {
        let data_length = u16::try_from(data.len()).map_err(|_| TransferError::ChunkTooLong {
            actual: data.len(),
            maximum: MAX_TRANSFER_CHUNK_LENGTH,
        })?;
        let encoded_packet_len = TRANSFER_DATA_FIXED_LENGTH.checked_add(data.len()).ok_or(
            TransferError::LengthOverflow {
                field: "transfer data packet",
            },
        )?;
        Ok(Self {
            data,
            data_length,
            encoded_packet_len,
        })
    }

    /// Decodes exactly one complete `CMD_XFER_DATA` packet.
    ///
    /// The counted data region is checked against remaining packet bytes before
    /// allocating owned storage.
    ///
    /// # Errors
    ///
    /// Returns typed errors for a wrong opcode, truncation, trailing bytes,
    /// allocation failure, or checked size arithmetic failure.
    pub fn decode_packet(input: &[u8]) -> Result<Self, TransferError> {
        let mut packet = Reader::new(input);
        let opcode = packet.read_u8()?;
        if opcode != TRANSFER_DATA_OPCODE {
            return Err(TransferError::UnexpectedOpcode { actual: opcode });
        }
        let data_length = packet.read_u16_le()?;
        let data_length_usize = usize::from(data_length);
        let data_bytes = packet.take(data_length_usize)?;
        packet.finish()?;

        let mut data = Vec::new();
        data.try_reserve_exact(data_length_usize)
            .map_err(|source: TryReserveError| TransferError::Allocation { source })?;
        data.extend_from_slice(data_bytes);
        let encoded_packet_len = TRANSFER_DATA_FIXED_LENGTH
            .checked_add(data_length_usize)
            .ok_or(TransferError::LengthOverflow {
                field: "transfer data packet",
            })?;
        Ok(Self {
            data,
            data_length,
            encoded_packet_len,
        })
    }

    /// Encodes this validated chunk as a complete packet.
    ///
    /// Exact output capacity is reserved before writing; a returned failure
    /// exposes no partial buffer.
    ///
    /// # Errors
    ///
    /// Returns typed errors if output reservation or checked writing fails.
    pub fn encode_packet(&self) -> Result<Vec<u8>, TransferError> {
        let mut packet = Writer::with_capacity(self.encoded_packet_len)?;
        packet.write_u8(TRANSFER_DATA_OPCODE)?;
        packet.write_u16_le(self.data_length)?;
        packet.write_bytes(&self.data)?;
        Ok(packet.finish())
    }

    /// Returns exact complete packet length, including opcode and count.
    #[must_use]
    pub const fn encoded_packet_len(&self) -> usize {
        self.encoded_packet_len
    }

    /// Returns server transfer-data opcode `0x31`.
    #[must_use]
    pub const fn opcode(&self) -> u8 {
        TRANSFER_DATA_OPCODE
    }

    /// Borrows the raw chunk bytes.
    #[must_use]
    pub fn data(&self) -> &[u8] {
        &self.data
    }

    /// Returns the derived u16 byte count.
    #[must_use]
    pub const fn data_length(&self) -> u16 {
        self.data_length
    }
}
