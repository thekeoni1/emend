//! Tests of the functions of P2 (`specs/0063`, "Areas and calls (P2)"):
//! each function, each argument rule and each rule the module documents
//! as chosen. No corpus is read.

use super::*;
use crate::eval::tests::{Grid, NA, V, ev, eval_in, refused as refusal_of, show};

/// A grid: A1 1, A2 the text "x", A3 TRUE, A4 empty, A5 #DIV/0!, A6 0,
/// B1 the text "TRUE", B2 2.5; the formula at `own` if given.
fn grid(own: Option<(u32, u32)>) -> Grid {
    Grid {
        own,
        ..Grid::default()
    }
    .with("", 1, 1, Value::Number(1.0))
    .with("", 2, 1, Value::Text("x".into()))
    .with("", 3, 1, Value::Boolean(true))
    .with("", 5, 1, Value::Error(ErrorValue::Div0))
    .with("", 6, 1, Value::Number(0.0))
    .with("", 1, 2, Value::Text("TRUE".into()))
    .with("", 2, 2, Value::Number(2.5))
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

#[test]
fn the_functions_are_found_in_any_case_with_their_limits() {
    // P2's twelve, P3's fourteen and P4's seven; part 4 P1's ten and P2's
    // nine; specs/0068 P1's eleven of logic and information and eighteen
    // of counting and statistics; P2's sixteen of math; specs/0069 P1's
    // fourteen of text, P2's eleven of date and time and P3's six of
    // lookup; specs/0070 P1's eight financial and P2's five database.
    // specs/0074 P2's fourteen newer ones and P3's seventeen. specs/0075
    // P1's twenty-four and P2's twenty-three. specs/0076 P2's eleven.
    assert_eq!(FUNCTIONS.len(), 243);
    for (name, f, fewest, most) in FUNCTIONS {
        assert_eq!(find(name), Some((f, fewest, most)));
        assert!(fewest <= most);
    }
    assert_eq!(find("BAHTTEXT"), None);
    assert_eq!(ev("true()"), "TRUE");
    assert_eq!(ev("Abs(-2)"), "2");
}

/// The 31 of `specs/0074` part 1 as a file stores them (its ruling D 3),
/// written out from the design note's table: P2's fourteen, P3's seventeen.
pub(crate) const STORED: [&str; 31] = [
    "_xlfn.IFS",
    "_xlfn.IFNA",
    "_xlfn.XOR",
    "_xlfn.SWITCH",
    "_xlfn.CONCAT",
    "_xlfn.TEXTJOIN",
    "_xlfn.NUMBERVALUE",
    "_xlfn.UNICHAR",
    "_xlfn.UNICODE",
    "_xlfn.MAXIFS",
    "_xlfn.MINIFS",
    "_xlfn.XLOOKUP",
    "_xlfn.XMATCH",
    "_xlfn.ISFORMULA",
    "_xlfn.STDEV.S",
    "_xlfn.STDEV.P",
    "_xlfn.VAR.S",
    "_xlfn.VAR.P",
    "_xlfn.MODE.SNGL",
    "_xlfn.PERCENTILE.INC",
    "_xlfn.QUARTILE.INC",
    "_xlfn.RANK.EQ",
    "_xlfn.RANK.AVG",
    "_xlfn.COVARIANCE.P",
    "_xlfn.COVARIANCE.S",
    "_xlfn.CEILING.MATH",
    "_xlfn.FLOOR.MATH",
    "_xlfn.ISOWEEKNUM",
    "_xlfn.DAYS",
    "NETWORKDAYS.INTL",
    "WORKDAY.INTL",
];

/// The other form of a name of [`STORED`]: without the prefix, or with it
/// for the two stored without one.
pub(crate) fn other_form(stored: &str) -> String {
    match stored.strip_prefix("_xlfn.") {
        Some(name) => name.to_string(),
        None => format!("_xlfn.{stored}"),
    }
}

#[test]
fn a_newer_function_is_found_by_its_stored_name_alone() {
    // specs/0074 rulings A and L 8: in any case, and in one form.
    for name in STORED {
        let upper = name.to_ascii_uppercase();
        let (_, fewest, most) = find(&upper).expect(name);
        assert!(known(&upper), "{name}");
        // One argument too many is the function's own refusal, by its name.
        for written in [name.to_string(), upper.clone(), name.to_ascii_lowercase()] {
            let many = vec!["1"; most + 1].join(",");
            let r = refusal_of(&format!("1+{written}({many})"));
            assert_eq!(
                (r.class, r.at, r.function.as_deref()),
                (Class::ArgumentCount, 2, Some(upper.as_str())),
                "{written}"
            );
            assert!(fewest >= 1);
        }
        let other = other_form(name);
        assert!(!known(&other.to_ascii_uppercase()), "{other}");
        assert_eq!(refusal_of(&format!("{other}(1)")).class, Class::Function);
    }
}

#[test]
fn p3_the_newer_functions_take_the_counts_written_here() {
    // specs/0074 ruling O 1: fewest, most and step, from the P2 and P3 design
    // notes and not from the table. Every fault is gathered before the panic.
    let limits: [(&str, usize, usize, usize); 31] = [
        ("_xlfn.IFS", 2, 254, 2),
        ("_xlfn.IFNA", 2, 2, 1),
        ("_xlfn.XOR", 1, 254, 1),
        ("_xlfn.SWITCH", 3, 254, 1),
        ("_xlfn.CONCAT", 1, 254, 1),
        ("_xlfn.TEXTJOIN", 3, 254, 1),
        ("_xlfn.NUMBERVALUE", 1, 3, 1),
        ("_xlfn.UNICHAR", 1, 1, 1),
        ("_xlfn.UNICODE", 1, 1, 1),
        ("_xlfn.MAXIFS", 3, 253, 2),
        ("_xlfn.MINIFS", 3, 253, 2),
        ("_xlfn.XLOOKUP", 3, 6, 1),
        ("_xlfn.XMATCH", 2, 4, 1),
        ("_xlfn.ISFORMULA", 1, 1, 1),
        ("_xlfn.STDEV.S", 1, 254, 1),
        ("_xlfn.STDEV.P", 1, 254, 1),
        ("_xlfn.VAR.S", 1, 254, 1),
        ("_xlfn.VAR.P", 1, 254, 1),
        ("_xlfn.MODE.SNGL", 1, 254, 1),
        ("_xlfn.PERCENTILE.INC", 2, 2, 1),
        ("_xlfn.QUARTILE.INC", 2, 2, 1),
        ("_xlfn.RANK.EQ", 2, 3, 1),
        ("_xlfn.RANK.AVG", 2, 3, 1),
        ("_xlfn.COVARIANCE.P", 2, 2, 1),
        ("_xlfn.COVARIANCE.S", 2, 2, 1),
        ("_xlfn.CEILING.MATH", 1, 3, 1),
        ("_xlfn.FLOOR.MATH", 1, 3, 1),
        ("_xlfn.ISOWEEKNUM", 1, 1, 1),
        ("_xlfn.DAYS", 2, 2, 1),
        ("NETWORKDAYS.INTL", 2, 4, 1),
        ("WORKDAY.INTL", 2, 4, 1),
    ];
    assert_eq!(limits.map(|(name, ..)| name), STORED);
    assert_counts(&limits);
}

#[test]
fn p1_argument_counts_written_here() {
    // specs/0075 P1: from its design note and Microsoft's pages, and not from
    // the table.
    let limits = [
        ("SIN", 1, 1, 1),
        ("COS", 1, 1, 1),
        ("TAN", 1, 1, 1),
        ("ASIN", 1, 1, 1),
        ("ACOS", 1, 1, 1),
        ("ATAN", 1, 1, 1),
        ("ATAN2", 2, 2, 1),
        ("SINH", 1, 1, 1),
        ("COSH", 1, 1, 1),
        ("TANH", 1, 1, 1),
        ("ASINH", 1, 1, 1),
        ("ACOSH", 1, 1, 1),
        ("ATANH", 1, 1, 1),
        ("DEGREES", 1, 1, 1),
        ("RADIANS", 1, 1, 1),
        ("SQRTPI", 1, 1, 1),
        ("EVEN", 1, 1, 1),
        ("ODD", 1, 1, 1),
        ("FACT", 1, 1, 1),
        ("COMBIN", 2, 2, 1),
        ("PERMUT", 2, 2, 1),
        ("QUOTIENT", 2, 2, 1),
        ("GCD", 1, 255, 1),
        ("LCM", 1, 255, 1),
    ];
    assert_eq!(limits.len(), 24);
    assert_counts(&limits);
}

#[test]
fn p2_argument_counts_written_here() {
    // specs/0075 P2: from its design note and Microsoft's pages, and not from
    // the table.
    let limits = [
        ("AVEDEV", 1, 255, 1),
        ("DEVSQ", 1, 255, 1),
        ("GEOMEAN", 1, 255, 1),
        ("HARMEAN", 1, 255, 1),
        ("TRIMMEAN", 2, 2, 1),
        ("STDEVA", 1, 255, 1),
        ("STDEVPA", 1, 255, 1),
        ("VARA", 1, 255, 1),
        ("VARPA", 1, 255, 1),
        ("COVAR", 2, 2, 1),
        ("PEARSON", 2, 2, 1),
        ("RSQ", 2, 2, 1),
        ("STEYX", 2, 2, 1),
        ("FORECAST", 3, 3, 1),
        ("SKEW", 1, 255, 1),
        ("KURT", 1, 255, 1),
        ("PERCENTRANK", 2, 3, 1),
        ("STANDARDIZE", 3, 3, 1),
        ("FISHER", 1, 1, 1),
        ("FISHERINV", 1, 1, 1),
        ("SUMX2MY2", 2, 2, 1),
        ("SUMX2PY2", 2, 2, 1),
        ("SUMXMY2", 2, 2, 1),
    ];
    assert_eq!(limits.len(), 23);
    assert_counts(&limits);
}

/// Each function's counts, (name, fewest, most, step), against what the
/// evaluator refuses.
fn assert_counts(limits: &[(&str, usize, usize, usize)]) {
    let mut wrong = Vec::new();
    for (name, fewest, most, step) in limits.iter().copied() {
        for count in (0..=fewest + 1).chain(most - 1..=most + 2) {
            let text = format!("{name}({})", vec!["1"; count].join(","));
            // A panic is a fault at any count, one the table lets through
            // by mistake included (specs/0074 ruling R 4).
            let refused = std::panic::catch_unwind(|| {
                matches!(
                    eval_in(&mut Grid::default(), &text),
                    Err(r) if r.class == Class::ArgumentCount
                )
            });
            let fits = (fewest..=most).contains(&count) && (count - fewest).is_multiple_of(step);
            match refused {
                Ok(refused) if refused != fits => {}
                Ok(_) => wrong.push(format!("<{name}> {count}")),
                Err(_) => wrong.push(format!("<{name}> {count} panics")),
            }
        }
    }
    assert!(wrong.is_empty(), "wrong counts: {}", wrong.join(", "));
}

#[test]
fn a_second_name_gives_what_the_older_one_gives() {
    // specs/0074 ruling L 1: each of the eight over the same arguments, and
    // the same value of `Function`. A1 is 1, A2 "x", A3 TRUE, A4 empty, A5
    // #DIV/0!, A6 0.
    let several = [
        "",
        "1",
        "1,2",
        "3,1,3,1",
        "TRUE,\"3\",5",
        "\"x\",1",
        "1,",
        "A1:A4",
        "A1:A5",
        "A1,B2,A1",
        "A4",
        "1/0",
        "A1:A3+1",
    ];
    let array = [
        "A1",
        "A1:B2,0.3",
        "A1:B2,1.1",
        "A1:B2,1",
        "A1:B2,-0.5",
        "A1:B2,4.5",
        "A1:B2,5",
        "A1:B2,\"x\"",
        "A4,0.5",
        "A1:A5,0",
        "A1:B2,1/0",
        "5,0.5",
        "A1:B2+1,0",
        "A1:B2,1,1",
    ];
    let rank = [
        "1",
        "1,A1:B2",
        "2.5,A1:B2,1",
        "9,A1:B2",
        "1,A1:B2,",
        "1,A1:B2,\"x\"",
        "5,5",
        "\"1\",A1:B2",
        "1,A1:A5",
        "1/0,A1:A5",
        "1,A1:B2,0,1",
    ];
    for (newer, older, sets) in [
        ("_xlfn.STDEV.S", "STDEV", &several[..]),
        ("_xlfn.STDEV.P", "STDEVP", &several),
        ("_xlfn.VAR.S", "VAR", &several),
        ("_xlfn.VAR.P", "VARP", &several),
        ("_xlfn.MODE.SNGL", "MODE", &several),
        ("_xlfn.PERCENTILE.INC", "PERCENTILE", &array),
        ("_xlfn.QUARTILE.INC", "QUARTILE", &array),
        ("_xlfn.RANK.EQ", "RANK", &rank),
    ] {
        let of = |name: &str| find(&name.to_ascii_uppercase()).expect(name).0;
        assert_eq!(of(newer), of(older), "{newer}");
        let mut computed = 0;
        for arguments in sets {
            let read = |name: &str| {
                eval_in(&mut grid(None), &format!("{name}({arguments})"))
                    .map(|v| show(&v))
                    .map_err(|r| r.class)
            };
            assert_eq!(read(newer), read(older), "{newer}({arguments})");
            computed += u32::from(read(newer).is_ok());
        }
        assert!(computed >= 7, "{newer}: {computed}");
    }
    // By a figure of their pages' form each.
    for (text, expected) in [
        ("_xlfn.STDEV.S(2,4,6)", "2"),
        ("_xlfn.STDEV.P(1,3)", "1"),
        ("_xlfn.VAR.S(2,4,6)", "4"),
        ("_xlfn.VAR.P(1,3)", "1"),
        ("_xlfn.MODE.SNGL(3,1,3)", "3"),
        ("_xlfn.PERCENTILE.INC(5,0.5)", "5"),
        ("_xlfn.QUARTILE.INC(5,1)", "5"),
    ] {
        assert_eq!(ev(text), expected, "{text}");
    }
    // The array place of the two that have one.
    for call in ["PERCENTILE.INC(A1:B2+1,0)", "QUARTILE.INC(A1:B2+1,0)"] {
        let text = format!("_xlfn.{call}");
        let r = eval_in(&mut grid(None), &text).unwrap_err();
        assert_eq!(r.class, Class::ArrayArgument, "{text}");
    }
    // An error in a cell is the result (ruling L 7).
    for f in ["STDEV.S", "STDEV.P", "VAR.S", "VAR.P"] {
        assert_eq!(g(&format!("_xlfn.{f}(A1:A5)")), "#DIV/0!", "{f}");
    }
}

#[test]
fn true_false_and_na() {
    assert_eq!(ev("TRUE()"), "TRUE");
    assert_eq!(ev("FALSE()"), "FALSE");
    assert_eq!(ev("NA()"), NA);
    assert_eq!(ev("TRUE()+1"), "2");
}

#[test]
fn a_logical_is_read_from_numbers_booleans_empty_and_two_texts() {
    assert_eq!(ev("NOT(0)"), "TRUE");
    assert_eq!(ev("NOT(-0.5)"), "FALSE");
    assert_eq!(ev("NOT(FALSE)"), "TRUE");
    assert_eq!(ev("NOT(\"true\")"), "FALSE");
    assert_eq!(ev("NOT(\"False\")"), "TRUE");
    // Chosen: only TRUE and FALSE are read from a text.
    assert_eq!(ev("NOT(\"1\")"), V);
    assert_eq!(ev("NOT(\"yes\")"), V);
    assert_eq!(ev("NOT(#N/A)"), NA);
    assert_eq!(g("NOT(A4)"), "TRUE");
    assert_eq!(g("NOT(B1)"), "FALSE");
}

#[test]
fn not_takes_one_value_by_implicit_intersection() {
    assert_eq!(on(Some((6, 3)), "NOT(A1:A6)"), "TRUE");
    assert_eq!(on(Some((1, 3)), "NOT(A1:A6)"), "FALSE");
    assert_eq!(on(Some((9, 3)), "NOT(A1:A6)"), V);
    assert_eq!(
        eval_in(&mut grid(None), "NOT(A1:A6)").unwrap_err().class,
        Class::Area
    );
}

#[test]
fn and_over_values_written_as_arguments() {
    assert_eq!(ev("AND(TRUE,1)"), "TRUE");
    assert_eq!(ev("AND(TRUE,0)"), "FALSE");
    assert_eq!(ev("AND(\"TRUE\",TRUE)"), "TRUE");
    assert_eq!(ev("AND(\"x\",TRUE)"), V);
    assert_eq!(ev("AND(1,#N/A,#DIV/0!)"), NA);
    // An error after a FALSE is still the result.
    assert_eq!(ev("AND(FALSE,#N/A)"), NA);
    // Chosen: a missing argument is FALSE.
    assert_eq!(ev("AND(TRUE,)"), "FALSE");
}

#[test]
fn and_over_areas_skips_texts_and_empty_cells() {
    // A1 1, A2 "x", A3 TRUE, A4 empty: the text and the empty cell skipped.
    assert_eq!(g("AND(A1:A4)"), "TRUE");
    assert_eq!(g("AND(A1:A4,A6)"), "FALSE");
    // A reference to one cell is an area: its text is skipped.
    assert_eq!(g("AND(A2,TRUE)"), "TRUE");
    assert_eq!(g("AND(B1,TRUE)"), "TRUE");
    // Nothing but texts and empty cells: #VALUE!.
    assert_eq!(g("AND(A2,A4)"), V);
    assert_eq!(g("AND(A2:A2)"), V);
    // An error in an area is the result.
    assert_eq!(g("AND(A1:A6)"), "#DIV/0!");
    assert_eq!(g("AND(TRUE,A5)"), "#DIV/0!");
    // Round 2 of part 6's check (specs/0066 ruling J 6): an empty value
    // given as a value is 0, so FALSE (R3e).
    assert_eq!(g("AND(IFERROR(A4,0),TRUE)"), "FALSE");
    assert_eq!(g("AND(TRUE,IFERROR(A4,0))"), "FALSE");
    // An area needs no own cell.
    assert_eq!(g("AND(A:A)"), "#DIV/0!");
}

#[test]
fn and_reads_a_refused_cell_as_a_refusal() {
    let mut grid = Grid {
        refuse_sheet: Some("Other".into()),
        ..Grid::default()
    };
    let r = eval_in(&mut grid, "AND(TRUE,Other!A1:A2)").unwrap_err();
    assert_eq!((r.class, r.at), (Class::CellRefused, 9));
}

#[test]
fn if_takes_a_branch() {
    assert_eq!(ev("IF(TRUE,1,2)"), "1");
    assert_eq!(ev("IF(0,1,2)"), "2");
    assert_eq!(ev("IF(\"false\",1,2)"), "2");
    assert_eq!(ev("IF(\"x\",1,2)"), V);
    assert_eq!(ev("IF(#N/A,1,2)"), NA);
    // Chosen: two arguments and a false condition give FALSE; a branch
    // written empty is 0; a missing condition is FALSE.
    assert_eq!(ev("IF(FALSE,1)"), "FALSE");
    assert_eq!(ev("IF(TRUE,,1)"), "0");
    assert_eq!(ev("IF(FALSE,1,)"), "0");
    assert_eq!(ev("IF(,1,2)"), "2");
    assert_eq!(g("IF(A4,1,2)"), "2");
    // The condition is one value: an area by implicit intersection.
    assert_eq!(on(Some((3, 4)), "IF(A1:A6,\"y\",\"n\")"), "\"y\"");
    assert_eq!(on(Some((6, 4)), "IF(A1:A6,\"y\",\"n\")"), "\"n\"");
    assert_eq!(on(Some((2, 4)), "IF(A1:A6,\"y\",\"n\")"), V);
}

#[test]
fn iferror_takes_the_alternative_for_an_error() {
    assert_eq!(ev("IFERROR(1/0,5)"), "5");
    assert_eq!(ev("IFERROR(#N/A,\"a\")"), "\"a\"");
    assert_eq!(ev("IFERROR(3,5)"), "3");
    assert_eq!(ev("IFERROR(\"t\",5)"), "\"t\"");
    // Chosen: an empty cell is an empty value: 0 as the formula's value,
    // the empty text in &.
    assert_eq!(g("IFERROR(A4,5)"), "0");
    assert_eq!(g("IFERROR(A4,5)&\"z\""), "\"z\"");
    // Chosen: a missing first argument is 0; a missing alternative is 0.
    assert_eq!(ev("IFERROR(,5)"), "0");
    assert_eq!(ev("IFERROR(#N/A,)"), "0");
    // The first argument is one value: an area by implicit intersection.
    assert_eq!(on(Some((5, 3)), "IFERROR(A1:A6,7)"), "7");
    assert_eq!(on(Some((1, 3)), "IFERROR(A1:A6,7)"), "1");
    assert_eq!(on(Some((9, 3)), "IFERROR(A1:A6,7)"), "7");
    assert_eq!(
        eval_in(&mut grid(None), "IFERROR(A1:A6,7)")
            .unwrap_err()
            .class,
        Class::Area
    );
}

#[test]
fn choose_picks_by_an_index_truncated_toward_zero() {
    assert_eq!(ev("CHOOSE(1,\"a\",\"b\")"), "\"a\"");
    assert_eq!(ev("CHOOSE(2.9,\"a\",\"b\")"), "\"b\"");
    assert_eq!(ev("CHOOSE(0,\"a\",\"b\")"), V);
    assert_eq!(ev("CHOOSE(0.5,\"a\",\"b\")"), V);
    assert_eq!(ev("CHOOSE(3,\"a\",\"b\")"), V);
    assert_eq!(ev("CHOOSE(-1,\"a\",\"b\")"), V);
    assert_eq!(ev("CHOOSE(#N/A,\"a\",\"b\")"), NA);
    // Chosen: the index is read as arithmetic reads it.
    assert_eq!(ev("CHOOSE(TRUE,\"a\",\"b\")"), "\"a\"");
    assert_eq!(ev("CHOOSE(\"2\",\"a\",\"b\")"), "\"b\"");
    assert_eq!(ev("CHOOSE(\"x\",\"a\",\"b\")"), V);
    // Chosen: a value written empty is 0.
    assert_eq!(ev("CHOOSE(1,,\"b\")"), "0");
    assert_eq!(g("CHOOSE(B2,10,20,30)"), "20");
}

#[test]
fn isnumber_is_never_an_error() {
    assert_eq!(ev("ISNUMBER(1)"), "TRUE");
    assert_eq!(ev("ISNUMBER(\"1\")"), "FALSE");
    assert_eq!(ev("ISNUMBER(TRUE)"), "FALSE");
    assert_eq!(ev("ISNUMBER(#N/A)"), "FALSE");
    assert_eq!(ev("ISNUMBER(1/0)"), "FALSE");
    assert_eq!(g("ISNUMBER(A4)"), "FALSE");
    assert_eq!(g("ISNUMBER(A1)"), "TRUE");
    // Chosen: an area by implicit intersection; #VALUE! there is FALSE.
    assert_eq!(on(Some((6, 3)), "ISNUMBER(A1:A6)"), "TRUE");
    assert_eq!(on(Some((2, 3)), "ISNUMBER(A1:A6)"), "FALSE");
    assert_eq!(on(Some((9, 3)), "ISNUMBER(A1:A6)"), "FALSE");
}

#[test]
fn abs() {
    assert_eq!(ev("ABS(-2.5)"), "2.5");
    assert_eq!(ev("ABS(3)"), "3");
    assert_eq!(ev("ABS(\"-4\")"), "4");
    assert_eq!(ev("ABS(\"x\")"), V);
    assert_eq!(ev("ABS(TRUE)"), "1");
    assert_eq!(ev("ABS(#N/A)"), NA);
    assert_eq!(g("ABS(A4)"), "0");
}

#[test]
fn mod_takes_the_divisors_sign() {
    assert_eq!(ev("MOD(7,3)"), "1");
    assert_eq!(ev("MOD(-7,3)"), "2");
    assert_eq!(ev("MOD(7,-3)"), "-2");
    assert_eq!(ev("MOD(-7,-3)"), "-1");
    assert_eq!(ev("MOD(6,3)"), "0");
    assert_eq!(ev("MOD(5.5,2)"), "1.5");
    assert_eq!(ev("MOD(7,0)"), "#DIV/0!");
    assert_eq!(ev("MOD(7,)"), "#DIV/0!");
    // The first argument's error first.
    assert_eq!(ev("MOD(#N/A,0)"), NA);
    assert_eq!(ev("MOD(\"x\",#N/A)"), V);
    assert_eq!(ev("MOD(1,#N/A)"), NA);
    // Round 2 of part 6's check (specs/0066 rulings J 4 and J 7): a
    // quotient from 1E15/7 is #NUM! (F05t012, F05t013); a result that is
    // the divisor is 0 (F05t014, R2a).
    assert_eq!(ev("MOD(1E15,7)"), "#NUM!");
    assert_eq!(ev("MOD(1E15+1,7)"), "#NUM!");
    assert_eq!(ev("MOD(-1E15,7)"), "#NUM!");
    assert_eq!(ev("MOD(1E15,-7)"), "#NUM!");
    assert_eq!(ev("MOD(-1E-20,1)"), "0");
    assert_eq!(ev("MOD(1E-20,-1)"), "0");
}

#[test]
fn round_half_away_from_zero_at_fifteen_digits() {
    assert_eq!(ev("ROUND(2.5,0)"), "3");
    assert_eq!(ev("ROUND(-2.5,0)"), "-3");
    assert_eq!(ev("ROUND(2.4,0)"), "2");
    assert_eq!(ev("ROUND(1.005,2)"), "1.01");
    // Chosen: the double below 2.675 rounds as 2.675 does.
    assert_eq!(ev("ROUND(2.675,2)"), "2.68");
    assert_eq!(ev("ROUND(-2.675,2)"), "-2.68");
    assert_eq!(ev("ROUND(1234.5678,1)"), "1234.6");
    // Negative digits.
    assert_eq!(ev("ROUND(1250,-2)"), "1300");
    assert_eq!(ev("ROUND(1249,-2)"), "1200");
    assert_eq!(ev("ROUND(-1250,-2)"), "-1300");
    assert_eq!(ev("ROUND(4,-1)"), "0");
    assert_eq!(ev("ROUND(5,-1)"), "10");
    assert_eq!(ev("ROUND(9.99,-3)"), "0");
    assert_eq!(ev("ROUND(950,-3)"), "1000");
    // Digits truncated toward 0.
    assert_eq!(ev("ROUND(1.25,1.9)"), "1.3");
    assert_eq!(ev("ROUND(125,-1.9)"), "130");
    // More digits than 15 significant: unchanged.
    assert_eq!(ev("ROUND(1/3,20)"), "0.333333333333333");
    assert_eq!(ev("ROUND(1/3,1E10)"), "0.333333333333333");
    assert_eq!(ev("ROUND(123,-1E10)"), "0");
    assert_eq!(ev("ROUND(0,2)"), "0");
    assert_eq!(ev("ROUND(\"x\",2)"), V);
    assert_eq!(ev("ROUND(#N/A,#DIV/0!)"), NA);
    assert_eq!(ev("ROUND(1.5,)"), "2");
    // Specs/0063 ruling G 1: exactly 15 significant digits kept gives the
    // 15-digit decimal; 14 rounds at the 15th; 16 leaves the double.
    let raw = |text: &str| match eval_in(&mut Grid::default(), text) {
        Ok(Value::Number(n)) => n,
        other => panic!("{text:?}: {other:?}"),
    };
    let above = 0.1 + 0.2;
    assert!(above > 0.3);
    assert_eq!(raw("ROUND(0.1+0.2,14)"), 0.3);
    assert_eq!(raw("ROUND(0.1+0.2,15)"), 0.3);
    assert_eq!(raw("ROUND(0.1+0.2,16)"), above);
    assert_eq!(raw("ROUND(-(0.1+0.2),15)"), -0.3);
    assert_eq!(raw("ROUND(12345678901234.56,1)"), 12_345_678_901_234.6);
    // A rounding past the largest double is #NUM!.
    assert_eq!(ev("ROUND(1.7976931348623157E308,-308)"), "#NUM!");
}

#[test]
fn the_value_of_each_function_against_its_own_rule() {
    // Each function in the twelve evaluated once more, in one table, so a
    // change to dispatch shows here.
    let cases = [
        ("IF(1,\"a\")", "\"a\""),
        ("IFERROR(NA(),1)", "1"),
        ("AND(1,TRUE())", "TRUE"),
        ("NOT(FALSE())", "TRUE"),
        ("TRUE()", "TRUE"),
        ("FALSE()", "FALSE"),
        ("NA()", NA),
        ("ISNUMBER(ABS(-1))", "TRUE"),
        ("CHOOSE(3,1,2,MOD(9,4))", "1"),
        ("ABS(-ROUND(-1.45,1))", "1.5"),
        ("MOD(ROUND(7.6,0),3)", "2"),
        ("ROUND(MOD(-1.25,1),1)", "0.8"),
    ];
    for (text, want) in cases {
        assert_eq!(ev(text), want, "{text:?}");
    }
}

#[test]
fn or_over_values_written_as_arguments() {
    assert_eq!(ev("OR(FALSE,1)"), "TRUE");
    assert_eq!(ev("OR(FALSE,0)"), "FALSE");
    assert_eq!(ev("OR(\"true\",FALSE)"), "TRUE");
    assert_eq!(ev("OR(\"x\",TRUE)"), V);
    // The first error is the result, even after a TRUE.
    assert_eq!(ev("OR(TRUE,#N/A,#DIV/0!)"), NA);
    // A missing argument is FALSE, as AND's.
    assert_eq!(ev("OR(FALSE,)"), "FALSE");
    assert_eq!(ev("OR(TRUE,)"), "TRUE");
}

#[test]
fn or_over_areas_skips_texts_and_empty_cells() {
    // A1:A4 = 1, "x", TRUE, empty; A6 = 0.
    assert_eq!(g("OR(A1:A4)"), "TRUE");
    assert_eq!(g("OR(A6,FALSE)"), "FALSE");
    // B1 holds the text "TRUE": skipped in an area, so no logical is read.
    assert_eq!(g("OR(B1)"), V);
    assert_eq!(g("OR(A2,A4)"), V);
    assert_eq!(g("OR(A1:A6)"), "#DIV/0!");
    // An empty value a function gives is FALSE (as AND's, ruling J 6).
    assert_eq!(g("OR(IFERROR(A4,0))"), "FALSE");
}

#[test]
fn ifs_takes_the_first_true_conditions_value() {
    // specs/0074 P2. Each condition is read as IF's is.
    assert_eq!(ev("_xlfn.IFS(FALSE,1,TRUE,2,TRUE,3)"), "2");
    assert_eq!(ev("_xlfn.IFS(3,5)"), "5");
    assert_eq!(ev("_xlfn.IFS(\"TRUE\",5)"), ev("IF(\"TRUE\",5)"));
    assert_eq!(ev("_xlfn.IFS(\"a\",1,TRUE,2)"), V);
    assert_eq!(ev("_xlfn.IFS(FALSE,1)"), NA);
    assert_eq!(ev("_xlfn.IFS(,1,TRUE,2)"), "2");
    assert_eq!(ev("_xlfn.IFS(TRUE,)"), "0");
    assert_eq!(ev("_xlfn.IFS(FALSE,1,1/0,2,TRUE,3)"), "#DIV/0!");
    // What is not taken is not reached.
    assert_eq!(ev("_xlfn.IFS(FALSE,NOPE(1),TRUE,2,NOPE(1),1/0)"), "2");
    assert_eq!(refusal_of("_xlfn.IFS(NOPE(1),1)").class, Class::Function);
}

#[test]
fn switch_takes_the_first_equal_values_result() {
    assert_eq!(ev("_xlfn.SWITCH(2,1,\"a\",2,\"b\",2,\"c\")"), "\"b\"");
    // The default, or #N/A.
    assert_eq!(ev("_xlfn.SWITCH(9,1,\"a\",2,\"b\",\"d\")"), "\"d\"");
    assert_eq!(ev("_xlfn.SWITCH(9,1,\"a\",2,\"b\")"), NA);
    assert_eq!(ev("_xlfn.SWITCH(9,1,\"a\",)"), "0");
    assert_eq!(ev("_xlfn.SWITCH(1,1,,5)"), "0");
    // Equal as `=` has it: case, no wildcard, kinds, an empty value.
    assert_eq!(ev("_xlfn.SWITCH(\"ab\",\"AB\",1,2)"), "1");
    assert_eq!(ev("_xlfn.SWITCH(\"ab\",\"a*\",1,2)"), "2");
    assert_eq!(ev("_xlfn.SWITCH(1,\"1\",1,TRUE,2,3)"), "3");
    assert_eq!(ev("_xlfn.SWITCH(Z99,0,1,2)"), "1");
    assert_eq!(ev("_xlfn.SWITCH(Z99,\"\",1,2)"), "1");
    assert_eq!(ev("_xlfn.SWITCH(Z99,FALSE,1,2)"), "1");
    // An error in the expression, or in a value reached.
    assert_eq!(ev("_xlfn.SWITCH(1/0,1,2,3)"), "#DIV/0!");
    assert_eq!(ev("_xlfn.SWITCH(2,1/0,1,2,5)"), "#DIV/0!");
    assert_eq!(ev("_xlfn.SWITCH(2,2,5,1/0,1)"), "5");
    // What is not taken is not reached.
    assert_eq!(ev("_xlfn.SWITCH(2,1,NOPE(1),2,5,NOPE(1),6,NOPE(1))"), "5");
    assert_eq!(
        refusal_of("_xlfn.SWITCH(2,NOPE(1),1)").class,
        Class::Function
    );
}

#[test]
fn p2_switch_compares_its_values_exactly() {
    // specs/0074 ruling K 2, P2's: 0.1+0.2 is not 0.3.
    assert_eq!(ev("_xlfn.SWITCH(0.3,0.1+0.2,5,6)"), "6");
}

#[test]
fn ifna_catches_na_alone() {
    assert_eq!(ev("_xlfn.IFNA(NA(),5)"), "5");
    assert_eq!(ev("_xlfn.IFNA(1/0,5)"), "#DIV/0!");
    assert_eq!(ev("IFERROR(1/0,5)"), "5");
    assert_eq!(ev("_xlfn.IFNA(3,NOPE(1))"), "3");
    assert_eq!(ev("_xlfn.IFNA(NA(),)"), "0");
    assert_eq!(ev("_xlfn.IFNA(,5)"), "0");
    assert_eq!(ev("_xlfn.IFNA(Z99,5)&\"x\""), ev("IFERROR(Z99,5)&\"x\""));
    assert_eq!(
        refusal_of("_xlfn.IFNA(NA(),NOPE(1))").class,
        Class::Function
    );
}

#[test]
fn xor_is_true_for_an_odd_number_of_trues() {
    assert_eq!(ev("_xlfn.XOR(TRUE)"), "TRUE");
    assert_eq!(ev("_xlfn.XOR(TRUE,1)"), "FALSE");
    assert_eq!(ev("_xlfn.XOR(TRUE,TRUE,FALSE,3)"), "TRUE");
    assert_eq!(ev("_xlfn.XOR(FALSE,0)"), "FALSE");
    // Read as AND reads them.
    for arguments in ["\"TRUE\"", "\"x\"", "Z99", "TRUE,1/0", "TRUE,Z99", ",TRUE"] {
        let (xor, and) = (
            ev(&format!("_xlfn.XOR({arguments})")),
            ev(&format!("AND({arguments})")),
        );
        if arguments == ",TRUE" {
            assert_eq!((xor.as_str(), and.as_str()), ("TRUE", "FALSE"));
        } else {
            assert_eq!(xor, and, "{arguments}");
        }
    }
}

#[test]
fn the_newer_lazy_functions_argument_counts() {
    for text in [
        "_xlfn.IFS(TRUE)",
        "_xlfn.IFS(TRUE,1,TRUE)",
        "_xlfn.IFNA(1)",
        "_xlfn.IFNA(1,2,3)",
        "_xlfn.XOR()",
        "_xlfn.SWITCH(1,2)",
        "_xlfn.NUMBERVALUE()",
        "_xlfn.NUMBERVALUE(1,2,3,4)",
        "_xlfn.UNICHAR()",
        "_xlfn.UNICODE(1,2)",
        "_xlfn.ISFORMULA()",
        "_xlfn.MAXIFS(A1,A1)",
        "_xlfn.MAXIFS(A1,A1,1,A1)",
        "_xlfn.MINIFS(A1,A1,1,A1)",
    ] {
        assert_eq!(refusal_of(text).class, Class::ArgumentCount, "{text}");
    }
    // The most arguments: 254 for IFS and SWITCH.
    let many = |n: usize| vec!["0"; n].join(",");
    assert_eq!(ev(&format!("_xlfn.IFS({})", many(254))), NA);
    assert_eq!(ev(&format!("_xlfn.SWITCH(1,{})", many(253))), "0");
    assert_eq!(
        refusal_of(&format!("_xlfn.IFS({})", many(256))).class,
        Class::ArgumentCount
    );
}
