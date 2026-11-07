//! Reviewed build-12340 gameobject interaction and notification bodies.
//!
//! Full GUIDs are eight little-endian bytes; destructible-building records use
//! three packed GUIDs. Distinct same-width ID newtypes preserve all raw `u32`
//! values without mixing namespaces. Damage bits remain raw. Area-trigger
//! message text is counted raw bytes with a required final NUL; no UTF-8 or
//! application-size policy is imposed. Decoders consume complete bodies and
//! reject trailing bytes. Encoders return owned bodies and expose no partial
//! output on error.

pub use self::error::GameObjectError;
use crate::codec::WriteError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{Guid, WireSizedNul};

mod error;

/// Lossless raw `u32` identifier for gameobject custom-animation notifications.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[must_use]
pub struct GameObjectAnimationId(u32);

impl GameObjectAnimationId {
    /// Constructs an animation identifier without validating a catalog range.
    pub const fn new(value: u32) -> Self {
        Self(value)
    }

    /// Returns the raw animation identifier.
    #[must_use]
    pub const fn value(self) -> u32 {
        self.0
    }
}

/// Lossless raw `u32` identifier for client area-trigger notifications.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[must_use]
pub struct AreaTriggerId(u32);

impl AreaTriggerId {
    /// Constructs an area-trigger identifier without DBC validation.
    pub const fn new(value: u32) -> Self {
        Self(value)
    }

    /// Returns the raw area-trigger identifier.
    #[must_use]
    pub const fn value(self) -> u32 {
        self.0
    }
}

/// Lossless raw `u32` identifier for object-sound notifications.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[must_use]
pub struct ObjectSoundId(u32);

impl ObjectSoundId {
    /// Constructs a sound identifier without catalog validation.
    pub const fn new(value: u32) -> Self {
        Self(value)
    }

    /// Returns the raw sound identifier.
    #[must_use]
    pub const fn value(self) -> u32 {
        self.0
    }
}

/// Lossless raw `u32` identifier for the spell field in destructible-building
/// damage notifications.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[must_use]
pub struct SpellId(u32);

impl SpellId {
    /// Constructs a spell identifier without spell-catalog validation.
    pub const fn new(value: u32) -> Self {
        Self(value)
    }

    /// Returns the raw spell identifier.
    #[must_use]
    pub const fn value(self) -> u32 {
        self.0
    }
}

/// Client gameobject-use request (`CMSG_GAMEOBJ_USE`, C→S, opcode `0x00B1`).
///
/// Body: one full little-endian `u64` GUID.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgGameObjectUse {
    guid: Guid,
}

impl CmsgGameObjectUse {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x00B1;

    /// Constructs a request from any raw GUID value.
    ///
    /// # Errors
    /// Currently infallible; every raw GUID is wire-representable.
    pub const fn try_new(guid: Guid) -> Result<Self, GameObjectError> {
        Ok(Self { guid })
    }

    /// Returns the full object GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }

    /// Decodes exactly one full GUID body.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GameObjectError> {
        let mut reader = Reader::new(input);
        let guid = Guid::read_full(&mut reader)?;
        reader.finish()?;
        Self::try_new(guid)
    }

    /// Returns exact body length: eight bytes.
    ///
    /// # Errors
    /// This fixed-size observation currently cannot fail.
    pub const fn encoded_body_len(&self) -> Result<usize, GameObjectError> {
        Ok(8)
    }

    /// Encodes the full GUID as eight little-endian bytes.
    ///
    /// # Errors
    /// Returns output allocation or write errors; no partial body escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, GameObjectError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.guid.value())?;
        Ok(writer.finish())
    }
}

/// Client gameobject report-use request (`CMSG_GAMEOBJ_REPORT_USE`, C→S,
/// opcode `0x0481`).
///
/// Body: one full little-endian `u64` GUID.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgGameObjectReportUse {
    guid: Guid,
}

impl CmsgGameObjectReportUse {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0481;

