use crate::callbacks::{CallbackAborted, CallbackChain};
use crate::errors::Errors;
use crate::validations::ValidateWithCallbacks;

/// Callback event name used by [`validate_with_callbacks`].
pub const VALIDATION_EVENT: &str = "validation";

/// Runs the validation lifecycle inside a registered callback chain.
pub fn validate_with_callbacks<M: ValidateWithCallbacks>(
    model: &mut M,
    context: Option<&str>,
    callbacks: &CallbackChain<M>,
) -> Result<Errors, CallbackAborted> {
    let mut errors = None;
    let completed = callbacks.run(VALIDATION_EVENT, model, |model| {
        errors = Some(model.validate_with_callbacks(context));
        true
    });

    if completed {
        Ok(errors.expect("completed callback event must run its action"))
    } else {
        Err(CallbackAborted)
    }
}
