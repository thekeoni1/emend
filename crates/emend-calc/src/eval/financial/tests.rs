//! Tests of the eight financial functions (`specs/0070`, "Financial (P1)",
//! and planning's ruling A). Each value is worked by the closed form or,
//! for `IRR` and `RATE`, by bisection, to 60 digits outside the crate and
//! written to 15 as `general` writes it. No corpus is read.

use super::{crosses, discounted, equation, settle};
use crate::eval::Class;
use crate::eval::tests::{Grid, NA, V, eval_in, show};
use crate::value::{ErrorValue, Value};

const NUM: &str = "#NUM!";
const DIV0: &str = "#DIV/0!";
const NOT_SETTLED: &str = "refused iteration_not_settled";

/// A1:A7 100, 200, 300, "x", TRUE, empty, 400; B1:B2 #DIV/0!, 5; C1:C3
/// -100, 60, 60; D1:D3 -100, 230, -132 (roots 0.1 and 0.2); E1:E2 -1, -2;
/// F1:F3 -100, 300, -300 (no root); G1:G4 -1000, 300, 400, 500; H1:H2
/// -1E308, 1E308; I1:I4 -100, 10, 10, 10 (one root, -0.424).
fn grid() -> Grid {
    let mut grid = Grid::default();
    let columns: [(u32, &[Value]); 9] = [
        (
            1,
            &[
                Value::Number(100.0),
                Value::Number(200.0),
                Value::Number(300.0),
                Value::Text(String::new()),
                Value::Boolean(true),
                Value::Empty,
                Value::Number(400.0),
            ],
        ),
        (2, &[Value::Error(ErrorValue::Div0), Value::Number(5.0)]),
        (
            3,
            &[
                Value::Number(-100.0),
                Value::Number(60.0),
                Value::Number(60.0),
            ],
        ),
        (
            4,
            &[
                Value::Number(-100.0),
                Value::Number(230.0),
                Value::Number(-132.0),
            ],
        ),
        (5, &[Value::Number(-1.0), Value::Number(-2.0)]),
        (
            6,
            &[
                Value::Number(-100.0),
                Value::Number(300.0),
                Value::Number(-300.0),
            ],
        ),
        (
            7,
            &[
                Value::Number(-1000.0),
                Value::Number(300.0),
                Value::Number(400.0),
                Value::Number(500.0),
            ],
        ),
        (8, &[Value::Number(-1e308), Value::Number(1e308)]),
        (
            9,
            &[
                Value::Number(-100.0),
                Value::Number(10.0),
                Value::Number(10.0),
                Value::Number(10.0),
            ],
        ),
    ];
    for (column, values) in columns {
        for (row, v) in values.iter().enumerate() {
            let row = u32::try_from(row).expect("small") + 1;
            let v = match v {
                Value::Text(t) if t.is_empty() => Value::Text("x".into()),
                v => v.clone(),
            };
            grid = grid.with("", row, column, v);
        }
    }
    grid
}

fn n(text: &str) -> String {
    match eval_in(&mut grid(), text) {
        Ok(v) => show(&v),
        Err(r) => format!("refused {}", r.class.key()),
    }
}

fn number(text: &str) -> f64 {
    match eval_in(&mut grid(), text) {
        Ok(Value::Number(x)) => x,
        other => panic!("{text}: {other:?}"),
    }
}

/// The value within `rel` of `exact` (its 25 digits in the comment, the
/// literal the double nearest them): for a value
/// whose 15th digit sits at a rounding edge, so that the double nearest
/// the exact value may print the next digit, and for an iterated or
/// cancelling sum, whose last bits the order of operations sets.
fn close(text: &str, exact: f64, rel: f64) {
    let x = number(text);
    assert!(
        (x - exact).abs() <= rel * exact.abs(),
        "{text}: {x:e} against {exact:e}"
    );
}

#[test]
fn pv_by_the_equation() {
    assert_eq!(n("PV(0.1,3,-100)"), "248.685199098422");
    assert_eq!(n("PV(0.1,3,-100,0,1)"), "273.553719008264");
    assert_eq!(n("PV(0.1,3,-100,,2)"), "273.553719008264");
    assert_eq!(n("PV(0.05,10,-50,1000)"), "-227.826507081519");
    assert_eq!(n("PV(0.08,2.5,-100)"), "218.781669400103");
    assert_eq!(n("PV(0.1,-2,-100)"), "-210");
    // Rate 0, and no periods: -(pmt * nper + fv).
    assert_eq!(n("PV(0,4,-25)"), "100");
    assert_eq!(n("PV(0,4,-25,20)"), "80");
    assert_eq!(n("PV(0.1,0,-100,50)"), "-50");
}

