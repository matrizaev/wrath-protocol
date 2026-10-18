//! Client logon proofs and server proof results for login protocol 8.

use std::fmt;

pub use self::error::LogonProofError;
use crate::login::messages::result::LoginResult;

mod client;
mod error;
mod server;

const KNOWN_SECURITY_BITS: u8 = 0x07;
const CLIENT_PROOF_OPCODE: u8 = 0x01;
const SERVER_PROOF_OPCODE: u8 = 0x01;
const CLIENT_BASE_LENGTH: usize = 75;
const SERVER_SUCCESS_LENGTH: usize = 32;
const SERVER_UNKNOWN_ACCOUNT_LENGTH: usize = 4;
const SERVER_FAILURE_LENGTH: usize = 2;
const TELEMETRY_KEY_LENGTH: usize = 30;

/// Raw telemetry record carried by logon and reconnect proofs.
///
/// Wire layout is `u16LE`, `u32LE`, four uninterpreted bytes, and a 20-byte
/// proof. The wire record is 30 bytes; native in-memory structures may have a
/// different stride.
#[derive(Clone, Copy, Eq, Hash, PartialEq)]
#[must_use]
pub struct TelemetryKey {
    key_id: u16,
    seed: u32,
    unknown: [u8; 4],
    proof: [u8; 20],
}

impl TelemetryKey {
    /// Constructs a telemetry record without policy validation.
    pub const fn new(key_id: u16, seed: u32, unknown: [u8; 4], proof: [u8; 20]) -> Self {
        Self {
            key_id,
            seed,
            unknown,
            proof,
        }
    }

    /// Returns telemetry key identifier.
    #[must_use]
    pub const fn key_id(&self) -> u16 {
        self.key_id
    }

    /// Returns raw telemetry seed.
    #[must_use]
    pub const fn seed(&self) -> u32 {
        self.seed
    }

    /// Returns uninterpreted four-byte field.
    #[must_use]
    pub const fn unknown(&self) -> &[u8; 4] {
        &self.unknown
    }

    /// Returns raw 20-byte telemetry proof.
    #[must_use]
    pub const fn proof(&self) -> &[u8; 20] {
        &self.proof
    }
}

impl fmt::Debug for TelemetryKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("TelemetryKey")
            .field("key_id", &self.key_id)
            .field("seed", &self.seed)
            .field("unknown", &self.unknown)
            .field("proof", &"[REDACTED]")
            .finish()
    }
}

/// Raw PIN proof selected by security bit `0x01`.
#[derive(Clone, Copy, Eq, Hash, PartialEq)]
#[must_use]
pub struct PinProof {
    salt: [u8; 16],
    hash: [u8; 20],
}

impl PinProof {
    /// Constructs PIN proof bytes without verifying their cryptographic value.
    pub const fn new(salt: [u8; 16], hash: [u8; 20]) -> Self {
        Self { salt, hash }
    }

    /// Returns raw PIN salt.
    #[must_use]
    pub const fn salt(&self) -> &[u8; 16] {
        &self.salt
    }

    /// Returns raw PIN hash.
    #[must_use]
    pub const fn hash(&self) -> &[u8; 20] {
        &self.hash
    }
}

impl fmt::Debug for PinProof {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("PinProof")
            .field("salt", &"[REDACTED]")
            .field("hash", &"[REDACTED]")
            .finish()
    }
}

/// Immutable independent security extensions and preserved unknown mask bits.
#[derive(Clone, Eq, Hash, PartialEq)]
#[must_use]
pub struct SecurityProof {
    pin: Option<PinProof>,
    matrix: Option<[u8; 20]>,
    token: Option<Vec<u8>>,
    token_count: u8,
    extra_bits: u8,
}

impl SecurityProof {
    /// Constructs selected security blocks and retained upper mask bits.
    ///
    /// Known bits derive from `pin`, `matrix`, and `token`. `extra_bits` may
    /// contain only bits `0x08..=0x80`. Token bytes are binary and may be empty.
    ///
    /// # Errors
    ///
    /// Returns [`LogonProofError::InvalidExtraSecurityBits`] if a known bit is
    /// supplied as an extra bit, or [`LogonProofError::CountTooLarge`] if token
    /// length exceeds its one-byte wire count.
    pub fn try_new(
        pin: Option<PinProof>,
        matrix: Option<[u8; 20]>,
        token: Option<Vec<u8>>,
        extra_bits: u8,
    ) -> Result<Self, LogonProofError> {
        if extra_bits & KNOWN_SECURITY_BITS != 0 {
            return Err(LogonProofError::InvalidExtraSecurityBits { actual: extra_bits });
        }
        let token_count = if let Some(bytes) = &token {
            u8::try_from(bytes.len()).map_err(|_| LogonProofError::CountTooLarge {
                field: "authenticator token",
                actual: bytes.len(),
                maximum: usize::from(u8::MAX),
            })?
        } else {
            0
        };
        Ok(Self {
            pin,
            matrix,
            token,
            token_count,
            extra_bits,
        })
    }

