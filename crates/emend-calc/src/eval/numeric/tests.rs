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

#[test]
fn p2_the_pairs_of_the_pages() {
    // specs/0075 "Statistics (P2)", x in A and y in B; Python's exact values,
    // which round to the pages'.
    let (a, b) = ([9.0, 7.0, 5.0, 3.0, 1.0], [10.0, 6.0, 1.0, 5.0, 3.0]);
    let got = of_pairs(&a, &b, "PEARSON(A1:A5,B1:B5)");
    assert_eq!(show(&got), "0.699378606180235");
    let (x, y) = (
        [6.0, 5.0, 11.0, 7.0, 5.0, 4.0, 4.0],
        [2.0, 3.0, 9.0, 1.0, 8.0, 7.0, 5.0],
    );
    for (text, want) in [
        ("RSQ(B1:B7,A1:A7)", "0.0579501915708812"),
        ("STEYX(B1:B7,A1:A7)", "3.30571895021004"),
        // SUMX2MY2's first list is the page's 2, 3, 9 and on.
        ("SUMX2MY2(B1:B7,A1:A7)", "-55"),
        ("SUMX2PY2(B1:B7,A1:A7)", "521"),
        ("SUMXMY2(B1:B7,A1:A7)", "79"),
    ] {
        assert_eq!(show(&of_pairs(&x, &y, text)), want, "{text}");
    }
    let (x, y) = ([20.0, 28.0, 31.0, 38.0, 40.0], [6.0, 7.0, 9.0, 15.0, 21.0]);
    let got = of_pairs(&x, &y, "FORECAST(30,B1:B5,A1:A5)");
    assert_eq!(show(&got), "10.6072530864198");
    let (x, y) = ([4.0, 7.0, 2.0], [1.0, 5.0, 3.0]);
    let got = of_pairs(&x, &y, "COVAR(A1:A3,B1:B3)");
    assert_eq!(show(&got), "2");
}

#[test]
fn p2_pairs_none_too_few_and_no_variance() {
    // Over A7:A9 empty; one pair; two; C all 5, and three 0.1 that do not sum
    // exactly.
    let tenths = [0.1; 3];
    for (f, none, one, two, equal_y, equal_x) in [
        ("COVAR", DIV0, "0", "0.5", "0", "0"),
        ("PEARSON", NA, DIV0, "1", DIV0, DIV0),
        ("RSQ", NA, DIV0, "1", DIV0, DIV0),
        ("STEYX", DIV0, DIV0, DIV0, "0", DIV0),
        ("SUMX2MY2", "0", "3", "15", "61", "-61"),
        ("SUMX2PY2", "0", "5", "25", "89", "89"),
        ("SUMXMY2", "0", "1", "5", "29", "29"),
    ] {
        assert_eq!(n(&format!("{f}(A7:A9,B1:B3)")), none, "{f}");
        assert_eq!(n(&format!("{f}(B1:B1,A1:A1)")), one, "{f}");
        assert_eq!(n(&format!("{f}(B1:B2,A1:A2)")), two, "{f}");
        if !f.starts_with("SUM") {
            assert_eq!(n(&format!("{f}(C1:C3,A1:A3)")), equal_y, "{f}");
            assert_eq!(n(&format!("{f}(A1:A3,C1:C3)")), equal_x, "{f}");
            let got = of_pairs(&tenths, &[1.0, 2.0, 4.0], &format!("{f}(B1:B3,A1:A3)"));
            assert_eq!(show(&got), equal_x, "{f}");
        }
        // Different numbers of cells, one count in another shape, an argument
        // written empty, and an error by place.
        assert_eq!(n(&format!("{f}(A1:A3,B1:B4)")), NA, "{f}");
        let turned = n(&format!("{f}(A1:A3,D1:F1)"));
        assert_eq!(turned, n(&format!("{f}(A1:A3,B1:B3)")), "{f}");
        assert_eq!(n(&format!("{f}(A1:A3,)")), V, "{f}");
        assert_eq!(n(&format!("{f}(B5,#N/A)")), DIV0, "{f}");
        assert_eq!(n(&format!("{f}(#N/A,B5)")), NA, "{f}");
        // A pair with a text or a boolean is left out: rows 1 and 3 stay.
        let kept = of_pairs(&[1.0, 2.0], &[2.0, 4.0], &format!("{f}(A1:A2,B1:B2)"));
        assert_eq!(n(&format!("{f}(G1:G4,H1:H4)")), show(&kept), "{f}");
    }
}

