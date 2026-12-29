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
fn int_and_trunc_just_below_a_whole_number_read_the_15_digit_decimal() {
    // specs/0071 rulings G 4 and H 1: 3 - 2^-51 is the double just below 3.
    assert_eq!(double("3-2^-51"), 3.0 - 2f64.powi(-51));
    assert_eq!(ev("INT(3-2^-51)"), "3");
    // Eleven steps below 3 read as 3 at 15 digits and twelve do not.
    for (steps, want) in [
        (2, 3.0),
        (4, 3.0),
        (8, 3.0),
        (11, 3.0),
        (12, 2.0),
        (16, 2.0),
    ] {
        assert_eq!(double(&format!("INT(3-{steps}*2^-51)")), want, "{steps}");
    }
    assert_eq!(double("INT(3+2^-51)"), 3.0);
    // Below 0: one step under -3, and one over it.
    assert_eq!(double("INT(-3-2^-51)"), -3.0);
    assert_eq!(double("INT(-3+2^-51)"), -3.0);
    assert_eq!(double("INT(-3-16*2^-51)"), -4.0);
    // Under 100 the boundary lies between three and four steps.
    assert_eq!(double("INT(100-2^-46)"), 100.0);
    assert_eq!(double("INT(100-2^-44)"), 99.0);
    // Past 15 digits a whole number is kept, and a half at 15 goes up.
    assert_eq!(double("INT(2^53-1)"), 9_007_199_254_740_991.0);
    assert_eq!(double("INT(123456789012345+0.5)"), 123_456_789_012_346.0);
    assert_eq!(double("INT(1234567890123456+0.5)"), 1_234_567_890_123_456.0);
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
    // s 0; FLOOR(0,0) is 0 (specs/0071 ruling G 5).
    assert_eq!(ev("CEILING(5,0)"), "0");
    assert_eq!(ev("CEILING(0,0)"), "0");
    assert_eq!(ev("FLOOR(5,0)"), DIV0);
    assert_eq!(ev("FLOOR(-5,0)"), DIV0);
    assert_eq!(ev("FLOOR(0,0)"), "0");
    assert_eq!(ev("MROUND(5,0)"), "0");
    // Whole multiples and the nearest.
    assert_eq!(ev("CEILING(6,3)"), "6");
    assert_eq!(ev("MROUND(10,3)"), "9");
    assert_eq!(ev("MROUND(11,3)"), "12");
    // A result past the largest double.
    assert_eq!(ev("CEILING(1.7E308,1E308)"), NUM);
}

#[test]
fn mround_refuses_a_boolean_in_a_cell_and_written() {
    // specs/0071 ruling K 3. A2 is TRUE, A6 is #N/A.
    assert_eq!(g("MROUND(A2,2)"), V);
    assert_eq!(g("MROUND(5,A2)"), V);
    assert_eq!(g("MROUND(IF(TRUE,A2),2)"), V);
    assert_eq!(g("MROUND(A2,A6)"), V);
    assert_eq!(g("MROUND(A6,A2)"), NA);
    assert_eq!(ev("MROUND(TRUE,2)"), V);
    assert_eq!(ev("MROUND(5,TRUE)"), V);
    assert_eq!(ev("MROUND(5,FALSE)"), V);
    assert_eq!(ev("MROUND(1=1,2)"), V);
    // CEILING and FLOOR still read it as 1.
    assert_eq!(g("CEILING(A2,2)"), "2");
    assert_eq!(g("FLOOR(A2,1)"), "1");
}

#[test]
fn ceiling_and_floor_take_the_quotients_15_digits() {
    // Chosen (ruling D 5): 0.3/0.1 is 2.9999999999999996 as a double.
    assert_eq!(double("0.3/0.1"), 0.3 / 0.1);
    assert_eq!(double("CEILING(0.3,0.1)"), 0.3);
    assert_eq!(double("FLOOR(0.7,0.1)"), 0.7);
    assert_eq!(double("CEILING(1.1,0.1)"), 1.1);
    assert_eq!(double("CEILING(4.42,0.05)"), 4.45);
}

