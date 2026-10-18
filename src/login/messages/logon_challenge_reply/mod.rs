//! Server logon challenge reply packet and validated security values.
//!
//! Wire message: `CMD_AUTH_LOGON_CHALLENGE_Server` (S→C, opcode `0x00`).

use std::fmt;

pub use self::error::LogonChallengeError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::login::messages::result::{LoginFailure, LoginResult};

mod error;

const LOGON_CHALLENGE_OPCODE: u8 = 0x00;
const RESERVED_VALUE: u8 = 0x00;
const BASE_SUCCESS_PACKET_LENGTH: usize = 86;
const PIN_SECURITY_BIT: u8 = 0x01;
const MATRIX_SECURITY_BIT: u8 = 0x02;
const AUTHENTICATOR_SECURITY_BIT: u8 = 0x04;
const KNOWN_SECURITY_BITS: u8 = PIN_SECURITY_BIT | MATRIX_SECURITY_BIT | AUTHENTICATOR_SECURITY_BIT;
const EXTRA_SECURITY_BITS: u8 = !KNOWN_SECURITY_BITS;
const GENERATOR_SUFFIX_MINIMUM: usize = 50;
const PRIME_SUFFIX_MINIMUM: usize = 49;

/// One complete server-to-client logon challenge reply, including opcode.
///
/// Result zero selects the success payload; every nonzero result selects the
/// three-byte failure packet. Decoding validates packet structure only, not SRP
/// parameter suitability or credential policy.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub enum SmsgLogonChallengeReply {
    /// Successful challenge and its selected independent security extensions.
    Success(LogonChallengeSuccess),
    /// Failure result with no success fields.
    Failure(LoginFailure),
}

impl SmsgLogonChallengeReply {
    /// Decodes exactly one complete server logon challenge packet.
    ///
    /// Packet layout: opcode `00`, reserved `00`, result byte; nonzero results
    /// end there. Success then carries `B[32]`, u8-counted generator and prime,
    /// `salt[32]`, CRC salt `[16]`, security mask, then selected PIN (20 bytes),
    /// matrix (12 bytes), and authenticator (1 byte) blocks in that order.
    ///
    /// # Errors
    ///
    /// Returns typed errors for truncation, trailing bytes, wrong opcode or
    /// reserved byte, a zero selected matrix challenge count, or allocation
    /// failure. No SRP checks are performed.
    pub fn decode_packet(input: &[u8]) -> Result<Self, LogonChallengeError> {
        let mut packet = Reader::new(input);
        let opcode = packet.read_u8()?;
        if opcode != LOGON_CHALLENGE_OPCODE {
            return Err(LogonChallengeError::UnexpectedOpcode { actual: opcode });
        }

        let reserved = packet.read_u8()?;
        if reserved != RESERVED_VALUE {
            return Err(LogonChallengeError::InvalidReserved { actual: reserved });
        }

        let result = LoginResult::from(packet.read_u8()?);
        if result != LoginResult::SUCCESS {
            packet.finish()?;
            let failure = LoginFailure::try_from(result)?;
            return Ok(Self::Failure(failure));
        }

        let server_public_key = packet.take_array::<32>()?;
        let generator_count = packet.read_u8()?;
        let generator_bytes = packet
            .take_with_minimum_remaining(usize::from(generator_count), GENERATOR_SUFFIX_MINIMUM)?;
        let prime_count = packet.read_u8()?;
        let prime_bytes =
            packet.take_with_minimum_remaining(usize::from(prime_count), PRIME_SUFFIX_MINIMUM)?;
        let salt = packet.take_array::<32>()?;
        let crc_salt = packet.take_array::<16>()?;
        let security_mask = packet.read_u8()?;

        let pin_fields = if security_mask & PIN_SECURITY_BIT != 0 {
            let grid_seed = packet.read_u32_le()?;
            let pin_salt = packet.take_array::<16>()?;
            Some((grid_seed, pin_salt))
        } else {
            None
        };

        let matrix_fields = if security_mask & MATRIX_SECURITY_BIT != 0 {
            let width = packet.read_u8()?;
            let height = packet.read_u8()?;
            let digit_count = packet.read_u8()?;
            let challenge_count = packet.read_u8()?;
            if challenge_count == 0 {
                return Err(LogonChallengeError::InvalidMatrixChallengeCount {
                    actual: challenge_count,
                });
            }
            let seed = packet.read_u64_le()?;
            Some((width, height, digit_count, challenge_count, seed))
        } else {
            None
        };

        let authenticator_required = if security_mask & AUTHENTICATOR_SECURITY_BIT != 0 {
            Some(packet.read_u8()?)
        } else {
            None
        };
        packet.finish()?;

        let mut generator = Vec::new();
        generator
            .try_reserve_exact(generator_bytes.len())
            .map_err(|source| LogonChallengeError::Allocation { source })?;
        generator.extend_from_slice(generator_bytes);

        let mut large_safe_prime = Vec::new();
        large_safe_prime
            .try_reserve_exact(prime_bytes.len())
            .map_err(|source| LogonChallengeError::Allocation { source })?;
        large_safe_prime.extend_from_slice(prime_bytes);

        let pin = pin_fields.map(|(grid_seed, pin_salt)| PinChallenge::new(grid_seed, *pin_salt));
        let matrix = matrix_fields
            .map(|(width, height, digit_count, challenge_count, seed)| {
                MatrixChallenge::try_new(width, height, digit_count, challenge_count, seed)
            })
            .transpose()?;
        let security = SecurityChallenge::try_new(
            pin,
            matrix,
            authenticator_required,
            security_mask & EXTRA_SECURITY_BITS,
        )?;
        let success = LogonChallengeSuccess::try_new(
            *server_public_key,
            generator,
            large_safe_prime,
            *salt,
            *crc_salt,
            security,
        )?;
        Ok(Self::Success(success))
    }

