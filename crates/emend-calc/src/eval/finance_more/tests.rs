//! Tests of the eleven functions of `specs/0076` P2, and of planning's ruling
//! J. The values are worked outside the crate to 80 digits by a second
//! implementation of the same rules, and written to 15 as `general` writes them;
//! the examples are the pages' and the standard's. No corpus is read.

use crate::eval::Class;
use crate::eval::tests::{Grid, NA, V, eval_in, refused, show};
use crate::value::{ErrorValue, Value};
use emend::dates::Epoch;

const NUM: &str = "#NUM!";
const DIV0: &str = "#DIV/0!";

/// Columns of numbers and others, the first row 1:
/// A the pages' values of `MIRR`; B and C the dates and values of `XNPV`'s
/// example, D the same values with an empty last one; E -100, "x", empty, 120,
/// TRUE; F -100, 0, 120; G -100, #N/A, 120; H three dates, I two dates and the
/// first repeated below them; J a date text among dates; K a logical among
/// them; L a row of three dates from L1 on (L1:N1); L2:N2 -100, 0, 120.
fn grid() -> Grid {
    let n = Value::Number;
    let columns: [(u32, Vec<Value>); 11] = [
        (1, [-120e3, 39e3, 30e3, 21e3, 37e3, 46e3].map(n).to_vec()),
        (
            2,
            [39448.0, 39508.0, 39751.0, 39859.0, 39904.0]
                .map(n)
                .to_vec(),
        ),
        (3, [-10e3, 2750.0, 4250.0, 3250.0, 2750.0].map(n).to_vec()),
        (4, [-10e3, 2750.0, 4250.0, 3250.0].map(n).to_vec()),
        (
            5,
            vec![
                n(-100.0),
                Value::Text("x".into()),
                Value::Empty,
                n(120.0),
                Value::Boolean(true),
            ],
        ),
        (6, [-100.0, 0.0, 120.0].map(n).to_vec()),
        (7, vec![n(-100.0), Value::Error(ErrorValue::NA), n(120.0)]),
        (8, [39448.0, 39500.0, 39813.0].map(n).to_vec()),
        (9, [39448.0, 39813.0, 39448.0].map(n).to_vec()),
        (
            10,
            vec![n(39448.0), Value::Text("2009-01-01".into()), n(39813.0)],
        ),
        (11, vec![n(39448.0), Value::Boolean(true), n(39813.0)]),
    ];
    let mut grid = Grid::default();
    for (column, values) in columns {
        for (row, v) in (1..).zip(values) {
            grid = grid.with("", row, column, v);
        }
    }
    for (column, (day, value)) in (12..).zip([(39448.0, -100.0), (39500.0, 0.0), (39813.0, 120.0)])
    {
        grid = grid
            .with("", 1, column, n(day))
            .with("", 2, column, n(value));
    }
    grid
}

fn n(text: &str) -> String {
    match eval_in(&mut grid(), text) {
        Ok(v) => show(&v),
        Err(r) => format!("refused {}", r.class.key()),
    }
}

/// The bits of a call's number.
fn number(text: &str) -> f64 {
    match eval_in(&mut grid(), text) {
        Ok(Value::Number(x)) => x,
        other => panic!("{text}: {other:?}"),
    }
}

fn all(calls: &[(&str, &str)]) {
    let wrong: Vec<String> = calls
        .iter()
        .filter(|(text, want)| n(text) != *want)
        .map(|(text, want)| format!("{text} is {}, not {want}", n(text)))
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("; "));
}

#[test]
fn the_examples_of_the_pages_and_the_standard() {
    for (text, decimals, want) in [
        ("SLN(30000,7500,10)", 2, "2250.00"),
        ("SYD(30000,7500,10,1)", 2, "4090.91"),
        ("SYD(30000,7500,10,10)", 2, "409.09"),
        ("DB(1000000,100000,6,1,7)", 2, "186083.33"),
        ("DB(1000000,100000,6,2,7)", 2, "259639.42"),
        ("DB(1000000,100000,6,3,7)", 2, "176814.44"),
        ("DB(1000000,100000,6,4,7)", 2, "120410.64"),
        ("DB(1000000,100000,6,5,7)", 2, "81999.64"),
        ("DB(1000000,100000,6,6,7)", 2, "55841.76"),
        ("DB(1000000,100000,6,7,7)", 2, "15845.10"),
        ("DDB(2400,300,10*365,1)", 2, "1.32"),
        ("DDB(2400,300,10*12,1,2)", 2, "40.00"),
        ("DDB(2400,300,10,1,2)", 2, "480.00"),
        ("DDB(2400,300,10,2,1.5)", 2, "306.00"),
        ("DDB(2400,300,10,10)", 2, "22.12"),
        ("EFFECT(0.0525,4)", 7, "0.0535427"),
        ("NOMINAL(0.053543,4)", 8, "0.05250032"),
        ("CUMIPMT(0.09/12,30*12,125000,13,24,0)", 5, "-11135.23213"),
        ("CUMIPMT(0.09/12,30*12,125000,1,1,0)", 2, "-937.50"),
        ("CUMPRINC(0.09/12,30*12,125000,13,24,0)", 7, "-934.1071234"),
        ("CUMPRINC(0.09/12,30*12,125000,1,1,0)", 8, "-68.27827118"),
        ("ISPMT(0.1/12,1,3*12,8000000)", 2, "-64814.81"),
        ("ISPMT(0.1,1,3,8000000)", 2, "-533333.33"),
        ("MIRR(A1:A6,0.1,0.12)", 6, "0.126094"),
        ("MIRR(A1:A4,0.1,0.12)", 6, "-0.048045"),
        ("MIRR(A1:A6,0.1,0.14)", 6, "0.134759"),
        ("XNPV(0.09,C1:C5,B1:B5)", 2, "2086.65"),
    ] {
        assert_eq!(format!("{:.decimals$}", number(text)), want, "{text}");
    }
}

