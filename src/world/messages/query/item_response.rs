//! Wire message: `SMSG_ITEM_QUERY_SINGLE_RESPONSE` (S→C, opcode 0x0058).

use super::QueryError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{F32Bits, WireCString};

/// One eight-byte item stat; identifiers are not restricted to DBC membership.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct ItemStat {
    /// Raw stat kind.
    pub kind: u32,
    /// Signed stat value.
    pub value: i32,
}

/// Signed count and its selected records. Nonpositive counts carry no records.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct ItemStats {
    count: i32,
    records: Vec<ItemStat>,
}

impl ItemStats {
    /// Constructs an empty region retaining a nonpositive native count.
    ///
    /// # Errors
    /// Rejects positive counts without records.
    pub fn empty(count: i32) -> Result<Self, QueryError> {
        if count > 0 {
            return Err(QueryError::PositiveEmptyStatCount { count });
        }
        Ok(Self {
            count,
            records: Vec::new(),
        })
    }

    /// Returns the signed count, including negative no-record representations.
    #[must_use]
    pub const fn count(&self) -> i32 {
        self.count
    }

    /// Borrows records in wire order.
    #[must_use]
    pub fn records(&self) -> &[ItemStat] {
        &self.records
    }

    fn read(reader: &mut Reader<'_>) -> Result<Self, QueryError> {
        let count = reader.read_i32_le()?;
        let length = usize::try_from(count.max(0)).map_err(|_| QueryError::LengthOverflow)?;
        let bytes = length.checked_mul(8).ok_or(QueryError::LengthOverflow)?;
        let mut region = Reader::new(reader.take_with_minimum_remaining(bytes, 313)?);
        let mut records = Vec::new();
        records
            .try_reserve_exact(length)
            .map_err(|source| QueryError::Allocation { source })?;
        for _ in 0..length {
            records.push(ItemStat {
                kind: region.read_u32_le()?,
                value: region.read_i32_le()?,
            });
        }
        Ok(Self { count, records })
    }

    fn write(&self, writer: &mut Writer) -> Result<(), QueryError> {
        writer.write_i32_le(self.count)?;
        for stat in &self.records {
            writer.write_u32_le(stat.kind)?;
            writer.write_i32_le(stat.value)?;
        }
        Ok(())
    }
}

impl TryFrom<Vec<ItemStat>> for ItemStats {
    type Error = QueryError;

    fn try_from(records: Vec<ItemStat>) -> Result<Self, Self::Error> {
        let count = i32::try_from(records.len()).map_err(|_| QueryError::LengthOverflow)?;
        Ok(Self { count, records })
    }
}

/// One of exactly two damage triples.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct ItemDamage {
    /// Lossless minimum damage word.
    pub minimum: F32Bits,
    /// Lossless maximum damage word.
    pub maximum: F32Bits,
    /// Full school word, not a narrowed enum.
    pub school: u32,
}

impl ItemDamage {
    fn read(reader: &mut Reader<'_>) -> Result<Self, QueryError> {
        Ok(Self {
            minimum: F32Bits::from_bits(reader.read_u32_le()?),
            maximum: F32Bits::from_bits(reader.read_u32_le()?),
            school: reader.read_u32_le()?,
        })
    }
    fn write(self, writer: &mut Writer) -> Result<(), QueryError> {
        writer.write_u32_le(self.minimum.bits())?;
        writer.write_u32_le(self.maximum.bits())?;
        writer.write_u32_le(self.school)?;
        Ok(())
    }
}

/// One of exactly five six-word spell records, regardless of spell identity.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct ItemSpell {
    /// Spell identifier.
    pub spell: u32,
    /// Full trigger word.
    pub trigger: u32,
    /// Signed charges.
    pub charges: i32,
    /// Signed cooldown, including sentinels.
    pub cooldown: i32,
    /// Category identifier.
    pub category: u32,
    /// Signed category cooldown, including sentinels.
    pub category_cooldown: i32,
}

