use super::DynamicLengthOptions;

impl<M> Clone for DynamicLengthOptions<M> {
    fn clone(&self) -> Self {
        Self {
            minimum: self.minimum.clone(),
            maximum: self.maximum.clone(),
            exact: self.exact.clone(),
            in_range: self.in_range.clone(),
            exclusive_range: self.exclusive_range.clone(),
            too_short: self.too_short.clone(),
            too_long: self.too_long.clone(),
            wrong_length: self.wrong_length.clone(),
            allow_nil: self.allow_nil,
            allow_blank: self.allow_blank,
        }
    }
}