#[test]
fn pearson_and_correl_part_over_no_pair_alone() {
    assert_eq!(n("CORREL(A7:A9,B1:B3)"), DIV0);
    assert_eq!(n("PEARSON(A7:A9,B1:B3)"), NA);
    assert_eq!(scattered("PEARSON(K1:K4,J1:J4)"), "0.6");
    // Rounded once, and not the square of the rounded correlation.
    assert_eq!(scattered("RSQ(K1:K4,J1:J4)"), "0.36");
}

#[test]
fn steyx_at_three_pairs_and_on_a_line() {
    let (x, y) = ([4.0, 7.0, 2.0], [1.0, 5.0, 3.0]);
    let got = of_pairs(&x, &y, "STEYX(B1:B3,A1:A3)");
    assert_eq!(show(&got), "2.27109989583068");
    // Over whole numbers a line leaves nothing; over the others here -2E-31 of
    // the terms, which is below the bound of its error.
    for (x, y) in [
        ([1.0, 2.0, 4.0], [7.0, 14.0, 28.0]),
        ([0.1, 0.2, 0.4], [0.4, 0.5, 0.7]),
    ] {
        let got = of_pairs(&x, &y, "STEYX(B1:B3,A1:A3)");
        assert_eq!(got, Value::Number(0.0), "{y:?}");
    }
}

/// specs/0075 ruling N 1: each gave some 10^-32 before, where the true value
/// is 0.
fn is_0(x: &[f64], y: &[f64], text: &str) {
    assert_eq!(of_pairs(x, y, text), Value::Number(0.0), "{text}");
}

#[test]
fn correl_of_1_3_4_and_2_6_1_is_0() {
    let (x, y) = ([1.0, 3.0, 4.0], [2.0, 6.0, 1.0]);
    is_0(&x, &y, "CORREL(A1:A3,B1:B3)");
    let got = of_pairs(&x, &y, "CORREL(A1:A3,B1:B3)=0");
    assert_eq!(got, Value::Boolean(true));
}

/// specs/0075 ruling P 1: this was 6.90101989079145E-9, on y = 3x + 584581.
#[test]
fn steyx_of_large_whole_numbers_on_a_line_is_0() {
    let x = [34_485_754.0, 33_335_965.0, -5_515_018.0];
    let y = [104_041_843.0, 100_592_476.0, -15_960_473.0];
    is_0(&x, &y, "STEYX(B1:B3,A1:A3)");
}

/// specs/0075 ruling P 1: this was -2.5261492308782018E-33; the doubles' own
/// covariance is 0.
#[test]
fn correl_of_decimals_without_a_covariance_is_0() {
    let (x, y) = ([0.8, 0.0, 0.4, 0.1], [0.2, 0.2, 0.8, 0.4]);
    is_0(&x, &y, "CORREL(A1:A4,B1:B4)");
}

