use super::types::{AuctionSearchFilters, AuctionSort, copy_wire_bytes, validate_c_string};
use super::{AuctionError, auction_length_overflow};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

const MAX_SORT_CRITERIA: usize = 12;

/// Client-to-server auction search request (`0x0258`).
///
/// Search text is owned raw bytes without its terminating NUL. Filters and sort
/// selectors remain raw wire values; this type does not perform search policy.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgAuctionListItems {
    auctioneer: Guid,
    list_start_item: u32,
    searched_name: Vec<u8>,
    filters: AuctionSearchFilters,
    sorted_auctions: Vec<AuctionSort>,
}

impl CmsgAuctionListItems {
    /// Native world opcode.
    pub const OPCODE: u32 = 0x0258;

    /// Creates a query after checking native sort-count and C-string constraints.
    ///
    /// # Errors
    /// Returns `CountOutOfRange` when more than 12 sort records are supplied,
    /// or `EmbeddedNul` when search text contains a terminator.
    pub fn try_new(
        auctioneer: Guid,
        list_start_item: u32,
        searched_name: Vec<u8>,
        filters: AuctionSearchFilters,
        sorted_auctions: Vec<AuctionSort>,
    ) -> Result<Self, AuctionError> {
        validate_c_string(&searched_name, "searched_name")?;
        if sorted_auctions.len() > MAX_SORT_CRITERIA {
            return Err(AuctionError::CountOutOfRange {
                field: "amount_of_sorted_auctions",
                count: sorted_auctions.len(),
                maximum: MAX_SORT_CRITERIA,
            });
        }
        Ok(Self {
            auctioneer,
            list_start_item,
            searched_name,
            filters,
            sorted_auctions,
        })
    }

    /// Full auctioneer GUID.
    pub const fn auctioneer(&self) -> Guid {
        self.auctioneer
    }

    /// Starting list offset.
    #[must_use]
    pub const fn list_start_item(&self) -> u32 {
        self.list_start_item
    }

    /// Search bytes without the wire NUL.
    #[must_use]
    pub fn searched_name(&self) -> &[u8] {
        &self.searched_name
    }

    /// Raw Wrath search filters.
    pub const fn filters(&self) -> AuctionSearchFilters {
        self.filters
    }

    /// Sort criteria in wire order.
    #[must_use]
    pub fn sorted_auctions(&self) -> &[AuctionSort] {
        &self.sorted_auctions
    }

    /// Decodes one complete search request.
    ///
    /// The sort count is a u8 and native client emits at most 12 entries.
    ///
    /// # Errors
    /// Returns typed read, count-range, or allocation errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, AuctionError> {
        let mut reader = Reader::new(input);
        let auctioneer = Guid::new(reader.read_u64_le()?);
        let list_start_item = reader.read_u32_le()?;
        let searched_name = copy_wire_bytes(reader.c_string()?)?;
        let filters = AuctionSearchFilters {
            minimum_level: reader.read_u8()?,
            maximum_level: reader.read_u8()?,
            auction_slot_id: reader.read_u32_le()?,
            auction_main_category: reader.read_u32_le()?,
            auction_sub_category: reader.read_u32_le()?,
            auction_quality: reader.read_u32_le()?,
            usable: reader.read_u8()?,
            is_full: reader.read_u8()?,
        };
        let count = usize::from(reader.read_u8()?);
        if count > MAX_SORT_CRITERIA {
            return Err(AuctionError::CountOutOfRange {
                field: "amount_of_sorted_auctions",
                count,
                maximum: MAX_SORT_CRITERIA,
            });
        }
        let sort_bytes = count
            .checked_mul(2)
            .ok_or_else(|| auction_length_overflow("sorted_auctions"))?;
        reader.require_remaining(sort_bytes)?;
        let mut sorted_auctions = Vec::new();
        sorted_auctions
            .try_reserve_exact(count)
            .map_err(|source| crate::codec::ReadError::Allocation { source })?;
        for _ in 0..count {
            sorted_auctions.push(AuctionSort {
                column: reader.read_u8()?,
                reversed: reader.read_u8()?,
            });
        }
        reader.finish()?;
        Self::try_new(
            auctioneer,
            list_start_item,
            searched_name,
            filters,
            sorted_auctions,
        )
    }

    /// Returns exact body length, including search-string NUL and sort records.
    ///
    /// # Errors
    /// Returns checked size-arithmetic errors.
    pub fn encoded_body_len(&self) -> Result<usize, AuctionError> {
        let terminated_name_len = self
            .searched_name
            .len()
            .checked_add(1)
            .ok_or_else(|| auction_length_overflow("searched_name"))?;
        let sort_len = self
            .sorted_auctions
            .len()
            .checked_mul(2)
            .ok_or_else(|| auction_length_overflow("sorted_auctions"))?;
        terminated_name_len
            .checked_add(33)
            .and_then(|length| length.checked_add(sort_len))
            .ok_or_else(|| auction_length_overflow("CMSG_AUCTION_LIST_ITEMS body"))
    }

    /// Encodes the complete search request without opcode or frame header.
    ///
    /// # Errors
    /// Returns output allocation or checked-size errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, AuctionError> {
        validate_c_string(&self.searched_name, "searched_name")?;
        if self.sorted_auctions.len() > MAX_SORT_CRITERIA {
            return Err(AuctionError::CountOutOfRange {
                field: "amount_of_sorted_auctions",
                count: self.sorted_auctions.len(),
                maximum: MAX_SORT_CRITERIA,
            });
        }
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.auctioneer.value())?;
        writer.write_u32_le(self.list_start_item)?;
        writer.write_bytes(&self.searched_name)?;
        writer.write_u8(0)?;
        writer.write_u8(self.filters.minimum_level)?;
        writer.write_u8(self.filters.maximum_level)?;
        writer.write_u32_le(self.filters.auction_slot_id)?;
        writer.write_u32_le(self.filters.auction_main_category)?;
        writer.write_u32_le(self.filters.auction_sub_category)?;
        writer.write_u32_le(self.filters.auction_quality)?;
        writer.write_u8(self.filters.usable)?;
        writer.write_u8(self.filters.is_full)?;
        let count = u8::try_from(self.sorted_auctions.len()).map_err(|_| {
            AuctionError::CountOutOfRange {
                field: "amount_of_sorted_auctions",
                count: self.sorted_auctions.len(),
                maximum: MAX_SORT_CRITERIA,
            }
        })?;
        writer.write_u8(count)?;
        for criterion in &self.sorted_auctions {
            writer.write_u8(criterion.column)?;
            writer.write_u8(criterion.reversed)?;
        }
        Ok(writer.finish())
    }
}
