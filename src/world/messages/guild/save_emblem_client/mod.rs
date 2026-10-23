use super::GuildError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Client-to-server `MSG_SAVE_GUILD_EMBLEM` body (`0x01F1`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgSaveGuildEmblem {
    vendor: Guid,
    emblem_style: u32,
    emblem_color: u32,
    border_style: u32,
    border_color: u32,
    background_color: u32,
}

impl CmsgSaveGuildEmblem {
    /// Native client opcode.
    pub const OPCODE: u32 = 0x01F1;

    /// Creates a tabard request without applying UI selection policy.
    pub const fn new(
        vendor: Guid,
        emblem_style: u32,
        emblem_color: u32,
        border_style: u32,
        border_color: u32,
        background_color: u32,
    ) -> Self {
        Self {
            vendor,
            emblem_style,
            emblem_color,
            border_style,
            border_color,
            background_color,
        }
    }

    /// Full vendor GUID.
    pub const fn vendor(&self) -> Guid {
        self.vendor
    }

    /// Raw emblem style word.
    #[must_use]
    pub const fn emblem_style(&self) -> u32 {
        self.emblem_style
    }

    /// Raw emblem color word.
    #[must_use]
    pub const fn emblem_color(&self) -> u32 {
        self.emblem_color
    }

    /// Raw border style word.
    #[must_use]
    pub const fn border_style(&self) -> u32 {
        self.border_style
    }

    /// Raw border color word.
    #[must_use]
    pub const fn border_color(&self) -> u32 {
        self.border_color
    }

    /// Raw background color word.
    #[must_use]
    pub const fn background_color(&self) -> u32 {
        self.background_color
    }

    /// Decodes full GUID followed by five raw u32 values.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GuildError> {
        let mut reader = Reader::new(input);
        let vendor = Guid::new(reader.read_u64_le()?);
        let emblem_style = reader.read_u32_le()?;
        let emblem_color = reader.read_u32_le()?;
        let border_style = reader.read_u32_le()?;
        let border_color = reader.read_u32_le()?;
        let background_color = reader.read_u32_le()?;
        reader.finish()?;
        Ok(Self::new(
            vendor,
            emblem_style,
            emblem_color,
            border_style,
            border_color,
            background_color,
        ))
    }

    /// Exact fixed body length.
    ///
    /// # Errors
    /// This fixed-width body has no length failure and always returns `Ok`.
    pub const fn encoded_body_len(&self) -> Result<usize, GuildError> {
        Ok(28)
    }

    /// Encodes the full GUID and five raw words without a frame header.
    ///
    /// # Errors
    /// Returns output allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, GuildError> {
        let mut writer = Writer::with_capacity(28)?;
        writer.write_u64_le(self.vendor.value())?;
        writer.write_u32_le(self.emblem_style)?;
        writer.write_u32_le(self.emblem_color)?;
        writer.write_u32_le(self.border_style)?;
        writer.write_u32_le(self.border_color)?;
        writer.write_u32_le(self.background_color)?;
        Ok(writer.finish())
    }
}
