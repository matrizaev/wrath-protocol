use super::{
    CombatControlError, decode_empty, decode_full_guid_pair, encode_empty, encode_full_guid_pair,
};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{F32Bits, Guid};

/// Lossless `SMSG_AI_REACTION` value (`u32` numeric catalog).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct AiReaction(u32);

impl AiReaction {
    /// Preserves any wire value without catalog filtering.
    pub const fn new(value: u32) -> Self {
        Self(value)
    }

    /// Returns the raw value.
    #[must_use]
    pub const fn value(self) -> u32 {
        self.0
    }
}

/// Raw `SMSG_ATTACKERSTATEUPDATE` hit-info bit set.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct HitInfoFlags(u32);

impl HitInfoFlags {
    /// Constructs flags while preserving unknown and combined bits.
    pub const fn from_bits(bits: u32) -> Self {
        Self(bits)
    }

    /// Returns all raw bits.
    #[must_use]
    pub const fn bits(self) -> u32 {
        self.0
    }

    pub(crate) const fn selects_absorb(self) -> bool {
        self.0 & 0x0000_0060 != 0
    }

    pub(crate) const fn selects_resist(self) -> bool {
        self.0 & 0x0000_0180 != 0
    }

    pub(crate) const fn selects_block(self) -> bool {
        self.0 & 0x0000_2000 != 0
    }

    pub(crate) const fn selects_rage_gain(self) -> bool {
        self.0 & 0x0080_0000 != 0
    }

    pub(crate) const fn selects_unknown_tail(self) -> bool {
        self.0 & 0x0000_0001 != 0
    }
}

/// Raw `SMSG_ATTACKERSTATEUPDATE` victim-state byte.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct VictimState(u8);

impl VictimState {
    /// Preserves any victim-state value.
    pub const fn new(value: u8) -> Self {
        Self(value)
    }

    /// Returns the raw byte.
    #[must_use]
    pub const fn value(self) -> u8 {
        self.0
    }
}

/// One 12-byte attacker-state damage record.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SubDamage {
    school_mask: u32,
    damage_bits: F32Bits,
    damage: u32,
}

impl SubDamage {
    /// Creates one record while preserving float bits and raw school mask.
    pub const fn new(school_mask: u32, damage_bits: F32Bits, damage: u32) -> Self {
        Self {
            school_mask,
            damage_bits,
            damage,
        }
    }

    /// Returns the raw school-mask bits.
    #[must_use]
    pub const fn school_mask(self) -> u32 {
        self.school_mask
    }

    /// Returns the exact binary32 damage representation.
    pub const fn damage_bits(self) -> F32Bits {
        self.damage_bits
    }

    /// Returns the integer damage value.
    #[must_use]
    pub const fn damage(self) -> u32 {
        self.damage
    }
}

/// `UNK1` attacker-state tail: u32, ten f32 words, u32.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct UnknownHitInfoTail {
    unknown: u32,
    values: [F32Bits; 10],
    trailer: u32,
}

impl UnknownHitInfoTail {
    /// Creates the native-client conditional tail without interpreting fields.
    pub const fn new(unknown: u32, values: [F32Bits; 10], trailer: u32) -> Self {
        Self {
            unknown,
            values,
            trailer,
        }
    }

    /// Returns the first raw word.
    #[must_use]
    pub const fn unknown(self) -> u32 {
        self.unknown
    }

    /// Returns all ten float bit patterns.
    pub const fn values(self) -> [F32Bits; 10] {
        self.values
    }

    /// Returns the trailing raw word.
    #[must_use]
    pub const fn trailer(self) -> u32 {
        self.trailer
    }
}

/// Client attack-swing request (`CMSG_ATTACKSWING`, C→S, opcode `0x0141`).
///
/// Body: one full little-endian GUID.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgAttackSwing {
    target: Guid,
}

impl CmsgAttackSwing {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0141;

    /// Creates the request for any raw GUID.
    pub const fn new(target: Guid) -> Self {
        Self { target }
    }

    /// Returns target GUID.
    pub const fn target(&self) -> Guid {
        self.target
    }

