use std::fmt::{self, Debug, Formatter};

use super::SocialError;
use super::wire::{add_length, checked_count, read_cstring, reserve, wire_count};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{Guid, WireCString};

/// Client request for contact-list data (`CMSG_CONTACT_LIST`, opcode `0x0066`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgContactList {
    /// Raw list-selection bitmask; unknown bits are retained.
    pub flags: u32,
}

impl CmsgContactList {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0066;

    /// Decodes exactly one little-endian u32 bitmask.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, SocialError> {
        let mut reader = Reader::new(input);
        let message = Self {
            flags: reader.read_u32_le()?,
        };
        reader.finish()?;
        Ok(message)
    }

    /// Exact fixed body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        4
    }

    /// Encodes the raw list-selection bitmask.
    ///
    /// # Errors
    /// Returns output-allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, SocialError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u32_le(self.flags)?;
        Ok(writer.finish())
    }
}

/// Online details selected by a nonzero friend status in `SMSG_CONTACT_LIST`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct ContactFriendDetails {
    /// Raw area/zone identifier.
    pub area: u32,
    /// Raw level field.
    pub level: u32,
    /// Raw class field.
    pub class: u32,
}

/// Friend-specific state within one contact relation.
///
/// Native client selects the three u32 detail fields for every nonzero status,
/// not only status value 1.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct ContactFriendState {
    status: u8,
    details: Option<ContactFriendDetails>,
}

impl ContactFriendState {
    /// Constructs friend state with native zero/nonzero conditional layout.
    ///
    /// # Errors
    /// Returns [`SocialError::InvalidFriendState`] when status and details disagree.
    pub fn new(status: u8, details: Option<ContactFriendDetails>) -> Result<Self, SocialError> {
        if (status == 0) != details.is_none() {
            return Err(SocialError::InvalidFriendState { status });
        }
        Ok(Self { status, details })
    }

    /// Returns raw status octet.
    #[must_use]
    pub const fn status(self) -> u8 {
        self.status
    }

    /// Returns the conditional raw detail fields, if status is nonzero.
    #[must_use]
    pub const fn details(self) -> Option<ContactFriendDetails> {
        self.details
    }
}

/// One contact entry in `SMSG_CONTACT_LIST`.
///
/// Relation flags remain a raw u32 bitmask. Friend status data exists exactly
/// when bit 0 is set; all other bits are preserved without interpretation.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct ContactRelation {
    guid: Guid,
    relation_flags: u32,
    note: WireCString,
    friend_state: Option<ContactFriendState>,
}

impl ContactRelation {
    /// Constructs an entry after checking its friend-bit-selected fields.
    ///
    /// # Errors
    /// Returns [`SocialError::InvalidContactRelation`] when friend-bit and friend-state presence disagree.
    pub fn new(
        guid: Guid,
        relation_flags: u32,
        note: WireCString,
        friend_state: Option<ContactFriendState>,
    ) -> Result<Self, SocialError> {
        if ((relation_flags & 0x1) != 0) != friend_state.is_some() {
            return Err(SocialError::InvalidContactRelation {
                flags: relation_flags,
            });
        }
        Ok(Self {
            guid,
            relation_flags,
            note,
            friend_state,
        })
    }

    /// Returns the full 64-bit player GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }

    /// Returns raw relation flags, including unknown bits.
    #[must_use]
    pub const fn relation_flags(&self) -> u32 {
        self.relation_flags
    }

    /// Borrows note bytes, excluding the wire terminator.
    #[must_use]
    pub const fn note(&self) -> &WireCString {
        &self.note
    }

    /// Returns friend-specific fields selected by relation bit 0.
    #[must_use]
    pub const fn friend_state(&self) -> Option<ContactFriendState> {
        self.friend_state
    }
}

/// Server contact-list update (`SMSG_CONTACT_LIST`, opcode `0x0067`).
///
/// Native client optionally consumes one 16-byte encrypted-module key when
/// bytes remain after all counted relations. Exact 16-byte extension is
/// modeled here; any other remainder is rejected by complete-body decoding.
#[derive(Clone, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgContactList {
    /// Raw list-selection bitmask; unknown bits are retained.
    pub list_flags: u32,
    /// Contact entries in wire order.
    pub entries: Vec<ContactRelation>,
    /// Optional native 16-byte post-list key, redacted from debug output.
    module_key: Option<[u8; 16]>,
}

