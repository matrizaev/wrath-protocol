use super::MailError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{Guid, WireCString};

/// One client-to-server attachment in `CMSG_SEND_MAIL`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct MailAttachment {
    /// Mail attachment slot byte.
    pub slot: u8,
    /// Full item GUID.
    pub item: Guid,
}

/// One 24-byte entry in the server direction of `MSG_QUERY_NEXT_MAIL_TIME`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct ReceivedMail {
    /// Sender GUID; non-player entries use zero GUID in `AzerothCore` output.
    pub sender: Guid,
    /// Raw non-player sender entry word.
    pub sender_entry: u32,
    /// Raw mail message-type selector.
    pub message_type: u32,
    /// Raw stationery identifier.
    pub stationery: u32,
    /// Exact IEEE-754 f32 bits for time remaining.
    pub time_bits: u32,
}

impl ReceivedMail {
    /// Exact wire width.
    pub const WIRE_SIZE: usize = 24;

    pub(crate) fn read(reader: &mut Reader<'_>) -> Result<Self, MailError> {
        Ok(Self {
            sender: Guid::new(reader.read_u64_le()?),
            sender_entry: reader.read_u32_le()?,
            message_type: reader.read_u32_le()?,
            stationery: reader.read_u32_le()?,
            time_bits: reader.read_u32_le()?,
        })
    }

    pub(crate) fn write(self, writer: &mut Writer) -> Result<(), MailError> {
        writer.write_u64_le(self.sender.value())?;
        writer.write_u32_le(self.sender_entry)?;
        writer.write_u32_le(self.message_type)?;
        writer.write_u32_le(self.stationery)?;
        writer.write_u32_le(self.time_bits)?;
        Ok(())
    }
}

/// Identity payload selected by a mail record's raw sender-type byte.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub enum MailSenderIdentity {
    /// Sender type zero; full 64-bit GUID follows.
    Player(Guid),
    /// Sender types one through five; one raw u32 identity follows.
    Entry(u32),
    /// Sender types above five; native parser reads no identity field.
    None,
}

/// Raw sender type and its selector-dependent identity.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct MailSender {
    sender_type: u8,
    identity: MailSenderIdentity,
}

impl MailSender {
    /// Creates a sender while enforcing native selector-dependent field width.
    ///
    /// # Errors
    /// Returns [`MailError::SenderIdentityMismatch`] if identity variant does
    /// not match sender type: zero selects GUID, one through five select u32,
    /// and values above five select no identity bytes.
    pub fn try_new(sender_type: u8, identity: MailSenderIdentity) -> Result<Self, MailError> {
        let matches = matches!(
            (sender_type, identity),
            (0, MailSenderIdentity::Player(_))
                | (1..=5, MailSenderIdentity::Entry(_))
                | (6..=u8::MAX, MailSenderIdentity::None)
        );
        if !matches {
            return Err(MailError::SenderIdentityMismatch { sender_type });
        }
        Ok(Self {
            sender_type,
            identity,
        })
    }

    /// Raw sender-type selector byte, including unknown values.
    #[must_use]
    pub const fn sender_type(self) -> u8 {
        self.sender_type
    }

    /// Sender identity selected by the raw type byte.
    pub const fn identity(self) -> MailSenderIdentity {
        self.identity
    }

    pub(crate) fn read(reader: &mut Reader<'_>) -> Result<Self, MailError> {
        let sender_type = reader.read_u8()?;
        let identity = match sender_type {
            0 => MailSenderIdentity::Player(Guid::new(reader.read_u64_le()?)),
            1..=5 => MailSenderIdentity::Entry(reader.read_u32_le()?),
            _ => MailSenderIdentity::None,
        };
        Self::try_new(sender_type, identity)
    }

    pub(crate) const fn identity_wire_len(self) -> usize {
        match self.identity {
            MailSenderIdentity::Player(_) => 8,
            MailSenderIdentity::Entry(_) => 4,
            MailSenderIdentity::None => 0,
        }
    }

