use super::SocialError;
use super::wire::{add_length, read_cstring};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{Guid, WireCString};

/// Client request to add a friend (`CMSG_ADD_FRIEND`, opcode `0x0069`).
///
/// Body is player-name `CString` followed by note `CString`. Both fields preserve
/// raw bytes and exclude their wire NUL terminators in memory.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgAddFriend {
    /// Raw player-name bytes.
    pub name: WireCString,
    /// Raw contact-note bytes.
    pub note: WireCString,
}

impl CmsgAddFriend {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0069;

    /// Decodes exactly two consecutive NUL-terminated strings.
    ///
    /// # Errors
    /// Returns typed errors for truncation, allocation failure, or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, SocialError> {
        let mut reader = Reader::new(input);
        let message = Self {
            name: read_cstring(&mut reader)?,
            note: read_cstring(&mut reader)?,
        };
        reader.finish()?;
        Ok(message)
    }

    /// Returns checked body length including both NUL terminators.
    ///
    /// # Errors
    /// Returns string-length or checked arithmetic errors.
    pub fn encoded_body_len(&self) -> Result<usize, SocialError> {
        let name_length = self.name.encoded_nul_len()?;
        add_length(name_length, self.note.encoded_nul_len()?, "CMSG_ADD_FRIEND")
    }

    /// Encodes name then note into a fallibly reserved buffer.
    ///
    /// # Errors
    /// Returns typed write, string, allocation, or checked-length errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, SocialError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.name.write_terminated(&mut writer)?;
        self.note.write_terminated(&mut writer)?;
        Ok(writer.finish())
    }
}

/// Client request to remove a friend (`CMSG_DEL_FRIEND`, opcode `0x006A`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgDelFriend {
    /// Full 64-bit player GUID.
    pub guid: Guid,
}

impl CmsgDelFriend {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x006A;

    /// Decodes exactly one full little-endian GUID.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, SocialError> {
        let mut reader = Reader::new(input);
        let message = Self {
            guid: Guid::new(reader.read_u64_le()?),
        };
        reader.finish()?;
        Ok(message)
    }

    /// Exact fixed body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        8
    }

    /// Encodes one full little-endian GUID.
    ///
    /// # Errors
    /// Returns output-allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, SocialError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u64_le(self.guid.value())?;
        Ok(writer.finish())
    }
}

/// Client request to change a contact note (`CMSG_SET_CONTACT_NOTES`, opcode `0x006B`).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgSetContactNotes {
    /// Full 64-bit player GUID.
    pub guid: Guid,
    /// Raw note bytes.
    pub note: WireCString,
}

impl CmsgSetContactNotes {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x006B;

    /// Decodes GUID followed by one NUL-terminated note.
    ///
    /// # Errors
    /// Returns typed errors for truncation, allocation failure, or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, SocialError> {
        let mut reader = Reader::new(input);
        let message = Self {
            guid: Guid::new(reader.read_u64_le()?),
            note: read_cstring(&mut reader)?,
        };
        reader.finish()?;
        Ok(message)
    }

    /// Returns checked body length including note terminator.
    ///
    /// # Errors
    /// Returns string-length or checked arithmetic errors.
    pub fn encoded_body_len(&self) -> Result<usize, SocialError> {
        add_length(8, self.note.encoded_nul_len()?, "CMSG_SET_CONTACT_NOTES")
    }

    /// Encodes GUID followed by note into a fallibly reserved buffer.
    ///
    /// # Errors
    /// Returns typed write, string, allocation, or checked-length errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, SocialError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.guid.value())?;
        self.note.write_terminated(&mut writer)?;
        Ok(writer.finish())
    }
}

/// Client request to add an ignored character (`CMSG_ADD_IGNORE`, opcode `0x006C`).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgAddIgnore {
    /// Raw character-name bytes.
    pub name: WireCString,
}

impl CmsgAddIgnore {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x006C;

    /// Decodes exactly one NUL-terminated character name.
    ///
    /// # Errors
    /// Returns typed errors for truncation, allocation failure, or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, SocialError> {
        let mut reader = Reader::new(input);
        let message = Self {
            name: read_cstring(&mut reader)?,
        };
        reader.finish()?;
        Ok(message)
    }

    /// Returns checked body length including name terminator.
    ///
    /// # Errors
    /// Returns string-length or checked arithmetic errors.
    pub fn encoded_body_len(&self) -> Result<usize, SocialError> {
        Ok(self.name.encoded_nul_len()?)
    }

    /// Encodes one NUL-terminated name into a fallibly reserved buffer.
    ///
    /// # Errors
    /// Returns typed write, string, allocation, or checked-length errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, SocialError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.name.write_terminated(&mut writer)?;
        Ok(writer.finish())
    }
}

/// Client request to remove an ignored character (`CMSG_DEL_IGNORE`, opcode `0x006D`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgDelIgnore {
    /// Full 64-bit player GUID.
    pub guid: Guid,
}

impl CmsgDelIgnore {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x006D;

    /// Decodes exactly one full little-endian GUID.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, SocialError> {
        let mut reader = Reader::new(input);
        let message = Self {
            guid: Guid::new(reader.read_u64_le()?),
        };
        reader.finish()?;
        Ok(message)
    }

    /// Exact fixed body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        8
    }

    /// Encodes one full little-endian GUID.
    ///
    /// # Errors
    /// Returns output-allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, SocialError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u64_le(self.guid.value())?;
        Ok(writer.finish())
    }
}
