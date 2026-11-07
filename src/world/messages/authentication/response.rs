//! Wire message: `SMSG_AUTH_RESPONSE` (server to client, opcode `0x01EE`).

use super::AuthenticationError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

const AUTH_OK: u8 = 0x0C;
const AUTH_SYSTEM_ERROR: u8 = 0x11;
const AUTH_WAIT_QUEUE: u8 = 0x1B;

/// The 10-byte success extension carried by complete auth-response writers.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct AuthSuccess {
    billing_time: u32,
    billing_flags: u8,
    billing_rested: u32,
    expansion: u8,
}

impl AuthSuccess {
    /// Creates success extension fields while preserving raw octets.
    pub const fn new(
        billing_time: u32,
        billing_flags: u8,
        billing_rested: u32,
        expansion: u8,
    ) -> Self {
        Self {
            billing_time,
            billing_flags,
            billing_rested,
            expansion,
        }
    }

    /// Returns the billing-time word.
    #[must_use]
    pub const fn billing_time(self) -> u32 {
        self.billing_time
    }

    /// Returns the raw billing-flags octet.
    #[must_use]
    pub const fn billing_flags(self) -> u8 {
        self.billing_flags
    }

    /// Returns the billing-rested word.
    #[must_use]
    pub const fn billing_rested(self) -> u32 {
        self.billing_rested
    }

    /// Returns the raw expansion octet.
    #[must_use]
    pub const fn expansion(self) -> u8 {
        self.expansion
    }
}

/// The observed 15-byte `AzerothCore`-only system-error writer extension.
///
/// Native client result handling does not parse these fields. This value exists
/// only to preserve and reproduce the reviewed server-emitted bytes.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct AuthSystemErrorExtension {
    success: AuthSuccess,
    queue_position: u32,
    migration: u8,
}

impl AuthSystemErrorExtension {
    /// Creates the observed extension fields without assigning native semantics.
    pub const fn new(success: AuthSuccess, queue_position: u32, migration: u8) -> Self {
        Self {
            success,
            queue_position,
            migration,
        }
    }

    /// Returns the preserved 10-byte success-shaped field group.
    pub const fn success(self) -> AuthSuccess {
        self.success
    }

    /// Returns the queue-position-shaped word emitted by `AzerothCore`.
    #[must_use]
    pub const fn queue_position(self) -> u32 {
        self.queue_position
    }

    /// Returns the final raw migration-shaped octet.
    #[must_use]
    pub const fn migration(self) -> u8 {
        self.migration
    }
}

/// Result-specific auth-response payload shape.
///
/// `ResultOnly` preserves any raw result code without claiming that the native
/// client admits it. `Success`, `Queue`, and `SystemErrorExtension` are accepted
/// only with their evidenced result selectors by [`SmsgAuthResponse::try_new`].
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub enum AuthResponseBody {
    /// No bytes follow the result octet.
    ResultOnly,
    /// The complete 10-byte success field group.
    Success(AuthSuccess),
    /// Queue position and raw migration byte, optionally preceded by success.
    Queue {
        /// Optional preceding 10-byte success field group.
        success: Option<AuthSuccess>,
        /// Raw queue-position word.
        queue_position: u32,
        /// Raw migration octet.
        migration: u8,
    },
    /// The observed `AzerothCore` system-error extension, not parsed by native.
    SystemErrorExtension(AuthSystemErrorExtension),
}

/// Validated server-to-client auth-response body.
///
/// Complete forms are result-only or result+10 bytes for `AUTH_OK`; result+5 or
/// result+15 bytes for `AUTH_WAIT_QUEUE`; result-only or the observed result+15
/// `AzerothCore` extension for `AUTH_SYSTEM_ERROR`. Other raw results are preserved
/// as result-only bodies. Complete decoding rejects all trailing bytes.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgAuthResponse {
    result: u8,
    body: AuthResponseBody,
}

impl SmsgAuthResponse {
    /// Server-to-client world opcode.
    pub const OPCODE: u16 = 0x01EE;

    /// Constructs a result-only response unless the result requires a queue tail.
    ///
    /// # Errors
    ///
    /// Returns [`AuthenticationError::InvalidAuthResponseShape`] for
    /// `AUTH_WAIT_QUEUE`, whose complete forms always include queue fields.
    #[must_use = "handle auth-response shape errors"]
    pub fn result_only(result: u8) -> Result<Self, AuthenticationError> {
        Self::try_new(result, AuthResponseBody::ResultOnly)
    }

    /// Validates a result and its selected complete body shape.
    ///
    /// # Errors
    ///
    /// Returns [`AuthenticationError::InvalidAuthResponseShape`] if a success,
    /// queue, or system-error extension is paired with a different raw result.
    #[must_use = "handle auth-response shape errors"]
    pub fn try_new(result: u8, body: AuthResponseBody) -> Result<Self, AuthenticationError> {
        let valid = match body {
            AuthResponseBody::ResultOnly => result != AUTH_WAIT_QUEUE,
            AuthResponseBody::Success(_) => result == AUTH_OK,
            AuthResponseBody::Queue { .. } => result == AUTH_WAIT_QUEUE,
            AuthResponseBody::SystemErrorExtension(_) => result == AUTH_SYSTEM_ERROR,
        };
        if !valid {
            return Err(AuthenticationError::InvalidAuthResponseShape {
                result,
                shape: body.shape_name(),
            });
        }
        Ok(Self { result, body })
    }

