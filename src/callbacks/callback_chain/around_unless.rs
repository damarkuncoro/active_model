use super::CallbackChain;

impl<T: 'static> CallbackChain<T> {
    /// Registers an around callback that runs only when its condition is false.
    pub fn around_unless(
        &mut self,
        event: impl Into<String>,
        condition: impl Fn(&T) -> bool + Send + Sync + 'static,
        callback: impl Fn(&mut T, &mut dyn FnMut(&mut T) -> bool) -> bool + Send + Sync + 'static,
    ) -> &mut Self {
        self.around_if(event, move |model| !condition(model), callback)
    }
}