impl ItemSpell {
    fn read(reader: &mut Reader<'_>) -> Result<Self, QueryError> {
        Ok(Self {
            spell: reader.read_u32_le()?,
            trigger: reader.read_u32_le()?,
            charges: reader.read_i32_le()?,
            cooldown: reader.read_i32_le()?,
            category: reader.read_u32_le()?,
            category_cooldown: reader.read_i32_le()?,
        })
    }
    fn write(self, writer: &mut Writer) -> Result<(), QueryError> {
        writer.write_u32_le(self.spell)?;
        writer.write_u32_le(self.trigger)?;
        writer.write_i32_le(self.charges)?;
        writer.write_i32_le(self.cooldown)?;
        writer.write_u32_le(self.category)?;
        writer.write_i32_le(self.category_cooldown)?;
        Ok(())
    }
}

/// One of exactly three socket pairs.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct ItemSocket {
    /// Raw color mask.
    pub color: u32,
    /// Content identifier.
    pub content: u32,
}

impl ItemSocket {
    fn read(reader: &mut Reader<'_>) -> Result<Self, QueryError> {
        Ok(Self {
            color: reader.read_u32_le()?,
            content: reader.read_u32_le()?,
        })
    }
    fn write(self, writer: &mut Writer) -> Result<(), QueryError> {
        writer.write_u32_le(self.color)?;
        writer.write_u32_le(self.content)?;
        Ok(())
    }
}

/// Eleven full-width requirement words in native wire order. No gameplay checks.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct ItemRequirements {
    /// Raw class mask.
    pub allowed_class: u32,
    /// Raw race mask.
    pub allowed_race: u32,
    /// Item level.
    pub item_level: u32,
    /// Required level, never narrowed to u8.
    pub level: u32,
    /// Skill identifier.
    pub skill: u32,
    /// Skill rank.
    pub skill_rank: u32,
    /// Spell identifier.
    pub spell: u32,
    /// Honor rank.
    pub honor_rank: u32,
    /// City rank.
    pub city_rank: u32,
    /// Faction identifier.
    pub faction: u32,
    /// Faction rank.
    pub faction_rank: u32,
}

impl ItemRequirements {
    fn read(reader: &mut Reader<'_>) -> Result<Self, QueryError> {
        Ok(Self {
            allowed_class: reader.read_u32_le()?,
            allowed_race: reader.read_u32_le()?,
            item_level: reader.read_u32_le()?,
            level: reader.read_u32_le()?,
            skill: reader.read_u32_le()?,
            skill_rank: reader.read_u32_le()?,
            spell: reader.read_u32_le()?,
            honor_rank: reader.read_u32_le()?,
            city_rank: reader.read_u32_le()?,
            faction: reader.read_u32_le()?,
            faction_rank: reader.read_u32_le()?,
        })
    }
    fn write(&self, writer: &mut Writer) -> Result<(), QueryError> {
        for word in [
            self.allowed_class,
            self.allowed_race,
            self.item_level,
            self.level,
            self.skill,
            self.skill_rank,
            self.spell,
            self.honor_rank,
            self.city_rank,
            self.faction,
            self.faction_rank,
        ] {
            writer.write_u32_le(word)?;
        }
        Ok(())
    }
}

/// Sixteen full-width words following the description, in native wire order.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct ItemTextLinks {
    /// Page text identifier.
    pub page_text: u32,
    /// Language identifier.
    pub language: u32,
    /// Page material identifier.
    pub page_material: u32,
    /// Quest identifier.
    pub start_quest: u32,
    /// Lock identifier.
    pub lock: u32,
    /// Signed material identifier, including sentinels.
    pub material: i32,
    /// Sheathe type word.
    pub sheathe: u32,
    /// Random property word.
    pub random_property: u32,
    /// Random suffix word.
    pub random_suffix: u32,
    /// Block word.
    pub block: u32,
    /// Item set identifier.
    pub item_set: u32,
    /// Maximum durability.
    pub max_durability: u32,
    /// Area identifier.
    pub area: u32,
    /// Map identifier.
    pub map: u32,
    /// Raw bag-family mask.
    pub bag_family: u32,
    /// Totem category identifier.
    pub totem_category: u32,
}

