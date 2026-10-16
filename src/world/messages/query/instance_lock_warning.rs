//! `SMSG_INSTANCE_LOCK_WARNING_QUERY` (S→C, opcode 0x0147): two LE u32 words and raw u8.

use super::QueryError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Instance lock warning: millisecond interval, encounter mask, and raw trailing byte.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgInstanceLockWarningQuery {
    milliseconds: u32,
    encounter_mask: u32,
    unknown: u8,
}

impl SmsgInstanceLockWarningQuery {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0147;

    /// Constructs warning without applying application policy to raw wire values.
    ///
    /// # Errors
    ///
    /// Infallible.
    pub const fn try_new(
        milliseconds: u32,
        encounter_mask: u32,
        unknown: u8,
    ) -> Result<Self, QueryError> {
        Ok(Self {
            milliseconds,
            encounter_mask,
            unknown,
        })
    }

    /// Returns raw millisecond interval.
    #[must_use]
    pub const fn milliseconds(&self) -> u32 {
        self.milliseconds
    }

    /// Returns raw encounter bitmask.
    #[must_use]
    pub const fn encounter_mask(&self) -> u32 {
        self.encounter_mask
    }

    /// Returns uninterpreted trailing octet.
    #[must_use]
    pub const fn unknown(&self) -> u8 {
        self.unknown
    }

    /// Decodes exactly nine body bytes; native receiver EOF behavior is unknown.
    ///
    /// # Errors
    ///
    /// Rejects truncated bodies and forbidden trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, QueryError> {
        let mut reader = Reader::new(input);
        let response = Self {
            milliseconds: reader.read_u32_le()?,
            encounter_mask: reader.read_u32_le()?,
            unknown: reader.read_u8()?,
        };
        reader.finish()?;
        Ok(response)
    }

    /// Returns exact body length, nine bytes.
    ///
    /// # Errors
    ///
    /// Infallible.
    pub const fn encoded_body_len(&self) -> Result<usize, QueryError> {
        Ok(9)
    }

    /// Encodes into private output; failure exposes no partial body.
    ///
    /// # Errors
    ///
    /// Returns write error if allocation or writing fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, QueryError> {
        let mut writer = Writer::with_capacity(9)?;
        writer.write_u32_le(self.milliseconds)?;
        writer.write_u32_le(self.encounter_mask)?;
        writer.write_u8(self.unknown)?;
        Ok(writer.finish())
    }
}