impl Debug for SmsgContactList {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("SmsgContactList")
            .field("list_flags", &self.list_flags)
            .field("entries", &self.entries)
            .field("module_key_present", &self.module_key.is_some())
            .finish()
    }
}

impl SmsgContactList {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0067;

    /// Constructs a contact-list update after checking count width.
    ///
    /// # Errors
    /// Returns a count-width error when entry count cannot fit the wire u32.
    pub fn new(
        list_flags: u32,
        entries: Vec<ContactRelation>,
        module_key: Option<[u8; 16]>,
    ) -> Result<Self, SocialError> {
        wire_count(entries.len(), "SMSG_CONTACT_LIST entry count")?;
        Ok(Self {
            list_flags,
            entries,
            module_key,
        })
    }

    /// Returns whether native 16-byte post-list key is present.
    #[must_use]
    pub const fn has_module_key(&self) -> bool {
        self.module_key.is_some()
    }

    /// Decodes flags, counted variable entries, and optional exact 16-byte key.
    ///
    /// # Errors
    /// Returns typed errors for truncation, invalid conditional fields, allocation failure, or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, SocialError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, SocialError> {
        let list_flags = reader.read_u32_le()?;
        let raw_entry_count = reader.read_u32_le()?;
        let entry_count =
            checked_count(reader, raw_entry_count, 13, "SMSG_CONTACT_LIST entry count")?;
        let mut entries = Vec::new();
        reserve(&mut entries, entry_count)?;

        for _ in 0..entry_count {
            let guid = Guid::new(reader.read_u64_le()?);
            let relation_flags = reader.read_u32_le()?;
            let note = read_cstring(reader)?;
            let friend_state = if relation_flags & 0x1 != 0 {
                let status = reader.read_u8()?;
                let details = if status == 0 {
                    None
                } else {
                    Some(ContactFriendDetails {
                        area: reader.read_u32_le()?,
                        level: reader.read_u32_le()?,
                        class: reader.read_u32_le()?,
                    })
                };
                Some(ContactFriendState::new(status, details)?)
            } else {
                None
            };
            entries.push(ContactRelation::new(
                guid,
                relation_flags,
                note,
                friend_state,
            )?);
        }

        let module_key = if reader.remaining()? == 0 {
            None
        } else {
            Some(reader.read_array::<16>()?)
        };
        Self::new(list_flags, entries, module_key)
    }

    /// Returns checked body length including entry fields and optional key.
    ///
    /// # Errors
    /// Returns count-width, string-length, or checked arithmetic errors.
    pub fn encoded_body_len(&self) -> Result<usize, SocialError> {
        wire_count(self.entries.len(), "SMSG_CONTACT_LIST entry count")?;
        let mut length = 8;
        for entry in &self.entries {
            length = add_length(length, 12, "SMSG_CONTACT_LIST GUID and flags")?;
            length = add_length(
                length,
                entry.note.encoded_nul_len()?,
                "SMSG_CONTACT_LIST note",
            )?;
            if let Some(friend_state) = entry.friend_state {
                length = add_length(length, 1, "SMSG_CONTACT_LIST friend status")?;
                if friend_state.status != 0 {
                    length = add_length(length, 12, "SMSG_CONTACT_LIST friend details")?;
                }
            }
        }
        if self.module_key.is_some() {
            length = add_length(length, 16, "SMSG_CONTACT_LIST module key")?;
        }
        Ok(length)
    }

    /// Encodes list flags, entry count, conditional relation fields, and optional key.
    ///
    /// # Errors
    /// Returns typed write, string, count-width, or checked-length errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, SocialError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.list_flags)?;
        writer.write_u32_le(wire_count(
            self.entries.len(),
            "SMSG_CONTACT_LIST entry count",
        )?)?;
        for entry in &self.entries {
            writer.write_u64_le(entry.guid.value())?;
            writer.write_u32_le(entry.relation_flags)?;
            entry.note.write_terminated(&mut writer)?;
            if let Some(friend_state) = entry.friend_state {
                writer.write_u8(friend_state.status)?;
                if let Some(details) = friend_state.details {
                    writer.write_u32_le(details.area)?;
                    writer.write_u32_le(details.level)?;
                    writer.write_u32_le(details.class)?;
                }
            }
        }
        if let Some(module_key) = self.module_key {
            writer.write_bytes(&module_key)?;
        }
        Ok(writer.finish())
    }
}
