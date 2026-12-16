//! Tests of defined names (`specs/0065` ruling D 3). No corpus is read.

use crate::eval::tests::{Grid, eval_in, show};
use crate::eval::{Class, Table};
use crate::value::Value;

fn ev(grid: &mut Grid, text: &str) -> String {
    show(&eval_in(grid, text).unwrap_or_else(|r| panic!("{text:?}: {r:?}")))
}

fn class(grid: &mut Grid, text: &str) -> Class {
    match eval_in(grid, text) {
        Ok(v) => panic!("{text:?} evaluated to {}", show(&v)),
        Err(r) => r.class,
    }
}

/// Data!A1:A3 hold 1, 2, 3; Data!B1:B3 hold 10, 20, 30.
fn data() -> Grid {
    let mut g = Grid::default();
    for row in 1..=3 {
        g = g.with("Data", row, 1, Value::Number(f64::from(row))).with(
            "Data",
            row,
            2,
            Value::Number(f64::from(row * 10)),
        );
    }
    g
}

#[test]
fn a_name_whose_text_is_a_reference_is_read_as_one() {
    let mut g = data().name("", "Amounts", "Data!$A$1:$A$3").at(2, 5);
    assert_eq!(ev(&mut g, "SUM(Amounts)"), "6");
    assert_eq!(ev(&mut g, "ROWS(Amounts)"), "3");
    assert_eq!(ev(&mut g, "INDEX(Amounts,3)"), "3");
    assert_eq!(ev(&mut g, "SUM(Data!$B$1:Amounts)"), "66");
    // The own sheet unnamed beside a name, whose text names its sheet:
    // refused, as the evaluator does not know its own sheet's name
    // (specs/0065 ruling H 1).
    assert_eq!(class(&mut g, "SUM($B$1:Amounts)"), Class::RangeOperator);
    assert_eq!(class(&mut g, "SUM(Amounts:$B$1)"), Class::RangeOperator);
    // Implicit intersection on the calling cell's row.
    assert_eq!(ev(&mut g, "Amounts*10"), "20");
    let mut g = data().name("", "One", "Data!$B$2");
    assert_eq!(ev(&mut g, "One+1"), "21");
}

#[test]
fn a_name_whose_text_is_a_value_or_a_formula() {
    let mut g = data()
        .name("", "Rate", "0.5")
        .name("", "Twice", "Rate*2")
        .name("", "Gone", "#REF!")
        .name("", "Label", "\"a\"&\"b\"")
        .name("", "Total", "SUM(Data!$A$1:$A$3)");
    assert_eq!(ev(&mut g, "Twice*10"), "10");
    assert_eq!(ev(&mut g, "Gone"), "#REF!");
    assert_eq!(ev(&mut g, "Label"), "\"ab\"");
    assert_eq!(ev(&mut g, "Total+rate"), "6.5");
}

#[test]
fn a_name_is_asked_with_its_qualifiers_sheet_and_once() {
    let mut g = data()
        .name("Data", "Local", "Data!$A$2")
        .name("", "Rate", "2");
    assert_eq!(ev(&mut g, "Data!Local+Rate+Rate"), "6");
    // Each asked once, in no stated order.
    g.names_asked.sort();
    assert_eq!(
        g.names_asked,
        vec![
            (String::new(), "Rate".to_string()),
            ("Data".to_string(), "Local".to_string()),
        ]
    );
}

#[test]
fn a_name_the_caller_does_not_give_is_name_error() {
    let mut g = Grid::default();
    assert_eq!(ev(&mut g, "Nowhere"), "#NAME?");
    assert_eq!(ev(&mut g, "ISNUMBER(Nowhere)"), "FALSE");
}

