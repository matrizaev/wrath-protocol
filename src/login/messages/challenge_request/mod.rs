//! Client logon and reconnect challenge request packets for login protocol 8.
//!
//! Wire messages: `CMD_AUTH_LOGON_CHALLENGE_Client` (C→S, opcode `0x00`) and
//! `CMD_AUTH_RECONNECT_CHALLENGE_Client` (C→S, opcode `0x02`).
//!
//! Both complete packet layouts contain a four-byte opcode/protocol/body-length
//! header followed by a fixed 30-byte body and a one-byte-length UTF-8 name.

use std::net::Ipv4Addr;
use std::str;

pub use self::error::ChallengeError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{CLIENT_BUILD, CLIENT_VERSION, LOGIN_PROTOCOL_VERSION};

mod error;

const LOGON_OPCODE: u8 = 0x00;
const RECONNECT_OPCODE: u8 = 0x02;
const HEADER_LENGTH: usize = 4;
const ACCOUNT_NAME_OFFSET: usize = 34;
const FIXED_BODY_LENGTH: u16 = 30;
const MINIMUM_BODY_LENGTH: u16 = FIXED_BODY_LENGTH;
const MAXIMUM_BODY_LENGTH: u16 = 285;
const GAME_TAG: [u8; 4] = *b"WoW\0";

/// Raw metadata carried by either build-12340 challenge request.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct ChallengeMetadata {
    /// Four platform bytes, preserved without interpretation.
    pub platform: [u8; 4],
    /// Four operating-system bytes, preserved without interpretation.
    pub operating_system: [u8; 4],
    /// Four locale bytes, preserved without interpretation.
    pub locale: [u8; 4],
    /// Signed UTC offset in minutes, as carried on the wire.
    pub utc_offset_minutes: i32,
    /// Claimed IPv4 metadata in network-octet order, not peer verification.
    pub claimed_ip: Ipv4Addr,
}

/// Validated shared fields of a logon or reconnect challenge request.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ChallengeData {
    metadata: ChallengeMetadata,
    account_name: String,
    account_byte_len: u8,
    encoded_packet_len: usize,
}

impl ChallengeData {
    fn new(metadata: ChallengeMetadata, account_name: String) -> Result<Self, ChallengeError> {
        let account_byte_len =
            u8::try_from(account_name.len()).map_err(|_| ChallengeError::AccountNameTooLong {
                actual: account_name.len(),
                maximum: usize::from(u8::MAX),
            })?;
        let encoded_packet_len = HEADER_LENGTH
            .checked_add(usize::from(FIXED_BODY_LENGTH))
            .and_then(|length| length.checked_add(usize::from(account_byte_len)))
            .ok_or(ChallengeError::LengthOverflow {
                field: "complete challenge packet",
            })?;
        Ok(Self {
            metadata,
            account_name,
            account_byte_len,
            encoded_packet_len,
        })
    }

    /// Returns the preserved client metadata.
    #[must_use]
    pub const fn metadata(&self) -> &ChallengeMetadata {
        &self.metadata
    }

    /// Returns the exact account spelling and Unicode content from the packet.
    #[must_use]
    pub fn account_name(&self) -> &str {
        &self.account_name
    }

    /// Returns account-name length in UTF-8 wire bytes.
    #[must_use]
    pub const fn account_byte_len(&self) -> u8 {
        self.account_byte_len
    }
}

/// One complete client-to-server challenge request, including its opcode.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CmsgChallengeRequest {
    /// Initial logon challenge, opcode `0x00`.
    Logon(ChallengeData),
    /// Reconnect challenge, opcode `0x02`.
    Reconnect(ChallengeData),
}

impl CmsgChallengeRequest {
    /// Constructs a validated initial logon challenge request.
    ///
    /// # Errors
    ///
    /// Returns [`ChallengeError::AccountNameTooLong`] when the UTF-8 name
    /// exceeds the one-byte wire length.
    pub fn logon(
        metadata: ChallengeMetadata,
        account_name: String,
    ) -> Result<Self, ChallengeError> {
        ChallengeData::new(metadata, account_name).map(Self::Logon)
    }

    /// Constructs a validated reconnect challenge request.
    ///
    /// # Errors
    ///
    /// Returns [`ChallengeError::AccountNameTooLong`] when the UTF-8 name
    /// exceeds the one-byte wire length.
    pub fn reconnect(
        metadata: ChallengeMetadata,
        account_name: String,
    ) -> Result<Self, ChallengeError> {
        ChallengeData::new(metadata, account_name).map(Self::Reconnect)
    }