    /// Decodes exactly one full GUID.
    /// # Errors
    /// Returns [`CombatControlError`] for malformed input or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, CombatControlError> {
        let mut reader = Reader::new(input);
        let target = Guid::read_full(&mut reader)?;
        reader.finish()?;
        Ok(Self::new(target))
    }

    /// Returns exact body length: eight bytes.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, CombatControlError> {
        Ok(8)
    }

    /// Encodes the full GUID; no partial body escapes on failure.
    /// # Errors
    /// Returns [`CombatControlError`] if validation, checked sizing, or output allocation fails; no partial body escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, CombatControlError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.target.value())?;
        Ok(writer.finish())
    }
}

/// Client attack-stop request (`CMSG_ATTACKSTOP`, C→S, opcode `0x0142`).
///
/// Body is empty; `AzerothCore`'s matching handler reads no fields.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgAttackStop;

impl CmsgAttackStop {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0142;

    /// Decodes an empty body and rejects any byte.
    /// # Errors
    /// Returns [`CombatControlError`] for malformed input or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, CombatControlError> {
        decode_empty(input)?;
        Ok(Self)
    }

    /// Returns exact body length: zero bytes.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, CombatControlError> {
        Ok(0)
    }

    /// Encodes the empty body.
    /// # Errors
    /// Returns [`CombatControlError`] if validation, checked sizing, or output allocation fails; no partial body escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, CombatControlError> {
        Ok(encode_empty())
    }
}

/// Server AI-reaction notification (`SMSG_AI_REACTION`, S→C, opcode `0x013C`).
///
/// Body: full GUID, then a raw little-endian `u32` reaction value.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgAiReaction {
    guid: Guid,
    reaction: AiReaction,
}

impl SmsgAiReaction {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x013C;

    /// Creates a notification without filtering catalog values.
    pub const fn new(guid: Guid, reaction: AiReaction) -> Self {
        Self { guid, reaction }
    }

    /// Returns the object GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }

    /// Returns raw reaction value.
    pub const fn reaction(&self) -> AiReaction {
        self.reaction
    }

    /// Decodes exactly a full GUID and u32 reaction value.
    /// # Errors
    /// Returns [`CombatControlError`] for malformed input or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, CombatControlError> {
        let mut reader = Reader::new(input);
        let guid = Guid::read_full(&mut reader)?;
        let reaction = AiReaction::new(reader.read_u32_le()?);
        reader.finish()?;
        Ok(Self::new(guid, reaction))
    }

    /// Returns exact body length: twelve bytes.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, CombatControlError> {
        Ok(12)
    }

    /// Encodes full GUID followed by raw reaction.
    /// # Errors
    /// Returns [`CombatControlError`] if validation, checked sizing, or output allocation fails; no partial body escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, CombatControlError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.guid.value())?;
        writer.write_u32_le(self.reaction.value())?;
        Ok(writer.finish())
    }
}

/// Server melee-start notification (`SMSG_ATTACKSTART`, S→C, opcode `0x0143`).
///
/// Body: attacker and victim full little-endian GUIDs.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgAttackStart {
    attacker: Guid,
    victim: Guid,
}

impl SmsgAttackStart {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0143;

    /// Creates an attacker/victim pair.
    pub const fn new(attacker: Guid, victim: Guid) -> Self {
        Self { attacker, victim }
    }

    /// Returns attacker GUID.
    pub const fn attacker(&self) -> Guid {
        self.attacker
    }

    /// Returns victim GUID.
    pub const fn victim(&self) -> Guid {
        self.victim
    }

    /// Decodes exactly two full GUIDs.
    /// # Errors
    /// Returns [`CombatControlError`] for malformed input or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, CombatControlError> {
        let (attacker, victim) = decode_full_guid_pair(input)?;
        Ok(Self::new(attacker, victim))
    }

    /// Returns exact body length: sixteen bytes.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, CombatControlError> {
        Ok(16)
    }

    /// Encodes attacker and victim GUIDs.
    /// # Errors
    /// Returns [`CombatControlError`] if validation, checked sizing, or output allocation fails; no partial body escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, CombatControlError> {
        encode_full_guid_pair(self.attacker, self.victim)
    }
}

/// Server melee-stop notification (`SMSG_ATTACKSTOP`, S→C, opcode `0x0144`).
///
/// Body: packed attacker GUID, packed victim GUID, raw little-endian `u32`.
/// The final word is not interpreted as a boolean.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgAttackStop {
    attacker: Guid,
    victim: Guid,
    unknown: u32,
}

