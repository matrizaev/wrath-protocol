//! `CMD_XFER_RESUME` (C→S, opcode `0x33`).

use super::{TRANSFER_RESUME_OPCODE, TRANSFER_RESUME_PACKET_LENGTH, TransferError};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Client request to resume transfer at a raw u64 byte offset.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgTransferResume {
    offset: u64,
}

impl CmsgTransferResume {
    /// Constructs a resume request without applying file-transfer policy.
    pub const fn new(offset: u64) -> Self {
        Self { offset }
    }

    /// Decodes exactly one complete `CMD_XFER_RESUME` packet.
    ///
    /// # Errors
    ///
    /// Returns typed errors for a wrong opcode, truncation, or trailing bytes.
    pub fn decode_packet(input: &[u8]) -> Result<Self, TransferError> {
        let mut packet = Reader::new(input);
        let opcode = packet.read_u8()?;
        if opcode != TRANSFER_RESUME_OPCODE {
            return Err(TransferError::UnexpectedOpcode { actual: opcode });
        }
        let offset = packet.read_u64_le()?;
        packet.finish()?;
        Ok(Self { offset })
    }

    /// Encodes this request as a newly allocated complete packet.
    ///
    /// Exact output capacity is reserved before writing; a returned failure
    /// exposes no partial buffer.
    ///
    /// # Errors
    ///
    /// Returns typed errors if output reservation or checked writing fails.
    pub fn encode_packet(&self) -> Result<Vec<u8>, TransferError> {
        let mut packet = Writer::with_capacity(TRANSFER_RESUME_PACKET_LENGTH)?;
        packet.write_u8(TRANSFER_RESUME_OPCODE)?;
        packet.write_u64_le(self.offset)?;
        Ok(packet.finish())
    }

    /// Returns exact complete packet length, including opcode.
    #[must_use]
    pub const fn encoded_packet_len(&self) -> usize {
        TRANSFER_RESUME_PACKET_LENGTH
    }

    /// Returns client transfer-resume opcode `0x33`.
    #[must_use]
    pub const fn opcode(&self) -> u8 {
        TRANSFER_RESUME_OPCODE
    }

    /// Returns raw resume offset without applying eligibility checks.
    #[must_use]
    pub const fn offset(&self) -> u64 {
        self.offset
    }
}
