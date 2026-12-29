//! Tests of `MEDIAN`, `MODE`, `PERCENTILE` and `QUARTILE` (`specs/0068`,
//! "Logic, information, counting and statistics (P1)", and ruling A): each
//! function, its readers, each error and each rule the module documents as
//! chosen. No corpus is read.

use crate::eval::tests::{Grid, NA, V, ev, eval_in, refused, show};
use crate::eval::{Class, Value};
use crate::value::ErrorValue;

const NUM: &str = "#NUM!";
const DIV0: &str = "#DIV/0!";

/// A1:A6 = 3, 1, "x", TRUE, empty, 2; B1:B4 = 1, 2, 2, 1; C1:C3 = 7, #N/A,
/// 7; D1:D4 = 1, 2, 3, 4; E1:E3 = -0, 0, 5.
fn grid() -> Grid {
    let mut grid = Grid::default()
        .with("", 1, 1, Value::Number(3.0))
        .with("", 2, 1, Value::Number(1.0))
        .with("", 3, 1, Value::Text("x".into()))
        .with("", 4, 1, Value::Boolean(true))
        .with("", 6, 1, Value::Number(2.0))
        .with("", 1, 3, Value::Number(7.0))
        .with("", 2, 3, Value::Error(ErrorValue::NA))
        .with("", 3, 3, Value::Number(7.0))
        .with("", 1, 5, Value::Number(-0.0))
        .with("", 2, 5, Value::Number(0.0))
        .with("", 3, 5, Value::Number(5.0));
    for (row, b) in [1.0, 2.0, 2.0, 1.0].into_iter().enumerate() {
        let row = row as u32 + 1;
        grid =
            grid.with("", row, 2, Value::Number(b))
                .with("", row, 4, Value::Number(f64::from(row)));
    }
    grid
}

fn g(text: &str) -> String {
    match eval_in(&mut grid(), text) {
        Ok(v) => show(&v),
        Err(r) => panic!("{text:?}: {r:?}"),
    }
}

#[test]
fn median_takes_numbers_as_sum_does() {
    // A1:A6: 3, 1 and 2 are numbers.
    assert_eq!(g("MEDIAN(A1:A6)"), "2");
    assert_eq!(g("MEDIAN(D1:D4)"), "2.5");
    assert_eq!(g("MEDIAN(A3:A5)"), NUM);
    assert_eq!(g("MEDIAN(C1:C3)"), NA);
    // Written: 1, TRUE (1), "3"; a missing argument is 0 (chosen).
    assert_eq!(ev("MEDIAN(1,TRUE,\"3\",)"), "1");
    assert_eq!(ev("MEDIAN(\"x\")"), V);
}

#[test]
fn mode_gives_the_first_most_frequent() {
    // 1 and 2 are each taken twice; 1 is read first.
    assert_eq!(g("MODE(B1:B4)"), "1");
    assert_eq!(ev("MODE(2,1,1,2)"), "2");
    assert_eq!(ev("MODE(3,1,1,2,2,2)"), "2");
    // None repeats, or no number.
    assert_eq!(g("MODE(D1:D4)"), NA);
    assert_eq!(g("MODE(A3:A5)"), NA);
    // An error is the result.
    assert_eq!(g("MODE(C1:C3)"), NA);
    assert_eq!(g("MODE(B1:B4,1/0)"), DIV0);
    // Chosen: compared exactly; -0 and 0 are one number.
    assert_eq!(g("MODE(E1:E3)"), "0");
    assert_eq!(ev("MODE(0.1+0.2,0.3,0.3)"), "0.3");
    assert_eq!(ev("MODE(1,TRUE)"), "1");
}

#[test]
fn mode_refuses_a_missing_argument_where_median_takes_0() {
    // specs/0071 ruling K 1.
    assert_eq!(ev("MODE(0,,1)"), V);
    assert_eq!(ev("MODE(1,,1)"), V);
    assert_eq!(ev("MODE(1,1,)"), V);
    // The first in reading order: an error before it, then one after it.
    assert_eq!(ev("MODE(1/0,)"), DIV0);
    assert_eq!(ev("MODE(,1/0)"), V);
    assert_eq!(ev("MEDIAN(2,,4)"), "2");
    // An empty value a function gives is still 0 (A5 is empty).
    assert_eq!(g("MODE(IFERROR(A5,1),0)"), "0");
}

