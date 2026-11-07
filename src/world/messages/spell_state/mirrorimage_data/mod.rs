//! `SMSG_MIRRORIMAGE_DATA` (S→C, opcode `0x0402`).

use super::SpellStateError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Raw customization bytes carried by mirror-image data.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct MirrorimageCustomization {
    skin_color: u8,
    face: u8,
    hair_style: u8,
    hair_color: u8,
    facial_hair: u8,
}

impl MirrorimageCustomization {
    /// Constructs all raw customization bytes.
    pub const fn new(
        skin_color: u8,
        face: u8,
        hair_style: u8,
        hair_color: u8,
        facial_hair: u8,
    ) -> Self {
        Self {
            skin_color,
            face,
            hair_style,
            hair_color,
            facial_hair,
        }
    }

    /// Returns skin-color byte.
    #[must_use]
    pub const fn skin_color(self) -> u8 {
        self.skin_color
    }

    /// Returns face byte.
    #[must_use]
    pub const fn face(self) -> u8 {
        self.face
    }

    /// Returns hair-style byte.
    #[must_use]
    pub const fn hair_style(self) -> u8 {
        self.hair_style
    }

    /// Returns hair-color byte.
    #[must_use]
    pub const fn hair_color(self) -> u8 {
        self.hair_color
    }

    /// Returns facial-hair byte.
    #[must_use]
    pub const fn facial_hair(self) -> u8 {
        self.facial_hair
    }
}

/// Mirror-image fields after full unit GUID.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct MirrorimageDataFields {
    display_id: u32,
    race: u8,
    gender: u8,
    class: u8,
    customization: MirrorimageCustomization,
    guild_id: u32,
    display_ids: [u32; 11],
}

impl MirrorimageDataFields {
    /// Constructs raw appearance values without catalog validation.
    pub const fn new(
        display_id: u32,
        race: u8,
        gender: u8,
        class: u8,
        customization: MirrorimageCustomization,
        guild_id: u32,
        display_ids: [u32; 11],
    ) -> Self {
        Self {
            display_id,
            race,
            gender,
            class,
            customization,
            guild_id,
            display_ids,
        }
    }

    /// Returns raw display ID.
    #[must_use]
    pub const fn display_id(self) -> u32 {
        self.display_id
    }

    /// Returns race byte.
    #[must_use]
    pub const fn race(self) -> u8 {
        self.race
    }

    /// Returns gender byte.
    #[must_use]
    pub const fn gender(self) -> u8 {
        self.gender
    }

    /// Returns class byte.
    #[must_use]
    pub const fn class(self) -> u8 {
        self.class
    }

    /// Returns customization fields.
    pub const fn customization(self) -> MirrorimageCustomization {
        self.customization
    }

    /// Returns raw guild ID.
    #[must_use]
    pub const fn guild_id(self) -> u32 {
        self.guild_id
    }

    /// Returns fixed eleven-element display-ID array.
    #[must_use]
    pub const fn display_ids(self) -> [u32; 11] {
        self.display_ids
    }
}

/// Fixed mirror-image appearance body; catalog values and all display IDs stay raw.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgMirrorimageData {
    guid: Guid,
    fields: MirrorimageDataFields,
}

impl SmsgMirrorimageData {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0402;

    /// Constructs appearance body.
    ///
    /// # Errors
    ///
    /// This constructor preserves the supplied wire values and has no failure cases.
    pub fn try_new(guid: Guid, fields: MirrorimageDataFields) -> Result<Self, SpellStateError> {
        Ok(Self { guid, fields })
    }

    /// Returns full unit GUID.
    pub const fn guid(self) -> Guid {
        self.guid
    }

    /// Returns appearance fields.
    pub const fn fields(self) -> MirrorimageDataFields {
        self.fields
    }

    /// Decodes exact fixed layout of 68 bytes.
    /// # Errors
    ///
    /// Returns an error if input is truncated, has trailing bytes, or violates the body layout.
    pub fn decode_body(input: &[u8]) -> Result<Self, SpellStateError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, SpellStateError> {
        let guid = Guid::read_full(reader)?;
        let display_id = reader.read_u32_le()?;
        let race = reader.read_u8()?;
        let gender = reader.read_u8()?;
        let class = reader.read_u8()?;
        let customization = MirrorimageCustomization::new(
            reader.read_u8()?,
            reader.read_u8()?,
            reader.read_u8()?,
            reader.read_u8()?,
            reader.read_u8()?,
        );
        let guild_id = reader.read_u32_le()?;
        let mut display_ids = [0_u32; 11];
        for display_id in &mut display_ids {
            *display_id = reader.read_u32_le()?;
        }
        let fields = MirrorimageDataFields::new(
            display_id,
            race,
            gender,
            class,
            customization,
            guild_id,
            display_ids,
        );
        Self::try_new(guid, fields)
    }

    /// Returns fixed body length.
    /// # Errors
    ///
    /// The fixed wire length is representable; this method currently returns `Ok`.
    pub fn encoded_body_len(&self) -> Result<usize, SpellStateError> {
        Ok(68)
    }

    /// Encodes body without framing.
    /// # Errors
    ///
    /// Returns an error if encoded size arithmetic overflows or output preparation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, SpellStateError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.guid.value())?;
        writer.write_u32_le(self.fields.display_id)?;
        writer.write_u8(self.fields.race)?;
        writer.write_u8(self.fields.gender)?;
        writer.write_u8(self.fields.class)?;
        writer.write_u8(self.fields.customization.skin_color)?;
        writer.write_u8(self.fields.customization.face)?;
        writer.write_u8(self.fields.customization.hair_style)?;
        writer.write_u8(self.fields.customization.hair_color)?;
        writer.write_u8(self.fields.customization.facial_hair)?;
        writer.write_u32_le(self.fields.guild_id)?;
        for display_id in &self.fields.display_ids {
            writer.write_u32_le(*display_id)?;
        }
        Ok(writer.finish())
    }
}
