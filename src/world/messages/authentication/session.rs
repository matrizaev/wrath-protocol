//! Wire message: `CMSG_AUTH_SESSION` (client to server, opcode `0x01ED`).

use std::collections::TryReserveError;
use std::fmt;

use super::AuthenticationError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{CLIENT_BUILD, WireCString};
use crate::world::envelope::{
    ZlibCompressionLevel, compress_zlib_stream, decompress_zlib_stream,
    validate_inflated_output_limit,
};

/// One addon in the expanded `CMSG_AUTH_SESSION` addon stream.
///
/// The stream record is a NUL-terminated raw-byte name, one raw selector byte,
/// and two little-endian u32 words. These values are protocol data, not addon
/// trust decisions.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct AuthAddon {
    name: WireCString,
    flags: u8,
    crc_or_unknown: u32,
    unknown: u32,
}

impl AuthAddon {
    /// Creates one expanded addon record.
    pub const fn new(name: WireCString, flags: u8, crc_or_unknown: u32, unknown: u32) -> Self {
        Self {
            name,
            flags,
            crc_or_unknown,
            unknown,
        }
    }

    /// Borrows the raw addon name bytes.
    #[must_use]
    pub fn name(&self) -> &WireCString {
        &self.name
    }

    /// Returns the raw addon selector byte.
    #[must_use]
    pub const fn flags(&self) -> u8 {
        self.flags
    }

    /// Returns the first raw u32 addon word.
    #[must_use]
    pub const fn crc_or_unknown(&self) -> u32 {
        self.crc_or_unknown
    }

    /// Returns the second raw u32 addon word.
    #[must_use]
    pub const fn unknown(&self) -> u32 {
        self.unknown
    }
}

/// Input fields used to construct a validated auth-session message.
///
/// `client_proof` is omitted from this type's `Debug` output. The build and
/// expanded addon-stream size are checked by `TryFrom<AuthSessionFields>`.
#[derive(Clone, Eq, Hash, PartialEq)]
#[must_use]
pub struct AuthSessionFields {
    /// Fixed-target client build, encoded as a u32.
    pub client_build: u32,
    /// Raw login-server identifier.
    pub login_server_id: u32,
    /// Raw NUL-terminated account bytes.
    pub account: WireCString,
    /// Raw login-server type word.
    pub login_server_type: u32,
    /// Client seed word.
    pub client_seed: u32,
    /// Raw region identifier.
    pub region_id: u32,
    /// Raw battleground identifier.
    pub battleground_id: u32,
    /// Raw realm identifier.
    pub realm_id: u32,
    /// Raw 64-bit denial-of-service response.
    pub dos_response: u64,
    /// Client proof; deliberately redacted by `Debug`.
    pub client_proof: [u8; 20],
    /// Expanded addon records, before zlib compression.
    pub addons: Vec<AuthAddon>,
    /// Final timestamp word in the expanded addon stream.
    pub current_time: u32,
}

impl fmt::Debug for AuthSessionFields {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("AuthSessionFields")
            .field("client_build", &self.client_build)
            .field("login_server_id", &self.login_server_id)
            .field("account", &self.account)
            .field("login_server_type", &self.login_server_type)
            .field("client_seed", &self.client_seed)
            .field("region_id", &self.region_id)
            .field("battleground_id", &self.battleground_id)
            .field("realm_id", &self.realm_id)
            .field("dos_response", &self.dos_response)
            .field("client_proof", &"<redacted>")
            .field("addons", &self.addons)
            .field("current_time", &self.current_time)
            .finish()
    }
}

/// Validated `CMSG_AUTH_SESSION` fields and expanded addon records.
///
/// The core fields occupy 56 bytes plus the account's raw bytes and NUL, then
/// the body carries a u32 expanded-size word and, when nonzero, one zlib stream.
/// The expanded stream is `u32 addon_count`, repeated `(CString, u8, u32, u32)`
/// records, and a final u32 timestamp. Its size is `8 + Σ(name_octets + 10)`.
/// Native `GetAddOnInfoRequest` contains a conditional early return before the
/// suffix, but normal-auth reachability is unproven; this decoder requires the
/// size word. `AzerothCore` returns when a present suffix declares size zero, so
/// the exact zero-size form is a source-backed fallback, not native evidence.
#[derive(Clone, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgAuthSession {
    client_build: u32,
    login_server_id: u32,
    account: WireCString,
    login_server_type: u32,
    client_seed: u32,
    region_id: u32,
    battleground_id: u32,
    realm_id: u32,
    dos_response: u64,
    client_proof: [u8; 20],
    addons: Vec<AuthAddon>,
    current_time: u32,
    addon_section: AuthAddonSection,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum AuthAddonSection {
    DeclaredEmpty,
    Expanded,
}