#[test]
fn a_relative_reference_in_a_name_is_read_from_a1_at_the_calling_cell() {
    // Used at row 3, column 2: one column right and two rows down.
    let mut g = data().name("", "Here", "Data!A1").at(3, 2);
    assert_eq!(ev(&mut g, "Here"), "30");
    // Mixed: the column held.
    let mut g = data().name("", "Left", "Data!$A1").at(2, 9);
    assert_eq!(ev(&mut g, "Left"), "2");
    // Wrapping at the grid's edge: the last row moves to row 2, the last
    // column to column A.
    let mut g = data().name("", "Up", "Data!A1048576").at(3, 1);
    assert_eq!(ev(&mut g, "Up"), "2");
    let mut g = data().name("", "Back", "Data!XFD1").at(1, 2);
    assert_eq!(ev(&mut g, "Back"), "1");
    // An area's corners both move.
    let mut g = data().name("", "Pair", "Data!A1:B1").at(2, 1);
    assert_eq!(ev(&mut g, "SUM(Pair)"), "22");
    // The calling cell not known: refused.
    let mut g = data().name("", "Here", "Data!A1");
    assert_eq!(class(&mut g, "Here"), Class::Name);
    // An absolute reference needs no calling cell.
    let mut g = data().name("", "Fixed", "Data!$A$1");
    assert_eq!(ev(&mut g, "Fixed"), "1");
}

#[test]
fn what_a_name_refuses_and_where() {
    // A reference with no sheet.
    let mut g = data().name("", "NoSheet", "$A$1").at(1, 1);
    assert_eq!(class(&mut g, "NoSheet"), Class::Name);
    // A text the parser refuses, found when reached: at the name's token.
    let mut g = Grid::default();
    let r = eval_in(&mut g, "1+Bad").unwrap_err();
    assert_eq!((r.class, r.at), (Class::Name, 2));
    assert_eq!(ev(&mut g, "IF(TRUE,1,Bad)"), "1");
    // A refusal inside a name's text is placed at the name's token.
    let mut g = Grid::default().name("", "Call", "1+NOPE(1)");
    let r = eval_in(&mut g, "10+Call").unwrap_err();
    assert_eq!((r.class, r.at), (Class::Function, 3));
    assert_eq!(r.function.as_deref(), Some("NOPE"));
    let mut g = Grid::default().name("", "Arr", "{1,2}");
    let r = eval_in(&mut g, "1+Arr").unwrap_err();
    assert_eq!((r.class, r.at), (Class::Array, 2));
}

/// A chain of names `Nest_1` to `Nest_<n>`, each naming the next, the last
/// `1`.
fn chain(n: usize) -> Grid {
    let mut g = Grid::default();
    for i in 1..n {
        g = g.name("", &format!("Nest_{i}"), &format!("Nest_{}+0", i + 1));
    }
    g.name("", &format!("Nest_{n}"), "1")
}

#[test]
fn names_nest_to_16_deep() {
    assert_eq!(super::MAX_DEPTH, 16);
    assert_eq!(ev(&mut chain(16), "Nest_1"), "1");
    assert_eq!(class(&mut chain(17), "Nest_1"), Class::Name);
    // The 17th from the end is refused; one nearer it is not.
    assert_eq!(ev(&mut chain(17), "Nest_2"), "1");
}

#[test]
fn a_name_that_reaches_itself_is_refused() {
    let mut g = Grid::default()
        .name("", "Loop", "Loop+1")
        .name("", "A", "B*2")
        .name("", "B", "A*2")
        .name("", "Safe", "IF(TRUE,1,Loop)");
    assert_eq!(class(&mut g, "Loop"), Class::Name);
    assert_eq!(class(&mut g, "A"), Class::Name);
    assert_eq!(class(&mut g, "B"), Class::Name);
    // A name that names one that reaches itself is refused only when that
    // one is reached.
    assert_eq!(ev(&mut g, "Safe"), "1");
}

#[test]
fn a_tables_name_alone_gives_its_data() {
    let mut g = Grid::default()
        .with("", 2, 1, Value::Number(5.0))
        .with("", 3, 1, Value::Number(7.0))
        .table(
            "Sales",
            Table::new(
                None,
                (1, 1),
                (4, 2),
                true,
                true,
                vec!["Qty".to_string(), "Price".to_string()],
            ),
        );
    assert_eq!(ev(&mut g, "SUM(Sales)"), "12");
    assert_eq!(ev(&mut g, "ROWS(Sales)"), "2");
    // A name the caller gives comes first; with neither, #NAME?.
    assert_eq!(ev(&mut g, "Other"), "#NAME?");
}

