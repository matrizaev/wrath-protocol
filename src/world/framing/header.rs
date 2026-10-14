use super::error::FrameError;
use super::{
    CLIENT_HEADER_LENGTH, CLIENT_OPCODE_LENGTH, SERVER_EXTENDED_HEADER_LENGTH,
    SERVER_OPCODE_LENGTH, SERVER_SMALL_HEADER_LENGTH,
};
use crate::codec::reader::Reader;
use crate::world::opcode::{ClientOpcode, ServerOpcode};

/// Parsed client-to-server frame header, excluding its payload.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[must_use]
pub struct ClientFrameHeader {
    opcode: ClientOpcode,
    body_len: usize,
    wire_len: usize,
}

impl ClientFrameHeader {
    /// Returns the raw little-endian `u32` client opcode.
    pub const fn opcode(self) -> ClientOpcode {
        self.opcode
    }

    /// Returns the payload length declared by the header.
    #[must_use]
    pub const fn body_len(self) -> usize {
        self.body_len
    }

    /// Returns the fixed six-byte client header length.
    #[must_use]
    pub const fn header_len(self) -> usize {
        CLIENT_HEADER_LENGTH
    }

    /// Returns total frame length including header and payload.
    #[must_use]
    pub const fn wire_len(self) -> usize {
        self.wire_len
    }
}

/// Parsed server-to-client frame header, excluding its payload.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[must_use]
pub struct ServerFrameHeader {
    opcode: ServerOpcode,
    body_len: usize,
    header_len: usize,
    wire_len: usize,
}

impl ServerFrameHeader {
    /// Returns the raw little-endian `u16` server opcode.
    pub const fn opcode(self) -> ServerOpcode {
        self.opcode
    }

    /// Returns the payload length declared by the header.
    #[must_use]
    pub const fn body_len(self) -> usize {
        self.body_len
    }

    /// Returns the observed four- or five-byte header length.
    #[must_use]
    pub const fn header_len(self) -> usize {
        self.header_len
    }

    /// Returns total frame length including header and payload.
    #[must_use]
    pub const fn wire_len(self) -> usize {
        self.wire_len
    }
}

pub(super) fn parse_client_header(input: &[u8]) -> Result<ClientFrameHeader, FrameError> {
    if input.len() < CLIENT_HEADER_LENGTH {
        return Err(FrameError::Incomplete {
            minimum_total: CLIENT_HEADER_LENGTH,
            available: input.len(),
        });
    }
    if input.len() > CLIENT_HEADER_LENGTH {
        return Err(FrameError::TrailingBytes {
            offset: CLIENT_HEADER_LENGTH,
            remaining: input.len().checked_sub(CLIENT_HEADER_LENGTH).ok_or(
                FrameError::LengthOverflow {
                    field: "client header trailing length",
                },
            )?,
        });
    }

    let mut reader = Reader::new(input);
    let size = u16::from_be_bytes(reader.read_array::<2>()?);
    if size < CLIENT_OPCODE_LENGTH {
        return Err(FrameError::ClientSizeUnderflow { size });
    }
    let opcode = ClientOpcode::new(reader.read_u32_le()?);
    reader.finish()?;

    let body_len = usize::from(
        size.checked_sub(CLIENT_OPCODE_LENGTH)
            .ok_or(FrameError::ClientSizeUnderflow { size })?,
    );
    let wire_len =
        CLIENT_HEADER_LENGTH
            .checked_add(body_len)
            .ok_or(FrameError::LengthOverflow {
                field: "client decoded wire length",
            })?;
    Ok(ClientFrameHeader {
        opcode,
        body_len,
        wire_len,
    })
}

pub(super) fn parse_server_header(input: &[u8]) -> Result<ServerFrameHeader, FrameError> {
    let first = input.first().copied().ok_or(FrameError::Incomplete {
        minimum_total: 2,
        available: input.len(),
    })?;
    let extended = first & 0x80 != 0;
    let header_len = if extended {
        SERVER_EXTENDED_HEADER_LENGTH
    } else {
        SERVER_SMALL_HEADER_LENGTH
    };
    if input.len() < header_len {
        return Err(FrameError::Incomplete {
            minimum_total: header_len,
            available: input.len(),
        });
    }
    if input.len() > header_len {
        return Err(FrameError::TrailingBytes {
            offset: header_len,
            remaining: input
                .len()
                .checked_sub(header_len)
                .ok_or(FrameError::LengthOverflow {
                    field: "server header trailing length",
                })?,
        });
    }

    let mut reader = Reader::new(input);
    let size = if extended {
        let [first_size, second_size, third_size] = reader.read_array::<3>()?;
        u32::from_be_bytes([0, first_size & 0x7F, second_size, third_size])
    } else {
        u32::from(u16::from_be_bytes(reader.read_array::<2>()?))
    };
    if size < SERVER_OPCODE_LENGTH {
        return Err(FrameError::ServerSizeUnderflow { size });
    }
    let opcode = ServerOpcode::new(reader.read_u16_le()?);
    reader.finish()?;

    let body_len = usize::try_from(
        size.checked_sub(SERVER_OPCODE_LENGTH)
            .ok_or(FrameError::ServerSizeUnderflow { size })?,
    )
    .map_err(|_| FrameError::LengthOverflow {
        field: "server decoded body length",
    })?;
    let wire_len = header_len
        .checked_add(body_len)
        .ok_or(FrameError::LengthOverflow {
            field: "server decoded wire length",
        })?;
    Ok(ServerFrameHeader {
        opcode,
        body_len,
        header_len,
        wire_len,
    })
}
