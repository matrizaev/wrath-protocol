//! Petition, charter, and tabard message bodies.
//!
//! The codecs model build-12340 fields only. They do not apply guild/arena
//! eligibility, name, inventory, or emblem policy.

use std::collections::TryReserveError;

use super::GuildError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{Guid, WireCString};

const PETITION_SHOWLIST_ENTRY_LEN: usize = 24;
const MAX_PETITION_SHOWLIST_ENTRIES: usize = 10;
const PETITION_SIGNATURE_LEN: usize = 12;
const PETITION_FIXED_NUMERIC_LEN: usize = 62;
const PETITION_TITLE_WIRE_CAPACITY: usize = 256;
const PETITION_BODY_WIRE_CAPACITY: usize = 4096;
const PETITION_CHOICE_WIRE_CAPACITY: usize = 64;
const PETITION_CHOICE_TEXTS_REMAINING: [usize; 10] = [9, 8, 7, 6, 5, 4, 3, 2, 1, 0];
const MAX_U8_COUNT: usize = 255;

fn validate_petition_text_length(
    field: &'static str,
    actual: usize,
    maximum: usize,
) -> Result<(), GuildError> {
    if actual > maximum {
        return Err(GuildError::OutOfRange {
            field,
            actual,
            maximum,
        });
    }
    Ok(())
}

fn bounded_petition_text(
    field: &'static str,
    bytes: &[u8],
    maximum: usize,
) -> Result<WireCString, GuildError> {
    validate_petition_text_length(field, bytes.len(), maximum)?;
    Ok(WireCString::try_from_bytes(bytes)?)
}

/// Petition title bytes bounded by native 256-byte storage, including NUL.
#[derive(Clone, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct PetitionTitle(WireCString);

impl PetitionTitle {
    /// Maximum title content bytes; excludes required wire NUL.
    pub const MAX_CONTENT_LEN: usize = PETITION_TITLE_WIRE_CAPACITY - 1;

    /// Constructs title from raw bytes without UTF-8 conversion.
    ///
    /// # Errors
    /// Returns `GuildError::OutOfRange` above native capacity or a primitive
    /// error for interior NUL/allocation failure.
    pub fn try_from_bytes(bytes: &[u8]) -> Result<Self, GuildError> {
        bounded_petition_text("petition title", bytes, Self::MAX_CONTENT_LEN).map(Self)
    }

    /// Borrows title bytes, excluding the wire terminator.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        self.0.as_bytes()
    }
}

impl AsRef<[u8]> for PetitionTitle {
    fn as_ref(&self) -> &[u8] {
        self.as_bytes()
    }
}

impl TryFrom<WireCString> for PetitionTitle {
    type Error = GuildError;

    fn try_from(value: WireCString) -> Result<Self, Self::Error> {
        validate_petition_text_length(
            "petition title",
            value.as_bytes().len(),
            Self::MAX_CONTENT_LEN,
        )?;
        Ok(Self(value))
    }
}

/// Petition body bytes bounded by native 4096-byte storage, including NUL.
#[derive(Clone, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct PetitionBodyText(WireCString);

impl PetitionBodyText {
    /// Maximum body content bytes; excludes required wire NUL.
    pub const MAX_CONTENT_LEN: usize = PETITION_BODY_WIRE_CAPACITY - 1;

    /// Constructs body text from raw bytes without UTF-8 conversion.
    ///
    /// # Errors
    /// Returns `GuildError::OutOfRange` above native capacity or a primitive
    /// error for interior NUL/allocation failure.
    pub fn try_from_bytes(bytes: &[u8]) -> Result<Self, GuildError> {
        bounded_petition_text("petition body text", bytes, Self::MAX_CONTENT_LEN).map(Self)
    }

    /// Borrows body bytes, excluding the wire terminator.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        self.0.as_bytes()
    }
}

impl AsRef<[u8]> for PetitionBodyText {
    fn as_ref(&self) -> &[u8] {
        self.as_bytes()
    }
}

impl TryFrom<WireCString> for PetitionBodyText {
    type Error = GuildError;

    fn try_from(value: WireCString) -> Result<Self, Self::Error> {
        validate_petition_text_length(
            "petition body text",
            value.as_bytes().len(),
            Self::MAX_CONTENT_LEN,
        )?;
        Ok(Self(value))
    }
}

/// One petition choice bounded by native 64-byte storage, including NUL.
#[derive(Clone, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct PetitionChoiceText(WireCString);

impl PetitionChoiceText {
    /// Maximum choice content bytes; excludes required wire NUL.
    pub const MAX_CONTENT_LEN: usize = PETITION_CHOICE_WIRE_CAPACITY - 1;

    /// Constructs choice text from raw bytes without UTF-8 conversion.
    ///
    /// # Errors
    /// Returns `GuildError::OutOfRange` above native capacity or a primitive
    /// error for interior NUL/allocation failure.
    pub fn try_from_bytes(bytes: &[u8]) -> Result<Self, GuildError> {
        bounded_petition_text("petition choice text", bytes, Self::MAX_CONTENT_LEN).map(Self)
    }

    /// Borrows choice bytes, excluding the wire terminator.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        self.0.as_bytes()
    }
}

impl AsRef<[u8]> for PetitionChoiceText {
    fn as_ref(&self) -> &[u8] {
        self.as_bytes()
    }
}

impl TryFrom<WireCString> for PetitionChoiceText {
    type Error = GuildError;

