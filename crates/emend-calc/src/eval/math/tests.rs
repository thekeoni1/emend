//! Tests of the sixteen functions of math (`specs/0068`, "Math (P2)", and
//! planning's ruling D): each function over each kind of value, each
//! error, the table of signs of `CEILING`, `FLOOR` and `MROUND`, and each
//! rule the module documents as chosen. `ROUND`'s own tests, in
//! `functions/tests.rs`, are the check of the code the three roundings
//! share with it. No corpus is read.

use crate::eval::tests::{Grid, NA, V, ev, eval_in, show};
use crate::eval::{Class, Value};
use crate::value::ErrorValue;

const NUM: &str = "#NUM!";
const DIV0: &str = "#DIV/0!";

/// A1:A8 = 2.5, TRUE, empty, "4", "x", #N/A, "2020-01-15", -2.5; the
/// formula at `own` if given.
fn grid(own: Option<(u32, u32)>) -> Grid {
    Grid {
        own,
        ..Grid::default()
    }
    .with("", 1, 1, Value::Number(2.5))
    .with("", 2, 1, Value::Boolean(true))
    .with("", 4, 1, Value::Text("4".into()))
    .with("", 5, 1, Value::Text("x".into()))
    .with("", 6, 1, Value::Error(ErrorValue::NA))
    .with("", 7, 1, Value::Text("2020-01-15".into()))
    .with("", 8, 1, Value::Number(-2.5))
}

fn on(own: Option<(u32, u32)>, text: &str) -> String {
    match eval_in(&mut grid(own), text) {
        Ok(v) => show(&v),
        Err(r) => panic!("{text:?}: {r:?}"),
    }
}

fn g(text: &str) -> String {
    on(None, text)
}

/// The double a formula gives.
fn double(text: &str) -> f64 {
    match eval_in(&mut Grid::default(), text) {
        Ok(Value::Number(n)) => n,
        other => panic!("{text:?}: {other:?}"),
    }
}

#[test]
fn each_kind_of_value_is_read_as_arithmetic_reads_it() {
    // 2.5, TRUE, empty, "4", "x", #N/A, a date text, -2.5.
    let int: Vec<String> = (1..=8).map(|r| g(&format!("INT(A{r})"))).collect();
    assert_eq!(int, ["2", "1", "0", "4", V, NA, "43845", "-3"]);
    let sign: Vec<String> = (1..=8).map(|r| g(&format!("SIGN(A{r})"))).collect();
    assert_eq!(sign, ["1", "1", "0", "1", V, NA, "1", "-1"]);
    assert_eq!(ev("SQRT(\"16\")"), "4");
    assert_eq!(ev("EXP(FALSE)"), "1");
    assert_eq!(ev("TRUNC(TRUE)"), "1");
    // One value by implicit intersection; with no own cell, refused.
    assert_eq!(on(Some((8, 3)), "INT(A1:A8)"), "-3");
    assert_eq!(on(Some((9, 3)), "INT(A1:A8)"), V);
    for f in ["INT", "SQRT", "EXP", "LN", "LOG10", "SIGN", "TRUNC", "LOG"] {
        let text = format!("{f}(A1:A8)");
        assert_eq!(
            eval_in(&mut grid(None), &text).unwrap_err().class,
            Class::Area,
            "{text}"
        );
    }
    let r = eval_in(&mut Grid::default(), "ROUNDUP(\"1/2/2020\",0)").unwrap_err();
    assert_eq!(r.class, Class::DateTextNotRead);
}

#[test]
fn the_first_arguments_error_comes_first() {
    assert_eq!(g("ROUNDUP(A6,1/0)"), NA);
    assert_eq!(g("ROUNDDOWN(1,A5)"), V);
    assert_eq!(g("CEILING(A5,A6)"), V);
    assert_eq!(g("MROUND(1/0,A6)"), DIV0);
    assert_eq!(g("POWER(1/0,A6)"), DIV0);
    assert_eq!(g("LOG(A6,0)"), NA);
}