#[test]
fn fv_by_the_equation() {
    assert_eq!(n("FV(0.1,3,-100)"), "331");
    assert_eq!(n("FV(0.1,3,-100,-1000,1)"), "1695.1");
    assert_eq!(n("FV(0.005,120,-200,-500,1)"), "33849.4470751151");
    assert_eq!(n("FV(0.08,2.5,-100)"), "265.198046461254");
    assert_eq!(n("FV(0,4,-25,-100)"), "200");
    assert_eq!(n("FV(0.1,0,-100,50)"), "-50");
    // FV of PV's result is the future value given to PV.
    assert_eq!(n("FV(0.05,10,-50,PV(0.05,10,-50,1000))"), "1000");
}

#[test]
fn nper_by_the_equation_and_where_none_solves_it() {
    assert_eq!(n("NPER(0.01,-100,1000)"), "10.5886444594232");
    assert_eq!(n("NPER(0.01,-100,1000,0,1)"), "10.4781450851168");
    assert_eq!(n("NPER(0.005,-200,8000,-1000,1)"), "39.4403322379713");
    assert_eq!(n("NPER(0.1,0,100,-200)"), "7.27254089734172");
    // A negative count is given as it is.
    assert_eq!(n("NPER(0.1,100,1000)"), "-7.27254089734172");
    assert_eq!(n("NPER(0,-25,100)"), "4");
    // Rate 0 and pmt 0: the division it is (ruling A 2).
    assert_eq!(n("NPER(0,0,100)"), DIV0);
    // pv + pmt / rate is 0; the quotient below 0.
    assert_eq!(n("NPER(0.1,-10,100)"), NUM);
    assert_eq!(n("NPER(0.1,-5,100)"), NUM);
    assert_eq!(n("NPER(0.1,0,100)"), NUM);
    // The quotient passes the doubles, whose logarithm is no number.
    assert_eq!(n("NPER(1,1E308,-9E307,-1E308)"), NUM);
    // NPER recovers the periods PMT was given.
    assert_eq!(n("NPER(0.1,PMT(0.1,3,100),100)"), "3");
}

#[test]
fn ipmt_and_ppmt_by_period_and_type() {
    assert_eq!(n("IPMT(0.1,1,3,1000)"), "-100");
    assert_eq!(n("IPMT(0.1,2,3,1000)"), "-69.7885196374622");
    assert_eq!(n("IPMT(0.1,3,3,1000)"), "-36.5558912386707");
    // Type 1: the first payment is at time 0, no interest.
    assert_eq!(n("IPMT(0.1,1,3,1000,0,1)"), "0");
    assert_eq!(n("IPMT(0.1,2,3,1000,0,1)"), "-63.4441087613293");
    assert_eq!(n("IPMT(0.1,3,3,1000,0,1)"), "-33.2326283987915");
    // A fractional period is used as it is.
    assert_eq!(n("IPMT(0.1,1.5,3,1000)"), "-85.2541244198938");
    assert_eq!(n("IPMT(0.1,2.5,3,1000,0,1)"), "-48.6982331812231");
    assert_eq!(n("PPMT(0.1,1,3,1000)"), "-302.114803625378");
    assert_eq!(n("PPMT(0.1,2,3,1000)"), "-332.326283987915");
    assert_eq!(n("PPMT(0.1,1,3,1000,0,1)"), "-365.558912386707");
    // -398.7915407854984892983013: the nearest double prints ...499.
    close("PPMT(0.1,3,3,1000,200,1)", -398.791_540_785_498_5, 1e-15);
    // Rate 0: no interest, the payment all principal.
    assert_eq!(n("IPMT(0,2,4,100)"), "0");
    assert_eq!(n("PPMT(0,2,4,100)"), "-25");
    // A period outside 1 to nper.
    for text in [
        "IPMT(0.1,0,3,1000)",
        "IPMT(0.1,3.5,3,1000)",
        "IPMT(0.1,0.5,3,1000,0,1)",
        "PPMT(0.1,4,3,1000)",
        "PPMT(0.1,-1,3,1000)",
        "IPMT(0.1,1,0,1000)",
    ] {
        assert_eq!(n(text), NUM, "{text}");
    }
}

#[test]
fn ppmt_and_ipmt_add_to_pmt_and_ppmt_pays_the_principal() {
    for rate in ["0.1", "0.005", "-0.3", "2", "0"] {
        for kind in ["0", "1"] {
            let pmt = number(&format!("PMT({rate},12,1000,100,{kind})"));
            let mut principal = 0.0;
            for per in 1..=12 {
                let i = number(&format!("IPMT({rate},{per},12,1000,100,{kind})"));
                let p = number(&format!("PPMT({rate},{per},12,1000,100,{kind})"));
                assert!(
                    ((i + p) - pmt).abs() <= 1e-15 * pmt.abs(),
                    "{rate} {per} {kind}"
                );
                principal += p;
            }
            if kind == "0" {
                // At rate 2 the growth 3^12 cancels to 1e-11 of it.
                assert!((principal + 1100.0).abs() < 1e-7, "{rate}: {principal}");
            }
        }
    }
}