    /// Constructs a request from any raw GUID value.
    ///
    /// # Errors
    /// Currently infallible; every raw GUID is wire-representable.
    pub const fn try_new(guid: Guid) -> Result<Self, GameObjectError> {
        Ok(Self { guid })
    }

    /// Returns the full object GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }

    /// Decodes exactly one full GUID body.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GameObjectError> {
        let mut reader = Reader::new(input);
        let guid = Guid::read_full(&mut reader)?;
        reader.finish()?;
        Self::try_new(guid)
    }

    /// Returns exact body length: eight bytes.
    ///
    /// # Errors
    /// This fixed-size observation currently cannot fail.
    pub const fn encoded_body_len(&self) -> Result<usize, GameObjectError> {
        Ok(8)
    }

    /// Encodes the full GUID as eight little-endian bytes.
    ///
    /// # Errors
    /// Returns output allocation or write errors; no partial body escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, GameObjectError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.guid.value())?;
        Ok(writer.finish())
    }
}

/// Server custom-animation notification (`SMSG_GAMEOBJECT_CUSTOM_ANIM`,
/// S→C, opcode `0x00B3`).
///
/// Body: full GUID, then raw little-endian `u32` animation ID. Client animation
/// handling may ignore IDs outside its known set; codec preserves all values in
/// [`GameObjectAnimationId`].
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgGameObjectCustomAnimation {
    guid: Guid,
    animation_id: GameObjectAnimationId,
}

impl SmsgGameObjectCustomAnimation {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x00B3;

    /// Constructs a notification without filtering animation IDs.
    ///
    /// # Errors
    /// Currently infallible; every GUID and animation ID is wire-representable.
    pub const fn try_new(
        guid: Guid,
        animation_id: GameObjectAnimationId,
    ) -> Result<Self, GameObjectError> {
        Ok(Self { guid, animation_id })
    }

    /// Returns the object GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }

    /// Returns the lossless animation ID.
    pub const fn animation_id(&self) -> GameObjectAnimationId {
        self.animation_id
    }

    /// Decodes exactly a full GUID and raw little-endian animation ID.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GameObjectError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, GameObjectError> {
        let guid = Guid::read_full(reader)?;
        let animation_id = GameObjectAnimationId::new(reader.read_u32_le()?);
        Self::try_new(guid, animation_id)
    }

    /// Returns exact body length: twelve bytes.
    ///
    /// # Errors
    /// This fixed-size observation currently cannot fail.
    pub const fn encoded_body_len(&self) -> Result<usize, GameObjectError> {
        Ok(12)
    }

    /// Encodes full GUID followed by raw little-endian animation ID.
    ///
    /// # Errors
    /// Returns output allocation or write errors; no partial body escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, GameObjectError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.guid.value())?;
        writer.write_u32_le(self.animation_id.value())?;
        Ok(writer.finish())
    }
}

/// Client area-trigger notification (`CMSG_AREATRIGGER`, C→S, opcode
/// `0x00B4`).
///
/// Body: one raw little-endian `u32` trigger ID.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgAreaTrigger {
    trigger_id: AreaTriggerId,
}

impl CmsgAreaTrigger {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x00B4;

    /// Constructs a request from any lossless area-trigger ID.
    ///
    /// # Errors
    /// Currently infallible; every `u32` area-trigger ID is wire-representable.
    pub const fn try_new(trigger_id: AreaTriggerId) -> Result<Self, GameObjectError> {
        Ok(Self { trigger_id })
    }

    /// Returns the lossless area-trigger ID.
    pub const fn trigger_id(&self) -> AreaTriggerId {
        self.trigger_id
    }

