use super::CallbackChain;

impl<T: 'static> CallbackChain<T> {
    /// Registers an after callback that runs only when its condition is false.
    pub fn after_unless(
        &mut self,
        event: impl Into<String>,
        condition: impl Fn(&T) -> bool + Send + Sync + 'static,
        callback: impl Fn(&mut T) + Send + Sync + 'static,
    ) -> &mut Self {
        self.after_if(event, move |model| !condition(model), callback)
    }
}