    /// Encodes this validated reply as a newly allocated complete packet.
    ///
    /// Output capacity is checked and reserved before any bytes are appended.
    ///
    /// # Errors
    ///
    /// Returns typed errors if output capacity reservation or checked writing
    /// fails. Validated message fields are not revalidated.
    pub fn encode_packet(&self) -> Result<Vec<u8>, LogonChallengeError> {
        let mut output = Writer::with_capacity(self.encoded_packet_len())?;
        output.write_u8(LOGON_CHALLENGE_OPCODE)?;
        output.write_u8(RESERVED_VALUE)?;
        match self {
            Self::Failure(failure) => output.write_u8(failure.value())?,
            Self::Success(success) => {
                output.write_u8(LoginResult::SUCCESS.value())?;
                output.write_bytes(&success.server_public_key)?;
                output.write_u8(success.generator_count)?;
                output.write_bytes(&success.generator)?;
                output.write_u8(success.prime_count)?;
                output.write_bytes(&success.large_safe_prime)?;
                output.write_bytes(&success.salt)?;
                output.write_bytes(&success.crc_salt)?;
                output.write_u8(success.security.raw_mask())?;

                if let Some(pin) = &success.security.pin {
                    output.write_u32_le(pin.grid_seed)?;
                    output.write_bytes(&pin.salt)?;
                }
                if let Some(matrix) = &success.security.matrix {
                    output.write_u8(matrix.width)?;
                    output.write_u8(matrix.height)?;
                    output.write_u8(matrix.digit_count)?;
                    output.write_u8(matrix.challenge_count)?;
                    output.write_u64_le(matrix.seed)?;
                }
                if let Some(required) = success.security.authenticator_required {
                    output.write_u8(required)?;
                }
            }
        }
        Ok(output.finish())
    }

    /// Returns the exact complete packet length, including opcode.
    #[must_use]
    pub const fn encoded_packet_len(&self) -> usize {
        match self {
            Self::Failure(_) => 3,
            Self::Success(success) => success.encoded_packet_len,
        }
    }

    /// Returns the server logon challenge opcode `0x00`.
    #[must_use]
    pub const fn opcode(&self) -> u8 {
        LOGON_CHALLENGE_OPCODE
    }
}

/// Validated success fields for a server logon challenge reply.
#[derive(Clone, Eq, Hash, PartialEq)]
#[must_use]
pub struct LogonChallengeSuccess {
    server_public_key: [u8; 32],
    generator: Vec<u8>,
    generator_count: u8,
    large_safe_prime: Vec<u8>,
    prime_count: u8,
    salt: [u8; 32],
    crc_salt: [u8; 16],
    security: SecurityChallenge,
    encoded_packet_len: usize,
}

