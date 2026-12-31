use super::{AfterCallback, CallbackChain};

impl<T> CallbackChain<T> {
    /// Registers an after callback for an event; after callbacks run in reverse order.
    pub fn after(
        &mut self,
        event: impl Into<String>,
        callback: impl Fn(&mut T) + Send + Sync + 'static,
    ) -> &mut Self {
        self.after
            .entry(event.into())
            .or_default()
            .push(std::sync::Arc::new(callback) as AfterCallback<T>);
        self
    }
}
