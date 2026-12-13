//! Components that widgets embed (SWDD-005, SWREQ-008, SYSARCH-007).
//! While one is open, the owning widget must return `true` from `capturing_input`.

pub mod confirm;
pub mod text_input;

pub use confirm::{Confirm, ConfirmResult};
pub use text_input::{InputResult, TextInput};