/// Names `Fan_1` to `Fan_<n>`, each the sum of the next twice, the last
/// `1`: `Fan_1` enters 2^n - 1 texts and gives 2^(n-1).
fn fan(n: usize) -> Grid {
    let mut g = Grid::default();
    for i in 1..n {
        g = g.name("", &format!("Fan_{i}"), &format!("Fan_{0}+Fan_{0}", i + 1));
    }
    g.name("", &format!("Fan_{n}"), "1")
}

#[test]
fn the_name_texts_entered_are_bounded() {
    assert_eq!(super::MAX_READS, 4096);
    // 4095 texts entered: within the limit.
    assert_eq!(ev(&mut fan(12), "Fan_1"), "2048");
    // 8191 texts: refused at the name's token.
    let r = eval_in(&mut fan(13), "1+Fan_1").unwrap_err();
    assert_eq!((r.class, r.at), (Class::Name, 2));
    // 16 deep, 65535 texts: refused once MAX_READS are entered, each of
    // the 16 names asked of the caller once. The counts alone bound the
    // work: no clock is read (planning's rulings J 1 and K 4).
    let mut g = fan(16);
    assert_eq!(class(&mut g, "Fan_1"), Class::Name);
    let mut distinct = g.names_asked.clone();
    distinct.sort();
    distinct.dedup();
    assert_eq!((g.names_asked.len(), distinct.len()), (16, 16));
}

#[test]
fn resolving_is_not_quadratic_in_the_names() {
    // specs/0065 ruling H 3: past MAX_NAMES names, each naming the next 32,
    // the names are found by a map and asked once each.
    let count = super::MAX_NAMES + 904;
    let mut g = Grid::default();
    for i in 1..=count {
        let text = (i + 1..=(i + 32).min(count))
            .map(|j| format!("W_{j}"))
            .collect::<Vec<_>>()
            .join("+");
        let text = if text.is_empty() {
            "1".to_string()
        } else {
            text
        };
        g = g.name("", &format!("W_{i}"), &text);
    }
    let formula = crate::parser::parse("W_1").expect("parse");
    let names = super::Names::resolve(&formula, &mut g);
    // Each name reached is held once; MAX_NAMES are asked of the caller,
    // each once, and the rest refused without being asked. The counts
    // alone bound the work: no clock is read (planning's ruling J 1).
    assert_eq!(g.names_asked.len(), super::MAX_NAMES);
    let mut distinct = g.names_asked.clone();
    distinct.sort();
    distinct.dedup();
    assert_eq!(distinct.len(), super::MAX_NAMES);
    let states: Vec<_> = (1..=count)
        .filter_map(|i| names.get(None, &format!("w_{i}")))
        .collect();
    let refused = states
        .iter()
        .filter(|s| matches!(s, super::State::Refused))
        .count();
    assert!(states.len() > super::MAX_NAMES);
    assert!(refused >= states.len() - super::MAX_NAMES);
    // Evaluated, the formula asks each name once more at most.
    g.names_asked.clear();
    assert_eq!(class(&mut g, "W_1"), Class::Name);
    assert!(g.names_asked.len() <= super::MAX_NAMES);
}

#[test]
fn a_calling_cell_at_row_or_column_0_refuses_a_relative_name() {
    for (row, column) in [(0, 2), (2, 0), (0, 0)] {
        let mut g = data().name("", "Here", "Data!A1").at(row, column);
        assert_eq!(class(&mut g, "Here"), Class::Name, "{row} {column}");
    }
    // An absolute one is still read.
    let mut g = data().name("", "Fixed", "Data!$A$1").at(0, 0);
    assert_eq!(ev(&mut g, "Fixed"), "1");
}