impl fmt::Debug for CmsgAuthSession {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("CmsgAuthSession")
            .field("client_build", &self.client_build)
            .field("login_server_id", &self.login_server_id)
            .field("account", &self.account)
            .field("login_server_type", &self.login_server_type)
            .field("client_seed", &self.client_seed)
            .field("region_id", &self.region_id)
            .field("battleground_id", &self.battleground_id)
            .field("realm_id", &self.realm_id)
            .field("dos_response", &self.dos_response)
            .field("client_proof", &"<redacted>")
            .field("addons", &self.addons)
            .field("current_time", &self.current_time)
            .field("addon_section", &self.addon_section)
            .finish()
    }
}

impl TryFrom<AuthSessionFields> for CmsgAuthSession {
    type Error = AuthenticationError;

    /// Validates and owns a complete auth-session message.
    ///
    /// # Errors
    ///
    /// Returns [`AuthenticationError::UnsupportedBuild`] unless the build is
    /// 12340, or a checked-length error if the expanded addon stream cannot fit
    /// its native u32 size/count fields.
    fn try_from(fields: AuthSessionFields) -> Result<Self, Self::Error> {
        if fields.client_build != u32::from(CLIENT_BUILD) {
            return Err(AuthenticationError::UnsupportedBuild {
                actual: fields.client_build,
            });
        }
        expanded_addon_stream_len(&fields.addons)?;
        u32::try_from(fields.addons.len()).map_err(|_| AuthenticationError::LengthOverflow {
            field: "auth-session addon count u32",
        })?;
        Ok(Self {
            client_build: fields.client_build,
            login_server_id: fields.login_server_id,
            account: fields.account,
            login_server_type: fields.login_server_type,
            client_seed: fields.client_seed,
            region_id: fields.region_id,
            battleground_id: fields.battleground_id,
            realm_id: fields.realm_id,
            dos_response: fields.dos_response,
            client_proof: fields.client_proof,
            addons: fields.addons,
            current_time: fields.current_time,
            addon_section: AuthAddonSection::Expanded,
        })
    }
}

impl CmsgAuthSession {
    /// Client-to-server world opcode.
    pub const OPCODE: u32 = 0x01ED;

    /// Decodes one complete body and inflates its addon stream under a caller limit.
    ///
    /// The addon suffix begins with a u32 expanded length followed by zlib bytes
    /// through the enclosing body boundary. A zero length is accepted as an
    /// AzerothCore-backed empty-addon form and requires no tail. Declared length
    /// is checked before inflation and against actual output. A returned
    /// output-limit error is caller policy, not native wire invalidity.
    ///
    /// # Errors
    ///
    /// Returns typed truncation/trailing/build/count/size/compression/allocation
    /// errors. The proof is never included in an error diagnostic.
    #[must_use = "handle authentication body decoding errors"]
    pub fn decode_body(body: &[u8], output_limit: usize) -> Result<Self, AuthenticationError> {
        let mut reader = Reader::new(body);
        let client_build = reader.read_u32_le()?;
        if client_build != u32::from(CLIENT_BUILD) {
            return Err(AuthenticationError::UnsupportedBuild {
                actual: client_build,
            });
        }
        let login_server_id = reader.read_u32_le()?;
        let account_bytes = reader.c_string()?;
        let account = WireCString::try_from_bytes(account_bytes)?;
        let login_server_type = reader.read_u32_le()?;
        let client_seed = reader.read_u32_le()?;
        let region_id = reader.read_u32_le()?;
        let battleground_id = reader.read_u32_le()?;
        let realm_id = reader.read_u32_le()?;
        let dos_response = reader.read_u64_le()?;
        let client_proof = reader.read_array::<20>()?;
        let declared_expanded_size = reader.read_u32_le()?;
        let (addons, current_time, addon_section) = if declared_expanded_size == 0 {
            reader.finish()?;
            (Vec::new(), 0, AuthAddonSection::DeclaredEmpty)
        } else {
            let compressed_length = reader.remaining()?;
            let compressed_addons = reader.take(compressed_length)?;
            reader.finish()?;
            let declared_length = usize::try_from(declared_expanded_size).map_err(|_| {
                AuthenticationError::LengthOverflow {
                    field: "auth-session declared expanded size",
                }
            })?;
            validate_inflated_output_limit(declared_length, output_limit)?;
            let expanded_addons = decompress_zlib_stream(compressed_addons, output_limit)?;
            if expanded_addons.len() != declared_length {
                return Err(AuthenticationError::ExpandedAddonSizeMismatch {
                    declared: declared_expanded_size,
                    actual: expanded_addons.len(),
                });
            }
            let (addons, current_time) = decode_expanded_addons(&expanded_addons)?;
            (addons, current_time, AuthAddonSection::Expanded)
        };
        let mut session = Self::try_from(AuthSessionFields {
            client_build,
            login_server_id,
            account,
            login_server_type,
            client_seed,
            region_id,
            battleground_id,
            realm_id,
            dos_response,
            client_proof,
            addons,
            current_time,
        })?;
        session.addon_section = addon_section;
        Ok(session)
    }

