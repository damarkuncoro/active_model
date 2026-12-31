use super::{BeforeCallback, CallbackChain};

impl<T> CallbackChain<T> {
    /// Registers a before callback; returning false aborts the event.
    pub fn before(
        &mut self,
        event: impl Into<String>,
        callback: impl Fn(&mut T) -> bool + Send + Sync + 'static,
    ) -> &mut Self {
        self.before
            .entry(event.into())
            .or_default()
            .push(std::sync::Arc::new(callback) as BeforeCallback<T>);
        self
    }
}
