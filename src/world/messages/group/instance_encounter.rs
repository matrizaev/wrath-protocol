//! Instance encounter-frame server notifications.

use super::GroupError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Native build-12340 body for `SMSG_UPDATE_INSTANCE_ENCOUNTER_UNIT`.
///
/// Native handler dispatch is by raw u32 frame tag. Its type-1/type-2 branches
/// differ from pinned `wow_messages`, `wowdecomp`, and `AzerothCore` layouts; payload
/// fields here follow original-client reads without assigning disputed meaning.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub enum SmsgUpdateInstanceEncounterUnit {
    /// Frame 0: mask-packed GUID followed by one raw byte.
    Engage {
        /// Packed object GUID read by native handler.
        guid: Guid,
        /// Raw byte following packed GUID.
        parameter: u8,
    },
    /// Frame 1: one raw byte, with no GUID read by native handler.
    Disengage {
        /// Raw byte read by native handler.
        parameter: u8,
    },
    /// Frame 2: two raw bytes; native reads both but only processes tag 5.
    UpdatePriority {
        /// First raw byte consumed by native handler.
        first: u8,
        /// Second raw byte consumed by native handler.
        second: u8,
    },
    /// Frame 3: one raw byte.
    AddTimer {
        /// Raw byte read by native handler.
        parameter: u8,
    },
    /// Frame 4: one raw byte.
    EnableObjective {
        /// Raw byte read by native handler.
        parameter: u8,
    },
    /// Frame 5: two raw bytes.
    UpdateObjective {
        /// First raw byte read by native handler.
        first: u8,
        /// Second raw byte read by native handler.
        second: u8,
    },
    /// Frame 6: one raw byte.
    DisableObjective {
        /// Raw byte read by native handler.
        parameter: u8,
    },
    /// Frame 7: no fields.
    RefreshFrames,
}

impl SmsgUpdateInstanceEncounterUnit {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0214;

    /// Returns native u32 frame selector.
    #[must_use]
    pub const fn frame(self) -> u32 {
        match self {
            Self::Engage { .. } => 0,
            Self::Disengage { .. } => 1,
            Self::UpdatePriority { .. } => 2,
            Self::AddTimer { .. } => 3,
            Self::EnableObjective { .. } => 4,
            Self::UpdateObjective { .. } => 5,
            Self::DisableObjective { .. } => 6,
            Self::RefreshFrames => 7,
        }
    }

    /// Decodes exactly one native-known frame body.
    ///
    /// # Errors
    /// Returns truncation, trailing-byte, or unsupported-frame errors. Native
    /// dispatch does not read payload for selectors above 7, so their body
    /// contract remains unknown and those selectors are explicitly rejected.
    pub fn decode_body(input: &[u8]) -> Result<Self, GroupError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, GroupError> {
        let frame = reader.read_u32_le()?;
        Ok(match frame {
            0 => Self::Engage {
                guid: Guid::read_packed(reader)?,
                parameter: reader.read_u8()?,
            },
            1 => Self::Disengage {
                parameter: reader.read_u8()?,
            },
            2 => Self::UpdatePriority {
                first: reader.read_u8()?,
                second: reader.read_u8()?,
            },
            3 => Self::AddTimer {
                parameter: reader.read_u8()?,
            },
            4 => Self::EnableObjective {
                parameter: reader.read_u8()?,
            },
            5 => Self::UpdateObjective {
                first: reader.read_u8()?,
                second: reader.read_u8()?,
            },
            6 => Self::DisableObjective {
                parameter: reader.read_u8()?,
            },
            7 => Self::RefreshFrames,
            value => return Err(GroupError::UnsupportedEncounterFrame { value }),
        })
    }

    /// Returns exact body length for this frame.
    #[must_use]
    pub fn encoded_body_len(self) -> usize {
        match self {
            Self::Engage { guid, .. } => 5_usize.saturating_add(guid.encoded_packed_len()),
            Self::Disengage { .. }
            | Self::AddTimer { .. }
            | Self::EnableObjective { .. }
            | Self::DisableObjective { .. } => 5,
            Self::UpdatePriority { .. } | Self::UpdateObjective { .. } => 6,
            Self::RefreshFrames => 4,
        }
    }

    /// Encodes native frame selector and fields.
    ///
    /// # Errors
    /// Returns an output allocation or write error without exposing partial
    /// output.
    pub fn encode_body(self) -> Result<Vec<u8>, GroupError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u32_le(self.frame())?;
        match self {
            Self::Engage { guid, parameter } => {
                guid.write_packed(&mut writer)?;
                writer.write_u8(parameter)?;
            }
            Self::Disengage { parameter }
            | Self::AddTimer { parameter }
            | Self::EnableObjective { parameter }
            | Self::DisableObjective { parameter } => writer.write_u8(parameter)?,
            Self::UpdatePriority { first, second } | Self::UpdateObjective { first, second } => {
                writer.write_u8(first)?;
                writer.write_u8(second)?;
            }
            Self::RefreshFrames => {}
        }
        Ok(writer.finish())
    }
}
