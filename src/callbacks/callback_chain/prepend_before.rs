use super::{BeforeCallback, CallbackChain};
use std::sync::Arc;

impl<T> CallbackChain<T> {
    /// Registers a before callback at the front of an event's callback list.
    pub fn prepend_before(
        &mut self,
        event: impl Into<String>,
        callback: impl Fn(&mut T) -> bool + Send + Sync + 'static,
    ) -> &mut Self {
        self.before
            .entry(event.into())
            .or_default()
            .insert(0, Arc::new(callback) as BeforeCallback<T>);
        self
    }
}
