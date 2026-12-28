//! Tests of `PMT` and `SLOPE` (`specs/0064`, "Text and the rest (P2)", and
//! planning's ruling F 8), and of `INTERCEPT` and `CORREL` (`specs/0068`,
//! P1, and planning's ruling A 7). No corpus is read.

use crate::eval::Class;
use crate::eval::tests::{Grid, NA, V, eval_in, refused, show};
use crate::value::{ErrorValue, Value};

const NUM: &str = "#NUM!";
const DIV0: &str = "#DIV/0!";

/// A1:A3 1, 2, 3; B1:B3 2, 4, 6; C1:C3 5, 5, 5; A5 "x", B5 #DIV/0!; D1 to
/// F1 2, 4, 6 (a row); G1:G4 1, "x", 2, TRUE; H1:H4 2, 3, 4, 5; A7 empty.
fn n(text: &str) -> String {
    let mut grid = Grid::default();
    for (row, (a, b)) in [(1.0, 2.0), (2.0, 4.0), (3.0, 6.0)].into_iter().enumerate() {
        let row = row as u32 + 1;
        grid = grid
            .with("", row, 1, Value::Number(a))
            .with("", row, 2, Value::Number(b))
            .with("", row, 3, Value::Number(5.0))
            .with("", 1, row + 3, Value::Number(b));
    }
    grid = grid
        .with("", 5, 1, Value::Text("x".into()))
        .with("", 5, 2, Value::Error(ErrorValue::Div0))
        .with("", 1, 7, Value::Number(1.0))
        .with("", 2, 7, Value::Text("x".into()))
        .with("", 3, 7, Value::Number(2.0))
        .with("", 4, 7, Value::Boolean(true));
    for row in 1..=4 {
        grid = grid.with("", row, 8, Value::Number(f64::from(row) + 1.0));
    }
    match eval_in(&mut grid, text) {
        Ok(v) => show(&v),
        Err(r) => format!("refused {}", r.class.key()),
    }
}

#[test]
fn pmt_pays_present_down_to_future() {
    // -40.211480362537764743... (ruling V 3 of specs/0065 moved the 15th
    // digit from the power form's 7 to the exact value's 8).
    assert_eq!(n("PMT(0.1,3,100)"), "-40.2114803625378");
    assert_eq!(n("PMT(0.1,3,100,0,1)"), "-36.5558912386707");
    // A type other than 0 is 1 (choice 2).
    assert_eq!(n("PMT(0.1,3,100,,2)"), "-36.5558912386707");
    assert_eq!(n("PMT(0.1,3,100,A7,A7)"), "-40.2114803625378");
    // A rate of 0 has its own formula.
    assert_eq!(n("PMT(0,4,100)"), "-25");
    assert_eq!(n("PMT(0,4,100,20)"), "-30");
    assert_eq!(n("PMT(0,4,100,20,1)"), "-30");
    // No periods (choice 1).
    assert_eq!(n("PMT(0.1,0,100)"), NUM);
    assert_eq!(n("PMT(0,0,100)"), NUM);
    assert_eq!(n("PMT(1E300,2,1E300)"), NUM);
}

#[test]
fn pmt_keeps_the_digits_of_a_small_rate() {
    // Planning's ruling V 2 and V 4 of specs/0065. Each figure is the
    // value worked out in 60-digit decimal arithmetic from the doubles
    // nearest the arguments, shown to 15 digits:
    // PMT(0.0045,36,-25001) = 753.80060961615767283...
    assert_eq!(n("PMT(0.0045,36,-25001)"), "753.800609616158");
    // Type 1 divides by 1 + rate: 750.42370295286975917...
    assert_eq!(n("PMT(0.0045,36,-25001,0,1)"), "750.42370295287");
    // A future value of 1000: 728.14979126424544207... Its 15th digit
    // lies near a half, so the double is held to two units in the last
    // place of it rather than to its 15 digits.
    let exact = 728.149_791_264_245_4_f64;
    let Ok(Value::Number(v)) = eval_in(&mut Grid::default(), "PMT(0.0045,36,-25001,1000)") else {
        panic!("a number");
    };
    assert!((v - exact).abs() <= 2.0 * f64::EPSILON * exact, "{v}");
    // A rate near 1E-9, where 1 + rate keeps only seven of its digits.
    // For a small rate r, n periods and a present value -P, PMT is
    // (P/n)(1 + (n+1)r/2 + (n^2-1)r^2/12 + ...); with P 1200, n 12 and r
    // 1E-9 that is 100(1 + 6.5E-9 + 1.19E-17) = 100.00000065000000119.
    // The power taken as written gives 99.9999929259636.
    assert_eq!(n("PMT(1E-9,12,-1200)"), "100.00000065");
}

