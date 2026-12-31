use active_model_rs::{
    validate_absence, validate_checkbox_acceptance, validate_comparison,
    validate_comparison_with_model, validate_exclusion, validate_exclusion_range, validate_format,
    validate_format_without, validate_inclusion, validate_inclusion_range, validate_length,
    validate_length_with_options, validate_numeric_string, validate_numericality_with_model,
    validate_numericality_with_options, validate_presence, validate_string_confirmation,
    ComparisonOptions, DynamicComparisonOptions, DynamicNumericalityOptions, Errors, LengthOptions,
    NumericalityOptions, ValidationRule, ValidationSet, ValidationValueState,
};
use serde_json::json;

struct SharedOptionsRecord {
    nil_value: Option<String>,
    blank_value: String,
}

struct ContextRecord {
    context_value: String,
}

struct AdvancedParityRecord {
    when_field: String,
    when_skipped_field: String,
    unless_field: String,
    unless_skipped_field: String,
    when_enabled: bool,
    when_skipped: bool,
    unless_skipped: bool,
    comparison_value: i64,
    comparison_floor: i64,
    number_value: f64,
    number_floor: f64,
}

struct StrictParityRecord {
    strict_value: String,
}

fn main() {
    let mut errors = Errors::new();
    validate_presence("presence_field", &String::new(), &mut errors, None);
    validate_presence(
        "custom_presence_field",
        &String::new(),
        &mut errors,
        Some("must be supplied"),
    );
    validate_absence("absence_field", &String::from("present"), &mut errors, None);
    validate_checkbox_acceptance("accepted_field", Some(&false), &mut errors, None);
    validate_format(
        "format_field",
        "invalid",
        r"\A[a-z]+@[a-z]+\z",
        &mut errors,
        None,
    );
    validate_format(
        "custom_format_field",
        "invalid",
        r"\A[a-z]+\z",
        &mut errors,
        Some("must contain lowercase letters only"),
    );
    validate_inclusion("included_field", &"unknown", &["known"], &mut errors, None);
    validate_exclusion("excluded_field", &"root", &["root"], &mut errors, None);
    validate_length(
        "length_field",
        &String::from("ab"),
        Some(3),
        None,
        None,
        &mut errors,
        None,
    );
    validate_numericality_with_options(
        "number_field",
        2_i64,
        NumericalityOptions {
            odd: true,
            ..Default::default()
        },
        &mut errors,
        None,
    );
    validate_string_confirmation(
        "email_field",
        "person@example.test",
        Some("wrong@example.test"),
        true,
        &mut errors,
        None,
    );
    validate_format_without("format_without_field", "root", "root", &mut errors, None);
    validate_inclusion_range("inclusion_range_field", &11, &(1..=10), &mut errors, None);
    validate_exclusion_range("exclusion_range_field", &5, &(1..=10), &mut errors, None);
    validate_length(
        "length_max_field",
        &String::from("abcdef"),
        None,
        Some(5),
        None,
        &mut errors,
        None,
    );
    validate_length(
        "length_exact_field",
        &String::from("abc"),
        None,
        None,
        Some(4),
        &mut errors,
        None,
    );
    validate_length_with_options(
        "length_range_field",
        &String::from("abcdef"),
        &LengthOptions {
            in_range: Some(3..=5),
            ..Default::default()
        },
        &mut errors,
    );
    validate_length_with_options(
        "custom_length_field",
        &String::from("a"),
        &LengthOptions {
            minimum: Some(3),
            too_short: Some("needs %{count} characters".to_owned()),
            ..Default::default()
        },
        &mut errors,
    );
    validate_numeric_string(
        "number_string_field",
        "not-a-number",
        NumericalityOptions::default(),
        &mut errors,
        None,
    );
    validate_numeric_string(
        "integer_string_field",
        "2.5",
        NumericalityOptions {
            only_integer: true,
            ..Default::default()
        },
        &mut errors,
        None,
    );
    validate_comparison(
        "comparison_field",
        &10,
        ComparisonOptions {
            greater_than: Some(&10),
            greater_than_or_equal_to: None,
            equal_to: None,
            less_than: None,
            less_than_or_equal_to: None,
            other_than: None,
        },
        &mut errors,
        None,
    );
    validate_numericality_with_options(
        "number_greater_than_field",
        3.0_f64,
        NumericalityOptions {
            greater_than: Some(3.0),
            ..Default::default()
        },
        &mut errors,
        None,
    );
    validate_numericality_with_options(
        "number_equal_to_field",
        4.0_f64,
        NumericalityOptions {
            equal_to: Some(3.0),
            ..Default::default()
        },
        &mut errors,
        None,
    );
    validate_numericality_with_options(
        "number_lte_field",
        4.0_f64,
        NumericalityOptions {
            less_than_or_equal_to: Some(3.0),
            ..Default::default()
        },
        &mut errors,
        None,
    );
    validate_numericality_with_options(
        "number_other_than_field",
        3.0_f64,
        NumericalityOptions {
            other_than: Some(3.0),
            ..Default::default()
        },
        &mut errors,
        None,
    );
    validate_numericality_with_options(
        "number_range_field",
        11.0_f64,
        NumericalityOptions {
            in_range: Some((1.0, 10.0)),
            ..Default::default()
        },
        &mut errors,
        None,
    );
    validate_numericality_with_options(
        "number_gte_field",
        2.0_f64,
        NumericalityOptions {
            greater_than_or_equal_to: Some(3.0),
            ..Default::default()
        },
        &mut errors,
        None,
    );
    validate_numericality_with_options(
        "number_less_than_field",
        3.0_f64,
        NumericalityOptions {
            less_than: Some(3.0),
            ..Default::default()
        },
        &mut errors,
        None,
    );
    validate_numericality_with_options(
        "number_even_field",
        3.0_f64,
        NumericalityOptions {
            even: true,
            ..Default::default()
        },
        &mut errors,
        None,
    );
    validate_numericality_with_options(
        "number_exclusive_range_field",
        10.0_f64,
        NumericalityOptions {
            exclusive_range: Some((1.0, 10.0)),
            ..Default::default()
        },
        &mut errors,
        None,
    );
    validate_numeric_string(
        "number_only_numeric_field",
        "3",
        NumericalityOptions {
            only_numeric: true,
            ..Default::default()
        },
        &mut errors,
        None,
    );

    let shared_options_record = SharedOptionsRecord {
        nil_value: None,
        blank_value: String::new(),
    };
    let mut shared_options = ValidationSet::new();
    shared_options.add(
        ValidationRule::with_value_state(
            "nil_allowed_field",
            |model: &SharedOptionsRecord| {
                if model.nil_value.is_none() {
                    ValidationValueState::Nil
                } else {
                    ValidationValueState::Present
                }
            },
            |model: &SharedOptionsRecord| format!("{:?}", model.nil_value),
            |model: &SharedOptionsRecord, errors| {
                validate_presence("nil_allowed_field", &model.nil_value, errors, None)
            },
        )
        .allow_nil(true),
    );
    shared_options.add(
        ValidationRule::with_value_state(
            "blank_allowed_field",
            |model: &SharedOptionsRecord| {
                if model.blank_value.trim().is_empty() {
                    ValidationValueState::Blank
                } else {
                    ValidationValueState::Present
                }
            },
            |model: &SharedOptionsRecord| model.blank_value.clone(),
            |model: &SharedOptionsRecord, errors| {
                validate_presence("blank_allowed_field", &model.blank_value, errors, None)
            },
        )
        .allow_blank(true),
    );
    shared_options.validate(&shared_options_record, None, &mut errors);

    let context_record = ContextRecord {
        context_value: String::new(),
    };
    let mut context_rules = ValidationSet::new();
    context_rules.add(
        ValidationRule::with_value_state(
            "context_field",
            |model: &ContextRecord| {
                if model.context_value.trim().is_empty() {
                    ValidationValueState::Blank
                } else {
                    ValidationValueState::Present
                }
            },
            |model: &ContextRecord| model.context_value.clone(),
            |model: &ContextRecord, errors| {
                validate_presence("context_field", &model.context_value, errors, None)
            },
        )
        .on("publish"),
    );
    context_rules.validate(&context_record, Some("publish"), &mut errors);

    let advanced_record = AdvancedParityRecord {
        when_field: String::new(),
        when_skipped_field: String::new(),
        unless_field: String::new(),
        unless_skipped_field: String::new(),
        when_enabled: true,
        when_skipped: false,
        unless_skipped: false,
        comparison_value: 5,
        comparison_floor: 6,
        number_value: 3.0,
        number_floor: 4.0,
    };
    let mut advanced_rules = ValidationSet::new();
    advanced_rules.add(
        ValidationRule::new("when_field", |model: &AdvancedParityRecord, errors| {
            validate_presence("when_field", &model.when_field, errors, None)
        })
        .when(|model: &AdvancedParityRecord| model.when_enabled),
    );
    advanced_rules.add(
        ValidationRule::new(
            "when_skipped_field",
            |model: &AdvancedParityRecord, errors| {
                validate_presence(
                    "when_skipped_field",
                    &model.when_skipped_field,
                    errors,
                    None,
                )
            },
        )
        .when(|model: &AdvancedParityRecord| model.when_skipped),
    );
    advanced_rules.add(
        ValidationRule::new("unless_field", |model: &AdvancedParityRecord, errors| {
            validate_presence("unless_field", &model.unless_field, errors, None)
        })
        .unless(|model: &AdvancedParityRecord| model.unless_skipped),
    );
    advanced_rules.add(
        ValidationRule::new(
            "unless_skipped_field",
            |model: &AdvancedParityRecord, errors| {
                validate_presence(
                    "unless_skipped_field",
                    &model.unless_skipped_field,
                    errors,
                    None,
                )
            },
        )
        .unless(|_model: &AdvancedParityRecord| true),
    );
    advanced_rules.validate(&advanced_record, None, &mut errors);
    validate_comparison_with_model(
        "dynamic_comparison_field",
        &advanced_record,
        &advanced_record.comparison_value,
        &DynamicComparisonOptions::default()
            .greater_than(|model: &AdvancedParityRecord| model.comparison_floor),
        &mut errors,
        None,
    );
    validate_numericality_with_model(
        "dynamic_numericality_field",
        &advanced_record,
        advanced_record.number_value,
        &DynamicNumericalityOptions::default()
            .greater_than(|model: &AdvancedParityRecord| model.number_floor),
        &mut errors,
        None,
    );

    let strict_record = StrictParityRecord {
        strict_value: String::new(),
    };
    let mut strict_rules = ValidationSet::new();
    strict_rules.add(
        ValidationRule::new("strict_field", |model: &StrictParityRecord, errors| {
            validate_presence("strict_field", &model.strict_value, errors, None)
        })
        .strict(true),
    );
    if let Err(strict_error) =
        strict_rules.validate_strict(&strict_record, None, &mut Errors::new())
    {
        errors.add(
            strict_error.attribute,
            strict_error.kind,
            strict_error.message,
        );
    }

    let mut cases = errors
        .inner()
        .iter()
        .map(|error| {
            json!({
                "attribute": error.attribute,
                "kind": error.kind,
                "message": error.message,
            })
        })
        .collect::<Vec<_>>();
    cases.sort_by_key(|item| {
        (
            item["attribute"].to_string(),
            item["kind"].to_string(),
            item["message"].to_string(),
        )
    });
    println!(
        "{}",
        serde_json::to_string(&cases).expect("serialize parity cases")
    );
}
