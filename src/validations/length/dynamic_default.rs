use super::DynamicLengthOptions;

impl<M> Default for DynamicLengthOptions<M> {
    fn default() -> Self {
        Self {
            minimum: None,
            maximum: None,
            exact: None,
            in_range: None,
            exclusive_range: None,
            too_short: None,
            too_long: None,
            wrong_length: None,
            allow_nil: false,
            allow_blank: None,
        }
    }
}
