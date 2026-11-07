use super::SocialError;
use super::wire::{add_length, read_cstring};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{Guid, WireCString};

/// Client played-time request (`CMSG_PLAYED_TIME`, opcode `0x01CC`).
///
/// Native client emits 0 for a silent request and 1 for a UI request. The raw
/// u8 is retained because native receiver semantics treat any nonzero as true.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgPlayedTime {
    /// Raw UI-trigger octet.
    pub trigger_script_event: u8,
}

impl CmsgPlayedTime {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x01CC;

    /// Decodes exactly one raw octet.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, SocialError> {
        let mut reader = Reader::new(input);
        let message = Self {
            trigger_script_event: reader.read_u8()?,
        };
        reader.finish()?;
        Ok(message)
    }

    /// Exact fixed body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        1
    }

    /// Encodes the raw trigger octet.
    ///
    /// # Errors
    /// Returns output-allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, SocialError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u8(self.trigger_script_event)?;
        Ok(writer.finish())
    }
}

/// Server played-time response (`SMSG_PLAYED_TIME`, opcode `0x01CD`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgPlayedTime {
    /// Total played seconds.
    pub total_time: u32,
    /// Played seconds at current level.
    pub level_time: u32,
    /// Raw request-trigger octet echoed to native client.
    pub trigger_script_event: u8,
}

impl SmsgPlayedTime {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x01CD;

    /// Decodes two u32 times followed by a raw u8 trigger value.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, SocialError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, SocialError> {
        Ok(Self {
            total_time: reader.read_u32_le()?,
            level_time: reader.read_u32_le()?,
            trigger_script_event: reader.read_u8()?,
        })
    }

    /// Exact fixed body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        9
    }

    /// Encodes two little-endian u32 values and one raw octet.
    ///
    /// # Errors
    /// Returns output-allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, SocialError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u32_le(self.total_time)?;
        writer.write_u32_le(self.level_time)?;
        writer.write_u8(self.trigger_script_event)?;
        Ok(writer.finish())
    }
}

/// Client title selection (`CMSG_SET_TITLE`, opcode `0x0374`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgSetTitle {
    /// Raw title selector bits; native sender transmits a full u32.
    pub title: u32,
}

impl CmsgSetTitle {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0374;

    /// Decodes exactly one little-endian u32 selector.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, SocialError> {
        let mut reader = Reader::new(input);
        let message = Self {
            title: reader.read_u32_le()?,
        };
        reader.finish()?;
        Ok(message)
    }

    /// Exact fixed body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        4
    }

    /// Encodes the raw u32 selector.
    ///
    /// # Errors
    /// Returns output-allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, SocialError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u32_le(self.title)?;
        Ok(writer.finish())
    }
}

/// Server title earned/lost notification (`SMSG_TITLE_EARNED`, opcode `0x0373`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgTitleEarned {
    /// Raw title identifier.
    pub title: u32,
    /// Raw status field: native output uses 1 for earned and 0 for lost.
    pub status: u32,
}

impl SmsgTitleEarned {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0373;

    /// Decodes title and raw status as two little-endian u32 values.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, SocialError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, SocialError> {
        Ok(Self {
            title: reader.read_u32_le()?,
            status: reader.read_u32_le()?,
        })
    }

    /// Exact fixed body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        8
    }

    /// Encodes title and raw status words.
    ///
    /// # Errors
    /// Returns output-allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, SocialError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u32_le(self.title)?;
        writer.write_u32_le(self.status)?;
        Ok(writer.finish())
    }
}

/// Threshold crossing notification (`SMSG_CROSSED_INEBRIATION_THRESHOLD`, opcode `0x03C1`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgCrossedInebriationThreshold {
    /// Full 64-bit player GUID.
    pub guid: Guid,
    /// Raw threshold/state field.
    pub threshold: u32,
    /// Raw item identifier.
    pub item_id: u32,
}

impl SmsgCrossedInebriationThreshold {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x03C1;

    /// Decodes full GUID followed by threshold and item u32 values.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, SocialError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, SocialError> {
        Ok(Self {
            guid: Guid::new(reader.read_u64_le()?),
            threshold: reader.read_u32_le()?,
            item_id: reader.read_u32_le()?,
        })
    }

    /// Exact fixed body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        16
    }

    /// Encodes GUID, threshold, and item identifier.
    ///
    /// # Errors
    /// Returns output-allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, SocialError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u64_le(self.guid.value())?;
        writer.write_u32_le(self.threshold)?;
        writer.write_u32_le(self.item_id)?;
        Ok(writer.finish())
    }
}

/// Raw feature-system values (`SMSG_FEATURE_SYSTEM_STATUS`, opcode `0x03C9`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgFeatureSystemStatus {
    /// Raw complaint-system status octet.
    pub complaint_status: u8,
    /// Raw voice-chat-enabled octet.
    pub voice_chat_status: u8,
}

impl SmsgFeatureSystemStatus {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x03C9;

    /// Decodes exactly two raw status octets.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, SocialError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, SocialError> {
        Ok(Self {
            complaint_status: reader.read_u8()?,
            voice_chat_status: reader.read_u8()?,
        })
    }

    /// Exact fixed body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        2
    }

    /// Encodes both raw status octets.
    ///
    /// # Errors
    /// Returns output-allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, SocialError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u8(self.complaint_status)?;
        writer.write_u8(self.voice_chat_status)?;
        Ok(writer.finish())
    }
}