impl ItemTextLinks {
    fn read(reader: &mut Reader<'_>) -> Result<Self, QueryError> {
        Ok(Self {
            page_text: reader.read_u32_le()?,
            language: reader.read_u32_le()?,
            page_material: reader.read_u32_le()?,
            start_quest: reader.read_u32_le()?,
            lock: reader.read_u32_le()?,
            material: reader.read_i32_le()?,
            sheathe: reader.read_u32_le()?,
            random_property: reader.read_u32_le()?,
            random_suffix: reader.read_u32_le()?,
            block: reader.read_u32_le()?,
            item_set: reader.read_u32_le()?,
            max_durability: reader.read_u32_le()?,
            area: reader.read_u32_le()?,
            map: reader.read_u32_le()?,
            bag_family: reader.read_u32_le()?,
            totem_category: reader.read_u32_le()?,
        })
    }
    fn write(&self, writer: &mut Writer) -> Result<(), QueryError> {
        for word in [
            self.page_text,
            self.language,
            self.page_material,
            self.start_quest,
            self.lock,
        ] {
            writer.write_u32_le(word)?;
        }
        writer.write_i32_le(self.material)?;
        for word in [
            self.sheathe,
            self.random_property,
            self.random_suffix,
            self.block,
            self.item_set,
            self.max_durability,
            self.area,
            self.map,
            self.bag_family,
            self.totem_category,
        ] {
            writer.write_u32_le(word)?;
        }
        Ok(())
    }
}

/// Complete present Wrath item template. All catalog words and float bits survive.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct ItemTemplate {
    /// Raw class identifier.
    pub class: u32,
    /// Raw subclass identifier.
    pub subclass: u32,
    /// Raw sound override word.
    pub sound_override_subclass: u32,
    /// Four distinct localized name slots.
    pub names: [WireCString; 4],
    /// Display identifier.
    pub display_id: u32,
    /// Full quality word.
    pub quality: u32,
    /// Raw item flags.
    pub flags: u32,
    /// Raw second flag set.
    pub flags2: u32,
    /// Buy price word.
    pub buy_price: u32,
    /// Sell price word.
    pub sell_price: u32,
    /// Full inventory-type word.
    pub inventory_type: u32,
    /// Requirement words, without application eligibility checks.
    pub requirements: ItemRequirements,
    /// Signed maximum count, including sentinels.
    pub max_count: i32,
    /// Signed stack count, including sentinels.
    pub stackable: i32,
    /// Container slots.
    pub container_slots: u32,
    /// Signed counted stat region.
    pub stats: ItemStats,
    /// Scaling distribution and flags.
    pub scaling: [u32; 2],
    /// Exactly two damage triples.
    pub damages: [ItemDamage; 2],
    /// Armor, holy, fire, nature, frost, shadow, arcane, in that order.
    pub resistances: [i32; 7],
    /// Delay word.
    pub delay: u32,
    /// Ammo-type word.
    pub ammo_type: u32,
    /// Lossless range modifier.
    pub ranged_range_modifier: F32Bits,
    /// Exactly five spell records.
    pub spells: [ItemSpell; 5],
    /// Full bonding word.
    pub bonding: u32,
    /// Raw NUL-terminated description.
    pub description: WireCString,
    /// Page/quest/material and remaining link words.
    pub links: ItemTextLinks,
    /// Exactly three socket pairs.
    pub sockets: [ItemSocket; 3],
    /// Socket bonus identifier.
    pub socket_bonus: u32,
    /// Gem properties identifier.
    pub gem_properties: u32,
    /// Disenchant requirement word.
    pub disenchant_skill: u32,
    /// Lossless armor damage modifier.
    pub armor_damage_modifier: F32Bits,
    /// Raw duration word in seconds.
    pub duration: u32,
    /// Item limit category identifier.
    pub limit_category: u32,
    /// Holiday identifier.
    pub holiday: u32,
}