    pub(crate) fn write(self, writer: &mut Writer) -> Result<(), MailError> {
        writer.write_u8(self.sender_type)?;
        match self.identity {
            MailSenderIdentity::Player(guid) => writer.write_u64_le(guid.value())?,
            MailSenderIdentity::Entry(entry) => writer.write_u32_le(entry)?,
            MailSenderIdentity::None => {}
        }
        Ok(())
    }
}

/// One raw enchantment triple in a mail attachment record.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct MailListEnchantment {
    /// Raw enchantment identifier.
    pub enchant_id: u32,
    /// Raw duration word.
    pub duration: u32,
    /// Raw charge word.
    pub charges: u32,
}

/// One fixed-width attachment in `SMSG_MAIL_LIST_RESULT`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct MailListAttachment {
    /// Raw attachment index byte.
    pub item_index: u8,
    /// Raw low GUID word.
    pub low_guid: u32,
    /// Item template identifier.
    pub item_entry: u32,
    /// Seven enchantment triples in wire order.
    pub enchantments: [MailListEnchantment; 7],
    /// Random-property identifier bits, preserved without signed conversion.
    pub random_property_id_bits: u32,
    /// Raw suffix factor.
    pub suffix_factor: u32,
    /// Stack count as native u32 (not the u8 in the reference declaration).
    pub item_count: u32,
    /// Raw item charge word.
    pub charges: u32,
    /// Raw maximum durability.
    pub max_durability: u32,
    /// Raw current durability.
    pub durability: u32,
    /// Final unknown byte, preserved verbatim.
    pub unknown: u8,
}

impl MailListAttachment {
    /// Exact build-12340 wire width of one attachment record.
    pub const WIRE_SIZE: usize = 118;

    pub(crate) fn read(reader: &mut Reader<'_>) -> Result<Self, MailError> {
        let item_index = reader.read_u8()?;
        let low_guid = reader.read_u32_le()?;
        let item_entry = reader.read_u32_le()?;
        let mut enchantments = [MailListEnchantment {
            enchant_id: 0,
            duration: 0,
            charges: 0,
        }; 7];
        for enchantment in &mut enchantments {
            enchantment.enchant_id = reader.read_u32_le()?;
            enchantment.duration = reader.read_u32_le()?;
            enchantment.charges = reader.read_u32_le()?;
        }
        Ok(Self {
            item_index,
            low_guid,
            item_entry,
            enchantments,
            random_property_id_bits: reader.read_u32_le()?,
            suffix_factor: reader.read_u32_le()?,
            item_count: reader.read_u32_le()?,
            charges: reader.read_u32_le()?,
            max_durability: reader.read_u32_le()?,
            durability: reader.read_u32_le()?,
            unknown: reader.read_u8()?,
        })
    }

    pub(crate) fn write(self, writer: &mut Writer) -> Result<(), MailError> {
        writer.write_u8(self.item_index)?;
        writer.write_u32_le(self.low_guid)?;
        writer.write_u32_le(self.item_entry)?;
        for enchantment in self.enchantments {
            writer.write_u32_le(enchantment.enchant_id)?;
            writer.write_u32_le(enchantment.duration)?;
            writer.write_u32_le(enchantment.charges)?;
        }
        writer.write_u32_le(self.random_property_id_bits)?;
        writer.write_u32_le(self.suffix_factor)?;
        writer.write_u32_le(self.item_count)?;
        writer.write_u32_le(self.charges)?;
        writer.write_u32_le(self.max_durability)?;
        writer.write_u32_le(self.durability)?;
        writer.write_u8(self.unknown)?;
        Ok(())
    }
}

/// One variable-width record in `SMSG_MAIL_LIST_RESULT`.
///
/// `declared_size` is preserved as received and emitted unchanged. Native
/// build 12340 reads this u16 but never uses it to delimit or validate records.
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct MailRecord {
    declared_size: u16,
    message_id: u32,
    sender: MailSender,
    cash_on_delivery: u32,
    unknown: u32,
    stationery: u32,
    money: u32,
    flags: u32,
    expiration_time_bits: u32,
    mail_template_id: u32,
    subject: WireCString,
    message: WireCString,
    attachments: Vec<MailListAttachment>,
}

