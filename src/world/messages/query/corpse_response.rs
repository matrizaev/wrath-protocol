//! `MSG_CORPSE_QUERY_Server` (S→C, opcode 0x0216).

use std::num::NonZeroU8;

use super::QueryError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::F32Bits;

/// Corpse-location reply: zero alone or nonzero followed by six four-byte words.
///
/// The final unknown word belongs only to the found branch. Every nonzero result
/// octet selects the same wire layout and is preserved. Coordinates retain bits;
/// map existence and character state are caller policy.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgCorpseQuery {
    body: CorpseBody,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum CorpseBody {
    Missing,
    Found {
        result: NonZeroU8,
        map_id: u32,
        position: [F32Bits; 3],
        corpse_map_id: u32,
        unknown: u32,
    },
}

impl SmsgCorpseQuery {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0216;

    /// Constructs one-byte missing reply.
    pub const fn missing() -> Self {
        Self {
            body: CorpseBody::Missing,
        }
    }

    /// Constructs found reply from raw wire values, in wire order.
    pub const fn found(
        result: NonZeroU8,
        map_id: u32,
        position: [F32Bits; 3],
        corpse_map_id: u32,
        unknown: u32,
    ) -> Self {
        Self {
            body: CorpseBody::Found {
                result,
                map_id,
                position,
                corpse_map_id,
                unknown,
            },
        }
    }

    /// Returns raw result octet (zero means missing).
    #[must_use]
    pub const fn result(&self) -> u8 {
        match self.body {
            CorpseBody::Missing => 0,
            CorpseBody::Found { result, .. } => result.get(),
        }
    }

    /// Returns map, XYZ words, corpse map and unknown word for found replies.
    #[must_use]
    pub const fn found_fields(&self) -> Option<(u32, [F32Bits; 3], u32, u32)> {
        match self.body {
            CorpseBody::Missing => None,
            CorpseBody::Found {
                map_id,
                position,
                corpse_map_id,
                unknown,
                ..
            } => Some((map_id, position, corpse_map_id, unknown)),
        }
    }

    /// Decodes complete body. Failure changes no caller state.
    ///
    /// # Errors
    ///
    /// Returns typed truncation or trailing-byte error.
    pub fn decode_body(input: &[u8]) -> Result<Self, QueryError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, QueryError> {
        if let Some(result) = NonZeroU8::new(reader.read_u8()?) {
            let map_id = reader.read_u32_le()?;
            let position = [
                F32Bits::from_bits(reader.read_u32_le()?),
                F32Bits::from_bits(reader.read_u32_le()?),
                F32Bits::from_bits(reader.read_u32_le()?),
            ];
            let corpse_map_id = reader.read_u32_le()?;
            let unknown = reader.read_u32_le()?;
            Ok(Self::found(
                result,
                map_id,
                position,
                corpse_map_id,
                unknown,
            ))
        } else {
            Ok(Self::missing())
        }
    }

    /// Returns exact body length: one or 25 bytes.
    ///
    /// # Errors
    ///
    /// Infallible for validated values.
    pub const fn encoded_body_len(&self) -> Result<usize, QueryError> {
        Ok(match self.body {
            CorpseBody::Missing => 1,
            CorpseBody::Found { .. } => 25,
        })
    }

    /// Encodes into privately reserved storage; failure exposes no partial bytes.
    ///
    /// # Errors
    ///
    /// Returns typed output reservation/write error.
    pub fn encode_body(&self) -> Result<Vec<u8>, QueryError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u8(self.result())?;
        if let CorpseBody::Found {
            map_id,
            position,
            corpse_map_id,
            unknown,
            ..
        } = self.body
        {
            writer.write_u32_le(map_id)?;
            for coordinate in position {
                writer.write_u32_le(coordinate.bits())?;
            }
            writer.write_u32_le(corpse_map_id)?;
            writer.write_u32_le(unknown)?;
        }
        Ok(writer.finish())
    }
}
