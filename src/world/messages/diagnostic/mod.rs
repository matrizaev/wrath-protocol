//! Build-12340 diagnostic and bot-check message bodies.
//!
//! `SMSG_CHECK_FOR_BOTS` (`0x0015`, S→C) carries one fixed 16-byte key field.
//! `CMSG_BOT_DETECTED2` (`0x0017`, C→S) carries two little-endian words;
//! `CMSG_BOT_DETECTED` (`0x03C0`, C→S) carries three raw octets and 20 raw
//! bytes. Field semantics remain uninterpreted. Complete-body decoders enforce
//! local body boundaries; native suffix and EOF behavior are unproven.

pub use self::error::DiagnosticError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{Guid, WireCString};

mod error;

/// Client-to-server `CMSG_BOT_DETECTED2` (`0x0017`) body.
///
/// The native sender writes two little-endian 32-bit words. The second word is
/// observed as `0x2BD76673`; both values remain raw because server-side field
/// semantics are not established.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgBotDetected2 {
    /// First raw little-endian word.
    pub first_word: u32,
    /// Second raw little-endian word; native sender currently emits a constant.
    pub second_word: u32,
}

impl CmsgBotDetected2 {
    /// Client-to-server `CMSG_BOT_DETECTED2` opcode.
    pub const OPCODE: u32 = 0x0017;

    /// Decodes one complete two-word message body.
    ///
    /// # Errors
    ///
    /// Returns a truncation error for short input or trailing-bytes error for
    /// extra input. Exact-body policy is local; native suffix/EOF behavior is
    /// unproven.
    #[must_use = "handle malformed or incomplete message bodies"]
    pub fn decode_body(input: &[u8]) -> Result<Self, DiagnosticError> {
        let mut reader = Reader::new(input);
        let message = Self {
            first_word: reader.read_u32_le()?,
            second_word: reader.read_u32_le()?,
        };
        reader.finish()?;
        Ok(message)
    }

    /// Encodes the two raw words as an eight-byte body.
    ///
    /// # Errors
    ///
    /// Returns an allocation or checked-output error; no partial output escapes.
    #[must_use = "handle output allocation or size errors"]
    pub fn encode_body(&self) -> Result<Vec<u8>, DiagnosticError> {
        let mut writer = Writer::with_capacity(8)?;
        writer.write_u32_le(self.first_word)?;
        writer.write_u32_le(self.second_word)?;
        Ok(writer.finish())
    }

    /// Returns exact encoded body length, always eight bytes.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        8
    }
}

/// Client-to-server `CMSG_BOT_DETECTED` (`0x03C0`) body.
///
/// The native sender writes three byte fields followed by 20 raw bytes. The
/// latter are preserved without asserting a digest algorithm or purpose.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgBotDetected {
    /// Three raw sender fields, in wire order.
    pub check_bytes: [u8; 3],
    /// Twenty raw bytes, in wire order; contents are uninterpreted.
    pub digest: [u8; 20],
}

impl CmsgBotDetected {
    /// Client-to-server `CMSG_BOT_DETECTED` opcode.
    pub const OPCODE: u32 = 0x03C0;

    /// Decodes one complete 23-byte message body.
    ///
    /// # Errors
    ///
    /// Returns a truncation error for short input or trailing-bytes error for
    /// extra input. Exact-body policy is local; native suffix/EOF behavior is
    /// unproven.
    #[must_use = "handle malformed or incomplete message bodies"]
    pub fn decode_body(input: &[u8]) -> Result<Self, DiagnosticError> {
        let mut reader = Reader::new(input);
        let message = Self {
            check_bytes: reader.read_array::<3>()?,
            digest: reader.read_array::<20>()?,
        };
        reader.finish()?;
        Ok(message)
    }

    /// Encodes the raw fields as a 23-byte body.
    ///
    /// # Errors
    ///
    /// Returns an allocation or checked-output error; no partial output escapes.
    #[must_use = "handle output allocation or size errors"]
    pub fn encode_body(&self) -> Result<Vec<u8>, DiagnosticError> {
        let mut writer = Writer::with_capacity(23)?;
        writer.write_bytes(&self.check_bytes)?;
        writer.write_bytes(&self.digest)?;
        Ok(writer.finish())
    }

    /// Returns exact encoded body length, always 23 bytes.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        23
    }
}

/// Server-to-client `SMSG_COOLDOWN_CHEAT` (`0x01E1`) body.
///
/// The native client reads one full little-endian GUID. The value remains
/// strongly typed but carries no cooldown policy.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgCooldownCheat {
    /// Full object GUID read by the native handler.
    pub guid: Guid,
}

impl SmsgCooldownCheat {
    /// Server-to-client `SMSG_COOLDOWN_CHEAT` opcode.
    pub const OPCODE: u16 = 0x01E1;

