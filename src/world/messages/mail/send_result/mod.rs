//! Wire message: `SMSG_SEND_MAIL_RESULT` (S→C), opcode `0x0239`.

use super::MailError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Conditional payload after raw mail action and result selector words.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub enum MailResultTail {
    /// No conditional words follow.
    None,
    /// Result selector one carries a raw inventory/equipment error u32.
    EquipError {
        /// Raw inventory error code.
        error: u32,
    },
    /// Item-taken action carries item low GUID and stack count.
    Item {
        /// Raw item low GUID.
        item_low_guid: u32,
        /// Raw item count.
        item_count: u32,
    },
}

/// Server-to-client `SMSG_SEND_MAIL_RESULT` body (`0x0239`).
///
/// Action and result selectors stay raw u32 values. Result one selects one
/// equipment-error word. Action two carries item GUID/count words only for
/// results zero and 21; other action/result pairs carry no tail. `AzerothCore`
/// writes action-two item tails more broadly, but native handler reads them
/// only for those two result values.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgSendMailResult {
    mail_id: u32,
    action: u32,
    result: u32,
    tail: MailResultTail,
}

impl SmsgSendMailResult {
    /// Native world opcode.
    pub const OPCODE: u16 = 0x0239;

    /// Creates a result whose tail matches native action/result selector shape.
    ///
    /// # Errors
    /// Returns [`MailError::ResultTailMismatch`] for a selector/tail mismatch.
    pub fn try_new(
        mail_id: u32,
        action: u32,
        result: u32,
        tail: MailResultTail,
    ) -> Result<Self, MailError> {
        let matches = match tail {
            MailResultTail::EquipError { .. } => result == 1,
            MailResultTail::Item { .. } => action == 2 && matches!(result, 0 | 21),
            MailResultTail::None => result != 1 && !(action == 2 && matches!(result, 0 | 21)),
        };
        if !matches {
            return Err(MailError::ResultTailMismatch { action, result });
        }
        Ok(Self {
            mail_id,
            action,
            result,
            tail,
        })
    }

    /// Mail identifier.
    #[must_use]
    pub const fn mail_id(self) -> u32 {
        self.mail_id
    }

    /// Raw mail-action selector.
    #[must_use]
    pub const fn action(self) -> u32 {
        self.action
    }

    /// Raw mail-result selector.
    #[must_use]
    pub const fn result(self) -> u32 {
        self.result
    }

    /// Selector-dependent raw result tail.
    pub const fn tail(self) -> MailResultTail {
        self.tail
    }

    /// Decodes one complete result body.
    ///
    /// # Errors
    /// Returns typed truncation, trailing-byte, or selector/tail errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, MailError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, MailError> {
        let mail_id = reader.read_u32_le()?;
        let action = reader.read_u32_le()?;
        let result = reader.read_u32_le()?;
        let tail = if result == 1 {
            MailResultTail::EquipError {
                error: reader.read_u32_le()?,
            }
        } else if action == 2 && matches!(result, 0 | 21) {
            MailResultTail::Item {
                item_low_guid: reader.read_u32_le()?,
                item_count: reader.read_u32_le()?,
            }
        } else {
            MailResultTail::None
        };
        Self::try_new(mail_id, action, result, tail)
    }

    /// Exact body width for this selector branch.
    #[must_use]
    pub const fn encoded_body_len(self) -> usize {
        match self.tail {
            MailResultTail::None => 12,
            MailResultTail::EquipError { .. } => 16,
            MailResultTail::Item { .. } => 20,
        }
    }

    /// Encodes the complete body without opcode or frame header.
    ///
    /// # Errors
    /// Returns a typed write error if output allocation fails.
    pub fn encode_body(self) -> Result<Vec<u8>, MailError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u32_le(self.mail_id)?;
        writer.write_u32_le(self.action)?;
        writer.write_u32_le(self.result)?;
        match self.tail {
            MailResultTail::None => {}
            MailResultTail::EquipError { error } => writer.write_u32_le(error)?,
            MailResultTail::Item {
                item_low_guid,
                item_count,
            } => {
                writer.write_u32_le(item_low_guid)?;
                writer.write_u32_le(item_count)?;
            }
        }
        Ok(writer.finish())
    }
}
