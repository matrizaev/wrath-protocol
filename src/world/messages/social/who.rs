use super::SocialError;
use super::wire::{
    add_length, checked_count, read_cstring, read_cstring_with_wire_limit, reserve,
    validate_string_length, wire_count,
};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::WireCString;

/// Maximum zone filters emitted by build-12340's native WHO sender.
pub const MAX_WHO_ZONES: usize = 10;
/// Maximum search strings emitted by build-12340's native WHO sender.
pub const MAX_WHO_SEARCH_STRINGS: usize = 4;
/// Maximum name content bytes fitting the native WHO receiver's 0x30-byte buffer.
pub const MAX_WHO_PLAYER_NAME_BYTES: usize = 47;
/// Maximum guild content bytes fitting the native WHO receiver's 0x60-byte buffer.
pub const MAX_WHO_GUILD_NAME_BYTES: usize = 95;

const WHO_PLAYER_NAME_MAX_WIRE_BYTES: usize = 48;
const WHO_GUILD_NAME_MAX_WIRE_BYTES: usize = 96;

/// WHO filter bitmasks and counted search fields.
///
/// Native build-12340 WHO sender enforces at most 10 zones and 4 search
/// strings. Private vectors and checked construction preserve these constraints.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct WhoFilters {
    /// Raw race bitmask, including unknown bits.
    pub race_mask: u32,
    /// Raw class bitmask, including unknown bits.
    pub class_mask: u32,
    zones: Vec<u32>,
    search_strings: Vec<WireCString>,
}

impl WhoFilters {
    /// Constructs filters within native sender's zone and search-string limits.
    ///
    /// # Errors
    /// Returns [`SocialError::InvalidCount`] when a native sender limit is exceeded.
    pub fn new(
        race_mask: u32,
        class_mask: u32,
        zones: Vec<u32>,
        search_strings: Vec<WireCString>,
    ) -> Result<Self, SocialError> {
        validate_native_count("WHO zones", zones.len(), MAX_WHO_ZONES)?;
        validate_native_count(
            "WHO search strings",
            search_strings.len(),
            MAX_WHO_SEARCH_STRINGS,
        )?;
        Ok(Self {
            race_mask,
            class_mask,
            zones,
            search_strings,
        })
    }

    /// Borrows the raw zone IDs in wire order.
    #[must_use]
    pub fn zones(&self) -> &[u32] {
        &self.zones
    }

    /// Borrows search strings in wire order.
    #[must_use]
    pub fn search_strings(&self) -> &[WireCString] {
        &self.search_strings
    }
}

/// Client WHO query (`CMSG_WHO`, opcode `0x0062`).
///
/// Levels remain raw u32 values. No class, race, level, or mask enum is imposed.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgWho {
    /// Raw minimum-level field bits.
    pub minimum_level: u32,
    /// Raw maximum-level field bits.
    pub maximum_level: u32,
    /// Raw player-name bytes.
    pub player_name: WireCString,
    /// Raw guild-name bytes.
    pub guild_name: WireCString,
    /// Query masks and counted zone/string filters.
    pub filters: WhoFilters,
}

impl CmsgWho {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0062;

    /// Constructs a WHO request from raw levels, names, and validated filters.
    pub const fn new(
        minimum_level: u32,
        maximum_level: u32,
        player_name: WireCString,
        guild_name: WireCString,
        filters: WhoFilters,
    ) -> Self {
        Self {
            minimum_level,
            maximum_level,
            player_name,
            guild_name,
            filters,
        }
    }

    /// Decodes fixed fields, then u32-counted zone and string arrays.
    ///
    /// Counts are checked against native sender limits and remaining input
    /// before storage reservation or iteration.
    ///
    /// # Errors
    /// Returns typed errors for truncation, over-limit counts, allocation failure, or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, SocialError> {
        let mut reader = Reader::new(input);
        let minimum_level = reader.read_u32_le()?;
        let maximum_level = reader.read_u32_le()?;
        let player_name = read_cstring(&mut reader)?;
        let guild_name = read_cstring(&mut reader)?;
        let race_mask = reader.read_u32_le()?;
        let class_mask = reader.read_u32_le()?;

