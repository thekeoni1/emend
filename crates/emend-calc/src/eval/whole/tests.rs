//! Tests of the eight functions of whole numbers (`specs/0075`, "Math
//! (P1)"): each rule, each error and each choice the module documents, and
//! the results of `FACT`, `COMBIN` and `PERMUT` against whole numbers
//! another tool made. No corpus is read.

use crate::eval::tests::{Grid, NA, V, ev, eval_in, refused, show};
use crate::eval::{Class, Value};
use crate::value::ErrorValue;

const NUM: &str = "#NUM!";
const DIV0: &str = "#DIV/0!";

/// A1:A3 = 4, 6, 10; B1:B5 = "t", 9, empty, TRUE, ""; C1:C2 = 3, #DIV/0!;
/// D1 TRUE; E1 empty.
fn g(text: &str) -> String {
    let mut grid = Grid::default()
        .with("", 1, 1, Value::Number(4.0))
        .with("", 2, 1, Value::Number(6.0))
        .with("", 3, 1, Value::Number(10.0))
        .with("", 1, 2, Value::Text("t".into()))
        .with("", 2, 2, Value::Number(9.0))
        .with("", 4, 2, Value::Boolean(true))
        .with("", 5, 2, Value::Text(String::new()))
        .with("", 1, 3, Value::Number(3.0))
        .with("", 2, 3, Value::Error(ErrorValue::Div0))
        .with("", 1, 4, Value::Boolean(true));
    show(&eval_in(&mut grid, text).expect(text))
}

/// A formula's value over A1 = the number.
fn of(text: &str, a1: f64) -> Value {
    let mut grid = Grid::default().with("", 1, 1, Value::Number(a1));
    eval_in(&mut grid, text).expect(text)
}

fn all(rows: &[(&str, &str)]) {
    for (text, want) in rows {
        assert_eq!(g(text), *want, "{text}");
    }
}

#[test]
fn even_and_odd_go_away_from_0() {
    all(&[
        ("EVEN(1.5)", "2"),
        ("EVEN(3)", "4"),
        ("EVEN(2)", "2"),
        ("EVEN(-1)", "-2"),
        ("EVEN(-2.1)", "-4"),
        ("EVEN(0)", "0"),
        ("EVEN(0.1)", "2"),
        ("EVEN(TRUE)", "2"),
        ("EVEN(D1)", "2"),
        ("EVEN(E1)", "0"),
        ("EVEN(\"x\")", V),
        ("ODD(1.5)", "3"),
        ("ODD(3)", "3"),
        ("ODD(2)", "3"),
        ("ODD(-1)", "-1"),
        ("ODD(-2)", "-3"),
        ("ODD(0)", "1"),
        ("ODD(E1)", "1"),
        ("ODD(0.2)", "1"),
        ("ODD(-0.2)", "-1"),
        ("ODD(TRUE)", "1"),
    ]);
    // The 15-digit decimal of a number that is not whole; one that is whole
    // is kept, past 15 digits too.
    assert_eq!(of("EVEN(A1)", 2_f64.next_up()), Value::Number(2.0));
    assert_eq!(of("ODD(A1)", 1_f64.next_up()), Value::Number(1.0));
    assert_eq!(
        of("ODD(A1)", 1_234_567_890_123_457.0),
        Value::Number(1_234_567_890_123_457.0)
    );
    assert_eq!(
        of("EVEN(A1)", 1_234_567_890_123_457.0),
        Value::Number(1_234_567_890_123_458.0)
    );
    // From 2^53 the number itself.
    for n in [
        9_007_199_254_740_992.0,
        9_007_199_254_740_994.0,
        -1e16,
        1e300,
    ] {
        assert_eq!(of("EVEN(A1)", n), Value::Number(n));
        assert_eq!(of("ODD(A1)", n), Value::Number(n));
    }
    // -0 is no number below 0.
    assert_eq!(of("ODD(A1)", -0.0), Value::Number(1.0));
}