impl ItemTemplate {
    fn read(reader: &mut Reader<'_>) -> Result<Self, QueryError> {
        let class = reader.read_u32_le()?;
        let subclass = reader.read_u32_le()?;
        let sound_override_subclass = reader.read_u32_le()?;
        let names = [
            WireCString::try_from_bytes(reader.c_string()?)?,
            WireCString::try_from_bytes(reader.c_string()?)?,
            WireCString::try_from_bytes(reader.c_string()?)?,
            WireCString::try_from_bytes(reader.c_string()?)?,
        ];
        let display_id = reader.read_u32_le()?;
        let quality = reader.read_u32_le()?;
        let flags = reader.read_u32_le()?;
        let flags2 = reader.read_u32_le()?;
        let buy_price = reader.read_u32_le()?;
        let sell_price = reader.read_u32_le()?;
        let inventory_type = reader.read_u32_le()?;
        let requirements = ItemRequirements::read(reader)?;
        let max_count = reader.read_i32_le()?;
        let stackable = reader.read_i32_le()?;
        let container_slots = reader.read_u32_le()?;
        let stats = ItemStats::read(reader)?;
        let scaling = [reader.read_u32_le()?, reader.read_u32_le()?];
        let damages = [ItemDamage::read(reader)?, ItemDamage::read(reader)?];
        let mut resistances = [0; 7];
        for word in &mut resistances {
            *word = reader.read_i32_le()?;
        }
        let delay = reader.read_u32_le()?;
        let ammo_type = reader.read_u32_le()?;
        let ranged_range_modifier = F32Bits::from_bits(reader.read_u32_le()?);
        let spells = [
            ItemSpell::read(reader)?,
            ItemSpell::read(reader)?,
            ItemSpell::read(reader)?,
            ItemSpell::read(reader)?,
            ItemSpell::read(reader)?,
        ];
        let bonding = reader.read_u32_le()?;
        let description = WireCString::try_from_bytes(reader.c_string()?)?;
        let links = ItemTextLinks::read(reader)?;
        let sockets = [
            ItemSocket::read(reader)?,
            ItemSocket::read(reader)?,
            ItemSocket::read(reader)?,
        ];
        Ok(Self {
            class,
            subclass,
            sound_override_subclass,
            names,
            display_id,
            quality,
            flags,
            flags2,
            buy_price,
            sell_price,
            inventory_type,
            requirements,
            max_count,
            stackable,
            container_slots,
            stats,
            scaling,
            damages,
            resistances,
            delay,
            ammo_type,
            ranged_range_modifier,
            spells,
            bonding,
            description,
            links,
            sockets,
            socket_bonus: reader.read_u32_le()?,
            gem_properties: reader.read_u32_le()?,
            disenchant_skill: reader.read_u32_le()?,
            armor_damage_modifier: F32Bits::from_bits(reader.read_u32_le()?),
            duration: reader.read_u32_le()?,
            limit_category: reader.read_u32_le()?,
            holiday: reader.read_u32_le()?,
        })
    }

    fn write(&self, writer: &mut Writer) -> Result<(), QueryError> {
        for word in [self.class, self.subclass, self.sound_override_subclass] {
            writer.write_u32_le(word)?;
        }
        for name in &self.names {
            writer.write_bytes(name.as_bytes())?;
            writer.write_u8(0)?;
        }
        for word in [
            self.display_id,
            self.quality,
            self.flags,
            self.flags2,
            self.buy_price,
            self.sell_price,
            self.inventory_type,
        ] {
            writer.write_u32_le(word)?;
        }
        self.requirements.write(writer)?;
        writer.write_i32_le(self.max_count)?;
        writer.write_i32_le(self.stackable)?;
        writer.write_u32_le(self.container_slots)?;
        self.stats.write(writer)?;
        for word in self.scaling {
            writer.write_u32_le(word)?;
        }
        for damage in self.damages {
            damage.write(writer)?;
        }
        for word in self.resistances {
            writer.write_i32_le(word)?;
        }
        writer.write_u32_le(self.delay)?;
        writer.write_u32_le(self.ammo_type)?;
        writer.write_u32_le(self.ranged_range_modifier.bits())?;
        for spell in self.spells {
            spell.write(writer)?;
        }
        writer.write_u32_le(self.bonding)?;
        writer.write_bytes(self.description.as_bytes())?;
        writer.write_u8(0)?;
        self.links.write(writer)?;
        for socket in self.sockets {
            socket.write(writer)?;
        }
        for word in [
            self.socket_bonus,
            self.gem_properties,
            self.disenchant_skill,
            self.armor_damage_modifier.bits(),
            self.duration,
            self.limit_category,
            self.holiday,
        ] {
            writer.write_u32_le(word)?;
        }
        Ok(())
    }
}