#[test]
fn sln_divides_by_the_life() {
    all(&[
        ("SLN(1,2,3)", "-0.333333333333333"),
        ("SLN(30000,7500,-10)", "-2250"),
        ("SLN(30000,7500,2.5)", "9000"),
        ("SLN(30000,7500,0)", DIV0),
        ("SLN(1,,)", DIV0),
    ]);
}

#[test]
fn syd_has_the_periods_from_1_to_the_life() {
    all(&[
        ("SYD(30000,7500,10,2.5)", "3477.27272727273"),
        ("SYD(30000,7500,2.5,2.5)", "5142.85714285714"),
        ("SYD(7500,30000,10,1)", "-4090.90909090909"),
        ("SYD(-30000,7500,10,1)", "-6818.18181818182"),
        ("SYD(30000,7500,10,0.999)", NUM),
        ("SYD(30000,7500,10,10.001)", NUM),
        ("SYD(30000,7500,0,0)", NUM),
        ("SYD(30000,7500,0,1)", NUM),
        // A life below 1 is under every period.
        ("SYD(30000,7500,-3,1)", NUM),
    ]);
}

#[test]
fn db_truncates_the_period_and_the_month_and_not_the_life() {
    all(&[
        ("DB(1000000,100000,6,2,7.9)", "259639.416666667"),
        ("DB(1000000,100000,6,1,12.9)", "319000"),
        ("DB(1000000,100000,6,2.9)", "217239"),
        ("DB(1000000,100000,6.5,6)", "50804.4582582975"),
        ("DB(1000000,100000,6.5,7,7)", "17488.7291379431"),
        ("DB(1000000,100000,6.5,7.5,7)", "17488.7291379431"),
        ("DB(1000000,100000,0.5,1)", "990000"),
    ]);
}

#[test]
fn db_limits() {
    all(&[
        ("DB(-1000000,-100000,6,1)", NUM),
        ("DB(-1000000,100000,6,1)", NUM),
        ("DB(1000000,-100000,6,1)", NUM),
        // Where the power is a number.
        ("DB(-1000000,0,6,1)", NUM),
        ("DB(1000000,-100000,1,1)", NUM),
        ("DB(1000000,100000,-6,1)", NUM),
        ("DB(1000000,100000,-0.5,1)", NUM),
        ("DB(1000000,100000,6,-1)", NUM),
        ("DB(1000000,100000,6,0)", NUM),
        ("DB(1000000,100000,6,0.9)", NUM),
        ("DB(1000000,100000,6,1,0.9)", NUM),
        ("DB(1000000,100000,6,1,)", NUM),
        ("DB(1000000,100000,6,1,1)", "26583.3333333333"),
        ("DB(1000000,100000,6,1,13)", NUM),
        ("DB(0,0,6,1)", DIV0),
        ("DB(0,100,6,1)", DIV0),
        ("DB(1000000,100000,0,1)", DIV0),
        // The period after the life is the last, and none is after it.
        ("DB(1000000,100000,6,7)", "0"),
        ("DB(1000000,100000,6,7,2)", "36865.3647711399"),
        ("DB(1000000,100000,6,8,7)", NUM),
        ("DB(1000000,100000,6.5,8,7)", NUM),
        ("DB(1000,100,0.9999999999999999,2,7)", NUM),
    ]);
}

#[test]
fn db_a_rate_of_1_and_one_below_0() {
    all(&[
        ("DB(1000000,0,6,1,7)", "583333.333333333"),
        ("DB(1000000,0,6,2,7)", "416666.666666667"),
        ("DB(1000000,0,6,3,7)", "0"),
        ("DB(1000000,1000000,6,3)", "0"),
        // A salvage above the cost (ruling J 5).
        ("DB(1000000,2000000,6,1)", "-122000"),
        ("DB(1000000,2000000,6,3)", "-153583.848"),
    ]);
}

#[test]
fn db_rounds_a_half_of_its_rate_away_from_0() {
    // 1 - 0.9995 is a hair below 0.0005 in doubles, 1 - 0.9985 not.
    all(&[
        ("DB(10000,9995,1,1)", "10"),
        ("DB(10000,9985,1,1)", "20"),
        ("DB(10000,9975,1,1)", "30"),
        ("DB(10000,9994,1,1)", "10"),
        ("DB(10000,9996,1,1)", "0"),
    ]);
    // Every half between the thousandths.
    for i in 0..1000 {
        let text = format!("DB(10000,{},1,1)", 9995 - 10 * i);
        assert_eq!(n(&text), format!("{}", 10 * (i + 1)), "{text}");
    }
}

#[test]
fn ddb_stops_at_the_salvage() {
    all(&[
        ("DDB(2400,300,10,1)", "480"),
        ("DDB(2400,0,10,3)", "307.2"),
        ("DDB(2400,1000,5,2)", "440"),
        ("DDB(2400,1000,5,3)", "0"),
        // A factor of the life or above takes it all at once.
        ("DDB(2400,300,10,1,20)", "2100"),
        ("DDB(2400,300,10,1,10)", "2100"),
        ("DDB(2400,300,10,2,10)", "0"),
        ("DDB(2400,0,10,2,20)", "0"),
        ("DDB(2400,0,10,1.5,10)", "0"),
        ("DDB(2400,2400,10,1)", "0"),
        // A salvage above the cost (ruling J 5).
        ("DDB(300,2400,10,1)", "0"),
        ("DDB(300,2400,10,3)", "0"),
    ]);
}

