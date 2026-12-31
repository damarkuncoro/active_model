use super::AttributeParameters;
use std::collections::HashSet;

impl AttributeParameters {
    /// Permits only the listed keys, discarding all other submitted keys.
    pub fn permit<I, S>(mut self, allowed: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let allowed = allowed
            .into_iter()
            .map(|key| key.as_ref().to_owned())
            .collect::<HashSet<_>>();
        self.values.retain(|key, _| allowed.contains(key));
        self.permitted = true;
        self
    }
}
