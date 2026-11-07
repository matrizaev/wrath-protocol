//! Wire message: server `MSG_QUERY_NEXT_MAIL_TIME` (S→C), opcode `0x0284`.

use super::MailError;
use super::types::{ReceivedMail, checked_count_u32};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Server-to-client `MSG_QUERY_NEXT_MAIL_TIME` body (`0x0284`).
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct SmsgQueryNextMailTime {
    next_mail_time_bits: u32,
    mails: Vec<ReceivedMail>,
}

impl SmsgQueryNextMailTime {
    /// Native world opcode, shared with the empty client request.
    pub const OPCODE: u16 = 0x0284;

    /// Creates the server response; record count derives from `mails`.
    ///
    /// # Errors
    /// Returns [`MailError::CountU32Overflow`] if count exceeds native u32.
    pub fn try_new(next_mail_time_bits: u32, mails: Vec<ReceivedMail>) -> Result<Self, MailError> {
        checked_count_u32(mails.len(), "next-mail-time record")?;
        Ok(Self {
            next_mail_time_bits,
            mails,
        })
    }

    /// Exact IEEE-754 f32 bits of the top-level time value.
    #[must_use]
    pub const fn next_mail_time_bits(&self) -> u32 {
        self.next_mail_time_bits
    }

    /// Borrowed sender/mail records.
    #[must_use]
    pub fn mails(&self) -> &[ReceivedMail] {
        &self.mails
    }

    /// Decodes one complete server body. Each record is exactly 24 bytes.
    ///
    /// The native handler only stores the first three records, but the wire
    /// count is u32; decoder accepts every count supported by available bytes.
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
        let next_mail_time_bits = reader.read_u32_le()?;
        let count = reader.read_u32_le()?;
        let count = usize::try_from(count).map_err(|_| MailError::LengthOverflow {
            field: "next-mail-time record count conversion",
        })?;
        let records_len =
            count
                .checked_mul(ReceivedMail::WIRE_SIZE)
                .ok_or(MailError::LengthOverflow {
                    field: "next-mail-time count times record width",
                })?;
        reader.require_remaining(records_len)?;
        let mut mails = Vec::new();
        mails
            .try_reserve_exact(count)
            .map_err(|source| crate::codec::ReadError::Allocation { source })?;
        for _ in 0..count {
            mails.push(ReceivedMail::read(&mut *reader)?);
        }
        Self::try_new(next_mail_time_bits, mails)
    }

    /// Returns exact body width.
    ///
    /// # Errors
    /// Returns typed count or checked-size errors.
    pub fn encoded_body_len(&self) -> Result<usize, MailError> {
        checked_count_u32(self.mails.len(), "next-mail-time record")?;
        self.mails
            .len()
            .checked_mul(ReceivedMail::WIRE_SIZE)
            .and_then(|records_len| records_len.checked_add(8))
            .ok_or(MailError::LengthOverflow {
                field: "next-mail-time response body",
            })
    }

    /// Encodes the complete response without opcode or frame header.
    ///
    /// # Errors
    /// Returns typed count, size, allocation, or output errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, MailError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.next_mail_time_bits)?;
        writer.write_u32_le(checked_count_u32(
            self.mails.len(),
            "next-mail-time record",
        )?)?;
        for mail in &self.mails {
            mail.write(&mut writer)?;
        }
        Ok(writer.finish())
    }
}