#[test]
fn ddb_limits_and_a_period_that_is_not_whole() {
    all(&[
        ("DDB(2400,300,10,1.5)", "429.32505167996"),
        ("DDB(2400,300,10.5,9.5)", "75.8584150963719"),
        ("DDB(2400,300,1.5,1.5,0.5)", "653.197264742181"),
        ("DDB(2400,-1,10,1)", NUM),
        ("DDB(0,0,10,1)", NUM),
        ("DDB(-2400,0,10,1)", NUM),
        ("DDB(2400,300,0,0)", NUM),
        ("DDB(2400,300,0,1)", NUM),
        ("DDB(2400,300,-10,1)", NUM),
        ("DDB(2400,300,10,0.999)", NUM),
        ("DDB(2400,300,10,0)", NUM),
        ("DDB(2400,300,10,10.001)", NUM),
        ("DDB(2400,300,10,1,0)", NUM),
        ("DDB(2400,300,10,1,)", NUM),
        ("DDB(2400,300,10,1,-1)", NUM),
    ]);
}

#[test]
fn effect_and_nominal_truncate_the_count_and_not_the_rate() {
    all(&[
        ("EFFECT(0.0525,4.9)", "0.0535426673707581"),
        ("EFFECT(0.1,1)", "0.1"),
        ("EFFECT(0.1,1.9)", "0.1"),
        ("EFFECT(0.1,0.9)", NUM),
        ("EFFECT(0.1,-4)", NUM),
        ("EFFECT(0,4)", NUM),
        ("EFFECT(,4)", NUM),
        ("EFFECT(-0.1,4)", NUM),
        ("EFFECT(0.1,1E300)", "0.105170918075648"),
        ("EFFECT(1E-20,12)", "1E-20"),
        ("EFFECT(1E300,2)", NUM),
        ("NOMINAL(0.053543,4.9)", "0.0525003198683559"),
        ("NOMINAL(0.1,1)", "0.1"),
        ("NOMINAL(0.1,0.9)", NUM),
        ("NOMINAL(0,4)", NUM),
        ("NOMINAL(-0.5,4)", NUM),
        ("NOMINAL(0.1,1E300)", "0.0953101798043249"),
    ]);
}

#[test]
fn the_cumulative_two_over_some_periods() {
    all(&[
        ("CUMIPMT(0.1,3,100,1,3,0)", "-20.6344410876133"),
        ("CUMIPMT(0.1,3,100,1,3,1)", "-9.66767371601209"),
        ("CUMIPMT(0.1,3,100,2,2,1)", "-6.34441087613293"),
        ("CUMPRINC(0.1,3,100,2,3,0)", "-69.7885196374622"),
        // The first payment at a period's start is all principal.
        ("CUMIPMT(0.1,3,100,1,1,1)", "0"),
        ("CUMPRINC(0.1,3,100,1,1,1)", "-36.5558912386707"),
        ("CUMPRINC(0.1,3,100,1,2,1)", "-66.7673716012085"),
        // The whole loan.
        ("CUMPRINC(0.1,3,100,1,3,0)", "-100"),
        ("CUMPRINC(0.0075,360,125000,1,360,0)", "-125000"),
        ("CUMPRINC(0.0075,360,125000,1,360,1)", "-125000"),
    ]);
}

#[test]
fn the_cumulative_two_truncate_the_counts_and_not_the_type() {
    all(&[
        ("CUMIPMT(0.1,3.9,100,1,3,0)", "-20.6344410876133"),
        ("CUMIPMT(0.1,3.9,100,1,3.9,0)", "-20.6344410876133"),
        ("CUMPRINC(0.1,3,100,2.9,3.9,0)", "-69.7885196374622"),
        ("CUMIPMT(0.1,3,100,1,3,0.5)", NUM),
        ("CUMIPMT(0.1,3,100,1,3,1.5)", NUM),
        ("CUMIPMT(0.1,3,100,1,3,2)", NUM),
        ("CUMIPMT(0.1,3,100,1,3,-1)", NUM),
        ("CUMIPMT(0.1,3,100,1,3,)", "-20.6344410876133"),
    ]);
}

#[test]
fn the_cumulative_two_have_limits() {
    for f in ["CUMIPMT", "CUMPRINC"] {
        for args in [
            "0,3,100,1,3,0",
            "-0.1,3,100,1,3,0",
            "-1E-100,3,100,1,3,0",
            "0.1,0,100,1,1,0",
            "0.1,0.9,100,1,1,0",
            "0.1,-3,100,1,1,0",
            "0.1,3,0,1,3,0",
            "0.1,3,-5,1,3,0",
            "0.1,3,-5,1,1,0",
            "0.1,3,100,0,3,0",
            "0.1,3,100,0.9,3,0",
            "0.1,3,100,0,0,0",
            "0.1,3,100,-2,-1,0",
            "0.1,3,100,3,2,0",
            "0.1,3,100,1,4,0",
            "0.1,3,100,4,4,0",
        ] {
            let text = format!("{f}({args})");
            assert_eq!(n(&text), NUM, "{text}");
        }
    }
}

#[test]
fn ispmt_is_computed_at_any_period() {
    all(&[
        ("ISPMT(0.1,3,3,4000)", "0"),
        ("ISPMT(0.1,1.5,3,4000)", "-200"),
        ("ISPMT(0.1,1,2.5,4000)", "-240"),
        ("ISPMT(0.1,0,3,4000)", "-400"),
        ("ISPMT(0.1,4,3,4000)", "133.333333333333"),
        ("ISPMT(0.1,-1,3,4000)", "-533.333333333333"),
        ("ISPMT(0.1,1,-3,4000)", "-533.333333333333"),
        ("ISPMT(0.1,1,0,4000)", DIV0),
        ("ISPMT(0.1,0,0,4000)", DIV0),
    ]);
}