impl MailRecord {
    /// Creates a record, preserving its raw native size field.
    ///
    /// The size field is not recomputed or validated: native code ignores it,
    /// and pinned `AzerothCore`'s written size formula overcounts actual bytes by
    /// four. Attachment count derives from `attachments`.
    ///
    /// # Errors
    /// Returns [`MailError::CountOverflow`] if attachment count exceeds u8.
    #[expect(
        clippy::too_many_arguments,
        reason = "fields form one reviewed native record"
    )]
    pub fn try_new(
        declared_size: u16,
        message_id: u32,
        sender: MailSender,
        cash_on_delivery: u32,
        unknown: u32,
        stationery: u32,
        money: u32,
        flags: u32,
        expiration_time_bits: u32,
        mail_template_id: u32,
        subject: WireCString,
        message: WireCString,
        attachments: Vec<MailListAttachment>,
    ) -> Result<Self, MailError> {
        u8::try_from(attachments.len()).map_err(|_| MailError::CountOverflow {
            field: "mail attachment",
            count: attachments.len(),
        })?;
        Ok(Self {
            declared_size,
            message_id,
            sender,
            cash_on_delivery,
            unknown,
            stationery,
            money,
            flags,
            expiration_time_bits,
            mail_template_id,
            subject,
            message,
            attachments,
        })
    }

    /// Raw u16 size value, retained without interpreting its boundary.
    #[must_use]
    pub const fn declared_size(&self) -> u16 {
        self.declared_size
    }

    /// Mail identifier.
    #[must_use]
    pub const fn message_id(&self) -> u32 {
        self.message_id
    }

    /// Raw sender type and its selected identity.
    pub const fn sender(&self) -> MailSender {
        self.sender
    }

    /// Raw COD amount.
    #[must_use]
    pub const fn cash_on_delivery(&self) -> u32 {
        self.cash_on_delivery
    }

    /// Raw u32 field after COD.
    #[must_use]
    pub const fn unknown(&self) -> u32 {
        self.unknown
    }

    /// Raw stationery identifier.
    #[must_use]
    pub const fn stationery(&self) -> u32 {
        self.stationery
    }

    /// Raw money amount.
    #[must_use]
    pub const fn money(&self) -> u32 {
        self.money
    }

    /// Raw mail flags, including unknown bits.
    #[must_use]
    pub const fn flags(&self) -> u32 {
        self.flags
    }

    /// Exact IEEE-754 f32 bits for expiration time.
    #[must_use]
    pub const fn expiration_time_bits(&self) -> u32 {
        self.expiration_time_bits
    }

    /// Raw mail-template identifier.
    #[must_use]
    pub const fn mail_template_id(&self) -> u32 {
        self.mail_template_id
    }

    /// Subject bytes without NUL terminator.
    #[must_use]
    pub const fn subject(&self) -> &WireCString {
        &self.subject
    }

    /// Message bytes without NUL terminator.
    #[must_use]
    pub const fn message(&self) -> &WireCString {
        &self.message
    }

    /// Borrowed attachment records.
    #[must_use]
    pub fn attachments(&self) -> &[MailListAttachment] {
        &self.attachments
    }

    pub(crate) fn read(reader: &mut Reader<'_>) -> Result<Self, MailError> {
        let declared_size = reader.read_u16_le()?;
        let message_id = reader.read_u32_le()?;
        let sender = MailSender::read(reader)?;
        let cash_on_delivery = reader.read_u32_le()?;
        let unknown = reader.read_u32_le()?;
        let stationery = reader.read_u32_le()?;
        let money = reader.read_u32_le()?;
        let flags = reader.read_u32_le()?;
        let expiration_time_bits = reader.read_u32_le()?;
        let mail_template_id = reader.read_u32_le()?;
        let subject = WireCString::try_from_bytes(reader.c_string()?)?;
        let message = WireCString::try_from_bytes(reader.c_string()?)?;
        let attachment_count = reader.read_u8()?;
        let attachment_bytes = usize::from(attachment_count)
            .checked_mul(MailListAttachment::WIRE_SIZE)
            .ok_or(MailError::LengthOverflow {
                field: "mail attachment count times width",
            })?;
        reader.require_remaining(attachment_bytes)?;
        let mut attachments = Vec::new();
        attachments
            .try_reserve_exact(usize::from(attachment_count))
            .map_err(|source| crate::codec::ReadError::Allocation { source })?;
        for _ in 0..attachment_count {
            attachments.push(MailListAttachment::read(reader)?);
        }
        Self::try_new(
            declared_size,
            message_id,
            sender,
            cash_on_delivery,
            unknown,
            stationery,
            money,
            flags,
            expiration_time_bits,
            mail_template_id,
            subject,
            message,
            attachments,
        )
    }

    pub(crate) fn encoded_body_len(&self) -> Result<usize, MailError> {
        let attachment_bytes = self
            .attachments
            .len()
            .checked_mul(MailListAttachment::WIRE_SIZE)
            .ok_or(MailError::LengthOverflow {
                field: "mail attachment encoded width",
            })?;
        let string_bytes = self
            .subject
            .encoded_nul_len()?
            .checked_add(self.message.encoded_nul_len()?)
            .ok_or(MailError::LengthOverflow {
                field: "mail subject and message strings",
            })?;
        let sender_width = 1_usize.checked_add(self.sender.identity_wire_len()).ok_or(
            MailError::LengthOverflow {
                field: "mail sender width",
            },
        )?;
        let mut length = 2_usize;
        length = length.checked_add(4).ok_or(MailError::LengthOverflow {
            field: "mail record fixed fields",
        })?;
        length = length
            .checked_add(sender_width)
            .ok_or(MailError::LengthOverflow {
                field: "mail sender field",
            })?;
        length = length.checked_add(28).ok_or(MailError::LengthOverflow {
            field: "mail record fixed words",
        })?;
        length = length
            .checked_add(string_bytes)
            .ok_or(MailError::LengthOverflow {
                field: "mail record strings",
            })?;
        length = length.checked_add(1).ok_or(MailError::LengthOverflow {
            field: "mail record attachment count",
        })?;
        length
            .checked_add(attachment_bytes)
            .ok_or(MailError::LengthOverflow {
                field: "mail record encoded width",
            })
    }

    pub(crate) fn write(&self, writer: &mut Writer) -> Result<(), MailError> {
        writer.write_u16_le(self.declared_size)?;
        writer.write_u32_le(self.message_id)?;
        self.sender.write(writer)?;
        writer.write_u32_le(self.cash_on_delivery)?;
        writer.write_u32_le(self.unknown)?;
        writer.write_u32_le(self.stationery)?;
        writer.write_u32_le(self.money)?;
        writer.write_u32_le(self.flags)?;
        writer.write_u32_le(self.expiration_time_bits)?;
        writer.write_u32_le(self.mail_template_id)?;
        self.subject.write_terminated(writer)?;
        self.message.write_terminated(writer)?;
        writer.write_u8(u8::try_from(self.attachments.len()).map_err(|_| {
            MailError::CountOverflow {
                field: "mail attachment",
                count: self.attachments.len(),
            }
        })?)?;
        for attachment in &self.attachments {
            attachment.write(writer)?;
        }
        Ok(())
    }
}

pub(crate) fn checked_count_width(count: usize, field: &'static str) -> Result<u8, MailError> {
    u8::try_from(count).map_err(|_| MailError::CountOverflow { field, count })
}

pub(crate) fn checked_count_u32(count: usize, field: &'static str) -> Result<u32, MailError> {
    u32::try_from(count).map_err(|_| MailError::CountU32Overflow { field, count })
}

pub(crate) fn checked_list_minimum(count: u8) -> Result<usize, MailError> {
    usize::from(count)
        .checked_mul(38)
        .ok_or(MailError::LengthOverflow {
            field: "mail count times minimum record width",
        })
}
