//! Native-evidenced legacy world redirection, continuation-auth, and communication-control bodies.
//!
//! This family does not implement sockets, handoff/session state, endpoint
//! policy, or authentication transforms. Proof and key material remain raw wire
//! bytes. Complete decoders reject trailing bytes; failures expose no partial
//! message or output. Native packet boundary and EOF behavior are not asserted.
//!
//! ```
//! use wrath_protocol::world::messages::redirection::SmsgSuspendComms;
//!
//! let packet = SmsgSuspendComms { serial: 0x1234_5678 };
//! let body = packet.encode_body()?;
//! assert_eq!(body, [0x78, 0x56, 0x34, 0x12]);
//! assert_eq!(SmsgSuspendComms::decode_body(&body)?, packet);
//! # Ok::<(), wrath_protocol::world::messages::redirection::RedirectionError>(())
//! ```

pub use self::error::RedirectionError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{PrimitiveError, WireCString};

mod error;

/// Server message `SMSG_REDIRECT_CLIENT` / native `SMSG_CONNECT_TO`
/// (S→C, opcode `0x050D`).
///
/// Body is `u32 address, u16 port, u32 redirect key, [u8; 20] proof`, with
/// integer fields little-endian. Native client verifies proof bytes using
/// session-key HMAC; this codec preserves them without performing that check.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgRedirectClient {
    /// Raw address word in native wire byte order.
    pub ip_address: u32,
    /// Raw port word.
    pub port: u16,
    /// Native redirect key retained from the third word.
    pub redirect_key: u32,
    /// Opaque 20-byte redirect proof/digest.
    pub proof: [u8; 20],
}

impl SmsgRedirectClient {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x050D;

    /// Decodes exactly the fixed 30-byte body.
    ///
    /// # Errors
    ///
    /// Returns truncation or trailing-byte errors. The input is borrowed and
    /// no partially decoded value escapes on failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, RedirectionError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, RedirectionError> {
        Ok(Self {
            ip_address: reader.read_u32_le()?,
            port: reader.read_u16_le()?,
            redirect_key: reader.read_u32_le()?,
            proof: reader.read_array::<20>()?,
        })
    }

    /// Returns the exact 30-byte body length.
    ///
    /// # Errors
    ///
    /// This fixed-size length observation cannot fail.
    pub const fn encoded_body_len(&self) -> Result<usize, RedirectionError> {
        Ok(30)
    }

    /// Encodes the fields into a fresh 30-byte body.
    ///
    /// # Errors
    ///
    /// Returns an allocation or write error without exposing partial bytes.
    pub fn encode_body(&self) -> Result<Vec<u8>, RedirectionError> {
        let mut writer = Writer::with_capacity(30)?;
        writer.write_u32_le(self.ip_address)?;
        writer.write_u16_le(self.port)?;
        writer.write_u32_le(self.redirect_key)?;
        writer.write_bytes(&self.proof)?;
        Ok(writer.finish())
    }
}

/// Client message `CMSG_REDIRECTION_FAILED` / native
/// `CMSG_CONNECT_TO_FAILED` (C→S, opcode `0x050E`).
///
/// Body contains one little-endian redirect-key `u32`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgRedirectionFailed {
    /// Raw redirect key associated with failed connection attempt.
    pub redirect_key: u32,
}

impl CmsgRedirectionFailed {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x050E;

    /// Decodes exactly one little-endian `u32`.
    ///
    /// # Errors
    ///
    /// Returns truncation or trailing-byte errors; caller input is unchanged.
    pub fn decode_body(input: &[u8]) -> Result<Self, RedirectionError> {
        let mut reader = Reader::new(input);
        let redirect_key = reader.read_u32_le()?;
        reader.finish()?;
        Ok(Self { redirect_key })
    }

    /// Returns the exact four-byte body length.
    ///
    /// # Errors
    ///
    /// This fixed-size length observation cannot fail.
    pub const fn encoded_body_len(&self) -> Result<usize, RedirectionError> {
        Ok(4)
    }

    /// Encodes the key into a fresh four-byte body.
    ///
    /// # Errors
    ///
    /// Returns an allocation or write error without exposing partial bytes.
    pub fn encode_body(&self) -> Result<Vec<u8>, RedirectionError> {
        let mut writer = Writer::with_capacity(4)?;
        writer.write_u32_le(self.redirect_key)?;
        Ok(writer.finish())
    }
}

/// Server message `SMSG_SUSPEND_COMMS` (S→C, opcode `0x050F`).
///
/// Body contains one little-endian serial `u32`. The value is opaque metadata;
/// ordering and handoff policy belong to callers.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgSuspendComms {
    /// Raw communication-suspension serial.
    pub serial: u32,
}

impl SmsgSuspendComms {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x050F;

    /// Decodes exactly one little-endian `u32`.
    ///
    /// # Errors
    ///
    /// Returns truncation or trailing-byte errors; caller input is unchanged.
    pub fn decode_body(input: &[u8]) -> Result<Self, RedirectionError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, RedirectionError> {
        Ok(Self {
            serial: reader.read_u32_le()?,
        })
    }

    /// Returns the exact four-byte body length.
    ///
    /// # Errors
    ///
    /// This fixed-size length observation cannot fail.
    pub const fn encoded_body_len(&self) -> Result<usize, RedirectionError> {
        Ok(4)
    }

    /// Encodes the serial into a fresh four-byte body.
    ///
    /// # Errors
    ///
    /// Returns an allocation or write error without exposing partial bytes.
    pub fn encode_body(&self) -> Result<Vec<u8>, RedirectionError> {
        let mut writer = Writer::with_capacity(4)?;
        writer.write_u32_le(self.serial)?;
        Ok(writer.finish())
    }
}

