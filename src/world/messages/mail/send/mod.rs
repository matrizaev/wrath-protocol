//! Wire message: `CMSG_SEND_MAIL` (C→S), opcode `0x0238`.

use super::types::checked_count_width;
use super::{MailAttachment, MailError};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{Guid, WireCString};

/// Client-to-server `CMSG_SEND_MAIL` body (`0x0238`).
///
/// Strings are raw NUL-terminated bytes. Native client writes stationery and
/// package u32 words after strings, then u8 attachment count and records of
/// slot byte plus full 64-bit item GUID. Suffix is money u32, COD u32, unknown
/// u64, and unknown u8. This matches `AzerothCore` reader; `wow_messages` field
/// names/order do not match native client writes.
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct CmsgSendMail {
    mailbox: Guid,
    receiver: WireCString,
    subject: WireCString,
    body: WireCString,
    stationery: u32,
    package: u32,
    attachments: Vec<MailAttachment>,
    money: u32,
    cash_on_delivery: u32,
    unknown3: u64,
    unknown4: u8,
}

impl CmsgSendMail {
    /// Native world opcode.
    pub const OPCODE: u32 = 0x0238;

    /// Creates a send-mail body; attachment count derives from vector length.
    ///
    /// # Errors
    /// Returns [`MailError::CountOverflow`] when attachment count exceeds u8.
    #[expect(
        clippy::too_many_arguments,
        reason = "fields are the reviewed native wire record"
    )]
    pub fn try_new(
        mailbox: Guid,
        receiver: WireCString,
        subject: WireCString,
        body: WireCString,
        stationery: u32,
        package: u32,
        attachments: Vec<MailAttachment>,
        money: u32,
        cash_on_delivery: u32,
        unknown3: u64,
        unknown4: u8,
    ) -> Result<Self, MailError> {
        checked_count_width(attachments.len(), "send-mail attachment")?;
        Ok(Self {
            mailbox,
            receiver,
            subject,
            body,
            stationery,
            package,
            attachments,
            money,
            cash_on_delivery,
            unknown3,
            unknown4,
        })
    }

    /// Mailbox GUID.
    pub const fn mailbox(&self) -> Guid {
        self.mailbox
    }

    /// Receiver bytes without NUL terminator.
    #[must_use]
    pub const fn receiver(&self) -> &WireCString {
        &self.receiver
    }

    /// Subject bytes without NUL terminator.
    #[must_use]
    pub const fn subject(&self) -> &WireCString {
        &self.subject
    }

    /// Body bytes without NUL terminator.
    #[must_use]
    pub const fn body(&self) -> &WireCString {
        &self.body
    }

    /// Raw stationery u32 after the strings.
    #[must_use]
    pub const fn stationery(&self) -> u32 {
        self.stationery
    }

    /// Raw package u32 after stationery.
    #[must_use]
    pub const fn package(&self) -> u32 {
        self.package
    }

    /// Borrowed attachments in wire order.
    #[must_use]
    pub fn attachments(&self) -> &[MailAttachment] {
        &self.attachments
    }

    /// Raw money amount.
    #[must_use]
    pub const fn money(&self) -> u32 {
        self.money
    }

    /// Raw cash-on-delivery amount.
    #[must_use]
    pub const fn cash_on_delivery(&self) -> u32 {
        self.cash_on_delivery
    }

    /// Raw trailing u64.
    #[must_use]
    pub const fn unknown3(&self) -> u64 {
        self.unknown3
    }

    /// Raw final trailing byte.
    #[must_use]
    pub const fn unknown4(&self) -> u8 {
        self.unknown4
    }

    /// Decodes one complete send-mail body.
    ///
    /// Fixed suffix after attachment records is 17 bytes. Count feasibility is
    /// checked before reserving or iterating. The count is native u8; no
    /// gameplay attachment cap is imposed.
    ///
    /// # Errors
    /// Returns typed truncation, missing-terminator, count, allocation, or
    /// trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, MailError> {
        let mut reader = Reader::new(input);
        let mailbox = Guid::new(reader.read_u64_le()?);
        let receiver = WireCString::try_from_bytes(reader.c_string()?)?;
        let subject = WireCString::try_from_bytes(reader.c_string()?)?;
        let body = WireCString::try_from_bytes(reader.c_string()?)?;
        let stationery = reader.read_u32_le()?;
        let package = reader.read_u32_le()?;
        let attachment_count = reader.read_u8()?;
        let attachment_bytes =
            usize::from(attachment_count)
                .checked_mul(9)
                .ok_or(MailError::LengthOverflow {
                    field: "send-mail attachment count times width",
                })?;
        let required_bytes = attachment_bytes
            .checked_add(17)
            .ok_or(MailError::LengthOverflow {
                field: "send-mail attachments and fixed suffix",
            })?;
        reader.require_remaining(required_bytes)?;
        let mut attachments = Vec::new();
        attachments
            .try_reserve_exact(usize::from(attachment_count))
            .map_err(|source| crate::codec::ReadError::Allocation { source })?;
        for _ in 0..attachment_count {
            let slot = reader.read_u8()?;
            let item = Guid::new(reader.read_u64_le()?);
            attachments.push(MailAttachment { slot, item });
        }
        let money = reader.read_u32_le()?;
        let cash_on_delivery = reader.read_u32_le()?;
        let unknown3 = reader.read_u64_le()?;
        let unknown4 = reader.read_u8()?;
        reader.finish()?;
        Self::try_new(
            mailbox,
            receiver,
            subject,
            body,
            stationery,
            package,
            attachments,
            money,
            cash_on_delivery,
            unknown3,
            unknown4,
        )
    }

    /// Returns exact encoded body width.
    ///
    /// # Errors
    /// Returns [`MailError::LengthOverflow`] if checked size arithmetic fails.
    pub fn encoded_body_len(&self) -> Result<usize, MailError> {
        let receiver_len = self.receiver.encoded_nul_len()?;
        let subject_len = self.subject.encoded_nul_len()?;
        let body_len = self.body.encoded_nul_len()?;
        let strings_len = receiver_len
            .checked_add(subject_len)
            .and_then(|length| length.checked_add(body_len))
            .ok_or(MailError::LengthOverflow {
                field: "send-mail strings",
            })?;
        let attachments_len =
            self.attachments
                .len()
                .checked_mul(9)
                .ok_or(MailError::LengthOverflow {
                    field: "send-mail attachment bytes",
                })?;
        8_usize
            .checked_add(strings_len)
            .and_then(|length| length.checked_add(8))
            .and_then(|length| length.checked_add(1))
            .and_then(|length| length.checked_add(attachments_len))
            .and_then(|length| length.checked_add(17))
            .ok_or(MailError::LengthOverflow {
                field: "send-mail body",
            })
    }

    /// Encodes the complete body without opcode or frame header.
    ///
    /// # Errors
    /// Returns typed size, allocation, or output errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, MailError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.mailbox.value())?;
        self.receiver.write_terminated(&mut writer)?;
        self.subject.write_terminated(&mut writer)?;
        self.body.write_terminated(&mut writer)?;
        writer.write_u32_le(self.stationery)?;
        writer.write_u32_le(self.package)?;
        writer.write_u8(checked_count_width(
            self.attachments.len(),
            "send-mail attachment",
        )?)?;
        for attachment in &self.attachments {
            writer.write_u8(attachment.slot)?;
            writer.write_u64_le(attachment.item.value())?;
        }
        writer.write_u32_le(self.money)?;
        writer.write_u32_le(self.cash_on_delivery)?;
        writer.write_u64_le(self.unknown3)?;
        writer.write_u8(self.unknown4)?;
        Ok(writer.finish())
    }
}