    fn try_from(value: WireCString) -> Result<Self, Self::Error> {
        validate_petition_text_length(
            "petition choice text",
            value.as_bytes().len(),
            Self::MAX_CONTENT_LEN,
        )?;
        Ok(Self(value))
    }
}

/// One petition option in native `SMSG_PETITION_SHOWLIST` (`0x01BC`).
///
/// Entry wire layout is six little-endian `u32` words (24 bytes). Native client
/// names these index, item ID, display ID, cost, charter type, and required
/// signatures; unknown numeric values remain unmodified.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct PetitionShowlistEntry {
    /// Raw one-based option index.
    pub index: u32,
    /// Raw charter item entry.
    pub charter_entry: u32,
    /// Raw charter display ID.
    pub display_id: u32,
    /// Raw purchase cost word.
    pub cost: u32,
    /// Raw charter-type word.
    pub charter_type: u32,
    /// Raw required-signature count.
    pub required_signatures: u32,
}

/// One signer entry in native `SMSG_PETITION_SHOW_SIGNATURES` (`0x01BF`).
///
/// Entry wire layout is one full GUID followed by one raw little-endian `u32`
/// word (12 bytes).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct PetitionSignature {
    /// Full signer GUID.
    pub signer: Guid,
    /// Raw trailing word retained without interpretation.
    pub unknown: u32,
}

/// Lossless petition record shared by buy and query-response bodies.
///
/// Native `CGPetition::Pack` and `CGPetition::Unpack` serialize fields in this
/// order: ID, owner GUID, title/body C strings, seven `u32` fields, one `u16`
/// gender field, three `u32` fields, ten choice-text C strings, MUID, and
/// charter type. The native client reads title/body/choice strings into
/// 256/4096/64-byte buffers, including NUL;
/// the codec preserves raw bytes within those capacities. UTF-8 and gameplay
/// rules are outside this codec.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct PetitionRecord {
    /// Raw petition/cache ID.
    pub id: u32,
    /// Full charter-owner GUID.
    pub owner: Guid,
    /// Petition or guild title as raw bytes bounded to 255 content bytes.
    pub title: PetitionTitle,
    /// Petition body as raw bytes bounded to 4095 content bytes.
    pub body_text: PetitionBodyText,
    /// Raw minimum-signature word.
    pub minimum_signatures: u32,
    /// Raw maximum-signature word.
    pub maximum_signatures: u32,
    /// Raw native petition deadline word.
    pub deadline: u32,
    /// Raw native petition issue-date word.
    pub issue_date: u32,
    /// Raw allowed-guild ID word.
    pub allowed_guild_id: u32,
    /// Raw allowed-class mask.
    pub allowed_classes: u32,
    /// Raw allowed-race mask.
    pub allowed_races: u32,
    /// Raw allowed-gender word, encoded as `u16`.
    pub allowed_genders: u16,
    /// Raw allowed minimum level.
    pub allowed_min_level: u32,
    /// Raw allowed maximum level.
    pub allowed_max_level: u32,
    /// Raw native choice-count word; ten choice strings always follow.
    pub num_choices: u32,
    /// Exactly ten ordered NUL-terminated choice strings, each bounded to 63
    /// content bytes.
    pub choice_texts: [PetitionChoiceText; 10],
    /// Raw native MUID word.
    pub muid: u32,
    /// Raw charter-type word; unknown values are preserved.
    pub charter_type: u32,
}

impl PetitionRecord {
    fn read_from(reader: &mut Reader<'_>) -> Result<Self, GuildError> {
        let id = reader.read_u32_le()?;
        let owner = Guid::new(reader.read_u64_le()?);
        let title = PetitionTitle::try_from(
            WireCString::read_from_reader_with_wire_limit_and_minimum_remaining(
                reader,
                PETITION_TITLE_WIRE_CAPACITY,
                61,
            )?,
        )?;
        let body_text = PetitionBodyText::try_from(
            WireCString::read_from_reader_with_wire_limit_and_minimum_remaining(
                reader,
                PETITION_BODY_WIRE_CAPACITY,
                60,
            )?,
        )?;
        let minimum_signatures = reader.read_u32_le()?;
        let maximum_signatures = reader.read_u32_le()?;
        let deadline = reader.read_u32_le()?;
        let issue_date = reader.read_u32_le()?;
        let allowed_guild_id = reader.read_u32_le()?;
        let allowed_classes = reader.read_u32_le()?;
        let allowed_races = reader.read_u32_le()?;
        let allowed_genders = reader.read_u16_le()?;
        let allowed_min_level = reader.read_u32_le()?;
        let allowed_max_level = reader.read_u32_le()?;
        let num_choices = reader.read_u32_le()?;
        reader.require_remaining(18)?;
        let mut choice_texts = std::array::from_fn(|_| PetitionChoiceText::default());
        for (choice, remaining_choices) in
            choice_texts.iter_mut().zip(PETITION_CHOICE_TEXTS_REMAINING)
        {
            let minimum_remaining =
                remaining_choices
                    .checked_add(8)
                    .ok_or(GuildError::LengthOverflow {
                        field: "petition choice-string suffix",
                    })?;
            *choice = PetitionChoiceText::try_from(
                WireCString::read_from_reader_with_wire_limit_and_minimum_remaining(
                    reader,
                    PETITION_CHOICE_WIRE_CAPACITY,
                    minimum_remaining,
                )?,
            )?;
        }
        let muid = reader.read_u32_le()?;
        let charter_type = reader.read_u32_le()?;
        Ok(Self {
            id,
            owner,
            title,
            body_text,
            minimum_signatures,
            maximum_signatures,
            deadline,
            issue_date,
            allowed_guild_id,
            allowed_classes,
            allowed_races,
            allowed_genders,
            allowed_min_level,
            allowed_max_level,
            num_choices,
            choice_texts,
            muid,
            charter_type,
        })
    }

