//! Fixed and counted spellbook message bodies.

use std::collections::TryReserveError;

use super::SpellbookError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;
use crate::world::messages::spell_cast::SpellId;

/// Server proficiency update (`SMSG_SET_PROFICIENCY`, S→C, opcode `0x0127`).
///
/// Body is raw item-class byte followed by raw `u32` subclass bitmask.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgSetProficiency {
    item_class: u8,
    subclass_mask: u32,
}

impl SmsgSetProficiency {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0127;

    /// Constructs lossless proficiency fields.
    pub const fn new(item_class: u8, subclass_mask: u32) -> Self {
        Self {
            item_class,
            subclass_mask,
        }
    }

    /// Returns raw item-class byte.
    #[must_use]
    pub const fn item_class(self) -> u8 {
        self.item_class
    }

    /// Returns all subclass-mask bits, including unknown bits.
    #[must_use]
    pub const fn subclass_mask(self) -> u32 {
        self.subclass_mask
    }

    /// Decodes exactly five body bytes.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, SpellbookError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, SpellbookError> {
        Ok(Self::new(reader.read_u8()?, reader.read_u32_le()?))
    }

    /// Returns exact body length.
    #[must_use]
    pub const fn encoded_body_len(self) -> usize {
        5
    }

    /// Encodes exact body bytes; no partial output escapes on failure.
    ///
    /// # Errors
    /// Returns output allocation or write errors.
    pub fn encode_body(self) -> Result<Vec<u8>, SpellbookError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u8(self.item_class)?;
        writer.write_u32_le(self.subclass_mask)?;
        Ok(writer.finish())
    }
}

/// Learned-spell notification (`SMSG_LEARNED_SPELL`, S→C, opcode `0x012B`).
///
/// Body is spell ID `u32` followed by uninterpreted `u16`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgLearnedSpell {
    spell: SpellId,
    unknown: u16,
}

impl SmsgLearnedSpell {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x012B;

    /// Constructs lossless fields.
    pub const fn new(spell: SpellId, unknown: u16) -> Self {
        Self { spell, unknown }
    }

    /// Returns spell identifier.
    pub const fn spell(self) -> SpellId {
        self.spell
    }

    /// Returns uninterpreted trailing word.
    #[must_use]
    pub const fn unknown(self) -> u16 {
        self.unknown
    }

    /// Decodes exactly six body bytes.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, SpellbookError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, SpellbookError> {
        Ok(Self::new(
            SpellId::new(reader.read_u32_le()?),
            reader.read_u16_le()?,
        ))
    }

    /// Returns exact body length.
    #[must_use]
    pub const fn encoded_body_len(self) -> usize {
        6
    }

    /// Encodes exact body bytes.
    ///
    /// # Errors
    /// Returns output allocation or write errors.
    pub fn encode_body(self) -> Result<Vec<u8>, SpellbookError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u32_le(self.spell.value())?;
        writer.write_u16_le(self.unknown)?;
        Ok(writer.finish())
    }
}

/// Spell replacement notification (`SMSG_SUPERCEDED_SPELL`, S→C, `0x012C`).
///
/// Body contains superseded spell ID followed by replacement spell ID.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgSupercededSpell {
    old_spell: SpellId,
    new_spell: SpellId,
}

impl SmsgSupercededSpell {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x012C;

    /// Constructs lossless spell identifiers in wire order: superseded, then replacement.
    pub const fn new(old_spell: SpellId, new_spell: SpellId) -> Self {
        Self {
            old_spell,
            new_spell,
        }
    }

    /// Returns superseded spell identifier.
    pub const fn old_spell(self) -> SpellId {
        self.old_spell
    }

    /// Returns replacement spell identifier.
    pub const fn new_spell(self) -> SpellId {
        self.new_spell
    }

    /// Decodes exactly eight body bytes.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, SpellbookError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, SpellbookError> {
        Ok(Self::new(
            SpellId::new(reader.read_u32_le()?),
            SpellId::new(reader.read_u32_le()?),
        ))
    }

    /// Returns exact body length.
    #[must_use]
    pub const fn encoded_body_len(self) -> usize {
        8
    }

    /// Encodes exact body bytes.
    ///
    /// # Errors
    /// Returns output allocation or write errors.
    pub fn encode_body(self) -> Result<Vec<u8>, SpellbookError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u32_le(self.old_spell.value())?;
        writer.write_u32_le(self.new_spell.value())?;
        Ok(writer.finish())
    }
}