#[test]
fn pmt_gives_excels_two_values_of_the_first_round_bit_for_bit() {
    // specs/0066 ruling G 2: Excel's values in the first round of part 6's
    // check (records/logs/m11p6-p3, R84p001 pre and post), 753.77045879780576
    // and 753.80060961615766 as Excel printed them, each the double nearest
    // the exact payment; written below by their shortest text.
    for (text, want) in [
        ("PMT(0.0045,36,-25000)", 753.770_458_797_805_8_f64),
        ("PMT(0.0045,36,-25001)", 753.800_609_616_157_7_f64),
    ] {
        let Ok(Value::Number(v)) = eval_in(&mut Grid::default(), text) else {
            panic!("{text}: a number");
        };
        assert_eq!(v.to_bits(), want.to_bits(), "{text}: {v:?}");
    }
}

#[test]
fn pmt_at_a_rate_of_minus_1_and_below_is_num() {
    // Round 2 of part 6's check (specs/0066 ruling J 7): F27t015,
    // F27t017, R56b; F27t016 agreed.
    assert_eq!(n("PMT(-2,3,100)"), NUM);
    assert_eq!(n("PMT(-2,2,100)"), NUM);
    assert_eq!(n("PMT(-1,3,100)"), NUM);
    // Just above -1 the payment is worked out.
    assert!(n("PMT(-0.5,3,100)").parse::<f64>().is_ok());
}

#[test]
fn pmt_reads_its_arguments_as_arithmetic_does() {
    assert_eq!(n("PMT(\"0\",\"4\",100)"), "-25");
    assert_eq!(n("PMT(0,TRUE,100)"), "-100");
    assert_eq!(n("PMT(A5,1,1)"), V);
    assert_eq!(n("PMT(NA(),B5,1)"), NA);
    assert_eq!(n("PMT(0,B5,NA())"), DIV0);
    assert_eq!(n("PMT(0,1,\"1/2/2020\")"), "refused date_text_not_read");
}

#[test]
fn slope_reads_pairs() {
    assert_eq!(n("SLOPE(A1:A3,B1:B3)"), "0.5");
    assert_eq!(n("SLOPE(B1:B3,A1:A3)"), "2");
    // A pair with a text, a boolean or an empty cell is skipped.
    assert_eq!(n("SLOPE(G1:G4,H1:H4)"), "0.5");
    assert_eq!(n("SLOPE(A1:A4,B1:B4)"), "0.5");
    assert_eq!(n("SLOPE(A2:A4,B1:B3)"), "0.5");
    // Different numbers of cells.
    assert_eq!(n("SLOPE(A1:A3,B1:B4)"), NA);
    // No variance, and no pair.
    assert_eq!(n("SLOPE(A1:A3,C1:C3)"), DIV0);
    assert_eq!(n("SLOPE(A7:A9,B1:B3)"), DIV0);
    assert_eq!(n("SLOPE(1,2)"), DIV0);
    // An error by place, ys first.
    assert_eq!(n("SLOPE(A4:A5,B4:B5)"), DIV0);
    assert_eq!(n("SLOPE(B4:B5,A4:A5)"), DIV0);
    // Shapes that differ with as many cells pair by place (choice 3).
    assert_eq!(n("SLOPE(A1:A3,D1:F1)"), "0.5");
    // An argument written empty is #VALUE! (specs/0066 ruling J 7, R58b).
    assert_eq!(n("SLOPE(A1:A3,)"), V);
    assert_eq!(n("SLOPE(,A1:A3)"), V);
}

