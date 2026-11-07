//! `SMSG_LOG_XPGAIN` (S→C, opcode `0x01D0`), `SMSG_LEVELUP_INFO` (S→C,
//! opcode `0x01D4`), and `SMSG_TOGGLE_XP_GAIN` (S→C, opcode `0x04ED`) bodies.

use super::ProgressionError;
use super::types::{KillExperienceDetails, RawToggle};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{F32Bits, Guid};

/// XP award log (`SMSG_LOG_XPGAIN`, S→C, opcode `0x01D0`).
///
/// Body: full u64 target GUID, total u32 experience, raw u8 award selector,
/// kill-only u32 experience-without-rested and f32 group-bonus words when the
/// selector is zero, then a raw u8 recruit-a-friend indicator. Native behavior
/// tests that byte for nonzero; all original octets remain preserved. Nonzero
/// unknown selector values use the no-kill branch and remain preserved.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgLogXpGain {
    target: Guid,
    total_experience: u32,
    award_type: u8,
    kill_details: Option<KillExperienceDetails>,
    includes_recruit_a_friend_bonus: RawToggle,
}

impl SmsgLogXpGain {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x01D0;

    /// Constructs an award log and checks conditional-field consistency.
    ///
    /// Selector zero requires kill details; every nonzero selector forbids
    /// them. Unknown nonzero selector values remain valid raw values.
    ///
    /// # Errors
    /// Returns a conditional mismatch when selector and details disagree.
    pub fn new(
        target: Guid,
        total_experience: u32,
        award_type: u8,
        kill_details: Option<KillExperienceDetails>,
        includes_recruit_a_friend_bonus: RawToggle,
    ) -> Result<Self, ProgressionError> {
        if (award_type == 0) != kill_details.is_some() {
            return Err(ProgressionError::ConditionalMismatch {
                field: "kill_details",
                selector: award_type,
            });
        }
        Ok(Self {
            target,
            total_experience,
            award_type,
            kill_details,
            includes_recruit_a_friend_bonus,
        })
    }

    /// Returns the full target GUID.
    pub const fn target(self) -> Guid {
        self.target
    }

    /// Returns the raw total-experience word.
    #[must_use]
    pub const fn total_experience(self) -> u32 {
        self.total_experience
    }

    /// Returns the unvalidated raw award selector.
    #[must_use]
    pub const fn award_type(self) -> u8 {
        self.award_type
    }

    /// Returns kill-specific details when selector zero chose that branch.
    #[must_use]
    pub const fn kill_details(self) -> Option<KillExperienceDetails> {
        self.kill_details
    }

    /// Returns the preserved recruit-a-friend octet with nonzero truth semantics.
    pub const fn includes_recruit_a_friend_bonus(self) -> RawToggle {
        self.includes_recruit_a_friend_bonus
    }

    /// Decodes one complete body, selecting kill fields only for selector zero.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ProgressionError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, ProgressionError> {
        let target = Guid::new(reader.read_u64_le()?);
        let total_experience = reader.read_u32_le()?;
        let award_type = reader.read_u8()?;
        let kill_details = if award_type == 0 {
            let experience_without_rested = reader.read_u32_le()?;
            let group_bonus = F32Bits::from_bits(reader.read_u32_le()?);
            Some(KillExperienceDetails::new(
                experience_without_rested,
                group_bonus,
            ))
        } else {
            None
        };
        let includes_recruit_a_friend_bonus = RawToggle::new(reader.read_u8()?);
        Self::new(
            target,
            total_experience,
            award_type,
            kill_details,
            includes_recruit_a_friend_bonus,
        )
    }

    /// Returns the exact body length, 14 bytes without kill details or 22 with them.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        if self.kill_details.is_some() { 22 } else { 14 }
    }

    /// Encodes the complete body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output reservation or write errors; no partial buffer escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, ProgressionError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u64_le(self.target.value())?;
        writer.write_u32_le(self.total_experience)?;
        writer.write_u8(self.award_type)?;
        if let Some(details) = self.kill_details {
            writer.write_u32_le(details.experience_without_rested())?;
            writer.write_u32_le(details.group_bonus().bits())?;
        }
        writer.write_u8(self.includes_recruit_a_friend_bonus.raw())?;
        Ok(writer.finish())
    }
}