/// Player cache invalidation (`SMSG_INVALIDATE_PLAYER`, opcode `0x031C`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgInvalidatePlayer {
    /// Full 64-bit player GUID.
    pub guid: Guid,
}

impl SmsgInvalidatePlayer {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x031C;

    /// Decodes exactly one full little-endian GUID.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, SocialError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, SocialError> {
        Ok(Self {
            guid: Guid::new(reader.read_u64_le()?),
        })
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

/// Client declined-name submission (`CMSG_SET_PLAYER_DECLINED_NAMES`, opcode `0x0419`).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgSetPlayerDeclinedNames {
    /// Full 64-bit character GUID.
    pub guid: Guid,
    /// Raw base character name.
    pub name: WireCString,
    /// Five raw declined-name forms in native order.
    pub declined_names: [WireCString; 5],
}

impl CmsgSetPlayerDeclinedNames {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0419;

    /// Decodes GUID, base name, then exactly five declined-name `CStrings`.
    ///
    /// # Errors
    /// Returns typed errors for truncation, allocation failure, or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, SocialError> {
        let mut reader = Reader::new(input);
        let guid = Guid::new(reader.read_u64_le()?);
        let name = read_cstring(&mut reader)?;
        let first = read_cstring(&mut reader)?;
        let second = read_cstring(&mut reader)?;
        let third = read_cstring(&mut reader)?;
        let fourth = read_cstring(&mut reader)?;
        let fifth = read_cstring(&mut reader)?;
        reader.finish()?;
        Ok(Self {
            guid,
            name,
            declined_names: [first, second, third, fourth, fifth],
        })
    }

    /// Returns checked body length including all six string terminators.
    ///
    /// # Errors
    /// Returns string-length or checked arithmetic errors.
    pub fn encoded_body_len(&self) -> Result<usize, SocialError> {
        let mut length = 8;
        length = add_length(length, self.name.encoded_nul_len()?, "declined base name")?;
        for declined_name in &self.declined_names {
            length = add_length(
                length,
                declined_name.encoded_nul_len()?,
                "declined name forms",
            )?;
        }
        Ok(length)
    }

    /// Encodes GUID, base name, and five declined-name `CStrings`.
    ///
    /// # Errors
    /// Returns typed write, string, or checked-length errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, SocialError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.guid.value())?;
        self.name.write_terminated(&mut writer)?;
        for declined_name in &self.declined_names {
            declined_name.write_terminated(&mut writer)?;
        }
        Ok(writer.finish())
    }
}

/// Declined-name result (`SMSG_SET_PLAYER_DECLINED_NAMES_RESULT`, opcode `0x041A`).
///
/// Native reads the GUID only when result is zero. Its error branch consumes the
/// result and returns without checking remaining body bytes. Pinned `AzerothCore`
/// always emits the GUID, including errors. This type preserves both the minimal
/// four-byte error form consumed by native and canonical 12-byte sender output;
/// accepting either exact body does not claim native EOF behavior.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgSetPlayerDeclinedNamesResult {
    result: u32,
    guid: Option<Guid>,
}

impl SmsgSetPlayerDeclinedNamesResult {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x041A;

    /// Constructs a result, requiring a GUID for success.
    ///
    /// Nonzero error results may omit GUID for the minimal four-byte form or
    /// retain it for the canonical 12-byte server output.
    ///
    /// # Errors
    /// Returns [`SocialError::MissingDeclinedNamesGuid`] for result zero without
    /// a GUID.
    pub fn new(result: u32, guid: Option<Guid>) -> Result<Self, SocialError> {
        if result == 0 && guid.is_none() {
            return Err(SocialError::MissingDeclinedNamesGuid { result });
        }
        Ok(Self { result, guid })
    }

    /// Returns the raw result u32.
    #[must_use]
    pub const fn result(&self) -> u32 {
        self.result
    }

    /// Returns the optional full character GUID.
    #[must_use]
    pub const fn guid(&self) -> Option<Guid> {
        self.guid
    }

    /// Decodes one exact body: result u32 followed by GUID when present.
    ///
    /// Success requires GUID. Errors accept either no remaining bytes or one
    /// full GUID, preserving the minimal native-consumed and canonical sender
    /// forms. This local body-length policy does not claim native EOF behavior.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, SocialError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, SocialError> {
        let result = reader.read_u32_le()?;
        let guid = if result == 0 || reader.remaining()? != 0 {
            Some(Guid::new(reader.read_u64_le()?))
        } else {
            None
        };
        Self::new(result, guid)
    }

    pub(crate) const fn result_uses_remaining_boundary(result: u32) -> bool {
        result != 0
    }

    pub(crate) const fn uses_remaining_boundary(&self) -> bool {
        Self::result_uses_remaining_boundary(self.result)
    }

    /// Exact body length: 12 bytes with GUID, otherwise 4 bytes.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        match self.guid {
            Some(_) => 12,
            None => 4,
        }
    }

    /// Encodes result followed by optional GUID.
    ///
    /// # Errors
    /// Returns output-allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, SocialError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u32_le(self.result)?;
        if let Some(guid) = self.guid {
            writer.write_u64_le(guid.value())?;
        }
        Ok(writer.finish())
    }
}