/// specs/0075 ruling R 1: a limit. The true values are 5E-41, 1E-40 and 1E-40,
/// and they lie below the bound, which goes with the widest distances. With
/// 1E-30 in their place they lie above it.
#[test]
fn a_covariance_of_numbers_more_than_10_30_apart_is_0() {
    let y = [0.0, 0.0, 1.0, -1.0];
    for (text, above) in [
        ("_xlfn.COVARIANCE.P(A1:A4,B1:B4)", 5e-31),
        ("CORREL(A1:A4,B1:B4)", 1e-30),
        ("SLOPE(B1:B4,A1:A4)", 1e-30),
    ] {
        is_0(&[1.0, -1.0, 1e-40, -1e-40], &y, text);
        let got = of_pairs(&[1.0, -1.0, 1e-30, -1e-30], &y, text);
        assert_eq!(got, Value::Number(above), "{text}");
    }
}

/// specs/0075 ruling P 1: a slope below its bound is 0 wherever x is, so the
/// line's value is the mean of the ys.
#[test]
fn forecast_far_away_on_a_flat_line_is_the_mean() {
    let (x, y) = ([0.8, 0.0, 0.4, 0.1], [0.2, 0.2, 0.8, 0.4]);
    let got = of_pairs(&x, &y, "FORECAST(1E35,B1:B4,A1:A4)");
    assert_eq!(got, Value::Number(0.4));
}

/// specs/0075 ruling S 1: x less the first of the xs passes the doubles; each
/// but the second was `#NUM!`.
#[test]
fn forecast_further_from_the_first_x_than_the_largest_double() {
    let (x, y) = ([-1e308, 0.0], [1.0, 2.0]);
    let (back, down) = ([0.0, -1e308], [2.0, 1.0]);
    for (x, y, text, want) in [
        (x, y, "FORECAST(1E308,B1:B2,A1:A2)", 3.0),
        (back, down, "FORECAST(1E308,B1:B2,A1:A2)", 3.0),
        (x, y, "FORECAST(8E307,B1:B2,A1:A2)", 2.8),
    ] {
        assert_eq!(of_pairs(&x, &y, text), Value::Number(want), "{x:?} {text}");
    }
    let x = [-9e307, -8e307, -7e307];
    let got = of_pairs(&x, &[1.0, 2.0, 3.0], "FORECAST(9E307,B1:B3,A1:A3)");
    assert_eq!(got, Value::Number(19.0));
}

#[test]
fn slope_over_1_3_4_and_2_6_1_is_0() {
    is_0(&[1.0, 3.0, 4.0], &[2.0, 6.0, 1.0], "SLOPE(B1:B3,A1:A3)");
}

#[test]
fn covariance_p_of_1_3_4_and_2_6_1_is_0() {
    let text = "_xlfn.COVARIANCE.P(A1:A3,B1:B3)";
    is_0(&[1.0, 3.0, 4.0], &[2.0, 6.0, 1.0], text);
}

#[test]
fn forecast_at_0_of_a_line_through_0_is_0() {
    let y = [5.0, 10.0, 20.0];
    is_0(&[1.0, 2.0, 4.0], &y, "FORECAST(0,B1:B3,A1:A3)");
}

