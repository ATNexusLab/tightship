//! The status line the harness shows under the prompt.

mod input;
mod layout;
mod rate_limits;
mod render;

pub(crate) use render::run as render;