    fn encoded_len(&self) -> Result<usize, GuildError> {
        let mut length = PETITION_FIXED_NUMERIC_LEN;
        length = add_bounded_c_string_length(
            length,
            "petition title",
            &self.title.0,
            PETITION_TITLE_WIRE_CAPACITY - 1,
        )?;
        length = add_bounded_c_string_length(
            length,
            "petition body text",
            &self.body_text.0,
            PETITION_BODY_WIRE_CAPACITY - 1,
        )?;
        for choice in &self.choice_texts {
            length = add_bounded_c_string_length(
                length,
                "petition choice text",
                &choice.0,
                PETITION_CHOICE_WIRE_CAPACITY - 1,
            )?;
        }
        Ok(length)
    }

    fn write_into(&self, writer: &mut Writer) -> Result<(), GuildError> {
        writer.write_u32_le(self.id)?;
        writer.write_u64_le(self.owner.value())?;
        self.title.0.write_terminated(writer)?;
        self.body_text.0.write_terminated(writer)?;
        writer.write_u32_le(self.minimum_signatures)?;
        writer.write_u32_le(self.maximum_signatures)?;
        writer.write_u32_le(self.deadline)?;
        writer.write_u32_le(self.issue_date)?;
        writer.write_u32_le(self.allowed_guild_id)?;
        writer.write_u32_le(self.allowed_classes)?;
        writer.write_u32_le(self.allowed_races)?;
        writer.write_u16_le(self.allowed_genders)?;
        writer.write_u32_le(self.allowed_min_level)?;
        writer.write_u32_le(self.allowed_max_level)?;
        writer.write_u32_le(self.num_choices)?;
        for choice in &self.choice_texts {
            choice.0.write_terminated(writer)?;
        }
        writer.write_u32_le(self.muid)?;
        writer.write_u32_le(self.charter_type)?;
        Ok(())
    }
}

fn add_c_string_length(length: usize, value: &WireCString) -> Result<usize, GuildError> {
    length
        .checked_add(value.encoded_nul_len()?)
        .ok_or(GuildError::LengthOverflow {
            field: "petition C-string body length",
        })
}

fn add_bounded_c_string_length(
    length: usize,
    field: &'static str,
    value: &WireCString,
    maximum_content_len: usize,
) -> Result<usize, GuildError> {
    let actual = value.as_bytes().len();
    if actual > maximum_content_len {
        return Err(GuildError::OutOfRange {
            field,
            actual,
            maximum: maximum_content_len,
        });
    }
    length
        .checked_add(value.encoded_nul_len()?)
        .ok_or(GuildError::LengthOverflow {
            field: "petition C-string body length",
        })
}

/// Client-to-server `CMSG_PETITION_SHOWLIST` body (`0x01BB`).
///
/// Layout is one full petitioner/NPC GUID (8 bytes).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgPetitionShowlist {
    /// Full petitioner/NPC GUID.
    pub npc: Guid,
}

impl CmsgPetitionShowlist {
    /// Native client opcode.
    pub const OPCODE: u32 = 0x01BB;

    /// Decodes one complete 8-byte GUID body and rejects trailing bytes.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GuildError> {
        let mut reader = Reader::new(input);
        let npc = Guid::new(reader.read_u64_le()?);
        reader.finish()?;
        Ok(Self { npc })
    }

    /// Exact fixed body length: 8 bytes.
    ///
    /// # Errors
    /// This fixed-width body has no length failure and always returns `Ok`.
    pub const fn encoded_body_len(&self) -> Result<usize, GuildError> {
        Ok(8)
    }

    /// Encodes the full GUID without a frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer is returned.
    pub fn encode_body(&self) -> Result<Vec<u8>, GuildError> {
        let mut writer = Writer::with_capacity(8)?;
        writer.write_u64_le(self.npc.value())?;
        Ok(writer.finish())
    }
}

/// Server-to-client `SMSG_PETITION_SHOWLIST` body (`0x01BC`).
///
/// Layout is NPC GUID, `u8` entry count, then exactly that many 24-byte
/// `PetitionShowlistEntry` records. Although the count field is `u8`, the
/// supported client stores at most ten records; larger counts overrun its fixed
/// native array before a later display-path clamp. Count feasibility is checked
/// against remaining bytes before allocation. Complete decoding rejects trailing
/// bytes.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgPetitionShowlist {
    /// Full petitioner/NPC GUID.
    pub npc: Guid,
    petitions: Vec<PetitionShowlistEntry>,
}

impl SmsgPetitionShowlist {
    /// Native server opcode.
    pub const OPCODE: u16 = 0x01BC;

    /// Constructs a response after validating the supported client's ten-entry
    /// storage limit.
    ///
    /// # Errors
    /// Returns [`GuildError::OutOfRange`] when more than ten entries are given.
    pub fn try_new(npc: Guid, petitions: Vec<PetitionShowlistEntry>) -> Result<Self, GuildError> {
        ensure_count(
            "petition showlist count",
            petitions.len(),
            MAX_PETITION_SHOWLIST_ENTRIES,
        )?;
        Ok(Self { npc, petitions })
    }

    /// Ordered showlist entries; count is derived from this slice.
    #[must_use]
    pub fn petitions(&self) -> &[PetitionShowlistEntry] {
        &self.petitions
    }

