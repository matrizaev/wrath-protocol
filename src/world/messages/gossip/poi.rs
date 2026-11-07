//! Wire message: `SMSG_GOSSIP_POI` (S→C, opcode `0x0224`).

use super::GossipError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{F32Bits, Vector2, WireCString};

const POI_NAME_MAX_CONTENT_BYTES: usize = 63;
const POI_NAME_MAX_WIRE_BYTES: usize = 64;

/// Gossip point-of-interest projection.
///
/// Body contains flags, two little-endian f32 coordinates, icon, data, then a
/// NUL-terminated location name. Flag bits, float payloads, and string bytes
/// remain unmodified.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgGossipPoi {
    /// Raw flag bits.
    pub flags: u32,
    /// Exact x/y coordinate words.
    pub position: Vector2,
    /// Raw icon identifier.
    pub icon: u32,
    /// Raw point data value.
    pub data: u32,
    /// Location label, excluding its wire NUL.
    pub location_name: WireCString,
}

impl SmsgGossipPoi {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0224;

    const FIXED_LEN: usize = 20;

    /// Decodes one complete point-of-interest body.
    ///
    /// # Errors
    /// Returns truncation, missing/overlong `CString`, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GossipError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, GossipError> {
        let flags = reader.read_u32_le()?;
        let position = Vector2::new([
            F32Bits::from_bits(reader.read_u32_le()?),
            F32Bits::from_bits(reader.read_u32_le()?),
        ]);
        let icon = reader.read_u32_le()?;
        let data = reader.read_u32_le()?;
        let bytes = reader.c_string_with_wire_limit(POI_NAME_MAX_WIRE_BYTES)?;
        let location_name = WireCString::try_from_bytes(bytes)?;
        Ok(Self {
            flags,
            position,
            icon,
            data,
            location_name,
        })
    }

    /// Returns exact encoded body length.
    ///
    /// # Errors
    /// Returns native string-limit or checked-size errors.
    pub fn encoded_body_len(&self) -> Result<usize, GossipError> {
        let content_length = self.location_name.as_bytes().len();
        if content_length > POI_NAME_MAX_CONTENT_BYTES {
            return Err(GossipError::StringTooLong {
                field: "gossip POI location name",
                length: content_length,
                maximum: POI_NAME_MAX_CONTENT_BYTES,
            });
        }
        Self::FIXED_LEN
            .checked_add(self.location_name.encoded_nul_len()?)
            .ok_or(GossipError::LengthOverflow {
                field: "gossip POI location name",
            })
    }

    /// Encodes body without opcode or frame header.
    ///
    /// Exact size is prepared before allocating output; failure exposes no
    /// partial buffer.
    ///
    /// # Errors
    /// Returns native string-limit, checked-size, or output-allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, GossipError> {
        let body_len = self.encoded_body_len()?;
        let mut writer = Writer::with_capacity(body_len)?;
        writer.write_u32_le(self.flags)?;
        for component in self.position.components() {
            writer.write_u32_le(component.bits())?;
        }
        writer.write_u32_le(self.icon)?;
        writer.write_u32_le(self.data)?;
        self.location_name
            .write_terminated(&mut writer)
            .map_err(GossipError::from)?;
        Ok(writer.finish())
    }
}