impl SmsgAttackStop {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0144;

    /// Creates a stop notification without assigning meaning to final word.
    pub const fn new(attacker: Guid, victim: Guid, unknown: u32) -> Self {
        Self {
            attacker,
            victim,
            unknown,
        }
    }

    /// Returns attacker GUID.
    pub const fn attacker(&self) -> Guid {
        self.attacker
    }

    /// Returns victim GUID.
    pub const fn victim(&self) -> Guid {
        self.victim
    }

    /// Returns final raw word.
    #[must_use]
    pub const fn unknown(&self) -> u32 {
        self.unknown
    }

    /// Decodes two packed GUIDs and one u32.
    /// # Errors
    /// Returns [`CombatControlError`] for malformed input or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, CombatControlError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }
    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, CombatControlError> {
        let attacker = Guid::read_packed(reader)?;
        let victim = Guid::read_packed(reader)?;
        let unknown = reader.read_u32_le()?;
        Ok(Self::new(attacker, victim, unknown))
    }

    /// Returns exact packed body length.
    /// # Errors
    /// Returns [`CombatControlError`] if validation or checked size arithmetic fails.
    pub fn encoded_body_len(&self) -> Result<usize, CombatControlError> {
        self.attacker
            .encoded_packed_len()
            .checked_add(self.victim.encoded_packed_len())
            .and_then(|length| length.checked_add(4))
            .ok_or(CombatControlError::LengthOverflow {
                field: "SMSG_ATTACKSTOP body",
            })
    }

    /// Encodes packed GUIDs and final raw word.
    /// # Errors
    /// Returns [`CombatControlError`] if validation, checked sizing, or output allocation fails; no partial body escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, CombatControlError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.attacker.write_packed(&mut writer)?;
        self.victim.write_packed(&mut writer)?;
        writer.write_u32_le(self.unknown)?;
        Ok(writer.finish())
    }
}

/// Empty server attack-result notification (`SMSG_ATTACKSWING_NOTINRANGE`,
/// S→C, opcode `0x0145`).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgAttackSwingNotInRange;

impl SmsgAttackSwingNotInRange {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0145;

    /// Decodes an empty body and rejects any byte.
    /// # Errors
    /// Returns [`CombatControlError`] for malformed input or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, CombatControlError> {
        decode_empty(input)?;
        Ok(Self)
    }

    /// Returns exact body length: zero bytes.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, CombatControlError> {
        Ok(0)
    }

    /// Encodes the empty body.
    /// # Errors
    /// Returns [`CombatControlError`] if validation, checked sizing, or output allocation fails; no partial body escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, CombatControlError> {
        Ok(encode_empty())
    }
}

/// Empty server attack-result notification (`SMSG_ATTACKSWING_BADFACING`,
/// S→C, opcode `0x0146`).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgAttackSwingBadFacing;

impl SmsgAttackSwingBadFacing {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0146;

    /// Decodes an empty body and rejects any byte.
    /// # Errors
    /// Returns [`CombatControlError`] for malformed input or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, CombatControlError> {
        decode_empty(input)?;
        Ok(Self)
    }

    /// Returns exact body length: zero bytes.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, CombatControlError> {
        Ok(0)
    }

    /// Encodes the empty body.
    /// # Errors
    /// Returns [`CombatControlError`] if validation, checked sizing, or output allocation fails; no partial body escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, CombatControlError> {
        Ok(encode_empty())
    }
}

/// Empty server attack-result notification (`SMSG_ATTACKSWING_DEADTARGET`,
/// S→C, opcode `0x0148`).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgAttackSwingDeadTarget;

impl SmsgAttackSwingDeadTarget {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0148;

    /// Decodes an empty body and rejects any byte.
    /// # Errors
    /// Returns [`CombatControlError`] for malformed input or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, CombatControlError> {
        decode_empty(input)?;
        Ok(Self)
    }

    /// Returns exact body length: zero bytes.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, CombatControlError> {
        Ok(0)
    }

    /// Encodes the empty body.
    /// # Errors
    /// Returns [`CombatControlError`] if validation, checked sizing, or output allocation fails; no partial body escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, CombatControlError> {
        Ok(encode_empty())
    }
}