#[test]
fn roundup_rounddown_and_trunc_on_the_15_digit_decimal() {
    assert_eq!(ev("ROUNDUP(2.675,2)"), "2.68");
    assert_eq!(ev("ROUNDDOWN(2.675,2)"), "2.67");
    assert_eq!(ev("TRUNC(2.675,2)"), "2.67");
    assert_eq!(ev("TRUNC(-2.675,2)"), "-2.67");
    assert_eq!(ev("ROUNDUP(-2.671,2)"), "-2.68");
    assert_eq!(ev("ROUNDUP(2.5,0)"), "3");
    assert_eq!(ev("ROUNDDOWN(2.5,0)"), "2");
    assert_eq!(ev("ROUNDUP(2,0)"), "2");
    // Digits truncated toward 0.
    assert_eq!(ev("ROUNDUP(1.2,0.9)"), "2");
    // Negative digits, and keep 0 and below.
    assert_eq!(ev("ROUNDUP(5,-2)"), "100");
    assert_eq!(ev("ROUNDDOWN(1250,-2)"), "1200");
    assert_eq!(ev("ROUNDUP(1250,-5)"), "100000");
    assert_eq!(ev("ROUNDDOWN(1250,-5)"), "0");
    assert_eq!(ev("ROUNDUP(0.004,2)"), "0.01");
    assert_eq!(ev("ROUNDDOWN(0.004,2)"), "0");
    assert_eq!(ev("ROUNDUP(0,2)"), "0");
    // At 15 figures, the 15-digit decimal; past them, unchanged.
    assert_eq!(double("ROUNDDOWN(0.1+0.2,15)"), 0.3);
    assert_eq!(double("ROUNDUP(1/3,20)"), 1.0 / 3.0);
    // TRUNC's digits: 0 when not given or written empty.
    assert_eq!(ev("TRUNC(8.9)"), "8");
    assert_eq!(ev("TRUNC(-8.9)"), "-8");
    assert_eq!(ev("TRUNC(8.9,)"), "8");
    // Chosen: the 15-digit decimal of 0.1+0.2 is 0.3 (ruling D 5).
    assert_eq!(double("ROUNDUP(0.1+0.2,1)"), 0.3);
    assert_eq!(double("ROUNDDOWN(0.1+0.2,1)"), 0.3);
}

#[test]
fn round_is_unchanged_by_the_shared_code() {
    assert_eq!(ev("ROUND(2.675,2)"), "2.68");
    assert_eq!(ev("ROUND(1250,-2)"), "1300");
    assert_eq!(ev("ROUND(-2.5,0)"), "-3");
    assert_eq!(ev("ROUND(0.004,2)"), "0");
    assert_eq!(ev("ROUND(0.005,2)"), "0.01");
    assert_eq!(ev("ROUND(4,-1)"), "0");
    assert_eq!(ev("ROUND(5,-1)"), "10");
}

#[test]
fn int_on_the_double_and_trunc_on_the_decimal_differ_below_a_whole_number() {
    // Ruling D 4: 3 - 2^-51 is the double just below 3.
    assert_eq!(double("3-2^-51"), 3.0 - 2f64.powi(-51));
    assert_eq!(ev("INT(3-2^-51)"), "2");
    assert_eq!(ev("TRUNC(3-2^-51)"), "3");
    assert_eq!(ev("INT(-0.5)"), "-1");
    assert_eq!(ev("TRUNC(-0.5)"), "0");
}

#[test]
fn ceiling_floor_and_mround_for_each_pair_of_signs() {
    // n > 0, s > 0.
    assert_eq!(ev("CEILING(2.5,1)"), "3");
    assert_eq!(ev("FLOOR(2.5,1)"), "2");
    assert_eq!(ev("MROUND(2.5,1)"), "3");
    // n < 0, s < 0.
    assert_eq!(ev("CEILING(-2.5,-2)"), "-4");
    assert_eq!(ev("FLOOR(-2.5,-2)"), "-2");
    assert_eq!(ev("MROUND(-2.5,-1)"), "-3");
    // n < 0, s > 0: Excel 2010 and later.
    assert_eq!(ev("CEILING(-2.5,2)"), "-2");
    assert_eq!(ev("FLOOR(-2.5,2)"), "-4");
    assert_eq!(ev("MROUND(-2.5,1)"), NUM);
    // n > 0, s < 0.
    assert_eq!(ev("CEILING(2.5,-1)"), NUM);
    assert_eq!(ev("FLOOR(2.5,-1)"), NUM);
    assert_eq!(ev("MROUND(2.5,-1)"), NUM);
    // n 0.
    assert_eq!(ev("CEILING(0,5)"), "0");
    assert_eq!(ev("FLOOR(0,5)"), "0");
    assert_eq!(ev("MROUND(0,5)"), "0");
    assert_eq!(ev("MROUND(0,-5)"), "0");
    // s 0; chosen: FLOOR(0,0) is #DIV/0! too.
    assert_eq!(ev("CEILING(5,0)"), "0");
    assert_eq!(ev("CEILING(0,0)"), "0");
    assert_eq!(ev("FLOOR(5,0)"), DIV0);
    assert_eq!(ev("FLOOR(0,0)"), DIV0);
    assert_eq!(ev("MROUND(5,0)"), "0");
    // Whole multiples and the nearest.
    assert_eq!(ev("CEILING(6,3)"), "6");
    assert_eq!(ev("MROUND(10,3)"), "9");
    assert_eq!(ev("MROUND(11,3)"), "12");
    // A result past the largest double.
    assert_eq!(ev("CEILING(1.7E308,1E308)"), NUM);
}

