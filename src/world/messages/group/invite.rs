//! Client group-invite request and server group-invite notification bodies.

use super::GroupError;
use crate::codec::WriteError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::WireCString;

/// Client group-invite request (`CMSG_GROUP_INVITE`, C→S, opcode `0x006E`).
///
/// Body contains a raw NUL-terminated name followed by an opaque little-endian
/// `u32`. The integer is preserved without application interpretation.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgGroupInvite {
    /// Raw name bytes, excluding wire terminator; no UTF-8 assumption.
    pub name: WireCString,
    /// Opaque raw word following the name.
    pub unknown1: u32,
}

impl CmsgGroupInvite {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x006E;

    /// Decodes one name and one little-endian `u32`, consuming the complete body.
    ///
    /// # Errors
    /// Returns truncation, missing-terminator, trailing-byte, or allocation
    /// errors. No arbitrary string-length cap is imposed.
    pub fn decode_body(input: &[u8]) -> Result<Self, GroupError> {
        let mut reader = Reader::new(input);
        let name_bytes = WireCString::read_terminated_bytes(&mut reader)?;
        let message = Self {
            name: WireCString::try_from_bytes(name_bytes)?,
            unknown1: reader.read_u32_le()?,
        };
        reader.finish()?;
        Ok(message)
    }

    /// Returns checked body length: name bytes, one NUL, and four integer bytes.
    ///
    /// # Errors
    /// Returns a checked-length overflow or output-size overflow.
    pub fn encoded_body_len(&self) -> Result<usize, GroupError> {
        Ok(self
            .name
            .encoded_nul_len()?
            .checked_add(4)
            .ok_or(WriteError::LengthOverflow {
                field: "CMSG_GROUP_INVITE body",
            })?)
    }

    /// Encodes the raw name and opaque word into a fresh buffer.
    ///
    /// # Errors
    /// Returns checked-size, allocation, or write errors without exposing a
    /// partial output buffer.
    pub fn encode_body(&self) -> Result<Vec<u8>, GroupError> {
        let length = self.encoded_body_len()?;
        let mut writer = Writer::with_capacity(length)?;
        self.name.write_terminated(&mut writer)?;
        writer.write_u32_le(self.unknown1)?;
        Ok(writer.finish())
    }
}

/// Server group-invite notification (`SMSG_GROUP_INVITE`, S→C, opcode `0x006F`).
///
/// Body contains raw status byte, NUL-terminated inviter name, opaque dungeon
/// type, one-byte dungeon count, that many `u32` dungeon IDs, and trailing raw
/// `u32`. Status values are preserved; native code branches on zero versus
/// nonzero but does not reject other values.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgGroupInvite {
    /// Raw status byte; native receiver tests zero/nonzero without validation.
    pub status: u8,
    /// Raw inviter name bytes, excluding wire terminator; no UTF-8 assumption.
    pub name: WireCString,
    /// Opaque little-endian dungeon-type word.
    pub dungeon_type: u32,
    dungeons: Vec<u32>,
    /// Trailing opaque little-endian word after dungeon list.
    pub trailing_unknown: u32,
}

impl SmsgGroupInvite {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x006F;

    /// Constructs a notification after validating its one-byte dungeon count.
    ///
    /// # Errors
    /// Returns [`GroupError::InvalidDungeonCount`] if `dungeons` exceeds 255
    /// entries.
    pub fn try_new(
        status: u8,
        name: WireCString,
        dungeon_type: u32,
        dungeons: Vec<u32>,
        trailing_unknown: u32,
    ) -> Result<Self, GroupError> {
        Self::wire_count(dungeons.len())?;
        Ok(Self {
            status,
            name,
            dungeon_type,
            dungeons,
            trailing_unknown,
        })
    }

    /// Borrows dungeon IDs in their transmitted order.
    #[must_use]
    pub fn dungeons(&self) -> &[u32] {
        &self.dungeons
    }

    /// Decodes the complete status/name/type/count/list/trailing-word body.
    ///
    /// Count feasibility, required trailing word, and allocation are validated
    /// before the reader commits the list cursor.
    ///
    /// # Errors
    /// Returns truncation, missing-terminator, trailing-byte, or allocation
    /// errors. Status and dungeon values are preserved without policy checks.
    pub fn decode_body(input: &[u8]) -> Result<Self, GroupError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, GroupError> {
        let status = reader.read_u8()?;
        let name_bytes = WireCString::read_terminated_bytes(reader)?;
        let name = WireCString::try_from_bytes(name_bytes)?;
        let dungeon_type = reader.read_u32_le()?;
        let count = usize::from(reader.read_u8()?);
        let dungeons = reader.read_u32_vec(count, 4)?;
        let trailing_unknown = reader.read_u32_le()?;
        Ok(Self {
            status,
            name,
            dungeon_type,
            dungeons,
            trailing_unknown,
        })
    }

    /// Returns checked body length including name terminator and all list words.
    ///
    /// # Errors
    /// Returns wire-count or checked-size overflow errors.
    pub fn encoded_body_len(&self) -> Result<usize, GroupError> {
        Self::wire_count(self.dungeons.len())?;
        let dungeon_bytes =
            self.dungeons
                .len()
                .checked_mul(4)
                .ok_or(WriteError::LengthOverflow {
                    field: "SMSG_GROUP_INVITE dungeon list",
                })?;
        self.name
            .encoded_nul_len()?
            .checked_add(10)
            .and_then(|length| length.checked_add(dungeon_bytes))
            .ok_or(WriteError::LengthOverflow {
                field: "SMSG_GROUP_INVITE body",
            })
            .map_err(GroupError::from)
    }

    /// Encodes exact native field order into a fresh buffer.
    ///
    /// # Errors
    /// Returns wire-count, checked-size, allocation, or write errors without
    /// exposing partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, GroupError> {
        let count = Self::wire_count(self.dungeons.len())?;
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u8(self.status)?;
        self.name.write_terminated(&mut writer)?;
        writer.write_u32_le(self.dungeon_type)?;
        writer.write_u8(count)?;
        for dungeon in &self.dungeons {
            writer.write_u32_le(*dungeon)?;
        }
        writer.write_u32_le(self.trailing_unknown)?;
        Ok(writer.finish())
    }

    fn wire_count(count: usize) -> Result<u8, GroupError> {
        u8::try_from(count).map_err(|_| GroupError::InvalidDungeonCount {
            actual: count,
            maximum: u8::MAX,
        })
    }
}
