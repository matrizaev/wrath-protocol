//! Build-12340 character-screen and character-service message bodies.
//!
//! These codecs validate byte structure only. They preserve numeric race,
//! class, appearance, result, map, and flag values without applying gameplay,
//! entitlement, identity, or character-count policy. Complete body decoders
//! reject trailing bytes; world framing and socket ownership are separate.
//!
//! # Body layouts and bounds
//!
//! Integers and raw float words are little-endian. `N` denotes the number of
//! raw name/date octets excluding the required NUL; strings need not be UTF-8.
//! No application name-length or character-count limit is imposed here.
//!
//! | Message(s) | Exact body bytes |
//! | --- | --- |
//! | `CmsgCharCreate` | `N + 10`: name/NUL and nine raw identity/appearance/outfit bytes |
//! | `CmsgCharEnum`, `SmsgInvalidPromotionCode`, `SmsgEnableBarberShop` | `0` |
//! | `CmsgCharDelete`, `CmsgPlayerLogin` | `8`: full GUID |
//! | `SmsgCharCreate`, `SmsgCharDelete`, `SmsgCharacterLoginFailed` | `1`: raw result |
//! | `SmsgCharEnum` | `1 + sum(270 + N)`: u8 count, then records |
//! | `SmsgLoginVerifyWorld` | `20`: map u32 and four float words |
//! | `CmsgCharRename` | `N + 9`: GUID and name/NUL |
//! | `SmsgCharRename` | `1` on nonzero result; `N + 10` on zero result |
//! | `SmsgRealmSplit` | `N + 9`: realm/state u32 words and date/NUL |
//! | `CmsgRealmSplit`, `SmsgBarberShopResult` | `4`: raw word |
//! | `CmsgAlterAppearance` | `12`: three appearance u32 words |
//! | `CmsgCharCustomize` | `N + 15`: GUID, name/NUL, six appearance bytes |
//! | `SmsgCharCustomize` | `1` on nonzero result; `N + 16` on zero result |
//! | `CmsgCharFactionChange`, `CmsgCharRaceChange` | `N + 16`: GUID, name/NUL, seven identifiers |
//! | `SmsgCharFactionChange` | `1` on nonzero result; `N + 17` on zero result |
//!
//! Enumeration checks count feasibility before reserving or iterating. Each
//! record has exactly 23 nine-byte equipment entries, never a separate equipment
//! count. Service constructors couple result and success-data presence; request
//! and reply appearance orders are distinct. Native empty-body handlers do not
//! establish native trailing-byte rejection; strict EOF is this API's contract.
//!
//! # Failure effects
//!
//! Decoding borrows input without modifying it and returns no partial message.
//! Encoding calculates sizes and builds output privately; errors expose no
//! partial buffer and leave the message unchanged. No caller-owned reader,
//! writer, output buffer, or header-cipher state is advanced by these codecs.

pub use self::alter_appearance::CmsgAlterAppearance;
pub use self::barber_shop_enable::SmsgEnableBarberShop;
pub use self::barber_shop_result::SmsgBarberShopResult;
pub use self::create_request::{CmsgCharCreate, CmsgCharCreateFields};
pub use self::create_result::SmsgCharCreate;
pub use self::customize_request::CmsgCharCustomize;
pub use self::customize_result::{
    CharacterCustomizeData, CharacterCustomizeDataFields, SmsgCharCustomize,
};
pub use self::delete_request::CmsgCharDelete;
pub use self::delete_result::SmsgCharDelete;
pub use self::enumeration::SmsgCharEnum;
pub use self::enumeration_request::CmsgCharEnum;
pub use self::error::CharacterError;
pub use self::faction_change_request::{CharacterFactionChangeFields, CmsgCharFactionChange};
pub use self::faction_change_result::{
    CharacterFactionChangeData, CharacterFactionChangeDataFields, SmsgCharFactionChange,
};
pub use self::invalid_promotion_code::SmsgInvalidPromotionCode;
pub use self::login_failed::SmsgCharacterLoginFailed;
pub use self::login_verify_world::SmsgLoginVerifyWorld;
pub use self::player_login::CmsgPlayerLogin;
pub use self::race_change_request::CmsgCharRaceChange;
pub use self::realm_split::SmsgRealmSplit;
pub use self::realm_split_request::CmsgRealmSplit;
pub use self::rename_request::CmsgCharRename;
pub use self::rename_result::{CharacterRenameData, SmsgCharRename};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{F32Bits, Guid, Vector3, WireCString};