#[test]
fn npv_discounts_from_period_1_and_reads_as_sum_does() {
    assert_eq!(n("NPV(0.1,100,200,300)"), "481.592787377911");
    assert_eq!(n("NPV(0.1,A1:A3)"), "481.592787377911");
    // In an area a text, a logical and an empty cell take no period.
    assert_eq!(n("NPV(0.1,A1:A7)"), "754.79816952394");
    // 16.32354297090363746869361, the -1000 cancelling the rest.
    close("NPV(0.08,G1:G4)", 16.323_542_970_903_638, 1e-14);
    // Written: a logical and a number text are taken; another text is
    // #VALUE! (ruling A 3).
    assert_eq!(n("NPV(0.1,TRUE,\"2\")"), "2.56198347107438");
    assert_eq!(n("NPV(0.1,\"x\")"), V);
    // An error in an area is the result (ruling A 3).
    assert_eq!(n("NPV(0.1,B1:B2)"), DIV0);
    assert_eq!(n("NPV(0.1,A1,#N/A)"), NA);
    assert_eq!(n("NPV(#N/A,#DIV/0!)"), NA);
    // A rate below -1, and -1.
    assert_eq!(n("NPV(-1.5,100,100)"), "200");
    assert_eq!(n("NPV(-1,100)"), DIV0);
    // No value taken.
    assert_eq!(n("NPV(0.1,A4:A6)"), "0");
}

#[test]
fn irr_settles_at_the_root_npv_takes_to_0() {
    // 0.1306623862918074852584263, half a unit of the 15th digit from
    // its edge.
    close("IRR(C1:C3)", 0.130_662_386_291_807_5, 1e-15);
    assert_eq!(n("IRR(G1:G4)"), "0.0889633946933499");
    // NPV at the IRR is 0, for the values after the first.
    let rest = number("NPV(IRR(G1:G4),G2:G4)+G1");
    assert!(rest.abs() < 1e-9, "{rest}");
    // A guess, and a guess written empty (0).
    close("IRR(C1:C3,0.5)", 0.130_662_386_291_807_5, 1e-15);
    close("IRR(C1:C3,)", 0.130_662_386_291_807_5, 1e-15);
    // Two sign changes: the root of the guess's basin. The two roots are
    // close together, so f' is small against the terms and their
    // rounding moves the root by some 1e-15.
    close("IRR(D1:D3)", 0.1, 1e-13);
    close("IRR(D1:D3,0.05)", 0.1, 1e-13);
    close("IRR(D1:D3,0.3)", 0.2, 1e-13);
}

#[test]
fn irr_is_refused_where_a_step_reaches_a_rate_of_minus_1() {
    // From the double next above -1 the half-way step rounds to -1 itself
    // (specs/0076 ruling B 3). The first list's root is nearer -1 than that.
    for values in [[-1e20, 1.0], [1e20, -1.0], [-3e16, 1.0]] {
        let mut grid = Grid::default()
            .with("", 1, 1, Value::Number(values[0]))
            .with("", 1, 2, Value::Number(values[1]));
        let got = eval_in(&mut grid, "IRR(A1:B1,-0.9999999999999999)");
        assert_eq!(got.unwrap_err().class, Class::IterationNotSettled);
    }
}

#[test]
fn irr_and_rate_have_no_numbers_at_a_rate_of_minus_1() {
    // specs/0076 rulings B 3 and C 1. Just above -1 both have them.
    let terms = [100.0, -1000.0, 100.0];
    for (rate, finite) in [
        (-1.0, false),
        (-1.5, false),
        (-0.999_999_999_999_999_9, true),
    ] {
        let (value, slope, size) = discounted(&terms, rate);
        assert_eq!(!value.is_nan(), finite, "{rate}");
        assert_eq!(!slope.is_nan(), finite, "{rate}");
        assert_eq!(!size.is_nan(), finite, "{rate}");
        for t in [0.0, 1.0] {
            let (value, slope, size) = equation([0.01, 100.0, -1000.0, 100.0, t], rate);
            assert_eq!(!value.is_nan(), finite, "{rate}");
            assert_eq!(!slope.is_nan(), finite, "{rate}");
            assert_eq!(!size.is_nan(), finite, "{rate}");
        }
    }
    // The run from the double next above -1; 0.4.0 gave -1.
    for call in [
        "0.01,100,-1000,100",
        "0.5,230,-1E20,1000",
        "0.01,-100,1000,-100",
    ] {
        let text = format!("RATE({call},0,-0.9999999999999999)");
        assert_eq!(n(&text), "refused iteration_not_settled", "{text}");
    }
}

#[test]
fn a_run_whose_sum_of_sizes_is_infinite_settles_by_its_value() {
    // specs/0076 ruling D 2: the step from 1E-8 to 0 settles, and 0 is a rate
    // only by what the function gives there.
    let at_0 =
        |there: (f64, f64, f64)| settle(1e-8, |r| if r == 0.0 { there } else { (r, 1.0, r.abs()) });
    assert_eq!(at_0((0.0, 1.0, 1.0)), Some(0.0));
    assert_eq!(at_0((f64::INFINITY, 1.0, f64::INFINITY)), None);
    assert_eq!(at_0((1.7e300, 1.0, f64::INFINITY)), Some(0.0));
    assert_eq!(at_0((1.8e300, 1.0, f64::INFINITY)), None);
    assert_eq!(at_0((f64::INFINITY, 1.0, 1.0)), None);
}

