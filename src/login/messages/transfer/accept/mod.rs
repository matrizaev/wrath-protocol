//! `CMD_XFER_ACCEPT` (C→S, opcode `0x32`).

use super::{TRANSFER_ACCEPT_OPCODE, TransferError};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Client acceptance of a server transfer, encoded as opcode only.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgTransferAccept;

impl CmsgTransferAccept {
    /// Constructs an opcode-only transfer acceptance.
    pub const fn new() -> Self {
        Self
    }

    /// Decodes exactly one opcode-only `CMD_XFER_ACCEPT` packet.
    ///
    /// # Errors
    ///
    /// Returns typed errors for a wrong opcode, truncation, or trailing bytes.
    pub fn decode_packet(input: &[u8]) -> Result<Self, TransferError> {
        let mut packet = Reader::new(input);
        let opcode = packet.read_u8()?;
        if opcode != TRANSFER_ACCEPT_OPCODE {
            return Err(TransferError::UnexpectedOpcode { actual: opcode });
        }
        packet.finish()?;
        Ok(Self)
    }

    /// Encodes this value as its one-byte complete packet.
    ///
    /// # Errors
    ///
    /// Returns typed errors if output reservation or checked writing fails.
    pub fn encode_packet(&self) -> Result<Vec<u8>, TransferError> {
        let mut packet = Writer::with_capacity(1)?;
        packet.write_u8(TRANSFER_ACCEPT_OPCODE)?;
        Ok(packet.finish())
    }

    /// Returns the exact complete packet length, including opcode.
    #[must_use]
    pub const fn encoded_packet_len(&self) -> usize {
        1
    }

    /// Returns client transfer-accept opcode `0x32`.
    #[must_use]
    pub const fn opcode(&self) -> u8 {
        TRANSFER_ACCEPT_OPCODE
    }
}
