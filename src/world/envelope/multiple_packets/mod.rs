//! Typed `SMSG_MULTIPLE_PACKETS` (`0x04CD`, S→C) body codec.
//!
//! Each ordinary child begins with a little-endian u16 server opcode and ends
//! where its typed payload parser stops. A nested `0x04CD` marker consumes the
//! remaining child stream and starts the next flat sequence; no child length or
//! count is present. The representation stores all payloads in one arena so
//! nested traversal and destruction do not recurse through the Rust call stack.

use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::compression::ZlibCompressionLevel;
use crate::world::envelope::server_payload::{ServerDecodeCursor, ServerWorldPayload};
use crate::world::envelope::{EnvelopeError, ServerDecodeContext, WorldDecodeLimits};
use crate::world::opcode::ServerOpcode;

/// `SMSG_MULTIPLE_PACKETS` (`0x04CD`) as a flat chain of typed server payloads.
///
/// Sequence zero is the root. Each following sequence is the child stream
/// introduced by a terminal nested `0x04CD` opcode in the preceding sequence.
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct SmsgMultiplePackets {
    payloads: Vec<ServerWorldPayload>,
    sequence_ends: Vec<usize>,
}

struct ServerPayloadDecodeContext<'a, 'context> {
    limits: &'a WorldDecodeLimits,
    cursor: &'a mut ServerDecodeCursor<'context>,
}

impl SmsgMultiplePackets {
    /// Native server-to-client opcode.
    pub const OPCODE: u16 = 0x04CD;

    /// Constructs a flat nested sequence chain after validating placement.
    ///
    /// `sequences[0]` is the root. Every additional vector represents the
    /// child sequence following a terminal nested `0x04CD` marker. Empty
    /// sequences are valid; an empty outer vector is not.
    ///
    /// # Errors
    ///
    /// Returns an error for an empty chain, a suffix-consuming child that is
    /// not final, checked length overflow, or fallible arena allocation.
    pub fn try_new(sequences: Vec<Vec<ServerWorldPayload>>) -> Result<Self, EnvelopeError> {
        if sequences.is_empty() {
            return Err(EnvelopeError::EmptyMultiplePacketsChain);
        }

        let mut payload_count = 0_usize;

        for (sequence_index, sequence) in sequences.iter().enumerate() {
            payload_count =
                payload_count
                    .checked_add(sequence.len())
                    .ok_or(EnvelopeError::LengthOverflow {
                        field: "multiple-packets payload count",
                    })?;
            for (message_index, payload) in sequence.iter().enumerate() {
                if let Some(opcode) = payload.suffix_consuming_opcode() {
                    let final_message = message_index.checked_add(1) == Some(sequence.len());
                    let final_sequence = sequence_index.checked_add(1) == Some(sequences.len());
                    if !final_message || !final_sequence {
                        return Err(EnvelopeError::SuffixConsumerNotLast {
                            sequence_index,
                            message_index,
                            opcode,
                        });
                    }
                }
            }
        }

        let mut payloads = Vec::new();
        payloads
            .try_reserve_exact(payload_count)
            .map_err(|source| EnvelopeError::MultiplePacketsPayloadAllocation { source })?;
        let mut sequence_ends = Vec::new();
        sequence_ends
            .try_reserve_exact(sequences.len())
            .map_err(|source| EnvelopeError::MultiplePacketsSequenceAllocation { source })?;

        for sequence in sequences {
            payloads.extend(sequence);
            sequence_ends.push(payloads.len());
        }

        Ok(Self {
            payloads,
            sequence_ends,
        })
    }

    /// Decodes one complete typed `SMSG_MULTIPLE_PACKETS` body.
    ///
    /// A child opcode is always consumed before parsing, so even valid empty
    /// payloads make progress. Unknown, wrong-direction, known-unimplemented,
    /// and not-yet-routed implemented children fail rather than being skipped.
    ///
    /// # Errors
    ///
    /// Returns truncation, resolver or child-codec errors with opcode and
    /// absolute body offset, allocation failures, or checked length errors.
    pub fn decode_body(body: &[u8]) -> Result<Self, EnvelopeError> {
        Self::decode_body_inner(body, None)
    }