#[test]
fn mirr_takes_its_values_as_irr_does() {
    all(&[
        ("MIRR(E1:E5,0.1,0.12)", "0.2"),
        ("MIRR(F1:F3,0.1,0)", "0.0954451150103322"),
        ("MIRR(F1:F3,,)", "0.0954451150103322"),
        ("MIRR(G1:G3,0.1,0.12)", V),
        ("MIRR(#N/A,0.1,0.12)", NA),
        ("MIRR(A2:A6,0.1,0.12)", DIV0),
        ("MIRR(A1:A1,0.1,0.12)", DIV0),
        ("MIRR(-100,0.1,0.12)", DIV0),
        ("MIRR(E2:E3,0.1,0.12)", DIV0),
        ("MIRR(,0.1,0.12)", DIV0),
        // As `IRR`.
        ("IRR(G1:G3)", V),
        ("IRR(#N/A)", NA),
        ("IRR(E1:E5)", "0.2"),
    ]);
}

#[test]
fn mirr_at_rates_of_minus_1_and_below_and_far_above() {
    let flows = |values: [f64; 4], text: &str| {
        let mut grid = Grid::default();
        for (row, v) in (1..).zip(values) {
            // 0 stands for no cell.
            if v != 0.0 {
                grid = grid.with("", row, 1, Value::Number(v));
            }
        }
        match eval_in(&mut grid, text) {
            Ok(v) => show(&v),
            Err(r) => format!("refused {}", r.class.key()),
        }
    };
    for (values, rates, want) in [
        ([-100.0, 60.0, -10.0, 90.0], "-1,0.1", DIV0),
        ([-100.0, 60.0, -10.0, 90.0], "0.1,-1", DIV0),
        ([-100.0, 60.0, -10.0, 90.0], "-2,0.1", "0.139136983589242"),
        ([-100.0, 60.0, -10.0, 90.0], "0.1,-2", "0.114812367149511"),
        ([-100.0, 60.0, 90.0, 0.0], "0.1,-2", "-0.452277442494834"),
        ([-100.0, 60.0, 90.0, 0.0], "0.1,-3", NUM),
        ([100.0, -60.0, -10.0, 0.0], "-3,0.1", NUM),
        ([-100.0, 120.0, 0.0, 0.0], "0.1,-3", "0.2"),
        ([50.0, -100.0, 60.0, 0.0], "0.1,-2", "0.1"),
        // The rate comes out of the root: neither lost nor past the doubles.
        ([-100.0, 250.0, 0.0, 0.0], "0.1,1E17", "1.5"),
        ([-100.0, 1.0, 250.0, 0.0], "0,1E200", "1E+99"),
        // One sum below the least double.
        ([-100.0, 1e-30, 0.0, 0.0], "0.1,1E300", "-1"),
        ([100.0, -1e-320, 0.0, 0.0], "1E10,0.1", NUM),
        ([-1e-200, 1e-200, 0.0, 0.0], "0.1,0.1", "0"),
        (
            [-1e-200, 1e200, 1.0, 0.0],
            "0.1,0.1",
            "1.04880884817015E+200",
        ),
    ] {
        let text = format!("MIRR(A1:A4,{rates})");
        assert_eq!(flows(values, &text), want, "{values:?} {rates}");
    }
}

#[test]
fn mirr_over_a_long_flow_stays_in_the_doubles() {
    // 1.1^9999 and 0.5^-9999 are past them. Worked to 80 digits outside.
    for (first, other, rates, want) in [
        (-100.0, 11.0, "0.1,0.1", "0.100010485218268"),
        (-100.0, 11.0, "0.1,-0.5", "-0.000151416451426398"),
        (100.0, -11.0, "-0.5,0.1", "-0.449916708339988"),
    ] {
        let mut grid = Grid::default().with("", 1, 1, Value::Number(first));
        for row in 2..=10_000 {
            grid = grid.with("", row, 1, Value::Number(other));
        }
        let got = eval_in(&mut grid, &format!("MIRR(A1:A10000,{rates})")).map(|v| show(&v));
        assert_eq!(got.as_deref(), Ok(want), "{first} {other} {rates}");
    }
}

#[test]
fn mirr_of_a_flow_whose_values_of_one_sign_are_late() {
    // specs/0076, the first independent check: the discount to the first place
    // falls under the doubles, or is a 0. Worked to 80 digits outside.
    for (last, first, rates, want) in [
        (7600, -100.0, "0.1,0.1", "0.0000125425421133106"),
        (7800, -100.0, "0.1,0.1", "0.0000122208952674704"),
        (675, -100.0, "0.1,2", "0.000141419761152702"),
        (1075, -100.0, "0.1,1", "0.0000887471219682012"),
        (1075, 100.0, "1,0.1", "1.19980477365745"),
        (7800, 100.0, "0.1,0.1", "0.209985212897438"),
        (2200, 100.0, "-0.5,0.1", "-0.450023837863978"),
        (2200, -100.0, "0.1,-0.5", "0.0000433434494431032"),
    ] {
        let mut grid = Grid::default().with("", 1, 1, Value::Number(first));
        for row in 2..last {
            grid = grid.with("", row, 1, Value::Number(0.0));
        }
        grid = grid.with("", last, 1, Value::Number(-1.1 * first));
        let text = format!("MIRR(A1:A{last},{rates})");
        let got = eval_in(&mut grid, &text).map(|v| show(&v));
        assert_eq!(got.as_deref(), Ok(want), "{last} {first} {rates}");
    }
}

