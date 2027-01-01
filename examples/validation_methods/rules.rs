use active_model_rs::prelude::{Errors, ValidationRule, ValidationSet};
use active_model_rs::validations;

impl super::super::Signup {
    pub(crate) fn rules() -> ValidationSet<Self> {
        let mut rules = ValidationSet::new();
        rules.add(ValidationRule::with_validator(
            "email",
            super::super::CompanyEmailValidator,
        ));
        rules.add_each(
            ["first_name", "last_name"],
            |signup: &super::super::Signup, attribute, errors| {
                let value = match attribute {
                    "first_name" => &signup.first_name,
                    "last_name" => &signup.last_name,
                    _ => return,
                };
                validations::validate_presence(attribute, value, errors, None);
            },
        );
        rules.add(
            ValidationRule::new(
                "age",
                |signup: &super::super::Signup, errors: &mut Errors| {
                    if signup.age < 18 {
                        errors.add("age", "greater_than_or_equal_to", "must be at least 18");
                    }
                },
            )
            .strict(true),
        );
        rules
    }
}