    /// Decodes exactly one complete client challenge packet.
    ///
    /// The four-byte header declares a body of `30 + N` bytes, where `N` is
    /// the following one-byte UTF-8 account-name length. Trailing bytes fail.
    ///
    /// # Errors
    ///
    /// Returns typed errors for truncation, trailing data, unsupported opcode
    /// or target constants, invalid lengths, invalid UTF-8, and allocation
    /// failure.
    pub fn decode_packet(input: &[u8]) -> Result<Self, ChallengeError> {
        let mut packet = Reader::new(input);
        let opcode = packet.read_u8()?;
        let protocol = packet.read_u8()?;
        let body_length = packet.read_u16_le()?;

        let request_kind = match opcode {
            LOGON_OPCODE => Self::Logon,
            RECONNECT_OPCODE => Self::Reconnect,
            actual => return Err(ChallengeError::UnexpectedOpcode { actual }),
        };
        if protocol != LOGIN_PROTOCOL_VERSION {
            return Err(ChallengeError::UnsupportedProtocol { actual: protocol });
        }
        if !(MINIMUM_BODY_LENGTH..=MAXIMUM_BODY_LENGTH).contains(&body_length) {
            return Err(ChallengeError::InvalidBodyLength {
                actual: body_length,
                minimum: MINIMUM_BODY_LENGTH,
                maximum: MAXIMUM_BODY_LENGTH,
            });
        }

        let body_bytes = packet.take(usize::from(body_length))?;
        let mut body = Reader::new(body_bytes);
        let game_tag = body.read_array::<4>()?;
        if game_tag != GAME_TAG {
            return Err(ChallengeError::InvalidGameTag { actual: game_tag });
        }
        let version = body.read_array::<3>()?;
        let build = body.read_u16_le()?;
        if version != CLIENT_VERSION || build != CLIENT_BUILD {
            return Err(ChallengeError::UnsupportedClient { version, build });
        }
        let platform = body.read_array::<4>()?;
        let operating_system = body.read_array::<4>()?;
        let locale = body.read_array::<4>()?;
        let utc_offset_minutes = body.read_i32_le()?;
        let claimed_ip = Ipv4Addr::from(body.read_array::<4>()?);
        let name_bytes = body.read_u8()?;
        let expected_body_length = FIXED_BODY_LENGTH.checked_add(u16::from(name_bytes)).ok_or(
            ChallengeError::LengthOverflow {
                field: "declared challenge body",
            },
        )?;
        if body_length != expected_body_length {
            return Err(ChallengeError::InconsistentNameLength {
                body_length,
                name_bytes,
            });
        }

        let account_bytes = body.take(usize::from(name_bytes))?;
        let account_name = match str::from_utf8(account_bytes) {
            Ok(account_name) => account_name,
            Err(source) => {
                let offset = ACCOUNT_NAME_OFFSET
                    .checked_add(source.valid_up_to())
                    .ok_or(ChallengeError::LengthOverflow {
                        field: "invalid account UTF-8 offset",
                    })?;
                return Err(ChallengeError::InvalidAccountUtf8 { offset, source });
            }
        };
        let mut owned_account_name = String::new();
        owned_account_name
            .try_reserve_exact(account_name.len())
            .map_err(|source| ChallengeError::Allocation { source })?;
        owned_account_name.push_str(account_name);
        body.finish()?;
        packet.finish()?;

        let data = ChallengeData::new(
            ChallengeMetadata {
                platform,
                operating_system,
                locale,
                utc_offset_minutes,
                claimed_ip,
            },
            owned_account_name,
        )?;
        Ok(request_kind(data))
    }

    /// Encodes the complete request into a newly reserved packet buffer.
    ///
    /// # Errors
    ///
    /// Returns a typed error if checked size arithmetic or output allocation
    /// fails.
    pub fn encode_packet(&self) -> Result<Vec<u8>, ChallengeError> {
        let data = self.data();
        let body_length = data.encoded_packet_len.checked_sub(HEADER_LENGTH).ok_or(
            ChallengeError::LengthOverflow {
                field: "challenge body length",
            },
        )?;
        let body_length =
            u16::try_from(body_length).map_err(|_| ChallengeError::LengthOverflow {
                field: "challenge body length",
            })?;
        let metadata = data.metadata();
        let mut output = Writer::with_capacity(data.encoded_packet_len)?;
        output.write_u8(self.opcode())?;
        output.write_u8(LOGIN_PROTOCOL_VERSION)?;
        output.write_u16_le(body_length)?;
        output.write_bytes(&GAME_TAG)?;
        output.write_bytes(&CLIENT_VERSION)?;
        output.write_u16_le(CLIENT_BUILD)?;
        output.write_bytes(&metadata.platform)?;
        output.write_bytes(&metadata.operating_system)?;
        output.write_bytes(&metadata.locale)?;
        output.write_bytes(&metadata.utc_offset_minutes.to_le_bytes())?;
        output.write_bytes(&metadata.claimed_ip.octets())?;
        output.write_u8(data.account_byte_len)?;
        output.write_bytes(data.account_name.as_bytes())?;
        Ok(output.finish())
    }

    /// Returns the checked complete packet length, including opcode and header.
    #[must_use]
    pub const fn encoded_packet_len(&self) -> usize {
        self.data().encoded_packet_len
    }

    /// Returns the native challenge opcode.
    #[must_use]
    pub const fn opcode(&self) -> u8 {
        match self {
            Self::Logon(_) => LOGON_OPCODE,
            Self::Reconnect(_) => RECONNECT_OPCODE,
        }
    }

    /// Borrows the validated payload shared by both challenge variants.
    #[must_use]
    pub const fn data(&self) -> &ChallengeData {
        match self {
            Self::Logon(data) | Self::Reconnect(data) => data,
        }
    }
}