#[test]
fn mirr_below_a_rate_of_minus_1_keeps_the_size_and_the_sign() {
    // specs/0076 rulings M 1 and N 2. Worked to 100 digits outside. Each flow
    // is its values by row; the area runs from row 1 to the last given.
    let near = |steps: f64| steps * f64::EPSILON;
    let two_20 = 1_048_576.0;
    let (above, below) = (-1.0 + near(-1.0), -2.0 + near(-2.0));
    let short = [(1, -100.0), (2, 60.0), (3, 90.0)];
    let gap = [(1, -100.0), (2, 60.0), (4, 90.0)];
    let turned = [(1, 100.0), (2, -60.0), (4, -90.0)];
    type Case<'a> = (&'a [(u32, f64)], f64, f64, &'a str);
    let cases: [Case<'_>; 31] = [
        // Long flows: a step in plain doubles falls under them.
        (
            &[(1, -100.0), (3, 110.0), (325, 0.0)],
            0.1,
            -1.1,
            "-0.898538659775619",
        ),
        (
            &[(1, -100.0), (3, 110.0), (321, 0.0)],
            0.1,
            -1.1,
            "-0.898520258530107",
        ),
        (&[(1, -100.0), (3, 110.0), (330, 0.0)], 0.1, -1.1, NUM),
        (&[(1, 110.0), (809, -100.0)], -3.5, 0.1, "1.75032440402681"),
        (
            &[(1, -100.0), (325, 110.0)],
            0.1,
            -1.1,
            "0.000294210493038331",
        ),
        // Two values: the root is the number, below 0 too.
        (&[(1, -100.0), (2, 110.0)], 0.1, -3.0, "0.1"),
        (&[(1, 110.0), (2, -100.0)], -1.5, 0.1, "-1.605"),
        (&[(1, 110.0), (2, -100.0)], -1.5, -1.5, "-0.725"),
        // A last bit to each side of -1 and of -2.
        (&short, 0.1, above, "-0.0513167019494863"),
        (&short, 0.1, below, "-0.452277442494834"),
        (&short, 0.1, -2.0, "-0.452277442494834"),
        (&short, 0.1, -2.0 + near(1.0), "-0.452277442494834"),
        // The signs of the places between, sizes above and below 1.
        (&gap, 0.1, -2.5, "0.310370697104448"),
        (&gap, 0.1, -1.5, "0.0163963568148534"),
        (&turned, -2.5, 0.1, NUM),
        (&turned, -1.5, 0.1, NUM),
        // The sign of the cost alone turned.
        (
            &[(1, -100.0), (2, -20.0), (3, 90.0)],
            -1.5,
            0.1,
            "0.224744871391589",
        ),
        // Values far apart, each side of -2: a sum at its other place would
        // pass the doubles.
        (
            &[(1, -100.0), (2, 110.0), (1200, 120.0)],
            0.1,
            -3.0,
            "0.999003022550674",
        ),
        (
            &[(1, -100.0), (2, 110.0), (1200, 120.0)],
            0.1,
            -1.5,
            "0.000152072910364885",
        ),
        // The terms of one sum cancel: past 2^-20 of their sizes, and to it.
        (&[(1, -100.0), (2, 60.0), (3, 60.0)], 0.1, -2.0, NUM),
        (
            &[(1, -100.0), (2, two_20), (3, two_20 + 1.0)],
            0.1,
            -2.0,
            NUM,
        ),
        (
            &[(1, -100.0), (2, two_20 - 1.0), (3, two_20 + 1.0)],
            0.1,
            -2.0,
            "-0.85857864376269",
        ),
        (&[(1, -60.0), (2, -60.0), (3, 90.0)], -2.0, 0.1, NUM),
        (
            &[(1, -two_20 - 1.0), (2, -two_20), (3, 90.0)],
            -2.0,
            0.1,
            NUM,
        ),
        // A sum past the doubles, and one whose sizes alone are.
        (&[(1, -100.0), (2, 1e308), (4, 1.7e308)], 0.1, -2.0, NUM),
        (
            &[(1, -100.0), (2, 1e308), (3, 1.7e308)],
            0.1,
            -2.0,
            "8.36660026534076E+152",
        ),
        // There too, a sum under 2^-20 of the largest double has cancelled.
        (
            &[(1, -100.0), (2, 1.7e308), (3, 1.7e308 * (1.0 + 1e-7))],
            0.1,
            -2.0,
            NUM,
        ),
        // Far below, and both rates at once.
        (
            &[(1, -100.0), (3, 90.0)],
            0.1,
            -1e300,
            "-0.0513167019494862",
        ),
        (
            &[(1, -100.0), (2, 0.0), (3, 90.0), (4, 0.0), (5, 0.0)],
            0.1,
            -1e300,
            "9.74003746425297E+149",
        ),
        (&[(1, 110.0), (3, -100.0)], -1.5, -1.5, "-0.737797787957462"),
        (
            &[(1, 110.0), (3, -100.0)],
            -1e300,
            -1.5,
            "5.24404424085076E+299",
        ),
    ];
    for (flow, finance, reinvest, want) in cases {
        let mut grid = Grid::default();
        for (row, v) in flow {
            grid = grid.with("", *row, 1, Value::Number(*v));
        }
        let last = flow[flow.len() - 1].0;
        for row in 2..last {
            if !flow.iter().any(|(r, _)| *r == row) {
                grid = grid.with("", row, 1, Value::Number(0.0));
            }
        }
        let text = format!("MIRR(A1:A{last},{finance:?},{reinvest:?})");
        let got = eval_in(&mut grid, &text).map(|v| show(&v));
        assert_eq!(got.as_deref(), Ok(want), "{flow:?} {text}");
    }
}

