//! Native client pitch-rate acknowledgement, including command counter.

use super::MovementControlError;
use crate::codec::WriteError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{F32Bits, Guid};
use crate::world::movement::info::MovementInfo;

/// `CMSG_FORCE_PITCH_RATE_CHANGE_ACK` (0x045D), C→S only.
///
/// Packed mover GUID, u32 counter, conditional `MovementInfo`, f32 rate bits.
/// Canonical body length is 39–105 bytes. No apply boolean follows. Rate,
/// timestamps and counter matching are caller policy; all scalar bits survive.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgForcePitchRateChangeAck {
    guid: Guid,
    counter: u32,
    info: MovementInfo,
    rate: F32Bits,
}

impl CmsgForcePitchRateChangeAck {
    /// Client-originated opcode.
    pub const OPCODE: u32 = 0x045D;

    /// Constructs from independent metadata and already validated movement.
    /// # Errors
    /// Currently infallible; no gameplay rate/counter checks are imposed.
    pub const fn try_new(
        guid: Guid,
        counter: u32,
        info: MovementInfo,
        rate: F32Bits,
    ) -> Result<Self, MovementControlError> {
        Ok(Self {
            guid,
            counter,
            info,
            rate,
        })
    }

    /// Mover GUID, distinct from nested transport GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }

    /// Raw acknowledgement counter.
    #[must_use]
    pub const fn counter(&self) -> u32 {
        self.counter
    }

    /// Borrows validated movement state.
    #[must_use]
    pub const fn info(&self) -> &MovementInfo {
        &self.info
    }

    /// Lossless pitch-rate word, including signed zero and non-finite values.
    pub const fn rate(&self) -> F32Bits {
        self.rate
    }

    /// Decodes exactly one body, without changing input or caller state.
    /// # Errors
    /// Returns typed GUID, nested movement, truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, MovementControlError> {
        let mut reader = Reader::new(input);
        let guid = Guid::read_packed(&mut reader)?;
        let counter = reader.read_u32_le()?;
        let info =
            MovementInfo::read(&mut reader).map_err(|source| MovementControlError::Movement {
                opcode: Self::OPCODE,
                source,
            })?;
        let rate = F32Bits::from_bits(reader.read_u32_le()?);
        reader.finish()?;
        Ok(Self {
            guid,
            counter,
            info,
            rate,
        })
    }

    /// Exact canonical body length, excluding opcode/header.
    /// # Errors
    /// Returns checked length overflow.
    pub fn encoded_body_len(&self) -> Result<usize, MovementControlError> {
        Ok(self
            .guid
            .encoded_packed_len()
            .checked_add(8)
            .and_then(|prefix| prefix.checked_add(self.info.encoded_len()))
            .ok_or(WriteError::LengthOverflow {
                field: "pitch-rate acknowledgement",
            })?)
    }

    /// Encodes into privately reserved owned output; failure exposes no prefix.
    /// # Errors
    /// Returns typed capacity, GUID or nested movement writing failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, MovementControlError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.guid.write_packed(&mut writer)?;
        writer.write_u32_le(self.counter)?;
        self.info
            .write(&mut writer)
            .map_err(|source| MovementControlError::Movement {
                opcode: Self::OPCODE,
                source,
            })?;
        writer.write_u32_le(self.rate.bits())?;
        Ok(writer.finish())
    }
}