mod alter_appearance;
mod barber_shop_enable;
mod barber_shop_result;
mod create_request;
mod create_result;
mod customize_request;
mod customize_result;
mod delete_request;
mod delete_result;
mod enumeration;
mod enumeration_request;
mod error;
mod faction_change_request;
mod faction_change_result;
mod invalid_promotion_code;
mod login_failed;
mod login_verify_world;
mod player_login;
mod race_change_request;
mod realm_split;
mod realm_split_request;
mod rename_request;
mod rename_result;

/// Exactly 23 Wrath character-enumeration equipment slots.
pub const CHARACTER_EQUIPMENT_SLOTS: usize = 23;
const CHARACTER_RECORD_MINIMUM_BYTES: usize = 270;
const CHARACTER_RECORD_FIXED_BYTES: usize = 269;

fn decode_with<T>(
    input: &[u8],
    parse: impl FnOnce(&mut Reader<'_>) -> Result<T, CharacterError>,
) -> Result<T, CharacterError> {
    let mut reader = Reader::new(input);
    let value = parse(&mut reader)?;
    reader.finish()?;
    Ok(value)
}

fn encode_with(
    capacity: usize,
    write: impl FnOnce(&mut Writer) -> Result<(), CharacterError>,
) -> Result<Vec<u8>, CharacterError> {
    let mut writer = Writer::with_capacity(capacity)?;
    write(&mut writer)?;
    Ok(writer.finish())
}

fn read_c_string(reader: &mut Reader<'_>) -> Result<WireCString, CharacterError> {
    WireCString::try_from_bytes(reader.c_string()?).map_err(CharacterError::from)
}

fn write_c_string(value: &WireCString, writer: &mut Writer) -> Result<(), CharacterError> {
    writer.write_bytes(value.as_bytes())?;
    writer.write_u8(0)?;
    Ok(())
}

fn c_string_len(value: &WireCString) -> Result<usize, CharacterError> {
    value.encoded_nul_len().map_err(CharacterError::from)
}

fn add_len(left: usize, right: usize, field: &'static str) -> Result<usize, CharacterError> {
    left.checked_add(right)
        .ok_or(CharacterError::LengthOverflow { field })
}

fn validate_service_tail(
    result: CharacterServiceResult,
    has_data: bool,
) -> Result<(), CharacterError> {
    if result.is_success() != has_data {
        return Err(CharacterError::ServiceTailMismatch {
            result: result.value(),
            has_data,
        });
    }
    Ok(())
}

/// Raw one-byte result selector used by character-service replies.
///
/// Zero selects the reviewed success tail. Every nonzero byte selects the
/// no-tail failure shape; unknown values are retained instead of rejected.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CharacterServiceResult(u8);

impl CharacterServiceResult {
    /// Constructs a lossless raw character-service result value.
    pub const fn new(value: u8) -> Self {
        Self(value)
    }

    /// Returns the exact result byte.
    #[must_use]
    pub const fn value(self) -> u8 {
        self.0
    }

    /// Returns whether this result selects the success-only character tail.
    #[must_use]
    pub const fn is_success(self) -> bool {
        self.0 == 0
    }
}

/// One Wrath character equipment display record.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CharacterEquipment {
    display_id: u32,
    inventory_type: u8,
    enchantment: u32,
}

impl CharacterEquipment {
    /// Constructs a record from its raw display, inventory, and enchantment values.
    pub const fn new(display_id: u32, inventory_type: u8, enchantment: u32) -> Self {
        Self {
            display_id,
            inventory_type,
            enchantment,
        }
    }

    /// Returns the raw display identifier.
    #[must_use]
    pub const fn display_id(self) -> u32 {
        self.display_id
    }

    /// Returns the raw inventory type byte.
    #[must_use]
    pub const fn inventory_type(self) -> u8 {
        self.inventory_type
    }

    /// Returns the raw enchantment word.
    #[must_use]
    pub const fn enchantment(self) -> u32 {
        self.enchantment
    }

    fn read(reader: &mut Reader<'_>) -> Result<Self, CharacterError> {
        Ok(Self::new(
            reader.read_u32_le()?,
            reader.read_u8()?,
            reader.read_u32_le()?,
        ))
    }

    fn write(self, writer: &mut Writer) -> Result<(), CharacterError> {
        writer.write_u32_le(self.display_id)?;
        writer.write_u8(self.inventory_type)?;
        writer.write_u32_le(self.enchantment)?;
        Ok(())
    }
}

