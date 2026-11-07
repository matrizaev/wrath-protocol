//! Account timestamps, requests, compressed updates and acknowledgements.

use super::ClientSettingsError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;
use crate::world::envelope::{ZlibCompressionLevel, compress_zlib_stream, decompress_zlib_stream};

const ACCOUNT_DATA_TIMESTAMP_BITS: u32 = 0x0000_00FF;

/// Raw account-data cache mask.
///
/// All 32 bits are retained. Build-12340 native and `AzerothCore` select timestamp
/// words only from bits 0 through 7; upper bits do not add words.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct AccountDataCacheMask(u32);

impl AccountDataCacheMask {
    /// Preserves every bit of the native u32 mask.
    pub const fn new(raw_bits: u32) -> Self {
        Self(raw_bits)
    }

    /// Returns the complete raw u32 mask.
    #[must_use]
    pub const fn raw_bits(self) -> u32 {
        self.0
    }

    /// Returns number of timestamps selected by native low-eight-bit logic.
    #[must_use]
    pub const fn timestamp_count(self) -> u32 {
        (self.0 & ACCOUNT_DATA_TIMESTAMP_BITS).count_ones()
    }
}

/// Server-to-client cache timestamp mask and selected timestamp words
/// (`SMSG_ACCOUNT_DATA_TIMES`, opcode `0x0209`).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgAccountDataTimes {
    unix_time: u32,
    unknown: u8,
    mask: AccountDataCacheMask,
    timestamps: Vec<u32>,
}

impl SmsgAccountDataTimes {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0209;

    /// Creates a timestamp message, requiring one word for each selected low bit.
    ///
    /// Upper 24 mask bits are retained and do not select timestamp words.
    ///
    /// # Errors
    /// Returns a typed count mismatch if `timestamps` disagrees with the mask.
    pub fn new(
        unix_time: u32,
        unknown: u8,
        mask: AccountDataCacheMask,
        timestamps: Vec<u32>,
    ) -> Result<Self, ClientSettingsError> {
        let expected = usize::try_from(mask.timestamp_count()).map_err(|_| {
            ClientSettingsError::LengthOverflow {
                field: "cache timestamp count",
            }
        })?;
        if timestamps.len() != expected {
            return Err(ClientSettingsError::CacheTimestampCountMismatch {
                mask: mask.raw_bits(),
                expected,
                actual: timestamps.len(),
            });
        }
        Ok(Self {
            unix_time,
            unknown,
            mask,
            timestamps,
        })
    }

    /// Returns the raw Unix-time word.
    #[must_use]
    pub const fn unix_time(&self) -> u32 {
        self.unix_time
    }

    /// Returns the raw unknown octet.
    #[must_use]
    pub const fn unknown(&self) -> u8 {
        self.unknown
    }

    /// Returns the complete mask, including unknown upper bits.
    pub const fn mask(&self) -> AccountDataCacheMask {
        self.mask
    }

    /// Returns selected timestamp words in ascending mask-bit order.
    #[must_use]
    pub fn timestamps(&self) -> &[u32] {
        &self.timestamps
    }

    /// Decodes one complete body; lower eight mask bits select timestamp words.
    ///
    /// # Errors
    /// Returns typed truncation, count-boundary, allocation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ClientSettingsError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, ClientSettingsError> {
        let unix_time = reader.read_u32_le()?;
        let unknown = reader.read_u8()?;
        let mask = AccountDataCacheMask::new(reader.read_u32_le()?);
        let count = usize::try_from(mask.timestamp_count()).map_err(|_| {
            ClientSettingsError::LengthOverflow {
                field: "cache timestamp count",
            }
        })?;
        let timestamp_bytes = count
            .checked_mul(4)
            .ok_or(ClientSettingsError::LengthOverflow {
                field: "cache timestamp byte length",
            })?;
        reader.require_remaining(timestamp_bytes)?;

        let mut timestamps = Vec::new();
        timestamps
            .try_reserve_exact(count)
            .map_err(|source| ClientSettingsError::Allocation {
                field: "account-data timestamps",
                source,
            })?;
        for _ in 0..count {
            timestamps.push(reader.read_u32_le()?);
        }

        Ok(Self {
            unix_time,
            unknown,
            mask,
            timestamps,
        })
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// Returns a checked-size overflow error.
    pub fn encoded_body_len(&self) -> Result<usize, ClientSettingsError> {
        self.timestamps
            .len()
            .checked_mul(4)
            .and_then(|length| length.checked_add(9))
            .ok_or(ClientSettingsError::LengthOverflow {
                field: "SMSG_ACCOUNT_DATA_TIMES body length",
            })
    }