#[test]
fn irr_errors_and_refusals() {
    // No positive value, no negative value [D].
    assert_eq!(n("IRR(E1:E2)"), NUM);
    assert_eq!(n("IRR(A1:A3)"), NUM);
    assert_eq!(n("IRR(5)"), NUM);
    // A guess of -1 or below (specs/0071 ruling K 11), after the signs.
    assert_eq!(n("IRR(C1:C3,-1)"), V);
    assert_eq!(n("IRR(C1:C3,-2)"), V);
    assert_eq!(n("IRR(E1:E2,-1)"), NUM);
    // An error among the values, then in the guess; one written in the
    // values' place is the result (ruling L 5).
    assert_eq!(n("IRR(B1:B2)"), V);
    assert_eq!(n("IRR(B1:B2,#N/A)"), V);
    assert_eq!(n("IRR(#N/A)"), NA);
    assert_eq!(n("IRR(C1:C3,#N/A)"), NA);
    // No root: the run does not settle (ruling A 5), with the half-way
    // step of ruling B 3 in place.
    assert_eq!(n("IRR(F1:F3)"), "refused iteration_not_settled");
    // A written value in the array place that is a text or a logical is
    // skipped, as an area's are, so no value is left and the call gives
    // #NUM!; NPV gives #VALUE! for a written text (ruling E 5, a named
    // choice `[C]`).
    assert_eq!(n("IRR(\"x\")"), NUM);
    assert_eq!(n("IRR(\"5\")"), NUM);
    assert_eq!(n("IRR(TRUE)"), NUM);
    // An array literal, and an expression in the array place.
    assert_eq!(n("IRR({-1,2})"), "refused array");
    assert_eq!(n("IRR(C1:C3*1)"), "refused array_argument");
}

#[test]
fn a_step_to_minus_1_or_below_goes_half_way_and_the_run_settles() {
    // -100 and three of 10: from the default guess the first Newton step
    // reaches -1.6; half way steps take the run to the one root,
    // -0.4244174438316308177915530 (ruling B 4).
    close("IRR(I1:I4)", -0.424_417_443_831_630_8, 1e-14);
    let root = number("IRR(I1:I4)");
    let npv = number(&format!("NPV({root},I2:I4)")) - 100.0;
    assert!(npv.abs() < 1e-10, "{npv}");
    // The same from a guess written empty (0) and from 0.5.
    close("IRR(I1:I4,)", -0.424_417_443_831_630_8, 1e-14);
    close("IRR(I1:I4,0.5)", -0.424_417_443_831_630_8, 1e-14);
}

#[test]
fn a_run_that_settles_where_there_is_no_root_is_refused() {
    // From a guess a hair above -1 the sum and its slope are both huge;
    // one step smaller than 1e-7 stops the run at about -0.99999987,
    // where the sum is about 4e21 beside terms of the same size. Before
    // ruling C 3 that rate was the result.
    assert_eq!(n("IRR(I1:I4,-0.9999999)"), NOT_SETTLED);
    assert_eq!(n("IRR(C1:C3,-0.9999999)"), NOT_SETTLED);
    // RATE from a guess a hair above -1: refused. RATE(3,...) settled at
    // about -0.99999987 with no root there; RATE(48,...) did not settle
    // and was refused before ruling C 3 too.
    assert_eq!(n("RATE(3,-100,250,0,0,-0.9999999)"), NOT_SETTLED);
    assert_eq!(n("RATE(48,-200,8000,0,0,-0.9999999)"), NOT_SETTLED);
    // A root found is not refused: at it the value is near 1e-16 of the
    // terms.
    close("IRR(I1:I4)", -0.424_417_443_831_630_8, 1e-14);
    assert_eq!(n("RATE(3,PMT(0.1,3,100),100)"), "0.1");
}

#[test]
fn rate_recovers_pmts_rate_and_settles() {
    // 0.007701472488202043815969130; h cancels 8000 against 8000.
    close("RATE(48,-200,8000)", 0.007_701_472_488_202_044, 1e-15);
    assert_eq!(n("RATE(10,-100,700,0,1)"), "0.0898051031100071");
    assert_eq!(n("RATE(2.5,-50,100)"), "0.138382347167344");
    assert_eq!(n("RATE(3,PMT(0.1,3,100),100)"), "0.1");
    assert_eq!(n("RATE(3,PMT(0.1,3,100,0,1),100,0,1)"), "0.1");
    close(
        "RATE(48,-200,8000,0,0,0.02)",
        0.007_701_472_488_202_044,
        1e-15,
    );
    // From 0.5 the first Newton step would reach below -1; the step goes
    // half way to -1 instead and the run settles (ruling B 3 and 4).
    close(
        "RATE(48,-200,8000,0,0,0.5)",
        0.007_701_472_488_202_044,
        1e-15,
    );
    // A guess written empty is 0, where the derivative's series is used.
    close("RATE(48,-200,8000,,,)", 0.007_701_472_488_202_044, 1e-15);
    // A root at 0.
    assert!(number("RATE(4,-25,100)").abs() < 1e-12);
    // nper 0 or below; a guess of -1 or below (specs/0071 ruling O 3).
    assert_eq!(n("RATE(0,-25,100)"), NUM);
    assert_eq!(n("RATE(-4,-25,100)"), NUM);
    assert_eq!(n("RATE(4,-25,100,0,0,-1)"), V);
    assert_eq!(n("RATE(4,-25,100,0,0,-2)"), V);
    assert_eq!(n("RATE(0,-25,100,0,0,-1)"), NUM);
    // No root: the run does not settle (ruling A 5).
    assert_eq!(n("RATE(3,100,100)"), "refused iteration_not_settled");
}