#[test]
fn forecast_reads_x_first_and_its_limits() {
    let (x, y) = ([4.0, 7.0, 2.0], [1.0, 5.0, 3.0]);
    let got = of_pairs(&x, &y, "FORECAST(6,B1:B3,A1:A3)");
    assert_eq!(show(&got), "3.78947368421053");
    for (text, want) in [
        ("FORECAST(TRUE,B1:B3,A1:A3)", "2"),
        ("FORECAST(,B1:B3,A1:A3)", "0"),
        ("FORECAST(A1:A3,B1:B3,A1:A3)", "refused area"),
        // Its error before the areas'.
        ("FORECAST(#N/A,B4:B5,A4:A5)", NA),
        ("FORECAST(\"x\",B4:B5,A4:A5)", V),
        ("FORECAST(1,B4:B5,A4:A5)", DIV0),
        ("FORECAST(1,A7:A9,B1:B3)", NA),
        ("FORECAST(1,B1:B1,A1:A1)", DIV0),
        ("FORECAST(1,A1:A3,C1:C3)", DIV0),
        ("FORECAST(9,C1:C3,A1:A3)", "5"),
        ("FORECAST(1,A1:A3,B1:B4)", NA),
        ("FORECAST(1,A1:A3,)", V),
        ("FORECAST(1,,A1:A3)", V),
    ] {
        assert_eq!(n(text), want, "{text}");
    }
    let got = of_pairs(&[0.1; 3], &[1.0, 2.0, 4.0], "FORECAST(1,B1:B3,A1:A3)");
    assert_eq!(show(&got), DIV0);
    // An x more than 2^996 of the xs' widest distance away.
    let near = [1.0, 1.0 + f64::EPSILON, 1.0];
    let got = of_pairs(&near, &[1.0, 2.0, 4.0], "FORECAST(1E300,B1:B3,A1:A3)");
    assert_eq!(show(&got), NUM);
    // A line's value a hair below 0 is 0 and not -0.
    let got = of_pairs(
        &[1.0, 2.0, 3.0],
        &[-0.0, -5e-324, 0.0],
        "FORECAST(2,B1:B3,A1:A3)",
    );
    assert!(
        matches!(got, Value::Number(v) if v.to_bits() == 0),
        "{got:?}"
    );
}

#[test]
fn p2_pairs_past_the_doubles_are_num() {
    let (far, near) = ([1.7e308, -1.7e308, 0.0], [1.0, 2.0, 4.0]);
    for f in ["COVAR(", "PEARSON(", "RSQ(", "STEYX(", "FORECAST(1,"] {
        let text = format!("{f}A1:A3,B1:B3)");
        assert_eq!(show(&of_pairs(&far, &near, &text)), NUM, "{text}");
        assert_eq!(show(&of_pairs(&near, &far, &text)), NUM, "{text}");
    }
    let squares = [1e200, 0.0, 0.0];
    for f in ["SUMX2MY2", "SUMX2PY2", "SUMXMY2"] {
        let text = format!("{f}(A1:A3,B1:B3)");
        assert_eq!(show(&of_pairs(&squares, &near, &text)), NUM, "{text}");
        assert_eq!(show(&of_pairs(&near, &squares, &text)), NUM, "{text}");
    }
}

#[test]
fn p2_the_pairs_take_their_arguments_as_arrays() {
    for (name, before) in [
        ("COVAR", ""),
        ("PEARSON", ""),
        ("RSQ", ""),
        ("STEYX", ""),
        ("FORECAST", "1,"),
        ("SUMX2MY2", ""),
        ("SUMX2PY2", ""),
        ("SUMXMY2", ""),
    ] {
        for rest in ["A1:A3*2,B1:B3", "A1:A3,ABS(B1:B3)"] {
            let text = format!("{name}({before}{rest})");
            let r = refused(&text);
            assert_eq!(r.class, Class::ArrayArgument, "{text}");
            assert_eq!(r.function.as_deref(), Some(name));
        }
    }
    // FORECAST's x is one value, and no array place.
    assert_eq!(n("FORECAST(A1:A3*2,B1:B3,A1:A3)"), "refused area");
}

#[test]
fn a_covariance_or_a_slope_below_the_doubles_is_0_and_not_minus_0() {
    let (x, y) = ([1e-200, 2e-200, 4e-200], [-1e-200, -2e-200, -4e-200]);
    let wide = [1e200, 2e200, 4e200];
    for (x, text) in [
        (&x, "_xlfn.COVARIANCE.P(A1:A3,B1:B3)"),
        (&x, "_xlfn.COVARIANCE.S(A1:A3,B1:B3)"),
        (&x, "COVAR(A1:A3,B1:B3)"),
        (&wide, "SLOPE(B1:B3,A1:A3)"),
    ] {
        let got = of_pairs(x, &y, text);
        assert!(
            matches!(got, Value::Number(v) if v.to_bits() == 0),
            "{text}: {got:?}"
        );
    }
}