        let raw_zone_count = reader.read_u32_le()?;
        let zone_count = usize::try_from(raw_zone_count).map_err(|_| {
            crate::codec::ReadError::LengthOverflow {
                field: "WHO zone count",
            }
        })?;
        validate_native_count("WHO zones", zone_count, MAX_WHO_ZONES)?;
        let zones = reader.read_u32_vec(zone_count, 4)?;

        let raw_string_count = reader.read_u32_le()?;
        let string_count = usize::try_from(raw_string_count).map_err(|_| {
            crate::codec::ReadError::LengthOverflow {
                field: "WHO search-string count",
            }
        })?;
        validate_native_count("WHO search strings", string_count, MAX_WHO_SEARCH_STRINGS)?;
        checked_count(&reader, raw_string_count, 1, "WHO search-string count")?;
        let mut search_strings = Vec::new();
        reserve(&mut search_strings, string_count)?;
        for _ in 0..string_count {
            search_strings.push(read_cstring(&mut reader)?);
        }
        reader.finish()?;

        Ok(Self {
            minimum_level,
            maximum_level,
            player_name,
            guild_name,
            filters: WhoFilters {
                race_mask,
                class_mask,
                zones,
                search_strings,
            },
        })
    }

    /// Returns checked body length including counted arrays and string terminators.
    ///
    /// # Errors
    /// Returns count-width, string-length, or checked arithmetic errors.
    pub fn encoded_body_len(&self) -> Result<usize, SocialError> {
        wire_count(self.filters.zones.len(), "WHO zone count")?;
        wire_count(self.filters.search_strings.len(), "WHO search-string count")?;

        let mut length = 8;
        length = add_length(length, self.player_name.encoded_nul_len()?, "CMSG_WHO")?;
        length = add_length(length, self.guild_name.encoded_nul_len()?, "CMSG_WHO")?;
        length = add_length(length, 12, "CMSG_WHO")?;
        let zone_bytes =
            self.filters
                .zones
                .len()
                .checked_mul(4)
                .ok_or(SocialError::LengthOverflow {
                    field: "WHO zone array",
                })?;
        length = add_length(length, zone_bytes, "CMSG_WHO")?;
        length = add_length(length, 4, "CMSG_WHO search-string count")?;
        for search_string in &self.filters.search_strings {
            length = add_length(
                length,
                search_string.encoded_nul_len()?,
                "CMSG_WHO search strings",
            )?;
        }
        Ok(length)
    }

    /// Encodes WHO fields and count-prefixed arrays into a fallibly reserved buffer.
    ///
    /// # Errors
    /// Returns typed write, string, or checked count/length errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, SocialError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.minimum_level)?;
        writer.write_u32_le(self.maximum_level)?;
        self.player_name.write_terminated(&mut writer)?;
        self.guild_name.write_terminated(&mut writer)?;
        writer.write_u32_le(self.filters.race_mask)?;
        writer.write_u32_le(self.filters.class_mask)?;
        writer.write_u32_le(wire_count(self.filters.zones.len(), "WHO zone count")?)?;
        for zone in &self.filters.zones {
            writer.write_u32_le(*zone)?;
        }
        writer.write_u32_le(wire_count(
            self.filters.search_strings.len(),
            "WHO search-string count",
        )?)?;
        for search_string in &self.filters.search_strings {
            search_string.write_terminated(&mut writer)?;
        }
        Ok(writer.finish())
    }
}

fn validate_native_count(
    field: &'static str,
    count: usize,
    maximum: usize,
) -> Result<(), SocialError> {
    if count > maximum {
        return Err(SocialError::InvalidCount {
            field,
            count,
            maximum,
        });
    }
    Ok(())
}

