//! Client reconnect proof codec.
//!
//! Wire message: `CMD_AUTH_RECONNECT_PROOF_Client` (C→S, opcode `0x03`).

use std::collections::TryReserveError;
use std::fmt;

use super::{PROOF_FIXED_LENGTH, PROOF_OPCODE, ReconnectError, TELEMETRY_KEY_LENGTH};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::login::messages::logon_proof::TelemetryKey;

/// Validated client-to-server reconnect proof packet, including opcode `0x03`.
///
/// Packet layout is challenge `[16]`, proof `[20]`, checksum `[20]`, a `u8`
/// telemetry count, then that many 30-byte records. Proof values are retained
/// as wire bytes; this codec does not verify them or associate them with an
/// account or session.
#[derive(Clone, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgReconnectProof {
    challenge: [u8; 16],
    proof: [u8; 20],
    checksum: [u8; 20],
    telemetry_keys: Vec<TelemetryKey>,
    telemetry_count: u8,
    encoded_packet_len: usize,
}

impl CmsgReconnectProof {
    /// Constructs reconnect proof fields and derives checked count and length.
    ///
    /// # Errors
    ///
    /// Returns [`ReconnectError::TooManyKeys`] when more than 255 telemetry
    /// records are supplied, or [`ReconnectError::LengthOverflow`] if checked
    /// packet-size arithmetic fails.
    pub fn try_new(
        challenge: [u8; 16],
        proof: [u8; 20],
        checksum: [u8; 20],
        telemetry_keys: Vec<TelemetryKey>,
    ) -> Result<Self, ReconnectError> {
        let telemetry_count =
            u8::try_from(telemetry_keys.len()).map_err(|_| ReconnectError::TooManyKeys {
                actual: telemetry_keys.len(),
                maximum: usize::from(u8::MAX),
            })?;
        let telemetry_length = telemetry_keys
            .len()
            .checked_mul(TELEMETRY_KEY_LENGTH)
            .ok_or(ReconnectError::LengthOverflow {
                field: "telemetry records",
            })?;
        let encoded_packet_len = PROOF_FIXED_LENGTH.checked_add(telemetry_length).ok_or(
            ReconnectError::LengthOverflow {
                field: "complete reconnect proof packet",
            },
        )?;
        Ok(Self {
            challenge,
            proof,
            checksum,
            telemetry_keys,
            telemetry_count,
            encoded_packet_len,
        })
    }

    /// Returns raw 16-byte client challenge.
    #[must_use]
    pub const fn challenge(&self) -> &[u8; 16] {
        &self.challenge
    }

    /// Returns raw 20-byte reconnect proof.
    #[must_use]
    pub const fn proof(&self) -> &[u8; 20] {
        &self.proof
    }

    /// Returns raw 20-byte checksum.
    #[must_use]
    pub const fn checksum(&self) -> &[u8; 20] {
        &self.checksum
    }

    /// Returns telemetry records in wire order.
    #[must_use]
    pub fn telemetry_keys(&self) -> &[TelemetryKey] {
        &self.telemetry_keys
    }

    /// Returns checked one-byte telemetry record count.
    #[must_use]
    pub const fn telemetry_count(&self) -> u8 {
        self.telemetry_count
    }

    /// Returns exact complete packet length, including opcode.
    #[must_use]
    pub const fn encoded_packet_len(&self) -> usize {
        self.encoded_packet_len
    }

    /// Returns client reconnect-proof opcode `0x03`.
    #[must_use]
    pub const fn opcode(&self) -> u8 {
        PROOF_OPCODE
    }

    /// Decodes exactly one complete client reconnect proof packet.
    ///
    /// Layout: opcode `03`, challenge `[16]`, proof `[20]`, checksum `[20]`,
    /// count `K:u8`, and `K` records of `u16LE`, `u32LE`, four raw bytes, and
    /// proof `[20]`. Complete packet length is `58 + 30*K` bytes. The counted
    /// region is checked against remaining input before allocation or loops.
    ///
    /// # Errors
    ///
    /// Returns typed errors for truncation, trailing bytes, wrong opcode,
    /// allocation failure, or checked size arithmetic failure. Proof contents
    /// are not cryptographically verified.
    pub fn decode_packet(input: &[u8]) -> Result<Self, ReconnectError> {
        let mut packet = Reader::new(input);
        let opcode = packet.read_u8()?;
        if opcode != PROOF_OPCODE {
            return Err(ReconnectError::UnexpectedOpcode { actual: opcode });
        }
        let challenge = packet.read_array::<16>()?;
        let proof = packet.read_array::<20>()?;
        let checksum = packet.read_array::<20>()?;
        let telemetry_count = packet.read_u8()?;
        let telemetry_length = usize::from(telemetry_count)
            .checked_mul(TELEMETRY_KEY_LENGTH)
            .ok_or(ReconnectError::LengthOverflow {
                field: "telemetry records",
            })?;
        let telemetry_bytes = packet.take(telemetry_length)?;
        packet.finish()?;

        let mut records = Reader::new(telemetry_bytes);
        let mut telemetry_keys = Vec::new();
        telemetry_keys
            .try_reserve_exact(usize::from(telemetry_count))
            .map_err(|source: TryReserveError| ReconnectError::Allocation { source })?;
        for _ in 0..telemetry_count {
            let key_id = records.read_u16_le()?;
            let seed = records.read_u32_le()?;
            let unknown = records.read_array::<4>()?;
            let record_proof = records.read_array::<20>()?;
            telemetry_keys.push(TelemetryKey::new(key_id, seed, unknown, record_proof));
        }
        records.finish()?;
        Self::try_new(challenge, proof, checksum, telemetry_keys)
    }

    /// Encodes this validated proof into a newly reserved complete packet.
    ///
    /// Capacity is reserved for cached exact length before writing; a returned
    /// failure exposes no partial output buffer.
    ///
    /// # Errors
    ///
    /// Returns typed errors if output reservation or checked writing fails.
    pub fn encode_packet(&self) -> Result<Vec<u8>, ReconnectError> {
        let mut output = Writer::with_capacity(self.encoded_packet_len)?;
        output.write_u8(PROOF_OPCODE)?;
        output.write_bytes(&self.challenge)?;
        output.write_bytes(&self.proof)?;
        output.write_bytes(&self.checksum)?;
        output.write_u8(self.telemetry_count)?;
        for key in &self.telemetry_keys {
            output.write_u16_le(key.key_id())?;
            output.write_u32_le(key.seed())?;
            output.write_bytes(key.unknown())?;
            output.write_bytes(key.proof())?;
        }
        Ok(output.finish())
    }
}

impl fmt::Debug for CmsgReconnectProof {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("CmsgReconnectProof")
            .field("challenge", &"[REDACTED]")
            .field("proof", &"[REDACTED]")
            .field("checksum", &"[REDACTED]")
            .field("telemetry_count", &self.telemetry_count)
            .field("encoded_packet_len", &self.encoded_packet_len)
            .finish_non_exhaustive()
    }
}
