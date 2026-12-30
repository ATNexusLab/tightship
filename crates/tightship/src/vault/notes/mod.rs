//! Models, stores, creates, and searches Markdown notes.

mod new;
pub(super) mod note;
mod search;
pub(super) mod similar;
pub(super) mod store;

pub(crate) use new::{Arguments, run as new_note};
pub(crate) use search::run as search;
