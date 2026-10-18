//! Client logon proof codec.
//!
//! Wire message: `CMD_AUTH_LOGON_PROOF_Client` (C→S, opcode `0x01`).

use std::collections::TryReserveError;

use super::{
    CLIENT_PROOF_OPCODE, CmsgLogonProof, LogonProofError, PinProof, SecurityProof, TelemetryKey,
};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

impl CmsgLogonProof {
    /// Decodes exactly one complete client-to-server logon proof packet.
    ///
    /// Layout: opcode `01`; `A[32]`, `M1[20]`, integrity hash `[20]`, `K:u8`,
    /// `K` 30-byte telemetry records, security mask, then selected PIN
    /// (36 bytes), matrix (20 bytes), and authenticator (`u8` byte count plus
    /// raw bytes) tails in that order. Telemetry feasibility is checked before
    /// allocation or iteration. Structural validity does not verify proofs.
    ///
    /// # Errors
    ///
    /// Returns typed errors for truncation, trailing bytes, wrong opcode,
    /// allocation failure, or checked size arithmetic failure.
    pub fn decode_packet(input: &[u8]) -> Result<Self, LogonProofError> {
        let mut packet = Reader::new(input);
        let opcode = packet.read_u8()?;
        if opcode != CLIENT_PROOF_OPCODE {
            return Err(LogonProofError::UnexpectedOpcode { actual: opcode });
        }

        let client_public_key = packet.read_array::<32>()?;
        let client_proof = packet.read_array::<20>()?;
        let integrity_hash = packet.read_array::<20>()?;
        let telemetry_count = packet.read_u8()?;
        let telemetry_length = usize::from(telemetry_count).checked_mul(30).ok_or(
            LogonProofError::LengthOverflow {
                field: "telemetry records",
            },
        )?;
        let telemetry_bytes = packet.take_with_minimum_remaining(telemetry_length, 1)?;
        let mut telemetry_reader = Reader::new(telemetry_bytes);
        let mut telemetry_keys = Vec::new();
        telemetry_keys
            .try_reserve_exact(usize::from(telemetry_count))
            .map_err(|source: TryReserveError| LogonProofError::Allocation { source })?;
        for _ in 0..telemetry_count {
            let key_id = telemetry_reader.read_u16_le()?;
            let seed = telemetry_reader.read_u32_le()?;
            let unknown = telemetry_reader.read_array::<4>()?;
            let proof = telemetry_reader.read_array::<20>()?;
            telemetry_keys.push(TelemetryKey::new(key_id, seed, unknown, proof));
        }
        telemetry_reader.finish()?;

        let mask = packet.read_u8()?;
        let pin = if mask & 0x01 != 0 {
            let salt = packet.read_array::<16>()?;
            let hash = packet.read_array::<20>()?;
            Some(PinProof::new(salt, hash))
        } else {
            None
        };
        let matrix = if mask & 0x02 != 0 {
            Some(packet.read_array::<20>()?)
        } else {
            None
        };
        let token_bytes = if mask & 0x04 != 0 {
            let token_count = usize::from(packet.read_u8()?);
            Some(packet.take(token_count)?)
        } else {
            None
        };
        packet.finish()?;

        let token = if let Some(bytes) = token_bytes {
            let mut token = Vec::new();
            token
                .try_reserve_exact(bytes.len())
                .map_err(|source| LogonProofError::Allocation { source })?;
            token.extend_from_slice(bytes);
            Some(token)
        } else {
            None
        };
        let security = SecurityProof::try_new(pin, matrix, token, mask & !0x07)?;
        Self::try_new(
            client_public_key,
            client_proof,
            integrity_hash,
            telemetry_keys,
            security,
        )
    }

    /// Encodes this validated proof as a newly allocated complete packet.
    ///
    /// Capacity is reserved for the checked exact length before writing. A
    /// failure returns no partial buffer to callers.
    ///
    /// # Errors
    ///
    /// Returns typed errors if output reservation or checked writing fails.
    pub fn encode_packet(&self) -> Result<Vec<u8>, LogonProofError> {
        let mut output = Writer::with_capacity(self.encoded_packet_len)?;
        output.write_u8(CLIENT_PROOF_OPCODE)?;
        output.write_bytes(&self.client_public_key)?;
        output.write_bytes(&self.client_proof)?;
        output.write_bytes(&self.integrity_hash)?;
        output.write_u8(self.telemetry_count)?;
        for key in &self.telemetry_keys {
            output.write_u16_le(key.key_id)?;
            output.write_u32_le(key.seed)?;
            output.write_bytes(&key.unknown)?;
            output.write_bytes(&key.proof)?;
        }
        output.write_u8(self.security.raw_mask())?;
        if let Some(pin) = &self.security.pin {
            output.write_bytes(&pin.salt)?;
            output.write_bytes(&pin.hash)?;
        }
        if let Some(matrix) = &self.security.matrix {
            output.write_bytes(matrix)?;
        }
        if let Some(token) = &self.security.token {
            output.write_u8(self.security.token_count)?;
            output.write_bytes(token)?;
        }
        Ok(output.finish())
    }
}