/// Client skill-unlearn request (`CMSG_UNLEARN_SKILL`, C→S, `0x0202`).
///
/// Body contains one raw `u32` skill-line identifier.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgUnlearnSkill {
    skill: super::SkillId,
}

impl CmsgUnlearnSkill {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0202;

    /// Constructs request without skill-catalog validation.
    pub const fn new(skill: super::SkillId) -> Self {
        Self { skill }
    }

    /// Returns skill-line identifier.
    pub const fn skill(self) -> super::SkillId {
        self.skill
    }

    /// Decodes exactly four body bytes.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, SpellbookError> {
        let mut reader = Reader::new(input);
        let value = Self::new(super::SkillId::new(reader.read_u32_le()?));
        reader.finish()?;
        Ok(value)
    }

    /// Returns exact body length.
    #[must_use]
    pub const fn encoded_body_len(self) -> usize {
        4
    }

    /// Encodes exact body bytes.
    ///
    /// # Errors
    /// Returns output allocation or write errors.
    pub fn encode_body(self) -> Result<Vec<u8>, SpellbookError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u32_le(self.skill.value())?;
        Ok(writer.finish())
    }
}

/// Removed-spell notification (`SMSG_REMOVED_SPELL`, S→C, `0x0203`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgRemovedSpell {
    spell: SpellId,
}

impl SmsgRemovedSpell {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0203;

    /// Constructs notification.
    pub const fn new(spell: SpellId) -> Self {
        Self { spell }
    }

    /// Returns spell identifier.
    pub const fn spell(self) -> SpellId {
        self.spell
    }

    /// Decodes exactly four body bytes.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, SpellbookError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, SpellbookError> {
        Ok(Self::new(SpellId::new(reader.read_u32_le()?)))
    }

    /// Returns exact body length.
    #[must_use]
    pub const fn encoded_body_len(self) -> usize {
        4
    }

    /// Encodes exact body bytes.
    ///
    /// # Errors
    /// Returns output allocation or write errors.
    pub fn encode_body(self) -> Result<Vec<u8>, SpellbookError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u32_le(self.spell.value())?;
        Ok(writer.finish())
    }
}

/// Client talent-wipe confirmation (`MSG_TALENT_WIPE_CONFIRM`, C→S, `0x02AA`).
///
/// Client body is one full eight-byte NPC GUID.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgTalentWipeConfirmClient {
    wiping_npc: Guid,
}

impl CmsgTalentWipeConfirmClient {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x02AA;

    /// Constructs confirmation for any raw GUID.
    pub const fn new(wiping_npc: Guid) -> Self {
        Self { wiping_npc }
    }

    /// Returns wiping NPC GUID.
    pub const fn wiping_npc(self) -> Guid {
        self.wiping_npc
    }

    /// Decodes exactly one full GUID.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, SpellbookError> {
        let mut reader = Reader::new(input);
        let value = Self::new(Guid::new(reader.read_u64_le()?));
        reader.finish()?;
        Ok(value)
    }

    /// Returns exact body length.
    #[must_use]
    pub const fn encoded_body_len(self) -> usize {
        8
    }

    /// Encodes full little-endian GUID.
    ///
    /// # Errors
    /// Returns output allocation or write errors.
    pub fn encode_body(self) -> Result<Vec<u8>, SpellbookError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u64_le(self.wiping_npc.value())?;
        Ok(writer.finish())
    }
}

/// Server talent-wipe confirmation (`MSG_TALENT_WIPE_CONFIRM`, S→C, `0x02AA`).
///
/// Server body is full NPC GUID followed by copper cost `u32`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgTalentWipeConfirmServer {
    wiping_npc: Guid,
    cost_in_copper: u32,
}

impl SmsgTalentWipeConfirmServer {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x02AA;