/// Empty server combat-cancel notification (`SMSG_CANCEL_COMBAT`, S→C,
/// opcode `0x014E`).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgCancelCombat;

impl SmsgCancelCombat {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x014E;

    /// Decodes an empty body and rejects any byte.
    /// # Errors
    /// Returns [`CombatControlError`] for malformed input or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, CombatControlError> {
        decode_empty(input)?;
        Ok(Self)
    }

    /// Returns exact body length: zero bytes.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, CombatControlError> {
        Ok(0)
    }

    /// Encodes the empty body.
    /// # Errors
    /// Returns [`CombatControlError`] if validation, checked sizing, or output allocation fails; no partial body escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, CombatControlError> {
        Ok(encode_empty())
    }
}

/// Empty server attack-result notification (`SMSG_ATTACKSWING_CANT_ATTACK`,
/// S→C, opcode `0x0149`).
///
/// `AzerothCore` and `TrinityCore` send this as an empty packet. Native dispatch
/// routes `0x0148` and `0x0149` through a shared no-read branch; the separate
/// environmental-damage parser is selected only for `0x01FC`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgAttackSwingCantAttack;

impl SmsgAttackSwingCantAttack {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0149;

    /// Decodes an empty body and rejects any byte.
    /// # Errors
    /// Returns [`CombatControlError`] for malformed input or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, CombatControlError> {
        decode_empty(input)?;
        Ok(Self)
    }

    /// Returns exact body length: zero bytes.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, CombatControlError> {
        Ok(0)
    }

    /// Encodes the empty body.
    /// # Errors
    /// Returns [`CombatControlError`] if validation, checked sizing, or output allocation fails; no partial body escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, CombatControlError> {
        Ok(encode_empty())
    }
}

/// Attacker-state data accepted by the invariant-checking constructor.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct AttackerStateFields {
    /// Raw hit-info flags.
    pub hit_info: HitInfoFlags,
    /// Attacking unit.
    pub attacker: Guid,
    /// Target unit.
    pub target: Guid,
    /// Aggregate damage.
    pub total_damage: u32,
    /// Overkill value.
    pub overkill: u32,
    /// Per-school damage records.
    pub damage_infos: Vec<SubDamage>,
    /// Per-record absorb values when either absorb bit is set.
    pub absorb: Option<Vec<u32>>,
    /// Per-record resist values when either resist bit is set.
    pub resist: Option<Vec<u32>>,
    /// Victim state byte.
    pub victim_state: VictimState,
    /// First unknown raw word.
    pub unknown1: u32,
    /// Second unknown raw word.
    pub unknown2: u32,
    /// Blocked amount when the block bit is set.
    pub blocked_amount: Option<u32>,
    /// Rage-gain amount when its bit is set.
    pub rage_gain: Option<u32>,
    /// Native-client conditional tail selected by `UNK1`.
    pub unknown_tail: Option<UnknownHitInfoTail>,
}

/// Server attacker-state update (`SMSG_ATTACKERSTATEUPDATE`, S→C, opcode
/// `0x014A`).
///
/// Native layout: hit-info `u32`; two packed GUIDs; total/overkill `u32`s;
/// one-byte record count; `count` 12-byte records; per-record absorb and
/// resist arrays selected by any corresponding mask bit; victim-state byte;
/// two `u32`s; optional block, rage-gain, and `UNK1` tail. Source-defined
/// `UNK1` tail is `u32 + 10*f32 + u32`. Native handler attempts ten float
/// reads and a trailer read, matching the source-declared tail; it ignores read
/// failures, so this sequence alone does not establish strict EOF validity.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgAttackerStateUpdate {
    fields: AttackerStateFields,
}

impl SmsgAttackerStateUpdate {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x014A;