#[test]
fn slope_takes_both_arguments_as_arrays() {
    for text in ["SLOPE(A1:A3*2,B1:B3)", "SLOPE(A1:A3,ABS(B1:B3))"] {
        let r = refused(text);
        assert_eq!(r.class, Class::ArrayArgument, "{text}");
        assert_eq!(r.function.as_deref(), Some("SLOPE"));
    }
    assert_eq!(n("SLOPE((A1:A3),B1:B3)"), "0.5");
}

/// Four pairs off a line: x 1, 2, 3, 4 in J1:J4, y 2, 1, 4, 3 in K1:K4.
fn scattered(text: &str) -> String {
    let mut grid = Grid::default();
    for (row, (x, y)) in [(1.0, 2.0), (2.0, 1.0), (3.0, 4.0), (4.0, 3.0)]
        .into_iter()
        .enumerate()
    {
        let row = row as u32 + 1;
        grid = grid
            .with("", row, 10, Value::Number(x))
            .with("", row, 11, Value::Number(y));
    }
    show(&eval_in(&mut grid, text).unwrap())
}

#[test]
fn intercept_and_correl_read_pairs_as_slope_does() {
    assert_eq!(scattered("SLOPE(K1:K4,J1:J4)"), "0.6");
    assert_eq!(scattered("INTERCEPT(K1:K4,J1:J4)"), "1");
    assert_eq!(scattered("CORREL(K1:K4,J1:J4)"), "0.6");
    assert_eq!(scattered("CORREL(J1:J4,K1:K4)"), "0.6");
    assert_eq!(n("INTERCEPT(B1:B3,A1:A3)"), "0");
    assert_eq!(n("CORREL(A1:A3,B1:B3)"), "1");
    // A pair with an empty cell is skipped: (1, 2), (2, 3), (3, 4).
    assert_eq!(n("INTERCEPT(H1:H4,A1:A4)"), "1");
    // Different numbers of cells, no variance, no pair, an argument empty.
    assert_eq!(n("INTERCEPT(A1:A3,B1:B4)"), NA);
    assert_eq!(n("CORREL(A1:A3,B1:B4)"), NA);
    assert_eq!(n("INTERCEPT(A1:A3,C1:C3)"), DIV0);
    assert_eq!(n("CORREL(A1:A3,C1:C3)"), DIV0);
    // CORREL is #DIV/0! for its first argument all equal too.
    assert_eq!(n("CORREL(C1:C3,A1:A3)"), DIV0);
    assert_eq!(n("INTERCEPT(C1:C3,A1:A3)"), "5");
    assert_eq!(n("CORREL(A7:A9,B1:B3)"), DIV0);
    assert_eq!(n("INTERCEPT(A1:A3,)"), V);
    assert_eq!(n("CORREL(,A1:A3)"), V);
    // An error by place, the first argument first.
    assert_eq!(n("INTERCEPT(A4:A5,B4:B5)"), DIV0);
    assert_eq!(n("CORREL(B4:B5,A4:A5)"), DIV0);
}

#[test]
fn intercept_and_correl_take_both_arguments_as_arrays() {
    for (text, name) in [
        ("INTERCEPT(A1:A3*2,B1:B3)", "INTERCEPT"),
        ("CORREL(A1:A3,ABS(B1:B3))", "CORREL"),
    ] {
        let r = refused(text);
        assert_eq!(r.class, Class::ArrayArgument, "{text}");
        assert_eq!(r.function.as_deref(), Some(name));
    }
}