/// One player in a server WHO result (`SMSG_WHO`, opcode `0x0063`).
///
/// Build-12340 uses u32 for level, class, race, and zone, and u8 for gender.
/// These fields are raw values, not narrowed catalog enums. The native receiver
/// copies name and guild into 0x30- and 0x60-byte buffers, including NUL; this
/// codec rejects strings whose terminator lies outside those capacities.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct WhoPlayer {
    /// Raw player-name bytes.
    pub name: WireCString,
    /// Raw guild-name bytes.
    pub guild: WireCString,
    /// Raw level field.
    pub level: u32,
    /// Raw class field.
    pub class: u32,
    /// Raw race field.
    pub race: u32,
    /// Raw gender octet.
    pub gender: u8,
    /// Raw zone field.
    pub zone: u32,
}

/// Server WHO result (`SMSG_WHO`, opcode `0x0063`).
///
/// The first wire count is derived from `players.len()`. The second count is
/// retained independently; native client and `AzerothCore` use it for total
/// matches, not as an array length.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgWho {
    /// Total matches reported independently of displayed player rows.
    pub total_matches: u32,
    /// Displayed player rows; their vector length is the first wire count.
    pub players: Vec<WhoPlayer>,
}

impl SmsgWho {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0063;

    /// Decodes displayed count, total count, then all displayed rows.
    ///
    /// # Errors
    /// Returns typed errors for truncation, infeasible counts, allocation failure, or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, SocialError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, SocialError> {
        let raw_displayed_count = reader.read_u32_le()?;
        let total_matches = reader.read_u32_le()?;
        let displayed_count = checked_count(
            reader,
            raw_displayed_count,
            19,
            "SMSG_WHO displayed-player count",
        )?;
        let mut players = Vec::new();
        reserve(&mut players, displayed_count)?;
        for _ in 0..displayed_count {
            players.push(WhoPlayer {
                name: read_cstring_with_wire_limit(reader, WHO_PLAYER_NAME_MAX_WIRE_BYTES)?,
                guild: read_cstring_with_wire_limit(reader, WHO_GUILD_NAME_MAX_WIRE_BYTES)?,
                level: reader.read_u32_le()?,
                class: reader.read_u32_le()?,
                race: reader.read_u32_le()?,
                gender: reader.read_u8()?,
                zone: reader.read_u32_le()?,
            });
        }
        Ok(Self {
            total_matches,
            players,
        })
    }

    /// Returns checked body length including count words, strings, and player fields.
    ///
    /// # Errors
    /// Returns count-width, string-length, or checked arithmetic errors.
    pub fn encoded_body_len(&self) -> Result<usize, SocialError> {
        wire_count(self.players.len(), "SMSG_WHO displayed-player count")?;
        let mut length = 8;
        for player in &self.players {
            validate_string_length(
                "SMSG_WHO player name",
                &player.name,
                MAX_WHO_PLAYER_NAME_BYTES,
            )?;
            validate_string_length(
                "SMSG_WHO guild name",
                &player.guild,
                MAX_WHO_GUILD_NAME_BYTES,
            )?;
            length = add_length(length, player.name.encoded_nul_len()?, "SMSG_WHO")?;
            length = add_length(length, player.guild.encoded_nul_len()?, "SMSG_WHO")?;
            length = add_length(length, 17, "SMSG_WHO player fields")?;
        }
        Ok(length)
    }

    /// Encodes displayed count, total count, and raw player fields.
    ///
    /// # Errors
    /// Returns typed write, string, or checked count/length errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, SocialError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(wire_count(
            self.players.len(),
            "SMSG_WHO displayed-player count",
        )?)?;
        writer.write_u32_le(self.total_matches)?;
        for player in &self.players {
            player.name.write_terminated(&mut writer)?;
            player.guild.write_terminated(&mut writer)?;
            writer.write_u32_le(player.level)?;
            writer.write_u32_le(player.class)?;
            writer.write_u32_le(player.race)?;
            writer.write_u8(player.gender)?;
            writer.write_u32_le(player.zone)?;
        }
        Ok(writer.finish())
    }
}