#[test]
fn percentile_interpolates_as_excels_inclusive_form() {
    assert_eq!(g("PERCENTILE(D1:D4,0)"), "1");
    assert_eq!(g("PERCENTILE(D1:D4,1)"), "4");
    assert_eq!(g("PERCENTILE(D1:D4,0.5)"), "2.5");
    assert_eq!(g("PERCENTILE(D1:D4,0.25)"), "1.75");
    assert_eq!(g("PERCENTILE(A1:A6,0.5)"), "2");
    assert_eq!(ev("PERCENTILE(7,0.3)"), "7");
    // k outside 0 to 1, or no number.
    assert_eq!(g("PERCENTILE(D1:D4,-0.1)"), NUM);
    assert_eq!(g("PERCENTILE(D1:D4,1.1)"), NUM);
    assert_eq!(g("PERCENTILE(A3:A5,0.5)"), NUM);
    // Chosen: k's error first, then the array's, then k's range.
    assert_eq!(g("PERCENTILE(C1:C3,1/0)"), DIV0);
    assert_eq!(g("PERCENTILE(C1:C3,0.5)"), NA);
    assert_eq!(g("PERCENTILE(C1:C3,2)"), NA);
    assert_eq!(ev("PERCENTILE(1,\"x\")"), V);
}

#[test]
fn quartile_truncates_its_quart() {
    assert_eq!(g("QUARTILE(D1:D4,0)"), "1");
    assert_eq!(g("QUARTILE(D1:D4,1)"), "1.75");
    assert_eq!(g("QUARTILE(D1:D4,2)"), "2.5");
    assert_eq!(g("QUARTILE(D1:D4,3)"), "3.25");
    assert_eq!(g("QUARTILE(D1:D4,4)"), "4");
    assert_eq!(g("QUARTILE(D1:D4,1.9)"), "1.75");
    assert_eq!(g("QUARTILE(D1:D4,4.5)"), "4");
    assert_eq!(g("QUARTILE(D1:D4,-0.5)"), "1");
    assert_eq!(g("QUARTILE(D1:D4,-1)"), NUM);
    assert_eq!(g("QUARTILE(D1:D4,5)"), NUM);
    assert_eq!(g("QUARTILE(C1:C3,1)"), NA);
    assert_eq!(g("QUARTILE(C1:C3,1/0)"), DIV0);
}

#[test]
fn percentile_and_quartile_take_their_array_as_an_array() {
    for (text, name) in [
        ("PERCENTILE(D1:D4*1,0.5)", "PERCENTILE"),
        ("QUARTILE(ABS(D1:D4),1)", "QUARTILE"),
    ] {
        let r = refused(text);
        assert_eq!(r.class, Class::ArrayArgument, "{text}");
        assert_eq!(r.function.as_deref(), Some(name));
    }
}

#[test]
fn mode_finds_a_repeat_only_when_numbers_that_print_alike_are_equal() {
    // specs/0068 ruling J 1: 0.1+0.2 and 0.3 print alike and are two
    // doubles. Compared exactly (the chosen rule), 1 is taken three times
    // and each of the others twice, so 1 is the mode; compared as equal,
    // the four would be one number taken four times. No tie either way.
    assert_eq!(ev("MODE(0.1+0.2,0.1+0.2,0.3,0.3,1,1,1)"), "1");
    // Read from cells the same.
    let mut grid = Grid::default()
        .with("", 1, 1, Value::Number(0.1 + 0.2))
        .with("", 2, 1, Value::Number(0.1 + 0.2))
        .with("", 3, 1, Value::Number(0.3))
        .with("", 4, 1, Value::Number(0.3))
        .with("", 5, 1, Value::Number(1.0))
        .with("", 6, 1, Value::Number(1.0))
        .with("", 7, 1, Value::Number(1.0));
    assert_eq!(show(&eval_in(&mut grid, "MODE(A1:A7)").unwrap()), "1");
}