#[test]
fn covariance_over_the_count_and_over_one_less() {
    // specs/0074 P3. x 1, 2, 3, 4 and y 2, 1, 4, 3: the products add to 3.
    assert_eq!(scattered("_xlfn.COVARIANCE.P(J1:J4,K1:K4)"), "0.75");
    assert_eq!(scattered("_xlfn.COVARIANCE.S(J1:J4,K1:K4)"), "1");
    assert_eq!(scattered("_xlfn.COVARIANCE.P(K1:K4,J1:J4)"), "0.75");
    // (1, 2), (2, 4), (3, 6): 4 over 3 and over 2.
    assert_eq!(n("_xlfn.COVARIANCE.P(A1:A3,B1:B3)"), "1.33333333333333");
    assert_eq!(n("_xlfn.COVARIANCE.S(A1:A3,B1:B3)"), "2");
    assert_eq!(n("_xlfn.COVARIANCE.P(A1:A3,C1:C3)"), "0");
    // A pair with a text, a boolean or an empty cell is left out whole: of
    // G1:G4 = 1, "x", 2, TRUE and H1:H4 = 2 to 5, (1, 2) and (2, 4) stay.
    assert_eq!(n("_xlfn.COVARIANCE.P(G1:G4,H1:H4)"), "0.5");
    assert_eq!(n("_xlfn.COVARIANCE.S(H1:H4,G1:G4)"), "1");
    assert_eq!(n("_xlfn.COVARIANCE.S(A1:A4,B1:B4)"), "2");
    // Another shape pairs by place.
    assert_eq!(n("_xlfn.COVARIANCE.S(A1:A3,D1:F1)"), "2");
}

#[test]
fn covariances_errors() {
    for f in ["_xlfn.COVARIANCE.P", "_xlfn.COVARIANCE.S"] {
        let c = |arguments: &str| n(&format!("{f}({arguments})"));
        // Different numbers of cells, no pair, an argument written empty.
        assert_eq!(c("A1:A3,B1:B4"), NA, "{f}");
        assert_eq!(c("A7:A9,B1:B3"), DIV0, "{f}");
        assert_eq!(c("A1:A3,"), V, "{f}");
        assert_eq!(c(",A1:A3"), V, "{f}");
        // The first error by place, and one written.
        assert_eq!(c("A4:A5,B4:B5"), DIV0, "{f}");
        assert_eq!(c("B4:B5,A4:A5"), DIV0, "{f}");
        assert_eq!(c("#N/A,A1:A3"), NA, "{f}");
        for arguments in ["A1:A3*2,B1:B3", "A1:A3,ABS(B1:B3)"] {
            let r = refused(&format!("{f}({arguments})"));
            assert_eq!(r.class, Class::ArrayArgument, "{f}({arguments})");
        }
    }
    // One pair: 0 over 1, and nothing over 0.
    assert_eq!(n("_xlfn.COVARIANCE.P(3,4)"), "0");
    assert_eq!(n("_xlfn.COVARIANCE.S(3,4)"), DIV0);
    assert_eq!(n("_xlfn.COVARIANCE.P(A1,B1)"), "0");
    assert_eq!(n("_xlfn.COVARIANCE.S(A1,B1)"), DIV0);
    // One pair of large numbers: 0, as for any one pair.
    assert_eq!(n("_xlfn.COVARIANCE.P(1E300,1E300)"), "0");
}

#[test]
fn p3_a_covariance_past_the_doubles_is_num() {
    // specs/0074 ruling O 1: the products are 1E400.
    let mut grid = Grid::default();
    for (row, x) in [(1, 1E200), (2, -1E200)] {
        grid = grid
            .with("", row, 1, Value::Number(x))
            .with("", row, 2, Value::Number(x));
    }
    for f in ["_xlfn.COVARIANCE.P", "_xlfn.COVARIANCE.S"] {
        let v = eval_in(&mut grid, &format!("{f}(A1:A2,B1:B2)")).expect("evaluated");
        assert_eq!(show(&v), NUM, "{f}");
    }
}

