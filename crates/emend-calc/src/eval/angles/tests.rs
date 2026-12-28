//! Tests of the sixteen functions of angles, hyperbolas and pi
//! (`specs/0075`, "Math (P1)"): each domain at its edge and a double past
//! it, each kind of value and each choice the module documents. The digits
//! are `super::precise`'s tests'. No corpus is read.

use crate::eval::tests::{Grid, NA, V, ev, eval_in, show};
use crate::value::{ErrorValue, Value};
use std::f64::consts::PI;

const NUM: &str = "#NUM!";
const DIV0: &str = "#DIV/0!";

/// A formula's value over A1 = the number.
fn of(text: &str, a1: f64) -> Value {
    let mut grid = Grid::default().with("", 1, 1, Value::Number(a1));
    eval_in(&mut grid, text).expect(text)
}

/// The double a formula gives over A1.
fn double(text: &str, a1: f64) -> f64 {
    match of(text, a1) {
        Value::Number(n) => n,
        other => panic!("{text}: {other:?}"),
    }
}

#[test]
fn the_angles_and_their_limits() {
    assert_eq!(ev("SIN(0)"), "0");
    assert_eq!(ev("SIN(PI()/2)"), "1");
    assert_eq!(ev("COS(0)"), "1");
    assert_eq!(double("COS(A1)", PI), -1.0);
    // Microsoft's examples, to the digits it prints.
    assert_eq!(ev("ROUND(COS(1.047),7)"), "0.5001711");
    assert_eq!(ev("ROUND(TAN(0.785),4)"), "0.9992");
    // tan pi/2 as the double pi/2 has it.
    assert_eq!(double("TAN(A1)", PI / 2.0), 16_331_239_353_195_370.0);
    // 2^27 in size and past it; a double short of it is computed.
    for f in ["SIN", "COS", "TAN"] {
        for x in [134_217_728.0, -134_217_728.0, 1e300] {
            assert_eq!(show(&of(&format!("{f}(A1)"), x)), NUM, "{f} {x}");
        }
        let short = 134_217_728_f64.next_down();
        assert!(double(&format!("{f}(A1)"), short).is_finite());
        assert!(double(&format!("{f}(A1)"), -short).is_finite());
    }
    // -1 to 1, both in.
    assert_eq!(double("ASIN(A1)", 1.0), PI / 2.0);
    assert_eq!(double("ASIN(A1)", -1.0), -PI / 2.0);
    assert_eq!(ev("ACOS(1)"), "0");
    assert_eq!(double("ACOS(A1)", -1.0), PI);
    for f in ["ASIN(A1)", "ACOS(A1)"] {
        assert_eq!(show(&of(f, 1_f64.next_up())), NUM);
        assert_eq!(show(&of(f, (-1_f64).next_down())), NUM);
    }
    assert_eq!(double("ATAN(A1)", 1e300), PI / 2.0);
    assert_eq!(double("ATAN(A1)", 1.0), PI / 4.0);
}

#[test]
fn atan2_takes_x_first_over_the_quadrants_and_axes() {
    for (x, y, want) in [
        ("1", "1", PI / 4.0),
        ("-1", "1", 3.0 * PI / 4.0),
        ("-1", "-1", -3.0 * PI / 4.0),
        ("1", "-1", -PI / 4.0),
        ("1", "0", 0.0),
        ("0", "1", PI / 2.0),
        ("0", "-1", -PI / 2.0),
        // Above -pi and up to pi, a y of -0 included.
        ("-1", "0", PI),
        ("-1", "A1", PI),
    ] {
        assert_eq!(double(&format!("ATAN2({x},{y})"), -0.0), want, "{x} {y}");
    }
    assert_eq!(ev("ATAN2(0,0)"), DIV0);
    assert_eq!(ev("ATAN2(,)"), DIV0);
    assert_eq!(show(&of("ATAN2(A1,A1)", -0.0)), DIV0);
}

#[test]
fn the_hyperbolic_and_their_limits() {
    assert_eq!(ev("SINH(0)"), "0");
    assert_eq!(ev("COSH(0)"), "1");
    assert_eq!(ev("ROUND(COSH(4),6)"), "27.308233");
    assert_eq!(ev("TANH(1000)"), "1");
    assert_eq!(ev("ROUND(TANH(-2),6)"), "-0.964028");
    let last = 710.475_860_073_943_9;
    for f in ["SINH(A1)", "COSH(A1)"] {
        assert!(double(f, last).is_finite());
        assert_eq!(show(&of(f, last.next_up())), NUM);
        assert_eq!(show(&of(f, 1e300)), NUM);
    }
    assert_eq!(show(&of("SINH(A1)", -1e300)), NUM);
    assert_eq!(ev("ROUND(ASINH(-2.5),9)"), "-1.647231146");
    assert!(double("ASINH(A1)", 1e300).is_finite());
    assert_eq!(ev("ACOSH(1)"), "0");
    assert_eq!(ev("ROUND(ACOSH(10),7)"), "2.9932228");
    assert_eq!(show(&of("ACOSH(A1)", 1_f64.next_down())), NUM);
    assert!(double("ACOSH(A1)", 1e300).is_finite());
    assert_eq!(ev("ROUND(ATANH(-0.1),9)"), "-0.100335348");
    assert!(double("ATANH(A1)", 1_f64.next_down()).is_finite());
    assert_eq!(ev("ATANH(1)"), NUM);
    assert_eq!(ev("ATANH(-1)"), NUM);
    assert_eq!(ev("ATANH(2)"), NUM);
    assert_eq!(ev("ATANH(-1.5)"), NUM);
    assert_eq!(show(&of("ATANH(A1)", (-1_f64).next_down())), NUM);
}