    /// Encodes mask and timestamp words without a frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, ClientSettingsError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.unix_time)?;
        writer.write_u8(self.unknown)?;
        writer.write_u32_le(self.mask.raw_bits())?;
        for timestamp in &self.timestamps {
            writer.write_u32_le(*timestamp)?;
        }
        Ok(writer.finish())
    }
}

/// Client request for one raw account-data type (`CMSG_REQUEST_ACCOUNT_DATA`, `0x020A`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgRequestAccountData {
    data_type: u32,
}

impl CmsgRequestAccountData {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x020A;

    /// Creates a request without validating application account-data membership.
    pub const fn new(data_type: u32) -> Self {
        Self { data_type }
    }

    /// Returns raw account-data type word.
    #[must_use]
    pub const fn data_type(&self) -> u32 {
        self.data_type
    }

    /// Decodes one complete four-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ClientSettingsError> {
        let mut reader = Reader::new(input);
        let value = Self::new(reader.read_u32_le()?);
        reader.finish()?;
        Ok(value)
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-width method cannot fail; result type follows body API convention.
    pub const fn encoded_body_len(&self) -> Result<usize, ClientSettingsError> {
        Ok(4)
    }

    /// Encodes one raw u32 without a frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, ClientSettingsError> {
        let mut writer = Writer::with_capacity(4)?;
        writer.write_u32_le(self.data_type)?;
        Ok(writer.finish())
    }
}

/// Client upload of account data (`CMSG_UPDATE_ACCOUNT_DATA`, opcode `0x020B`).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgUpdateAccountData {
    data_type: u32,
    update_time: u32,
    payload: CompressedAccountData,
}

impl CmsgUpdateAccountData {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x020B;

    /// Creates an upload from expanded account bytes.
    ///
    /// Compression happens once in [`Self::prepare_body`], using its explicit
    /// level. Empty data uses native zero-size form.
    ///
    /// # Errors
    /// Returns checked u32 narrowing or allocation errors.
    pub fn from_data(
        data_type: u32,
        update_time: u32,
        data: &[u8],
    ) -> Result<Self, ClientSettingsError> {
        Ok(Self {
            data_type,
            update_time,
            payload: CompressedAccountData::from_data(data)?,
        })
    }

    /// Returns raw account-data type word.
    #[must_use]
    pub const fn data_type(&self) -> u32 {
        self.data_type
    }

    /// Returns raw update-time word.
    #[must_use]
    pub const fn update_time(&self) -> u32 {
        self.update_time
    }

    /// Returns native declared decompressed size.
    #[must_use]
    pub const fn decompressed_size(&self) -> u32 {
        self.payload.decompressed_size
    }

    /// Borrows expanded account data.
    #[must_use]
    pub fn data(&self) -> &[u8] {
        &self.payload.data
    }

    /// Borrows opaque bytes retained for native zero-size branch.
    #[must_use]
    pub fn opaque_zero_remainder(&self) -> &[u8] {
        &self.payload.opaque_zero_remainder
    }

    /// Decodes one complete body and validates nonempty zlib data and declared size.
    ///
    /// A declared size of zero makes native receiver skip inflation; any remainder
    /// is retained losslessly as opaque bytes. Nonzero output is bounded by
    /// `output_limit` before inflation.
    ///
    /// # Errors
    /// Returns typed read, allocation, envelope, caller-limit or size-mismatch errors.
    pub fn decode_body(input: &[u8], output_limit: usize) -> Result<Self, ClientSettingsError> {
        let mut reader = Reader::new(input);
        let data_type = reader.read_u32_le()?;
        let update_time = reader.read_u32_le()?;
        let payload = CompressedAccountData::decode(&mut reader, output_limit)?;
        reader.finish()?;
        Ok(Self {
            data_type,
            update_time,
            payload,
        })
    }

    /// Compresses data once and prepares the complete body.
    ///
    /// Retain returned bytes for sending and length checks; do not recompress to
    /// estimate output size. A zero-size decoded remainder stays opaque.
    ///
    /// # Errors
    /// Returns zlib, checked-size, or allocation errors. No partial body escapes.
    #[must_use = "handle prepared account-data body"]
    pub fn prepare_body(
        &self,
        level: ZlibCompressionLevel,
    ) -> Result<PreparedAccountDataBody, ClientSettingsError> {
        let payload = self.payload.prepare(level)?;
        let body_length = payload.compressed_data.len().checked_add(12).ok_or(
            ClientSettingsError::LengthOverflow {
                field: "CMSG_UPDATE_ACCOUNT_DATA body length",
            },
        )?;
        let mut writer = Writer::with_capacity(body_length)?;
        writer.write_u32_le(self.data_type)?;
        writer.write_u32_le(self.update_time)?;
        payload.write_body(&mut writer)?;
        Ok(PreparedAccountDataBody {
            bytes: writer.finish(),
        })
    }
}