    /// Constructs a message only when all mask-selected fields and counts agree.
    /// # Errors
    /// Returns [`CombatControlError`] if conditional fields or counted arrays disagree.
    pub fn try_new(fields: AttackerStateFields) -> Result<Self, CombatControlError> {
        let mask = fields.hit_info.bits();
        let count = fields.damage_infos.len();
        if u8::try_from(count).is_err() {
            return Err(CombatControlError::CountOverflow {
                field: "damage_infos",
                actual: count,
            });
        }
        Self::validate_presence(
            mask,
            "absorb",
            fields.hit_info.selects_absorb(),
            fields.absorb.is_some(),
        )?;
        Self::validate_presence(
            mask,
            "resist",
            fields.hit_info.selects_resist(),
            fields.resist.is_some(),
        )?;
        Self::validate_presence(
            mask,
            "blocked_amount",
            fields.hit_info.selects_block(),
            fields.blocked_amount.is_some(),
        )?;
        Self::validate_presence(
            mask,
            "rage_gain",
            fields.hit_info.selects_rage_gain(),
            fields.rage_gain.is_some(),
        )?;
        Self::validate_presence(
            mask,
            "unknown_tail",
            fields.hit_info.selects_unknown_tail(),
            fields.unknown_tail.is_some(),
        )?;
        for (field, values) in [
            ("absorb", fields.absorb.as_ref()),
            ("resist", fields.resist.as_ref()),
        ] {
            if let Some(values) = values
                && values.len() != count
            {
                return Err(CombatControlError::CountMismatch {
                    field,
                    expected: count,
                    actual: values.len(),
                });
            }
        }
        Ok(Self { fields })
    }

    fn validate_presence(
        mask: u32,
        field: &'static str,
        selected: bool,
        present: bool,
    ) -> Result<(), CombatControlError> {
        if selected == present {
            Ok(())
        } else {
            Err(CombatControlError::ConditionalDataMismatch { field, mask })
        }
    }

    /// Returns read-only validated message fields.
    #[must_use]
    pub const fn fields(&self) -> &AttackerStateFields {
        &self.fields
    }

    /// Decodes complete native-client attacker-state layout.
    ///
    /// Count-derived byte feasibility is checked before any vector allocation
    /// or record iteration. Trailing bytes are rejected.
    /// # Errors
    /// Returns [`CombatControlError`] for malformed input or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, CombatControlError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, CombatControlError> {
        let hit_info = HitInfoFlags::from_bits(reader.read_u32_le()?);
        let attacker = Guid::read_packed(reader)?;
        let target = Guid::read_packed(reader)?;
        let total_damage = reader.read_u32_le()?;
        let overkill = reader.read_u32_le()?;
        let count = usize::from(reader.read_u8()?);
        let remainder = read_attacker_state_remainder(reader, hit_info, count)?;
        Self::try_new(AttackerStateFields {
            hit_info,
            attacker,
            target,
            total_damage,
            overkill,
            damage_infos: remainder.damage_infos,
            absorb: remainder.absorb,
            resist: remainder.resist,
            victim_state: remainder.victim_state,
            unknown1: remainder.unknown1,
            unknown2: remainder.unknown2,
            blocked_amount: remainder.blocked_amount,
            rage_gain: remainder.rage_gain,
            unknown_tail: remainder.unknown_tail,
        })
    }

    /// Returns exact checked body length.
    /// # Errors
    /// Returns [`CombatControlError`] if validation or checked size arithmetic fails.
    pub fn encoded_body_len(&self) -> Result<usize, CombatControlError> {
        validate_attacker_state_fields(&self.fields)?;
        let count = self.fields.damage_infos.len();
        let mut record_width = 12_usize;
        if self.fields.absorb.is_some() {
            record_width =
                record_width
                    .checked_add(4)
                    .ok_or(CombatControlError::LengthOverflow {
                        field: "attacker-state record width",
                    })?;
        }
        if self.fields.resist.is_some() {
            record_width =
                record_width
                    .checked_add(4)
                    .ok_or(CombatControlError::LengthOverflow {
                        field: "attacker-state record width",
                    })?;
        }
        let counted_bytes =
            count
                .checked_mul(record_width)
                .ok_or(CombatControlError::LengthOverflow {
                    field: "attacker-state counted records",
                })?;
        let mut suffix_bytes = 9_usize;
        if self.fields.blocked_amount.is_some() {
            suffix_bytes =
                suffix_bytes
                    .checked_add(4)
                    .ok_or(CombatControlError::LengthOverflow {
                        field: "attacker-state block suffix",
                    })?;
        }
        if self.fields.rage_gain.is_some() {
            suffix_bytes =
                suffix_bytes
                    .checked_add(4)
                    .ok_or(CombatControlError::LengthOverflow {
                        field: "attacker-state rage suffix",
                    })?;
        }
        if self.fields.unknown_tail.is_some() {
            suffix_bytes =
                suffix_bytes
                    .checked_add(48)
                    .ok_or(CombatControlError::LengthOverflow {
                        field: "attacker-state unknown tail",
                    })?;
        }
        4_usize
            .checked_add(self.fields.attacker.encoded_packed_len())
            .and_then(|length| length.checked_add(self.fields.target.encoded_packed_len()))
            .and_then(|length| length.checked_add(9))
            .and_then(|length| length.checked_add(counted_bytes))
            .and_then(|length| length.checked_add(suffix_bytes))
            .ok_or(CombatControlError::LengthOverflow {
                field: "attacker-state body",
            })
    }

    /// Encodes validated native-client layout into owned output.
    /// # Errors
    /// Returns [`CombatControlError`] if validation, checked sizing, or output allocation fails; no partial body escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, CombatControlError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        write_attacker_state_body(&mut writer, &self.fields)?;
        Ok(writer.finish())
    }
}