/// A formula over the numbers in A1 and down.
fn of_column(numbers: &[f64], text: &str) -> Value {
    let mut grid = Grid::default();
    for (row, &n) in (1..).zip(numbers) {
        grid = grid.with("", row, 1, Value::Number(n));
    }
    eval_in(&mut grid, text).expect(text)
}

#[test]
fn p2_the_examples_of_the_pages() {
    // specs/0075 "Statistics (P2)": the lists of Microsoft's pages. The values
    // are Python's exact ones, and round to the pages'.
    let (a, b) = ([4.0, 5.0, 8.0, 7.0, 11.0, 4.0, 3.0], 7);
    for (text, want) in [
        ("DEVSQ", "48"),
        ("GEOMEAN", "5.47698696965696"),
        ("HARMEAN", "5.02837596206173"),
    ] {
        assert_eq!(show(&of_column(&a, &format!("{text}(A1:A{b})"))), want);
    }
    let a = [4.0, 5.0, 6.0, 7.0, 5.0, 4.0, 3.0];
    let got = show(&of_column(&a, "AVEDEV(A1:A7)"));
    assert_eq!(got, "1.02040816326531");
    let a = [3.0, 4.0, 5.0, 2.0, 3.0, 4.0, 5.0, 6.0, 4.0, 7.0];
    let got = show(&of_column(&a, "SKEW(A1:A10)"));
    assert_eq!(got, "0.359543071406797");
    let got = show(&of_column(&a, "KURT(A1:A10)"));
    assert_eq!(got, "-0.151799637208414");
    let a = [4.0, 5.0, 6.0, 7.0, 2.0, 3.0, 4.0, 5.0, 1.0, 2.0, 3.0];
    let got = show(&of_column(&a, "TRIMMEAN(A1:A11,0.2)"));
    assert_eq!(got, "3.77777777777778");
    assert_eq!(ev("STANDARDIZE(42,40,1.5)"), "1.33333333333333");
}

#[test]
fn p2_numbers_are_taken_as_sum_takes_them() {
    // A1:A6 hold 3, 1 and 2 beside "x", TRUE and an empty cell.
    for (text, want) in [
        ("AVEDEV(A1:A6)", "0.666666666666667"),
        ("DEVSQ(A1:A6)", "2"),
        ("GEOMEAN(A1:A6)", "1.81712059283214"),
        ("HARMEAN(A1:A6)", "1.63636363636364"),
        ("SKEW(A1:A6)", "0"),
        ("KURT(A1:A6)", DIV0),
        // Written as arguments.
        ("AVEDEV(\"3\",TRUE)", "1"),
        ("DEVSQ(\"3\",TRUE)", "2"),
        ("GEOMEAN(\"4\",TRUE)", "2"),
        ("HARMEAN(\"3\",TRUE)", "1.5"),
        ("SKEW(\"4\",7,2)", "0.585582726281388"),
        ("KURT(\"4\",7,2,9)", "-2.43281807372176"),
        ("DEVSQ(2,)", "2"),
        ("GEOMEAN(2,)", NUM),
        // One number.
        ("AVEDEV(7)", "0"),
        ("DEVSQ(7)", "0"),
        ("GEOMEAN(7)", "7"),
        ("HARMEAN(7)", "7"),
    ] {
        assert_eq!(g(text), want, "{text}");
    }
    for (f, none) in [
        ("AVEDEV", NUM),
        ("DEVSQ", NUM),
        ("GEOMEAN", NUM),
        ("HARMEAN", NUM),
        ("SKEW", DIV0),
        ("KURT", DIV0),
    ] {
        assert_eq!(g(&format!("{f}(A3:A5)")), none, "{f}");
        assert_eq!(g(&format!("{f}(\"x\",1/0)")), V, "{f}");
        assert_eq!(g(&format!("{f}(C1:C3,1/0)")), NA, "{f}");
    }
}