/// Server account-data response (`SMSG_UPDATE_ACCOUNT_DATA`, opcode `0x020C`).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgUpdateAccountData {
    owner: Guid,
    data_type: u32,
    update_time: u32,
    payload: CompressedAccountData,
}

impl SmsgUpdateAccountData {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x020C;

    /// Creates a response from expanded account bytes.
    ///
    /// Compression happens once in [`Self::prepare_body`], using its explicit
    /// level. Empty data uses native zero-size form.
    ///
    /// # Errors
    /// Returns checked u32 narrowing or allocation errors.
    pub fn from_data(
        owner: Guid,
        data_type: u32,
        update_time: u32,
        data: &[u8],
    ) -> Result<Self, ClientSettingsError> {
        Ok(Self {
            owner,
            data_type,
            update_time,
            payload: CompressedAccountData::from_data(data)?,
        })
    }

    /// Returns full account-data owner GUID.
    pub const fn owner(&self) -> Guid {
        self.owner
    }

    /// Returns raw account-data type word.
    #[must_use]
    pub const fn data_type(&self) -> u32 {
        self.data_type
    }

    /// Returns raw update-time word.
    #[must_use]
    pub const fn update_time(&self) -> u32 {
        self.update_time
    }

    /// Returns native declared decompressed size.
    #[must_use]
    pub const fn decompressed_size(&self) -> u32 {
        self.payload.decompressed_size
    }

    /// Borrows expanded account data.
    #[must_use]
    pub fn data(&self) -> &[u8] {
        &self.payload.data
    }

    /// Borrows opaque bytes retained for native zero-size branch.
    #[must_use]
    pub fn opaque_zero_remainder(&self) -> &[u8] {
        &self.payload.opaque_zero_remainder
    }

    /// Decodes one complete body and validates nonempty zlib data and declared size.
    ///
    /// # Errors
    /// Returns typed read, allocation, envelope, caller-limit or size-mismatch errors.
    pub fn decode_body(input: &[u8], output_limit: usize) -> Result<Self, ClientSettingsError> {
        let mut reader = Reader::new(input);
        let owner = Guid::new(reader.read_u64_le()?);
        let data_type = reader.read_u32_le()?;
        let update_time = reader.read_u32_le()?;
        let payload = CompressedAccountData::decode(&mut reader, output_limit)?;
        reader.finish()?;
        Ok(Self {
            owner,
            data_type,
            update_time,
            payload,
        })
    }

    /// Compresses data once and prepares the complete body.
    ///
    /// Retain returned bytes for sending and length checks; do not recompress to
    /// estimate output size. A zero-size decoded remainder stays opaque.
    ///
    /// # Errors
    /// Returns zlib, checked-size, or allocation errors. No partial body escapes.
    #[must_use = "handle prepared account-data body"]
    pub fn prepare_body(
        &self,
        level: ZlibCompressionLevel,
    ) -> Result<PreparedAccountDataBody, ClientSettingsError> {
        let payload = self.payload.prepare(level)?;
        let body_length = payload.compressed_data.len().checked_add(20).ok_or(
            ClientSettingsError::LengthOverflow {
                field: "SMSG_UPDATE_ACCOUNT_DATA body length",
            },
        )?;
        let mut writer = Writer::with_capacity(body_length)?;
        writer.write_u64_le(self.owner.value())?;
        writer.write_u32_le(self.data_type)?;
        writer.write_u32_le(self.update_time)?;
        payload.write_body(&mut writer)?;
        Ok(PreparedAccountDataBody {
            bytes: writer.finish(),
        })
    }
}

/// Owned, fully encoded account-data body, prepared with one zlib pass.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct PreparedAccountDataBody {
    bytes: Vec<u8>,
}

impl PreparedAccountDataBody {
    /// Borrows complete prepared body bytes.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// Returns the exact prepared body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        self.bytes.len()
    }

    /// Consumes prepared body and returns owned bytes.
    #[must_use]
    pub fn into_bytes(self) -> Vec<u8> {
        self.bytes
    }
}

/// Server acknowledgement of an account-data update (`SMSG_UPDATE_ACCOUNT_DATA_COMPLETE`, `0x0463`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgUpdateAccountDataComplete {
    data_type: u32,
    unknown: u32,
}

impl SmsgUpdateAccountDataComplete {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0463;

    /// Creates an acknowledgement preserving both raw u32 words.
    pub const fn new(data_type: u32, unknown: u32) -> Self {
        Self { data_type, unknown }
    }

    /// Returns raw account-data type word.
    #[must_use]
    pub const fn data_type(&self) -> u32 {
        self.data_type
    }

