use super::types::{copy_wire_bytes, validate_c_string};
use super::{AuctionError, auction_count_u32, auction_length_overflow};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::F32Bits;

const PENDING_SALE_MINIMUM_WIRE_SIZE: usize = 14;
const PENDING_SALE_C_STRING_WIRE_LIMIT: usize = 256;
const PENDING_SALE_C_STRING_CONTENT_LIMIT: usize = PENDING_SALE_C_STRING_WIRE_LIMIT - 1;

fn validate_pending_sale_string(bytes: &[u8], field: &'static str) -> Result<(), AuctionError> {
    validate_c_string(bytes, field)?;
    if bytes.len() > PENDING_SALE_C_STRING_CONTENT_LIMIT {
        return Err(AuctionError::StringTooLong {
            field,
            length: bytes.len(),
            maximum: PENDING_SALE_C_STRING_CONTENT_LIMIT,
        });
    }
    Ok(())
}

fn read_pending_sale_string(
    reader: &mut Reader<'_>,
    field: &'static str,
) -> Result<Vec<u8>, AuctionError> {
    if reader.remaining()? >= PENDING_SALE_C_STRING_WIRE_LIMIT
        && !reader.peek(PENDING_SALE_C_STRING_WIRE_LIMIT)?.contains(&0)
    {
        return Err(AuctionError::StringTooLong {
            field,
            length: PENDING_SALE_C_STRING_WIRE_LIMIT,
            maximum: PENDING_SALE_C_STRING_CONTENT_LIMIT,
        });
    }
    copy_wire_bytes(reader.c_string_with_wire_limit(PENDING_SALE_C_STRING_WIRE_LIMIT)?)
}

/// One pending-sale record, including its two native C strings and fixed tail.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct PendingAuctionSale {
    item_data: Vec<u8>,
    bid_data: Vec<u8>,
    unknown1: u32,
    unknown2: u32,
    time_left_bits: F32Bits,
}

impl PendingAuctionSale {
    /// Creates a sale record after checking both native C-string buffers.
    ///
    /// Each string allows at most 255 content bytes; native client supplies a
    /// 256-byte destination including NUL terminator.
    ///
    /// # Errors
    /// Returns `EmbeddedNul` or `StringTooLong` when either string is invalid.
    pub fn try_new(
        item_data: Vec<u8>,
        bid_data: Vec<u8>,
        unknown1: u32,
        unknown2: u32,
        time_left_bits: F32Bits,
    ) -> Result<Self, AuctionError> {
        validate_pending_sale_string(&item_data, "pending_sale.item_data")?;
        validate_pending_sale_string(&bid_data, "pending_sale.bid_data")?;
        Ok(Self {
            item_data,
            bid_data,
            unknown1,
            unknown2,
            time_left_bits,
        })
    }

    /// First native C string, raw bytes without NUL.
    #[must_use]
    pub fn item_data(&self) -> &[u8] {
        &self.item_data
    }

    /// Second native C string, raw bytes without NUL.
    #[must_use]
    pub fn bid_data(&self) -> &[u8] {
        &self.bid_data
    }

    /// First trailing raw u32.
    #[must_use]
    pub const fn unknown1(&self) -> u32 {
        self.unknown1
    }

    /// Second trailing raw u32.
    #[must_use]
    pub const fn unknown2(&self) -> u32 {
        self.unknown2
    }

    /// Exact IEEE-754 f32 bits of the trailing time field.
    pub const fn time_left_bits(&self) -> F32Bits {
        self.time_left_bits
    }

    fn encoded_wire_len(&self) -> Result<usize, AuctionError> {
        let item_len = self
            .item_data
            .len()
            .checked_add(1)
            .ok_or_else(|| auction_length_overflow("pending_sale.item_data"))?;
        let bid_len = self
            .bid_data
            .len()
            .checked_add(1)
            .ok_or_else(|| auction_length_overflow("pending_sale.bid_data"))?;
        item_len
            .checked_add(bid_len)
            .and_then(|length| length.checked_add(12))
            .ok_or_else(|| auction_length_overflow("pending sale record"))
    }

    fn read(reader: &mut Reader<'_>) -> Result<Self, AuctionError> {
        let item_data = read_pending_sale_string(reader, "pending_sale.item_data")?;
        let bid_data = read_pending_sale_string(reader, "pending_sale.bid_data")?;
        Self::try_new(
            item_data,
            bid_data,
            reader.read_u32_le()?,
            reader.read_u32_le()?,
            F32Bits::from_bits(reader.read_u32_le()?),
        )
    }

    fn write(&self, writer: &mut Writer) -> Result<(), AuctionError> {
        writer.write_bytes(&self.item_data)?;
        writer.write_u8(0)?;
        writer.write_bytes(&self.bid_data)?;
        writer.write_u8(0)?;
        writer.write_u32_le(self.unknown1)?;
        writer.write_u32_le(self.unknown2)?;
        writer.write_u32_le(self.time_left_bits.bits())?;
        Ok(())
    }
}

/// Server-to-client pending-sales response (`0x0490`).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgAuctionListPendingSales {
    /// Pending-sale records in native wire order.
    pub pending_sales: Vec<PendingAuctionSale>,
}

impl SmsgAuctionListPendingSales {
    /// Native world opcode.
    pub const OPCODE: u16 = 0x0490;

    /// Decodes one complete response, proving minimum record space before allocation.
    ///
    /// Each counted record has at least two NUL bytes and a 12-byte numeric tail.
    /// Each native 256-byte string buffer includes its NUL, limiting content to
    /// 255 bytes. Count feasibility is checked before reserve or iteration.
    ///
    /// # Errors
    /// Returns typed truncation, missing-terminator, overlong-string, trailing-byte,
    /// count, arithmetic, or allocation errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, AuctionError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, AuctionError> {
        let wire_count = reader.read_u32_le()?;
        let count = usize::try_from(wire_count).map_err(|_| AuctionError::LengthOverflow {
            field: "pending_sales count conversion",
        })?;
        let minimum_bytes = count
            .checked_mul(PENDING_SALE_MINIMUM_WIRE_SIZE)
            .ok_or_else(|| auction_length_overflow("pending_sales minimum body"))?;
        reader.require_remaining(minimum_bytes)?;
        let mut pending_sales = Vec::new();
        pending_sales
            .try_reserve_exact(count)
            .map_err(|source| crate::codec::ReadError::Allocation { source })?;
        for _ in 0..count {
            pending_sales.push(PendingAuctionSale::read(reader)?);
        }
        Ok(Self { pending_sales })
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// Returns count-width or checked-size errors.
    pub fn encoded_body_len(&self) -> Result<usize, AuctionError> {
        auction_count_u32("pending_sales", self.pending_sales.len())?;
        let mut length = 4_usize;
        for sale in &self.pending_sales {
            length = length
                .checked_add(sale.encoded_wire_len()?)
                .ok_or_else(|| auction_length_overflow("pending-sales body"))?;
        }
        Ok(length)
    }

    /// Encodes count and records without opcode or frame header.
    ///
    /// # Errors
    /// Returns count-width, output allocation, or checked-size errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, AuctionError> {
        let count = auction_count_u32("pending_sales", self.pending_sales.len())?;
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(count)?;
        for sale in &self.pending_sales {
            sale.write(&mut writer)?;
        }
        Ok(writer.finish())
    }
}