#[test]
fn mround_takes_a_quotient_a_hair_under_a_half_as_a_half() {
    // The sixteen halves Excel was asked (specs/0071 rulings N 2 and O 1),
    // and each with both signs turned.
    for (n, want) in [
        ("0.15", 0.2),
        ("0.35", 0.4),
        ("0.95", 1.0),
        ("1.15", 1.2),
        ("1.45", 1.5),
        ("1.65", 1.7),
        ("2.05", 2.1),
        ("3.15", 3.2),
        ("3.55", 3.5),
        ("4.35", 4.3),
        ("5.05", 5.0),
        ("6.05", 6.0),
        ("6.85", 6.8),
        ("7.05", 7.1),
        ("9.35", 9.3),
        ("12.95", 12.9),
    ] {
        assert_eq!(double(&format!("MROUND({n},0.1)")), want, "{n}");
        assert_eq!(double(&format!("MROUND(-{n},-0.1)")), -want, "-{n}");
    }
    // The boundary: short of a half by 2^-48, and by the next double more.
    let edge = 0.5 - 2f64.powi(-48);
    let at = |n: f64| super::multiple(n, 1.0, super::Function::MRound);
    assert_eq!(at(edge), Value::Number(1.0));
    assert_eq!(at(edge.next_down()), Value::Number(0.0));
    assert_eq!(at(3.0 + edge), Value::Number(4.0));
    // A quotient with no fraction, past 2^53.
    assert_eq!(at(1e300), Value::Number(1e300));
    // The product is still its 15-digit decimal: 71 * 0.1 as a double is
    // 7.1000000000000005.
    assert_eq!(71.0 * 0.1, 7.1000000000000005);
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
    // With no base LOG10; with one written the quotient of two logarithms, as
    // Excel gave for 10 and 5; exact for base 2, a choice (specs/0076 ruling A 3).
    assert_eq!(double("LOG(1000)"), 3.0);
    assert_eq!(double("LOG(1000,10)"), 2.999_999_999_999_999_6);
    assert_eq!(double("LOG(100,10)"), 2.0);
    assert_eq!(double("LOG(8,2)"), 3.0);
    assert_eq!(double("LOG(536870912,2)"), 29.0);
    assert_eq!(double("LOG(125,5)"), 3.000_000_000_000_000_4);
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

/// The expected result of one of the 14 at a first argument read as the
/// number `x`.
fn expected(f: &str, x: f64) -> Value {
    let num = Value::Error(ErrorValue::Num);
    match f {
        "ROUNDUP" => Value::number(if x > 0.0 { x.ceil() } else { x.floor() }),
        "ROUNDDOWN" | "TRUNC" => Value::number(x.trunc()),
        "INT" => Value::number(x.floor()),
        "CEILING" => Value::number((x / 2.0).ceil() * 2.0),
        "FLOOR" => Value::number((x / 2.0).floor() * 2.0),
        "MROUND" => Value::number((x / 2.0).round() * 2.0),
        "SQRT" => Value::number(x.sqrt()),
        "POWER" => Value::number(x * x),
        // The four below by a decimal of 120 digits, made outside the crate.
        "EXP" => Value::Number(match x {
            0.0 => 1.0,
            1.0 => std::f64::consts::E,
            2.5 => 12.182_493_960_703_473,
            _ => 54.598_150_033_144_236,
        }),
        "LN" if x <= 0.0 => num,
        "LN" => Value::Number(match x {
            1.0 => 0.0,
            2.5 => 0.916_290_731_874_155_1,
            _ => 1.386_294_361_119_890_6,
        }),
        "LOG" | "LOG10" if x <= 0.0 => num,
        "LOG" | "LOG10" => Value::Number(match x {
            1.0 => 0.0,
            2.5 => 0.397_940_008_672_037_6,
            _ => 0.602_059_991_327_962_4,
        }),
        "SIGN" => Value::Number(if x > 0.0 { 1.0 } else { 0.0 }),
        _ => unreachable!("{f}"),
    }
}

#[test]
fn each_of_the_14_over_each_kind_of_first_argument_by_reference_and_written() {
    // Ruling F 1: the 14 with a one-value first argument (all but PI and
    // SUMSQ), each with the second argument it is given here, if any.
    let fns = [
        ("ROUNDUP", ",0"),
        ("ROUNDDOWN", ",0"),
        ("INT", ""),
        ("TRUNC", ""),
        ("CEILING", ",2"),
        ("FLOOR", ",2"),
        ("SQRT", ""),
        ("POWER", ",2"),
        ("EXP", ""),
        ("LN", ""),
        ("LOG", ""),
        ("LOG10", ""),
        ("SIGN", ""),
        ("MROUND", ",2"),
    ];
    // A number, a boolean, an empty cell, a numeric text, another text and
    // an error: the cell of grid() that holds it, what it reads as, and the
    // same value written.
    let kinds: [(&str, Option<f64>, &str); 6] = [
        ("A1", Some(2.5), "2.5"),
        ("A2", Some(1.0), "TRUE"),
        ("A3", Some(0.0), ""),
        ("A4", Some(4.0), "\"4\""),
        ("A5", None, "\"x\""),
        ("A6", None, "#N/A"),
    ];
    let mut cases = 0;
    for (f, second) in fns {
        for (cell, read, written) in kinds {
            let want = match (read, cell) {
                (Some(x), _) => expected(f, x),
                (None, "A5") => Value::Error(ErrorValue::Value),
                (None, _) => Value::Error(ErrorValue::NA),
            };
            // To MROUND alone a boolean is #VALUE! (specs/0071 ruling K 3).
            let want = if f == "MROUND" && cell == "A2" {
                Value::Error(ErrorValue::Value)
            } else {
                want
            };
            let by_ref = format!("{f}({cell}{second})");
            assert_eq!(
                eval_in(&mut grid(None), &by_ref),
                Ok(want.clone()),
                "{by_ref}"
            );
            let text = format!("{f}({written}{second})");
            let got = eval_in(&mut grid(None), &text);
            if written.is_empty() && second.is_empty() {
                // A one-argument function written with nothing between its
                // brackets has no argument: refused, as too few arguments.
                assert_eq!(got.unwrap_err().class, Class::ArgumentCount, "{text}");
            } else {
                assert_eq!(got, Ok(want), "{text}");
            }
            cases += 2;
        }
    }
    assert_eq!(cases, 14 * 6 * 2);
}

#[test]
fn roundup_passes_the_largest_double_and_rounddown_and_trunc_cannot() {
    let max = "1.7976931348623157E308";
    assert_eq!(double(max), f64::MAX);
    // 1.797...E308 up at -308 digits is 2E308: past the largest double.
    assert_eq!(ev(&format!("ROUNDUP({max},-308)")), NUM);
    assert_eq!(ev(&format!("ROUNDUP(-{max},-308)")), NUM);
    // Every count of digits that keeps 15 figures or fewer rounds it up past
    // the largest double; past 15 figures it is returned unchanged.
    for digits in [-307, -300, -294] {
        assert_eq!(ev(&format!("ROUNDUP({max},{digits})")), NUM, "{digits}");
    }
    assert_eq!(double(&format!("ROUNDUP({max},-293)")), f64::MAX);
    // Toward 0 the magnitude never grows: at the largest double every
    // count of digits gives a finite number no larger than it.
    for digits in [-308, -307, -300, -1, 0, 2, 15] {
        for f in ["ROUNDDOWN", "TRUNC"] {
            let text = format!("{f}({max},{digits})");
            let n = double(&text);
            assert!(n.is_finite() && n <= f64::MAX, "{text}: {n}");
        }
    }
    assert_eq!(double(&format!("TRUNC({max})")), f64::MAX);
}

#[test]
fn sumsq_over_an_unbounded_area_is_refused() {
    let mut grid = Grid {
        unbounded: true,
        ..Grid::default()
    };
    assert_eq!(
        eval_in(&mut grid, "SUMSQ(A1:A100000)"),
        Ok(Value::Number(0.0))
    );
    let r = eval_in(&mut grid, "SUMSQ(A:A)").unwrap_err();
    assert_eq!(r.class, Class::UnboundedArea);
    let r = eval_in(&mut grid, "SUMSQ(A1:A100001)").unwrap_err();
    assert_eq!(r.class, Class::UnboundedArea);
}

#[test]
fn ceiling_math_and_floor_math_by_sign_and_mode() {
    // specs/0074 P3 and ruling L 6: n, s, the mode, then the two results.
    // The sign of s is not used, and a mode that is not 0 turns the
    // direction for an n below 0 alone.
    for (arguments, ceiling, floor) in [
        ("24.3,5", "25", "20"),
        ("24.3,-5", "25", "20"),
        ("24.3,5,0", "25", "20"),
        ("24.3,5,1", "25", "20"),
        ("24.3,-5,1", "25", "20"),
        ("24.3,-5,-1", "25", "20"),
        ("-8.1,2", "-8", "-10"),
        ("-8.1,-2", "-8", "-10"),
        ("-8.1,2,0", "-8", "-10"),
        ("-8.1,2,", "-8", "-10"),
        ("-8.1,2,A3", "-8", "-10"),
        ("-8.1,2,1", "-10", "-8"),
        ("-8.1,-2,1", "-10", "-8"),
        ("-8.1,2,-1", "-10", "-8"),
        ("-8.1,2,0.5", "-10", "-8"),
        ("-8.1,2,TRUE", "-10", "-8"),
        ("-5.5,2,-1", "-6", "-4"),
        // One argument: a significance of 1, whatever n's sign.
        ("6.3", "7", "6"),
        ("-6.7", "-6", "-7"),
        // n 0, and s 0 (ruling L 7).
        ("0", "0", "0"),
        ("0,5", "0", "0"),
        ("0,-5,1", "0", "0"),
        ("0,0", "0", "0"),
        ("5,0", "0", "0"),
        ("-5,0", "0", "0"),
        ("-5,0,1", "0", "0"),
        // s written empty is not given; an empty cell (A3) is 0.
        ("6.3,", "7", "6"),
        ("-6.3,,1", "-7", "-6"),
        ("6.3,A3", "0", "0"),
        // The 15-digit decimals of the quotient and the product.
        ("0.3,0.1", "0.3", "0.3"),
        ("-0.3,0.1", "-0.3", "-0.3"),
        ("0.7,0.1", "0.7", "0.7"),
        ("4.42,0.05", "4.45", "4.4"),
        // Values that are no number, and the first error first.
        ("TRUE,2", "2", "0"),
        ("\"6.3\"", "7", "6"),
        ("\"x\"", V, V),
        ("1,2,\"x\"", V, V),
        ("A6,\"x\"", NA, NA),
        ("1,\"x\",A6", V, V),
        ("1E300,1E-300", NUM, NUM),
    ] {
        assert_eq!(
            g(&format!("_xlfn.CEILING.MATH({arguments})")),
            ceiling,
            "{arguments}"
        );
        assert_eq!(
            g(&format!("_xlfn.FLOOR.MATH({arguments})")),
            floor,
            "{arguments}"
        );
    }
    // A result of 0 is never -0.
    for text in [
        "_xlfn.CEILING.MATH(-0.5)",
        "_xlfn.FLOOR.MATH(-0.5,1,1)",
        "_xlfn.CEILING.MATH(-5,0)",
    ] {
        assert_eq!(double(text).to_bits(), 0, "{text}");
    }
    let r = eval_in(&mut grid(None), "_xlfn.CEILING.MATH(1,2,3,4)").unwrap_err();
    assert_eq!(r.class, Class::ArgumentCount);
}