#[test]
fn xnpv_pairs_by_place() {
    all(&[
        ("XNPV(0.09,C1:C5,B1:B5)", "2086.64760203154"),
        ("XNPV(0.09,F1:F3,H1:H3)", "10.0917431192661"),
        // A column with a row, and any order after the first date.
        ("XNPV(0.09,F1:F3,L1:N1)", "10.0917431192661"),
        ("XNPV(0.09,L2:N2,H1:H3)", "10.0917431192661"),
        ("XNPV(0.09,F1:F3,I1:I3)", "20"),
        ("XNPV(\"0.09\",F1:F3,H1:H3)", "10.0917431192661"),
        // One sign, and one pair (ruling J 8).
        ("XNPV(0.09,H1:H1,H1:H1)", "39448"),
        ("XNPV(0.09,-100,39448)", "-100"),
        ("XNPV(0.09,H2:H3,H2:H3)", "76476.8916046634"),
        // Different counts.
        ("XNPV(0.09,C1:C5,B1:B4)", NUM),
        ("XNPV(0.09,C1:C4,B1:B5)", NUM),
        ("XNPV(0.09,,B1:B5)", NUM),
    ]);
}

#[test]
fn xnpv_takes_numbers_alone() {
    all(&[
        ("XNPV(0.09,E1:E2,H1:H2)", V),
        ("XNPV(0.09,E3:E4,H1:H2)", V),
        ("XNPV(0.09,E4:E5,H1:H2)", V),
        ("XNPV(0.09,F1:F3,J1:J3)", V),
        ("XNPV(0.09,F1:F3,K1:K3)", V),
        ("XNPV(0.09,-100,\"39448\")", V),
        ("XNPV(0.09,-100,)", V),
        ("XNPV(0.09,,39448)", V),
        // Empty places past the last cell in use (ruling J 7).
        ("XNPV(0.09,D1:D5,B1:B5)", V),
        ("XNPV(0.09,C1:C9,B1:B9)", V),
        ("XNPV(0.09,F1:F9,H1:H9)", V),
        ("XNPV(0.09,F:F,H:H)", V),
        ("XNPV(0.09,G1:G3,H1:H3)", NA),
        ("XNPV(0.09,H1:H3,G1:G3)", NA),
        // The first place that is no number decides.
        ("XNPV(0.09,E1:E3,G1:G3)", NA),
        ("XNPV(0.09,G1:G3,E1:E3)", NA),
        ("XNPV(0.09,#N/A,B1:B5)", NA),
        ("XNPV(0.09,C1:C5,1/0)", DIV0),
    ]);
}

#[test]
fn xnpv_empty_places_past_the_last_cell_in_use() {
    let mut grid = Grid::default();
    for (row, (value, day)) in (1..).zip([(-100.0, 39448.0), (0.0, 39500.0), (120.0, 39813.0)]) {
        grid = grid
            .with("", row, 1, Value::Number(value))
            .with("", row, 2, Value::Number(day));
    }
    for (areas, want) in [
        ("A1:A3,B1:B3", "10.0917431192661"),
        ("A1:A4,B1:B4", V),
        ("A:A,B:B", V),
    ] {
        let got = eval_in(&mut grid, &format!("XNPV(0.09,{areas})")).map(|v| show(&v));
        assert_eq!(got.as_deref(), Ok(want), "{areas}");
    }
}

#[test]
fn xnpv_a_rate_of_0_or_below_is_num() {
    // The standard's rule; the page is silent (ruling J 6).
    all(&[
        ("XNPV(0,F1:F3,H1:H3)", NUM),
        ("XNPV(,F1:F3,H1:H3)", NUM),
        ("XNPV(-0.5,F1:F3,H1:H3)", NUM),
        ("XNPV(-1,F1:F3,H1:H3)", NUM),
        ("XNPV(-2,F1:F3,H1:H3)", NUM),
        // The places are read first.
        ("XNPV(0,G1:G3,H1:H3)", NA),
        ("XNPV(0,E1:E3,H1:H3)", V),
    ]);
}

#[test]
fn xnpv_dates_are_whole_days_of_the_date_system() {
    let on = |epoch: Epoch, first: f64, second: f64| {
        let mut grid = Grid {
            epoch: Some(epoch),
            ..Grid::default()
        }
        .with("", 1, 1, Value::Number(-100.0))
        .with("", 2, 1, Value::Number(110.0))
        .with("", 1, 2, Value::Number(first))
        .with("", 2, 2, Value::Number(second));
        eval_in(&mut grid, "XNPV(0.1,A1:A2,B1:B2)")
            .map_or_else(|r| format!("refused {}", r.class.key()), |v| show(&v))
    };
    let (old, new) = (Epoch::Y1900, Epoch::Y1904);
    for (epoch, first, second, want) in [
        (old, 39448.0, 39813.0, "0"),
        (old, 39448.9, 39813.1, "0"),
        (old, 39448.0, 39813.999, "0"),
        (old, 0.0, 365.0, "0"),
        (old, -1.0, 364.0, V),
        (old, 39448.0, -1.0, V),
        (old, 2_958_100.0, 2_958_465.0, "0"),
        (old, 2_958_465.0, 2_958_466.0, V),
        (new, 2_956_638.0, 2_957_003.0, "0"),
        (new, 2_957_003.0, 2_957_004.0, V),
        (old, 39448.0, 39447.0, NUM),
        (old, 39448.0, 39448.0, "10"),
        (old, 39448.9, 39448.1, "10"),
    ] {
        assert_eq!(on(epoch, first, second), want, "{first} {second}");
    }
}