/// XP-gain toggle result (`SMSG_TOGGLE_XP_GAIN`, S→C, opcode `0x04ED`).
///
/// Body: one raw u8 enabled value. Native behavior treats any nonzero byte as
/// enabled; codec preserves original byte, including noncanonical values.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgToggleXpGain {
    enabled: RawToggle,
}

impl SmsgToggleXpGain {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x04ED;

    /// Constructs a result while preserving its raw enabled byte.
    pub const fn new(enabled: RawToggle) -> Self {
        Self { enabled }
    }

    /// Returns raw enabled byte and nonzero truth semantics.
    pub const fn enabled(self) -> RawToggle {
        self.enabled
    }

    /// Decodes exactly one complete body byte.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ProgressionError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, ProgressionError> {
        let enabled = RawToggle::new(reader.read_u8()?);
        Ok(Self::new(enabled))
    }

    /// Returns exact body length, one byte.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        1
    }

    /// Encodes the complete body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output reservation or write errors; no partial buffer escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, ProgressionError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u8(self.enabled.raw())?;
        Ok(writer.finish())
    }
}

/// Fixed 56-byte level-up information (`SMSG_LEVELUP_INFO`, S→C, opcode `0x01D4`).
///
/// Body order: level, health delta, seven u32 power deltas (mana, rage, focus,
/// energy, happiness, rune, runic power), then five u32 stat deltas (strength,
/// agility, stamina, intellect, spirit). Values remain raw words.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgLevelUpInfo {
    level: u32,
    health_delta: u32,
    power_deltas: [u32; 7],
    stat_deltas: [u32; 5],
}

impl SmsgLevelUpInfo {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x01D4;

    /// Constructs all raw level, power and stat words.
    pub const fn new(
        level: u32,
        health_delta: u32,
        power_deltas: [u32; 7],
        stat_deltas: [u32; 5],
    ) -> Self {
        Self {
            level,
            health_delta,
            power_deltas,
            stat_deltas,
        }
    }

    /// Returns the raw level word.
    #[must_use]
    pub const fn level(self) -> u32 {
        self.level
    }

    /// Returns the raw health delta.
    #[must_use]
    pub const fn health_delta(self) -> u32 {
        self.health_delta
    }

    /// Returns power deltas in native order: mana, rage, focus, energy,
    /// happiness, rune, runic power.
    #[must_use]
    pub const fn power_deltas(self) -> [u32; 7] {
        self.power_deltas
    }

    /// Returns stat deltas in native order: strength, agility, stamina,
    /// intellect, spirit.
    #[must_use]
    pub const fn stat_deltas(self) -> [u32; 5] {
        self.stat_deltas
    }

    /// Decodes exactly one complete 56-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ProgressionError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, ProgressionError> {
        let level = reader.read_u32_le()?;
        let health_delta = reader.read_u32_le()?;
        let mut power_deltas = [0; 7];
        for delta in &mut power_deltas {
            *delta = reader.read_u32_le()?;
        }
        let mut stat_deltas = [0; 5];
        for delta in &mut stat_deltas {
            *delta = reader.read_u32_le()?;
        }
        Ok(Self::new(level, health_delta, power_deltas, stat_deltas))
    }

    /// Returns the exact body length, 56 bytes.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        56
    }

    /// Encodes the complete body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output reservation or write errors; no partial buffer escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, ProgressionError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u32_le(self.level)?;
        writer.write_u32_le(self.health_delta)?;
        for delta in self.power_deltas {
            writer.write_u32_le(delta)?;
        }
        for delta in self.stat_deltas {
            writer.write_u32_le(delta)?;
        }
        Ok(writer.finish())
    }
}
