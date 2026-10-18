//! Client survey-result packet with an explicitly counted binary report.
//!
//! Wire message: `CMD_SURVEY_RESULT` (C→S, opcode `0x04`).

use std::collections::TryReserveError;
use std::fmt;

pub use self::error::SurveyResultError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

mod error;

const SURVEY_RESULT_OPCODE: u8 = 0x04;
const SURVEY_RESULT_HEADER_LENGTH: usize = 8;

/// Client survey result packet, including opcode `0x04`.
///
/// The report is an opaque binary region explicitly counted by a u16. Its
/// contents and generation remain caller-owned.
#[derive(Clone, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgSurveyResult {
    survey_id: u32,
    error: u8,
    report: Vec<u8>,
    report_length: u16,
    encoded_packet_len: usize,
}

impl CmsgSurveyResult {
    /// Constructs a counted binary report without inspecting its contents.
    ///
    /// # Errors
    ///
    /// Returns [`SurveyResultError::ReportTooLong`] above 65535 bytes or
    /// [`SurveyResultError::LengthOverflow`] if packet-size arithmetic fails.
    pub fn try_new(survey_id: u32, error: u8, report: Vec<u8>) -> Result<Self, SurveyResultError> {
        let report_length =
            u16::try_from(report.len()).map_err(|_| SurveyResultError::ReportTooLong {
                actual: report.len(),
                maximum: usize::from(u16::MAX),
            })?;
        let encoded_packet_len = SURVEY_RESULT_HEADER_LENGTH
            .checked_add(report.len())
            .ok_or(SurveyResultError::LengthOverflow { field: "report" })?;
        Ok(Self {
            survey_id,
            error,
            report,
            report_length,
            encoded_packet_len,
        })
    }

    /// Decodes exactly one complete client survey-result packet.
    ///
    /// Layout: opcode `04`, survey ID u32LE, raw error u8, report length u16LE,
    /// and exactly that many binary report bytes. Error values do not select
    /// different layouts.
    ///
    /// # Errors
    ///
    /// Returns typed errors for truncation, trailing bytes, wrong opcode,
    /// allocation failure, or checked size arithmetic failure.
    pub fn decode_packet(input: &[u8]) -> Result<Self, SurveyResultError> {
        let mut packet = Reader::new(input);
        let opcode = packet.read_u8()?;
        if opcode != SURVEY_RESULT_OPCODE {
            return Err(SurveyResultError::UnexpectedOpcode { actual: opcode });
        }
        let survey_id = packet.read_u32_le()?;
        let error = packet.read_u8()?;
        let report_length = usize::from(packet.read_u16_le()?);
        let report_bytes = packet.take(report_length)?;
        packet.finish()?;

        let mut report = Vec::new();
        report
            .try_reserve_exact(report_bytes.len())
            .map_err(|source: TryReserveError| SurveyResultError::Allocation { source })?;
        report.extend_from_slice(report_bytes);
        Self::try_new(survey_id, error, report)
    }

    /// Encodes this validated survey result as a complete packet.
    ///
    /// Exact output capacity is reserved before writing. A failure returns no
    /// partial buffer to callers.
    ///
    /// # Errors
    ///
    /// Returns typed errors if output reservation or checked writing fails.
    pub fn encode_packet(&self) -> Result<Vec<u8>, SurveyResultError> {
        let mut output = Writer::with_capacity(self.encoded_packet_len)?;
        output.write_u8(SURVEY_RESULT_OPCODE)?;
        output.write_u32_le(self.survey_id)?;
        output.write_u8(self.error)?;
        output.write_u16_le(self.report_length)?;
        output.write_bytes(&self.report)?;
        Ok(output.finish())
    }

    /// Returns survey identifier.
    #[must_use]
    pub const fn survey_id(&self) -> u32 {
        self.survey_id
    }

    /// Returns raw error octet; it does not select another packet shape.
    #[must_use]
    pub const fn error(&self) -> u8 {
        self.error
    }

    /// Returns exact binary report bytes.
    #[must_use]
    pub fn report(&self) -> &[u8] {
        &self.report
    }

    /// Returns checked report byte count.
    #[must_use]
    pub const fn report_length(&self) -> u16 {
        self.report_length
    }

    /// Returns exact complete packet length, including opcode.
    #[must_use]
    pub const fn encoded_packet_len(&self) -> usize {
        self.encoded_packet_len
    }
}

impl fmt::Debug for CmsgSurveyResult {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("CmsgSurveyResult")
            .field("survey_id", &self.survey_id)
            .field("error", &self.error)
            .field("report_length", &self.report_length)
            .finish_non_exhaustive()
    }
}
