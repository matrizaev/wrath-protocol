//! Wire message: `SMSG_MAIL_LIST_RESULT` (S→C), opcode `0x023B`.

use super::MailError;
use super::types::{MailRecord, checked_count_width, checked_list_minimum};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Server-to-client `SMSG_MAIL_LIST_RESULT` body (`0x023B`).
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct SmsgMailListResult {
    real_mail_amount: u32,
    mails: Vec<MailRecord>,
}

impl SmsgMailListResult {
    /// Native world opcode.
    pub const OPCODE: u16 = 0x023B;

    /// Creates a result; record count derives from `mails`.
    ///
    /// # Errors
    /// Returns [`MailError::CountOverflow`] if record count exceeds u8.
    pub fn try_new(real_mail_amount: u32, mails: Vec<MailRecord>) -> Result<Self, MailError> {
        checked_count_width(mails.len(), "mail record")?;
        Ok(Self {
            real_mail_amount,
            mails,
        })
    }

    /// Server-reported total mail count.
    #[must_use]
    pub const fn real_mail_amount(&self) -> u32 {
        self.real_mail_amount
    }

    /// Borrowed mail records.
    #[must_use]
    pub fn mails(&self) -> &[MailRecord] {
        &self.mails
    }

    /// Decodes one complete body using outer count and sequential record fields.
    ///
    /// Each record carries a u16 size, but native code reads and ignores it;
    /// it is retained raw and is not used as a boundary. Record strings and
    /// attachment counts are bounded by the complete input, and every
    /// attachment count is preflighted against its fixed 118-byte width.
    ///
    /// # Errors
    /// Returns typed truncation, allocation, count, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, MailError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, MailError> {
        let real_mail_amount = reader.read_u32_le()?;
        let mail_count = reader.read_u8()?;
        reader.require_remaining(checked_list_minimum(mail_count)?)?;
        let mut mails = Vec::new();
        mails
            .try_reserve_exact(usize::from(mail_count))
            .map_err(|source| crate::codec::ReadError::Allocation { source })?;
        for _ in 0..mail_count {
            mails.push(MailRecord::read(&mut *reader)?);
        }
        Self::try_new(real_mail_amount, mails)
    }

    /// Returns exact encoded body width, excluding any opcode or frame header.
    ///
    /// # Errors
    /// Returns typed count or checked-size errors.
    pub fn encoded_body_len(&self) -> Result<usize, MailError> {
        checked_count_width(self.mails.len(), "mail record")?;
        self.mails.iter().try_fold(5_usize, |length, mail| {
            length
                .checked_add(mail.encoded_body_len()?)
                .ok_or(MailError::LengthOverflow {
                    field: "mail-list result body",
                })
        })
    }

    /// Encodes the complete result body without opcode or frame header.
    ///
    /// # Errors
    /// Returns typed count, size, allocation, or output errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, MailError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.real_mail_amount)?;
        writer.write_u8(checked_count_width(self.mails.len(), "mail record")?)?;
        for mail in &self.mails {
            mail.write(&mut writer)?;
        }
        Ok(writer.finish())
    }
}