    /// Returns raw second u32 word.
    #[must_use]
    pub const fn unknown(&self) -> u32 {
        self.unknown
    }

    /// Decodes one complete eight-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ClientSettingsError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, ClientSettingsError> {
        Ok(Self::new(reader.read_u32_le()?, reader.read_u32_le()?))
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-width method cannot fail; result type follows body API convention.
    pub const fn encoded_body_len(&self) -> Result<usize, ClientSettingsError> {
        Ok(8)
    }

    /// Encodes both raw words without a frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, ClientSettingsError> {
        let mut writer = Writer::with_capacity(8)?;
        writer.write_u32_le(self.data_type)?;
        writer.write_u32_le(self.unknown)?;
        Ok(writer.finish())
    }
}

/// Empty client readiness notification (`CMSG_READY_FOR_ACCOUNT_DATA_TIMES`, `0x04FF`).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgReadyForAccountDataTimes;

impl CmsgReadyForAccountDataTimes {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x04FF;

    /// Decodes exactly an empty body.
    ///
    /// # Errors
    /// Returns a trailing-byte error for any body data.
    pub fn decode_body(input: &[u8]) -> Result<Self, ClientSettingsError> {
        let reader = Reader::new(input);
        reader.finish()?;
        Ok(Self)
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This empty fixed-width method cannot fail; result type follows body API convention.
    pub const fn encoded_body_len(&self) -> Result<usize, ClientSettingsError> {
        Ok(0)
    }

    /// Encodes the empty body.
    ///
    /// # Errors
    /// This allocation-free body cannot fail.
    pub fn encode_body(&self) -> Result<Vec<u8>, ClientSettingsError> {
        Ok(Vec::new())
    }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
struct CompressedAccountData {
    decompressed_size: u32,
    data: Vec<u8>,
    opaque_zero_remainder: Vec<u8>,
}

impl CompressedAccountData {
    fn from_data(data: &[u8]) -> Result<Self, ClientSettingsError> {
        let decompressed_size = u32::try_from(data.len())
            .map_err(|_| ClientSettingsError::DecompressedSizeTooLarge { size: data.len() })?;
        Ok(Self {
            decompressed_size,
            data: copy_bytes(data, "account-data expanded bytes")?,
            opaque_zero_remainder: Vec::new(),
        })
    }

    fn decode(reader: &mut Reader<'_>, output_limit: usize) -> Result<Self, ClientSettingsError> {
        let decompressed_size = reader.read_u32_le()?;
        let remaining = reader.remaining()?;
        if decompressed_size == 0 {
            return Ok(Self {
                decompressed_size,
                data: Vec::new(),
                opaque_zero_remainder: reader.take_owned(remaining)?,
            });
        }

        let declared = usize::try_from(decompressed_size).map_err(|_| {
            ClientSettingsError::LengthOverflow {
                field: "account-data decompressed size",
            }
        })?;
        if declared > output_limit {
            return Err(ClientSettingsError::OutputLimitExceeded {
                declared: decompressed_size,
                limit: output_limit,
            });
        }
        let compressed = reader.take(remaining)?;
        let data = decompress_zlib_stream(compressed, declared)?;
        if data.len() != declared {
            return Err(ClientSettingsError::DecompressedSizeMismatch {
                declared: decompressed_size,
                actual: data.len(),
            });
        }
        Ok(Self {
            decompressed_size,
            data,
            opaque_zero_remainder: Vec::new(),
        })
    }

    fn prepare(
        &self,
        level: ZlibCompressionLevel,
    ) -> Result<PreparedCompressedAccountData, ClientSettingsError> {
        let compressed_data = if self.decompressed_size == 0 {
            copy_bytes(
                &self.opaque_zero_remainder,
                "account-data opaque zero-size remainder",
            )?
        } else {
            compress_zlib_stream(&self.data, level)?
        };
        Ok(PreparedCompressedAccountData {
            decompressed_size: self.decompressed_size,
            compressed_data,
        })
    }
}

struct PreparedCompressedAccountData {
    decompressed_size: u32,
    compressed_data: Vec<u8>,
}

impl PreparedCompressedAccountData {
    fn write_body(&self, writer: &mut Writer) -> Result<(), ClientSettingsError> {
        writer.write_u32_le(self.decompressed_size)?;
        writer.write_bytes(&self.compressed_data)?;
        Ok(())
    }
}

fn copy_bytes(input: &[u8], field: &'static str) -> Result<Vec<u8>, ClientSettingsError> {
    let mut output = Vec::new();
    output
        .try_reserve_exact(input.len())
        .map_err(|source| ClientSettingsError::Allocation { field, source })?;
    output.extend_from_slice(input);
    Ok(output)
}
