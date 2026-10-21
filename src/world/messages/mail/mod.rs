pub use self::create_text_item::CmsgMailCreateTextItem;
pub use self::delete::CmsgMailDelete;
pub use self::error::MailError;
pub use self::get_list::CmsgGetMailList;
pub use self::list_result::SmsgMailListResult;
pub use self::mark_as_read::CmsgMailMarkAsRead;
pub use self::query_next_time_client::CmsgQueryNextMailTime;
pub use self::query_next_time_server::SmsgQueryNextMailTime;
pub use self::received::SmsgReceivedMail;
pub use self::return_to_sender::CmsgMailReturnToSender;
pub use self::send::CmsgSendMail;
pub use self::send_result::{MailResultTail, SmsgSendMailResult};
pub use self::show_mailbox::SmsgShowMailbox;
pub use self::take_item::CmsgMailTakeItem;
pub use self::take_money::CmsgMailTakeMoney;
pub use self::types::{
    MailAttachment, MailListAttachment, MailListEnchantment, MailRecord, MailSender,
    MailSenderIdentity, ReceivedMail,
};

mod create_text_item;
mod delete;
mod error;
mod get_list;
mod list_result;
mod mark_as_read;
mod query_next_time_client;
mod query_next_time_server;
mod received;
mod return_to_sender;
mod send;
mod send_result;
mod show_mailbox;
mod take_item;
mod take_money;
mod types;
