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
    // specs/0074 P2's fourteen newer ones.
    assert_eq!(FUNCTIONS.len(), 155);
    for (name, f, fewest, most) in FUNCTIONS {
        assert_eq!(find(name), Some((f, fewest, most)));
        assert!(fewest <= most);
    }
    assert_eq!(find("BAHTTEXT"), None);
    assert_eq!(ev("true()"), "TRUE");
    assert_eq!(ev("Abs(-2)"), "2");
}

/// The other form of a name of [`NEWER`]: without the prefix, or with it
/// for the two stored without one.
fn other_form(stored: &str) -> String {
    match stored.strip_prefix("_XLFN.") {
        Some(name) => name.to_string(),
        None => format!("_XLFN.{stored}"),
    }
}

#[test]
fn the_newer_names_are_the_ones_the_design_note_gives() {
    // specs/0074 ruling D 3: written out as a file stores them, from the
    // note's table (its section 1), not taken from `NEWER`.
    // P2 computes the first fourteen; the other seventeen are refused.
    let computed = [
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
    ];
    let stored = [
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
    for name in computed.map(str::to_ascii_uppercase) {
        assert!(find(&name).is_some(), "{name}");
        assert!(!NEWER.contains(&name.as_str()), "{name}");
        assert!(known(&name));
        let other = other_form(&name);
        assert!(!known(&other), "{other}");
        assert_eq!(refusal_of(&format!("{other}(1)")).class, Class::Function);
    }
    assert_eq!(NEWER.to_vec(), stored.map(str::to_ascii_uppercase));
}

#[test]
fn a_newer_function_is_recognised_by_its_stored_name_and_refused() {
    // specs/0074 ruling A: those P2 left, fifteen with
    // the prefix and two without.
    assert_eq!(NEWER.len(), 17);
    let bare: Vec<_> = NEWER.iter().filter(|n| !n.starts_with('_')).collect();
    assert_eq!(bare, [&"NETWORKDAYS.INTL", &"WORKDAY.INTL"]);
    let mut once = NEWER.to_vec();
    once.sort_unstable();
    once.dedup();
    assert_eq!(once.len(), 17);
    for name in NEWER {
        assert_eq!(find(name), None, "{name}: in one table alone");
        // Upper, lower and Excel's own case; refused before its arguments
        // are counted or read.
        let mixed = name.replace("_XLFN.", "_xlfn.");
        for written in [name.to_string(), name.to_ascii_lowercase(), mixed] {
            for arguments in ["", "1", "1/0,NOPE(1),3"] {
                let r = refusal_of(&format!("1+{written}({arguments})"));
                assert_eq!(
                    (r.class, r.at, r.function.as_deref()),
                    (Class::NotYetComputed, 2, Some(name)),
                    "{written}({arguments})"
                );
            }
        }
        let other = other_form(name);
        assert!(!known(&other), "{other}");
        assert_eq!(refusal_of(&format!("{other}(1)")).class, Class::Function);
    }
    // The branch IF does not take is not reached.
    assert_eq!(ev("IF(TRUE,1,_xlfn.DAYS(2,1))"), "1");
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
