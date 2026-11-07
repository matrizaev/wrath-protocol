//! Wire message: `SMSG_TRANSFER_ABORTED` (S→C, opcode `0x0040`).

use super::TeleportError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Raw abort reason with its coupled optional argument.
/// Only selectors7/8/9 have an argument; other values, including unknowns, do not.
/// Arguments are raw octets, not a shared difficulty enum.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct TransferAbortReason {
    code: u8,
    argument: Option<u8>,
}
impl TransferAbortReason {
    /// Validates reason-selected argument presence without gameplay filtering.
    /// # Errors
    /// Returns [`TeleportError::AbortArgument`] for mismatched presence.
    pub fn try_new(code: u8, argument: Option<u8>) -> Result<Self, TeleportError> {
        if matches!(code, 7..=9) != argument.is_some() {
            return Err(TeleportError::AbortArgument {
                reason: code,
                argument_present: argument.is_some(),
            });
        }
        Ok(Self { code, argument })
    }
    /// Raw selector, including unknown values with no selected tail.
    #[must_use]
    pub const fn code(&self) -> u8 {
        self.code
    }
    /// Raw expansion/difficulty/unique-message argument, selected only by7/8/9.
    #[must_use]
    pub const fn argument(&self) -> Option<u8> {
        self.argument
    }
}
/// `SMSG_TRANSFER_ABORTED` (0040, S→C): map:u32, reason:u8, selected argument:u8.
/// Exactly5 bytes for ordinary/unknown reasons;6 for selectors7/8/9.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgTransferAborted {
    map: u32,
    reason: TransferAbortReason,
}
impl SmsgTransferAborted {
    /// Server opcode.
    pub const OPCODE: u16 = 0x0040;
    /// Constructs from independent map metadata and validated reason/tail.
    pub const fn new(map: u32, reason: TransferAbortReason) -> Self {
        Self { map, reason }
    }
    /// Raw destination map ID.
    #[must_use]
    pub const fn map(&self) -> u32 {
        self.map
    }
    /// Validated reason/tail pair.
    pub const fn reason(&self) -> TransferAbortReason {
        self.reason
    }
    /// Decodes exactly one body, with no caller input/state mutation.
    /// # Errors
    /// Returns typed truncation/trailing failures.
    pub fn decode_body(input: &[u8]) -> Result<Self, TeleportError> {
        let mut r = Reader::new(input);
        let message = Self::decode_from_reader(&mut r)?;
        r.finish()?;
        Ok(message)
    }
    pub(crate) fn decode_from_reader(r: &mut Reader<'_>) -> Result<Self, TeleportError> {
        let map = r.read_u32_le()?;
        let code = r.read_u8()?;
        let argument = if matches!(code, 7..=9) {
            Some(r.read_u8()?)
        } else {
            None
        };
        Ok(Self::new(map, TransferAbortReason { code, argument }))
    }
    /// Exact body size without opcode/header.
    /// # Errors
    /// None; validated presence selects5 or6 bytes.
    pub const fn encoded_body_len(&self) -> Result<usize, TeleportError> {
        Ok(if self.reason.argument.is_some() { 6 } else { 5 })
    }
    /// Encodes fresh owned output; failure exposes no partial bytes.
    /// # Errors
    /// Returns capacity/write failures.
    pub fn encode_body(&self) -> Result<Vec<u8>, TeleportError> {
        let mut w = Writer::with_capacity(self.encoded_body_len()?)?;
        w.write_u32_le(self.map)?;
        w.write_u8(self.reason.code)?;
        if let Some(argument) = self.reason.argument {
            w.write_u8(argument)?;
        }
        Ok(w.finish())
    }
}