#[test]
fn a_rate_near_minus_1_is_given_only_where_the_equation_changes_sign() {
    // specs/0076 ruling Q 9. The payment and the future value cancel and
    // leave no root there; 0.4.0 gave the rate it had stopped at.
    for call in [
        "2,230,100,-230,0,-0.9999999999999999",
        "2,230,100,-230,0,-0.9999999999",
        "3,-5000,-20,5000,0,-0.9999999999999999",
        // The equation touches 0 at -0.75 and does not cross it: the limit.
        "2,-8,16,9,0,-0.7",
    ] {
        let text = format!("RATE({call})");
        assert_eq!(n(&text), "refused iteration_not_settled", "{text}");
    }
    // Roots there, each a rate of the function, of both types.
    close("RATE(12,-4930.62,19114.61,5000,0,-0.99)", -0.986_124, 1e-6);
    close("RATE(12,-4351.97,22023.04,5000,0,-0.9)", -0.870_394, 1e-6);
    close("RATE(1,-1,100,-1,0,-0.9)", -0.98, 1e-14);
    close("RATE(1,-1,100,-1,1,-0.9)", -1.0 + 1.0 / 99.0, 1e-14);
    // Each side of -0.5: half of the present value left after one period.
    close("RATE(1,0,-100,50,0,-0.4)", -0.5, 1e-14);
    close("RATE(1,0,-100,49,0,-0.4)", -0.51, 1e-14);
    close("RATE(1,0,-100,51,0,-0.4)", -0.49, 1e-14);
    // Each side of 2E-7 from -1 (ruling R 3), both true rates.
    close("RATE(1,0,-100,2.1E-5,0,-0.9999998)", -1.0 + 2.1e-7, 1e-14);
    assert_eq!(n("RATE(1,0,-100,1.9E-5,0,-0.9999998)"), NOT_SETTLED);
    // The root is at -1 + 1E-9, and the run settles beside -1.
    assert_eq!(
        n("RATE(3,100,-1E20,-100,0,-0.9999999999999999)"),
        NOT_SETTLED
    );
}

#[test]
fn above_minus_a_half_a_rate_needs_no_change_of_sign() {
    // The equation touches 0 at 0.25 and does not cross it: given, as before.
    close("RATE(2,-160,64,260,0,0.3)", 0.25, 1e-6);
}

#[test]
fn between_minus_0_6_and_minus_a_half_the_change_of_sign_is_asked() {
    // specs/0076 ruling S 1. The equation touches 0 at -0.55, a double root.
    assert_eq!(n("RATE(2,-90,100,110.25,0,-0.5)"), NOT_SETTLED);
}

#[test]
fn a_rate_whose_payment_and_future_value_cancel_is_given_by_the_joined_terms() {
    // specs/0076 ruling S 1. One period: the root is -(pmt + fv) / pv - 1,
    // worked exactly from the doubles. `future * r - payment` in place of the
    // joined terms loses the 4.04 the two leave, and refuses it.
    close(
        "RATE(1,-1000000004,-0.8,1000000004.04,0,-0.949)",
        -0.950_000_047_683_715_8,
        1e-7,
    );
}

#[test]
fn rates_change_of_sign_is_asked_1e_7_to_each_side() {
    // One period, no payment: h = pv + fv / e, 0 at e = -fv / pv.
    let at = |root: f64, e: f64| crosses([1.0, 0.0, -1.0, root, 0.0], e - 1.0);
    // The two ends, 1E-7 away, beside a root of 0.25.
    assert!(at(0.25, 0.25 + 0.99e-7) && at(0.25, 0.25 - 0.99e-7));
    assert!(!at(0.25, 0.25 + 1.01e-7) && !at(0.25, 0.25 - 1.01e-7));
    // With 1 + rate at most 2E-7 no rate passes, a root or not (ruling R 3).
    assert!(at(2.01e-7, 2.01e-7) && at(1.02e-7, 2.01e-7));
    assert!(!at(1.99e-7, 1.99e-7) && !at(1.5e-7, 1.5e-7) && !at(1e-9, 1e-9));
}

