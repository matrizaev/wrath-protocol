use super::SocialError;
use super::wire::{
    add_length, checked_count, read_cstring, read_cstring_with_wire_limit, reserve,
    validate_string_length, wire_count,
};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::WireCString;

/// Maximum response content bytes fitting the native WHOIS receiver's 0x100-byte buffer.
pub const MAX_WHOIS_RESPONSE_BYTES: usize = 255;

const WHOIS_RESPONSE_MAX_WIRE_BYTES: usize = 256;

pub(super) fn rwhois_account_count(count: usize) -> Result<u32, SocialError> {
    let count = wire_count(count, "SMSG_RWHOIS account count")?;
    if count == u32::MAX {
        return Err(SocialError::ReservedRWhoisAccountCount);
    }
    Ok(count)
}

/// Client account/character lookup request (`CMSG_WHOIS`, opcode `0x0064`).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgWhois {
    /// Raw character-name bytes.
    pub character_name: WireCString,
}

impl CmsgWhois {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0064;

    /// Decodes exactly one NUL-terminated character name.
    ///
    /// # Errors
    /// Returns typed errors for truncation, allocation failure, or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, SocialError> {
        let mut reader = Reader::new(input);
        let message = Self {
            character_name: read_cstring(&mut reader)?,
        };
        reader.finish()?;
        Ok(message)
    }

    /// Returns checked body length including name terminator.
    ///
    /// # Errors
    /// Returns string-length or checked arithmetic errors.
    pub fn encoded_body_len(&self) -> Result<usize, SocialError> {
        Ok(self.character_name.encoded_nul_len()?)
    }

    /// Encodes one NUL-terminated character name.
    ///
    /// # Errors
    /// Returns typed write, string, allocation, or checked-length errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, SocialError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.character_name.write_terminated(&mut writer)?;
        Ok(writer.finish())
    }
}

/// Server account/character lookup response (`SMSG_RWHOIS`, opcode `0x01FE`).
///
/// Native client reads a u32 account count. `u32::MAX` is failure, zero means
/// not found, and `1..=u32::MAX - 1` selects records containing account
/// `CString`, character count, current-character index, then that many character
/// `CStrings`. The failure sentinel cannot be an encoded account count.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgRWhois {
    response: RWhoisResponse,
}

/// Account lookup result selected by the native u32 count sentinel.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub enum RWhoisResponse {
    /// Native `0xFFFF_FFFF` failure sentinel.
    Failure,
    /// Native zero-account not-found form.
    NotFound,
    /// One or more account records.
    Accounts(Vec<RWhoisAccount>),
}

/// One account and its matching character names in an `SMSG_RWHOIS` body.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct RWhoisAccount {
    /// Raw account-name bytes.
    pub account_name: WireCString,
    /// Raw selected-character index; native compares it with each zero-based index.
    pub current_character: u32,
    /// Character names in wire order.
    pub characters: Vec<WireCString>,
}

impl SmsgRWhois {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x01FE;

    /// Constructs a response and rejects empty lists or counts colliding with
    /// the native `u32::MAX` failure sentinel.
    ///
    /// # Errors
    /// Returns [`SocialError::EmptyRWhoisAccounts`],
    /// [`SocialError::ReservedRWhoisAccountCount`], or an account-count width error.
    pub fn new(response: RWhoisResponse) -> Result<Self, SocialError> {
        if let RWhoisResponse::Accounts(accounts) = &response {
            if accounts.is_empty() {
                return Err(SocialError::EmptyRWhoisAccounts);
            }
            rwhois_account_count(accounts.len())?;
        }
        Ok(Self { response })
    }

    /// Borrows the selected count-sentinel response.
    #[must_use]
    pub const fn response(&self) -> &RWhoisResponse {
        &self.response
    }

    /// Decodes the native account-count sentinel and nested account records.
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
        let raw_account_count = reader.read_u32_le()?;
        if raw_account_count == u32::MAX {
            return Self::new(RWhoisResponse::Failure);
        }
        if raw_account_count == 0 {
            return Self::new(RWhoisResponse::NotFound);
        }

