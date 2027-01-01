use std::fmt;

/// Returned when a before or around callback aborts a lifecycle event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CallbackAborted;

impl fmt::Display for CallbackAborted {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("callback chain aborted the lifecycle event")
    }
}

impl std::error::Error for CallbackAborted {}