    /// Compresses the expanded addon stream once and prepares the complete body.
    ///
    /// The returned object owns the exact bytes and exposes their measured
    /// length; callers should retain it rather than recompressing to estimate
    /// output size.
    ///
    /// # Errors
    ///
    /// Returns typed compression, checked-length, or allocation failures. No
    /// partial body is exposed on failure.
    #[must_use = "handle prepared auth-session body"]
    pub fn prepare_body(
        &self,
        level: ZlibCompressionLevel,
    ) -> Result<PreparedAuthSessionBody, AuthenticationError> {
        let (declared_expanded_size, compressed_addons) = match self.addon_section {
            AuthAddonSection::DeclaredEmpty => (0, Vec::new()),
            AuthAddonSection::Expanded => {
                let expanded_length = expanded_addon_stream_len(&self.addons)?;
                let expanded_length_u32 = u32::try_from(expanded_length).map_err(|_| {
                    AuthenticationError::LengthOverflow {
                        field: "auth-session expanded addon size u32",
                    }
                })?;
                let expanded =
                    encode_expanded_addons(&self.addons, self.current_time, expanded_length)?;
                let compressed = compress_zlib_stream(&expanded, level)?;
                (expanded_length_u32, compressed)
            }
        };
        let core_length = auth_session_core_length(self.account.as_bytes().len())?;
        let suffix_length = 4_usize.checked_add(compressed_addons.len()).ok_or(
            AuthenticationError::LengthOverflow {
                field: "auth-session addon suffix length",
            },
        )?;
        let body_length =
            core_length
                .checked_add(suffix_length)
                .ok_or(AuthenticationError::LengthOverflow {
                    field: "auth-session complete body length",
                })?;
        let mut writer = Writer::with_capacity(body_length)?;
        writer.write_u32_le(self.client_build)?;
        writer.write_u32_le(self.login_server_id)?;
        write_c_string(&mut writer, &self.account)?;
        writer.write_u32_le(self.login_server_type)?;
        writer.write_u32_le(self.client_seed)?;
        writer.write_u32_le(self.region_id)?;
        writer.write_u32_le(self.battleground_id)?;
        writer.write_u32_le(self.realm_id)?;
        writer.write_u64_le(self.dos_response)?;
        writer.write_bytes(&self.client_proof)?;
        writer.write_u32_le(declared_expanded_size)?;
        writer.write_bytes(&compressed_addons)?;
        Ok(PreparedAuthSessionBody {
            bytes: writer.finish(),
        })
    }

    /// Returns the fixed-target client build.
    #[must_use]
    pub const fn client_build(&self) -> u32 {
        self.client_build
    }

    /// Returns the raw login-server identifier.
    #[must_use]
    pub const fn login_server_id(&self) -> u32 {
        self.login_server_id
    }

    /// Borrows the raw account bytes, excluding the wire NUL.
    #[must_use]
    pub fn account(&self) -> &WireCString {
        &self.account
    }

    /// Returns the raw login-server type word.
    #[must_use]
    pub const fn login_server_type(&self) -> u32 {
        self.login_server_type
    }

    /// Returns the client seed word.
    #[must_use]
    pub const fn client_seed(&self) -> u32 {
        self.client_seed
    }

    /// Returns the raw region identifier.
    #[must_use]
    pub const fn region_id(&self) -> u32 {
        self.region_id
    }

    /// Returns the raw battleground identifier.
    #[must_use]
    pub const fn battleground_id(&self) -> u32 {
        self.battleground_id
    }

    /// Returns the raw realm identifier.
    #[must_use]
    pub const fn realm_id(&self) -> u32 {
        self.realm_id
    }

    /// Returns the raw denial-of-service response.
    #[must_use]
    pub const fn dos_response(&self) -> u64 {
        self.dos_response
    }