#[test]
fn geomean_and_harmean_refuse_0_and_below() {
    for f in ["GEOMEAN", "HARMEAN"] {
        for rest in ["0", "2,0", "-1", "2,-1,3"] {
            assert_eq!(ev(&format!("{f}({rest})")), NUM, "{f}({rest})");
        }
        assert_eq!(ev(&format!("{f}(-1,1/0)")), DIV0, "{f}");
        let least = of_column(&[5e-324], &format!("{f}(A1)"));
        let want = if f == "GEOMEAN" {
            "4.94065645841247E-324"
        } else {
            NUM
        };
        assert_eq!(show(&least), want, "{f}");
    }
    // 1 over the number is inside the doubles at 5.7E-309, past them at 5.5E-309.
    assert_eq!(
        of_column(&[5.5e-309], "HARMEAN(A1)"),
        Value::Error(ErrorValue::Num)
    );
    assert!(matches!(of_column(&[5.7e-309], "HARMEAN(A1)"), Value::Number(n) if n > 5.6e-309));
    assert_eq!(
        of_column(&[1e300; 3], "GEOMEAN(A1:A3)"),
        Value::Number(1e300)
    );
}

#[test]
fn skew_and_kurt_at_their_least_counts() {
    assert_eq!(ev("SKEW(4,7)"), DIV0);
    assert_eq!(ev("SKEW(4,7,2)"), "0.585582726281388");
    assert_eq!(ev("KURT(4,7,2)"), DIV0);
    assert_eq!(ev("KURT(4,7,2,9)"), "-2.43281807372176");
}

#[test]
fn p2_equal_numbers_have_no_spread() {
    // The plain mean of three 0.1 is another double.
    for (text, want) in [
        ("AVEDEV(A1:A3)", "0"),
        ("DEVSQ(A1:A3)", "0"),
        ("SKEW(A1:A3)", DIV0),
        ("KURT(A1:A3,0.1)", DIV0),
    ] {
        assert_eq!(show(&of_column(&[0.1; 3], text)), want, "{text}");
    }
}

#[test]
fn p2_past_the_doubles_is_num() {
    for f in ["AVEDEV", "DEVSQ", "SKEW", "KURT"] {
        let text = format!("{f}(1.7E308,-1.7E308,0,1)");
        assert_eq!(ev(&text), NUM, "{text}");
    }
    assert_eq!(ev("DEVSQ(1E200,-1E200)"), NUM);
    assert_eq!(ev("AVEDEV(1E200,-1E200)"), "1E+200");
    assert_eq!(ev("STANDARDIZE(1E300,0,1E-300)"), NUM);
}

#[test]
fn trimmean_drops_an_even_count() {
    let squares: Vec<f64> = (1..=100).map(|r| f64::from(r * r)).collect();
    // 100 times 0.58 is a last bit below 58 as a double: 29 from each end, and
    // not 28. 0.57 of 100 is 57, and drops 56.
    for (percent, want) in [("0.58", 16183.0 / 6.0), ("0.57", 2711.5), ("0", 3383.5)] {
        let text = format!("TRIMMEAN(A1:A100,{percent})");
        assert_eq!(of_column(&squares, &text), Value::Number(want), "{text}");
    }
    let four = [9.0, 1.0, 2.0, 30.0];
    assert_eq!(show(&of_column(&four, "TRIMMEAN(A1:A4,0.49)")), "10.5");
    assert_eq!(show(&of_column(&four, "TRIMMEAN(A1:A4,0.5)")), "5.5");
}

#[test]
fn trimmean_percent_limits() {
    assert_eq!(g("TRIMMEAN(D1:D4,0)"), "2.5");
    for percent in ["-0.01", "1", "1.5"] {
        assert_eq!(g(&format!("TRIMMEAN(D1:D4,{percent})")), NUM, "{percent}");
    }
    // A last bit below 1 reads as all of them; one or two always stay.
    let mut grid = grid().with("", 1, 6, Value::Number(1.0 - f64::EPSILON / 2.0));
    for (text, want) in [
        ("TRIMMEAN(D1:D4,F1)", "2.5"),
        ("TRIMMEAN(D1:D3,F1)", "2"),
        ("TRIMMEAN(D1:D1,F1)", "1"),
    ] {
        assert_eq!(show(&eval_in(&mut grid, text).unwrap()), want, "{text}");
    }
    assert_eq!(g("TRIMMEAN(A3:A5,0.1)"), NUM);
    // The percent is read first; an error in the array comes before its range.
    assert_eq!(g("TRIMMEAN(C1:C3,1/0)"), DIV0);
    assert_eq!(g("TRIMMEAN(C1:C3,2)"), NA);
    assert_eq!(g("TRIMMEAN(D1:D4,\"x\")"), V);
}