/// Item response selected solely by key bit31, not remaining body length.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgItemQuerySingleResponse {
    entry: u32,
    template: Option<ItemTemplate>,
}

impl SmsgItemQuerySingleResponse {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0058;

    /// Constructs a missing response from an unmarked key.
    ///
    /// # Errors
    /// Rejects keys carrying bit31.
    pub fn missing(entry: u32) -> Result<Self, QueryError> {
        Self::from_parts(entry, None)
    }

    /// Constructs a present response with a complete template.
    ///
    /// # Errors
    /// Rejects keys carrying bit31.
    pub fn present(entry: u32, template: ItemTemplate) -> Result<Self, QueryError> {
        Self::from_parts(entry, Some(template))
    }

    fn from_parts(entry: u32, template: Option<ItemTemplate>) -> Result<Self, QueryError> {
        if entry & 0x8000_0000 != 0 {
            return Err(QueryError::InvalidTemplateKey { entry });
        }
        Ok(Self { entry, template })
    }

    /// Returns the unmarked key.
    #[must_use]
    pub const fn entry(&self) -> u32 {
        self.entry
    }

    /// Borrows the complete present template; missing is distinct from empty names.
    #[must_use]
    pub const fn template(&self) -> Option<&ItemTemplate> {
        self.template.as_ref()
    }

    /// Decodes exactly four bytes missing or at least 421 present.
    /// Signed stat count N selects max(N,0) eight-byte records. Count feasibility
    /// includes the minimum 313-byte suffix before reservation or iteration.
    /// Errors leave caller input/state unchanged.
    ///
    /// # Errors
    /// Returns typed read, raw-string, arithmetic or allocation failures.
    pub fn decode_body(input: &[u8]) -> Result<Self, QueryError> {
        let mut reader = Reader::new(input);
        let response = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(response)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, QueryError> {
        let key = reader.read_u32_le()?;
        let template = if key & 0x8000_0000 == 0 {
            Some(ItemTemplate::read(reader)?)
        } else {
            None
        };
        Ok(Self {
            entry: key & 0x7fff_ffff,
            template,
        })
    }

    /// Returns checked exact body size. Strings and counted records add to 421.
    ///
    /// # Errors
    /// Returns length overflow.
    pub fn encoded_body_len(&self) -> Result<usize, QueryError> {
        let Some(template) = &self.template else {
            return Ok(4);
        };
        let records = template
            .stats
            .records
            .len()
            .checked_mul(8)
            .ok_or(QueryError::LengthOverflow)?;
        let base = 416_usize
            .checked_add(records)
            .ok_or(QueryError::LengthOverflow)?;
        template
            .names
            .iter()
            .chain([&template.description])
            .try_fold(base, |size, text| {
                size.checked_add(text.encoded_nul_len()?)
                    .ok_or(QueryError::LengthOverflow)
            })
    }

    /// Encodes into privately reserved output. No partial output/state escapes errors.
    ///
    /// # Errors
    /// Returns checked size, allocation or write failures.
    pub fn encode_body(&self) -> Result<Vec<u8>, QueryError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(
            self.entry
                | if self.template.is_none() {
                    0x8000_0000
                } else {
                    0
                },
        )?;
        if let Some(template) = &self.template {
            template.write(&mut writer)?;
        }
        Ok(writer.finish())
    }
}

