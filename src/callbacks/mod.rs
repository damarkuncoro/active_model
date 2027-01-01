//! Model lifecycle callback contracts.

mod callback_chain;
mod callback_aborted;
mod callbacks_trait;
mod validate_event;

pub use callback_chain::CallbackChain;
pub use callback_aborted::CallbackAborted;
pub use callbacks_trait::Callbacks;
pub use validate_event::{validate_with_callbacks, VALIDATION_EVENT};