    /// Decodes exactly one little-endian `u32`.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GameObjectError> {
        let mut reader = Reader::new(input);
        let trigger_id = AreaTriggerId::new(reader.read_u32_le()?);
        reader.finish()?;
        Self::try_new(trigger_id)
    }

    /// Returns exact body length: four bytes.
    ///
    /// # Errors
    /// This fixed-size observation currently cannot fail.
    pub const fn encoded_body_len(&self) -> Result<usize, GameObjectError> {
        Ok(4)
    }

    /// Encodes the trigger ID as little-endian `u32`.
    ///
    /// # Errors
    /// Returns output allocation or write errors; no partial body escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, GameObjectError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.trigger_id.value())?;
        Ok(writer.finish())
    }
}

/// Server page-text notification (`SMSG_GAMEOBJECT_PAGETEXT`, S→C,
/// opcode `0x01DF`).
///
/// Body: one full little-endian `u64` GUID.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgGameObjectPageText {
    guid: Guid,
}

impl SmsgGameObjectPageText {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x01DF;

    /// Constructs a notification from any raw GUID value.
    ///
    /// # Errors
    /// Currently infallible; every raw GUID is wire-representable.
    pub const fn try_new(guid: Guid) -> Result<Self, GameObjectError> {
        Ok(Self { guid })
    }

    /// Returns the full object GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }

    /// Decodes exactly one full GUID body.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GameObjectError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, GameObjectError> {
        Self::try_new(Guid::read_full(reader)?)
    }

    /// Returns exact body length: eight bytes.
    ///
    /// # Errors
    /// This fixed-size observation currently cannot fail.
    pub const fn encoded_body_len(&self) -> Result<usize, GameObjectError> {
        Ok(8)
    }

    /// Encodes the full GUID as eight little-endian bytes.
    ///
    /// # Errors
    /// Returns output allocation or write errors; no partial body escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, GameObjectError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.guid.value())?;
        Ok(writer.finish())
    }
}

/// Server despawn-animation notification (`SMSG_GAMEOBJECT_DESPAWN_ANIM`,
/// S→C, opcode `0x0215`).
///
/// Body: one full little-endian `u64` GUID.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgGameObjectDespawnAnimation {
    guid: Guid,
}

impl SmsgGameObjectDespawnAnimation {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0215;

    /// Constructs a notification from any raw GUID value.
    ///
    /// # Errors
    /// Currently infallible; every raw GUID is wire-representable.
    pub const fn try_new(guid: Guid) -> Result<Self, GameObjectError> {
        Ok(Self { guid })
    }

    /// Returns the full object GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }

    /// Decodes exactly one full GUID body.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GameObjectError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, GameObjectError> {
        Self::try_new(Guid::read_full(reader)?)
    }

    /// Returns exact body length: eight bytes.
    ///
    /// # Errors
    /// This fixed-size observation currently cannot fail.
    pub const fn encoded_body_len(&self) -> Result<usize, GameObjectError> {
        Ok(8)
    }

    /// Encodes the full GUID as eight little-endian bytes.
    ///
    /// # Errors
    /// Returns output allocation or write errors; no partial body escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, GameObjectError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.guid.value())?;
        Ok(writer.finish())
    }
}

/// Server object-sound notification (`SMSG_PLAY_OBJECT_SOUND`, S→C,
/// opcode `0x0278`).
///
/// Body: raw little-endian `u32` sound ID followed by one full GUID.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgPlayObjectSound {
    sound_id: ObjectSoundId,
    guid: Guid,
}

impl SmsgPlayObjectSound {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0278;

    /// Constructs a notification without filtering sound IDs.
    ///
    /// # Errors
    /// Currently infallible; every `u32` sound ID and GUID is wire-representable.
    pub const fn try_new(sound_id: ObjectSoundId, guid: Guid) -> Result<Self, GameObjectError> {
        Ok(Self { sound_id, guid })
    }

    /// Returns the lossless object-sound ID.
    pub const fn sound_id(&self) -> ObjectSoundId {
        self.sound_id
    }

    /// Returns the source object GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }

