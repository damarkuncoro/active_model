use super::CallbackChain;

impl<T: 'static> CallbackChain<T> {
    /// Registers a before callback that runs only when its condition is true.
    pub fn before_if(
        &mut self,
        event: impl Into<String>,
        condition: impl Fn(&T) -> bool + Send + Sync + 'static,
        callback: impl Fn(&mut T) -> bool + Send + Sync + 'static,
    ) -> &mut Self {
        self.before(event, move |model| {
            if condition(model) {
                callback(model)
            } else {
                true
            }
        })
    }
}