#[test]
fn a_logical_is_no_number_in_five_and_1_or_0_in_six() {
    // Ruling J 4.
    all(&[
        ("EFFECT(TRUE,4)", V),
        ("EFFECT(0.1,TRUE)", V),
        ("NOMINAL(TRUE,4)", V),
        ("NOMINAL(0.1,TRUE)", V),
        ("CUMIPMT(TRUE,3,100,1,3,0)", V),
        ("CUMIPMT(0.1,3,100,1,3,TRUE)", V),
        ("CUMIPMT(0.1,3,100,1,3,E5)", V),
        ("CUMPRINC(0.1,3,100,TRUE,3,0)", V),
        ("CUMPRINC(0.1,3,100,1,3,FALSE)", V),
        ("XNPV(TRUE,F1:F3,H1:H3)", V),
        ("SLN(30000,TRUE,10)", "2999.9"),
        ("SYD(30000,7500,10,TRUE)", "4090.90909090909"),
        ("DB(1000000,100000,6,TRUE)", "319000"),
        ("DDB(2400,300,10,TRUE)", "480"),
        ("ISPMT(0.1,TRUE,3,4000)", "-266.666666666667"),
        ("MIRR(F1:F3,0.1,TRUE)", "0.0954451150103322"),
        ("MIRR(F1:F3,E5,0.1)", "0.0954451150103322"),
    ]);
}

/// A call of each with a cell-free argument in each place.
const CALLS: [&[&str]; 11] = [
    &["SLN", "300", "75", "10"],
    &["SYD", "300", "75", "10", "2"],
    &["DB", "1000", "100", "6", "2", "7"],
    &["DDB", "2400", "300", "10", "2", "1.5"],
    &["EFFECT", "0.05", "4"],
    &["NOMINAL", "0.05", "4"],
    &["CUMIPMT", "0.1", "5", "100", "2", "4", "1"],
    &["CUMPRINC", "0.1", "5", "100", "2", "4", "0"],
    &["ISPMT", "0.1", "1", "3", "4000"],
    &["MIRR", "F1:F3", "0.1", "0.12"],
    &["XNPV", "0.1", "F1:F3", "H1:H3"],
];

#[test]
fn an_error_in_each_place_is_the_result_the_first_first() {
    for call in CALLS {
        for place in 1..call.len() {
            let mut args: Vec<&str> = call[1..].to_vec();
            args[place - 1] = "#N/A";
            if place < args.len() {
                args[place] = "#DIV/0!";
            }
            let text = format!("{}({})", call[0], args.join(","));
            assert_eq!(n(&text), NA, "{text}");
            args[place - 1] = "\"x\"";
            // A text is an array of no number in MIRR's first place.
            if place < args.len() && (call[0], place) != ("MIRR", 1) && call[0] != "XNPV" {
                let text = format!("{}({})", call[0], args.join(","));
                assert_eq!(n(&text), V, "{text}");
            }
        }
    }
    // An error comes before a limit.
    all(&[
        ("SLN(\"x\",1,0)", V),
        ("DB(1000,100,0,1,\"x\")", V),
        ("CUMIPMT(0,3,100,1,3,\"x\")", V),
        ("XNPV(\"x\",F1:F3,B1:B5)", V),
        ("XNPV(0,F1:F3,B1:B5)", NUM),
    ]);
}

#[test]
fn the_eleven_have_their_argument_counts() {
    for call in CALLS {
        let shortest = if matches!(call[0], "DB" | "DDB") {
            4
        } else {
            call.len() - 1
        };
        for count in 0..=call.len() {
            let args: Vec<&str> = (1..=count)
                .map(|i| call.get(i).copied().unwrap_or("1"))
                .collect();
            let text = format!("{}({})", call[0], args.join(","));
            // F() has one argument, written empty.
            if count.max(1) < shortest || count >= call.len() {
                assert_eq!(refused(&text).class, Class::ArgumentCount, "{text}");
            } else {
                assert!(eval_in(&mut grid(), &text).is_ok(), "{text}");
            }
        }
    }
}

#[test]
fn the_values_and_the_dates_are_array_places() {
    for (text, name) in [
        ("MIRR(F1:F3*1,0.1,0.12)", "MIRR"),
        ("XNPV(0.09,F1:F3*1,H1:H3)", "XNPV"),
        ("XNPV(0.09,F1:F3,H1:H3*1)", "XNPV"),
    ] {
        let r = eval_in(&mut grid(), text).expect_err(text);
        assert_eq!(r.class, Class::ArrayArgument, "{text}");
        assert_eq!(r.function.as_deref(), Some(name));
    }
    // The rates are one value each.
    let mut grid = grid().at(2, 26);
    let got = eval_in(&mut grid, "MIRR(F1:F3,F1:F3*1,F1:F3)").map(|v| show(&v));
    assert_eq!(got.as_deref(), Ok("0.0954451150103322"));
    let got = eval_in(&mut grid, "XNPV(F1:F3+0.09,F1:F3,H1:H3)").map(|v| show(&v));
    assert_eq!(got.as_deref(), Ok("10.0917431192661"));
}

#[test]
fn a_date_text_is_read_as_arithmetic_reads_it() {
    for text in [
        "SLN(\"1/2/2020\",1,2)",
        "EFFECT(\"1/2/2020\",1)",
        "MIRR(F1:F3,\"1/2/2020\",1)",
        "XNPV(\"1/2/2020\",F1:F3,H1:H3)",
    ] {
        let r = eval_in(&mut grid(), text).expect_err(text);
        assert_eq!(r.class, Class::DateTextNotRead, "{text}");
    }
}

