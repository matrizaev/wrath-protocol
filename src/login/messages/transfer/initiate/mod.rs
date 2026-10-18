//! `CMD_XFER_INITIATE` (S→C, opcode `0x30`).

use std::collections::TryReserveError;

use super::{
    MAX_TRANSFER_FILENAME_LENGTH, TRANSFER_INITIATE_FIXED_LENGTH, TRANSFER_INITIATE_OPCODE,
    TRANSFER_INITIATE_SUFFIX_LENGTH, TransferError,
};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Server patch-transfer metadata, including raw filename and digest bytes.
///
/// Complete packet layout: opcode `0x30`, filename byte count `u8`, raw
/// filename bytes, file size `u64LE`, and 16 raw digest bytes. Native-compatible
/// filenames contain 0–254 bytes; bytes need not be UTF-8 and may contain NUL.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgTransferInitiate {
    filename: Vec<u8>,
    filename_length: u8,
    file_size: u64,
    digest: [u8; 16],
    encoded_packet_len: usize,
}

impl SmsgTransferInitiate {
    /// Constructs transfer metadata from raw filename and digest bytes.
    ///
    /// # Errors
    ///
    /// Returns [`TransferError::FilenameTooLong`] above 254 filename bytes or
    /// [`TransferError::LengthOverflow`] if checked packet-size arithmetic fails.
    pub fn try_new(
        filename: Vec<u8>,
        file_size: u64,
        digest: [u8; 16],
    ) -> Result<Self, TransferError> {
        if filename.len() > MAX_TRANSFER_FILENAME_LENGTH {
            return Err(TransferError::FilenameTooLong {
                actual: filename.len(),
                maximum: MAX_TRANSFER_FILENAME_LENGTH,
            });
        }
        let filename_length =
            u8::try_from(filename.len()).map_err(|_| TransferError::FilenameTooLong {
                actual: filename.len(),
                maximum: MAX_TRANSFER_FILENAME_LENGTH,
            })?;
        let encoded_packet_len = TRANSFER_INITIATE_FIXED_LENGTH
            .checked_add(filename.len())
            .ok_or(TransferError::LengthOverflow {
                field: "transfer initiate packet",
            })?;
        Ok(Self {
            filename,
            filename_length,
            file_size,
            digest,
            encoded_packet_len,
        })
    }

    /// Decodes exactly one complete `CMD_XFER_INITIATE` packet.
    ///
    /// The filename count is checked against the native 254-byte limit before
    /// allocation. Its bytes and all following fields remain inside this packet.
    ///
    /// # Errors
    ///
    /// Returns typed errors for a wrong opcode, filename count 255, truncation,
    /// trailing bytes, allocation failure, or checked size arithmetic failure.
    pub fn decode_packet(input: &[u8]) -> Result<Self, TransferError> {
        let mut packet = Reader::new(input);
        let opcode = packet.read_u8()?;
        if opcode != TRANSFER_INITIATE_OPCODE {
            return Err(TransferError::UnexpectedOpcode { actual: opcode });
        }
        let filename_length = packet.read_u8()?;
        let filename_length_usize = usize::from(filename_length);
        if filename_length_usize > MAX_TRANSFER_FILENAME_LENGTH {
            return Err(TransferError::FilenameTooLong {
                actual: filename_length_usize,
                maximum: MAX_TRANSFER_FILENAME_LENGTH,
            });
        }
        let filename_bytes = packet
            .take_with_minimum_remaining(filename_length_usize, TRANSFER_INITIATE_SUFFIX_LENGTH)?;
        let mut filename = Vec::new();
        filename
            .try_reserve_exact(filename_length_usize)
            .map_err(|source: TryReserveError| TransferError::Allocation { source })?;
        filename.extend_from_slice(filename_bytes);
        let file_size = packet.read_u64_le()?;
        let digest = packet.read_array::<16>()?;
        packet.finish()?;
        let encoded_packet_len = TRANSFER_INITIATE_FIXED_LENGTH
            .checked_add(filename_length_usize)
            .ok_or(TransferError::LengthOverflow {
                field: "transfer initiate packet",
            })?;
        Ok(Self {
            filename,
            filename_length,
            file_size,
            digest,
            encoded_packet_len,
        })
    }

    /// Encodes this value as a newly allocated complete packet.
    ///
    /// Exact output capacity is reserved before writing; a returned failure
    /// exposes no partial buffer.
    ///
    /// # Errors
    ///
    /// Returns typed errors if output reservation or checked writing fails.
    pub fn encode_packet(&self) -> Result<Vec<u8>, TransferError> {
        let mut packet = Writer::with_capacity(self.encoded_packet_len)?;
        packet.write_u8(TRANSFER_INITIATE_OPCODE)?;
        packet.write_u8(self.filename_length)?;
        packet.write_bytes(&self.filename)?;
        packet.write_u64_le(self.file_size)?;
        packet.write_bytes(&self.digest)?;
        Ok(packet.finish())
    }

    /// Returns the exact complete packet length, including opcode.
    #[must_use]
    pub const fn encoded_packet_len(&self) -> usize {
        self.encoded_packet_len
    }

    /// Returns server transfer-initiate opcode `0x30`.
    #[must_use]
    pub const fn opcode(&self) -> u8 {
        TRANSFER_INITIATE_OPCODE
    }

    /// Borrows the raw filename bytes, including any NUL or non-UTF-8 values.
    #[must_use]
    pub fn filename(&self) -> &[u8] {
        &self.filename
    }

    /// Returns the derived filename byte count.
    #[must_use]
    pub const fn filename_length(&self) -> u8 {
        self.filename_length
    }

    /// Returns the advertised file size without validating file contents.
    #[must_use]
    pub const fn file_size(&self) -> u64 {
        self.file_size
    }

    /// Returns the 16 raw digest bytes; no checksum is computed or verified.
    #[must_use]
    pub const fn digest(&self) -> &[u8; 16] {
        &self.digest
    }
}
