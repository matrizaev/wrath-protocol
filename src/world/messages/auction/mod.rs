use std::convert::TryFrom;

pub use self::command::{AuctionCommandResult, SmsgAuctionCommandResult};
pub use self::error::AuctionError;
pub use self::hello::{CmsgAuctionHello, SmsgAuctionHello};
pub use self::lists::{
    SmsgAuctionBidderListResult, SmsgAuctionListResult, SmsgAuctionOwnerListResult,
};
pub use self::notifications::{
    SmsgAuctionBidderNotification, SmsgAuctionOwnerNotification, SmsgAuctionRemovedNotification,
};
pub use self::pending_sales::{PendingAuctionSale, SmsgAuctionListPendingSales};
pub use self::requests::{
    CmsgAuctionListBidderItems, CmsgAuctionListOwnerItems, CmsgAuctionListPendingSales,
    CmsgAuctionPlaceBid,
};
pub use self::search::CmsgAuctionListItems;
pub use self::types::{
    AUCTION_ENTRY_WIRE_SIZE, AuctionEnchantment, AuctionEntry, AuctionSearchFilters, AuctionSort,
};

mod command;
mod error;
mod hello;
mod lists;
mod notifications;
mod pending_sales;
mod requests;
mod search;
mod types;

fn auction_count_u32(field: &'static str, count: usize) -> Result<u32, AuctionError> {
    u32::try_from(count).map_err(|_| AuctionError::CountOverflow { field, count })
}

fn auction_length_overflow(field: &'static str) -> AuctionError {
    AuctionError::LengthOverflow { field }
}