    /// Decodes one complete eight-byte body.
    ///
    /// # Errors
    ///
    /// Returns a truncation error for short input or trailing-bytes error for
    /// extra input. Native suffix/EOF behavior is unproven.
    pub fn decode_body(input: &[u8]) -> Result<Self, DiagnosticError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, DiagnosticError> {
        Ok(Self {
            guid: Guid::read_full(reader)?,
        })
    }

    /// Encodes the native full GUID field.
    ///
    /// # Errors
    ///
    /// Returns output allocation failure; no partial body escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, DiagnosticError> {
        let mut writer = Writer::with_capacity(8)?;
        writer.write_u64_le(self.guid.value())?;
        Ok(writer.finish())
    }

    /// Returns the exact body length, always eight bytes.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        8
    }
}

/// Server-to-client `SMSG_TEST_DROP_RATE_RESULT` (`0x0295`) body.
///
/// The native client reads one NUL-terminated byte string into a `0x400`-byte
/// destination. Stored text remains raw and may not be UTF-8.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgTestDropRateResult {
    text: WireCString,
}

impl SmsgTestDropRateResult {
    /// Maximum string width including the native wire terminator.
    pub const MAX_TEXT_WIRE_LEN: usize = 0x400;

    /// Server-to-client `SMSG_TEST_DROP_RATE_RESULT` opcode.
    pub const OPCODE: u16 = 0x0295;

    /// Constructs a value that fits native client's destination buffer.
    ///
    /// # Errors
    ///
    /// Returns [`DiagnosticError::FieldTooLong`] if text plus its wire NUL
    /// exceeds native `0x400`-byte capacity.
    pub fn try_new(text: WireCString) -> Result<Self, DiagnosticError> {
        let wire_len = text.encoded_nul_len()?;
        if wire_len > Self::MAX_TEXT_WIRE_LEN {
            return Err(DiagnosticError::FieldTooLong {
                field: "test-drop-rate text",
                actual: wire_len,
                maximum: Self::MAX_TEXT_WIRE_LEN,
            });
        }
        Ok(Self { text })
    }

    /// Borrows raw string bytes without their wire terminator.
    #[must_use]
    pub fn text(&self) -> &WireCString {
        &self.text
    }

    /// Decodes one complete bounded C-string body.
    ///
    /// # Errors
    ///
    /// Returns a typed read error for missing terminator, strict-boundary
    /// violations, or a field exceeding native destination capacity.
    pub fn decode_body(input: &[u8]) -> Result<Self, DiagnosticError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, DiagnosticError> {
        let text = WireCString::read_from_reader_with_wire_limit(reader, Self::MAX_TEXT_WIRE_LEN)?;
        Ok(Self { text })
    }

    /// Encodes the bounded raw string and its required NUL terminator.
    ///
    /// # Errors
    ///
    /// Returns a shared wire primitive error; no partial body escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, DiagnosticError> {
        Ok(self.text.encode_nul()?)
    }

    /// Returns encoded string length including its NUL terminator.
    ///
    /// # Errors
    ///
    /// Returns a primitive length error if terminator addition overflows.
    pub fn encoded_body_len(&self) -> Result<usize, DiagnosticError> {
        Ok(self.text.encoded_nul_len()?)
    }
}

/// Server-to-client `SMSG_CHECK_FOR_BOTS` (`0x0015`) body.
///
/// Wire layout: one uninterpreted 16-byte key. Native build-12340 client reads
/// exactly 16 bytes; it does not establish suffix or packet-boundary policy.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgCheckForBots {
    /// Raw key bytes, preserved without interpretation.
    pub key: [u8; 16],
}

impl SmsgCheckForBots {
    /// Server-to-client `SMSG_CHECK_FOR_BOTS` opcode.
    pub const OPCODE: u16 = 0x0015;

    /// Decodes one complete 16-byte message body.
    ///
    /// # Errors
    ///
    /// Returns a truncation error when fewer than 16 bytes are supplied, or a
    /// trailing-bytes error when more than 16 bytes are supplied. Exact suffix
    /// rejection is complete-body API policy, not a native EOF claim.
    #[must_use = "handle malformed or incomplete message bodies"]
    pub fn decode_body(input: &[u8]) -> Result<Self, DiagnosticError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, DiagnosticError> {
        Ok(Self {
            key: reader.read_array::<16>()?,
        })
    }

    /// Encodes the fixed 16-byte body into owned output.
    ///
    /// # Errors
    ///
    /// Returns an allocation or checked-output error. No partial output escapes.
    #[must_use = "handle output allocation or size errors"]
    pub fn encode_body(&self) -> Result<Vec<u8>, DiagnosticError> {
        let mut writer = Writer::with_capacity(16)?;
        writer.write_bytes(&self.key)?;
        Ok(writer.finish())
    }

    /// Returns the exact encoded body length, always 16 bytes.
    ///
    /// # Errors
    ///
    /// The fixed-width body has no fallible size calculation; this returns `Ok(16)`.
    #[must_use = "handle the body-length result"]
    pub fn encoded_body_len(&self) -> Result<usize, DiagnosticError> {
        Ok(16)
    }
}