#[test]
fn every_name_on_a_cycle_is_refused_however_the_cycle_is_met() {
    // A names B and C, B and C name D, D names A: each is on a cycle.
    let mut g = Grid::default()
        .name("", "Cy_A", "Cy_B+Cy_C")
        .name("", "Cy_B", "Cy_D")
        .name("", "Cy_C", "Cy_D")
        .name("", "Cy_D", "Cy_A")
        .name("", "Cy_E", "Cy_C*0+1")
        .name("", "Cy_F", "2");
    // From Cy_A alone, a depth-first walk meets the cycle at one back edge
    // and one of Cy_B and Cy_C by a cross edge. The names inside names'
    // texts are the workbook's entries (specs/0066 ruling J 11); the
    // formula's own Cy_A heads a chain into the cycle and is refused when
    // the cycle is reached.
    let formula = crate::parser::parse("Cy_A").expect("parse");
    let names = super::Names::resolve(&formula, &mut g);
    for n in ["Cy_B", "Cy_C", "Cy_D"] {
        assert!(
            matches!(names.get(None, n), Some(super::State::Refused)),
            "{n}"
        );
    }
    assert_eq!(class(&mut g, "Cy_A"), Class::Name);
    let formula = crate::parser::parse("Cy_A+Cy_E+Cy_F").expect("parse");
    let names = super::Names::resolve(&formula, &mut g);
    for n in ["Cy_B", "Cy_C", "Cy_D"] {
        assert!(
            matches!(names.get(None, n), Some(super::State::Refused)),
            "{n}"
        );
    }
    // Cy_E names a name on the cycle but is not on it: it is refused only
    // when that name is reached.
    for n in ["Cy_E", "Cy_F"] {
        assert!(
            matches!(names.get(None, n), Some(super::State::Body { .. })),
            "{n}"
        );
    }
    assert_eq!(class(&mut g, "Cy_C"), Class::Name);
    assert_eq!(class(&mut g, "Cy_E"), Class::Name);
    assert_eq!(ev(&mut g, "Cy_F"), "2");
}

#[test]
fn a_name_in_an_array_place_is_admitted_by_its_text() {
    let mut g = data()
        .name("", "Amounts", "Data!$A$1:$A$3")
        .name("", "Alias", "Amounts")
        .name("", "Doubled", "Data!$A$1:$A$3*2")
        .name("", "Via", "Doubled")
        .name("", "Rate", "0.5")
        .name("", "Twice", "Rate*2")
        .at(2, 5);
    // A range name, and a name over a range name, pass.
    assert_eq!(ev(&mut g, "SUMPRODUCT(Amounts)"), "6");
    assert_eq!(ev(&mut g, "MATCH(3,Amounts,0)"), "3");
    assert_eq!(ev(&mut g, "SUMPRODUCT(Alias,Data!$B$1:$B$3)"), "140");
    // A constant name, and a name over a constant formula, pass.
    assert_eq!(ev(&mut g, "SUMPRODUCT(Rate)"), "0.5");
    assert_eq!(ev(&mut g, "SUMPRODUCT(Twice)"), "1");
    assert_eq!(ev(&mut g, "SUMPRODUCT(-Twice)"), "-1");
    // A name the caller does not give passes and gives #NAME?.
    assert_eq!(ev(&mut g, "SUMPRODUCT(Nowhere)"), "#NAME?");
    // A formula name over a range, and a name over one, are refused where
    // Excel reads an array; outside an array place the name's area is
    // reduced inside its text, and refused (specs/0066 ruling G 5).
    for text in [
        "SUMPRODUCT(Doubled)",
        "MATCH(4,Doubled,0)",
        "SUMPRODUCT(Via)",
        "INDEX(Doubled,2)",
        "SUMPRODUCT(-Amounts)",
    ] {
        let r = eval_in(&mut g, text).unwrap_err();
        assert_eq!(r.class, Class::ArrayArgument, "{text}");
    }
    assert_eq!(class(&mut g, "Doubled+0"), Class::NameArea);
    // A name whose whole text is a reference takes one cell by implicit
    // intersection outside its text (rule 20).
    assert_eq!(ev(&mut g, "Amounts+0"), "2");
    assert_eq!(ev(&mut g, "Alias+0"), "2");
}

