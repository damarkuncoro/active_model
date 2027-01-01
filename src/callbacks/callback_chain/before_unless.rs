use super::CallbackChain;

impl<T: 'static> CallbackChain<T> {
    /// Registers a before callback that runs only when its condition is false.
    pub fn before_unless(
        &mut self,
        event: impl Into<String>,
        condition: impl Fn(&T) -> bool + Send + Sync + 'static,
        callback: impl Fn(&mut T) -> bool + Send + Sync + 'static,
    ) -> &mut Self {
        self.before_if(event, move |model| !condition(model), callback)
    }
}
