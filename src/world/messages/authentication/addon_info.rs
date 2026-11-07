//! Wire message: `SMSG_ADDON_INFO` (server to client, opcode `0x02EF`).

use std::collections::TryReserveError;

use super::AuthenticationError;
use crate::codec::ReadError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::WireCString;

/// Optional public-key/update fields selected inside one addon response record.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct AddonKeyData {
    selector: u8,
    public_key: Option<[u8; 256]>,
    update_flag: u32,
}

impl AddonKeyData {
    /// Creates key data, requiring a 256-byte key exactly when `selector` is nonzero.
    ///
    /// # Errors
    ///
    /// Returns [`AuthenticationError::AddonSelectorMismatch`] if the raw key
    /// selector and key presence disagree.
    #[must_use = "handle addon key-selector validation errors"]
    pub fn try_new(
        selector: u8,
        public_key: Option<[u8; 256]>,
        update_flag: u32,
    ) -> Result<Self, AuthenticationError> {
        if (selector != 0) != public_key.is_some() {
            return Err(AuthenticationError::AddonSelectorMismatch {
                selector,
                field: "public key",
            });
        }
        Ok(Self {
            selector,
            public_key,
            update_flag,
        })
    }

    /// Returns the raw key selector octet.
    #[must_use]
    pub const fn selector(&self) -> u8 {
        self.selector
    }

    /// Borrows the optional fixed-width public key.
    #[must_use]
    pub const fn public_key(&self) -> Option<&[u8; 256]> {
        self.public_key.as_ref()
    }

    /// Returns the raw update-flag word.
    #[must_use]
    pub const fn update_flag(&self) -> u32 {
        self.update_flag
    }
}

/// One contextual addon record in `SMSG_ADDON_INFO`.
///
/// The record count is inherited from the preceding client addon request and is
/// not encoded in this message. All selector octets are retained raw.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct AddonRecord {
    state: u8,
    uses_key_or_crc: u8,
    key_data: Option<AddonKeyData>,
    url_selector: u8,
    url: Option<WireCString>,
}

impl AddonRecord {
    /// Creates one record while checking both selector-controlled payloads.
    ///
    /// # Errors
    ///
    /// Returns [`AuthenticationError::AddonSelectorMismatch`] when the raw
    /// `uses_key_or_crc` or URL selector disagrees with optional data presence.
    #[must_use = "handle addon selector validation errors"]
    pub fn try_new(
        state: u8,
        uses_key_or_crc: u8,
        key_data: Option<AddonKeyData>,
        url_selector: u8,
        url: Option<WireCString>,
    ) -> Result<Self, AuthenticationError> {
        if (uses_key_or_crc != 0) != key_data.is_some() {
            return Err(AuthenticationError::AddonSelectorMismatch {
                selector: uses_key_or_crc,
                field: "key/CRC fields",
            });
        }
        if (url_selector != 0) != url.is_some() {
            return Err(AuthenticationError::AddonSelectorMismatch {
                selector: url_selector,
                field: "URL string",
            });
        }
        Ok(Self {
            state,
            uses_key_or_crc,
            key_data,
            url_selector,
            url,
        })
    }

    /// Returns the raw addon state octet.
    #[must_use]
    pub const fn state(&self) -> u8 {
        self.state
    }

    /// Returns the raw key/CRC selector octet.
    #[must_use]
    pub const fn uses_key_or_crc(&self) -> u8 {
        self.uses_key_or_crc
    }

    /// Borrows optional selector/key/update data.
    #[must_use]
    pub const fn key_data(&self) -> Option<&AddonKeyData> {
        self.key_data.as_ref()
    }

    /// Returns the raw URL selector octet.
    #[must_use]
    pub const fn url_selector(&self) -> u8 {
        self.url_selector
    }

    /// Borrows the optional raw URL bytes, excluding the NUL terminator.
    #[must_use]
    pub fn url(&self) -> Option<&WireCString> {
        self.url.as_ref()
    }
}

/// One 44-byte banned-addon record.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct BannedAddon {
    id: u32,
    name_hash: [u8; 16],
    version_hash: [u8; 16],
    timestamp: u32,
    status: u32,
}

impl BannedAddon {
    /// Creates one fixed-width record while preserving the raw status word.
    pub const fn new(
        id: u32,
        name_hash: [u8; 16],
        version_hash: [u8; 16],
        timestamp: u32,
        status: u32,
    ) -> Self {
        Self {
            id,
            name_hash,
            version_hash,
            timestamp,
            status,
        }
    }

    /// Returns the addon identifier.
    #[must_use]
    pub const fn id(&self) -> u32 {
        self.id
    }

    /// Borrows the 16-byte name hash.
    #[must_use]
    pub const fn name_hash(&self) -> &[u8; 16] {
        &self.name_hash
    }

    /// Borrows the 16-byte version hash.
    #[must_use]
    pub const fn version_hash(&self) -> &[u8; 16] {
        &self.version_hash
    }

