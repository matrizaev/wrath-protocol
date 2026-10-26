use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{F32Bits, Vector3, WireCString};
use crate::world::envelope::{
    ZlibCompressionLevel, compress_zlib_stream, decompress_zlib_stream,
    validate_inflated_output_limit,
};
use crate::world::messages::gamemaster::GameMasterError;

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

    /// Creates a ticket request with timestamp/chat-log presence validated.
    ///
    /// The response word and position words remain raw. `needs_more_help` is
    /// encoded canonically as zero or one. Chat data, when present, must be a
    /// nonempty `CString` paired with at least one timestamp.
    ///
    /// # Errors
    ///
    /// Returns [`GameMasterError::ChatLogPresenceMismatch`] for inconsistent
    /// timestamps and chat-log presence, or a checked length error when a
    /// count/declared size cannot fit its wire field.
    pub fn try_new(
        map_id: u32,
        position: Vector3,
        message: WireCString,
        needs_response_value: u32,
        needs_more_help: bool,
        times: Vec<u32>,
        chat_log: Option<WireCString>,
    ) -> Result<Self, GameMasterError> {
        let expanded_size = chat_log
            .as_ref()
            .map(WireCString::encoded_nul_len)
            .transpose()?;
        let _times_count =
            u32::try_from(times.len()).map_err(|_| GameMasterError::LengthOverflow {
                field: "ticket timestamp count u32",
            })?;
        let expanded_size_u32 = expanded_size.map(u32::try_from).transpose().map_err(|_| {
            GameMasterError::LengthOverflow {
                field: "ticket expanded chat-log size u32",
            }
        })?;
        if times.is_empty() != chat_log.is_none()
            || chat_log
                .as_ref()
                .is_some_and(|chat| chat.as_bytes().is_empty())
        {
            return Err(GameMasterError::ChatLogPresenceMismatch {
                timestamp_count: times.len(),
                expanded_size: expanded_size_u32.unwrap_or(0),
            });
        }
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
    /// `output_limit`. Any nonzero `needs_more_help` octet decodes as true;
    /// encoding emits canonical zero/one values.
    ///
    /// # Errors
    ///
    /// Returns malformed size/count relationships, truncation, allocation,
    /// invalid `CString`, malformed zlib, trailing data, or caller output-limit errors.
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
        let needs_more_help = reader.read_u8()? != 0;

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
        let times = times_reader.read_u32_vec(times_count, 0)?;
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

    /// Compresses the chat log once and prepares this complete body.
    ///
    /// Retain returned bytes for sending and exact length observation; this
    /// method never exposes partial output.
    ///
    /// # Errors
    ///
    /// Returns checked size, compression, or allocation failures.
    #[must_use = "handle prepared ticket-create body"]
    pub fn prepare_body(
        &self,
        level: ZlibCompressionLevel,
    ) -> Result<PreparedGmTicketCreateBody, GameMasterError> {
        let message_length = self.message.encoded_nul_len()?;
        let timestamps_length =
            self.times
                .len()
                .checked_mul(4)
                .ok_or(GameMasterError::LengthOverflow {
                    field: "ticket timestamp bytes",
                })?;
        let timestamp_count =
            u32::try_from(self.times.len()).map_err(|_| GameMasterError::LengthOverflow {
                field: "ticket timestamp count u32",
            })?;
        let (expanded_size, compressed) = match &self.chat_log {
            Some(chat_log) => {
                let expanded_size = chat_log.encoded_nul_len()?;
                let expanded_size_u32 =
                    u32::try_from(expanded_size).map_err(|_| GameMasterError::LengthOverflow {
                        field: "ticket expanded chat-log size u32",
                    })?;
                let mut expanded_writer = Writer::with_capacity(expanded_size)?;
                expanded_writer.write_bytes(chat_log.as_bytes())?;
                expanded_writer.write_u8(0)?;
                let compressed = compress_zlib_stream(&expanded_writer.finish(), level)?;
                (expanded_size_u32, compressed)
            }
            None => (0, Vec::new()),
        };
        let body_length = 4_usize
            .checked_add(12)
            .and_then(|length| length.checked_add(message_length))
            .and_then(|length| length.checked_add(4))
            .and_then(|length| length.checked_add(1))
            .and_then(|length| length.checked_add(4))
            .and_then(|length| length.checked_add(timestamps_length))
            .and_then(|length| length.checked_add(4))
            .and_then(|length| length.checked_add(compressed.len()))
            .ok_or(GameMasterError::LengthOverflow {
                field: "ticket-create body length",
            })?;
        let mut writer = Writer::with_capacity(body_length)?;
        writer.write_u32_le(self.map_id)?;
        for component in self.position.components() {
            writer.write_u32_le(component.bits())?;
        }
        writer.write_bytes(self.message.as_bytes())?;
        writer.write_u8(0)?;
        writer.write_u32_le(self.needs_response_value)?;
        writer.write_u8(u8::from(self.needs_more_help))?;
        writer.write_u32_le(timestamp_count)?;
        for timestamp in &self.times {
            writer.write_u32_le(*timestamp)?;
        }
        writer.write_u32_le(expanded_size)?;
        writer.write_bytes(&compressed)?;
        Ok(PreparedGmTicketCreateBody {
            bytes: writer.finish(),
        })
    }
}

/// Complete ticket-create body prepared with one zlib compression pass.
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct PreparedGmTicketCreateBody {
    bytes: Vec<u8>,
}

impl PreparedGmTicketCreateBody {
    /// Borrows complete prepared body bytes.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// Returns exact prepared body length without recompression.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        self.bytes.len()
    }

    /// Consumes prepared body and returns its bytes.
    #[must_use]
    pub fn into_bytes(self) -> Vec<u8> {
        self.bytes
    }
}
