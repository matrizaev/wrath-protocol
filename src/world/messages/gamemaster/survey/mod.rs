//! `CMSG_GMSURVEY_SUBMIT` (C→S, opcode `0x032A`).

use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::WireCString;
use crate::world::messages::gamemaster::GameMasterError;

const MAX_SURVEY_ANSWERS: usize = 10;

/// One non-sentinel survey question answer.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SurveyAnswer {
    question_id: u32,
    answer: u8,
    comment: WireCString,
}

impl SurveyAnswer {
    /// Constructs an answer with a nonzero question ID.
    ///
    /// Question ID zero is reserved as the survey stream sentinel.
    ///
    /// # Errors
    /// Returns [`GameMasterError::ZeroSurveyQuestionId`] for ID zero.
    pub fn try_new(
        question_id: u32,
        answer: u8,
        comment: WireCString,
    ) -> Result<Self, GameMasterError> {
        if question_id == 0 {
            return Err(GameMasterError::ZeroSurveyQuestionId);
        }
        Ok(Self {
            question_id,
            answer,
            comment,
        })
    }

    /// Returns the raw nonzero question ID.
    #[must_use]
    pub const fn question_id(&self) -> u32 {
        self.question_id
    }

    /// Returns the raw answer octet.
    #[must_use]
    pub const fn answer(&self) -> u8 {
        self.answer
    }

    /// Borrows raw answer-comment bytes.
    #[must_use]
    pub const fn comment(&self) -> &WireCString {
        &self.comment
    }
}

/// Survey submission with a zero-ID sentinel for fewer than ten answers.
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct CmsgGmSurveySubmit {
    survey_id: u32,
    answers: Vec<SurveyAnswer>,
    survey_comment: WireCString,
}

impl CmsgGmSurveySubmit {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x032A;

    /// Constructs a survey submission and enforces native answer capacity.
    ///
    /// # Errors
    /// Returns [`GameMasterError::TooManySurveyAnswers`] above ten answers.
    pub fn try_new(
        survey_id: u32,
        answers: Vec<SurveyAnswer>,
        survey_comment: WireCString,
    ) -> Result<Self, GameMasterError> {
        if answers.len() > MAX_SURVEY_ANSWERS {
            return Err(GameMasterError::TooManySurveyAnswers {
                count: answers.len(),
                maximum: MAX_SURVEY_ANSWERS,
            });
        }
        Ok(Self {
            survey_id,
            answers,
            survey_comment,
        })
    }

    /// Returns the raw survey ID.
    #[must_use]
    pub const fn survey_id(&self) -> u32 {
        self.survey_id
    }

    /// Borrows answer records in wire order.
    #[must_use]
    pub fn answers(&self) -> &[SurveyAnswer] {
        &self.answers
    }

    /// Borrows the final raw survey comment.
    #[must_use]
    pub const fn survey_comment(&self) -> &WireCString {
        &self.survey_comment
    }

    /// Decodes the bounded sentinel-terminated answer stream and final comment.
    ///
    /// Fewer than ten answers require a zero u32 sentinel; exactly ten answers
    /// end the stream without a sentinel. The final comment always follows.
    ///
    /// # Errors
    /// Returns truncation, allocation, string, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GameMasterError> {
        let mut reader = Reader::new(input);
        let survey_id = reader.read_u32_le()?;
        let mut answers = Vec::new();
        for _ in 0..MAX_SURVEY_ANSWERS {
            let question_id = reader.read_u32_le()?;
            if question_id == 0 {
                break;
            }
            reader.require_remaining(2)?;
            answers
                .try_reserve(1)
                .map_err(|source| GameMasterError::Allocation {
                    field: "survey answers",
                    source,
                })?;
            let answer = reader.read_u8()?;
            let comment = WireCString::try_from_bytes(reader.c_string()?)?;
            answers.push(SurveyAnswer {
                question_id,
                answer,
                comment,
            });
        }
        let survey_comment = WireCString::try_from_bytes(reader.c_string()?)?;
        reader.finish()?;
        Self::try_new(survey_id, answers, survey_comment)
    }

    /// Returns checked complete-body length, including sentinel when needed.
    ///
    /// # Errors
    /// Returns checked arithmetic or string-size errors.
    pub fn encoded_body_len(&self) -> Result<usize, GameMasterError> {
        let mut length = 4_usize;
        for answer in &self.answers {
            length = checked_add(length, 5, "survey answer header")?;
            length = checked_add(
                length,
                answer.comment.encoded_nul_len()?,
                "survey answer comment",
            )?;
        }
        if self.answers.len() < MAX_SURVEY_ANSWERS {
            length = checked_add(length, 4, "survey answer sentinel")?;
        }
        checked_add(
            length,
            self.survey_comment.encoded_nul_len()?,
            "survey final comment",
        )
    }

    /// Encodes the bounded answer stream and final comment.
    ///
    /// # Errors
    /// Returns checked-size, allocation, or writer failure without exposing
    /// partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, GameMasterError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.survey_id)?;
        for answer in &self.answers {
            writer.write_u32_le(answer.question_id)?;
            writer.write_u8(answer.answer)?;
            answer.comment.write_terminated(&mut writer)?;
        }
        if self.answers.len() < MAX_SURVEY_ANSWERS {
            writer.write_u32_le(0)?;
        }
        self.survey_comment.write_terminated(&mut writer)?;
        Ok(writer.finish())
    }
}

fn checked_add(
    current: usize,
    amount: usize,
    field: &'static str,
) -> Result<usize, GameMasterError> {
    current
        .checked_add(amount)
        .ok_or(GameMasterError::LengthOverflow { field })
}