    /// Decodes one complete result-specific response body.
    ///
    /// Partial selected records return truncation errors. The local decoder
    /// accepts only complete reviewed writer forms and rejects trailing bytes;
    /// it does not claim that native parsing enforces exact EOF.
    ///
    /// # Errors
    ///
    /// Returns a typed read or shape error for partial, unsupported-tail, or
    /// trailing input.
    #[must_use = "handle authentication body decoding errors"]
    pub fn decode_body(body: &[u8]) -> Result<Self, AuthenticationError> {
        let mut reader = Reader::new(body);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, AuthenticationError> {
        let result = reader.read_u8()?;
        let response_body = match result {
            AUTH_OK => {
                if reader.remaining()? == 0 {
                    AuthResponseBody::ResultOnly
                } else {
                    AuthResponseBody::Success(read_success(reader)?)
                }
            }
            AUTH_WAIT_QUEUE => {
                let remaining = reader.remaining()?;
                if remaining < 10 {
                    AuthResponseBody::Queue {
                        success: None,
                        queue_position: reader.read_u32_le()?,
                        migration: reader.read_u8()?,
                    }
                } else {
                    let success = read_success(reader)?;
                    AuthResponseBody::Queue {
                        success: Some(success),
                        queue_position: reader.read_u32_le()?,
                        migration: reader.read_u8()?,
                    }
                }
            }
            AUTH_SYSTEM_ERROR => {
                if reader.remaining()? == 0 {
                    AuthResponseBody::ResultOnly
                } else {
                    let success = read_success(reader)?;
                    let queue_position = reader.read_u32_le()?;
                    let migration = reader.read_u8()?;
                    AuthResponseBody::SystemErrorExtension(AuthSystemErrorExtension::new(
                        success,
                        queue_position,
                        migration,
                    ))
                }
            }
            _ => AuthResponseBody::ResultOnly,
        };
        Self::try_new(result, response_body)
    }

    pub(crate) const fn result_uses_remaining_boundary(result: u8) -> bool {
        matches!(result, AUTH_OK | AUTH_SYSTEM_ERROR | AUTH_WAIT_QUEUE)
    }

    pub(crate) const fn uses_remaining_boundary(&self) -> bool {
        Self::result_uses_remaining_boundary(self.result)
    }

    /// Encodes the complete result-specific response body.
    ///
    /// # Errors
    ///
    /// Returns a typed allocation or checked-writer error; no partial body is
    /// exposed on failure.
    #[must_use = "handle authentication body encoding errors"]
    pub fn encode_body(&self) -> Result<Vec<u8>, AuthenticationError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u8(self.result)?;
        match self.body {
            AuthResponseBody::ResultOnly => {}
            AuthResponseBody::Success(success) => write_success(&mut writer, success)?,
            AuthResponseBody::Queue {
                success,
                queue_position,
                migration,
            } => {
                if let Some(success) = success {
                    write_success(&mut writer, success)?;
                }
                writer.write_u32_le(queue_position)?;
                writer.write_u8(migration)?;
            }
            AuthResponseBody::SystemErrorExtension(extension) => {
                write_success(&mut writer, extension.success)?;
                writer.write_u32_le(extension.queue_position)?;
                writer.write_u8(extension.migration)?;
            }
        }
        Ok(writer.finish())
    }

    /// Returns the exact encoded body size, including its result octet.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        match self.body {
            AuthResponseBody::ResultOnly => 1,
            AuthResponseBody::Success(_) => 11,
            AuthResponseBody::Queue { success: None, .. } => 6,
            AuthResponseBody::Queue {
                success: Some(_), ..
            }
            | AuthResponseBody::SystemErrorExtension(_) => 16,
        }
    }

    /// Returns the raw result octet.
    #[must_use]
    pub const fn result(&self) -> u8 {
        self.result
    }

    /// Returns the validated body shape.
    pub const fn body(&self) -> AuthResponseBody {
        self.body
    }
}

impl AuthResponseBody {
    const fn shape_name(self) -> &'static str {
        match self {
            Self::ResultOnly => "result-only",
            Self::Success(_) => "success",
            Self::Queue { .. } => "queue",
            Self::SystemErrorExtension(_) => "system-error extension",
        }
    }
}

fn read_success(reader: &mut Reader<'_>) -> Result<AuthSuccess, AuthenticationError> {
    Ok(AuthSuccess::new(
        reader.read_u32_le()?,
        reader.read_u8()?,
        reader.read_u32_le()?,
        reader.read_u8()?,
    ))
}

fn write_success(writer: &mut Writer, success: AuthSuccess) -> Result<(), AuthenticationError> {
    writer.write_u32_le(success.billing_time)?;
    writer.write_u8(success.billing_flags)?;
    writer.write_u32_le(success.billing_rested)?;
    writer.write_u8(success.expansion)?;
    Ok(())
}
