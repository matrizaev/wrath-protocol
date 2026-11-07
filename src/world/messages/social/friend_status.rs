use super::SocialError;
use super::wire::{add_length, read_cstring};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{Guid, WireCString};

/// Payload selected by a raw `SMSG_FRIEND_STATUS` status octet.
///
/// Native build-12340 branches on values 2, 6, 7, 26, and 27. All other status
/// values consume only the common status/GUID prefix; unknown codes remain
/// available through [`SmsgFriendStatus::status`].
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub enum FriendStatusPayload {
    /// No status-specific bytes.
    None,
    /// Status 2: state byte and area/level/class u32 values.
    Online {
        /// Raw friend-state byte.
        flags: u8,
        /// Raw area/zone identifier.
        area: u32,
        /// Raw level field.
        level: u32,
        /// Raw class field.
        class: u32,
    },
    /// Status 6: note followed by state byte and area/level/class u32 values.
    AddedOnline {
        /// Raw contact-note bytes.
        note: WireCString,
        /// Raw friend-state byte.
        flags: u8,
        /// Raw area/zone identifier.
        area: u32,
        /// Raw level field.
        level: u32,
        /// Raw class field.
        class: u32,
    },
    /// Status 7: contact note only.
    AddedOffline {
        /// Raw contact-note bytes.
        note: WireCString,
    },
    /// Status 26: updated friend-state byte.
    UpdatedFlags {
        /// Raw friend-state byte.
        flags: u8,
    },
    /// Status 27: updated area/zone u32.
    UpdatedArea {
        /// Raw area/zone identifier.
        area: u32,
    },
}

/// Server friend/ignore/mute result (`SMSG_FRIEND_STATUS`, opcode `0x0068`).
///
/// The status octet is retained raw. The private fields and checked constructor
/// keep status-selected payload layout coherent.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgFriendStatus {
    status: u8,
    guid: Guid,
    payload: FriendStatusPayload,
}

impl SmsgFriendStatus {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0068;

    /// Constructs a status result only when code and payload branch agree.
    ///
    /// # Errors
    /// Returns [`SocialError::InvalidFriendStatusPayload`] when status and payload disagree.
    pub fn new(status: u8, guid: Guid, payload: FriendStatusPayload) -> Result<Self, SocialError> {
        let matches = match (status, &payload) {
            (2, FriendStatusPayload::Online { .. })
            | (6, FriendStatusPayload::AddedOnline { .. })
            | (7, FriendStatusPayload::AddedOffline { .. })
            | (26, FriendStatusPayload::UpdatedFlags { .. })
            | (27, FriendStatusPayload::UpdatedArea { .. }) => true,
            (2 | 6 | 7 | 26 | 27, _) => false,
            (_, FriendStatusPayload::None) => true,
            _ => false,
        };
        if !matches {
            return Err(SocialError::InvalidFriendStatusPayload { status });
        }
        Ok(Self {
            status,
            guid,
            payload,
        })
    }

    /// Returns raw result/status octet.
    #[must_use]
    pub const fn status(&self) -> u8 {
        self.status
    }

    /// Returns the full 64-bit player GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }

    /// Borrows conditional payload.
    #[must_use]
    pub const fn payload(&self) -> &FriendStatusPayload {
        &self.payload
    }

    /// Decodes status, full GUID, and native status-selected payload.
    ///
    /// # Errors
    /// Returns typed errors for truncation, invalid payloads, or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, SocialError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, SocialError> {
        let status = reader.read_u8()?;
        let guid = Guid::new(reader.read_u64_le()?);
        let payload = match status {
            2 => FriendStatusPayload::Online {
                flags: reader.read_u8()?,
                area: reader.read_u32_le()?,
                level: reader.read_u32_le()?,
                class: reader.read_u32_le()?,
            },
            6 => FriendStatusPayload::AddedOnline {
                note: read_cstring(reader)?,
                flags: reader.read_u8()?,
                area: reader.read_u32_le()?,
                level: reader.read_u32_le()?,
                class: reader.read_u32_le()?,
            },
            7 => FriendStatusPayload::AddedOffline {
                note: read_cstring(reader)?,
            },
            26 => FriendStatusPayload::UpdatedFlags {
                flags: reader.read_u8()?,
            },
            27 => FriendStatusPayload::UpdatedArea {
                area: reader.read_u32_le()?,
            },
            _ => FriendStatusPayload::None,
        };
        Self::new(status, guid, payload)
    }

    /// Returns checked body length for the selected status payload.
    ///
    /// # Errors
    /// Returns string-length or checked arithmetic errors.
    pub fn encoded_body_len(&self) -> Result<usize, SocialError> {
        let mut length = 9;
        match &self.payload {
            FriendStatusPayload::None => {}
            FriendStatusPayload::Online { .. } => {
                length = add_length(length, 13, "SMSG_FRIEND_STATUS online payload")?;
            }
            FriendStatusPayload::AddedOnline { note, .. } => {
                length = add_length(
                    length,
                    note.encoded_nul_len()?,
                    "SMSG_FRIEND_STATUS added-online note",
                )?;
                length = add_length(length, 13, "SMSG_FRIEND_STATUS added-online fields")?;
            }
            FriendStatusPayload::AddedOffline { note } => {
                length = add_length(
                    length,
                    note.encoded_nul_len()?,
                    "SMSG_FRIEND_STATUS added-offline note",
                )?;
            }
            FriendStatusPayload::UpdatedFlags { .. } => {
                length = add_length(length, 1, "SMSG_FRIEND_STATUS updated flags")?;
            }
            FriendStatusPayload::UpdatedArea { .. } => {
                length = add_length(length, 4, "SMSG_FRIEND_STATUS updated area")?;
            }
        }
        Ok(length)
    }

    /// Encodes common status/GUID fields and the status-selected payload.
    ///
    /// # Errors
    /// Returns typed write, string, or checked-length errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, SocialError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u8(self.status)?;
        writer.write_u64_le(self.guid.value())?;
        match &self.payload {
            FriendStatusPayload::None => {}
            FriendStatusPayload::Online {
                flags,
                area,
                level,
                class,
            } => {
                writer.write_u8(*flags)?;
                writer.write_u32_le(*area)?;
                writer.write_u32_le(*level)?;
                writer.write_u32_le(*class)?;
            }
            FriendStatusPayload::AddedOnline {
                note,
                flags,
                area,
                level,
                class,
            } => {
                note.write_terminated(&mut writer)?;
                writer.write_u8(*flags)?;
                writer.write_u32_le(*area)?;
                writer.write_u32_le(*level)?;
                writer.write_u32_le(*class)?;
            }
            FriendStatusPayload::AddedOffline { note } => {
                note.write_terminated(&mut writer)?;
            }
            FriendStatusPayload::UpdatedFlags { flags } => {
                writer.write_u8(*flags)?;
            }
            FriendStatusPayload::UpdatedArea { area } => {
                writer.write_u32_le(*area)?;
            }
        }
        Ok(writer.finish())
    }
}