    /// Decodes exactly a raw little-endian sound ID and full GUID.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GameObjectError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, GameObjectError> {
        let sound_id = ObjectSoundId::new(reader.read_u32_le()?);
        let guid = Guid::read_full(reader)?;
        Self::try_new(sound_id, guid)
    }

    /// Returns exact body length: twelve bytes.
    ///
    /// # Errors
    /// This fixed-size observation currently cannot fail.
    pub const fn encoded_body_len(&self) -> Result<usize, GameObjectError> {
        Ok(12)
    }

    /// Encodes sound ID followed by full GUID.
    ///
    /// # Errors
    /// Returns output allocation or write errors; no partial body escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, GameObjectError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.sound_id.value())?;
        writer.write_u64_le(self.guid.value())?;
        Ok(writer.finish())
    }
}

/// Server gameobject reset-state notification (`SMSG_GAMEOBJECT_RESET_STATE`,
/// S→C, opcode `0x02A7`).
///
/// The pinned `wow_messages` declaration is tagged Vanilla-only, but the native
/// build-12340 client registers this receiver and reads a full GUID. Body: one
/// full little-endian `u64` GUID.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgGameObjectResetState {
    guid: Guid,
}

impl SmsgGameObjectResetState {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x02A7;

    /// Constructs a notification from any raw GUID value.
    ///
    /// # Errors
    /// Currently infallible; every raw GUID is wire-representable.
    pub const fn try_new(guid: Guid) -> Result<Self, GameObjectError> {
        Ok(Self { guid })
    }

    /// Returns the full object GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }

    /// Decodes exactly one full GUID body.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GameObjectError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, GameObjectError> {
        Self::try_new(Guid::read_full(reader)?)
    }

    /// Returns exact body length: eight bytes.
    ///
    /// # Errors
    /// This fixed-size observation currently cannot fail.
    pub const fn encoded_body_len(&self) -> Result<usize, GameObjectError> {
        Ok(8)
    }

    /// Encodes the full GUID as eight little-endian bytes.
    ///
    /// # Errors
    /// Returns output allocation or write errors; no partial body escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, GameObjectError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.guid.value())?;
        Ok(writer.finish())
    }
}

/// Server destructible-building notification
/// (`SMSG_DESTRUCTIBLE_BUILDING_DAMAGE`, S→C, opcode `0x0032`).
///
/// Body: three packed GUIDs (`building`, `attacker`, `player`), then signed
/// little-endian `i32` wire `change` and raw `u32` spell ID. `AzerothCore` writes
/// the negation of its `GameObject::ModifyHealth` argument; this field is not
/// converted to that argument. The native handler compares the wire value as
/// signed and negates it on one branch. Codec preserves all values without
/// assigning gameplay meaning or restrictions.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgDestructibleBuildingDamage {
    building: Guid,
    attacker: Guid,
    player: Guid,
    change: i32,
    spell_id: SpellId,
}

impl SmsgDestructibleBuildingDamage {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0032;

    /// Constructs a notification from GUIDs, signed wire `change`, and lossless spell ID.
    ///
    /// # Errors
    /// Currently infallible; all fields preserve their full wire value ranges.
    pub const fn try_new(
        building: Guid,
        attacker: Guid,
        player: Guid,
        change: i32,
        spell_id: SpellId,
    ) -> Result<Self, GameObjectError> {
        Ok(Self {
            building,
            attacker,
            player,
            change,
            spell_id,
        })
    }

    /// Returns the building GUID.
    pub const fn building(&self) -> Guid {
        self.building
    }

    /// Returns the attacker/healer GUID.
    pub const fn attacker(&self) -> Guid {
        self.attacker
    }

    /// Returns the associated player GUID.
    pub const fn player(&self) -> Guid {
        self.player
    }

    /// Returns the signed wire `change` value, without application-level conversion.
    #[must_use]
    pub const fn change(&self) -> i32 {
        self.change
    }

    /// Returns the lossless spell ID.
    pub const fn spell_id(&self) -> SpellId {
        self.spell_id
    }