#[test]
fn no_result_is_a_zero_below_0() {
    for text in [
        "SLN(0,0,-3)",
        "SYD(0,0,3,1)*1",
        "DB(1000000,1000000,6,3)",
        "DB(1000,2000,3,4)",
        "DDB(300,300,3,1)",
        "ISPMT(0,1,3,4000)",
        "ISPMT(0.1,3,3,4000)",
        "ISPMT(0.1,3,3,-4000)",
        "CUMIPMT(0.1,3,100,1,1,1)",
        "MIRR(I1:I3,0,0)",
        "XNPV(0.1,L4:L4,H1:H1)",
    ] {
        let mut grid = grid()
            .with("", 1, 9, Value::Number(-1.0))
            .with("", 2, 9, Value::Number(1.0))
            .with("", 3, 9, Value::Number(0.0))
            .with("", 4, 12, Value::Number(-0.0));
        match eval_in(&mut grid, text) {
            Ok(Value::Number(x)) => assert!(x == 0.0 && x.is_sign_positive(), "{text}: {x:?}"),
            other => panic!("{text}: {other:?}"),
        }
    }
}

#[test]
fn past_the_doubles_is_num() {
    all(&[
        ("SLN(1E308,-1E308,1)", NUM),
        ("SYD(1E308,-1E308,1,1)", NUM),
        // A step on the way alone.
        ("SYD(1E308,0,10,2)", NUM),
        ("DB(1E308,0,5,1)", NUM),
        ("DDB(1E308,0,10,1)", "2E+307"),
        ("ISPMT(1E300,1,3,1E300)", NUM),
        ("CUMIPMT(1E10,3,1E300,1,3,0)", NUM),
        ("CUMPRINC(0.1,3,1E308,1,3,0)", "-1E+308"),
        ("CUMIPMT(1E-300,3,1E300,1,1,0)", "-1"),
        ("CUMIPMT(1E-300,2,1E300,1,2,0)", "-1.5"),
        ("CUMIPMT(1E-320,3,1,1,3,0)", "-1.99997773436537E-320"),
        ("CUMPRINC(1E-300,3,300,1,1,0)", "-100"),
        ("CUMIPMT(0.1,1E300,100,1,2,0)", "-20"),
        ("CUMPRINC(0.1,100000,1E308,1,10,0)", "0"),
        ("MIRR(F1:F3,1E308,1E308)", "0.0954451150103322"),
        ("XNPV(1E308,F1:F3,H1:H3)", "-100"),
    ]);
}

#[test]
fn the_eleven_give_one_checksum() {
    // 500 calls of generated numbers a function. The checksum (FNV-1a over the
    // results' bits, an error by its text) is this crate's own on the host: it
    // holds that every target gives the same bits.
    let sums = [
        ("SLN", 0x5d8b_31ef_4a47_3d11_u64),
        ("SYD", 0x6d62_1565_92b2_d111),
        ("DB", 0x8458_77c0_1ec9_65e5),
        ("DDB", 0xc6b8_fe1f_4234_c7ac),
        ("EFFECT", 0xc6fd_7e02_6352_d998),
        ("NOMINAL", 0xee4a_8922_36d6_3e3d),
        ("CUMIPMT", 0x8b6e_a3e2_6f56_830d),
        ("CUMPRINC", 0xbe1d_d9f4_a342_6653),
        ("ISPMT", 0x0dd5_980f_b102_5091),
        ("MIRR", 0xac3a_4fea_7f82_5d07),
        ("XNPV", 0xe24e_fcdb_6e10_9f84),
    ];
    let mut wrong = Vec::new();
    for (name, want) in sums {
        let mut state = 0x9e37_79b9_7f4a_7c15_u64;
        let mut next = |to: u64| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state % to
        };
        let mut sum = 0xcbf2_9ce4_8422_2325_u64;
        for i in 0..500_u32 {
            let rate = match i % 3 {
                0 => (next(3000) + 1) as f64 / 120_000.0,
                1 => (next(5000) + 1) as f64 / 10_000.0,
                _ => (next(1000) + 1) as f64 * 1e-12,
            };
            let life = next(480) + 1;
            let start = next(life) + 1;
            let end = start + next(life - start + 1);
            let cost = next(100_000_000) as f64 / 100.0 + 1.0;
            let salvage = (cost * next(1000) as f64 / 10.0).round() / 100.0;
            let (kind, month) = (next(2), next(12) + 1);
            let factor = (next(400) + 1) as f64 / 100.0;
            let count = 2 + i % 24;
            let mut grid = Grid::default();
            for row in 1..=count {
                let value = next(2_000_000) as f64 / 100.0;
                let value = if row == 1 { -200_000.0 } else { value };
                let day = 39448 + if row == 1 { 0 } else { next(9000) };
                grid = grid.with("", row, 1, Value::Number(value)).with(
                    "",
                    row,
                    2,
                    Value::Number(day as f64),
                );
            }
            let formula = match name {
                "SLN" => format!("SLN({cost:?},{salvage:?},{life})"),
                "SYD" => format!("SYD({cost:?},{salvage:?},{life},{start})"),
                "DB" => format!("DB({cost:?},{salvage:?},{life},{start},{month})"),
                "DDB" => format!("DDB({cost:?},{salvage:?},{life},{start},{factor:?})"),
                "EFFECT" | "NOMINAL" => format!("{name}({rate:?},{life})"),
                "ISPMT" => format!("ISPMT({rate:?},{start},{life},{cost:?})"),
                "MIRR" => format!("MIRR(A1:A{count},{rate:?},0.05)"),
                "XNPV" => format!("XNPV({rate:?},A1:A{count},B1:B{count})"),
                _ => format!("{name}({rate:?},{life},{cost:?},{start},{end},{kind})"),
            };
            let mut take = |bits: u64| sum = (sum ^ bits).wrapping_mul(0x100_0000_01b3);
            match eval_in(&mut grid, &formula).expect("no refusal") {
                Value::Number(x) => take(x.to_bits()),
                other => show(&other).bytes().for_each(|b| take(b.into())),
            }
        }
        if sum != want {
            wrong.push(format!("{name} {sum:016x}"));
        }
    }
    assert!(wrong.is_empty(), "other bits: {}", wrong.join(", "));
}