    /// Decodes count and fixed-width entries from a complete body.
    ///
    /// Feasibility is checked before allocation or iteration.
    ///
    /// # Errors
    /// Returns a count-limit, truncation, trailing-byte, or allocation error.
    pub fn decode_body(input: &[u8]) -> Result<Self, GuildError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, GuildError> {
        let npc = Guid::new(reader.read_u64_le()?);
        let count = usize::from(reader.read_u8()?);
        ensure_count(
            "petition showlist count",
            count,
            MAX_PETITION_SHOWLIST_ENTRIES,
        )?;
        let entries_length =
            count
                .checked_mul(PETITION_SHOWLIST_ENTRY_LEN)
                .ok_or(GuildError::LengthOverflow {
                    field: "petition showlist entries",
                })?;
        reader.require_remaining(entries_length)?;
        let mut petitions = Vec::new();
        petitions
            .try_reserve_exact(count)
            .map_err(|source: TryReserveError| GuildError::Allocation { source })?;
        for _ in 0..count {
            petitions.push(PetitionShowlistEntry {
                index: reader.read_u32_le()?,
                charter_entry: reader.read_u32_le()?,
                display_id: reader.read_u32_le()?,
                cost: reader.read_u32_le()?,
                charter_type: reader.read_u32_le()?,
                required_signatures: reader.read_u32_le()?,
            });
        }
        Ok(Self { npc, petitions })
    }

    /// Checked body length: 9-byte prefix plus 24 bytes per entry, with at most
    /// ten entries for safe consumption by the supported client.
    ///
    /// # Errors
    /// Returns count-limit or length-overflow errors.
    pub fn encoded_body_len(&self) -> Result<usize, GuildError> {
        ensure_count(
            "petition showlist count",
            self.petitions.len(),
            MAX_PETITION_SHOWLIST_ENTRIES,
        )?;
        let entries_length = self
            .petitions
            .len()
            .checked_mul(PETITION_SHOWLIST_ENTRY_LEN)
            .ok_or(GuildError::LengthOverflow {
                field: "petition showlist encoded entries",
            })?;
        9_usize
            .checked_add(entries_length)
            .ok_or(GuildError::LengthOverflow {
                field: "petition showlist body",
            })
    }

    /// Encodes NPC GUID, derived `u8` count, and ordered entries.
    ///
    /// # Errors
    /// Returns count-limit, checked-size, or output-allocation errors; no
    /// partial buffer is returned.
    pub fn encode_body(&self) -> Result<Vec<u8>, GuildError> {
        let length = self.encoded_body_len()?;
        let count = u8::try_from(self.petitions.len()).map_err(|_| GuildError::OutOfRange {
            field: "petition showlist count",
            actual: self.petitions.len(),
            maximum: MAX_PETITION_SHOWLIST_ENTRIES,
        })?;
        let mut writer = Writer::with_capacity(length)?;
        writer.write_u64_le(self.npc.value())?;
        writer.write_u8(count)?;
        for petition in &self.petitions {
            writer.write_u32_le(petition.index)?;
            writer.write_u32_le(petition.charter_entry)?;
            writer.write_u32_le(petition.display_id)?;
            writer.write_u32_le(petition.cost)?;
            writer.write_u32_le(petition.charter_type)?;
            writer.write_u32_le(petition.required_signatures)?;
        }
        Ok(writer.finish())
    }
}

/// Client-to-server `CMSG_PETITION_BUY` body (`0x01BD`).
///
/// Layout is NPC GUID followed by complete native `CGPetition::Pack` record.
/// Petition title, body, and each of ten choice strings have native NUL-inclusive
/// buffer capacities 256, 4096, and 64 bytes respectively.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgPetitionBuy {
    /// Full petitioner/NPC GUID.
    pub npc: Guid,
    /// Complete petition record, including reserved words and ten choice strings.
    pub petition: PetitionRecord,
}

impl CmsgPetitionBuy {
    /// Native client opcode.
    pub const OPCODE: u32 = 0x01BD;

    /// Decodes NPC GUID and the complete petition record.
    ///
    /// # Errors
    /// Returns typed truncation, missing-string-terminator, allocation, or
    /// trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GuildError> {
        let mut reader = Reader::new(input);
        let npc = Guid::new(reader.read_u64_le()?);
        let petition = PetitionRecord::read_from(&mut reader)?;
        reader.finish()?;
        Ok(Self { npc, petition })
    }

    /// Checked body length including NPC GUID and petition record.
    ///
    /// # Errors
    /// Returns checked length or NUL-terminator arithmetic errors.
    pub fn encoded_body_len(&self) -> Result<usize, GuildError> {
        8_usize
            .checked_add(self.petition.encoded_len()?)
            .ok_or(GuildError::LengthOverflow {
                field: "petition buy body",
            })
    }

    /// Encodes the NPC GUID followed by native petition-record order.
    ///
    /// # Errors
    /// Returns checked length, output-allocation, or string-write errors; no
    /// partial buffer is returned.
    pub fn encode_body(&self) -> Result<Vec<u8>, GuildError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.npc.value())?;
        self.petition.write_into(&mut writer)?;
        Ok(writer.finish())
    }
}

/// Client-to-server `CMSG_PETITION_SHOW_SIGNATURES` body (`0x01BE`).
///
/// Layout is one full charter-item GUID (8 bytes).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgPetitionShowSignatures {
    /// Full charter-item GUID.
    pub item: Guid,
}