/// Owned input fields for constructing one character-enumeration record.
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct CharacterRecordFields {
    /// Full 64-bit character GUID.
    pub guid: Guid,
    /// Raw NUL-terminated name bytes, excluding the terminator.
    pub name: WireCString,
    /// Raw race identifier.
    pub race: u8,
    /// Raw class identifier.
    pub class: u8,
    /// Raw gender identifier.
    pub gender: u8,
    /// Raw skin identifier.
    pub skin: u8,
    /// Raw face identifier.
    pub face: u8,
    /// Raw hair-style identifier.
    pub hair_style: u8,
    /// Raw hair-color identifier.
    pub hair_color: u8,
    /// Raw facial-hair identifier.
    pub facial_hair: u8,
    /// Raw character level byte.
    pub level: u8,
    /// Raw area identifier.
    pub area: u32,
    /// Raw map identifier.
    pub map: u32,
    /// Raw position words in x/y/z order.
    pub position: Vector3,
    /// Guild identifier.
    pub guild_id: u32,
    /// Character flag mask, including unknown bits.
    pub flags: u32,
    /// Character recustomization flag mask, including unknown bits.
    pub recustomization_flags: u32,
    /// Raw first-login byte.
    pub first_login: u8,
    /// Pet display identifier.
    pub pet_display_id: u32,
    /// Pet level word.
    pub pet_level: u32,
    /// Raw pet-family identifier.
    pub pet_family: u32,
    /// Exactly 23 equipment records in native order.
    pub equipment: [CharacterEquipment; CHARACTER_EQUIPMENT_SLOTS],
}

/// One fully decoded Wrath character-enumeration record.
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct CharacterRecord {
    fields: CharacterRecordFields,
}

impl CharacterRecord {
    /// Constructs a record from already validated wire primitives and 23 slots.
    pub const fn new(fields: CharacterRecordFields) -> Self {
        Self { fields }
    }

    /// Returns the full character GUID.
    pub const fn guid(&self) -> Guid {
        self.fields.guid
    }
    /// Returns the raw name bytes excluding NUL.
    #[must_use]
    pub fn name(&self) -> &WireCString {
        &self.fields.name
    }
    /// Returns the raw race identifier.
    #[must_use]
    pub const fn race(&self) -> u8 {
        self.fields.race
    }
    /// Returns the raw class identifier.
    #[must_use]
    pub const fn class(&self) -> u8 {
        self.fields.class
    }
    /// Returns the raw gender identifier.
    #[must_use]
    pub const fn gender(&self) -> u8 {
        self.fields.gender
    }
    /// Returns the raw skin identifier.
    #[must_use]
    pub const fn skin(&self) -> u8 {
        self.fields.skin
    }
    /// Returns the raw face identifier.
    #[must_use]
    pub const fn face(&self) -> u8 {
        self.fields.face
    }
    /// Returns the raw hair-style identifier.
    #[must_use]
    pub const fn hair_style(&self) -> u8 {
        self.fields.hair_style
    }
    /// Returns the raw hair-color identifier.
    #[must_use]
    pub const fn hair_color(&self) -> u8 {
        self.fields.hair_color
    }
    /// Returns the raw facial-hair identifier.
    #[must_use]
    pub const fn facial_hair(&self) -> u8 {
        self.fields.facial_hair
    }
    /// Returns the raw level byte.
    #[must_use]
    pub const fn level(&self) -> u8 {
        self.fields.level
    }
    /// Returns the raw area identifier.
    #[must_use]
    pub const fn area(&self) -> u32 {
        self.fields.area
    }
    /// Returns the raw map identifier.
    #[must_use]
    pub const fn map(&self) -> u32 {
        self.fields.map
    }
    /// Returns the raw x/y/z position words.
    pub const fn position(&self) -> Vector3 {
        self.fields.position
    }
    /// Returns the guild identifier.
    #[must_use]
    pub const fn guild_id(&self) -> u32 {
        self.fields.guild_id
    }
    /// Returns the complete character flag mask.
    #[must_use]
    pub const fn flags(&self) -> u32 {
        self.fields.flags
    }
    /// Returns the complete recustomization flag mask.
    #[must_use]
    pub const fn recustomization_flags(&self) -> u32 {
        self.fields.recustomization_flags
    }
    /// Returns the raw first-login byte.
    #[must_use]
    pub const fn first_login(&self) -> u8 {
        self.fields.first_login
    }
    /// Returns the pet display identifier.
    #[must_use]
    pub const fn pet_display_id(&self) -> u32 {
        self.fields.pet_display_id
    }
    /// Returns the pet level word.
    #[must_use]
    pub const fn pet_level(&self) -> u32 {
        self.fields.pet_level
    }
    /// Returns the raw pet-family identifier.
    #[must_use]
    pub const fn pet_family(&self) -> u32 {
        self.fields.pet_family
    }
    /// Returns the 23 equipment records in wire order.
    #[must_use]
    pub const fn equipment(&self) -> &[CharacterEquipment; CHARACTER_EQUIPMENT_SLOTS] {
        &self.fields.equipment
    }

