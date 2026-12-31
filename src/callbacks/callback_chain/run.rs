use super::{AroundCallback, CallbackChain};

impl<T> CallbackChain<T> {
    /// Runs callbacks and the action; false from before/around/action aborts the event.
    pub fn run<F>(&self, event: &str, model: &mut T, action: F) -> bool
    where
        F: FnOnce(&mut T) -> bool,
    {
        let before = self
            .before
            .get(event)
            .map(Vec::as_slice)
            .unwrap_or_default();
        if before.iter().any(|callback| !callback(model)) {
            return false;
        }
        let around = self
            .around
            .get(event)
            .map(Vec::as_slice)
            .unwrap_or_default();
        let mut action = Some(action);
        let mut action_runner = |model: &mut T| match action.take() {
            Some(action) => action(model),
            None => false,
        };
        if !run_around(around, 0, model, &mut action_runner) {
            return false;
        }
        let after = self.after.get(event).map(Vec::as_slice).unwrap_or_default();
        for callback in after.iter().rev() {
            callback(model);
        }
        true
    }
}

fn run_around<T>(
    callbacks: &[AroundCallback<T>],
    index: usize,
    model: &mut T,
    action: &mut dyn FnMut(&mut T) -> bool,
) -> bool {
    let Some(callback) = callbacks.get(index) else {
        return action(model);
    };
    let mut continued = false;
    let mut next = |model: &mut T| {
        continued = true;
        run_around(callbacks, index + 1, model, action)
    };
    let result = callback(model, &mut next);
    result && continued
}