#[test]
fn percentrank_in_between_and_outside() {
    let page = [13.0, 12.0, 11.0, 8.0, 4.0, 3.0, 2.0, 1.0, 1.0, 1.0];
    for (x, want) in [
        ("2", "0.333"),
        ("4", "0.555"),
        ("8", "0.666"),
        ("5", "0.583"),
        ("1", "0"),
        ("13", "1"),
        ("0.9", NA),
        ("13.1", NA),
    ] {
        let text = format!("PERCENTRANK(A1:A10,{x})");
        assert_eq!(show(&of_column(&page, &text)), want, "{text}");
    }
    // Between equal numbers and another, the first of the equals counts.
    let got = of_column(&[1.0, 1.0, 1.0, 2.0], "PERCENTRANK(A1:A4,1.5)");
    assert_eq!(show(&got), "0.5");
    assert_eq!(show(&of_column(&[7.0], "PERCENTRANK(A1:A1,7)")), "1");
    assert_eq!(show(&of_column(&[7.0], "PERCENTRANK(A1:A1,8)")), NA);
    assert_eq!(g("PERCENTRANK(A3:A5,1)"), NUM);
    let far = [1.7e308, -1.7e308];
    assert_eq!(show(&of_column(&far, "PERCENTRANK(A1:A2,0)")), NUM);
}

#[test]
fn percentrank_cuts_its_digits() {
    let list: Vec<f64> = (0..=50).map(f64::from).collect();
    // 29 over 50 as a double, times 100, is below 58.
    let got = of_column(&list, "PERCENTRANK(A1:A51,29,2)");
    assert_eq!(got, Value::Number(0.58));
    // Between 1 and 2 of three: 0.09999999999999998 reads as 0.1.
    let three = [1.0, 2.0, 3.0];
    let got = of_column(&three, "PERCENTRANK(A1:A3,1.2,1)");
    assert_eq!(got, Value::Number(0.1));
    let four = [0.0, 1.0, 2.0, 3.0];
    let of = |rest: &str| of_column(&four, &format!("PERCENTRANK(A1:A4,{rest})"));
    // Cut and not rounded, on a number and between two.
    assert_eq!(of("2"), Value::Number(0.666));
    assert_eq!(of("2,1"), Value::Number(0.6));
    assert_eq!(of("0.5"), Value::Number(0.166));
    assert_eq!(of("0.5,2"), Value::Number(0.16));
    assert_eq!(of("2,2.9"), Value::Number(0.66));
    assert_eq!(of("1,15"), Value::Number(0.333_333_333_333_333));
    // Between two numbers what is cut is the 15-digit decimal, 0.166666666666667.
    assert_eq!(of("0.5,14"), Value::Number(0.166_666_666_666_66));
    assert_eq!(of("0.5,15"), Value::Number(0.166_666_666_666_667));
    for places in ["16", "400"] {
        assert_eq!(of(&format!("1,{places}")), Value::Number(1.0 / 3.0));
        assert_eq!(of(&format!("0.5,{places}")), Value::Number(0.5 / 3.0));
    }
    for places in ["0", "0.9", "-1", ""] {
        assert_eq!(show(&of(&format!("2,{places}"))), NUM, "{places}");
        // Before an x outside.
        assert_eq!(show(&of(&format!("9,{places}"))), NUM, "{places}");
    }
}

#[test]
fn standardize_limits() {
    assert_eq!(ev("STANDARDIZE(1,2,0)"), NUM);
    assert_eq!(ev("STANDARDIZE(1,2,-1)"), NUM);
    assert_eq!(ev("STANDARDIZE(\"5\",TRUE,2)"), "2");
    assert_eq!(ev("STANDARDIZE(5,,2)"), "2.5");
}