    /// Borrows the client proof; formatted diagnostics redact it.
    #[must_use]
    pub const fn client_proof(&self) -> &[u8; 20] {
        &self.client_proof
    }

    /// Borrows expanded addon records in wire order.
    #[must_use]
    pub fn addons(&self) -> &[AuthAddon] {
        &self.addons
    }

    /// Returns the final timestamp in the expanded addon stream.
    #[must_use]
    pub const fn current_time(&self) -> u32 {
        self.current_time
    }
}

/// Complete prepared auth-session body, including compressed addon data.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct PreparedAuthSessionBody {
    bytes: Vec<u8>,
}

impl PreparedAuthSessionBody {
    /// Borrows the complete prepared message body.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// Returns the exact complete body length without recompression.
    #[must_use]
    pub fn encoded_body_len(&self) -> usize {
        self.bytes.len()
    }

    /// Consumes the prepared body and returns its complete bytes.
    #[must_use]
    pub fn into_bytes(self) -> Vec<u8> {
        self.bytes
    }
}

fn decode_expanded_addons(input: &[u8]) -> Result<(Vec<AuthAddon>, u32), AuthenticationError> {
    let mut reader = Reader::new(input);
    let count = reader.read_u32_le()?;
    let remaining = reader.remaining()?;
    let available =
        remaining
            .checked_sub(4)
            .ok_or(AuthenticationError::AuthAddonCountInfeasible {
                count,
                available: 0,
                minimum_record_bytes: 10,
            })?;
    let count_usize = usize::try_from(count).map_err(|_| AuthenticationError::LengthOverflow {
        field: "auth-session addon count host length",
    })?;
    let feasible_count = available
        .checked_div(10)
        .ok_or(AuthenticationError::LengthOverflow {
            field: "auth-session minimum addon record division",
        })?;
    if count_usize > feasible_count {
        return Err(AuthenticationError::AuthAddonCountInfeasible {
            count,
            available,
            minimum_record_bytes: 10,
        });
    }
    let mut addons = Vec::new();
    addons
        .try_reserve_exact(count_usize)
        .map_err(|source: TryReserveError| AuthenticationError::Allocation {
            field: "auth-session addon records",
            source,
        })?;
    for _ in 0..count_usize {
        let name_bytes = reader.c_string()?;
        let name = WireCString::try_from_bytes(name_bytes)?;
        let flags = reader.read_u8()?;
        let crc_or_unknown = reader.read_u32_le()?;
        let unknown = reader.read_u32_le()?;
        addons.push(AuthAddon::new(name, flags, crc_or_unknown, unknown));
    }
    let current_time = reader.read_u32_le()?;
    reader.finish()?;
    Ok((addons, current_time))
}

fn encode_expanded_addons(
    addons: &[AuthAddon],
    current_time: u32,
    expanded_length: usize,
) -> Result<Vec<u8>, AuthenticationError> {
    let count = u32::try_from(addons.len()).map_err(|_| AuthenticationError::LengthOverflow {
        field: "auth-session addon count u32",
    })?;
    let mut writer = Writer::with_capacity(expanded_length)?;
    writer.write_u32_le(count)?;
    for addon in addons {
        write_c_string(&mut writer, &addon.name)?;
        writer.write_u8(addon.flags)?;
        writer.write_u32_le(addon.crc_or_unknown)?;
        writer.write_u32_le(addon.unknown)?;
    }
    writer.write_u32_le(current_time)?;
    Ok(writer.finish())
}

fn expanded_addon_stream_len(addons: &[AuthAddon]) -> Result<usize, AuthenticationError> {
    let mut length = 8_usize;
    for addon in addons {
        let record_length = addon.name.as_bytes().len().checked_add(10).ok_or(
            AuthenticationError::LengthOverflow {
                field: "auth-session addon record length",
            },
        )?;
        length = length
            .checked_add(record_length)
            .ok_or(AuthenticationError::LengthOverflow {
                field: "auth-session expanded addon stream length",
            })?;
    }
    u32::try_from(length).map_err(|_| AuthenticationError::LengthOverflow {
        field: "auth-session expanded addon stream u32",
    })?;
    Ok(length)
}

fn auth_session_core_length(account_length: usize) -> Result<usize, AuthenticationError> {
    account_length
        .checked_add(57)
        .ok_or(AuthenticationError::LengthOverflow {
            field: "auth-session fixed prefix and account length",
        })
}

fn write_c_string(writer: &mut Writer, value: &WireCString) -> Result<(), AuthenticationError> {
    writer.write_bytes(value.as_bytes())?;
    writer.write_u8(0)?;
    Ok(())
}