impl CmsgPetitionShowSignatures {
    /// Native client opcode.
    pub const OPCODE: u32 = 0x01BE;

    /// Decodes one complete 8-byte GUID body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GuildError> {
        let mut reader = Reader::new(input);
        let item = Guid::new(reader.read_u64_le()?);
        reader.finish()?;
        Ok(Self { item })
    }

    /// Exact fixed body length: 8 bytes.
    ///
    /// # Errors
    /// This fixed-width body has no length failure and always returns `Ok`.
    pub const fn encoded_body_len(&self) -> Result<usize, GuildError> {
        Ok(8)
    }

    /// Encodes the full charter-item GUID.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer is returned.
    pub fn encode_body(&self) -> Result<Vec<u8>, GuildError> {
        let mut writer = Writer::with_capacity(8)?;
        writer.write_u64_le(self.item.value())?;
        Ok(writer.finish())
    }
}

/// Server-to-client `SMSG_PETITION_SHOW_SIGNATURES` body (`0x01BF`).
///
/// Layout is item GUID, owner GUID, petition ID (`u32`), `u8` signature count,
/// then exactly that many 12-byte signer records. Count maximum is 255; fixed
/// record feasibility is checked before allocation or iteration.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgPetitionShowSignatures {
    /// Full charter-item GUID.
    pub item: Guid,
    /// Full charter-owner GUID.
    pub owner: Guid,
    /// Raw petition/cache ID.
    pub petition_id: u32,
    signatures: Vec<PetitionSignature>,
}

impl SmsgPetitionShowSignatures {
    /// Native server opcode.
    pub const OPCODE: u16 = 0x01BF;

    /// Constructs a response after validating count fits native `u8` field.
    ///
    /// # Errors
    /// Returns [`GuildError::OutOfRange`] when more than 255 signatures are given.
    pub fn try_new(
        item: Guid,
        owner: Guid,
        petition_id: u32,
        signatures: Vec<PetitionSignature>,
    ) -> Result<Self, GuildError> {
        ensure_u8_count("petition signatures", signatures.len())?;
        Ok(Self {
            item,
            owner,
            petition_id,
            signatures,
        })
    }

    /// Ordered signer records; count is derived from this slice.
    #[must_use]
    pub fn signatures(&self) -> &[PetitionSignature] {
        &self.signatures
    }

    /// Decodes the count and fixed-width signer records.
    ///
    /// Feasibility is checked before allocation or iteration.
    ///
    /// # Errors
    /// Returns typed truncation, trailing-byte, or allocation errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GuildError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, GuildError> {
        let item = Guid::new(reader.read_u64_le()?);
        let owner = Guid::new(reader.read_u64_le()?);
        let petition_id = reader.read_u32_le()?;
        let count = usize::from(reader.read_u8()?);
        let signatures_length =
            count
                .checked_mul(PETITION_SIGNATURE_LEN)
                .ok_or(GuildError::LengthOverflow {
                    field: "petition signature records",
                })?;
        reader.require_remaining(signatures_length)?;
        let mut signatures = Vec::new();
        signatures
            .try_reserve_exact(count)
            .map_err(|source: TryReserveError| GuildError::Allocation { source })?;
        for _ in 0..count {
            signatures.push(PetitionSignature {
                signer: Guid::new(reader.read_u64_le()?),
                unknown: reader.read_u32_le()?,
            });
        }
        Ok(Self {
            item,
            owner,
            petition_id,
            signatures,
        })
    }

    /// Checked body length: 21-byte prefix plus 12 bytes per signer.
    ///
    /// # Errors
    /// Returns length-overflow errors if size arithmetic cannot be represented.
    pub fn encoded_body_len(&self) -> Result<usize, GuildError> {
        let signatures_length = self
            .signatures
            .len()
            .checked_mul(PETITION_SIGNATURE_LEN)
            .ok_or(GuildError::LengthOverflow {
                field: "petition signature encoded records",
            })?;
        21_usize
            .checked_add(signatures_length)
            .ok_or(GuildError::LengthOverflow {
                field: "petition signatures body",
            })
    }

    /// Encodes both GUIDs, petition ID, derived count, and signer records.
    ///
    /// # Errors
    /// Returns checked size, count-width, or output-allocation errors; no
    /// partial buffer is returned.
    pub fn encode_body(&self) -> Result<Vec<u8>, GuildError> {
        let length = self.encoded_body_len()?;
        let count = u8::try_from(self.signatures.len()).map_err(|_| GuildError::OutOfRange {
            field: "petition signature count",
            actual: self.signatures.len(),
            maximum: MAX_U8_COUNT,
        })?;
        let mut writer = Writer::with_capacity(length)?;
        writer.write_u64_le(self.item.value())?;
        writer.write_u64_le(self.owner.value())?;
        writer.write_u32_le(self.petition_id)?;
        writer.write_u8(count)?;
        for signature in &self.signatures {
            writer.write_u64_le(signature.signer.value())?;
            writer.write_u32_le(signature.unknown)?;
        }
        Ok(writer.finish())
    }
}

/// Client-to-server `CMSG_PETITION_SIGN` body (`0x01C0`).
///
/// Layout is charter GUID followed by one raw `u8` slot/value.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgPetitionSign {
    /// Full charter GUID.
    pub petition: Guid,
    /// Raw one-byte petition slot/value.
    pub slot: u8,
}

impl CmsgPetitionSign {
    /// Native client opcode.
    pub const OPCODE: u32 = 0x01C0;