impl LogonChallengeSuccess {
    /// Constructs validated success fields and derives both one-byte counts.
    ///
    /// Parameter bytes are preserved without SRP acceptance checks. Each
    /// parameter vector may contain zero through 255 bytes.
    ///
    /// # Errors
    ///
    /// Returns [`LogonChallengeError::ParameterTooLong`] if either vector
    /// exceeds 255 bytes, or [`LogonChallengeError::LengthOverflow`] if packet
    /// length arithmetic overflows.
    pub fn try_new(
        server_public_key: [u8; 32],
        generator: Vec<u8>,
        large_safe_prime: Vec<u8>,
        salt: [u8; 32],
        crc_salt: [u8; 16],
        security: SecurityChallenge,
    ) -> Result<Self, LogonChallengeError> {
        let generator_count =
            u8::try_from(generator.len()).map_err(|_| LogonChallengeError::ParameterTooLong {
                field: "generator",
                actual: generator.len(),
                maximum: usize::from(u8::MAX),
            })?;
        let prime_count = u8::try_from(large_safe_prime.len()).map_err(|_| {
            LogonChallengeError::ParameterTooLong {
                field: "large safe prime",
                actual: large_safe_prime.len(),
                maximum: usize::from(u8::MAX),
            }
        })?;

        let mut encoded_packet_len = BASE_SUCCESS_PACKET_LENGTH;
        encoded_packet_len = encoded_packet_len.checked_add(generator.len()).ok_or(
            LogonChallengeError::LengthOverflow {
                field: "generator bytes",
            },
        )?;
        encoded_packet_len = encoded_packet_len
            .checked_add(large_safe_prime.len())
            .ok_or(LogonChallengeError::LengthOverflow {
                field: "large safe prime bytes",
            })?;
        if security.pin.is_some() {
            encoded_packet_len =
                encoded_packet_len
                    .checked_add(20)
                    .ok_or(LogonChallengeError::LengthOverflow {
                        field: "PIN extension",
                    })?;
        }
        if security.matrix.is_some() {
            encoded_packet_len =
                encoded_packet_len
                    .checked_add(12)
                    .ok_or(LogonChallengeError::LengthOverflow {
                        field: "matrix extension",
                    })?;
        }
        if security.authenticator_required.is_some() {
            encoded_packet_len =
                encoded_packet_len
                    .checked_add(1)
                    .ok_or(LogonChallengeError::LengthOverflow {
                        field: "authenticator extension",
                    })?;
        }

        Ok(Self {
            server_public_key,
            generator,
            generator_count,
            large_safe_prime,
            prime_count,
            salt,
            crc_salt,
            security,
            encoded_packet_len,
        })
    }

    /// Returns the raw server public-key bytes `B[32]`.
    #[must_use]
    pub const fn server_public_key(&self) -> &[u8; 32] {
        &self.server_public_key
    }

    /// Returns generator bytes without cryptographic interpretation.
    #[must_use]
    pub fn generator(&self) -> &[u8] {
        &self.generator
    }

    /// Returns the checked generator byte count.
    #[must_use]
    pub const fn generator_count(&self) -> u8 {
        self.generator_count
    }

    /// Returns large-safe-prime bytes without cryptographic interpretation.
    #[must_use]
    pub fn large_safe_prime(&self) -> &[u8] {
        &self.large_safe_prime
    }

    /// Returns the checked large-safe-prime byte count.
    #[must_use]
    pub const fn prime_count(&self) -> u8 {
        self.prime_count
    }

    /// Returns raw salt bytes.
    #[must_use]
    pub const fn salt(&self) -> &[u8; 32] {
        &self.salt
    }

    /// Returns raw CRC salt bytes.
    #[must_use]
    pub const fn crc_salt(&self) -> &[u8; 16] {
        &self.crc_salt
    }

    /// Returns the validated security mask and selected challenge records.
    #[must_use]
    pub const fn security(&self) -> &SecurityChallenge {
        &self.security
    }

    /// Returns the exact complete packet length.
    #[must_use]
    pub const fn encoded_packet_len(&self) -> usize {
        self.encoded_packet_len
    }
}

impl fmt::Debug for LogonChallengeSuccess {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("LogonChallengeSuccess")
            .field("generator_count", &self.generator_count)
            .field("prime_count", &self.prime_count)
            .field("security_mask", &self.security.raw_mask())
            .field("encoded_packet_len", &self.encoded_packet_len)
            .finish_non_exhaustive()
    }
}

/// Raw PIN challenge selected by security bit `0x01`.
#[derive(Clone, Copy, Eq, Hash, PartialEq)]
#[must_use]
pub struct PinChallenge {
    grid_seed: u32,
    salt: [u8; 16],
}

impl PinChallenge {
    /// Constructs a PIN challenge from its raw grid seed and salt.
    pub const fn new(grid_seed: u32, salt: [u8; 16]) -> Self {
        Self { grid_seed, salt }
    }

    /// Returns the raw grid seed.
    #[must_use]
    pub const fn grid_seed(&self) -> u32 {
        self.grid_seed
    }

