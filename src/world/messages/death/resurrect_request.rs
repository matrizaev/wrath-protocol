//! Wire message: `SMSG_RESURRECT_REQUEST` (S→C, opcode `0x015B`).

use super::DeathError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{Guid, WireSizedNul};

/// Resurrection offer (`SMSG_RESURRECT_REQUEST`, S→C, opcode `0x015B`).
///
/// Body contains a full GUID, u32-sized NUL-terminated raw name, and two raw
/// flag octets. `AzerothCore` may append a custom `NO_RES_TIMER` u32, but native
/// client handler does not consume it, so this codec excludes that extension.
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct SmsgResurrectRequest {
    /// Full target GUID.
    pub guid: Guid,
    /// Raw name bytes, excluding required final wire NUL.
    pub name: WireSizedNul,
    /// Native sickness flag octet; every value is preserved.
    pub sickness: u8,
    /// Native timer flag octet; every value is preserved.
    pub timer: u8,
}

impl SmsgResurrectRequest {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x015B;

    /// Decodes one complete body with the native two-octet suffix.
    ///
    /// The sized name count includes its final NUL. Counted-region feasibility
    /// is checked against the two required flag octets before copying the name.
    /// The AzerothCore-only `NO_RES_TIMER` extension is excluded because native
    /// reader does not consume it; this complete-body API rejects all trailing
    /// bytes. Native EOF behavior is not otherwise inferred.
    ///
    /// # Errors
    /// Returns typed truncation, malformed sized-NUL, unsupported-suffix, or
    /// allocation errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, DeathError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, DeathError> {
        let guid = Guid::read_full(reader)?;
        let name = WireSizedNul::read_u32_nul_with_minimum_remaining(reader, 2)?;
        let sickness = reader.read_u8()?;
        let timer = reader.read_u8()?;
        Ok(Self {
            guid,
            name,
            sickness,
            timer,
        })
    }

    /// Returns exact body length: 8-byte GUID, 4-byte name count, counted name
    /// bytes including NUL, and two raw flag octets. No optional word is encoded.
    ///
    /// # Errors
    /// Returns [`DeathError::LengthOverflow`] if length addition overflows.
    #[must_use = "the encoded body length result must be handled"]
    pub fn encoded_body_len(&self) -> Result<usize, DeathError> {
        self.name
            .encoded_u32_nul_len()
            .checked_add(10)
            .ok_or(DeathError::LengthOverflow {
                field: "resurrection request name and flags",
            })
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation or checked-size errors; no partial buffer
    /// escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, DeathError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.guid.value())?;
        self.name.write_u32_nul(&mut writer)?;
        writer.write_u8(self.sickness)?;
        writer.write_u8(self.timer)?;
        Ok(writer.finish())
    }
}
