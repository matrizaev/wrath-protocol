//! Wire bodies for projectile-position updates in both directions.

use super::{SpellCastError, SpellId};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{F32Bits, Guid, Vector3};

/// Client projectile-position update (`CMSG_UPDATE_PROJECTILE_POSITION`, C→S).
///
/// Body: full caster GUID u64, spell ID u32, cast count u8, then three f32
/// position words. Exact length is 25 bytes.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgUpdateProjectilePosition {
    caster: Guid,
    spell_id: SpellId,
    cast_count: u8,
    position: Vector3,
}

impl CmsgUpdateProjectilePosition {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x04BE;

    /// Constructs the update without gameplay validation.
    ///
    /// # Errors
    /// This message has no coupled wire invariants and currently returns no errors.
    pub fn try_new(
        caster: Guid,
        spell_id: SpellId,
        cast_count: u8,
        position: Vector3,
    ) -> Result<Self, SpellCastError> {
        Ok(Self {
            caster,
            spell_id,
            cast_count,
            position,
        })
    }

    /// Returns caster GUID.
    pub const fn caster(self) -> Guid {
        self.caster
    }

    /// Returns spell identifier.
    pub const fn spell_id(self) -> SpellId {
        self.spell_id
    }

    /// Returns raw cast counter.
    #[must_use]
    pub const fn cast_count(self) -> u8 {
        self.cast_count
    }

    /// Returns projectile position.
    pub const fn position(self) -> Vector3 {
        self.position
    }

    /// Decodes exactly one 25-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, SpellCastError> {
        let mut reader = Reader::new(input);
        let caster = Guid::read_full(&mut reader)?;
        let spell_id = SpellId::new(reader.read_u32_le()?);
        let cast_count = reader.read_u8()?;
        let position = read_vector3(&mut reader)?;
        reader.finish()?;
        Self::try_new(caster, spell_id, cast_count, position)
    }

    /// Returns exact body length, 25 bytes.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        25
    }

    /// Encodes complete body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output reservation or write errors; no partial buffer escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, SpellCastError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u64_le(self.caster.value())?;
        writer.write_u32_le(self.spell_id.value())?;
        writer.write_u8(self.cast_count)?;
        write_vector3(&mut writer, self.position)?;
        Ok(writer.finish())
    }
}

/// Server projectile-position notification (`SMSG_SET_PROJECTILE_POSITION`, S→C).
///
/// Body: full caster GUID u64, cast count u8, then three f32 position words.
/// Exact length is 21 bytes.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgSetProjectilePosition {
    caster: Guid,
    cast_count: u8,
    position: Vector3,
}

impl SmsgSetProjectilePosition {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x04BF;

    /// Constructs the notification without gameplay validation.
    ///
    /// # Errors
    /// This message has no coupled wire invariants and currently returns no errors.
    pub fn try_new(
        caster: Guid,
        cast_count: u8,
        position: Vector3,
    ) -> Result<Self, SpellCastError> {
        Ok(Self {
            caster,
            cast_count,
            position,
        })
    }

    /// Returns caster GUID.
    pub const fn caster(self) -> Guid {
        self.caster
    }

    /// Returns raw cast counter.
    #[must_use]
    pub const fn cast_count(self) -> u8 {
        self.cast_count
    }

    /// Returns projectile position.
    pub const fn position(self) -> Vector3 {
        self.position
    }

    /// Decodes exactly one 21-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, SpellCastError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, SpellCastError> {
        let caster = Guid::read_full(reader)?;
        let cast_count = reader.read_u8()?;
        let position = read_vector3(reader)?;
        Self::try_new(caster, cast_count, position)
    }

    /// Returns exact body length, 21 bytes.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        21
    }

    /// Encodes complete body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output reservation or write errors; no partial buffer escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, SpellCastError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u64_le(self.caster.value())?;
        writer.write_u8(self.cast_count)?;
        write_vector3(&mut writer, self.position)?;
        Ok(writer.finish())
    }
}

fn read_vector3(reader: &mut Reader<'_>) -> Result<Vector3, SpellCastError> {
    Ok(Vector3::new([
        F32Bits::from_bits(reader.read_u32_le()?),
        F32Bits::from_bits(reader.read_u32_le()?),
        F32Bits::from_bits(reader.read_u32_le()?),
    ]))
}

fn write_vector3(writer: &mut Writer, vector: Vector3) -> Result<(), SpellCastError> {
    for component in vector.components() {
        writer.write_u32_le(component.bits())?;
    }
    Ok(())
}
