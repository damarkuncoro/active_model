use super::Error;
use serde_json::Value;
use std::collections::HashMap;

impl Error {
    /// Checks an error against an exact option set, ignoring validation controls.
    pub fn strict_matches(
        &self,
        attribute: &str,
        kind: &str,
        options: &HashMap<String, Value>,
    ) -> bool {
        const CONTROL_OPTIONS: [&str; 7] = [
            "if",
            "unless",
            "on",
            "allow_nil",
            "allow_blank",
            "strict",
            "message",
        ];

        if self.attribute != attribute || self.kind != kind {
            return false;
        }

        let stored = self
            .options
            .iter()
            .filter(|(name, _)| !CONTROL_OPTIONS.contains(&name.as_str()))
            .collect::<HashMap<_, _>>();
        let requested = options
            .iter()
            .filter(|(name, _)| !CONTROL_OPTIONS.contains(&name.as_str()))
            .collect::<HashMap<_, _>>();
        stored == requested
    }
}