    /// Decodes a complete compound body with caller limits and ordered contexts.
    ///
    /// # Errors
    /// Returns the same wire errors as [`Self::decode_body`], plus missing or
    /// unused caller context errors. Context indices are local to this call.
    pub fn decode_body_with_context(
        body: &[u8],
        limits: &WorldDecodeLimits,
        context: &ServerDecodeContext<'_>,
    ) -> Result<Self, EnvelopeError> {
        let mut cursor = ServerDecodeCursor::new(*context);
        let decoder = ServerPayloadDecodeContext {
            limits,
            cursor: &mut cursor,
        };
        let message = Self::decode_body_inner(body, Some(decoder))?;
        cursor
            .finish()
            .map_err(|source| EnvelopeError::ServerPayloadContext {
                source: Box::new(source),
            })?;
        Ok(message)
    }

    pub(crate) fn decode_body_with_cursor(
        body: &[u8],
        limits: &WorldDecodeLimits,
        cursor: &mut ServerDecodeCursor<'_>,
    ) -> Result<Self, EnvelopeError> {
        let decoder = ServerPayloadDecodeContext { limits, cursor };
        Self::decode_body_inner(body, Some(decoder))
    }

    fn decode_body_inner(
        body: &[u8],
        mut decode_context: Option<ServerPayloadDecodeContext<'_, '_>>,
    ) -> Result<Self, EnvelopeError> {
        let mut reader = Reader::new(body);
        let mut payloads = Vec::new();
        let mut sequence_ends = Vec::new();
        sequence_ends
            .try_reserve(1)
            .map_err(|source| EnvelopeError::MultiplePacketsSequenceAllocation { source })?;
        sequence_ends.push(0);

        while reader.remaining()? > 0 {
            let child_offset = reader.position();
            let opcode = ServerOpcode::new(reader.read_u16_le()?);
            if opcode.value() == Self::OPCODE {
                let current_end =
                    sequence_ends
                        .last_mut()
                        .ok_or(EnvelopeError::LengthOverflow {
                            field: "multiple-packets current sequence boundary",
                        })?;
                *current_end = payloads.len();
                sequence_ends.try_reserve(1).map_err(|source| {
                    EnvelopeError::MultiplePacketsSequenceAllocation { source }
                })?;
                sequence_ends.push(payloads.len());
                continue;
            }

            let decoded = match decode_context.as_mut() {
                Some(context) => ServerWorldPayload::decode_from_reader_with_context(
                    opcode,
                    &mut reader,
                    context.limits,
                    context.cursor,
                ),
                None => ServerWorldPayload::decode_from_reader(opcode, &mut reader),
            };
            let payload = decoded.map_err(|source| EnvelopeError::MultiplePacketsChild {
                opcode,
                offset: child_offset,
                source: Box::new(source),
            })?;
            payloads
                .try_reserve(1)
                .map_err(|source| EnvelopeError::MultiplePacketsPayloadAllocation { source })?;
            payloads.push(payload);
            let current_end = sequence_ends
                .last_mut()
                .ok_or(EnvelopeError::LengthOverflow {
                    field: "multiple-packets current sequence boundary",
                })?;
            *current_end = payloads.len();
        }
        reader.finish()?;

        Ok(Self {
            payloads,
            sequence_ends,
        })
    }

    /// Returns the number of root-to-deepest child sequences.
    #[must_use]
    pub fn sequence_count(&self) -> usize {
        self.sequence_ends.len()
    }

    /// Borrows one message sequence by root-to-deepest index.
    #[must_use]
    pub fn sequence(&self, index: usize) -> Option<&[ServerWorldPayload]> {
        let end = *self.sequence_ends.get(index)?;
        let start = if index == 0 {
            0
        } else {
            *self.sequence_ends.get(index.checked_sub(1)?)?
        };
        self.payloads.get(start..end)
    }

    /// Encodes the complete body without frame headers.
    ///
    /// # Errors
    ///
    /// Returns child codec, checked-size, or allocation errors without
    /// exposing partial output.
    #[must_use = "handle world envelope encoding errors"]
    pub fn encode_body(
        &self,
        compression_level: ZlibCompressionLevel,
    ) -> Result<Vec<u8>, EnvelopeError> {
        self.encode_body_with_limit(compression_level, usize::MAX)
    }

