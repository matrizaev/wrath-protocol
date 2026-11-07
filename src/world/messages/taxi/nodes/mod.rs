//! Taxi-node response bodies: `SMSG_SHOWTAXINODES` S→C `0x01A9` and
//! `SMSG_TAXINODE_STATUS` S→C `0x01AB`.

use super::TaxiError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Fixed Wrath 448-bit taxi mask, in wire word order. All raw bits survive.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub struct TaxiNodeMask([u32; 14]);

impl TaxiNodeMask {
    /// Retains all 14 words, including nonexistent/content-specific node bits.
    pub const fn new(words: [u32; 14]) -> Self {
        Self(words)
    }
    /// Raw words in increasing wire order.
    #[must_use]
    pub const fn words(&self) -> &[u32; 14] {
        &self.0
    }
}

/// Conditional menu identity within `SMSG_SHOWTAXINODES`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub struct TaxiMenu {
    guid: Guid,
    nearest_node: u32,
}
impl TaxiMenu {
    /// Constructs menu identity without node/NPC eligibility policy.
    pub const fn new(guid: Guid, nearest_node: u32) -> Self {
        Self { guid, nearest_node }
    }
    /// Full NPC GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }
    /// Raw nearest node ID.
    #[must_use]
    pub const fn nearest_node(&self) -> u32 {
        self.nearest_node
    }
}

/// `SMSG_SHOWTAXINODES` (S→C, 0x01A9).
/// Display u32, nonzero-selected full GUID/u32 node, then exactly 14 mask words.
/// Zero display is 60 bytes; nonzero display is 72 bytes. No remainder array.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub struct SmsgShowtaxinodes {
    display: u32,
    menu: Option<TaxiMenu>,
    mask: TaxiNodeMask,
}
impl SmsgShowtaxinodes {
    /// Native server opcode.
    pub const OPCODE: u16 = 0x01A9;
    /// Retains raw display selector; menu must be present exactly when nonzero.
    ///
    /// # Errors
    /// Returns `MenuPresence` on selector/field mismatch.
    pub fn try_new(
        display: u32,
        menu: Option<TaxiMenu>,
        mask: TaxiNodeMask,
    ) -> Result<Self, TaxiError> {
        if (display != 0) != menu.is_some() {
            return Err(TaxiError::MenuPresence {
                display,
                menu_present: menu.is_some(),
            });
        }
        Ok(Self {
            display,
            menu,
            mask,
        })
    }
    /// Original display word, without boolean normalization.
    #[must_use]
    pub const fn display(&self) -> u32 {
        self.display
    }
    /// Fields present exactly when display is nonzero.
    #[must_use]
    pub const fn menu(&self) -> Option<TaxiMenu> {
        self.menu
    }
    /// Fixed raw node mask.
    #[must_use]
    pub const fn mask(&self) -> &TaxiNodeMask {
        &self.mask
    }
    /// Exact selected body length.
    ///
    /// # Errors
    /// Infallible for a constructed value.
    pub const fn encoded_body_len(&self) -> Result<usize, TaxiError> {
        Ok(if self.menu.is_some() { 72 } else { 60 })
    }
    /// Decodes one complete body; caller input remains unchanged on failure.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, TaxiError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }
    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, TaxiError> {
        let display = reader.read_u32_le()?;
        let menu = if display == 0 {
            None
        } else {
            Some(TaxiMenu::new(
                Guid::read_full(reader)?,
                reader.read_u32_le()?,
            ))
        };
        let mut words = [0; 14];
        for word in &mut words {
            *word = reader.read_u32_le()?;
        }
        Self::try_new(display, menu, TaxiNodeMask::new(words))
    }
    /// Encodes fresh output; errors expose no partial bytes.
    ///
    /// # Errors
    /// Returns output allocation failures.
    pub fn encode_body(&self) -> Result<Vec<u8>, TaxiError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.display)?;
        if let Some(menu) = self.menu {
            writer.write_bytes(&menu.guid.to_full_bytes())?;
            writer.write_u32_le(menu.nearest_node)?;
        }
        for word in self.mask.words() {
            writer.write_u32_le(*word)?;
        }
        Ok(writer.finish())
    }
}

/// `SMSG_TAXINODE_STATUS` (S→C, 0x01AB): full GUID then raw known octet.
/// Exactly 9 bytes. Zero/nonzero interpretation does not discard original octet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub struct SmsgTaxinodeStatus {
    guid: Guid,
    known: u8,
}
impl SmsgTaxinodeStatus {
    /// Native server opcode.
    pub const OPCODE: u16 = 0x01AB;
    /// Constructs raw status metadata, without eligibility validation.
    pub const fn new(guid: Guid, known: u8) -> Self {
        Self { guid, known }
    }
    /// Full NPC GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }
    /// Original zero/nonzero status octet.
    #[must_use]
    pub const fn known(&self) -> u8 {
        self.known
    }
    /// Exact body size.
    ///
    /// # Errors
    /// Infallible for this fixed layout.
    pub const fn encoded_body_len(&self) -> Result<usize, TaxiError> {
        Ok(9)
    }
    /// Decodes exactly one body.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, TaxiError> {
        let mut reader = Reader::new(input);
        let value = Self::new(Guid::read_full(&mut reader)?, reader.read_u8()?);
        reader.finish()?;
        Ok(value)
    }
    /// Encodes fresh output without exposing partial bytes on failure.
    ///
    /// # Errors
    /// Returns allocation failures.
    pub fn encode_body(&self) -> Result<Vec<u8>, TaxiError> {
        let mut writer = Writer::with_capacity(9)?;
        writer.write_bytes(&self.guid.to_full_bytes())?;
        writer.write_u8(self.known)?;
        Ok(writer.finish())
    }
}