#[test]
fn pv_and_fv_work_their_formula_at_a_rate_of_minus_1_and_below() {
    // specs/0071 ruling K 10.
    assert_eq!(n("PV(-2,3,-100)"), "-100");
    assert_eq!(n("FV(-1,5,-100)"), "100");
    assert_eq!(n("FV(-2,3,-100)"), "100");
    assert_eq!(n("FV(-3,2,-100,50)"), "-300");
    assert_eq!(n("PV(-3,2,-100,50,1)"), "37.5");
    // A division by 0 (ruling O 4), which takes a count above 0; and a
    // power that is no real number.
    assert_eq!(n("PV(-1,3,-100)"), DIV0);
    assert_eq!(n("PV(-1,0.5,-100,50,1)"), DIV0);
    assert_eq!(n("PV(-1,0,-100,50)"), "-50");
    assert_eq!(n("PV(-1,-3,-100)"), "-100");
    assert_eq!(n("PV(-2,2.5,-100)"), NUM);
    assert_eq!(n("FV(-2,2.5,-100)"), NUM);
}

#[test]
fn a_rate_of_minus_1_and_below_is_num() {
    for f in ["NPER(@,-100,1000)", "IPMT(@,1,3,1000)", "PPMT(@,1,3,1000)"] {
        for rate in ["-1", "-2"] {
            let text = f.replace('@', rate);
            assert_eq!(n(&text), NUM, "{text}");
        }
    }
}

#[test]
fn a_small_growth_keeps_its_digits_in_pv_fv_pmt_ipmt_and_ppmt() {
    // specs/0076 ruling V 2: from the growth less 1 these were wrong from the
    // ninth digit on or 0. The values are exact ones, rounded.
    for (text, exact) in [
        ("PV(0.1,100,0,-1000000)", 72.56571590148197),
        ("PV(0.1,200,0,-1000000)", 0.005265783124294592),
        ("PV(0.1,400,0,-1E20)", 2772.847191210572),
        ("FV(-0.1,200,0,-1000000)", 0.0007055079108655324),
        ("FV(-0.5,60,0,-1000000)", 8.673617379884035e-13),
        ("FV(-0.1,400,0,-1E20)", 49.774141229384796),
        ("PMT(0.1,200,0,-1000000)", 0.0005265783152023065),
        ("PMT(0.1,400,0,-1E20)", 277.2847191210572),
        ("IPMT(-0.1,300,400,1000)", 2.0820921190640934e-12),
        ("PPMT(-0.1,300,400,1000)", -2.082141893205323e-12),
    ] {
        close(text, exact, 1e-15);
    }
}

#[test]
fn rate_far_from_its_present_value_keeps_its_stated_limit() {
    // specs/0076 ruling W 1, as in 0.4.0: the first has the roots
    // 0.1006236524968714 and 0.102, the second 0.1.
    let text = "RATE(400,-0.029063,0.27892202581679004,448193000000000,0,0.0816)";
    assert_eq!(number(text), 0.10419757964575388);
    let refusal = eval_in(&mut grid(), "RATE(240,0,-0.1163470997962509,1000000000)").unwrap_err();
    assert_eq!(refusal.class, Class::IterationNotSettled);
}

#[test]
fn npv_loses_a_discount_below_the_normal_doubles() {
    // specs/0076 ruling V 5, a stated limit: the exact value is 1E-20.
    assert_eq!(number("NPV(1E64,0,0,0,0,1E300)"), 9.99988867182683e-21);
}

#[test]
fn an_error_in_each_place_is_the_result_the_first_first() {
    let calls: [&[&str]; 7] = [
        &["PV", "0.1", "3", "-100", "50", "1"],
        &["FV", "0.1", "3", "-100", "50", "1"],
        &["NPER", "0.1", "-100", "500", "50", "1"],
        &["IPMT", "0.1", "2", "3", "1000", "50", "1"],
        &["PPMT", "0.1", "2", "3", "1000", "50", "1"],
        &["RATE", "3", "-100", "250", "0", "0", "0.1"],
        &["NPV", "0.1", "100", "200"],
    ];
    for call in calls {
        for place in 1..call.len() {
            let mut args: Vec<&str> = call[1..].to_vec();
            args[place - 1] = "#N/A";
            if place < args.len() {
                args[place] = "#DIV/0!";
            }
            let text = format!("{}({})", call[0], args.join(","));
            assert_eq!(n(&text), NA, "{text}");
        }
    }
}

#[test]
fn a_date_text_is_read_as_arithmetic_reads_it() {
    let refused = |text: &str| eval_in(&mut grid(), text).map_err(|r| r.class);
    for text in [
        "PV(\"1/2/2020\",3,-100)",
        "NPER(0.1,\"1/2/2020\",100)",
        "IPMT(0.1,1,3,\"1/2/2020\")",
        "RATE(3,-100,250,0,0,\"1/2/2020\")",
        "NPV(\"1/2/2020\",1)",
        "IRR(C1:C3,\"1/2/2020\")",
    ] {
        assert_eq!(refused(text), Err(Class::DateTextNotRead), "{text}");
    }
    assert_eq!(n("FV(\"0.1\",\"3\",\"-100\")"), "331");
}

