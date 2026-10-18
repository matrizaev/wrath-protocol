//! Message-specific framing and static directional dispatch for login protocol 8.
//!
//! Login packets do not share a universal length header. Prefix decoders inspect
//! only the selected message's native boundary and never retain stream state.

pub use self::error::{LoginDirection, LoginFrameError};
use crate::codec::ReadError;
use crate::codec::reader::Reader;
use crate::login::messages::challenge_request::{ChallengeError, CmsgChallengeRequest};
use crate::login::messages::logon_challenge_reply::{LogonChallengeError, SmsgLogonChallengeReply};
use crate::login::messages::logon_proof::{CmsgLogonProof, SmsgLogonProofReply};
use crate::login::messages::realm_list::{
    CmsgRealmListRequest, RealmListError, SmsgRealmListReply,
};
use crate::login::messages::reconnect::{
    CmsgReconnectProof, SmsgReconnectChallengeReply, SmsgReconnectProofReply,
};
use crate::login::messages::survey::CmsgSurveyResult;
use crate::login::messages::transfer::{
    CmsgTransferAccept, CmsgTransferCancel, CmsgTransferResume, SmsgTransferData,
    SmsgTransferInitiate, TransferError,
};

mod error;

const CLIENT_DIRECTION: LoginDirection = LoginDirection::ClientToServer;
const SERVER_DIRECTION: LoginDirection = LoginDirection::ServerToClient;
const TELEMETRY_RECORD_LENGTH: usize = 30;
const LOGON_CHALLENGE_SUCCESS_FIXED_LENGTH: usize = 86;
const REALM_LIST_MINIMUM_BODY_LENGTH: u16 = 8;
const TRANSFER_INITIATE_FIXED_LENGTH: usize = 26;

/// Prefix inspection result for one owned client- or server-direction message.
///
/// `Incomplete` consumes no bytes. Its checked lower bound always exceeds the
/// input length supplied to the inspection. `Complete` owns the decoded packet
/// and reports its exact boundary, leaving any following stream bytes untouched.
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub enum LoginPrefix<T> {
    /// Input does not yet contain enough bytes to establish a complete packet.
    Incomplete {
        /// Minimum whole-prefix length needed for the next inspection step.
        minimum_total: usize,
    },
    /// One complete packet decoded from the beginning of the input.
    Complete {
        /// Owned direction-specific protocol message.
        message: T,
        /// Number of bytes occupied by this packet, including its opcode.
        consumed: usize,
    },
}

/// One admitted client-to-server login message.
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub enum ClientLoginMessage {
    /// Logon or reconnect challenge request, opcode `0x00` or `0x02`.
    Challenge(CmsgChallengeRequest),
    /// Client logon proof, opcode `0x01`.
    CmsgLogonProof(CmsgLogonProof),
    /// Client reconnect proof, opcode `0x03`.
    CmsgReconnectProof(CmsgReconnectProof),
    /// Client survey report, opcode `0x04`.
    CmsgSurveyResult(CmsgSurveyResult),
    /// Client realm-list request, opcode `0x10`.
    CmsgRealmListRequest(CmsgRealmListRequest),
    /// Client transfer acceptance, opcode `0x32`.
    CmsgTransferAccept(CmsgTransferAccept),
    /// Client transfer resume request, opcode `0x33`.
    CmsgTransferResume(CmsgTransferResume),
    /// Client transfer cancellation, opcode `0x34`.
    CmsgTransferCancel(CmsgTransferCancel),
}

impl ClientLoginMessage {
    /// Encodes this validated message as one complete login packet.
    ///
    /// The concrete payload codec reserves an owned buffer before writing; no
    /// caller-owned output or framing state changes on failure.
    ///
    /// # Errors
    ///
    /// Returns the contained message family's typed encoding error.
    pub fn encode_packet(&self) -> Result<Vec<u8>, LoginFrameError> {
        match self {
            Self::Challenge(message) => message.encode_packet().map_err(LoginFrameError::Challenge),
            Self::CmsgLogonProof(message) => {
                message.encode_packet().map_err(LoginFrameError::LogonProof)
            }
            Self::CmsgReconnectProof(message) => {
                message.encode_packet().map_err(LoginFrameError::Reconnect)
            }
            Self::CmsgSurveyResult(message) => {
                message.encode_packet().map_err(LoginFrameError::Survey)
            }
            Self::CmsgRealmListRequest(message) => {
                message.encode_packet().map_err(LoginFrameError::Realm)
            }
            Self::CmsgTransferAccept(message) => {
                message.encode_packet().map_err(LoginFrameError::Transfer)
            }
            Self::CmsgTransferResume(message) => {
                message.encode_packet().map_err(LoginFrameError::Transfer)
            }
            Self::CmsgTransferCancel(message) => {
                message.encode_packet().map_err(LoginFrameError::Transfer)
            }
        }
    }