#[test]
fn degrees_radians_and_sqrtpi() {
    assert_eq!(ev("DEGREES(PI())"), "180");
    assert_eq!(double("RADIANS(A1)", 180.0), PI);
    assert_eq!(ev("ROUND(RADIANS(270),6)"), "4.712389");
    // One factor: the product with pi and then the division is another double.
    for x in [3.0, 6.0, 12.0] {
        assert_eq!(double("RADIANS(A1)", x), x * (PI / 180.0));
        assert_ne!(x * (PI / 180.0), x * PI / 180.0);
    }
    assert_eq!(double("DEGREES(A1)", 3e306), 3e306 * (180.0 / PI));
    assert_eq!(ev("DEGREES(1E307)"), NUM);
    assert_eq!(ev("ROUND(SQRTPI(1),6)"), "1.772454");
    assert_eq!(ev("ROUND(SQRTPI(2),6)"), "2.506628");
    assert_eq!(ev("SQRTPI(0)"), "0");
    assert_eq!(ev("SQRTPI(-1)"), NUM);
    // The product passes the doubles, though its root would not.
    assert_eq!(ev("SQRTPI(1E308)"), NUM);
}

#[test]
fn a_result_of_0_is_never_minus_0() {
    for f in [
        "SIN", "TAN", "ASIN", "ATAN", "SINH", "TANH", "ASINH", "ATANH", "DEGREES", "RADIANS",
        "SQRTPI",
    ] {
        let n = double(&format!("{f}(A1)"), -0.0);
        assert!(n == 0.0 && n.is_sign_positive(), "{f}");
    }
    // An angle too small for a double.
    let n = double("ATAN2(1E300,A1)", -5e-324);
    assert!(n == 0.0 && n.is_sign_positive());
}

#[test]
fn each_kind_of_value_is_read_as_arithmetic_reads_it() {
    // A1:A6 = TRUE, empty, "1", "x", #N/A, 1.
    let grid = || {
        Grid::default()
            .with("", 1, 1, Value::Boolean(true))
            .with("", 3, 1, Value::Text("1".into()))
            .with("", 4, 1, Value::Text("x".into()))
            .with("", 5, 1, Value::Error(ErrorValue::NA))
            .with("", 6, 1, Value::Number(1.0))
    };
    let at = |text: &str| show(&eval_in(&mut grid(), text).expect(text));
    for (f, empty) in [
        ("SIN", "0"),
        ("COS", "1"),
        ("TAN", "0"),
        ("ASIN", "0"),
        ("ATAN", "0"),
        ("SINH", "0"),
        ("COSH", "1"),
        ("TANH", "0"),
        ("ASINH", "0"),
        ("DEGREES", "0"),
        ("RADIANS", "0"),
    ] {
        let one = at(&format!("{f}(A6)"));
        assert_eq!(at(&format!("{f}(A1)")), one, "{f}");
        assert_eq!(at(&format!("{f}(TRUE)")), one, "{f}");
        assert_eq!(at(&format!("{f}(A3)")), one, "{f}");
        assert_eq!(at(&format!("{f}(A2)")), empty, "{f}");
        assert_eq!(at(&format!("{f}(A4)")), V, "{f}");
        assert_eq!(at(&format!("{f}(A5)")), NA, "{f}");
    }
    assert_eq!(at("ACOSH(A1)"), "0");
    assert_eq!(at("ACOSH(A2)"), NUM);
    assert_eq!(at("ACOS(A1)"), "0");
    assert_eq!(at("ATANH(A1)"), NUM);
    assert_eq!(at("ATANH(A2)"), "0");
}

#[test]
fn fisher_is_atanh_and_fisherinv_is_tanh() {
    // specs/0075 "Statistics (P2)": second names, bit for bit.
    for x in [
        -0.999,
        -0.75,
        -1e-9,
        0.0,
        5e-324,
        0.1,
        0.5,
        1.0 - f64::EPSILON / 2.0,
    ] {
        for (name, older) in [("FISHER(A1)", "ATANH(A1)"), ("FISHERINV(A1)", "TANH(A1)")] {
            let (got, want) = (double(name, x), double(older, x));
            assert_eq!(got.to_bits(), want.to_bits(), "{name} {x:e}");
        }
    }
    // The page's example, and -1, 1 and outside.
    assert_eq!(ev("FISHER(0.75)"), "0.972955074527657");
    for text in ["FISHER(1)", "FISHER(-1)", "FISHER(TRUE)", "FISHER(2)"] {
        assert_eq!(ev(text), "#NUM!", "{text}");
    }
    assert_eq!(ev("FISHERINV(TRUE)"), "0.761594155955765");
    assert_eq!(ev("FISHERINV(1000)"), "1");
    assert_eq!(ev("FISHER(\"x\")"), V);
}
