use super::{AroundCallback, CallbackChain};

impl<T> CallbackChain<T> {
    /// Registers an around callback, which must call `next` to continue the chain.
    pub fn around(
        &mut self,
        event: impl Into<String>,
        callback: impl Fn(&mut T, &mut dyn FnMut(&mut T) -> bool) -> bool + Send + Sync + 'static,
    ) -> &mut Self {
        self.around
            .entry(event.into())
            .or_default()
            .push(std::sync::Arc::new(callback) as AroundCallback<T>);
        self
    }
}
