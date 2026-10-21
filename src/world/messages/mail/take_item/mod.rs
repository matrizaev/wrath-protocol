//! Wire message: `CMSG_MAIL_TAKE_ITEM` (C→S), opcode `0x0246`.

use super::MailError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Client-to-server `CMSG_MAIL_TAKE_ITEM` body (`0x0246`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgMailTakeItem {
    mailbox: Guid,
    mail_id: u32,
    item_low_guid: u32,
}

impl CmsgMailTakeItem {
    /// Native world opcode.
    pub const OPCODE: u32 = 0x0246;

    /// Creates an item-take request. Item selector is a low GUID u32.
    pub const fn new(mailbox: Guid, mail_id: u32, item_low_guid: u32) -> Self {
        Self {
            mailbox,
            mail_id,
            item_low_guid,
        }
    }

    /// Mailbox GUID.
    pub const fn mailbox(self) -> Guid {
        self.mailbox
    }

    /// Mail identifier.
    #[must_use]
    pub const fn mail_id(self) -> u32 {
        self.mail_id
    }

    /// Item low GUID word.
    #[must_use]
    pub const fn item_low_guid(self) -> u32 {
        self.item_low_guid
    }

    /// Decodes one complete 16-byte body.
    ///
    /// # Errors
    /// Returns a typed read error on truncation or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, MailError> {
        let mut reader = Reader::new(input);
        let value = Self {
            mailbox: Guid::new(reader.read_u64_le()?),
            mail_id: reader.read_u32_le()?,
            item_low_guid: reader.read_u32_le()?,
        };
        reader.finish()?;
        Ok(value)
    }

    /// Exact body width.
    #[must_use]
    pub const fn encoded_body_len(self) -> usize {
        16
    }

    /// Encodes the complete body without opcode or frame header.
    ///
    /// # Errors
    /// Returns a typed write error if output allocation fails.
    pub fn encode_body(self) -> Result<Vec<u8>, MailError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u64_le(self.mailbox.value())?;
        writer.write_u32_le(self.mail_id)?;
        writer.write_u32_le(self.item_low_guid)?;
        Ok(writer.finish())
    }
}
