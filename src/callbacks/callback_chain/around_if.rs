use super::CallbackChain;

impl<T: 'static> CallbackChain<T> {
    /// Registers an around callback that runs only when its condition is true.
    pub fn around_if(
        &mut self,
        event: impl Into<String>,
        condition: impl Fn(&T) -> bool + Send + Sync + 'static,
        callback: impl Fn(&mut T, &mut dyn FnMut(&mut T) -> bool) -> bool + Send + Sync + 'static,
    ) -> &mut Self {
        self.around(event, move |model, next| {
            if condition(model) {
                callback(model, next)
            } else {
                next(model)
            }
        })
    }
}