    /// Decodes three packed GUIDs followed by signed little-endian wire
    /// `i32 change` and raw little-endian `u32 spell_id`.
    ///
    /// Selected zero GUID octets are accepted by the shared primitive; encoding
    /// canonicalizes them by omitting zero octets.
    ///
    /// # Errors
    /// Returns truncation, packed-GUID, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GameObjectError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, GameObjectError> {
        let building = Guid::read_packed(reader)?;
        let attacker = Guid::read_packed(reader)?;
        let player = Guid::read_packed(reader)?;
        let change = reader.read_i32_le()?;
        let spell_id = SpellId::new(reader.read_u32_le()?);
        Self::try_new(building, attacker, player, change, spell_id)
    }

    /// Returns exact canonical length for three packed GUIDs and two `u32`s.
    ///
    /// # Errors
    /// Returns checked length overflow.
    pub fn encoded_body_len(&self) -> Result<usize, GameObjectError> {
        self.building
            .encoded_packed_len()
            .checked_add(self.attacker.encoded_packed_len())
            .and_then(|length| length.checked_add(self.player.encoded_packed_len()))
            .and_then(|length| length.checked_add(8))
            .ok_or(GameObjectError::Write(WriteError::LengthOverflow {
                field: "destructible-building damage body",
            }))
    }

    /// Encodes canonical packed GUIDs followed by signed wire `change` and raw `spell_id`.
    ///
    /// # Errors
    /// Returns allocation, write, or packed-GUID errors; no partial body escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, GameObjectError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.building.write_packed(&mut writer)?;
        self.attacker.write_packed(&mut writer)?;
        self.player.write_packed(&mut writer)?;
        writer.write_i32_le(self.change)?;
        writer.write_u32_le(self.spell_id.value())?;
        Ok(writer.finish())
    }
}

/// Server area-trigger message (`SMSG_AREA_TRIGGER_MESSAGE`, S→C,
/// opcode `0x02B8`).
///
/// Body: little-endian `u32` byte count including one required final NUL,
/// followed by exactly that many bytes. Content is raw bytes; no UTF-8 or
/// arbitrary text cap is imposed. The native consumer treats content as a C
/// string after consuming the counted span.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgAreaTriggerMessage {
    message: WireSizedNul,
}

impl SmsgAreaTriggerMessage {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x02B8;

    /// Constructs a notification from validated counted-NUL bytes.
    ///
    /// # Errors
    /// Currently infallible; `WireSizedNul` already guarantees a representable count.
    pub const fn try_new(message: WireSizedNul) -> Result<Self, GameObjectError> {
        Ok(Self { message })
    }

    /// Returns the counted message bytes, excluding the final NUL.
    #[must_use]
    pub const fn message(&self) -> &WireSizedNul {
        &self.message
    }

    /// Decodes the exact u32-counted final-NUL span.
    ///
    /// The declared span is checked against input before allocation. The
    /// decoder accepts all representable counts that fit the supplied slice;
    /// this codec adds no fixed text-size limit.
    ///
    /// # Errors
    /// Returns truncation, zero-count, invalid-terminator, allocation, or
    /// trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GameObjectError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, GameObjectError> {
        Self::try_new(WireSizedNul::read_u32_nul_with_minimum_remaining(
            reader, 0,
        )?)
    }

    /// Returns exact body length including count and final NUL.
    ///
    /// # Errors
    /// This observation currently cannot fail because `WireSizedNul` stores a
    /// validated `u32`-representable byte span.
    pub const fn encoded_body_len(&self) -> Result<usize, GameObjectError> {
        Ok(self.message.encoded_u32_nul_len())
    }

    /// Encodes the u32 count and exact validated byte span.
    ///
    /// # Errors
    /// Returns allocation or write errors; the primitive returns no partial
    /// body on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, GameObjectError> {
        self.message
            .encode_u32_nul()
            .map_err(GameObjectError::Primitive)
    }
}
