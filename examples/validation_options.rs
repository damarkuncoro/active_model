use active_model_rs::{
    validate_comparison_with_model, validate_exclusion_any, validate_exclusion_any_with_model,
    validate_format_with_model, validate_format_with_options, validate_inclusion_each,
    validate_inclusion_each_with_model, validate_inclusion_range,
    validate_inclusion_range_with_model, validate_inclusion_with_model, validate_length_with_model,
    validate_length_with_options, validate_model_acceptance, validate_model_acceptance_with_values,
    validate_model_confirmation, validate_numeric_string, validate_presence, AttributeAccess,
    AttributeKind, AttributeSet, ConfirmationAccess, ConfirmationAttribute,
    DynamicComparisonOptions, DynamicLengthOptions, DynamicNumericalityOptions, Errors,
    FormatOptions, LengthOptions, NumericalityOptions, ValidationCatalog, ValidationRule,
    ValidationSet, ValidationValueState, VirtualAcceptanceAccess, VirtualAcceptanceAttribute,
};
use serde_json::Value;

struct Registration {
    email: String,
    age: String,
    minimum_age: f64,
    terms: VirtualAcceptanceAttribute,
    email_confirmation: ConfirmationAttribute,
    attributes: AttributeSet,
}

impl AttributeAccess for Registration {
    fn attribute_set(&self) -> &AttributeSet {
        &self.attributes
    }
    fn attribute_set_mut(&mut self) -> &mut AttributeSet {
        &mut self.attributes
    }
}

impl ConfirmationAccess for Registration {
    fn confirmation_value(&self, attribute: &str) -> Option<&str> {
        if attribute == "email" {
            self.email_confirmation.value()
        } else {
            None
        }
    }
}

impl VirtualAcceptanceAccess for Registration {
    fn acceptance_attribute(&self, name: &str) -> Option<&VirtualAcceptanceAttribute> {
        (name == "terms").then_some(&self.terms)
    }
    fn acceptance_attribute_mut(&mut self, name: &str) -> Option<&mut VirtualAcceptanceAttribute> {
        (name == "terms").then_some(&mut self.terms)
    }
}

active_model_rs::declare_model_validations!(Registration, {
    ValidationRule::with_value_state(
        "email",
        |model: &Registration| if model.email.trim().is_empty() { ValidationValueState::Blank } else { ValidationValueState::Present },
        |model| model.email.clone(),
        |model, errors| {
            if !model.email.contains('@') { errors.add("email", "invalid", "must contain @"); }
        },
    )
    .allow_blank(true)
    .when(|_| true)
    .when(|_| true)
    .message("%{attribute} value '%{value}' is invalid; min %{minimum}")
    .interpolate("minimum", 3),
    ValidationRule::new("terms", |model: &Registration, errors| {
        validate_model_acceptance(model, "terms", errors, None);
    }).strict(true),
    ValidationRule::new("email_confirmation", |model: &Registration, errors| {
        validate_model_confirmation(model, "email", &model.email, false, errors, None);
    }).on_any(["create", "update"]),
    ValidationRule::with_registered_attribute("nickname", |model: &Registration, errors| {
        if model.read_attribute("nickname").and_then(Value::as_str) != Some("valid") {
            errors.add("nickname", "invalid", "is invalid");
        }
    })
    .allow_nil(true)
    .allow_blank(true),
    ValidationRule::new("email", |model: &Registration, errors| {
        if !model.email.contains('@') {
            errors.add("email", "invalid", "is invalid");
        }
    })
    .with_catalog("id", ValidationCatalog::with_builtin_messages()),
});