        let account_count =
            checked_count(reader, raw_account_count, 9, "SMSG_RWHOIS account count")?;
        let mut accounts = Vec::new();
        reserve(&mut accounts, account_count)?;
        for _ in 0..account_count {
            let account_name = read_cstring(reader)?;
            let raw_character_count = reader.read_u32_le()?;
            let current_character = reader.read_u32_le()?;
            let character_count = checked_count(
                reader,
                raw_character_count,
                1,
                "SMSG_RWHOIS character count",
            )?;
            let mut characters = Vec::new();
            reserve(&mut characters, character_count)?;
            for _ in 0..character_count {
                characters.push(read_cstring(reader)?);
            }
            accounts.push(RWhoisAccount {
                account_name,
                current_character,
                characters,
            });
        }
        Self::new(RWhoisResponse::Accounts(accounts))
    }

    /// Returns checked body length for selected sentinel or nested records.
    ///
    /// # Errors
    /// Returns count-width, string-length, or checked arithmetic errors.
    pub fn encoded_body_len(&self) -> Result<usize, SocialError> {
        match &self.response {
            RWhoisResponse::Failure | RWhoisResponse::NotFound => Ok(4),
            RWhoisResponse::Accounts(accounts) => {
                rwhois_account_count(accounts.len())?;
                if accounts.is_empty() {
                    return Err(SocialError::EmptyRWhoisAccounts);
                }
                let mut length = 4;
                for account in accounts {
                    length = add_length(
                        length,
                        account.account_name.encoded_nul_len()?,
                        "SMSG_RWHOIS account name",
                    )?;
                    length = add_length(length, 8, "SMSG_RWHOIS character counts")?;
                    wire_count(account.characters.len(), "SMSG_RWHOIS character count")?;
                    for character in &account.characters {
                        length = add_length(
                            length,
                            character.encoded_nul_len()?,
                            "SMSG_RWHOIS character names",
                        )?;
                    }
                }
                Ok(length)
            }
        }
    }

    /// Encodes failure/not-found sentinel or nested account records.
    ///
    /// # Errors
    /// Returns typed write, string, count-width, or checked-length errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, SocialError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        match &self.response {
            RWhoisResponse::Failure => writer.write_u32_le(u32::MAX)?,
            RWhoisResponse::NotFound => writer.write_u32_le(0)?,
            RWhoisResponse::Accounts(accounts) => {
                writer.write_u32_le(rwhois_account_count(accounts.len())?)?;
                for account in accounts {
                    account.account_name.write_terminated(&mut writer)?;
                    writer.write_u32_le(wire_count(
                        account.characters.len(),
                        "SMSG_RWHOIS character count",
                    )?)?;
                    writer.write_u32_le(account.current_character)?;
                    for character in &account.characters {
                        character.write_terminated(&mut writer)?;
                    }
                }
            }
        }
        Ok(writer.finish())
    }
}

/// Server text response (`SMSG_WHOIS`, opcode `0x0065`).
///
/// The native receiver copies this `CString` into a 0x100-byte buffer, including
/// NUL. Decoder and encoder enforce the resulting 255-byte content maximum;
/// longer values make the native helper overrun its packet cursor.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgWhois {
    /// Raw response bytes.
    pub message: WireCString,
}

impl SmsgWhois {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0065;

    /// Decodes exactly one NUL-terminated message.
    ///
    /// # Errors
    /// Returns typed errors for truncation, allocation failure, or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, SocialError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, SocialError> {
        Ok(Self {
            message: read_cstring_with_wire_limit(reader, WHOIS_RESPONSE_MAX_WIRE_BYTES)?,
        })
    }

    /// Returns checked body length including message terminator.
    ///
    /// # Errors
    /// Returns string-length or checked arithmetic errors.
    pub fn encoded_body_len(&self) -> Result<usize, SocialError> {
        validate_string_length(
            "SMSG_WHOIS response",
            &self.message,
            MAX_WHOIS_RESPONSE_BYTES,
        )?;
        Ok(self.message.encoded_nul_len()?)
    }

    /// Encodes one NUL-terminated response message.
    ///
    /// # Errors
    /// Returns typed write, string, allocation, or checked-length errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, SocialError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.message.write_terminated(&mut writer)?;
        Ok(writer.finish())
    }
}
