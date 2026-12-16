//! Tests of values and coercion (`specs/0062`, "Values and operators (P2)").

use super::*;

#[test]
fn every_error_value_reads_back_from_its_text_in_any_case() {
    for e in ErrorValue::ALL {
        assert_eq!(ErrorValue::from_text(e.text()), Some(e));
        assert_eq!(ErrorValue::from_text(&e.text().to_lowercase()), Some(e));
        assert_eq!(e.to_string(), e.text());
    }
    assert_eq!(ErrorValue::from_text("#NOPE!"), None);
}

#[test]
fn a_number_that_is_not_finite_is_num() {
    assert_eq!(Value::number(f64::INFINITY), Value::Error(ErrorValue::Num));
    assert_eq!(Value::number(f64::NAN), Value::Error(ErrorValue::Num));
    assert_eq!(Value::number(2.5), Value::Number(2.5));
}

#[test]
fn coercion_to_a_number() {
    assert_eq!(Value::Number(1.5).to_number(), Ok(1.5));
    assert_eq!(Value::Boolean(true).to_number(), Ok(1.0));
    assert_eq!(Value::Boolean(false).to_number(), Ok(0.0));
    assert_eq!(Value::Empty.to_number(), Ok(0.0));
    assert_eq!(Value::Text(" 12 ".into()).to_number(), Ok(12.0));
    assert_eq!(Value::Text("a".into()).to_number(), Err(ErrorValue::Value));
    assert_eq!(
        Value::Text(String::new()).to_number(),
        Err(ErrorValue::Value)
    );
    assert_eq!(
        Value::Error(ErrorValue::NA).to_number(),
        Err(ErrorValue::NA)
    );
}

#[test]
fn coercion_to_a_text() {
    assert_eq!(Value::Number(1.5).to_text().as_deref(), Ok("1.5"));
    assert_eq!(Value::Boolean(true).to_text().as_deref(), Ok("TRUE"));
    assert_eq!(Value::Boolean(false).to_text().as_deref(), Ok("FALSE"));
    assert_eq!(Value::Empty.to_text().as_deref(), Ok(""));
    assert_eq!(Value::Text("x".into()).to_text().as_deref(), Ok("x"));
    assert_eq!(
        Value::Error(ErrorValue::Ref).to_text(),
        Err(ErrorValue::Ref)
    );
}

#[test]
fn texts_that_read_as_numbers() {
    let yes: &[(&str, f64)] = &[
        ("0", 0.0),
        ("12", 12.0),
        ("-3", -3.0),
        ("+4", 4.0),
        ("1.5", 1.5),
        (".5", 0.5),
        ("5.", 5.0),
        ("1e3", 1000.0),
        ("1E-2", 0.01),
        ("2.5E+1", 25.0),
        ("  7  ", 7.0),
        ("50%", 0.5),
        ("-25 %", -0.25),
    ];
    for (t, n) in yes {
        assert_eq!(text_to_number(t), Some(*n), "{t:?}");
    }
    let no = [
        "", " ", "a", "1a", "1,000", "$5", "(5)", "1e", "1e+", ".", "-", "+", "1..2", "%",
        "1/2/2024", "12:00", "1e999", "--1", "1 2",
    ];
    for t in no {
        assert_eq!(text_to_number(t), None, "{t:?}");
    }
}

#[test]
fn general_format_to_fifteen_digits() {
    let cases: &[(f64, &str)] = &[
        (0.0, "0"),
        (-0.0, "0"),
        (1.0, "1"),
        (-1.0, "-1"),
        (1.5, "1.5"),
        (100.0, "100"),
        (0.1 + 0.2, "0.3"),
        (1.0 / 3.0, "0.333333333333333"),
        (2.0 / 3.0, "0.666666666666667"),
        (123_456_789_012_345.0, "123456789012345"),
        (999_999_999_999_999.0, "999999999999999"),
        (1e15, "1000000000000000"),
        (1e16, "1E+16"),
        (1_234_567_890_123_456.0, "1234567890123460"),
        (1e100, "1E+100"),
        (0.000_001, "0.000001"),
        (1e-9, "0.000000001"),
        (1.5e-10, "1.5E-10"),
        (1e-300, "1E-300"),
        (-2.5e20, "-2.5E+20"),
    ];
    for (n, s) in cases {
        assert_eq!(general(*n), *s, "{n:e}");
    }
}

#[test]
fn comparison_order_numbers_texts_booleans() {
    let n = Value::Number(1e9);
    let t = Value::Text(String::new());
    let b = Value::Boolean(false);
    assert_eq!(compare(&n, &t), Ok(Ordering::Less));
    assert_eq!(compare(&t, &b), Ok(Ordering::Less));
    assert_eq!(compare(&n, &b), Ok(Ordering::Less));
    assert_eq!(compare(&b, &n), Ok(Ordering::Greater));
    assert_eq!(
        compare(&Value::Number(1.0), &Value::Text("1".into())),
        Ok(Ordering::Less)
    );
    assert_eq!(
        compare(&Value::Boolean(true), &Value::Number(1.0)),
        Ok(Ordering::Greater)
    );
}

#[test]
fn comparison_within_a_kind() {
    let c = |a: Value, b: Value| compare(&a, &b).unwrap();
    assert_eq!(c(Value::Number(1.0), Value::Number(2.0)), Ordering::Less);
    assert_eq!(c(Value::Number(2.0), Value::Number(2.0)), Ordering::Equal);
    assert_eq!(
        c(Value::Text("abc".into()), Value::Text("ABC".into())),
        Ordering::Equal
    );
    assert_eq!(
        c(Value::Text("a".into()), Value::Text("B".into())),
        Ordering::Less
    );
    assert_eq!(
        c(Value::Text("ab".into()), Value::Text("a".into())),
        Ordering::Greater
    );
    assert_eq!(
        c(Value::Text("\u{c4}".into()), Value::Text("\u{e4}".into())),
        Ordering::Equal
    );
    assert_eq!(
        c(Value::Boolean(false), Value::Boolean(true)),
        Ordering::Less
    );
}

#[test]
fn an_empty_value_compares_as_the_other_sides_kind() {
    let c = |a: Value, b: Value| compare(&a, &b).unwrap();
    assert_eq!(c(Value::Empty, Value::Number(0.0)), Ordering::Equal);
    assert_eq!(c(Value::Empty, Value::Number(-1.0)), Ordering::Greater);
    assert_eq!(c(Value::Empty, Value::Text(String::new())), Ordering::Equal);
    assert_eq!(c(Value::Text("a".into()), Value::Empty), Ordering::Greater);
    assert_eq!(c(Value::Empty, Value::Boolean(false)), Ordering::Equal);
    assert_eq!(c(Value::Boolean(true), Value::Empty), Ordering::Greater);
    assert_eq!(c(Value::Empty, Value::Empty), Ordering::Equal);
}

#[test]
fn a_comparison_passes_the_left_error_first() {
    let na = Value::Error(ErrorValue::NA);
    let r = Value::Error(ErrorValue::Ref);
    assert_eq!(compare(&na, &r), Err(ErrorValue::NA));
    assert_eq!(compare(&Value::Number(1.0), &r), Err(ErrorValue::Ref));
    assert_eq!(compare(&na, &Value::Empty), Err(ErrorValue::NA));
}
