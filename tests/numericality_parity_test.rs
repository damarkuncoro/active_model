use active_model_rs::{validate_numericality_with_options, Errors, NumericalityOptions};

#[test]
fn odd_rule_accepts_positive_and_negative_odd_integers() {
    for value in [7_i64, -3_i64] {
        let mut errors = Errors::new();
        validate_numericality_with_options(
            "number",
            value,
            NumericalityOptions {
                odd: true,
                ..Default::default()
            },
            &mut errors,
            None,
        );
        assert!(errors.is_empty(), "{value} should be odd");
    }
}

#[test]
fn odd_rule_rejects_even_integers() {
    let mut errors = Errors::new();
    validate_numericality_with_options(
        "number",
        8_i64,
        NumericalityOptions {
            odd: true,
            ..Default::default()
        },
        &mut errors,
        None,
    );
    assert!(errors.added("number", "odd"));
}

#[test]
fn even_rule_accepts_zero_and_rejects_odd_integers() {
    let mut zero_errors = Errors::new();
    validate_numericality_with_options(
        "number",
        0_i64,
        NumericalityOptions {
            even: true,
            ..Default::default()
        },
        &mut zero_errors,
        None,
    );
    assert!(zero_errors.is_empty());

    let mut odd_errors = Errors::new();
    validate_numericality_with_options(
        "number",
        3_i64,
        NumericalityOptions {
            even: true,
            ..Default::default()
        },
        &mut odd_errors,
        None,
    );
    assert!(odd_errors.added("number", "even"));
}

#[test]
fn parity_rule_rejects_non_integer_float() {
    let mut errors = Errors::new();
    validate_numericality_with_options(
        "number",
        2.5_f64,
        NumericalityOptions {
            odd: true,
            ..Default::default()
        },
        &mut errors,
        None,
    );
    assert!(errors.added("number", "not_an_integer"));
    assert!(!errors.added("number", "odd"));
}

#[test]
fn odd_and_even_together_are_a_configuration_error() {
    let mut errors = Errors::new();
    validate_numericality_with_options(
        "number",
        2_i64,
        NumericalityOptions {
            odd: true,
            even: true,
            ..Default::default()
        },
        &mut errors,
        None,
    );
    assert!(errors.added("number", "numericality_configuration"));
}

#[test]
fn only_integer_failure_stops_before_other_numeric_constraints() {
    let mut errors = Errors::new();
    validate_numericality_with_options(
        "number",
        2.5_f64,
        NumericalityOptions {
            only_integer: true,
            greater_than: Some(10.0),
            ..Default::default()
        },
        &mut errors,
        None,
    );
    assert!(errors.added("number", "not_an_integer"));
    assert!(!errors.added("number", "greater_than"));
}