fn main() {
    let mut localized_catalog = ValidationCatalog::with_builtin_messages();
    localized_catalog.insert_attribute_name("id", "email", "Alamat email");
    localized_catalog.add_fallback("id-ID", "id");
    localized_catalog.insert_message("id", "blank", "tidak boleh kosong");
    assert_eq!(
        localized_catalog.message_for("id-ID", None, "email", "blank"),
        Some("tidak boleh kosong")
    );
    assert_eq!(
        localized_catalog.human_attribute_name("id-ID", "email"),
        "Alamat email"
    );
    let mut localized_errors = Errors::new();
    localized_errors.add("email", "blank", "tidak boleh kosong");
    assert_eq!(
        localized_errors.full_messages_in("id", &localized_catalog),
        vec!["Alamat email tidak boleh kosong"]
    );

    let mut presence_errors = Errors::new();
    validate_presence("enabled", &false, &mut presence_errors, None);
    validate_presence("count", &0_i32, &mut presence_errors, None);
    assert_eq!(presence_errors.len(), 1);

    let mut attributes = AttributeSet::new();
    attributes
        .register("nickname", AttributeKind::String, None)
        .unwrap();
    let mut model = Registration {
        email: String::from("bad-address"),
        age: String::from("20"),
        minimum_age: 18.0,
        terms: VirtualAcceptanceAttribute::new(),
        email_confirmation: ConfirmationAttribute::new(),
        attributes,
    };

    let mut errors = Errors::new();
    assert!(Registration::validation_rules()
        .attributes()
        .iter()
        .any(|attribute| attribute == "nickname"));
    let mut shared_rules = ValidationSet::new();
    shared_rules.add_each(
        ["email", "age"],
        |model: &Registration, attribute, errors| {
            let value = if attribute == "email" {
                &model.email
            } else {
                &model.age
            };
            if value.trim().is_empty() {
                errors.add(attribute, "blank", "can't be blank");
            }
        },
    );
    shared_rules.validate(&model, None, &mut errors);
    Registration::validation_rules().validate(&model, None, &mut errors);
    Registration::validation_rules().validate(&model, Some("update"), &mut errors);
    model
        .acceptance_attribute_mut("terms")
        .unwrap()
        .assign(Some(active_model_rs::AcceptanceValue::String(
            String::from("yes"),
        )));
    let mut custom_acceptance_errors = Errors::new();
    validate_model_acceptance_with_values(
        &model,
        "terms",
        |_| {
            vec![active_model_rs::AcceptanceValue::String(String::from(
                "yes",
            ))]
        },
        false,
        &mut custom_acceptance_errors,
        None,
    );
    assert!(custom_acceptance_errors.is_empty());
    assert!(errors.on("email")[0].contains("bad-address"));
    assert!(Registration::validation_rules()
        .validate_strict(&model, None, &mut Errors::new())
        .is_err());

    let target = DynamicComparisonOptions::default()
        .greater_than_or_equal_to(|registration: &Registration| registration.minimum_age);
    validate_comparison_with_model("age", &model, &20.0, &target, &mut errors, None);
    let numeric_targets = DynamicNumericalityOptions::default()
        .greater_than_or_equal_to(|registration: &Registration| registration.minimum_age)
        .less_than(|registration: &Registration| registration.minimum_age + 100.0)
        .exclusive_range(|registration: &Registration| {
            (
                registration.minimum_age - 1.0,
                registration.minimum_age + 101.0,
            )
        })
        .only_integer_when(|registration: &Registration| registration.age != "");
    active_model_rs::validate_numericality_with_model(
        "age",
        &model,
        20.0,
        &numeric_targets,
        &mut errors,
        None,
    );

    validate_numeric_string(
        "age",
        &model.age,
        NumericalityOptions {
            only_integer: true,
            ..Default::default()
        },
        &mut errors,
        None,
    );
    validate_length_with_options(
        "email",
        &model.email,
        &LengthOptions {
            minimum: Some(8),
            maximum: Some(64),
            too_short: Some(String::from("needs %{count} characters or more")),
            ..Default::default()
        },
        &mut errors,
    );
    let dynamic_length = DynamicLengthOptions::default()
        .minimum(|registration: &Registration| registration.minimum_age as usize - 10)
        .maximum(|registration: &Registration| registration.minimum_age as usize + 50)
        .within_exclusive(|registration: &Registration| {
            1..(registration.minimum_age as usize + 50)
        });
    validate_length_with_model("email", &model, &model.email, &dynamic_length, &mut errors);
    let mut blank_length_errors = Errors::new();
    validate_length_with_options(
        "nickname",
        &String::new(),
        &LengthOptions {
            maximum: Some(20),
            allow_blank: Some(false),
            ..Default::default()
        },
        &mut blank_length_errors,
    );
    assert!(blank_length_errors.added("nickname", "too_short"));
    let mut nil_length_errors = Errors::new();
    validate_length_with_options(
        "nickname",
        &Option::<String>::None,
        &LengthOptions {
            maximum: Some(20),
            allow_nil: true,
            ..Default::default()
        },
        &mut nil_length_errors,
    );
    assert!(nil_length_errors.is_empty());
    validate_format_with_model(
        "email",
        &model,
        &model.email,
        |registration| registration.email.clone(),
        true,
        &mut errors,
        None,
    );
    validate_format_with_options(
        "email",
        &model.email,
        &FormatOptions {
            with: Some(String::from(r"^[^@]+@[^@]+$")),
            multiline: true,
            ..Default::default()
        },
        &mut errors,
    );
    let mut invalid_format_options = Errors::new();
    validate_format_with_options(
        "email",
        &model.email,
        &FormatOptions::default(),
        &mut invalid_format_options,
    );
    assert!(invalid_format_options.added("email", "format_configuration"));
    let mut line_format_errors = Errors::new();
    validate_format_with_options(
        "summary",
        "ok\nextra",
        &FormatOptions {
            with: Some(String::from("^ok$")),
            multiline: true,
            ..Default::default()
        },
        &mut line_format_errors,
    );
    assert!(line_format_errors.is_empty());
    validate_inclusion_with_model(
        "age",
        &model,
        &20_i32,
        |_| vec![18_i32, 20_i32, 21_i32],
        &mut errors,
        None,
    );
    validate_inclusion_range("age", &20_i32, &(18..=65), &mut errors, None);
    validate_inclusion_range_with_model(
        "age",
        &model,
        &20_i32,
        |registration| 18..=(registration.minimum_age as i32 + 50),
        &mut errors,
        None,
    );
    let submitted_roles = ["editor", "unknown"];
    let allowed_roles = ["editor", "viewer"];
    let mut array_errors = Errors::new();
    validate_inclusion_each(
        "roles",
        &submitted_roles,
        &allowed_roles,
        &mut array_errors,
        None,
    );
    validate_exclusion_any(
        "roles",
        &submitted_roles,
        &["root"],
        &mut array_errors,
        None,
    );
    validate_inclusion_each_with_model(
        "roles",
        &model,
        &submitted_roles,
        |_| vec!["editor", "unknown"],
        &mut array_errors,
        None,
    );
    validate_exclusion_any_with_model(
        "roles",
        &model,
        &submitted_roles,
        |_| vec!["root"],
        &mut array_errors,
        None,
    );
    assert!(array_errors.added("roles", "inclusion"));
    assert_eq!(active_model_rs::cast_numeric_string("2.5"), Some(2.5));

    let mut accepted = Registration {
        terms: VirtualAcceptanceAttribute::new(),
        ..model
    };
    accepted
        .terms
        .assign(Some(active_model_rs::AcceptanceValue::Bool(true)));
    let mut acceptance_errors = Errors::new();
    validate_model_acceptance(&accepted, "terms", &mut acceptance_errors, None);
    assert!(acceptance_errors.is_empty());

    println!("Validation errors: {:?}", errors.full_messages());
}
