//! `SMSG_NOTIFY_DANCE` (S→C, opcode `0x044A`).

use super::DanceMinigameError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::WireCString;

/// Branch selected by notification flag bit 3.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub enum DanceNotification {
    /// Error form carries one raw error word.
    Error {
        /// Raw server error word.
        error: u32,
    },
    /// Normal form carries dance ID, raw NUL string, and unknown word.
    Dance {
        /// Raw dance identifier.
        dance_id: u32,
        /// Owned raw name bytes, excluding NUL.
        name: WireCString,
        /// Trailing raw unknown word.
        unknown: u32,
    },
}

/// Dance notification retaining raw flags and its selected branch.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgNotifyDance {
    flags: u32,
    notification: DanceNotification,
}

impl SmsgNotifyDance {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x044A;

    /// Constructs notification after checking bit-3/branch coupling.
    ///
    /// # Errors
    /// Returns `NotificationBranchMismatch` when flags and branch disagree.
    pub fn try_new(
        flags: u32,
        notification: DanceNotification,
    ) -> Result<Self, DanceMinigameError> {
        validate_branch(flags, &notification)?;
        Ok(Self {
            flags,
            notification,
        })
    }

    /// Returns raw flags, including unknown bits.
    #[must_use]
    pub const fn flags(&self) -> u32 {
        self.flags
    }
    /// Borrows selected branch fields.
    #[must_use]
    pub const fn notification(&self) -> &DanceNotification {
        &self.notification
    }

    /// Decodes raw flags and selected notification fields.
    ///
    /// # Errors
    /// Returns a typed read/primitive error for malformed or incomplete input.
    pub fn decode_body(input: &[u8]) -> Result<Self, DanceMinigameError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, DanceMinigameError> {
        let flags = reader.read_u32_le()?;
        let notification = if flags & 8 != 0 {
            DanceNotification::Error {
                error: reader.read_u32_le()?,
            }
        } else {
            let dance_id = reader.read_u32_le()?;
            let name = WireCString::read_from_reader_with_minimum_remaining(reader, 4)?;
            let unknown = reader.read_u32_le()?;
            DanceNotification::Dance {
                dance_id,
                name,
                unknown,
            }
        };
        Self::try_new(flags, notification)
    }

    /// Returns exact selected-branch body length.
    ///
    /// # Errors
    /// Returns a branch-mismatch or checked-length error.
    pub fn encoded_body_len(&self) -> Result<usize, DanceMinigameError> {
        validate_branch(self.flags, &self.notification)?;
        match &self.notification {
            DanceNotification::Error { .. } => Ok(8),
            DanceNotification::Dance { name, .. } => 12_usize
                .checked_add(name.encoded_nul_len()?)
                .ok_or(DanceMinigameError::LengthOverflow {
                    field: "dance notification",
                }),
        }
    }

    /// Encodes flags and exactly the selected branch's fields.
    ///
    /// # Errors
    /// Returns a typed validation, length, allocation, or writer error.
    pub fn encode_body(&self) -> Result<Vec<u8>, DanceMinigameError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.flags)?;
        match &self.notification {
            DanceNotification::Error { error } => writer.write_u32_le(*error)?,
            DanceNotification::Dance {
                dance_id,
                name,
                unknown,
            } => {
                writer.write_u32_le(*dance_id)?;
                name.write_terminated(&mut writer)?;
                writer.write_u32_le(*unknown)?;
            }
        }
        Ok(writer.finish())
    }
}

fn validate_branch(flags: u32, notification: &DanceNotification) -> Result<(), DanceMinigameError> {
    let required = flags & 8 != 0;
    let dance_branch = matches!(notification, DanceNotification::Dance { .. });
    if required == dance_branch {
        return Err(DanceMinigameError::NotificationBranchMismatch {
            flags,
            required,
            dance_branch,
        });
    }
    Ok(())
}