/// Client message `CMSG_SUSPEND_COMMS_ACK` (C→S, opcode `0x0510`).
///
/// Body contains the little-endian serial `u32` read from
/// `SMSG_SUSPEND_COMMS`; no sequencing policy is encoded here.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgSuspendCommsAck {
    /// Raw acknowledged communication serial.
    pub serial: u32,
}

impl CmsgSuspendCommsAck {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0510;

    /// Decodes exactly one little-endian `u32`.
    ///
    /// # Errors
    ///
    /// Returns truncation or trailing-byte errors; caller input is unchanged.
    pub fn decode_body(input: &[u8]) -> Result<Self, RedirectionError> {
        let mut reader = Reader::new(input);
        let serial = reader.read_u32_le()?;
        reader.finish()?;
        Ok(Self { serial })
    }

    /// Returns the exact four-byte body length.
    ///
    /// # Errors
    ///
    /// This fixed-size length observation cannot fail.
    pub const fn encoded_body_len(&self) -> Result<usize, RedirectionError> {
        Ok(4)
    }

    /// Encodes the serial into a fresh four-byte body.
    ///
    /// # Errors
    ///
    /// Returns an allocation or write error without exposing partial bytes.
    pub fn encode_body(&self) -> Result<Vec<u8>, RedirectionError> {
        let mut writer = Writer::with_capacity(4)?;
        writer.write_u32_le(self.serial)?;
        Ok(writer.finish())
    }
}

/// Server message `SMSG_FORCE_SEND_QUEUED_PACKETS` / native
/// `SMSG_RESUME_COMMS` (S→C, opcode `0x0511`).
///
/// The active native handler promotes or drops the redirect connection, clears
/// suspension state, and flushes queued data without reading body fields. This
/// type represents only that empty body; it owns no resume/session behavior.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgForceSendQueuedPackets;

impl SmsgForceSendQueuedPackets {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0511;

    /// Decodes the exact empty body.
    ///
    /// # Errors
    ///
    /// Returns a trailing-byte error if input is nonempty. No native EOF policy
    /// is implied by this complete-body API rule.
    pub fn decode_body(input: &[u8]) -> Result<Self, RedirectionError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader);
        reader.finish()?;
        Ok(message)
    }

    pub(crate) const fn decode_from_reader(_reader: &mut Reader<'_>) -> Self {
        Self
    }

    /// Returns the exact zero-byte body length.
    ///
    /// # Errors
    ///
    /// This fixed-size length observation cannot fail.
    pub const fn encoded_body_len(&self) -> Result<usize, RedirectionError> {
        Ok(0)
    }

    /// Encodes the empty body.
    ///
    /// # Errors
    ///
    /// Returns an allocation error if the empty output buffer cannot be
    /// prepared; no partial bytes are exposed.
    pub fn encode_body(&self) -> Result<Vec<u8>, RedirectionError> {
        let writer = Writer::with_capacity(0)?;
        Ok(writer.finish())
    }
}

/// Client message `CMSG_REDIRECTION_AUTH_PROOF` / native
/// `CMSG_AUTH_CONTINUED_SESSION` (C→S, opcode `0x0512`).
///
/// Body is a raw-byte NUL-terminated account, little-endian proof-of-work
/// `u64`, and raw 20-byte digest. Account spelling and digest are preserved;
/// this codec does not authenticate either value or impose an account cap.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgRedirectionAuthProof {
    /// Account bytes, excluding the required wire NUL and without UTF-8 policy.
    pub account: WireCString,
    /// Raw proof-of-work value, little-endian on wire.
    pub proof_of_work: u64,
    /// Opaque 20-byte authentication digest.
    pub digest: [u8; 20],
}

impl CmsgRedirectionAuthProof {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0512;

    /// Decodes a complete body while reserving all 28 fixed suffix bytes before
    /// searching/copying the account string.
    ///
    /// # Errors
    ///
    /// Returns truncation, missing-terminator, trailing-byte, primitive, or
    /// allocation errors. Parsing failures expose no partial message. If the
    /// account allocation fails after its string has been read, the local
    /// reader has advanced but is discarded; input remains unchanged.
    pub fn decode_body(input: &[u8]) -> Result<Self, RedirectionError> {
        let mut reader = Reader::new(input);
        let account = WireCString::read_from_reader_with_minimum_remaining(&mut reader, 28)?;
        let proof_of_work = reader.read_u64_le()?;
        let digest = reader.read_array::<20>()?;
        reader.finish()?;
        Ok(Self {
            account,
            proof_of_work,
            digest,
        })
    }

    /// Returns the checked exact body length: account bytes + NUL + 28 suffix
    /// bytes.
    ///
    /// # Errors
    ///
    /// Returns primitive or checked-arithmetic length failure.
    pub fn encoded_body_len(&self) -> Result<usize, RedirectionError> {
        self.account
            .encoded_nul_len()?
            .checked_add(28)
            .ok_or(PrimitiveError::LengthOverflow {
                field: "redirection auth proof body",
            })
            .map_err(RedirectionError::from)
    }

    /// Encodes the complete body into fresh owned storage.
    ///
    /// # Errors
    ///
    /// Returns checked-size, allocation, or primitive write errors without
    /// exposing partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, RedirectionError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.account.write_terminated(&mut writer)?;
        writer.write_u64_le(self.proof_of_work)?;
        writer.write_bytes(&self.digest)?;
        Ok(writer.finish())
    }
}