    /// Returns the timestamp word.
    #[must_use]
    pub const fn timestamp(&self) -> u32 {
        self.timestamp
    }

    /// Returns the raw banned-status word.
    #[must_use]
    pub const fn status(&self) -> u32 {
        self.status
    }
}

/// Complete contextual `SMSG_ADDON_INFO` body.
///
/// Addon records have no wire count and must be decoded with the expected count
/// supplied by the preceding exchange. Each record begins with three bytes,
/// followed by selector-dependent key/URL regions. The final u32 count precedes
/// fixed 44-byte banned records.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgAddonInfo {
    addons: Vec<AddonRecord>,
    banned_addons: Vec<BannedAddon>,
}

impl SmsgAddonInfo {
    /// Server-to-client world opcode.
    pub const OPCODE: u16 = 0x02EF;

    /// Creates an addon response whose record count is derived from its contents.
    pub const fn new(addons: Vec<AddonRecord>, banned_addons: Vec<BannedAddon>) -> Self {
        Self {
            addons,
            banned_addons,
        }
    }

    /// Decodes a complete response using the caller's contextual addon count.
    ///
    /// Before iteration/allocation, the count must fit the minimum three-byte
    /// record widths plus the final banned-count word. The banned count must fit
    /// the remaining region at 44 bytes per record. Native trailing-byte policy
    /// is not established; this complete local decoder rejects trailing bytes.
    ///
    /// # Errors
    ///
    /// Returns typed truncation, count-feasibility, selector, allocation, or
    /// trailing-byte errors.
    #[must_use = "handle addon-info decoding errors"]
    pub fn decode_body(
        body: &[u8],
        expected_addon_count: usize,
    ) -> Result<Self, AuthenticationError> {
        let mut reader = Reader::new(body);
        let message = Self::decode_from_reader(&mut reader, expected_addon_count)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(
        reader: &mut Reader<'_>,
        expected_addon_count: usize,
    ) -> Result<Self, AuthenticationError> {
        let remaining = reader.remaining()?;
        if remaining < 4 {
            return Err(ReadError::Truncated {
                offset: reader.position(),
                needed: 4,
                remaining,
            }
            .into());
        }
        let available_for_records =
            remaining
                .checked_sub(4)
                .ok_or(AuthenticationError::LengthOverflow {
                    field: "addon-info final count boundary",
                })?;
        let feasible_addon_count =
            available_for_records
                .checked_div(3)
                .ok_or(AuthenticationError::LengthOverflow {
                    field: "contextual addon minimum record division",
                })?;
        if expected_addon_count > feasible_addon_count {
            return Err(AuthenticationError::ContextualAddonCountInfeasible {
                expected_addon_count,
                available: available_for_records,
                minimum_record_bytes: 3,
            });
        }
        let mut addons = Vec::new();
        addons
            .try_reserve_exact(expected_addon_count)
            .map_err(|source: TryReserveError| AuthenticationError::Allocation {
                field: "contextual addon records",
                source,
            })?;
        for _ in 0..expected_addon_count {
            addons.push(read_addon_record(reader)?);
        }
        let banned_count = reader.read_u32_le()?;
        let remaining_banned_bytes = reader.remaining()?;
        let banned_count_usize =
            usize::try_from(banned_count).map_err(|_| AuthenticationError::LengthOverflow {
                field: "banned-addon count host length",
            })?;
        let feasible_banned_count =
            remaining_banned_bytes
                .checked_div(44)
                .ok_or(AuthenticationError::LengthOverflow {
                    field: "banned addon record division",
                })?;
        if banned_count_usize > feasible_banned_count {
            return Err(AuthenticationError::BannedAddonCountInfeasible {
                count: banned_count,
                remaining: remaining_banned_bytes,
            });
        }
        let mut banned_addons = Vec::new();
        banned_addons
            .try_reserve_exact(banned_count_usize)
            .map_err(|source: TryReserveError| AuthenticationError::Allocation {
                field: "banned addon records",
                source,
            })?;
        for _ in 0..banned_count_usize {
            banned_addons.push(read_banned_addon(reader)?);
        }
        Ok(Self {
            addons,
            banned_addons,
        })
    }

    /// Encodes a complete response body without a contextual addon-count prefix.
    ///
    /// # Errors
    ///
    /// Returns checked-length, count-width, or allocation errors without
    /// exposing partial output.
    #[must_use = "handle authentication body encoding errors"]
    pub fn encode_body(&self) -> Result<Vec<u8>, AuthenticationError> {
        let encoded_length = self.encoded_body_len()?;
        let banned_count = u32::try_from(self.banned_addons.len()).map_err(|_| {
            AuthenticationError::LengthOverflow {
                field: "banned-addon count u32",
            }
        })?;
        let mut writer = Writer::with_capacity(encoded_length)?;
        for addon in &self.addons {
            write_addon_record(&mut writer, addon)?;
        }
        writer.write_u32_le(banned_count)?;
        for banned in &self.banned_addons {
            writer.write_u32_le(banned.id)?;
            writer.write_bytes(&banned.name_hash)?;
            writer.write_bytes(&banned.version_hash)?;
            writer.write_u32_le(banned.timestamp)?;
            writer.write_u32_le(banned.status)?;
        }
        Ok(writer.finish())
    }

    /// Returns the checked exact encoded body length.
    ///
    /// # Errors
    ///
    /// Returns a typed length error if the host-size calculation overflows or
    /// the banned-addon count does not fit its on-wire u32 field.
    #[must_use = "handle addon-info length calculation errors"]
    pub fn encoded_body_len(&self) -> Result<usize, AuthenticationError> {
        u32::try_from(self.banned_addons.len()).map_err(|_| {
            AuthenticationError::LengthOverflow {
                field: "banned-addon count u32",
            }
        })?;
        let mut length = 4_usize;
        for addon in &self.addons {
            length = length.checked_add(addon_record_len(addon)?).ok_or(
                AuthenticationError::LengthOverflow {
                    field: "addon-info body length",
                },
            )?;
        }
        let banned_length = self.banned_addons.len().checked_mul(44).ok_or(
            AuthenticationError::LengthOverflow {
                field: "banned-addon records length",
            },
        )?;
        length
            .checked_add(banned_length)
            .ok_or(AuthenticationError::LengthOverflow {
                field: "addon-info complete body length",
            })
    }

    /// Borrows contextual addon records in their wire order.
    #[must_use]
    pub fn addons(&self) -> &[AddonRecord] {
        &self.addons
    }

    /// Borrows banned-addon records in wire order.
    #[must_use]
    pub fn banned_addons(&self) -> &[BannedAddon] {
        &self.banned_addons
    }
}

fn read_addon_record(reader: &mut Reader<'_>) -> Result<AddonRecord, AuthenticationError> {
    let state = reader.read_u8()?;
    let uses_key_or_crc = reader.read_u8()?;
    let key_data = if uses_key_or_crc == 0 {
        None
    } else {
        let selector = reader.read_u8()?;
        let public_key = if selector == 0 {
            None
        } else {
            Some(reader.read_array::<256>()?)
        };
        let update_flag = reader.read_u32_le()?;
        Some(AddonKeyData::try_new(selector, public_key, update_flag)?)
    };
    let url_selector = reader.read_u8()?;
    let url = if url_selector == 0 {
        None
    } else {
        Some(WireCString::try_from_bytes(reader.c_string()?)?)
    };
    AddonRecord::try_new(state, uses_key_or_crc, key_data, url_selector, url)
}

fn read_banned_addon(reader: &mut Reader<'_>) -> Result<BannedAddon, AuthenticationError> {
    Ok(BannedAddon::new(
        reader.read_u32_le()?,
        reader.read_array::<16>()?,
        reader.read_array::<16>()?,
        reader.read_u32_le()?,
        reader.read_u32_le()?,
    ))
}

fn write_addon_record(writer: &mut Writer, addon: &AddonRecord) -> Result<(), AuthenticationError> {
    writer.write_u8(addon.state)?;
    writer.write_u8(addon.uses_key_or_crc)?;
    if let Some(key_data) = &addon.key_data {
        writer.write_u8(key_data.selector)?;
        if let Some(public_key) = &key_data.public_key {
            writer.write_bytes(public_key)?;
        }
        writer.write_u32_le(key_data.update_flag)?;
    }
    writer.write_u8(addon.url_selector)?;
    if let Some(url) = &addon.url {
        write_c_string(writer, url)?;
    }
    Ok(())
}

fn addon_record_len(addon: &AddonRecord) -> Result<usize, AuthenticationError> {
    let mut length = 3_usize;
    if let Some(key_data) = &addon.key_data {
        length = length
            .checked_add(5)
            .ok_or(AuthenticationError::LengthOverflow {
                field: "addon key/update record length",
            })?;
        if key_data.public_key.is_some() {
            length = length
                .checked_add(256)
                .ok_or(AuthenticationError::LengthOverflow {
                    field: "addon public-key record length",
                })?;
        }
    }
    if let Some(url) = &addon.url {
        let url_length =
            url.as_bytes()
                .len()
                .checked_add(1)
                .ok_or(AuthenticationError::LengthOverflow {
                    field: "addon URL NUL terminator",
                })?;
        length = length
            .checked_add(url_length)
            .ok_or(AuthenticationError::LengthOverflow {
                field: "addon URL record length",
            })?;
    }
    Ok(length)
}

fn write_c_string(writer: &mut Writer, value: &WireCString) -> Result<(), AuthenticationError> {
    writer.write_bytes(value.as_bytes())?;
    writer.write_u8(0)?;
    Ok(())
}
