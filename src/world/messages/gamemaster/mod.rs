//! Game-master ticket request bodies.

use std::collections::TryReserveError;

pub use self::error::GameMasterError;
use crate::codec::reader::Reader;
use crate::types::{F32Bits, Vector3, WireCString};
use crate::world::envelope::{decompress_zlib_stream, validate_inflated_output_limit};

mod error;

/// Client ticket creation request (`CMSG_GMTICKET_CREATE`, opcode `0x0205`).
///
/// Counted timestamps describe the same nonempty prior-chat rows represented
/// by the optional final chat log. When present, the log is one NUL-terminated
/// byte string inside a zlib stream; its declared expanded size includes NUL.
/// `output_limit` is caller resource policy and is enforced during inflation.
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct CmsgGmTicketCreate {
    map_id: u32,
    position: Vector3,
    message: WireCString,
    needs_response_value: u32,
    needs_more_help: bool,
    times: Vec<u32>,
    chat_log: Option<WireCString>,
}

impl CmsgGmTicketCreate {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0205;

    /// Returns the raw map identifier.
    #[must_use]
    pub const fn map_id(&self) -> u32 {
        self.map_id
    }

    /// Returns exact position words in x/y/z order.
    pub const fn position(&self) -> Vector3 {
        self.position
    }

    /// Borrows raw NUL-terminated ticket text bytes, excluding the terminator.
    #[must_use]
    pub fn message(&self) -> &WireCString {
        &self.message
    }

    /// Returns the raw 32-bit response value (native client emits 1 or 17).
    #[must_use]
    pub const fn needs_response_value(&self) -> u32 {
        self.needs_response_value
    }

    /// Returns whether the client requested more help.
    #[must_use]
    pub const fn needs_more_help(&self) -> bool {
        self.needs_more_help
    }

    /// Returns prior ticket timestamps in wire order.
    #[must_use]
    pub fn times(&self) -> &[u32] {
        &self.times
    }

    /// Returns the prior-chat log when timestamp rows are present.
    #[must_use]
    pub fn chat_log(&self) -> Option<&WireCString> {
        self.chat_log.as_ref()
    }

    /// Decodes one complete body, inflating the opaque tail within `output_limit`.
    ///
    /// Timestamp count and expanded-size presence must agree: no timestamps
    /// means zero size/no stream; timestamps require a nonempty chat log. A
    /// present stream expands to exactly one NUL-terminated byte string, with
    /// the declared size including its terminator. Inflation stays within
    /// `output_limit`.
    ///
    /// # Errors
    ///
    /// Returns malformed size/count relationships, truncation, allocation,
    /// invalid boolean/CString, malformed zlib, trailing data, or caller output-limit errors.
    pub fn decode_body(input: &[u8], output_limit: usize) -> Result<Self, GameMasterError> {
        let mut reader = Reader::new(input);
        let map_id = reader.read_u32_le()?;
        let position = Vector3::new([
            F32Bits::from_bits(reader.read_u32_le()?),
            F32Bits::from_bits(reader.read_u32_le()?),
            F32Bits::from_bits(reader.read_u32_le()?),
        ]);
        let message = WireCString::try_from_bytes(reader.c_string()?)?;
        let needs_response_value = reader.read_u32_le()?;
        let needs_more_help = read_bool(&mut reader, "needs_more_help")?;

        let times_count = usize::try_from(reader.read_u32_le()?).map_err(|_| {
            GameMasterError::LengthOverflow {
                field: "ticket timestamp count",
            }
        })?;
        let times_length = times_count
            .checked_mul(4)
            .ok_or(GameMasterError::LengthOverflow {
                field: "ticket timestamp bytes",
            })?;
        let times_bytes = reader.take_with_minimum_remaining(times_length, 4)?;
        let mut times_reader = Reader::new(times_bytes);
        let mut times = Vec::new();
        times
            .try_reserve_exact(times_count)
            .map_err(|source| GameMasterError::Allocation { source })?;
        for _ in 0..times_count {
            times.push(times_reader.read_u32_le()?);
        }
        times_reader.finish()?;

        let declared_expanded_size = reader.read_u32_le()?;
        if times.is_empty() != (declared_expanded_size == 0) {
            return Err(GameMasterError::ChatLogPresenceMismatch {
                timestamp_count: times.len(),
                expanded_size: declared_expanded_size,
            });
        }
        let chat_log = if declared_expanded_size == 0 {
            reader.finish()?;
            None
        } else {
            let compressed = reader.take(reader.remaining()?)?;
            reader.finish()?;
            let declared_length = usize::try_from(declared_expanded_size).map_err(|_| {
                GameMasterError::LengthOverflow {
                    field: "ticket expanded chat-log size",
                }
            })?;
            validate_inflated_output_limit(declared_length, output_limit)?;
            let mut expanded = decompress_zlib_stream(compressed, output_limit)?;
            if expanded.len() != declared_length {
                return Err(GameMasterError::ExpandedSizeMismatch {
                    declared: declared_expanded_size,
                    actual: expanded.len(),
                });
            }
            let chat_length = {
                let mut chat_reader = Reader::new(&expanded);
                let chat_bytes = chat_reader.c_string()?;
                chat_reader.finish()?;
                if chat_bytes.is_empty() {
                    return Err(GameMasterError::EmptyChatLogWithTimestamps {
                        timestamp_count: times.len(),
                    });
                }
                chat_bytes.len()
            };
            expanded.truncate(chat_length);
            Some(WireCString::try_from(expanded)?)
        };

        Ok(Self {
            map_id,
            position,
            message,
            needs_response_value,
            needs_more_help,
            times,
            chat_log,
        })
    }
}

fn read_bool(reader: &mut Reader<'_>, field: &'static str) -> Result<bool, GameMasterError> {
    match reader.read_u8()? {
        0 => Ok(false),
        1 => Ok(true),
        value => Err(GameMasterError::InvalidBoolean { field, value }),
    }
}

impl From<TryReserveError> for GameMasterError {
    fn from(source: TryReserveError) -> Self {
        Self::Allocation { source }
    }
}
