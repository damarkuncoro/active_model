use std::collections::HashMap;
use std::sync::Arc;

type BeforeCallback<T> = Arc<dyn Fn(&mut T) -> bool + Send + Sync>;
type AroundCallback<T> = Arc<dyn Fn(&mut T, &mut dyn FnMut(&mut T) -> bool) -> bool + Send + Sync>;
type AfterCallback<T> = Arc<dyn Fn(&mut T) + Send + Sync>;

/// Reusable before/around/after callback chains keyed by lifecycle event name.
pub struct CallbackChain<T> {
    before: HashMap<String, Vec<BeforeCallback<T>>>,
    around: HashMap<String, Vec<AroundCallback<T>>>,
    after: HashMap<String, Vec<AfterCallback<T>>>,
}

impl<T> Default for CallbackChain<T> {
    fn default() -> Self {
        Self {
            before: HashMap::new(),
            around: HashMap::new(),
            after: HashMap::new(),
        }
    }
}

mod after;
mod after_if;
mod after_unless;
mod around;
mod around_if;
mod around_unless;
mod before;
mod before_if;
mod before_unless;
mod prepend_before;
mod run;
mod run_around;