/// specs/0066 ruling G 5 (R72 of part 6's first round): inside a name's
/// text an area of more than one cell that an operator or a function's
/// one-value place would reduce is refused as name_area; Excel gave the
/// top-left value of the array, and emend gave the calling row's.
#[test]
fn an_area_reduced_inside_a_names_text_is_refused() {
    let mut g = Grid::default()
        .with("Sheet1", 1, 5, Value::Number(1.0))
        .with("Sheet1", 2, 5, Value::Number(2.0))
        .with("Sheet1", 3, 5, Value::Number(3.0))
        .name("", "Dbl", "Sheet1!$E$1:$E$3*2")
        .name("", "Whole", "Sheet1!$E$1:$E$3")
        .name("", "Over", "Whole*2")
        .name("", "Neg", "-Sheet1!$E$1:$E$3")
        .name("", "Cond", "IF(Sheet1!$E$1:$E$3>1,1,0)")
        .name("", "Abs", "ABS(Sheet1!$E$1:$E$3)")
        .name("", "Total", "SUM(Sheet1!$E$1:$E$3)*2")
        .name("", "Second", "INDEX(Sheet1!$E$1:$E$3,2)*2")
        .name("", "Cell", "Sheet1!$E$2*2")
        .at(2, 6);
    for text in ["Dbl", "Over", "Neg", "Cond", "Abs", "Dbl+1", "SUM(Dbl)"] {
        assert_eq!(class(&mut g, text), Class::NameArea, "{text}");
    }
    // Whole readings, one cell, and a whole-reference name are read.
    assert_eq!(ev(&mut g, "Total"), "12");
    assert_eq!(ev(&mut g, "Second"), "4");
    assert_eq!(ev(&mut g, "Cell"), "4");
    assert_eq!(ev(&mut g, "Whole"), "2");
    assert_eq!(ev(&mut g, "Whole*2"), "4");
    assert_eq!(ev(&mut g, "SUM(Whole)"), "6");
    // From a row outside the area's rows, as round 2's probe from F5.
    let mut g = g.at(5, 6);
    assert_eq!(ev(&mut g, "Whole"), "#VALUE!");
    assert_eq!(class(&mut g, "Dbl"), Class::NameArea);
}

/// specs/0066 ruling G 4: a name with no qualifier inside a name's text is
/// looked up in the scope of the name that holds it. Round 1 of part 6's
/// check (R71): `Y` a workbook name, `X*10`; `X` a name of Sheet1 (1) and
/// of Sheet2 (2), none of the workbook; `=Y` on each sheet is `#NAME?`.
#[test]
fn a_name_inside_a_workbook_names_text_is_a_workbook_name() {
    let mut g = Grid::default()
        .name("", "Y", "X*10")
        .name("Sheet1", "X", "1")
        .name("Sheet2", "X", "2");
    assert_eq!(ev(&mut g, "Sheet1!Y"), "#NAME?");
    assert_eq!(ev(&mut g, "Sheet2!Y"), "#NAME?");
    // From a cell on each sheet, as R71a and R71b.
    let mut on1 = g.clone_names().on("Sheet1");
    assert_eq!(ev(&mut on1, "Y"), "#NAME?");
    let mut on2 = g.clone_names().on("Sheet2");
    assert_eq!(ev(&mut on2, "Y"), "#NAME?");
    // The sheet's own X is still read where the formula names it.
    assert_eq!(ev(&mut on1, "X*10"), "10");
    assert_eq!(ev(&mut on2, "X*10"), "20");
    // A workbook name inside a workbook name's text.
    let mut g = Grid::default()
        .name("", "Rate", "0.5")
        .name("", "Twice", "Rate*2")
        .name("Sheet1", "Rate", "7");
    assert_eq!(ev(&mut g, "Twice"), "1");
    assert_eq!(ev(&mut g, "Sheet1!Twice"), "1");
}

/// The sheet half of ruling G 4, as round 2 read it (`specs/0066` ruling
/// J 11, R71c and R71d): inside a sheet's name's text a name with no
/// qualifier is looked up among the workbook's names alone, as inside a
/// workbook name's.
#[test]
fn a_name_inside_a_sheets_names_text_is_read_among_the_workbooks() {
    let g = Grid::default()
        .name("Sheet1", "Z", "X*10")
        .name("Sheet1", "X", "1")
        .name("Sheet2", "X", "2");
    let mut on1 = g.clone_names().on("Sheet1");
    assert_eq!(ev(&mut on1, "Z"), "#NAME?");
    let mut on2 = g.clone_names().on("Sheet2");
    assert_eq!(ev(&mut on2, "Sheet1!Z"), "#NAME?");
    // With a workbook X, that one is read.
    let g = g.name("", "X", "3");
    let mut on1 = g.clone_names().on("Sheet1");
    assert_eq!(ev(&mut on1, "Z"), "30");
    let mut on2 = g.clone_names().on("Sheet2");
    assert_eq!(ev(&mut on2, "Sheet1!Z"), "30");
}