#[test]
fn p2_a_result_of_0_is_never_minus_0() {
    let small = [-5e-324, 0.0, 0.0];
    for text in ["TRIMMEAN(A1:A3,0)", "STANDARDIZE(A1,0,1E10)"] {
        match of_column(&small, text) {
            Value::Number(n) => assert_eq!(n.to_bits(), 0, "{text}"),
            other => panic!("{text}: {other:?}"),
        }
    }
}

#[test]
fn p2_first_error_in_argument_order() {
    for (text, want) in [
        ("STANDARDIZE(1/0,#N/A,0)", DIV0),
        ("STANDARDIZE(1,#N/A,1/0)", NA),
        ("STANDARDIZE(1,2,1/0)", DIV0),
        ("PERCENTRANK(C1:C3,1/0)", DIV0),
        ("PERCENTRANK(C1:C3,1,1/0)", DIV0),
        ("PERCENTRANK(D1:D4,#N/A,1/0)", NA),
        ("PERCENTRANK(C1:C3,1,0)", NA),
        ("PERCENTRANK(D1:D4,\"x\")", V),
        ("PERCENTRANK(D1:D4,1,\"x\")", V),
    ] {
        assert_eq!(g(text), want, "{text}");
    }
}

#[test]
fn trimmean_and_percentrank_take_their_array_as_an_array() {
    for (text, name) in [
        ("TRIMMEAN(D1:D4*1,0.5)", "TRIMMEAN"),
        ("PERCENTRANK(ABS(D1:D4),1)", "PERCENTRANK"),
    ] {
        let r = refused(text);
        assert_eq!(r.class, Class::ArrayArgument, "{text}");
        assert_eq!(r.function.as_deref(), Some(name));
    }
    // The places after it are one value each, and no array places.
    for text in ["TRIMMEAN(D1:D4,D1:D4*0)", "PERCENTRANK(D1:D4,D1:D4*0)"] {
        let got = eval_in(&mut grid(), text);
        assert!(
            matches!(&got, Err(r) if r.class == Class::Area),
            "{text}: {got:?}"
        );
    }
}

#[test]
fn trimmean_is_the_double_nearest_the_mean() {
    // The plain sum of ten 0.1 is 0.9999999999999999.
    let got = of_column(&[0.1; 10], "TRIMMEAN(A1:A10,0)");
    assert_eq!(got, Value::Number(0.1));
}

/// specs/0075 ruling N 1: this was `#NUM!`.
#[test]
fn trimmean_near_the_largest_double_is_a_number() {
    let got = of_column(&[1e301, 2e301, 3e301], "TRIMMEAN(A1:A3,0)");
    assert_eq!(got, Value::Number(2e301));
}

/// specs/0075 ruling P 2: this was 3.33333360913457E-11.
#[test]
fn trimmean_keeps_a_small_number_beside_large_ones_that_cancel() {
    let got = of_column(&[1e308, -1e308, 1e-10], "TRIMMEAN(A1:A3,0)");
    assert_eq!(got, Value::Number(3.3333333333333335e-11));
}

/// specs/0075 ruling R 3. With the squares taken times 3 (n - 1) at once these
/// were -2.2992784533657202E-17 and -3.154042683594193E-17.
#[test]
fn kurt_near_0_keeps_the_digits_it_had() {
    let got = of_column(&[1.0, 0.0, 0.3, 0.5, 0.6, 1.0, 0.5, 0.5], "KURT(A1:A8)");
    assert_eq!(got, Value::Number(-2.299278453365713e-17));
    let x = [0.3, 0.1, 0.7, 0.6, 0.5, 0.3, 0.4, 0.5, 0.0, 0.5, 0.5];
    let got = of_column(&x, "KURT(A1:A11)");
    assert_eq!(got, Value::Number(-3.154042683594195e-17));
}

/// specs/0075 ruling N 1: this was 6.010368801683899E-32.
#[test]
fn kurt_of_six_2_and_two_6_is_0() {
    assert_eq!(ev("KURT(2,2,2,2,2,2,6,6)"), "0");
    assert_eq!(ev("KURT(0.2,0.2,0.2,0.2,0.2,0.2,0.7,0.7)"), "0");
}
