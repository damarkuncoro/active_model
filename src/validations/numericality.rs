use crate::errors::Errors;

pub fn validate_numericality<N>(
    attribute: &str,
    value: N,
    greater_than: Option<N>,
    greater_than_or_equal_to: Option<N>,
    equal_to: Option<N>,
    less_than: Option<N>,
    less_than_or_equal_to: Option<N>,
    errors: &mut Errors,
    custom_message: Option<&str>,
) where
    N: PartialOrd + std::fmt::Display + Copy,
{
    if value.partial_cmp(&value).is_none() {
        errors.add(
            attribute,
            "not_a_number",
            custom_message.unwrap_or("is not a number"),
        );
        return;
    }

    if let Some(gt) = greater_than {
        if value <= gt {
            let msg = custom_message
                .map(|m| m.to_string())
                .unwrap_or_else(|| format!("must be greater than {}", gt));
            errors.add(attribute, "greater_than", msg);
        }
    }

    if let Some(gte) = greater_than_or_equal_to {
        if value < gte {
            let msg = custom_message
                .map(|m| m.to_string())
                .unwrap_or_else(|| format!("must be greater than or equal to {}", gte));
            errors.add(attribute, "greater_than_or_equal_to", msg);
        }
    }

    if let Some(eq) = equal_to {
        if value != eq {
            let msg = custom_message
                .map(|m| m.to_string())
                .unwrap_or_else(|| format!("must be equal to {}", eq));
            errors.add(attribute, "equal_to", msg);
        }
    }

    if let Some(lt) = less_than {
        if value >= lt {
            let msg = custom_message
                .map(|m| m.to_string())
                .unwrap_or_else(|| format!("must be less than {}", lt));
            errors.add(attribute, "less_than", msg);
        }
    }

    if let Some(lte) = less_than_or_equal_to {
        if value > lte {
            let msg = custom_message
                .map(|m| m.to_string())
                .unwrap_or_else(|| format!("must be less than or equal to {}", lte));
            errors.add(attribute, "less_than_or_equal_to", msg);
        }
    }
}