    /// Returns the exact encoded packet length, including opcode.
    #[must_use]
    pub const fn encoded_packet_len(&self) -> usize {
        match self {
            Self::Challenge(message) => message.encoded_packet_len(),
            Self::CmsgLogonProof(message) => message.encoded_packet_len(),
            Self::CmsgReconnectProof(message) => message.encoded_packet_len(),
            Self::CmsgSurveyResult(message) => message.encoded_packet_len(),
            Self::CmsgRealmListRequest(message) => message.encoded_packet_len(),
            Self::CmsgTransferAccept(message) => message.encoded_packet_len(),
            Self::CmsgTransferResume(message) => message.encoded_packet_len(),
            Self::CmsgTransferCancel(message) => message.encoded_packet_len(),
        }
    }
}

/// One admitted server-to-client login message.
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub enum ServerLoginMessage {
    /// Server logon challenge reply, opcode `0x00`.
    LogonChallenge(SmsgLogonChallengeReply),
    /// Server logon proof result, opcode `0x01`.
    SmsgLogonProof(SmsgLogonProofReply),
    /// Server reconnect challenge reply, opcode `0x02`.
    ReconnectChallenge(SmsgReconnectChallengeReply),
    /// Server reconnect proof result, opcode `0x03`.
    SmsgReconnectProof(SmsgReconnectProofReply),
    /// Server realm-list reply, opcode `0x10`.
    RealmList(SmsgRealmListReply),
    /// Server transfer initiation, opcode `0x30`.
    SmsgTransferInitiate(SmsgTransferInitiate),
    /// Server transfer-data chunk, opcode `0x31`.
    SmsgTransferData(SmsgTransferData),
}

impl ServerLoginMessage {
    /// Encodes this validated message as one complete login packet.
    ///
    /// The concrete payload codec reserves an owned buffer before writing; no
    /// caller-owned output or framing state changes on failure.
    ///
    /// # Errors
    ///
    /// Returns the contained message family's typed encoding error.
    pub fn encode_packet(&self) -> Result<Vec<u8>, LoginFrameError> {
        match self {
            Self::LogonChallenge(message) => message
                .encode_packet()
                .map_err(LoginFrameError::LogonChallenge),
            Self::SmsgLogonProof(message) => {
                message.encode_packet().map_err(LoginFrameError::LogonProof)
            }
            Self::ReconnectChallenge(message) => {
                message.encode_packet().map_err(LoginFrameError::Reconnect)
            }
            Self::SmsgReconnectProof(message) => {
                message.encode_packet().map_err(LoginFrameError::Reconnect)
            }
            Self::RealmList(message) => message.encode_packet().map_err(LoginFrameError::Realm),
            Self::SmsgTransferInitiate(message) => {
                message.encode_packet().map_err(LoginFrameError::Transfer)
            }
            Self::SmsgTransferData(message) => {
                message.encode_packet().map_err(LoginFrameError::Transfer)
            }
        }
    }

    /// Returns the exact encoded packet length, including opcode.
    #[must_use]
    pub const fn encoded_packet_len(&self) -> usize {
        match self {
            Self::LogonChallenge(message) => message.encoded_packet_len(),
            Self::SmsgLogonProof(message) => message.encoded_packet_len(),
            Self::ReconnectChallenge(message) => message.encoded_packet_len(),
            Self::SmsgReconnectProof(message) => message.encoded_packet_len(),
            Self::RealmList(message) => message.encoded_packet_len(),
            Self::SmsgTransferInitiate(message) => message.encoded_packet_len(),
            Self::SmsgTransferData(message) => message.encoded_packet_len(),
        }
    }
}