/// A formula's value over pairs, x in A1 and down and y in B1 and down.
fn of_pairs(x: &[f64], y: &[f64], text: &str) -> Value {
    let mut grid = Grid::default();
    for (row, (&x, &y)) in (1..).zip(x.iter().zip(y)) {
        grid = grid
            .with("", row, 1, Value::Number(x))
            .with("", row, 2, Value::Number(y));
    }
    eval_in(&mut grid, text).expect(text)
}

#[test]
fn correl_of_very_large_and_very_small_numbers() {
    // specs/0075 ruling K 1: 0.4.0 gave 0 and 1.049746552060079, the product
    // of the two spreads being past the doubles or below them.
    for x in [[1e150, -1e150, 3e150], [1e-81, 2e-81, 4e-81]] {
        let got = of_pairs(&x, &x, "CORREL(A1:A3,B1:B3)");
        assert_eq!(got, Value::Number(1.0), "{x:?}");
        let turned = x.map(|x| -x);
        let got = of_pairs(&x, &turned, "CORREL(A1:A3,B1:B3)");
        assert_eq!(got, Value::Number(-1.0), "{x:?}");
    }
}

#[test]
fn equal_xs_that_do_not_sum_exactly_are_div0() {
    // specs/0075 ruling K 1: the plain mean of three 0.1 is another double, so
    // 0.4.0 gave SLOPE 0 and INTERCEPT 2.
    let (x, y) = ([0.1; 3], [1.0, 2.0, 3.0]);
    for text in [
        "SLOPE(B1:B3,A1:A3)",
        "INTERCEPT(B1:B3,A1:A3)",
        "CORREL(B1:B3,A1:A3)",
        "CORREL(A1:A3,B1:B3)",
    ] {
        assert_eq!(show(&of_pairs(&x, &y, text)), DIV0, "{text}");
    }
    // Equal ys are a flat line, and no covariance.
    assert_eq!(show(&of_pairs(&x, &y, "SLOPE(A1:A3,B1:B3)")), "0");
    assert_eq!(
        of_pairs(&x, &y, "INTERCEPT(A1:A3,B1:B3)"),
        Value::Number(0.1)
    );
    for f in ["_xlfn.COVARIANCE.P", "_xlfn.COVARIANCE.S"] {
        assert_eq!(show(&of_pairs(&x, &y, &format!("{f}(A1:A3,B1:B3)"))), "0");
    }
}

#[test]
fn intercept_2_and_its_like_are_excels_recorded_answers() {
    // specs/0075 ruling L 2, records/logs/m12p4-excel/round1-results-cases12.txt
    // lines 187, 188 and 191. The double nearest the second's true value is 0.2.
    for (id, y, x, want) in [
        (
            "intercept-1",
            &[1.0, 2.0, 3.0][..],
            &[2.0, 4.0, 7.0][..],
            0.289_473_684_210_526_3,
        ),
        (
            "intercept-2",
            &[1.0, 3.0],
            &[2.0, 7.0],
            0.199_999_999_999_999_96,
        ),
        ("intercept-5", &[5.0, 5.0, 5.0], &[1.0, 2.0, 3.0], 5.0),
    ] {
        let got = of_pairs(x, y, "INTERCEPT(B1:B3,A1:A3)");
        assert_eq!(got, Value::Number(want), "{id}");
    }
}

#[test]
fn pairs_too_far_apart_are_num() {
    // A number further from the first than the largest double, on either side.
    let (far, near) = ([1.7e308, -1.7e308, 0.0], [1.0, 2.0, 4.0]);
    for f in [
        "SLOPE",
        "INTERCEPT",
        "CORREL",
        "_xlfn.COVARIANCE.P",
        "_xlfn.COVARIANCE.S",
    ] {
        let text = format!("{f}(A1:A3,B1:B3)");
        assert_eq!(show(&of_pairs(&far, &near, &text)), NUM, "{text}");
        assert_eq!(show(&of_pairs(&near, &far, &text)), NUM, "{text}");
    }
}