    pub(crate) fn encode_body_with_limit(
        &self,
        compression_level: ZlibCompressionLevel,
        maximum: usize,
    ) -> Result<Vec<u8>, EnvelopeError> {
        let mut writer = Writer::with_capacity(0)?;
        let mut body_length = 0_usize;
        for sequence_index in 0..self.sequence_ends.len() {
            let end =
                *self
                    .sequence_ends
                    .get(sequence_index)
                    .ok_or(EnvelopeError::LengthOverflow {
                        field: "multiple-packets encoded sequence end",
                    })?;
            let start =
                if sequence_index == 0 {
                    0
                } else {
                    *self
                        .sequence_ends
                        .get(sequence_index.checked_sub(1).ok_or(
                            EnvelopeError::LengthOverflow {
                                field: "multiple-packets encoded previous sequence index",
                            },
                        )?)
                        .ok_or(EnvelopeError::LengthOverflow {
                            field: "multiple-packets encoded previous sequence end",
                        })?
                };
            let sequence = self
                .payloads
                .get(start..end)
                .ok_or(EnvelopeError::LengthOverflow {
                    field: "multiple-packets encoded sequence range",
                })?;
            for payload in sequence {
                let opcode = payload.opcode();
                let body = payload.encode_body(compression_level).map_err(|source| {
                    EnvelopeError::MultiplePacketsPayloadCodec {
                        opcode,
                        source: Box::new(source),
                    }
                })?;
                let child_length =
                    body.len()
                        .checked_add(2)
                        .ok_or(EnvelopeError::LengthOverflow {
                            field: "multiple-packets child opcode and body length",
                        })?;
                let attempted =
                    body_length
                        .checked_add(child_length)
                        .ok_or(EnvelopeError::LengthOverflow {
                            field: "multiple-packets encoded body length",
                        })?;
                validate_encoded_body_limit(attempted, maximum)?;
                writer.write_u16_le(opcode.value())?;
                writer.write_bytes(&body)?;
                body_length = attempted;
            }
            if sequence_index.checked_add(1) < Some(self.sequence_ends.len()) {
                let attempted =
                    body_length
                        .checked_add(2)
                        .ok_or(EnvelopeError::LengthOverflow {
                            field: "multiple-packets nested marker length",
                        })?;
                validate_encoded_body_limit(attempted, maximum)?;
                writer.write_u16_le(Self::OPCODE)?;
                body_length = attempted;
            }
        }
        Ok(writer.finish())
    }
}

impl ServerWorldPayload {
    fn suffix_consuming_opcode(&self) -> Option<ServerOpcode> {
        if self.has_selected_suffix_boundary() || self.has_unconditional_suffix_boundary() {
            Some(self.opcode())
        } else {
            None
        }
    }

    fn has_selected_suffix_boundary(&self) -> bool {
        match self {
            Self::SmsgAuthResponse(message) => message.uses_remaining_boundary(),
            Self::SmsgChannelNotify(message) => message.uses_remaining_boundary(),
            Self::SmsgSetPlayerDeclinedNamesResult(message) => message.uses_remaining_boundary(),
            _ => false,
        }
    }

    fn has_unconditional_suffix_boundary(&self) -> bool {
        matches!(
            self,
            Self::SmsgTutorialFlags(_)
                | Self::SmsgUpdateAccountData(_)
                | Self::SmsgDispelFailed(_)
                | Self::SmsgContactList(_)
                | Self::SmsgCompressedUpdateObject(_)
                | Self::SmsgCompressedMoves(_)
                | Self::SmsgKickReason(_)
                | Self::SmsgCastFailed(_)
                | Self::SmsgPetCastFailed(_)
                | Self::SmsgSpellCooldown(_)
                | Self::SmsgAuraUpdateAll(_)
                | Self::SmsgRaidTargetUpdate(_)
                | Self::SmsgTradeStatusExtended(_)
                | Self::SmsgWardenData(_)
                | Self::SmsgTransferPending(_)
                | Self::SmsgRaidReadyCheckConfirm(_)
        )
    }
}

fn validate_encoded_body_limit(attempted: usize, maximum: usize) -> Result<(), EnvelopeError> {
    if attempted > maximum {
        return Err(EnvelopeError::EncodedBodyLimitExceeded { attempted, maximum });
    }
    Ok(())
}