/// One server-to-client item-cache batch (`0x0059`).
///
/// Body starts with a u8 record count. Each record has a u32 item key; bit 31
/// marks a missing item and suppresses its template. Unmarked keys are followed
/// by a full Wrath item template, using same layout as `0x0058` present result.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgItemQueryMultipleResponse {
    entries: Vec<SmsgItemQuerySingleResponse>,
}

impl SmsgItemQueryMultipleResponse {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0059;

    /// Constructs a batch with at most 255 entries.
    ///
    /// # Errors
    /// Returns `TooManyMultipleItems` when entry count exceeds u8 capacity.
    pub fn new(entries: Vec<SmsgItemQuerySingleResponse>) -> Result<Self, QueryError> {
        if u8::try_from(entries.len()).is_err() {
            return Err(QueryError::TooManyMultipleItems {
                count: entries.len(),
            });
        }
        Ok(Self { entries })
    }

    /// Borrows entries in wire order.
    #[must_use]
    pub fn entries(&self) -> &[SmsgItemQuerySingleResponse] {
        &self.entries
    }

    /// Decodes a complete count-prefixed batch; trailing bytes are rejected.
    ///
    /// Count feasibility checks all keys and each found template's minimum
    /// size before reserving or decoding records. Found templates then validate
    /// their NUL-terminated strings and signed stat-count region.
    ///
    /// # Errors
    /// Returns typed truncation, trailing-byte, arithmetic, allocation, string,
    /// or nested item-template errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, QueryError> {
        let mut reader = Reader::new(input);
        let response = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(response)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, QueryError> {
        const ITEM_TEMPLATE_MIN_BODY_LEN: usize = 417;

        let count = reader.read_u8()?;
        let key_bytes_len = usize::from(count)
            .checked_mul(4)
            .ok_or(QueryError::LengthOverflow)?;
        let key_bytes = reader.peek(key_bytes_len)?;
        let mut keys = Reader::new(key_bytes);
        let mut minimum_body_len = key_bytes_len;
        for _ in 0..count {
            let key = keys.read_u32_le()?;
            if key & 0x8000_0000 == 0 {
                minimum_body_len = minimum_body_len
                    .checked_add(ITEM_TEMPLATE_MIN_BODY_LEN)
                    .ok_or(QueryError::LengthOverflow)?;
            }
        }
        reader.require_remaining(minimum_body_len)?;

        let mut entries = Vec::new();
        entries
            .try_reserve_exact(usize::from(count))
            .map_err(|source| QueryError::Allocation { source })?;
        for _ in 0..count {
            let key = reader.read_u32_le()?;
            let template = if key & 0x8000_0000 == 0 {
                Some(ItemTemplate::read(reader)?)
            } else {
                None
            };
            entries.push(SmsgItemQuerySingleResponse {
                entry: key & 0x7fff_ffff,
                template,
            });
        }
        Ok(Self { entries })
    }

    /// Returns checked complete batch size.
    ///
    /// # Errors
    /// Returns arithmetic overflow.
    pub fn encoded_body_len(&self) -> Result<usize, QueryError> {
        let mut length = 1_usize;
        for entry in &self.entries {
            length = length
                .checked_add(entry.encoded_body_len()?)
                .ok_or(QueryError::LengthOverflow)?;
        }
        Ok(length)
    }

    /// Encodes count and records in wire order into privately reserved output.
    ///
    /// # Errors
    /// Returns checked size or write failures.
    pub fn encode_body(&self) -> Result<Vec<u8>, QueryError> {
        let count =
            u8::try_from(self.entries.len()).map_err(|_| QueryError::TooManyMultipleItems {
                count: self.entries.len(),
            })?;
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u8(count)?;
        for entry in &self.entries {
            writer.write_u32_le(
                entry.entry
                    | if entry.template.is_none() {
                        0x8000_0000
                    } else {
                        0
                    },
            )?;
            if let Some(template) = &entry.template {
                template.write(&mut writer)?;
            }
        }
        Ok(writer.finish())
    }
}