    /// Decodes one GUID and one raw byte.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GuildError> {
        let mut reader = Reader::new(input);
        let petition = Guid::new(reader.read_u64_le()?);
        let slot = reader.read_u8()?;
        reader.finish()?;
        Ok(Self { petition, slot })
    }

    /// Exact fixed body length: 9 bytes.
    ///
    /// # Errors
    /// This fixed-width body has no length failure and always returns `Ok`.
    pub const fn encoded_body_len(&self) -> Result<usize, GuildError> {
        Ok(9)
    }

    /// Encodes the GUID and raw slot byte.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer is returned.
    pub fn encode_body(&self) -> Result<Vec<u8>, GuildError> {
        let mut writer = Writer::with_capacity(9)?;
        writer.write_u64_le(self.petition.value())?;
        writer.write_u8(self.slot)?;
        Ok(writer.finish())
    }
}

/// Server-to-client `SMSG_PETITION_SIGN_RESULTS` body (`0x01C1`).
///
/// Layout is petition GUID, signer/player GUID, and raw result `u32`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgPetitionSignResults {
    /// Full charter GUID.
    pub petition: Guid,
    /// Full signer/player GUID.
    pub signer: Guid,
    /// Raw result word; unknown values are preserved.
    pub result: u32,
}

impl SmsgPetitionSignResults {
    /// Native server opcode.
    pub const OPCODE: u16 = 0x01C1;

    /// Decodes both GUIDs and raw result word.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GuildError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, GuildError> {
        let petition = Guid::new(reader.read_u64_le()?);
        let signer = Guid::new(reader.read_u64_le()?);
        let result = reader.read_u32_le()?;
        Ok(Self {
            petition,
            signer,
            result,
        })
    }

    /// Exact fixed body length: 20 bytes.
    ///
    /// # Errors
    /// This fixed-width body has no length failure and always returns `Ok`.
    pub const fn encoded_body_len(&self) -> Result<usize, GuildError> {
        Ok(20)
    }

    /// Encodes the two full GUIDs and raw result word.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer is returned.
    pub fn encode_body(&self) -> Result<Vec<u8>, GuildError> {
        let mut writer = Writer::with_capacity(20)?;
        writer.write_u64_le(self.petition.value())?;
        writer.write_u64_le(self.signer.value())?;
        writer.write_u32_le(self.result)?;
        Ok(writer.finish())
    }
}

/// Bidirectional same-layout `MSG_PETITION_DECLINE` body (`0x01C2`).
///
/// Both directions carry one full GUID. Client-to-server identifies petition;
/// server-to-client identifies declining signer. Generic field name preserves
/// that direction-dependent meaning without silently relabeling bytes.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct MsgPetitionDecline {
    /// Petition GUID (C→S) or declining signer GUID (S→C).
    pub guid: Guid,
}

impl MsgPetitionDecline {
    /// Client-originated opcode.
    pub const CLIENT_OPCODE: u32 = 0x01C2;
    /// Server-originated opcode.
    pub const SERVER_OPCODE: u16 = 0x01C2;

    /// Decodes one complete full-GUID body in either direction.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GuildError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, GuildError> {
        let guid = Guid::new(reader.read_u64_le()?);
        Ok(Self { guid })
    }

    /// Exact fixed body length: 8 bytes.
    ///
    /// # Errors
    /// This fixed-width body has no length failure and always returns `Ok`.
    pub const fn encoded_body_len(&self) -> Result<usize, GuildError> {
        Ok(8)
    }

    /// Encodes the full GUID for either direction.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer is returned.
    pub fn encode_body(&self) -> Result<Vec<u8>, GuildError> {
        let mut writer = Writer::with_capacity(8)?;
        writer.write_u64_le(self.guid.value())?;
        Ok(writer.finish())
    }
}

/// Client-to-server `CMSG_OFFER_PETITION` body (`0x01C3`).
///
/// Layout is raw `u32`, petition GUID, and target-player GUID (20 bytes).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgOfferPetition {
    /// Raw leading word; values are not constrained by codec policy.
    pub unknown: u32,
    /// Full charter GUID.
    pub petition: Guid,
    /// Full target-player GUID.
    pub target: Guid,
}

impl CmsgOfferPetition {
    /// Native client opcode.
    pub const OPCODE: u32 = 0x01C3;

    /// Decodes one raw word and two full GUIDs.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GuildError> {
        let mut reader = Reader::new(input);
        let unknown = reader.read_u32_le()?;
        let petition = Guid::new(reader.read_u64_le()?);
        let target = Guid::new(reader.read_u64_le()?);
        reader.finish()?;
        Ok(Self {
            unknown,
            petition,
            target,
        })
    }

    /// Exact fixed body length: 20 bytes.
    ///
    /// # Errors
    /// This fixed-width body has no length failure and always returns `Ok`.
    pub const fn encoded_body_len(&self) -> Result<usize, GuildError> {
        Ok(20)
    }

    /// Encodes the raw word and both full GUIDs.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer is returned.
    pub fn encode_body(&self) -> Result<Vec<u8>, GuildError> {
        let mut writer = Writer::with_capacity(20)?;
        writer.write_u32_le(self.unknown)?;
        writer.write_u64_le(self.petition.value())?;
        writer.write_u64_le(self.target.value())?;
        Ok(writer.finish())
    }
}

/// Five raw emblem words optionally carried by `CMSG_TURN_IN_PETITION`.
///
/// Native order is background color, emblem style, emblem color, border style,
/// border color. No range or color interpretation is applied.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct PetitionEmblem {
    /// Raw background-color word.
    pub background_color: u32,
    /// Raw emblem-style word.
    pub emblem_style: u32,
    /// Raw emblem-color word.
    pub emblem_color: u32,
    /// Raw border-style word.
    pub border_style: u32,
    /// Raw border-color word.
    pub border_color: u32,
}