    /// Returns wire security mask, including preserved high bits.
    #[must_use]
    pub const fn raw_mask(&self) -> u8 {
        let mut mask = self.extra_bits;
        if self.pin.is_some() {
            mask |= 0x01;
        }
        if self.matrix.is_some() {
            mask |= 0x02;
        }
        if self.token.is_some() {
            mask |= 0x04;
        }
        mask
    }

    /// Returns selected PIN proof, if present.
    #[must_use]
    pub const fn pin(&self) -> Option<&PinProof> {
        self.pin.as_ref()
    }

    /// Returns selected matrix proof, if present.
    #[must_use]
    pub const fn matrix(&self) -> Option<&[u8; 20]> {
        self.matrix.as_ref()
    }

    /// Returns authenticator token as raw bytes, if selected.
    #[must_use]
    pub fn token(&self) -> Option<&[u8]> {
        self.token.as_deref()
    }
}

impl fmt::Debug for SecurityProof {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("SecurityProof")
            .field("raw_mask", &self.raw_mask())
            .field("pin_present", &self.pin.is_some())
            .field("matrix_present", &self.matrix.is_some())
            .field("token_present", &self.token.is_some())
            .field("token_count", &self.token_count)
            .finish_non_exhaustive()
    }
}

/// Validated client-to-server logon proof packet, including opcode `0x01`.
#[derive(Clone, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgLogonProof {
    client_public_key: [u8; 32],
    client_proof: [u8; 20],
    integrity_hash: [u8; 20],
    telemetry_keys: Vec<TelemetryKey>,
    telemetry_count: u8,
    security: SecurityProof,
    encoded_packet_len: usize,
}

impl CmsgLogonProof {
    /// Constructs a proof packet and derives checked count and encoded length.
    ///
    /// This validates wire representation only; it does not verify SRP,
    /// integrity, telemetry, PIN, matrix, or authenticator proofs.
    ///
    /// # Errors
    ///
    /// Returns [`LogonProofError::CountTooLarge`] if telemetry count exceeds
    /// 255, or [`LogonProofError::LengthOverflow`] if size arithmetic fails.
    pub fn try_new(
        client_public_key: [u8; 32],
        client_proof: [u8; 20],
        integrity_hash: [u8; 20],
        telemetry_keys: Vec<TelemetryKey>,
        security: SecurityProof,
    ) -> Result<Self, LogonProofError> {
        let telemetry_count =
            u8::try_from(telemetry_keys.len()).map_err(|_| LogonProofError::CountTooLarge {
                field: "telemetry keys",
                actual: telemetry_keys.len(),
                maximum: usize::from(u8::MAX),
            })?;

        let telemetry_length = telemetry_keys
            .len()
            .checked_mul(TELEMETRY_KEY_LENGTH)
            .ok_or(LogonProofError::LengthOverflow {
                field: "telemetry keys",
            })?;
        let mut encoded_packet_len = CLIENT_BASE_LENGTH.checked_add(telemetry_length).ok_or(
            LogonProofError::LengthOverflow {
                field: "telemetry keys",
            },
        )?;
        if security.pin.is_some() {
            encoded_packet_len = encoded_packet_len
                .checked_add(36)
                .ok_or(LogonProofError::LengthOverflow { field: "PIN proof" })?;
        }
        if security.matrix.is_some() {
            encoded_packet_len =
                encoded_packet_len
                    .checked_add(20)
                    .ok_or(LogonProofError::LengthOverflow {
                        field: "matrix proof",
                    })?;
        }
        if let Some(token) = &security.token {
            encoded_packet_len = encoded_packet_len
                .checked_add(1)
                .and_then(|length| length.checked_add(token.len()))
                .ok_or(LogonProofError::LengthOverflow {
                    field: "authenticator token",
                })?;
        }

        Ok(Self {
            client_public_key,
            client_proof,
            integrity_hash,
            telemetry_keys,
            telemetry_count,
            security,
            encoded_packet_len,
        })
    }

    /// Returns raw client public key `A[32]`.
    #[must_use]
    pub const fn client_public_key(&self) -> &[u8; 32] {
        &self.client_public_key
    }

    /// Returns raw client proof `M1[20]`.
    #[must_use]
    pub const fn client_proof(&self) -> &[u8; 20] {
        &self.client_proof
    }

