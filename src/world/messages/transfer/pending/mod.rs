//! Wire message: `SMSG_TRANSFER_PENDING` (S→C, opcode `0x003F`).

use super::TeleportError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Optional transfer transport metadata: entry:u32 and source map:u32.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct TransferTransport {
    entry: u32,
    map: u32,
}
impl TransferTransport {
    /// Retains independent raw catalog IDs.
    pub const fn new(entry: u32, map: u32) -> Self {
        Self { entry, map }
    }
    /// Transport entry ID, not a GUID.
    #[must_use]
    pub const fn entry(&self) -> u32 {
        self.entry
    }
    /// Transport source map.
    #[must_use]
    pub const fn map(&self) -> u32 {
        self.map
    }
}
/// `SMSG_TRANSFER_PENDING` (003F, S→C),4 or12 bytes.
/// Optional transport presence comes from remaining body bytes; no mask/boolean.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgTransferPending {
    map: u32,
    transport: Option<TransferTransport>,
}
impl SmsgTransferPending {
    /// Server opcode.
    pub const OPCODE: u16 = 0x003F;
    /// Constructs destination map and optional complete transport metadata.
    pub const fn new(map: u32, transport: Option<TransferTransport>) -> Self {
        Self { map, transport }
    }
    /// Destination map ID.
    #[must_use]
    pub const fn map(&self) -> u32 {
        self.map
    }
    /// Optional complete transport record.
    #[must_use]
    pub const fn transport(&self) -> Option<TransferTransport> {
        self.transport
    }
    /// Decodes exactly one body; four-byte map-only form is independently valid.
    /// # Errors
    /// Returns boundary failures for partial selected tails or extra bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, TeleportError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, TeleportError> {
        let map = reader.read_u32_le()?;
        let transport = if reader.remaining()? == 0 {
            None
        } else {
            Some(TransferTransport::new(
                reader.read_u32_le()?,
                reader.read_u32_le()?,
            ))
        };
        Ok(Self::new(map, transport))
    }
    /// Exact body size without opcode/header.
    /// # Errors
    /// None; presence selects4 or12 bytes.
    pub const fn encoded_body_len(&self) -> Result<usize, TeleportError> {
        Ok(if self.transport.is_some() { 12 } else { 4 })
    }
    /// Encodes fresh output; no partial bytes escape on failure.
    /// # Errors
    /// Returns capacity/write failures.
    pub fn encode_body(&self) -> Result<Vec<u8>, TeleportError> {
        let mut w = Writer::with_capacity(self.encoded_body_len()?)?;
        w.write_u32_le(self.map)?;
        if let Some(t) = self.transport {
            w.write_u32_le(t.entry)?;
            w.write_u32_le(t.map)?;
        }
        Ok(w.finish())
    }
}