struct AttackerStateRemainder {
    damage_infos: Vec<SubDamage>,
    absorb: Option<Vec<u32>>,
    resist: Option<Vec<u32>>,
    victim_state: VictimState,
    unknown1: u32,
    unknown2: u32,
    blocked_amount: Option<u32>,
    rage_gain: Option<u32>,
    unknown_tail: Option<UnknownHitInfoTail>,
}

fn read_attacker_state_remainder(
    reader: &mut Reader<'_>,
    hit_info: HitInfoFlags,
    count: usize,
) -> Result<AttackerStateRemainder, CombatControlError> {
    let required = attacker_state_remainder_len(hit_info, count)?;
    let mut body = reader.subreader(required)?;
    let mut damage_infos = Vec::new();
    damage_infos
        .try_reserve_exact(count)
        .map_err(|source| CombatControlError::Allocation {
            field: "attacker-state damage records",
            source,
        })?;
    for _ in 0..count {
        damage_infos.push(SubDamage::new(
            body.read_u32_le()?,
            F32Bits::from_bits(body.read_u32_le()?),
            body.read_u32_le()?,
        ));
    }
    let absorb = if hit_info.selects_absorb() {
        Some(read_counted_u32(
            &mut body,
            count,
            "attacker-state absorb records",
        )?)
    } else {
        None
    };
    let resist = if hit_info.selects_resist() {
        Some(read_counted_u32(
            &mut body,
            count,
            "attacker-state resist records",
        )?)
    } else {
        None
    };
    let victim_state = VictimState::new(body.read_u8()?);
    let unknown1 = body.read_u32_le()?;
    let unknown2 = body.read_u32_le()?;
    let blocked_amount = if hit_info.selects_block() {
        Some(body.read_u32_le()?)
    } else {
        None
    };
    let rage_gain = if hit_info.selects_rage_gain() {
        Some(body.read_u32_le()?)
    } else {
        None
    };
    let unknown_tail = if hit_info.selects_unknown_tail() {
        let unknown = body.read_u32_le()?;
        let mut values = [F32Bits::from_bits(0); 10];
        for value in &mut values {
            *value = F32Bits::from_bits(body.read_u32_le()?);
        }
        Some(UnknownHitInfoTail::new(
            unknown,
            values,
            body.read_u32_le()?,
        ))
    } else {
        None
    };
    body.finish()?;
    Ok(AttackerStateRemainder {
        damage_infos,
        absorb,
        resist,
        victim_state,
        unknown1,
        unknown2,
        blocked_amount,
        rage_gain,
        unknown_tail,
    })
}

fn attacker_state_remainder_len(
    hit_info: HitInfoFlags,
    count: usize,
) -> Result<usize, CombatControlError> {
    let mut record_width = 12_usize;
    if hit_info.selects_absorb() {
        record_width = record_width
            .checked_add(4)
            .ok_or(CombatControlError::LengthOverflow {
                field: "attacker-state record width",
            })?;
    }
    if hit_info.selects_resist() {
        record_width = record_width
            .checked_add(4)
            .ok_or(CombatControlError::LengthOverflow {
                field: "attacker-state record width",
            })?;
    }
    let counted = count
        .checked_mul(record_width)
        .ok_or(CombatControlError::LengthOverflow {
            field: "attacker-state counted records",
        })?;
    let mut suffix = 9_usize;
    if hit_info.selects_block() {
        suffix = suffix
            .checked_add(4)
            .ok_or(CombatControlError::LengthOverflow {
                field: "attacker-state block suffix",
            })?;
    }
    if hit_info.selects_rage_gain() {
        suffix = suffix
            .checked_add(4)
            .ok_or(CombatControlError::LengthOverflow {
                field: "attacker-state rage suffix",
            })?;
    }
    if hit_info.selects_unknown_tail() {
        suffix = suffix
            .checked_add(48)
            .ok_or(CombatControlError::LengthOverflow {
                field: "attacker-state unknown tail",
            })?;
    }
    counted
        .checked_add(suffix)
        .ok_or(CombatControlError::LengthOverflow {
            field: "attacker-state remaining body",
        })
}