#[test]
fn the_quotient_and_the_product_are_taken_as_15_digit_decimals() {
    // Chosen (ruling D 5): 0.3/0.1 is 2.9999999999999996 as a double.
    assert_eq!(double("0.3/0.1"), 0.3 / 0.1);
    assert_eq!(double("CEILING(0.3,0.1)"), 0.3);
    assert_eq!(double("FLOOR(0.7,0.1)"), 0.7);
    assert_eq!(double("CEILING(1.1,0.1)"), 1.1);
    assert_eq!(double("CEILING(4.42,0.05)"), 4.45);
    // MROUND at a binary half: 6.05/0.1 is 60.49999999999999.
    assert_eq!(double("MROUND(6.05,0.1)"), 6.1);
    assert_eq!(double("MROUND(7.05,0.1)"), 7.1);
}

#[test]
fn sqrt_power_exp_ln_log_log10_sign_pi() {
    assert_eq!(ev("SQRT(16)"), "4");
    assert_eq!(ev("SQRT(0)"), "0");
    assert_eq!(ev("SQRT(-1)"), NUM);
    // POWER is the ^ operator.
    for (power, operator) in [
        ("POWER(2,10)", "2^10"),
        ("POWER(0,0)", "0^0"),
        ("POWER(0,-1)", "0^-1"),
        ("POWER(-8,1/3)", "(-8)^(1/3)"),
        ("POWER(-8,0.5)", "(-8)^0.5"),
        ("POWER(10,400)", "10^400"),
        ("POWER(\"2\",TRUE)", "\"2\"^TRUE"),
    ] {
        assert_eq!(
            eval_in(&mut Grid::default(), power),
            eval_in(&mut Grid::default(), operator),
            "{power}"
        );
    }
    assert_eq!(ev("POWER(2,10)"), "1024");
    assert_eq!(ev("POWER(0,0)"), NUM);
    assert_eq!(ev("POWER(0,-1)"), DIV0);
    assert_eq!(ev("EXP(0)"), "1");
    assert_eq!(double("EXP(1)"), std::f64::consts::E);
    assert_eq!(ev("EXP(710)"), NUM);
    assert_eq!(ev("LN(1)"), "0");
    assert_eq!(ev("LN(0)"), NUM);
    assert_eq!(ev("LN(-1)"), NUM);
    assert_eq!(ev("LOG10(1000)"), "3");
    assert_eq!(ev("LOG10(0)"), NUM);
    assert_eq!(ev("SIGN(-0)"), "0");
    assert_eq!(ev("SIGN(-0.001)"), "-1");
    assert_eq!(double("PI()"), std::f64::consts::PI);
}

#[test]
fn log_takes_three_ways_and_its_errors() {
    // Chosen (ruling D 5): log10 for base 10, log2 for base 2, ln/ln else.
    assert_eq!(double("LOG(1000)"), 3.0);
    assert_eq!(double("LOG(1000,10)"), 3.0);
    assert_eq!(double("LOG(8,2)"), 3.0);
    assert_eq!(double("LOG(125,5)"), 125f64.ln() / 5f64.ln());
    assert_eq!(ev("LOG(8,1)"), DIV0);
    assert_eq!(ev("LOG(8,0)"), NUM);
    assert_eq!(ev("LOG(8,-2)"), NUM);
    assert_eq!(ev("LOG(-8)"), NUM);
    assert_eq!(ev("LOG(0,2)"), NUM);
    // Chosen: a base written empty is 0.
    assert_eq!(ev("LOG(8,)"), NUM);
}

#[test]
fn sumsq_takes_numbers_as_sum_does() {
    assert_eq!(ev("SUMSQ(3,4)"), "25");
    // A1:A5: 2.5 alone is a number.
    assert_eq!(g("SUMSQ(A1:A5)"), "6.25");
    assert_eq!(g("SUMSQ(A1:A8)"), NA);
    assert_eq!(g("SUMSQ(A5)"), "0");
    assert_eq!(ev("SUMSQ(TRUE,\"2\")"), "5");
    assert_eq!(ev("SUMSQ(\"x\")"), V);
    assert_eq!(ev("SUMSQ(2,)"), "4");
    assert_eq!(ev("SUMSQ(1E200,1E200)"), NUM);
}