/// Client-to-server `CMSG_TURN_IN_PETITION` body (`0x01C4`).
///
/// Native client emits a GUID-only 8-byte body and 28-byte bodies with five
/// emblem words. The arena path writes real words; the petition-vendor script
/// also emits five `0xFFFFFFFF` sentinel words. The body length distinguishes
/// these layouts; no selector or word-value restriction exists.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgTurnInPetition {
    /// Full charter-item GUID.
    pub petition: Guid,
    /// Optional five-word emblem tail; present only in the 28-byte form.
    pub emblem: Option<PetitionEmblem>,
}

impl CmsgTurnInPetition {
    /// Native client opcode.
    pub const OPCODE: u32 = 0x01C4;

    /// Decodes the GUID-only or GUID-plus-five-words native body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors for any other length.
    pub fn decode_body(input: &[u8]) -> Result<Self, GuildError> {
        let mut reader = Reader::new(input);
        let petition = Guid::new(reader.read_u64_le()?);
        let emblem = if reader.remaining()? == 0 {
            None
        } else {
            Some(PetitionEmblem {
                background_color: reader.read_u32_le()?,
                emblem_style: reader.read_u32_le()?,
                emblem_color: reader.read_u32_le()?,
                border_style: reader.read_u32_le()?,
                border_color: reader.read_u32_le()?,
            })
        };
        reader.finish()?;
        Ok(Self { petition, emblem })
    }

    /// Exact body length: 8 without emblem tail, 28 with tail.
    ///
    /// # Errors
    /// Both native variants have fixed, representable lengths and return `Ok`.
    pub const fn encoded_body_len(&self) -> Result<usize, GuildError> {
        if self.emblem.is_some() { Ok(28) } else { Ok(8) }
    }

    /// Encodes the GUID and optional five raw emblem words.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer is returned.
    pub fn encode_body(&self) -> Result<Vec<u8>, GuildError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.petition.value())?;
        if let Some(emblem) = self.emblem {
            writer.write_u32_le(emblem.background_color)?;
            writer.write_u32_le(emblem.emblem_style)?;
            writer.write_u32_le(emblem.emblem_color)?;
            writer.write_u32_le(emblem.border_style)?;
            writer.write_u32_le(emblem.border_color)?;
        }
        Ok(writer.finish())
    }
}

/// Server-to-client `SMSG_TURN_IN_PETITION_RESULTS` body (`0x01C5`).
///
/// Layout is one raw little-endian result `u32`; unknown results are preserved.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgTurnInPetitionResults {
    /// Raw petition turn-in result.
    pub result: u32,
}

impl SmsgTurnInPetitionResults {
    /// Native server opcode.
    pub const OPCODE: u16 = 0x01C5;

    /// Decodes one raw result word.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GuildError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, GuildError> {
        let result = reader.read_u32_le()?;
        Ok(Self { result })
    }

    /// Exact fixed body length: 4 bytes.
    ///
    /// # Errors
    /// This fixed-width body has no length failure and always returns `Ok`.
    pub const fn encoded_body_len(&self) -> Result<usize, GuildError> {
        Ok(4)
    }

    /// Encodes the raw result word.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer is returned.
    pub fn encode_body(&self) -> Result<Vec<u8>, GuildError> {
        let mut writer = Writer::with_capacity(4)?;
        writer.write_u32_le(self.result)?;
        Ok(writer.finish())
    }
}

/// Client-to-server `CMSG_PETITION_QUERY` body (`0x01C6`).
///
/// Native cache query writes a `u32` key followed by petition-item GUID.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgPetitionQuery {
    /// Raw petition/cache key.
    pub petition_id: u32,
    /// Full petition-item GUID passed through native cache callback metadata.
    pub petition: Guid,
}

impl CmsgPetitionQuery {
    /// Native client opcode.
    pub const OPCODE: u32 = 0x01C6;

    /// Decodes cache key and requester GUID.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GuildError> {
        let mut reader = Reader::new(input);
        let petition_id = reader.read_u32_le()?;
        let petition = Guid::new(reader.read_u64_le()?);
        reader.finish()?;
        Ok(Self {
            petition_id,
            petition,
        })
    }

    /// Exact fixed body length: 12 bytes.
    ///
    /// # Errors
    /// This fixed-width body has no length failure and always returns `Ok`.
    pub const fn encoded_body_len(&self) -> Result<usize, GuildError> {
        Ok(12)
    }

    /// Encodes cache key and full petition-item GUID.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer is returned.
    pub fn encode_body(&self) -> Result<Vec<u8>, GuildError> {
        let mut writer = Writer::with_capacity(12)?;
        writer.write_u32_le(self.petition_id)?;
        writer.write_u64_le(self.petition.value())?;
        Ok(writer.finish())
    }
}

/// Server-to-client `SMSG_PETITION_QUERY_RESPONSE` body (`0x01C7`).
///
/// Body is exactly the native petition record layout. All ten choice texts are
/// separate C strings; they are not a fixed ten-byte opaque field. Native
/// destination capacities are 256 bytes for title, 4096 for body, and 64 for
/// each choice string, including NUL.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgPetitionQueryResponse {
    /// Complete petition/cache record.
    pub petition: PetitionRecord,
}