    /// Returns the raw PIN salt bytes.
    #[must_use]
    pub const fn salt(&self) -> &[u8; 16] {
        &self.salt
    }
}

impl fmt::Debug for PinChallenge {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("PinChallenge")
            .field("grid_seed", &self.grid_seed)
            .field("salt", &"[REDACTED]")
            .finish()
    }
}

/// Raw matrix-card challenge selected by security bit `0x02`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct MatrixChallenge {
    width: u8,
    height: u8,
    digit_count: u8,
    challenge_count: u8,
    seed: u64,
}

impl MatrixChallenge {
    /// Constructs a matrix challenge; its count must be nonzero on the wire.
    ///
    /// # Errors
    ///
    /// Returns [`LogonChallengeError::InvalidMatrixChallengeCount`] for zero.
    pub fn try_new(
        width: u8,
        height: u8,
        digit_count: u8,
        challenge_count: u8,
        seed: u64,
    ) -> Result<Self, LogonChallengeError> {
        if challenge_count == 0 {
            return Err(LogonChallengeError::InvalidMatrixChallengeCount {
                actual: challenge_count,
            });
        }
        Ok(Self {
            width,
            height,
            digit_count,
            challenge_count,
            seed,
        })
    }

    /// Returns raw matrix width.
    #[must_use]
    pub const fn width(&self) -> u8 {
        self.width
    }

    /// Returns raw matrix height.
    #[must_use]
    pub const fn height(&self) -> u8 {
        self.height
    }

    /// Returns raw per-cell digit count.
    #[must_use]
    pub const fn digit_count(&self) -> u8 {
        self.digit_count
    }

    /// Returns the nonzero challenge count.
    #[must_use]
    pub const fn challenge_count(&self) -> u8 {
        self.challenge_count
    }

    /// Returns the raw 64-bit matrix seed.
    #[must_use]
    pub const fn seed(&self) -> u64 {
        self.seed
    }
}

/// Selected independent security extensions plus preserved unused high bits.
#[derive(Clone, Eq, Hash, PartialEq)]
#[must_use]
pub struct SecurityChallenge {
    pin: Option<PinChallenge>,
    matrix: Option<MatrixChallenge>,
    authenticator_required: Option<u8>,
    extra_bits: u8,
}

impl SecurityChallenge {
    /// Constructs independent optional challenge blocks and retained high bits.
    ///
    /// `extra_bits` may contain only bits `0x08..=0x80`; known extension bits
    /// derive from the corresponding optional challenge values.
    ///
    /// # Errors
    ///
    /// Returns [`LogonChallengeError::InvalidExtraSecurityBits`] when
    /// `extra_bits` overlaps any known low security bit.
    pub fn try_new(
        pin: Option<PinChallenge>,
        matrix: Option<MatrixChallenge>,
        authenticator_required: Option<u8>,
        extra_bits: u8,
    ) -> Result<Self, LogonChallengeError> {
        if extra_bits & KNOWN_SECURITY_BITS != 0 {
            return Err(LogonChallengeError::InvalidExtraSecurityBits { actual: extra_bits });
        }
        Ok(Self {
            pin,
            matrix,
            authenticator_required,
            extra_bits,
        })
    }

    /// Returns the derived raw security mask, including preserved high bits.
    #[must_use]
    pub const fn raw_mask(&self) -> u8 {
        let mut mask = self.extra_bits;
        if self.pin.is_some() {
            mask |= PIN_SECURITY_BIT;
        }
        if self.matrix.is_some() {
            mask |= MATRIX_SECURITY_BIT;
        }
        if self.authenticator_required.is_some() {
            mask |= AUTHENTICATOR_SECURITY_BIT;
        }
        mask
    }

    /// Returns the selected PIN challenge, if present.
    #[must_use]
    pub const fn pin(&self) -> Option<&PinChallenge> {
        self.pin.as_ref()
    }

    /// Returns the selected matrix challenge, if present.
    #[must_use]
    pub const fn matrix(&self) -> Option<&MatrixChallenge> {
        self.matrix.as_ref()
    }

    /// Returns the raw authenticator-required octet, if selected.
    #[must_use]
    pub const fn authenticator_required(&self) -> Option<u8> {
        self.authenticator_required
    }
}

impl fmt::Debug for SecurityChallenge {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("SecurityChallenge")
            .field("raw_mask", &self.raw_mask())
            .field("pin_present", &self.pin.is_some())
            .field("matrix_present", &self.matrix.is_some())
            .field(
                "authenticator_present",
                &self.authenticator_required.is_some(),
            )
            .finish_non_exhaustive()
    }
}
