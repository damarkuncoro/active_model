use super::AroundCallback;

pub(super) fn run_around<T>(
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