/// Inspects one client-to-server packet from the beginning of `input`.
///
/// The operation is pure. Incomplete input consumes nothing and does not
/// allocate an owned payload. A complete payload is validated by its ordinary
/// production decoder after its message-specific boundary is established.
///
/// # Errors
///
/// Returns typed errors for unknown/wrong-direction opcodes, malformed
/// framing selectors, malformed complete payloads, or checked arithmetic.
pub fn decode_client_prefix(
    input: &[u8],
) -> Result<LoginPrefix<ClientLoginMessage>, LoginFrameError> {
    match inspect_client_boundary(input)? {
        Boundary::Incomplete { minimum_total } => Ok(LoginPrefix::Incomplete { minimum_total }),
        Boundary::Complete { kind, length } => {
            let packet = bounded_packet(input, length)?;
            let message = match kind {
                ClientKind::Challenge => ClientLoginMessage::Challenge(
                    CmsgChallengeRequest::decode_packet(packet)
                        .map_err(LoginFrameError::Challenge)?,
                ),
                ClientKind::LogonProof => ClientLoginMessage::CmsgLogonProof(
                    CmsgLogonProof::decode_packet(packet).map_err(LoginFrameError::LogonProof)?,
                ),
                ClientKind::ReconnectProof => ClientLoginMessage::CmsgReconnectProof(
                    CmsgReconnectProof::decode_packet(packet)
                        .map_err(LoginFrameError::Reconnect)?,
                ),
                ClientKind::SurveyResult => ClientLoginMessage::CmsgSurveyResult(
                    CmsgSurveyResult::decode_packet(packet).map_err(LoginFrameError::Survey)?,
                ),
                ClientKind::RealmListRequest => ClientLoginMessage::CmsgRealmListRequest(
                    CmsgRealmListRequest::decode_packet(packet).map_err(LoginFrameError::Realm)?,
                ),
                ClientKind::TransferAccept => ClientLoginMessage::CmsgTransferAccept(
                    CmsgTransferAccept::decode_packet(packet).map_err(LoginFrameError::Transfer)?,
                ),
                ClientKind::TransferResume => ClientLoginMessage::CmsgTransferResume(
                    CmsgTransferResume::decode_packet(packet).map_err(LoginFrameError::Transfer)?,
                ),
                ClientKind::TransferCancel => ClientLoginMessage::CmsgTransferCancel(
                    CmsgTransferCancel::decode_packet(packet).map_err(LoginFrameError::Transfer)?,
                ),
            };
            Ok(LoginPrefix::Complete {
                message,
                consumed: length,
            })
        }
    }
}

/// Inspects one server-to-client packet from the beginning of `input`.
///
/// The operation is pure. Incomplete input consumes nothing and does not
/// allocate an owned payload. A complete payload is validated by its ordinary
/// production decoder after its message-specific boundary is established.
///
/// # Errors
///
/// Returns typed errors for unknown/wrong-direction opcodes, malformed
/// framing selectors, malformed complete payloads, or checked arithmetic.
pub fn decode_server_prefix(
    input: &[u8],
) -> Result<LoginPrefix<ServerLoginMessage>, LoginFrameError> {
    match inspect_server_boundary(input)? {
        Boundary::Incomplete { minimum_total } => Ok(LoginPrefix::Incomplete { minimum_total }),
        Boundary::Complete { kind, length } => {
            let packet = bounded_packet(input, length)?;
            let message = match kind {
                ServerKind::LogonChallenge => ServerLoginMessage::LogonChallenge(
                    SmsgLogonChallengeReply::decode_packet(packet)
                        .map_err(LoginFrameError::LogonChallenge)?,
                ),
                ServerKind::LogonProof => ServerLoginMessage::SmsgLogonProof(
                    SmsgLogonProofReply::decode_packet(packet)
                        .map_err(LoginFrameError::LogonProof)?,
                ),
                ServerKind::ReconnectChallenge => ServerLoginMessage::ReconnectChallenge(
                    SmsgReconnectChallengeReply::decode_packet(packet)
                        .map_err(LoginFrameError::Reconnect)?,
                ),
                ServerKind::ReconnectProof => ServerLoginMessage::SmsgReconnectProof(
                    SmsgReconnectProofReply::decode_packet(packet)
                        .map_err(LoginFrameError::Reconnect)?,
                ),
                ServerKind::RealmList => ServerLoginMessage::RealmList(
                    SmsgRealmListReply::decode_packet(packet).map_err(LoginFrameError::Realm)?,
                ),
                ServerKind::TransferInitiate => ServerLoginMessage::SmsgTransferInitiate(
                    SmsgTransferInitiate::decode_packet(packet)
                        .map_err(LoginFrameError::Transfer)?,
                ),
                ServerKind::TransferData => ServerLoginMessage::SmsgTransferData(
                    SmsgTransferData::decode_packet(packet).map_err(LoginFrameError::Transfer)?,
                ),
            };
            Ok(LoginPrefix::Complete {
                message,
                consumed: length,
            })
        }
    }
}