#[test]
fn factorials_combin_and_permut_are_the_nearest_double() {
    // Every factorial, and COMBIN and PERMUT below 2^128, past it, past
    // 2^64 and at the last double. In the last two numbers, past 2^53, a
    // factor is no double, and a product of rounded factors is another one.
    let mut read = 0;
    let mut wrong = Vec::new();
    for line in include_str!("reference.txt").lines() {
        if line.starts_with('#') {
            continue;
        }
        let fields: Vec<&str> = line.split(' ').collect();
        let text = match fields[0] {
            "FACT" => format!("FACT({})", fields[1]),
            f => format!("{f}({},{})", fields[1], fields[2]),
        };
        let got = eval_in(&mut Grid::default(), &text).expect(&text);
        let right = match (&got, u64::from_str_radix(fields[3], 16)) {
            (Value::Number(n), Ok(bits)) => n.to_bits() == bits,
            (got, Err(_)) => fields[3] == "past" && *got == Value::Error(ErrorValue::Num),
            _ => false,
        };
        if !right {
            wrong.push(format!("{text}: {got:?}"));
        }
        read += 1;
    }
    assert_eq!(read, 219);
    assert!(wrong.is_empty(), "{}:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn every_result_below_2_53_is_exact() {
    // Up to n = 100, COMBIN's by n - k too; a PERMUT(n,n) is a FACT.
    let mut read = 0;
    let lines = include_str!("exact.txt").lines();
    for line in lines.filter(|l| !l.starts_with('#')) {
        let mut parts = line.split(' ');
        let (name, n) = (parts.next().unwrap(), parts.next().unwrap());
        let n: usize = n.parse().unwrap();
        for (k, want) in parts.enumerate() {
            let want = Value::Number(want.parse::<u64>().unwrap() as f64);
            assert_eq!(
                of(&format!("{name}({n},{k})"), 0.0),
                want,
                "{name}({n},{k})"
            );
            if name == "COMBIN" {
                assert_eq!(of(&format!("COMBIN({n},{})", n - k), 0.0), want, "{n}, {k}");
            } else if k == n {
                assert_eq!(of(&format!("FACT({n})"), 0.0), want, "{n}");
            }
            read += 1;
        }
    }
    assert_eq!(read, 2611);
}

#[test]
fn fact_combin_and_permut_and_their_limits() {
    all(&[
        ("FACT(1.9)", "1"),
        ("FACT(-1)", NUM),
        ("FACT(170.9)", "7.257415615308E+306"),
        ("FACT(171)", NUM),
        ("FACT(1E300)", NUM),
        // The whole part before the range.
        ("FACT(-0.5)", "1"),
        ("COMBIN(5,-0.5)", "1"),
        ("COMBIN(-0.5,0)", "1"),
        ("PERMUT(5,-0.5)", "1"),
        ("FACT(TRUE)", "1"),
        ("FACT(E1)", "1"),
        ("FACT(\"5\")", "120"),
        ("FACT(\"x\")", V),
        ("COMBIN(8.9,2.9)", "28"),
        ("COMBIN(0,0)", "1"),
        ("COMBIN(5,0)", "1"),
        ("COMBIN(5,5)", "1"),
        ("COMBIN(3,4)", NUM),
        ("COMBIN(-1,0)", NUM),
        ("COMBIN(5,-1)", NUM),
        ("COMBIN(TRUE,1)", "1"),
        ("COMBIN(1E300,1)", "1E+300"),
        ("COMBIN(1E300,2)", NUM),
        ("COMBIN(1E150,2)", "5E+299"),
        ("COMBIN(1E15,5E14)", NUM),
        ("COMBIN(1E300,5E299)", NUM),
        // By the count left out, 1, and not in 9999999999 steps.
        ("COMBIN(1E10,9999999999)", "10000000000"),
        ("COMBIN(1E305,1)", "1E+305"),
        ("PERMUT(1E305,1)", "1E+305"),
        ("COMBIN(1E305,2)", NUM),
        ("COMBIN(1E305,5E304)", NUM),
        ("PERMUT(1E305,1E305)", NUM),
        ("PERMUT(5.9,2.9)", "20"),
        ("PERMUT(5,0)", "1"),
        ("PERMUT(3,4)", NUM),
        ("PERMUT(-1,0)", NUM),
        ("PERMUT(5,-1)", NUM),
        ("PERMUT(1E300,1)", "1E+300"),
        ("PERMUT(1E300,2)", NUM),
        ("PERMUT(1E15,1E15)", NUM),
        // A number of 0, as documented; 0.5 is one.
        ("PERMUT(0,0)", NUM),
        ("PERMUT(0.5,0)", NUM),
    ]);
    // 1040 numbers taken 690 at a time from 1040 down pass the doubles midway.
    assert_eq!(
        of("COMBIN(1040,690)", 0.0),
        Value::Number(7.995246393366281e286)
    );
    // The whole part is the 15-digit decimal's.
    assert_eq!(of("FACT(A1)", 3_f64.next_down()), Value::Number(6.0));
}

#[test]
fn quotient_drops_the_fraction() {
    all(&[
        ("QUOTIENT(5,2)", "2"),
        ("QUOTIENT(4.5,3.1)", "1"),
        ("QUOTIENT(-10,3)", "-3"),
        ("QUOTIENT(0.3,0.1)", "3"),
        ("QUOTIENT(6.05,0.55)", "11"),
        ("QUOTIENT(5,0)", DIV0),
        ("QUOTIENT(0,0)", DIV0),
        ("QUOTIENT(5,E1)", DIV0),
        ("QUOTIENT(5,)", DIV0),
        ("QUOTIENT(E1,2)", "0"),
        ("QUOTIENT(\"5\",2)", "2"),
        ("QUOTIENT(1E300,1E-10)", NUM),
    ]);
    match of("QUOTIENT(A1,3)", -1.0) {
        Value::Number(n) => assert!(n == 0.0 && n.is_sign_positive()),
        other => panic!("{other:?}"),
    }
}

#[test]
fn gcd_and_lcm_numbers_areas_and_limits() {
    all(&[
        ("GCD(24,36)", "12"),
        ("GCD(5)", "5"),
        ("GCD(5,0)", "5"),
        ("GCD(0,5)", "5"),
        ("GCD(0,0)", "0"),
        ("GCD(5.9,2.9)", "1"),
        ("GCD(-0.5,5)", "5"),
        ("GCD(A1:A3)", "2"),
        ("GCD(A1:A3,C1)", "1"),
        ("GCD(\"4\",6)", "2"),
        ("GCD(4,)", "4"),
        ("LCM(24,36)", "72"),
        ("LCM(5)", "5"),
        ("LCM(5.9,2.9)", "10"),
        ("LCM(A1:A3)", "60"),
        ("LCM(5,0)", "0"),
        ("LCM(0,0)", "0"),
        ("LCM(0,5)", "0"),
        ("LCM(4,)", "0"),
        // A text, an empty cell and a boolean in an area are passed over.
        ("GCD(B1:B5)", "9"),
        ("LCM(B1:B5,2)", "18"),
        ("GCD(D1,4)", "4"),
        ("GCD(E1)", "0"),
        ("LCM(E1)", "0"),
        ("GCD(\"x\",6)", V),
        ("LCM(6,\"x\")", V),
        ("GCD(-1,5)", NUM),
        ("LCM(-1,5)", NUM),
        // The first error of an argument, before a number out of range.
        ("GCD(C1:C2,\"x\")", DIV0),
        ("LCM(\"x\",C1:C2)", V),
        ("GCD(-1,C2)", DIV0),
        // 2^53 - 1 and 2^53.
        ("GCD(9007199254740991,3)", "1"),
        ("GCD(9007199254740992,2)", NUM),
        ("LCM(9007199254740992)", NUM),
        ("LCM(9007199254740992,0)", NUM),
        // 2^52, then 2^53, and a product past 64 bits.
        ("LCM(4503599627370496,3)", NUM),
        ("LCM(4503599627370496,4503599627370497)", NUM),
        // A 0 decides, wherever it stands.
        ("LCM(4503599627370496,3,0)", "0"),
        ("LCM(0,4503599627370496,3)", "0"),
    ]);
    // To the last digit.
    let largest = 9_007_199_254_740_991.0;
    assert_eq!(of("LCM(A1)", largest), Value::Number(largest));
    assert_eq!(of("GCD(A1)", largest), Value::Number(largest));
    let half = 4_503_599_627_370_496.0;
    assert_eq!(of("LCM(A1,2)", half), Value::Number(half));
}

#[test]
fn p1_booleans_in_the_four() {
    // Ruling A 4: written, or in a cell read as one value, #VALUE!; the
    // others of the 24 take 1 or 0.
    all(&[
        ("QUOTIENT(TRUE,1)", V),
        ("QUOTIENT(5,TRUE)", V),
        ("QUOTIENT(D1,1)", V),
        ("QUOTIENT(5,D1)", V),
        ("GCD(TRUE)", V),
        ("GCD(4,FALSE)", V),
        ("LCM(TRUE,2)", V),
        ("LCM(2,1=1)", V),
        ("SQRTPI(TRUE)", V),
        ("SQRTPI(D1)", V),
        // In its place among the errors.
        ("GCD(C2,TRUE)", DIV0),
        ("LCM(TRUE,C2)", V),
    ]);
}

#[test]
fn p1_first_error_in_argument_order() {
    for f in ["ATAN2", "COMBIN", "PERMUT", "QUOTIENT", "GCD", "LCM"] {
        assert_eq!(ev(&format!("{f}(NA(),1/0)")), NA, "{f}");
        assert_eq!(ev(&format!("{f}(1/0,NA())")), DIV0, "{f}");
        // An argument's error before a number out of range.
        assert_eq!(ev(&format!("{f}(-1,NA())")), NA, "{f}");
    }
}

#[test]
fn an_argument_is_no_array_place() {
    // As SUMSQ's: with no own cell, an area an operator reads is refused.
    for f in ["GCD", "LCM", "SUMSQ"] {
        assert_eq!(refused(&format!("{f}(A1:A3*2)")).class, Class::Area, "{f}");
    }
    assert_eq!(refused("QUOTIENT(A1:A3,2)").class, Class::Area);
}
