use crate::errors::Errors;
use std::cmp::Ordering;
use std::fmt::Display;
use std::sync::Arc;

type Target<T, N> = Arc<dyn Fn(&T) -> N + Send + Sync>;

/// A set of comparisons applied to one model value.
#[derive(Debug)]
pub struct ComparisonOptions<'a, T> {
    pub greater_than: Option<&'a T>,
    pub greater_than_or_equal_to: Option<&'a T>,
    pub equal_to: Option<&'a T>,
    pub less_than: Option<&'a T>,
    pub less_than_or_equal_to: Option<&'a T>,
    pub other_than: Option<&'a T>,
}

/// Model dependent comparison targets, resolved each time the rule runs.
pub struct DynamicComparisonOptions<T, N> {
    pub greater_than: Option<Target<T, N>>,
    pub greater_than_or_equal_to: Option<Target<T, N>>,
    pub equal_to: Option<Target<T, N>>,
    pub less_than: Option<Target<T, N>>,
    pub less_than_or_equal_to: Option<Target<T, N>>,
    pub other_than: Option<Target<T, N>>,
}

impl<T, N> Default for DynamicComparisonOptions<T, N> {
    fn default() -> Self {
        Self {
            greater_than: None,
            greater_than_or_equal_to: None,
            equal_to: None,
            less_than: None,
            less_than_or_equal_to: None,
            other_than: None,
        }
    }
}

impl<T, N> DynamicComparisonOptions<T, N> {
    pub fn greater_than<F: Fn(&T) -> N + Send + Sync + 'static>(mut self, target: F) -> Self {
        self.greater_than = Some(Arc::new(target));
        self
    }
    pub fn greater_than_or_equal_to<F: Fn(&T) -> N + Send + Sync + 'static>(
        mut self,
        target: F,
    ) -> Self {
        self.greater_than_or_equal_to = Some(Arc::new(target));
        self
    }
    pub fn equal_to<F: Fn(&T) -> N + Send + Sync + 'static>(mut self, target: F) -> Self {
        self.equal_to = Some(Arc::new(target));
        self
    }
    pub fn less_than<F: Fn(&T) -> N + Send + Sync + 'static>(mut self, target: F) -> Self {
        self.less_than = Some(Arc::new(target));
        self
    }
    pub fn less_than_or_equal_to<F: Fn(&T) -> N + Send + Sync + 'static>(
        mut self,
        target: F,
    ) -> Self {
        self.less_than_or_equal_to = Some(Arc::new(target));
        self
    }
    pub fn other_than<F: Fn(&T) -> N + Send + Sync + 'static>(mut self, target: F) -> Self {
        self.other_than = Some(Arc::new(target));
        self
    }
}

/// Resolves dynamic targets from the current model before checking comparisons.
pub fn validate_comparison_with_model<T, N>(
    attribute: &str,
    model: &T,
    value: &N,
    options: &DynamicComparisonOptions<T, N>,
    errors: &mut Errors,
    custom_message: Option<&str>,
) where
    N: PartialOrd + Display,
{
    let gt = options.greater_than.as_ref().map(|f| f(model));
    let gte = options.greater_than_or_equal_to.as_ref().map(|f| f(model));
    let eq = options.equal_to.as_ref().map(|f| f(model));
    let lt = options.less_than.as_ref().map(|f| f(model));
    let lte = options.less_than_or_equal_to.as_ref().map(|f| f(model));
    let other = options.other_than.as_ref().map(|f| f(model));
    validate_comparison(
        attribute,
        value,
        ComparisonOptions {
            greater_than: gt.as_ref(),
            greater_than_or_equal_to: gte.as_ref(),
            equal_to: eq.as_ref(),
            less_than: lt.as_ref(),
            less_than_or_equal_to: lte.as_ref(),
            other_than: other.as_ref(),
        },
        errors,
        custom_message,
    );
}

impl<T> Default for ComparisonOptions<'_, T> {
    fn default() -> Self {
        Self {
            greater_than: None,
            greater_than_or_equal_to: None,
            equal_to: None,
            less_than: None,
            less_than_or_equal_to: None,
            other_than: None,
        }
    }
}

/// Validates a value against any supplied comparison constraints.
///
/// Incomparable values, such as a floating-point NaN, produce an invalid
/// comparison error instead of silently passing.
pub fn validate_comparison<T: PartialOrd + Display>(
    attribute: &str,
    value: &T,
    options: ComparisonOptions<'_, T>,
    errors: &mut Errors,
    custom_message: Option<&str>,
) {
    let mut configured = false;
    let mut check = |kind: &str, target: &T, valid: fn(Ordering) -> bool| {
        configured = true;
        match value.partial_cmp(target) {
            Some(ordering) if valid(ordering) => {}
            Some(_) => {
                let operation = match kind {
                    "greater_than" => "greater than",
                    "greater_than_or_equal_to" => "greater than or equal to",
                    "equal_to" => "equal to",
                    "less_than" => "less than",
                    "less_than_or_equal_to" => "less than or equal to",
                    "other_than" => "other than",
                    _ => unreachable!("comparison kind is selected internally"),
                };
                let message = custom_message
                    .map(str::to_owned)
                    .unwrap_or_else(|| format!("must be {operation} {target}"));
                errors.add(attribute, kind, message);
            }
            None => errors.add(attribute, "comparison", "can't be compared"),
        }
    };

    if let Some(target) = options.greater_than {
        check("greater_than", target, |order| order == Ordering::Greater);
    }
    if let Some(target) = options.greater_than_or_equal_to {
        check("greater_than_or_equal_to", target, |order| {
            order != Ordering::Less
        });
    }
    if let Some(target) = options.equal_to {
        check("equal_to", target, |order| order == Ordering::Equal);
    }
    if let Some(target) = options.less_than {
        check("less_than", target, |order| order == Ordering::Less);
    }
    if let Some(target) = options.less_than_or_equal_to {
        check("less_than_or_equal_to", target, |order| {
            order != Ordering::Greater
        });
    }
    if let Some(target) = options.other_than {
        check("other_than", target, |order| order != Ordering::Equal);
    }

    if !configured {
        errors.add(
            attribute,
            "comparison_configuration",
            "at least one comparison option is required",
        );
    }
}