fn validate_attacker_state_fields(fields: &AttackerStateFields) -> Result<(), CombatControlError> {
    let count = fields.damage_infos.len();
    u8::try_from(count).map_err(|_| CombatControlError::CountOverflow {
        field: "damage_infos",
        actual: count,
    })?;
    let mask = fields.hit_info.bits();
    for (field, selected, present) in [
        (
            "absorb",
            fields.hit_info.selects_absorb(),
            fields.absorb.is_some(),
        ),
        (
            "resist",
            fields.hit_info.selects_resist(),
            fields.resist.is_some(),
        ),
        (
            "blocked_amount",
            fields.hit_info.selects_block(),
            fields.blocked_amount.is_some(),
        ),
        (
            "rage_gain",
            fields.hit_info.selects_rage_gain(),
            fields.rage_gain.is_some(),
        ),
        (
            "unknown_tail",
            fields.hit_info.selects_unknown_tail(),
            fields.unknown_tail.is_some(),
        ),
    ] {
        SmsgAttackerStateUpdate::validate_presence(mask, field, selected, present)?;
    }
    for (field, values) in [
        ("absorb", fields.absorb.as_ref()),
        ("resist", fields.resist.as_ref()),
    ] {
        if let Some(values) = values
            && values.len() != count
        {
            return Err(CombatControlError::CountMismatch {
                field,
                expected: count,
                actual: values.len(),
            });
        }
    }
    Ok(())
}

fn write_attacker_state_body(
    writer: &mut Writer,
    fields: &AttackerStateFields,
) -> Result<(), CombatControlError> {
    writer.write_u32_le(fields.hit_info.bits())?;
    fields.attacker.write_packed(writer)?;
    fields.target.write_packed(writer)?;
    writer.write_u32_le(fields.total_damage)?;
    writer.write_u32_le(fields.overkill)?;
    writer.write_u8(u8::try_from(fields.damage_infos.len()).map_err(|_| {
        CombatControlError::CountOverflow {
            field: "damage_infos",
            actual: fields.damage_infos.len(),
        }
    })?)?;
    for record in &fields.damage_infos {
        writer.write_u32_le(record.school_mask())?;
        writer.write_u32_le(record.damage_bits().bits())?;
        writer.write_u32_le(record.damage())?;
    }
    for values in [fields.absorb.as_ref(), fields.resist.as_ref()]
        .into_iter()
        .flatten()
    {
        for value in values {
            writer.write_u32_le(*value)?;
        }
    }
    writer.write_u8(fields.victim_state.value())?;
    writer.write_u32_le(fields.unknown1)?;
    writer.write_u32_le(fields.unknown2)?;
    if let Some(value) = fields.blocked_amount {
        writer.write_u32_le(value)?;
    }
    if let Some(value) = fields.rage_gain {
        writer.write_u32_le(value)?;
    }
    if let Some(tail) = fields.unknown_tail {
        writer.write_u32_le(tail.unknown())?;
        for value in tail.values() {
            writer.write_u32_le(value.bits())?;
        }
        writer.write_u32_le(tail.trailer())?;
    }
    Ok(())
}

fn read_counted_u32(
    reader: &mut Reader<'_>,
    count: usize,
    field: &'static str,
) -> Result<Vec<u32>, CombatControlError> {
    let mut values = Vec::new();
    values
        .try_reserve_exact(count)
        .map_err(|source| CombatControlError::Allocation { field, source })?;
    for _ in 0..count {
        values.push(reader.read_u32_le()?);
    }
    Ok(values)
}