/// 1E308 and -1E308 in each number argument of the eight (ruling A 8):
/// the call, and its result. `~0` is a value within 1e-12 of 0.
const OVERFLOW: [(&str, &str); 76] = [
    ("PV(1E308,3,-100,50,1)", NUM),
    ("PV(-1E308,3,-100,50,1)", NUM),
    ("PV(0.1,1E308,-100,50,1)", "1100"),
    ("PV(0.1,-1E308,-100,50,1)", NUM),
    ("PV(0.1,3,1E308,50,1)", NUM),
    ("PV(0.1,3,-1E308,50,1)", NUM),
    ("PV(0.1,3,-100,1E308,1)", "-7.51314800901578E+307"),
    ("PV(0.1,3,-100,-1E308,1)", "7.51314800901578E+307"),
    ("PV(0.1,3,-100,50,1E308)", "235.987978963186"),
    ("PV(0.1,3,-100,50,-1E308)", "235.987978963186"),
    ("FV(1E308,3,-100,50,1)", NUM),
    ("FV(-1E308,3,-100,50,1)", NUM),
    ("FV(0.1,1E308,-100,50,1)", NUM),
    ("FV(0.1,-1E308,-100,50,1)", "-1100"),
    ("FV(0.1,3,1E308,50,1)", NUM),
    ("FV(0.1,3,-1E308,50,1)", NUM),
    ("FV(0.1,3,-100,1E308,1)", "-1.331E+308"),
    ("FV(0.1,3,-100,-1E308,1)", "1.331E+308"),
    ("FV(0.1,3,-100,50,1E308)", "297.55"),
    ("FV(0.1,3,-100,50,-1E308)", "297.55"),
    ("NPER(1E308,-100,500,50,1)", NUM),
    ("NPER(-1E308,-100,500,50,1)", NUM),
    ("NPER(0.1,1E308,500,50,1)", NUM),
    ("NPER(0.1,-1E308,500,50,1)", NUM),
    ("NPER(0.1,-100,1E308,50,1)", NUM),
    ("NPER(0.1,-100,-1E308,50,1)", "-7366.98527756788"),
    ("NPER(0.1,-100,500,1E308,1)", "7373.81128049303"),
    ("NPER(0.1,-100,500,-1E308,1)", NUM),
    ("NPER(0.1,-100,500,50,1E308)", "6.82600292515268"),
    ("NPER(0.1,-100,500,50,-1E308)", "6.82600292515268"),
    ("IPMT(1E308,2,3,1000,50,1)", NUM),
    ("IPMT(-1E308,2,3,1000,50,1)", NUM),
    ("IPMT(0.1,1E308,3,1000,50,1)", NUM),
    ("IPMT(0.1,-1E308,3,1000,50,1)", NUM),
    ("IPMT(0.1,2,1E308,1000,50,1)", "-90.9090909090909"),
    ("IPMT(0.1,2,-1E308,1000,50,1)", NUM),
    ("IPMT(0.1,2,3,1E308,50,1)", "-6.34441087613293E+306"),
    ("IPMT(0.1,2,3,-1E308,50,1)", "6.34441087613293E+306"),
    ("IPMT(0.1,2,3,1000,1E308,1)", "2.74649821477616E+306"),
    ("IPMT(0.1,2,3,1000,-1E308,1)", "-2.74649821477616E+306"),
    ("IPMT(0.1,2,3,1000,50,1E308)", "-62.0708596539412"),
    ("IPMT(0.1,2,3,1000,50,-1E308)", "-62.0708596539412"),
    ("PPMT(1E308,2,3,1000,50,1)", NUM),
    ("PPMT(-1E308,2,3,1000,50,1)", NUM),
    ("PPMT(0.1,1E308,3,1000,50,1)", NUM),
    ("PPMT(0.1,-1E308,3,1000,50,1)", NUM),
    ("PPMT(0.1,2,1E308,1000,50,1)", "~0"),
    ("PPMT(0.1,2,-1E308,1000,50,1)", NUM),
    ("PPMT(0.1,2,3,1E308,50,1)", "-3.02114803625378E+307"),
    ("PPMT(0.1,2,3,-1E308,50,1)", "3.02114803625378E+307"),
    ("PPMT(0.1,2,3,1000,1E308,1)", "-3.02114803625378E+307"),
    ("PPMT(0.1,2,3,1000,-1E308,1)", "3.02114803625378E+307"),
    ("PPMT(0.1,2,3,1000,50,1E308)", "-317.220543806647"),
    ("PPMT(0.1,2,3,1000,50,-1E308)", "-317.220543806647"),
    ("RATE(1E308,-100,250,0,0,0.1)", "0.4"),
    ("RATE(-1E308,-100,250,0,0,0.1)", NUM),
    ("RATE(3,1E308,250,0,0,0.1)", NOT_SETTLED),
    ("RATE(3,-1E308,250,0,0,0.1)", NOT_SETTLED),
    ("RATE(3,-100,1E308,0,0,0.1)", NOT_SETTLED),
    ("RATE(3,-100,-1E308,0,0,0.1)", NOT_SETTLED),
    ("RATE(3,-100,250,1E308,0,0.1)", NOT_SETTLED),
    ("RATE(3,-100,250,-1E308,0,0.1)", NOT_SETTLED),
    ("RATE(3,-100,250,0,1E308,0.1)", "0.21525043702153"),
    ("RATE(3,-100,250,0,-1E308,0.1)", "0.21525043702153"),
    ("RATE(3,-100,250,0,0,1E308)", NOT_SETTLED),
    ("RATE(3,-100,250,0,0,-1E308)", V),
    ("NPV(1E308,100,200)", "1E-306"),
    ("NPV(-1E308,100,200)", "-1E-306"),
    ("NPV(0.1,1E308,200)", "9.09090909090909E+307"),
    ("NPV(0.1,-1E308,200)", "-9.09090909090909E+307"),
    ("NPV(0.1,100,1E308)", "8.26446280991736E+307"),
    ("NPV(0.1,100,-1E308)", "-8.26446280991736E+307"),
    ("IRR(C1:C3,1E308)", NOT_SETTLED),
    ("IRR(C1:C3,-1E308)", V),
    ("IRR(H1:H2)", "~0"),
    ("IRR(H1:H2,0.2)", "~0"),
];

