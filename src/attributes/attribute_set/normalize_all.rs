use super::AttributeSet;
use crate::attributes::AttributeError;

impl AttributeSet {
    /// Applies all registered normalizers atomically.
    pub fn normalize_all(&mut self) -> Result<(), Vec<AttributeError>> {
        let mut candidate = self.clone();
        let keys = candidate.normalizers.keys().cloned().collect::<Vec<_>>();
        let mut errors = Vec::new();
        for key in keys {
            if let Err(error) = candidate.normalize_attribute(&key) {
                errors.push(error);
            }
        }
        if errors.is_empty() {
            *self = candidate;
            Ok(())
        } else {
            Err(errors)
        }
    }
}