    /// Returns this record's exact encoded body size.
    ///
    /// # Errors
    ///
    /// Returns [`CharacterError`] if the checked encoded size cannot be represented.
    pub fn encoded_body_len(&self) -> Result<usize, CharacterError> {
        add_len(
            CHARACTER_RECORD_FIXED_BYTES,
            c_string_len(&self.fields.name)?,
            "character record",
        )
    }

    fn read(reader: &mut Reader<'_>) -> Result<Self, CharacterError> {
        let guid = Guid::new(reader.read_u64_le()?);
        let name = read_c_string(reader)?;
        let race = reader.read_u8()?;
        let class = reader.read_u8()?;
        let gender = reader.read_u8()?;
        let skin = reader.read_u8()?;
        let face = reader.read_u8()?;
        let hair_style = reader.read_u8()?;
        let hair_color = reader.read_u8()?;
        let facial_hair = reader.read_u8()?;
        let level = reader.read_u8()?;
        let area = reader.read_u32_le()?;
        let map = reader.read_u32_le()?;
        let position = Vector3::new([
            F32Bits::from_bits(reader.read_u32_le()?),
            F32Bits::from_bits(reader.read_u32_le()?),
            F32Bits::from_bits(reader.read_u32_le()?),
        ]);
        let guild_id = reader.read_u32_le()?;
        let flags = reader.read_u32_le()?;
        let recustomization_flags = reader.read_u32_le()?;
        let first_login = reader.read_u8()?;
        let pet_display_id = reader.read_u32_le()?;
        let pet_level = reader.read_u32_le()?;
        let pet_family = reader.read_u32_le()?;
        let mut equipment = [CharacterEquipment::default(); CHARACTER_EQUIPMENT_SLOTS];
        for slot in &mut equipment {
            *slot = CharacterEquipment::read(reader)?;
        }
        Ok(Self::new(CharacterRecordFields {
            guid,
            name,
            race,
            class,
            gender,
            skin,
            face,
            hair_style,
            hair_color,
            facial_hair,
            level,
            area,
            map,
            position,
            guild_id,
            flags,
            recustomization_flags,
            first_login,
            pet_display_id,
            pet_level,
            pet_family,
            equipment,
        }))
    }

    fn write(&self, writer: &mut Writer) -> Result<(), CharacterError> {
        writer.write_u64_le(self.fields.guid.value())?;
        write_c_string(&self.fields.name, writer)?;
        writer.write_u8(self.fields.race)?;
        writer.write_u8(self.fields.class)?;
        writer.write_u8(self.fields.gender)?;
        writer.write_u8(self.fields.skin)?;
        writer.write_u8(self.fields.face)?;
        writer.write_u8(self.fields.hair_style)?;
        writer.write_u8(self.fields.hair_color)?;
        writer.write_u8(self.fields.facial_hair)?;
        writer.write_u8(self.fields.level)?;
        writer.write_u32_le(self.fields.area)?;
        writer.write_u32_le(self.fields.map)?;
        for component in self.fields.position.components() {
            writer.write_u32_le(component.bits())?;
        }
        writer.write_u32_le(self.fields.guild_id)?;
        writer.write_u32_le(self.fields.flags)?;
        writer.write_u32_le(self.fields.recustomization_flags)?;
        writer.write_u8(self.fields.first_login)?;
        writer.write_u32_le(self.fields.pet_display_id)?;
        writer.write_u32_le(self.fields.pet_level)?;
        writer.write_u32_le(self.fields.pet_family)?;
        for slot in self.fields.equipment {
            slot.write(writer)?;
        }
        Ok(())
    }
}

/// Input fields for a character appearance service request.
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct CharacterAppearanceRequestFields {
    /// Full character GUID.
    pub character: Guid,
    /// NUL-terminated name bytes.
    pub name: WireCString,
    /// Raw gender value.
    pub gender: u8,
    /// Raw skin value.
    pub skin_color: u8,
    /// Raw face value.
    pub face: u8,
    /// Raw hair-style value.
    pub hair_style: u8,
    /// Raw hair-color value.
    pub hair_color: u8,
    /// Raw facial-hair value.
    pub facial_hair: u8,
}