    /// Returns raw integrity hash `[20]`.
    #[must_use]
    pub const fn integrity_hash(&self) -> &[u8; 20] {
        &self.integrity_hash
    }

    /// Returns telemetry records in wire order.
    #[must_use]
    pub fn telemetry_keys(&self) -> &[TelemetryKey] {
        &self.telemetry_keys
    }

    /// Returns the checked telemetry record count.
    #[must_use]
    pub const fn telemetry_count(&self) -> u8 {
        self.telemetry_count
    }

    /// Returns selected security proof blocks.
    #[must_use]
    pub const fn security(&self) -> &SecurityProof {
        &self.security
    }

    /// Returns exact complete packet length, including opcode.
    #[must_use]
    pub const fn encoded_packet_len(&self) -> usize {
        self.encoded_packet_len
    }
}

impl fmt::Debug for CmsgLogonProof {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("CmsgLogonProof")
            .field("client_public_key", &"[REDACTED]")
            .field("client_proof", &"[REDACTED]")
            .field("integrity_hash", &"[REDACTED]")
            .field("telemetry_count", &self.telemetry_count)
            .field("security_mask", &self.security.raw_mask())
            .field("encoded_packet_len", &self.encoded_packet_len)
            .finish_non_exhaustive()
    }
}

/// Successful server-to-client proof result fields.
#[derive(Clone, Eq, Hash, PartialEq)]
#[must_use]
pub struct LogonProofSuccess {
    server_proof: [u8; 20],
    account_flags: u32,
    survey_id: u32,
    logon_flags: u16,
}

impl LogonProofSuccess {
    /// Constructs raw success fields without cryptographic or account checks.
    pub const fn new(
        server_proof: [u8; 20],
        account_flags: u32,
        survey_id: u32,
        logon_flags: u16,
    ) -> Self {
        Self {
            server_proof,
            account_flags,
            survey_id,
            logon_flags,
        }
    }

    /// Returns raw server proof `M2[20]`.
    #[must_use]
    pub const fn server_proof(&self) -> &[u8; 20] {
        &self.server_proof
    }

    /// Returns all account-flag bits, including unknown bits.
    #[must_use]
    pub const fn account_flags(&self) -> u32 {
        self.account_flags
    }

    /// Returns raw hardware survey identifier.
    #[must_use]
    pub const fn survey_id(&self) -> u32 {
        self.survey_id
    }

    /// Returns all logon-flag bits.
    #[must_use]
    pub const fn logon_flags(&self) -> u16 {
        self.logon_flags
    }
}

impl fmt::Debug for LogonProofSuccess {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("LogonProofSuccess")
            .field("server_proof", &"[REDACTED]")
            .field("account_flags", &self.account_flags)
            .field("survey_id", &self.survey_id)
            .field("logon_flags", &self.logon_flags)
            .finish()
    }
}

/// Nonzero logon proof result other than special result `0x04`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct LoginProofFailure(LoginResult);

impl LoginProofFailure {
    /// Returns the raw failure result.
    pub const fn result(self) -> LoginResult {
        self.0
    }
}

impl TryFrom<LoginResult> for LoginProofFailure {
    type Error = LogonProofError;

    fn try_from(result: LoginResult) -> Result<Self, Self::Error> {
        if result.value() == 0 || result.value() == 4 {
            Err(LogonProofError::InvalidFailureResult {
                actual: result.value(),
            })
        } else {
            Ok(Self(result))
        }
    }
}

/// Server-to-client logon proof result with result-specific native tail.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub enum SmsgLogonProofReply {
    /// Successful result with server proof and raw metadata.
    Success(LogonProofSuccess),
    /// Special result `0x04`, followed by raw flags.
    UnknownAccount {
        /// Preserved 16-bit flags word.
        flags: u16,
    },
    /// Any other nonzero result; this branch has no tail.
    Failure(LoginProofFailure),
}

impl SmsgLogonProofReply {
    /// Returns result selector without interpreting unknown values.
    pub const fn result(&self) -> LoginResult {
        match self {
            Self::Success(_) => LoginResult::SUCCESS,
            Self::UnknownAccount { .. } => LoginResult::new(0x04),
            Self::Failure(failure) => failure.0,
        }
    }

    /// Returns exact complete packet length, including opcode.
    #[must_use]
    pub const fn encoded_packet_len(&self) -> usize {
        match self {
            Self::Success(_) => SERVER_SUCCESS_LENGTH,
            Self::UnknownAccount { .. } => SERVER_UNKNOWN_ACCOUNT_LENGTH,
            Self::Failure(_) => SERVER_FAILURE_LENGTH,
        }
    }
}