/// Decodes exactly one complete client-to-server packet.
///
/// Unlike prefix decoding, concatenated packets or any trailing bytes are an
/// error. The input is borrowed and never modified.
///
/// # Errors
///
/// Returns typed framing/payload errors, truncation for incomplete input, or
/// trailing-byte context when more than one packet is supplied.
pub fn decode_client_packet(input: &[u8]) -> Result<ClientLoginMessage, LoginFrameError> {
    match decode_client_prefix(input)? {
        LoginPrefix::Incomplete { minimum_total } => {
            Err(LoginFrameError::Read(ReadError::Truncated {
                offset: 0,
                needed: minimum_total,
                remaining: input.len(),
            }))
        }
        LoginPrefix::Complete { message, consumed } => {
            reject_trailing(input, consumed)?;
            Ok(message)
        }
    }
}

/// Decodes exactly one complete server-to-client packet.
///
/// Unlike prefix decoding, concatenated packets or any trailing bytes are an
/// error. The input is borrowed and never modified.
///
/// # Errors
///
/// Returns typed framing/payload errors, truncation for incomplete input, or
/// trailing-byte context when more than one packet is supplied.
pub fn decode_server_packet(input: &[u8]) -> Result<ServerLoginMessage, LoginFrameError> {
    match decode_server_prefix(input)? {
        LoginPrefix::Incomplete { minimum_total } => {
            Err(LoginFrameError::Read(ReadError::Truncated {
                offset: 0,
                needed: minimum_total,
                remaining: input.len(),
            }))
        }
        LoginPrefix::Complete { message, consumed } => {
            reject_trailing(input, consumed)?;
            Ok(message)
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ClientKind {
    Challenge,
    LogonProof,
    ReconnectProof,
    SurveyResult,
    RealmListRequest,
    TransferAccept,
    TransferResume,
    TransferCancel,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ServerKind {
    LogonChallenge,
    LogonProof,
    ReconnectChallenge,
    ReconnectProof,
    RealmList,
    TransferInitiate,
    TransferData,
}

enum Boundary<T> {
    Incomplete { minimum_total: usize },
    Complete { kind: T, length: usize },
}

enum ScanStep<T> {
    Incomplete { minimum_total: usize },
    Value(T),
}

fn inspect_client_boundary(input: &[u8]) -> Result<Boundary<ClientKind>, LoginFrameError> {
    let mut reader = Reader::new(input);
    let opcode = match read_u8(&mut reader, input)? {
        ScanStep::Incomplete { minimum_total } => {
            return Ok(Boundary::Incomplete { minimum_total });
        }
        ScanStep::Value(opcode) => opcode,
    };

    match opcode {
        0x00 | 0x02 => inspect_challenge_request(&mut reader, input),
        0x01 => inspect_client_logon_proof(&mut reader, input),
        0x03 => inspect_client_reconnect_proof(&mut reader, input),
        0x04 => inspect_survey_result(&mut reader, input),
        0x10 => Ok(finish_at(input, ClientKind::RealmListRequest, 5)),
        0x30 | 0x31 => Err(LoginFrameError::WrongDirection {
            opcode,
            direction: CLIENT_DIRECTION,
        }),
        0x32 => Ok(finish_at(input, ClientKind::TransferAccept, 1)),
        0x33 => Ok(finish_at(input, ClientKind::TransferResume, 9)),
        0x34 => Ok(finish_at(input, ClientKind::TransferCancel, 1)),
        _ => Err(LoginFrameError::UnknownOpcode {
            opcode,
            direction: CLIENT_DIRECTION,
        }),
    }
}

fn inspect_server_boundary(input: &[u8]) -> Result<Boundary<ServerKind>, LoginFrameError> {
    let mut reader = Reader::new(input);
    let opcode = match read_u8(&mut reader, input)? {
        ScanStep::Incomplete { minimum_total } => {
            return Ok(Boundary::Incomplete { minimum_total });
        }
        ScanStep::Value(opcode) => opcode,
    };

    match opcode {
        0x00 => inspect_server_logon_challenge(&mut reader, input),
        0x01 => inspect_server_logon_proof(&mut reader, input),
        0x02 => inspect_server_reconnect_challenge(&mut reader, input),
        0x03 => inspect_server_reconnect_proof(&mut reader, input),
        0x04 | 0x32..=0x34 => Err(LoginFrameError::WrongDirection {
            opcode,
            direction: SERVER_DIRECTION,
        }),
        0x10 => inspect_realm_list_reply(&mut reader, input),
        0x30 => inspect_transfer_initiate(&mut reader, input),
        0x31 => inspect_transfer_data(&mut reader, input),
        _ => Err(LoginFrameError::UnknownOpcode {
            opcode,
            direction: SERVER_DIRECTION,
        }),
    }
}

fn inspect_challenge_request(
    reader: &mut Reader<'_>,
    input: &[u8],
) -> Result<Boundary<ClientKind>, LoginFrameError> {
    let protocol = match read_u8(reader, input)? {
        ScanStep::Incomplete { minimum_total } => {
            return Ok(Boundary::Incomplete { minimum_total });
        }
        ScanStep::Value(protocol) => protocol,
    };
    if protocol != crate::types::LOGIN_PROTOCOL_VERSION {
        return Err(LoginFrameError::Challenge(
            ChallengeError::UnsupportedProtocol { actual: protocol },
        ));
    }

    let body_length = match read_u16(reader, input)? {
        ScanStep::Incomplete { minimum_total } => {
            return Ok(Boundary::Incomplete { minimum_total });
        }
        ScanStep::Value(body_length) => body_length,
    };
    if !(30..=285).contains(&body_length) {
        return Err(LoginFrameError::Challenge(
            ChallengeError::InvalidBodyLength {
                actual: body_length,
                minimum: 30,
                maximum: 285,
            },
        ));
    }
    let length = checked_add(
        reader.position(),
        usize::from(body_length),
        "challenge request packet",
    )?;
    Ok(finish_at(input, ClientKind::Challenge, length))
}

fn inspect_client_logon_proof(
    reader: &mut Reader<'_>,
    input: &[u8],
) -> Result<Boundary<ClientKind>, LoginFrameError> {
    let fixed_before_count = 32usize
        .checked_add(20)
        .and_then(|length| length.checked_add(20))
        .ok_or(LoginFrameError::LengthOverflow {
            field: "logon proof fixed fields",
        })?;
    if let Some(minimum_total) = skip(reader, input, fixed_before_count)? {
        return Ok(Boundary::Incomplete { minimum_total });
    }
    let key_count = match read_u8(reader, input)? {
        ScanStep::Incomplete { minimum_total } => {
            return Ok(Boundary::Incomplete { minimum_total });
        }
        ScanStep::Value(key_count) => key_count,
    };
    let key_bytes = checked_mul(
        usize::from(key_count),
        TELEMETRY_RECORD_LENGTH,
        "logon proof telemetry records",
    )?;
    let key_and_mask = checked_add(key_bytes, 1, "logon proof security mask")?;
    if let Some(minimum_total) = missing_bytes(reader, input, key_and_mask)? {
        return Ok(Boundary::Incomplete { minimum_total });
    }
    reader.take(key_bytes)?;
    let security_mask = match read_u8(reader, input)? {
        ScanStep::Incomplete { minimum_total } => {
            return Ok(Boundary::Incomplete { minimum_total });
        }
        ScanStep::Value(security_mask) => security_mask,
    };

    if security_mask & 0x01 != 0
        && let Some(minimum_total) = skip(reader, input, 36)?
    {
        return Ok(Boundary::Incomplete { minimum_total });
    }
    if security_mask & 0x02 != 0
        && let Some(minimum_total) = skip(reader, input, 20)?
    {
        return Ok(Boundary::Incomplete { minimum_total });
    }
    if security_mask & 0x04 != 0 {
        let token_length = match read_u8(reader, input)? {
            ScanStep::Incomplete { minimum_total } => {
                return Ok(Boundary::Incomplete { minimum_total });
            }
            ScanStep::Value(token_length) => token_length,
        };
        if let Some(minimum_total) = skip(reader, input, usize::from(token_length))? {
            return Ok(Boundary::Incomplete { minimum_total });
        }
    }
    Ok(Boundary::Complete {
        kind: ClientKind::LogonProof,
        length: reader.position(),
    })
}

fn inspect_client_reconnect_proof(
    reader: &mut Reader<'_>,
    input: &[u8],
) -> Result<Boundary<ClientKind>, LoginFrameError> {
    let fixed_before_count = 16usize
        .checked_add(20)
        .and_then(|length| length.checked_add(20))
        .ok_or(LoginFrameError::LengthOverflow {
            field: "reconnect proof fixed fields",
        })?;
    if let Some(minimum_total) = skip(reader, input, fixed_before_count)? {
        return Ok(Boundary::Incomplete { minimum_total });
    }
    let key_count = match read_u8(reader, input)? {
        ScanStep::Incomplete { minimum_total } => {
            return Ok(Boundary::Incomplete { minimum_total });
        }
        ScanStep::Value(key_count) => key_count,
    };
    let key_bytes = checked_mul(
        usize::from(key_count),
        TELEMETRY_RECORD_LENGTH,
        "reconnect proof telemetry records",
    )?;
    if let Some(minimum_total) = skip(reader, input, key_bytes)? {
        return Ok(Boundary::Incomplete { minimum_total });
    }
    Ok(Boundary::Complete {
        kind: ClientKind::ReconnectProof,
        length: reader.position(),
    })
}

fn inspect_survey_result(
    reader: &mut Reader<'_>,
    input: &[u8],
) -> Result<Boundary<ClientKind>, LoginFrameError> {
    if let Some(minimum_total) = skip(reader, input, 5)? {
        return Ok(Boundary::Incomplete { minimum_total });
    }
    let report_length = match read_u16(reader, input)? {
        ScanStep::Incomplete { minimum_total } => {
            return Ok(Boundary::Incomplete { minimum_total });
        }
        ScanStep::Value(report_length) => report_length,
    };
    let length = checked_add(
        reader.position(),
        usize::from(report_length),
        "survey result report",
    )?;
    Ok(finish_at(input, ClientKind::SurveyResult, length))
}

fn inspect_server_logon_challenge(
    reader: &mut Reader<'_>,
    input: &[u8],
) -> Result<Boundary<ServerKind>, LoginFrameError> {
    let reserved = match read_u8(reader, input)? {
        ScanStep::Incomplete { minimum_total } => {
            return Ok(Boundary::Incomplete { minimum_total });
        }
        ScanStep::Value(reserved) => reserved,
    };
    if reserved != 0 {
        return Err(LoginFrameError::LogonChallenge(
            LogonChallengeError::InvalidReserved { actual: reserved },
        ));
    }
    let result = match read_u8(reader, input)? {
        ScanStep::Incomplete { minimum_total } => {
            return Ok(Boundary::Incomplete { minimum_total });
        }
        ScanStep::Value(result) => result,
    };
    if result != 0 {
        return Ok(Boundary::Complete {
            kind: ServerKind::LogonChallenge,
            length: reader.position(),
        });
    }
    inspect_logon_challenge_success(reader, input)
}

fn inspect_logon_challenge_success(
    reader: &mut Reader<'_>,
    input: &[u8],
) -> Result<Boundary<ServerKind>, LoginFrameError> {
    if let Some(minimum_total) = skip(reader, input, 32)? {
        return Ok(Boundary::Incomplete { minimum_total });
    }
    let generator_length = match read_u8(reader, input)? {
        ScanStep::Incomplete { minimum_total } => {
            return Ok(Boundary::Incomplete { minimum_total });
        }
        ScanStep::Value(generator_length) => usize::from(generator_length),
    };
    let generator_and_prime_length = checked_add(
        generator_length,
        1,
        "logon challenge generator and prime count",
    )?;
    if let Some(minimum_total) = missing_bytes(reader, input, generator_and_prime_length)? {
        return Ok(Boundary::Incomplete { minimum_total });
    }
    reader.take(generator_length)?;
    let prime_length = match read_u8(reader, input)? {
        ScanStep::Incomplete { minimum_total } => {
            return Ok(Boundary::Incomplete { minimum_total });
        }
        ScanStep::Value(prime_length) => usize::from(prime_length),
    };
    let prime_and_suffix_length =
        checked_add(prime_length, 49, "logon challenge prime and fixed suffix")?;
    if let Some(minimum_total) = missing_bytes(reader, input, prime_and_suffix_length)? {
        return Ok(Boundary::Incomplete { minimum_total });
    }
    reader.take(prime_length)?;
    if let Some(minimum_total) = skip(reader, input, 48)? {
        return Ok(Boundary::Incomplete { minimum_total });
    }
    let security_mask = match read_u8(reader, input)? {
        ScanStep::Incomplete { minimum_total } => {
            return Ok(Boundary::Incomplete { minimum_total });
        }
        ScanStep::Value(security_mask) => security_mask,
    };
    inspect_logon_challenge_extensions(reader, input, security_mask, generator_length, prime_length)
}

fn inspect_logon_challenge_extensions(
    reader: &mut Reader<'_>,
    input: &[u8],
    security_mask: u8,
    generator_length: usize,
    prime_length: usize,
) -> Result<Boundary<ServerKind>, LoginFrameError> {
    let mut extension_length = 0usize;
    if security_mask & 0x01 != 0 {
        extension_length = checked_add(extension_length, 20, "PIN extension")?;
        if let Some(minimum_total) = skip(reader, input, 20)? {
            return Ok(Boundary::Incomplete { minimum_total });
        }
    }
    if security_mask & 0x02 != 0 {
        extension_length = checked_add(extension_length, 12, "matrix extension")?;
        if let Some(minimum_total) = skip(reader, input, 3)? {
            return Ok(Boundary::Incomplete { minimum_total });
        }
        let challenge_count = match read_u8(reader, input)? {
            ScanStep::Incomplete { minimum_total } => {
                return Ok(Boundary::Incomplete { minimum_total });
            }
            ScanStep::Value(challenge_count) => challenge_count,
        };
        if challenge_count == 0 {
            return Err(LoginFrameError::LogonChallenge(
                LogonChallengeError::InvalidMatrixChallengeCount {
                    actual: challenge_count,
                },
            ));
        }
        if let Some(minimum_total) = skip(reader, input, 8)? {
            return Ok(Boundary::Incomplete { minimum_total });
        }
    }
    if security_mask & 0x04 != 0 {
        extension_length = checked_add(extension_length, 1, "authenticator extension")?;
        if let Some(minimum_total) = skip(reader, input, 1)? {
            return Ok(Boundary::Incomplete { minimum_total });
        }
    }

    let expected_length = checked_add(
        LOGON_CHALLENGE_SUCCESS_FIXED_LENGTH,
        generator_length,
        "logon challenge success packet",
    )?;
    let expected_length = checked_add(
        expected_length,
        prime_length,
        "logon challenge success packet",
    )?;
    let expected_length = checked_add(
        expected_length,
        extension_length,
        "logon challenge security extensions",
    )?;
    if reader.position() != expected_length {
        return Err(LoginFrameError::LengthOverflow {
            field: "logon challenge inspected boundary",
        });
    }
    Ok(Boundary::Complete {
        kind: ServerKind::LogonChallenge,
        length: expected_length,
    })
}

fn inspect_server_logon_proof(
    reader: &mut Reader<'_>,
    input: &[u8],
) -> Result<Boundary<ServerKind>, LoginFrameError> {
    let result = match read_u8(reader, input)? {
        ScanStep::Incomplete { minimum_total } => {
            return Ok(Boundary::Incomplete { minimum_total });
        }
        ScanStep::Value(result) => result,
    };
    let tail_length = match result {
        0 => 30,
        4 => 2,
        _ => 0,
    };
    if let Some(minimum_total) = skip(reader, input, tail_length)? {
        return Ok(Boundary::Incomplete { minimum_total });
    }
    Ok(Boundary::Complete {
        kind: ServerKind::LogonProof,
        length: reader.position(),
    })
}

fn inspect_server_reconnect_challenge(
    reader: &mut Reader<'_>,
    input: &[u8],
) -> Result<Boundary<ServerKind>, LoginFrameError> {
    let result = match read_u8(reader, input)? {
        ScanStep::Incomplete { minimum_total } => {
            return Ok(Boundary::Incomplete { minimum_total });
        }
        ScanStep::Value(result) => result,
    };
    let tail_length = if result == 0 { 32 } else { 0 };
    if let Some(minimum_total) = skip(reader, input, tail_length)? {
        return Ok(Boundary::Incomplete { minimum_total });
    }
    Ok(Boundary::Complete {
        kind: ServerKind::ReconnectChallenge,
        length: reader.position(),
    })
}

fn inspect_server_reconnect_proof(
    reader: &mut Reader<'_>,
    input: &[u8],
) -> Result<Boundary<ServerKind>, LoginFrameError> {
    let result = match read_u8(reader, input)? {
        ScanStep::Incomplete { minimum_total } => {
            return Ok(Boundary::Incomplete { minimum_total });
        }
        ScanStep::Value(result) => result,
    };
    let tail_length = if result == 0 { 2 } else { 0 };
    if let Some(minimum_total) = skip(reader, input, tail_length)? {
        return Ok(Boundary::Incomplete { minimum_total });
    }
    Ok(Boundary::Complete {
        kind: ServerKind::ReconnectProof,
        length: reader.position(),
    })
}

fn inspect_realm_list_reply(
    reader: &mut Reader<'_>,
    input: &[u8],
) -> Result<Boundary<ServerKind>, LoginFrameError> {
    let body_length = match read_u16(reader, input)? {
        ScanStep::Incomplete { minimum_total } => {
            return Ok(Boundary::Incomplete { minimum_total });
        }
        ScanStep::Value(body_length) => body_length,
    };
    if body_length < REALM_LIST_MINIMUM_BODY_LENGTH {
        return Err(LoginFrameError::Realm(RealmListError::InvalidBodyLength {
            actual: usize::from(body_length),
            minimum: usize::from(REALM_LIST_MINIMUM_BODY_LENGTH),
        }));
    }
    let length = checked_add(
        reader.position(),
        usize::from(body_length),
        "realm-list packet",
    )?;
    if let Some(minimum_total) = skip(reader, input, 4)? {
        return Ok(Boundary::Incomplete { minimum_total });
    }
    let count = match read_u16(reader, input)? {
        ScanStep::Incomplete { minimum_total } => {
            return Ok(Boundary::Incomplete { minimum_total });
        }
        ScanStep::Value(count) => count,
    };
    let record_bytes = usize::from(body_length)
        .checked_sub(usize::from(REALM_LIST_MINIMUM_BODY_LENGTH))
        .ok_or(LoginFrameError::LengthOverflow {
            field: "realm-list record region",
        })?;
    SmsgRealmListReply::validate_count_feasibility(count, record_bytes)
        .map_err(LoginFrameError::Realm)?;
    Ok(finish_at(input, ServerKind::RealmList, length))
}

fn inspect_transfer_initiate(
    reader: &mut Reader<'_>,
    input: &[u8],
) -> Result<Boundary<ServerKind>, LoginFrameError> {
    let filename_length = match read_u8(reader, input)? {
        ScanStep::Incomplete { minimum_total } => {
            return Ok(Boundary::Incomplete { minimum_total });
        }
        ScanStep::Value(filename_length) => usize::from(filename_length),
    };
    if filename_length > 254 {
        return Err(LoginFrameError::Transfer(TransferError::FilenameTooLong {
            actual: filename_length,
            maximum: 254,
        }));
    }
    let length = checked_add(
        TRANSFER_INITIATE_FIXED_LENGTH,
        filename_length,
        "transfer initiation packet",
    )?;
    Ok(finish_at(input, ServerKind::TransferInitiate, length))
}

fn inspect_transfer_data(
    reader: &mut Reader<'_>,
    input: &[u8],
) -> Result<Boundary<ServerKind>, LoginFrameError> {
    let data_length = match read_u16(reader, input)? {
        ScanStep::Incomplete { minimum_total } => {
            return Ok(Boundary::Incomplete { minimum_total });
        }
        ScanStep::Value(data_length) => usize::from(data_length),
    };
    let length = checked_add(3, data_length, "transfer data packet")?;
    Ok(finish_at(input, ServerKind::TransferData, length))
}

fn read_u8(reader: &mut Reader<'_>, input: &[u8]) -> Result<ScanStep<u8>, LoginFrameError> {
    if let Some(minimum_total) = missing_bytes(reader, input, 1)? {
        return Ok(ScanStep::Incomplete { minimum_total });
    }
    Ok(ScanStep::Value(reader.read_u8()?))
}

fn read_u16(reader: &mut Reader<'_>, input: &[u8]) -> Result<ScanStep<u16>, LoginFrameError> {
    if let Some(minimum_total) = missing_bytes(reader, input, 2)? {
        return Ok(ScanStep::Incomplete { minimum_total });
    }
    Ok(ScanStep::Value(reader.read_u16_le()?))
}

fn skip(
    reader: &mut Reader<'_>,
    input: &[u8],
    length: usize,
) -> Result<Option<usize>, LoginFrameError> {
    if let Some(minimum_total) = missing_bytes(reader, input, length)? {
        return Ok(Some(minimum_total));
    }
    reader.take(length)?;
    Ok(None)
}

fn missing_bytes(
    reader: &Reader<'_>,
    input: &[u8],
    length: usize,
) -> Result<Option<usize>, LoginFrameError> {
    let minimum_total = checked_add(reader.position(), length, "login prefix boundary")?;
    if input.len() < minimum_total {
        Ok(Some(minimum_total))
    } else {
        Ok(None)
    }
}

fn finish_at<T>(input: &[u8], kind: T, length: usize) -> Boundary<T> {
    if input.len() < length {
        Boundary::Incomplete {
            minimum_total: length,
        }
    } else {
        Boundary::Complete { kind, length }
    }
}

fn checked_add(left: usize, right: usize, field: &'static str) -> Result<usize, LoginFrameError> {
    left.checked_add(right)
        .ok_or(LoginFrameError::LengthOverflow { field })
}

fn checked_mul(left: usize, right: usize, field: &'static str) -> Result<usize, LoginFrameError> {
    left.checked_mul(right)
        .ok_or(LoginFrameError::LengthOverflow { field })
}

fn bounded_packet(input: &[u8], length: usize) -> Result<&[u8], LoginFrameError> {
    input
        .get(..length)
        .ok_or(LoginFrameError::Read(ReadError::Truncated {
            offset: 0,
            needed: length,
            remaining: input.len(),
        }))
}

fn reject_trailing(input: &[u8], consumed: usize) -> Result<(), LoginFrameError> {
    if consumed == input.len() {
        return Ok(());
    }
    let remaining = input
        .len()
        .checked_sub(consumed)
        .ok_or(LoginFrameError::LengthOverflow {
            field: "exact login packet remainder",
        })?;
    Err(LoginFrameError::Read(ReadError::TrailingBytes {
        offset: consumed,
        remaining,
    }))
}