    /// Constructs confirmation without pricing policy.
    pub const fn new(wiping_npc: Guid, cost_in_copper: u32) -> Self {
        Self {
            wiping_npc,
            cost_in_copper,
        }
    }

    /// Returns wiping NPC GUID.
    pub const fn wiping_npc(self) -> Guid {
        self.wiping_npc
    }

    /// Returns raw copper cost.
    #[must_use]
    pub const fn cost_in_copper(self) -> u32 {
        self.cost_in_copper
    }

    /// Decodes exactly twelve body bytes.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, SpellbookError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, SpellbookError> {
        Ok(Self::new(
            Guid::new(reader.read_u64_le()?),
            reader.read_u32_le()?,
        ))
    }

    /// Returns exact body length.
    #[must_use]
    pub const fn encoded_body_len(self) -> usize {
        12
    }

    /// Encodes server body.
    ///
    /// # Errors
    /// Returns output allocation or write errors.
    pub fn encode_body(self) -> Result<Vec<u8>, SpellbookError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u64_le(self.wiping_npc.value())?;
        writer.write_u32_le(self.cost_in_copper)?;
        Ok(writer.finish())
    }
}

/// Server unlearned-spell list (`SMSG_SEND_UNLEARN_SPELLS`, S→C, `0x041E`).
///
/// Body is a `u32` count followed by that many `u32` spell IDs.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgSendUnlearnSpells {
    spells: Vec<SpellId>,
}

impl SmsgSendUnlearnSpells {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x041E;

    /// Constructs message after validating the `u32` count width.
    ///
    /// # Errors
    /// Returns `CountOverflow` if spell count exceeds `u32::MAX`.
    pub fn try_new(spells: Vec<SpellId>) -> Result<Self, SpellbookError> {
        count_u32(spells.len(), "unlearned spells")?;
        Ok(Self { spells })
    }

    /// Borrows counted spell IDs.
    #[must_use]
    pub fn spells(&self) -> &[SpellId] {
        &self.spells
    }

    /// Decodes one complete counted body.
    ///
    /// The fixed-width region is checked against remaining bytes before vector
    /// reservation or iteration. No application cap narrows the `u32` count.
    ///
    /// # Errors
    /// Returns truncation, trailing-byte, allocation, or checked-size errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, SpellbookError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, SpellbookError> {
        let count = reader.read_u32_le()?;
        let count_usize = usize::try_from(count).map_err(|_| SpellbookError::LengthOverflow {
            field: "unlearned spell count conversion",
        })?;
        let byte_length = count_usize
            .checked_mul(4)
            .ok_or(SpellbookError::LengthOverflow {
                field: "unlearned spell records",
            })?;
        reader.require_remaining(byte_length)?;
        let mut spells = Vec::new();
        spells
            .try_reserve_exact(count_usize)
            .map_err(|source: TryReserveError| SpellbookError::Allocation {
                field: "unlearned spells",
                source,
            })?;
        for _ in 0..count {
            spells.push(SpellId::new(reader.read_u32_le()?));
        }
        Self::try_new(spells)
    }

    /// Returns checked exact body length.
    ///
    /// # Errors
    /// Returns count-width or checked-size errors.
    pub fn encoded_body_len(&self) -> Result<usize, SpellbookError> {
        count_u32(self.spells.len(), "unlearned spells")?;
        self.spells
            .len()
            .checked_mul(4)
            .and_then(|records| records.checked_add(4))
            .ok_or(SpellbookError::LengthOverflow {
                field: "unlearned spell body",
            })
    }

    /// Encodes count and spell IDs; no partial buffer escapes on failure.
    ///
    /// # Errors
    /// Returns count-width, checked-size, allocation, or write errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, SpellbookError> {
        let count = count_u32(self.spells.len(), "unlearned spells")?;
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(count)?;
        for spell in &self.spells {
            writer.write_u32_le(spell.value())?;
        }
        Ok(writer.finish())
    }
}

fn count_u32(count: usize, field: &'static str) -> Result<u32, SpellbookError> {
    u32::try_from(count).map_err(|_| SpellbookError::CountOverflow {
        field,
        count,
        maximum: usize::try_from(u32::MAX).unwrap_or(usize::MAX),
    })
}