#[test]
fn overflow_in_each_number_argument_is_num_or_a_finite_value() {
    for (text, want) in OVERFLOW {
        if want == "~0" {
            assert!(number(text).abs() < 1e-12, "{text}");
        } else {
            assert_eq!(n(text), want, "{text}");
        }
    }
}

#[test]
fn the_financial_functions_give_one_checksum() {
    // specs/0076 P1: 500 loans and flows of generated numbers a function. The
    // checksum (FNV-1a over the results' bits, an error or a refusal by its
    // text) is this crate's own on the host: it holds that every target gives
    // the same bits, and not that they are the nearest.
    let sums = [
        ("PV", 0x8aae_7098_6f57_fbde_u64),
        ("FV", 0x2852_67c5_b172_cafa),
        ("PMT", 0x293c_78cc_fa49_2ba7),
        ("NPER", 0x6850_23d7_3ff2_0e62),
        ("IPMT", 0xbc79_0ab0_ddc2_26a7),
        ("PPMT", 0x1f68_0260_ee41_13fb),
        ("NPV", 0x26b4_e34e_e9d6_b46b),
        ("IRR", 0x97ef_d76a_c3de_0e48),
        ("RATE", 0xf0e7_5307_7374_1dbd),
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
        for i in 0..500 {
            // Rates by the month, by the year, below 0 and very small.
            let rate = match i % 4 {
                0 => next(3000) as f64 / 120_000.0,
                1 => next(5000) as f64 / 10_000.0,
                2 => next(150) as f64 / -100.0,
                _ => next(1000) as f64 * 1e-12,
            };
            let periods = match i % 3 {
                0 => (next(480) + 1) as f64,
                1 => (next(60) + 1) as f64,
                _ => (next(6000) + 100) as f64 / 100.0,
            };
            let per = next(periods as u64) + 1;
            let mut money = || next(20_000_001) as f64 / 100.0 - 100_000.0;
            let (a, b) = (money(), if i % 2 == 0 { 0.0 } else { money() });
            let kind = i % 5 / 4;
            let flows: Vec<Value> = (0..2 + i % 24)
                .map(|k| if k == 0 { -200_000.0 } else { money().abs() })
                .map(Value::Number)
                .collect();
            let area = format!("A1:A{}", flows.len());
            let mut grid = (1..)
                .zip(flows)
                .fold(Grid::default(), |grid, (row, value)| {
                    grid.with("", row, 1, value)
                });
            let formula = match name {
                "NPV" => format!("NPV({rate:?},{area})"),
                "IRR" => format!("IRR({area})"),
                "NPER" => format!(
                    "NPER({rate:?},{:?},{b:?},{:?},{kind})",
                    -a.abs(),
                    a.abs() * 9.0
                ),
                "RATE" => format!(
                    "RATE({periods:?},{:?},{:?},0,{kind})",
                    -a.abs(),
                    a.abs() * 9.0
                ),
                "IPMT" | "PPMT" => format!("{name}({rate:?},{per},{periods:?},{a:?},{b:?},{kind})"),
                _ => format!("{name}({rate:?},{periods:?},{a:?},{b:?},{kind})"),
            };
            let mut take = |bits: u64| sum = (sum ^ bits).wrapping_mul(0x100_0000_01b3);
            match eval_in(&mut grid, &formula) {
                Ok(Value::Number(x)) => take(x.to_bits()),
                Ok(other) => show(&other).bytes().for_each(|b| take(b.into())),
                Err(refusal) => refusal.class.key().bytes().for_each(|b| take(b.into())),
            }
        }
        if sum != want {
            wrong.push(format!("{name} {sum:016x}"));
        }
    }
    assert!(wrong.is_empty(), "other bits: {}", wrong.join(", "));
}