impl SmsgPetitionQueryResponse {
    /// Native server opcode.
    pub const OPCODE: u16 = 0x01C7;

    /// Decodes one complete native petition record.
    ///
    /// # Errors
    /// Returns typed truncation, missing-string-terminator, allocation, or
    /// trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GuildError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, GuildError> {
        let petition = PetitionRecord::read_from(reader)?;
        Ok(Self { petition })
    }

    /// Checked body length of the petition record.
    ///
    /// # Errors
    /// Returns checked length or NUL-terminator arithmetic errors.
    pub fn encoded_body_len(&self) -> Result<usize, GuildError> {
        self.petition.encoded_len()
    }

    /// Encodes the complete petition record.
    ///
    /// # Errors
    /// Returns checked length, output-allocation, or string-write errors; no
    /// partial buffer is returned.
    pub fn encode_body(&self) -> Result<Vec<u8>, GuildError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.petition.write_into(&mut writer)?;
        Ok(writer.finish())
    }
}

/// Bidirectional same-layout `MSG_TABARDVENDOR_ACTIVATE` body (`0x01F2`).
///
/// Client request and server response both carry one full vendor GUID (8 bytes).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct MsgTabardVendorActivate {
    /// Full tabard-vendor GUID.
    pub vendor: Guid,
}

impl MsgTabardVendorActivate {
    /// Client-originated opcode.
    pub const CLIENT_OPCODE: u32 = 0x01F2;
    /// Server-originated opcode.
    pub const SERVER_OPCODE: u16 = 0x01F2;

    /// Decodes one full vendor GUID in either direction.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GuildError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, GuildError> {
        let vendor = Guid::new(reader.read_u64_le()?);
        Ok(Self { vendor })
    }

    /// Exact fixed body length: 8 bytes.
    ///
    /// # Errors
    /// This fixed-width body has no length failure and always returns `Ok`.
    pub const fn encoded_body_len(&self) -> Result<usize, GuildError> {
        Ok(8)
    }

    /// Encodes the full vendor GUID for either direction.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer is returned.
    pub fn encode_body(&self) -> Result<Vec<u8>, GuildError> {
        let mut writer = Writer::with_capacity(8)?;
        writer.write_u64_le(self.vendor.value())?;
        Ok(writer.finish())
    }
}

/// Bidirectional same-layout `MSG_PETITION_RENAME` body (`0x02C1`).
///
/// Both directions carry petition GUID and one raw NUL-terminated name.
/// The codec has no name-length cap: native receive code uses a 96-byte local
/// action buffer and silently returns without action when it overflows.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct MsgPetitionRename {
    /// Full charter-item GUID.
    pub petition: Guid,
    /// New petition name as raw bytes excluding wire terminator.
    pub new_name: WireCString,
}

impl MsgPetitionRename {
    /// Client-originated opcode.
    pub const CLIENT_OPCODE: u32 = 0x02C1;
    /// Server-originated opcode.
    pub const SERVER_OPCODE: u16 = 0x02C1;

    /// Decodes petition GUID and a complete NUL-terminated name.
    ///
    /// # Errors
    /// Returns typed truncation, missing-terminator, allocation, or
    /// trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GuildError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, GuildError> {
        let petition = Guid::new(reader.read_u64_le()?);
        let new_name = WireCString::read_from_reader_with_minimum_remaining(reader, 0)?;
        Ok(Self { petition, new_name })
    }

    /// Checked body length including one NUL terminator.
    ///
    /// # Errors
    /// Returns NUL-terminator or body-length arithmetic errors.
    pub fn encoded_body_len(&self) -> Result<usize, GuildError> {
        add_c_string_length(8, &self.new_name)
    }

    /// Encodes petition GUID and NUL-terminated name.
    ///
    /// # Errors
    /// Returns checked length, output-allocation, or string-write errors; no
    /// partial buffer is returned.
    pub fn encode_body(&self) -> Result<Vec<u8>, GuildError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.petition.value())?;
        self.new_name.write_terminated(&mut writer)?;
        Ok(writer.finish())
    }
}

/// Server-to-client `SMSG_OFFER_PETITION_ERROR` body (`0x038F`).
///
/// Native handler reads one full GUID and uses it as a name-cache key.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgOfferPetitionError {
    /// Full target/player GUID used by native name lookup.
    pub target: Guid,
}

impl SmsgOfferPetitionError {
    /// Native server opcode.
    pub const OPCODE: u16 = 0x038F;

    /// Decodes one full target GUID.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GuildError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, GuildError> {
        let target = Guid::new(reader.read_u64_le()?);
        Ok(Self { target })
    }

    /// Exact fixed body length: 8 bytes.
    ///
    /// # Errors
    /// This fixed-width body has no length failure and always returns `Ok`.
    pub const fn encoded_body_len(&self) -> Result<usize, GuildError> {
        Ok(8)
    }

    /// Encodes the full target GUID.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer is returned.
    pub fn encode_body(&self) -> Result<Vec<u8>, GuildError> {
        let mut writer = Writer::with_capacity(8)?;
        writer.write_u64_le(self.target.value())?;
        Ok(writer.finish())
    }
}

fn ensure_u8_count(field: &'static str, actual: usize) -> Result<(), GuildError> {
    ensure_count(field, actual, MAX_U8_COUNT)
}

fn ensure_count(field: &'static str, actual: usize, maximum: usize) -> Result<(), GuildError> {
    if actual > maximum {
        return Err(GuildError::OutOfRange {
            field,
            actual,
            maximum,
        });
    }
    Ok(())
}
