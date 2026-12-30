//! Tests of the evaluator (`specs/0062`, "Values and operators (P2)", and
//! ruling G): one per operator and operand-kind pair, each coercion rule,
//! each error rule and each refusal class; and (`specs/0063`, "Areas and
//! calls (P2)") areas, implicit intersection, the range operator and calls.
//! The functions' own tests are in `functions/tests.rs`. No corpus is read.

use std::collections::HashMap;

use super::*;
use crate::parser::{MAX_DEPTH, parse};
use crate::value::general;

/// Cells by (sheet name, row, column); the formula's own sheet is "".
#[derive(Default)]
pub(crate) struct Grid {
    pub(crate) cells: HashMap<(String, u32, u32), Value>,
    pub(crate) asked: Vec<Cell>,
    pub(crate) refuse_sheet: Option<String>,
    pub(crate) own: Option<(u32, u32)>,
    /// When set, the grid does not give the cells in use (the default of
    /// `Cells::used`).
    pub(crate) unbounded: bool,
    /// The cells (sheet name, row, column) said to hold a `SUBTOTAL`.
    pub(crate) subtotals: Vec<(String, u32, u32)>,
    /// The cells (sheet name, row, column) said to hold a formula, when the
    /// grid says.
    pub(crate) formulas: Option<Vec<(String, u32, u32)>>,
    /// The names of the sheets the workbook holds, when the grid says.
    pub(crate) sheets: Option<Vec<String>>,
    /// The rows (sheet name, row) not shown, with their state.
    pub(crate) rows: Vec<(String, u32, RowState)>,
    /// The date system given; `None` leaves the default.
    pub(crate) epoch: Option<Epoch>,
    /// Today's serial, when given.
    pub(crate) today: Option<f64>,
    pub(crate) now: Option<f64>,
    /// Defined names by (sheet name, "" for the workbook's; name in upper
    /// case) to their text. Besides these, the name `Bad` always gives
    /// `1+`, a text the parser refuses.
    pub(crate) names: HashMap<(String, String), String>,
    /// Tables by name in upper case; the one under "" is the table that
    /// holds the calling cell.
    pub(crate) tables: HashMap<String, Table>,
    /// Every name asked, as (sheet name or "", the name as written).
    pub(crate) names_asked: Vec<(String, String)>,
    /// The name of the calling cell's sheet, for the names it holds; ""
    /// (the default) reads the workbook's names alone.
    pub(crate) own_sheet: String,
}

impl Grid {
    pub(crate) fn with(mut self, sheet: &str, row: u32, column: u32, v: Value) -> Grid {
        self.cells.insert((sheet.to_string(), row, column), v);
        self
    }

    /// A grid with this one's names alone.
    pub(crate) fn clone_names(&self) -> Grid {
        Grid {
            names: self.names.clone(),
            ..Grid::default()
        }
    }

    /// The calling cell's sheet, by its name, for the names it holds.
    pub(crate) fn on(mut self, sheet: &str) -> Grid {
        self.own_sheet = sheet.to_string();
        self
    }

    pub(crate) fn at(mut self, row: u32, column: u32) -> Grid {
        self.own = Some((row, column));
        self
    }

    /// A defined name of a sheet ("" for the workbook's).
    pub(crate) fn name(mut self, sheet: &str, name: &str, text: &str) -> Grid {
        self.names
            .insert((sheet.to_string(), name.to_uppercase()), text.to_string());
        self
    }

    /// A table, by its name ("" for the one that holds the calling cell).
    pub(crate) fn table(mut self, name: &str, table: Table) -> Grid {
        self.tables.insert(name.to_uppercase(), table);
        self
    }
}

impl Cells for Grid {
    fn own_cell(&self) -> Option<(u32, u32)> {
        self.own
    }

    fn used(&mut self, sheet: Option<&Sheet>) -> Option<(u32, u32)> {
        if self.unbounded {
            return None;
        }
        let name = sheet.map_or(String::new(), |s| s.name.clone());
        if self.refuse_sheet.as_ref() == Some(&name) {
            return None;
        }
        Some(
            self.cells
                .keys()
                .filter(|(s, ..)| *s == name)
                .fold((0, 0), |(r, c), (_, row, column)| {
                    (r.max(*row), c.max(*column))
                }),
        )
    }

    fn holds_subtotal(&mut self, cell: &Cell) -> bool {
        let sheet = cell
            .sheet
            .as_ref()
            .map_or(String::new(), |s| s.name.clone());
        self.subtotals.contains(&(sheet, cell.row, cell.column))
    }

    fn holds_formula(&mut self, cell: &Cell) -> Option<bool> {
        let sheet = cell
            .sheet
            .as_ref()
            .map_or(String::new(), |s| s.name.clone());
        let holding = self.formulas.as_ref()?;
        Some(holding.contains(&(sheet, cell.row, cell.column)))
    }

    fn holds_sheet(&mut self, sheet: &Sheet) -> Option<bool> {
        assert!(sheet.workbook.is_none() && sheet.sheets == Sheets::One);
        let held = self.sheets.as_ref()?;
        Some(held.iter().any(|s| s.eq_ignore_ascii_case(&sheet.name)))
    }

    fn date_system(&self) -> Epoch {
        self.epoch.unwrap_or(Epoch::Y1900)
    }

    fn today(&self) -> Option<f64> {
        self.today
    }

    fn now(&self) -> Option<f64> {
        self.now
    }

    fn name(&mut self, sheet: Option<&Sheet>, name: &str) -> Option<String> {
        let sheet = sheet.map_or(self.own_sheet.clone(), |s| s.name.clone());
        self.names_asked.push((sheet.clone(), name.to_string()));
        if name.eq_ignore_ascii_case("Bad") {
            return Some("1+".to_string());
        }
        let upper = name.to_uppercase();
        self.names
            .get(&(sheet, upper.clone()))
            .or_else(|| self.names.get(&(String::new(), upper)))
            .cloned()
    }

    fn workbook_name(&mut self, name: &str) -> Option<String> {
        self.names_asked
            .push(("(workbook)".to_string(), name.to_string()));
        self.names
            .get(&(String::new(), name.to_uppercase()))
            .cloned()
    }

    fn table(&mut self, name: Option<&str>) -> Option<Table> {
        self.tables
            .get(&name.map_or(String::new(), str::to_uppercase))
            .cloned()
    }

    fn row_state(&mut self, sheet: Option<&Sheet>, row: u32) -> RowState {
        let name = sheet.map_or(String::new(), |s| s.name.clone());
        self.rows
            .iter()
            .find(|(s, r, _)| *s == name && *r == row)
            .map_or(RowState::Shown, |(.., state)| *state)
    }

    fn value(&mut self, cell: &Cell) -> Option<Value> {
        self.asked.push(cell.clone());
        let sheet = cell
            .sheet
            .as_ref()
            .map_or(String::new(), |s| s.name.clone());
        if self.refuse_sheet.as_ref() == Some(&sheet) {
            return None;
        }
        Some(
            self.cells
                .get(&(sheet, cell.row, cell.column))
                .cloned()
                .unwrap_or(Value::Empty),
        )
    }
}

pub(crate) fn show(v: &Value) -> String {
    match v {
        Value::Number(n) => general(*n),
        Value::Text(t) => format!("{t:?}"),
        Value::Boolean(b) => if *b { "TRUE" } else { "FALSE" }.to_string(),
        Value::Error(e) => e.text().to_string(),
        Value::Empty => "empty".to_string(),
    }
}

pub(crate) fn eval_in(grid: &mut Grid, text: &str) -> Result<Value, Refusal> {
    let f = parse(text).unwrap_or_else(|r| panic!("{text:?} refused by the parser: {r:?}"));
    evaluate(&f, grid)
}

pub(crate) fn ev(text: &str) -> String {
    show(&eval_in(&mut Grid::default(), text).unwrap_or_else(|r| panic!("{text:?}: {r:?}")))
}

pub(crate) fn refused(text: &str) -> Refusal {
    match eval_in(&mut Grid::default(), text) {
        Ok(v) => panic!("{text:?} evaluated to {}", show(&v)),
        Err(r) => r,
    }
}

/// The operand kinds: A1 on the left, B1 on the right. The error kind is
/// `#N/A` on the left and `#REF!` on the right, so the order shows.
const KINDS: [&str; 6] = [
    "number",
    "numeric_text",
    "other_text",
    "boolean",
    "empty",
    "error",
];

fn kind_value(kind: &str, left: bool) -> Value {
    match kind {
        "number" => Value::Number(6.0),
        "numeric_text" => Value::Text("3".into()),
        "other_text" => Value::Text("x".into()),
        "boolean" => Value::Boolean(true),
        "empty" => Value::Empty,
        _ => Value::Error(if left {
            ErrorValue::NA
        } else {
            ErrorValue::Ref
        }),
    }
}

/// Every pair of kinds through one operator, against a 6 by 6 table of
/// expected results, rows the left kind and columns the right.
fn table(op: &str, expected: [[&str; 6]; 6]) {
    for (i, l) in KINDS.iter().enumerate() {
        for (j, r) in KINDS.iter().enumerate() {
            let mut grid = Grid::default().with("", 1, 1, kind_value(l, true)).with(
                "",
                1,
                2,
                kind_value(r, false),
            );
            let text = format!("A1{op}B1");
            let got = show(&eval_in(&mut grid, &text).unwrap());
            assert_eq!(got, expected[i][j], "{l} {op} {r}");
        }
    }
}

pub(crate) const V: &str = "#VALUE!";
pub(crate) const NA: &str = "#N/A";
pub(crate) const RF: &str = "#REF!";

#[test]
fn add_for_every_pair_of_kinds() {
    table(
        "+",
        [
            ["12", "9", V, "7", "6", RF],
            ["9", "6", V, "4", "3", RF],
            [V, V, V, V, V, V],
            ["7", "4", V, "2", "1", RF],
            ["6", "3", V, "1", "0", RF],
            [NA, NA, NA, NA, NA, NA],
        ],
    );
}

#[test]
fn subtract_for_every_pair_of_kinds() {
    table(
        "-",
        [
            ["0", "3", V, "5", "6", RF],
            ["-3", "0", V, "2", "3", RF],
            [V, V, V, V, V, V],
            ["-5", "-2", V, "0", "1", RF],
            ["-6", "-3", V, "-1", "0", RF],
            [NA, NA, NA, NA, NA, NA],
        ],
    );
}

#[test]
fn multiply_for_every_pair_of_kinds() {
    table(
        "*",
        [
            ["36", "18", V, "6", "0", RF],
            ["18", "9", V, "3", "0", RF],
            [V, V, V, V, V, V],
            ["6", "3", V, "1", "0", RF],
            ["0", "0", V, "0", "0", RF],
            [NA, NA, NA, NA, NA, NA],
        ],
    );
}

#[test]
fn divide_for_every_pair_of_kinds() {
    const D: &str = "#DIV/0!";
    table(
        "/",
        [
            ["1", "2", V, "6", D, RF],
            ["0.5", "1", V, "3", D, RF],
            [V, V, V, V, V, V],
            ["0.166666666666667", "0.333333333333333", V, "1", D, RF],
            ["0", "0", V, "0", D, RF],
            [NA, NA, NA, NA, NA, NA],
        ],
    );
}

#[test]
fn power_for_every_pair_of_kinds() {
    const N: &str = "#NUM!";
    table(
        "^",
        [
            ["46656", "216", V, "6", "1", RF],
            ["729", "27", V, "3", "1", RF],
            [V, V, V, V, V, V],
            ["1", "1", V, "1", "1", RF],
            ["0", "0", V, "0", N, RF],
            [NA, NA, NA, NA, NA, NA],
        ],
    );
}

#[test]
fn concatenate_for_every_pair_of_kinds() {
    table(
        "&",
        [
            ["\"66\"", "\"63\"", "\"6x\"", "\"6TRUE\"", "\"6\"", RF],
            ["\"36\"", "\"33\"", "\"3x\"", "\"3TRUE\"", "\"3\"", RF],
            ["\"x6\"", "\"x3\"", "\"xx\"", "\"xTRUE\"", "\"x\"", RF],
            [
                "\"TRUE6\"",
                "\"TRUE3\"",
                "\"TRUEx\"",
                "\"TRUETRUE\"",
                "\"TRUE\"",
                RF,
            ],
            ["\"6\"", "\"3\"", "\"x\"", "\"TRUE\"", "\"\"", RF],
            [NA, NA, NA, NA, NA, NA],
        ],
    );
}

const T: &str = "TRUE";
const F: &str = "FALSE";

#[test]
fn less_for_every_pair_of_kinds() {
    // Numbers before texts before booleans; no text is read as a number.
    table(
        "<",
        [
            [F, T, T, T, F, RF],
            [F, F, T, T, F, RF],
            [F, F, F, T, F, RF],
            [F, F, F, F, F, RF],
            [T, T, T, T, F, RF],
            [NA, NA, NA, NA, NA, NA],
        ],
    );
}

#[test]
fn equal_for_every_pair_of_kinds() {
    table(
        "=",
        [
            [T, F, F, F, F, RF],
            [F, T, F, F, F, RF],
            [F, F, T, F, F, RF],
            [F, F, F, T, F, RF],
            [F, F, F, F, T, RF],
            [NA, NA, NA, NA, NA, NA],
        ],
    );
}

#[test]
fn the_other_comparisons_for_every_pair_of_kinds() {
    // From `<` and `=`: each of the four others is a combination of them.
    for (i, l) in KINDS.iter().enumerate() {
        for (j, r) in KINDS.iter().enumerate() {
            let grid = || {
                Grid::default().with("", 1, 1, kind_value(l, true)).with(
                    "",
                    1,
                    2,
                    kind_value(r, false),
                )
            };
            let get = |op: &str| show(&eval_in(&mut grid(), &format!("A1{op}B1")).unwrap());
            let (lt, eq) = (get("<"), get("="));
            if i == 5 || j == 5 {
                for op in ["<>", "<=", ">", ">="] {
                    assert_eq!(get(op), lt, "{l} {op} {r}");
                }
                continue;
            }
            let b = |x: bool| if x { T } else { F }.to_string();
            let (lt, eq) = (lt == T, eq == T);
            assert_eq!(get("<>"), b(!eq), "{l} <> {r}");
            assert_eq!(get("<="), b(lt || eq), "{l} <= {r}");
            assert_eq!(get(">"), b(!lt && !eq), "{l} > {r}");
            assert_eq!(get(">="), b(!lt), "{l} >= {r}");
        }
    }
}

#[test]
fn prefix_and_percent_for_every_kind() {
    let expected: [(&str, &str, &str, &str); 6] = [
        // kind: -A1, +A1, A1%
        ("number", "-6", "6", "0.06"),
        ("numeric_text", "-3", "\"3\"", "0.03"),
        ("other_text", V, "\"x\"", V),
        ("boolean", "-1", "TRUE", "0.01"),
        ("empty", "0", "0", "0"),
        ("error", NA, NA, NA),
    ];
    for (kind, minus, plus, percent) in expected {
        for (text, want) in [("-A1", minus), ("+A1", plus), ("A1%", percent)] {
            let mut grid = Grid::default().with("", 1, 1, kind_value(kind, true));
            assert_eq!(
                show(&eval_in(&mut grid, text).unwrap()),
                want,
                "{text} {kind}"
            );
        }
    }
}

#[test]
fn literals() {
    assert_eq!(ev("1.5"), "1.5");
    assert_eq!(ev("1E3"), "1000");
    assert_eq!(ev("\"a\"\"b\""), "\"a\\\"b\"");
    assert_eq!(ev("\"\""), "\"\"");
    assert_eq!(ev("true"), "TRUE");
    assert_eq!(ev("FALSE"), "FALSE");
    for e in ErrorValue::ALL {
        assert_eq!(ev(e.text()), e.text());
        assert_eq!(ev(&e.text().to_lowercase()), e.text());
    }
    assert_eq!(ev("Data!#N/A"), "#N/A");
    assert_eq!(ev("'My data'!#div/0!"), "#DIV/0!");
}

#[test]
fn precedence_and_order() {
    assert_eq!(ev("1+2*3"), "7");
    assert_eq!(ev("(1+2)*3"), "9");
    assert_eq!(ev("-2^2"), "4");
    assert_eq!(ev("2^3^2"), "64");
    assert_eq!(ev("10-2-3"), "5");
    assert_eq!(ev("8/2/2"), "2");
    assert_eq!(ev("200%%"), "0.02");
    assert_eq!(ev("--1"), "1");
    assert_eq!(ev("-+-1"), "1");
    assert_eq!(ev("1&2+3"), "\"15\"");
    assert_eq!(ev("1+1=2"), "TRUE");
    assert_eq!(ev("\"b\">\"A\""), "TRUE");
    assert_eq!(ev("1<2=TRUE"), "TRUE");
}

#[test]
fn coercion_of_text_in_arithmetic() {
    assert_eq!(ev("\"1.5\"*2"), "3");
    assert_eq!(ev("\" 2 \"+1"), "3");
    assert_eq!(ev("\"50%\"*2"), "1");
    assert_eq!(ev("\"1E2\"+0"), "100");
    // Two groups of digits may be a date or a time to Excel (`specs/0064`
    // rulings C 1 and F 7): refused, where part 2 gave `#VALUE!`.
    assert_eq!(refused("\"1,000\"+0").class, Class::DateTextNotRead);
    assert_eq!(ev("\"\"+0"), V);
    assert_eq!(ev("-\"2\""), "-2");
    assert_eq!(ev("+\"a\""), "\"a\"");
    assert_eq!(ev("\"25\"%"), "0.25");
    // Round 2 of part 6's check (specs/0066 ruling J 9): R87g, R87h.
    assert_eq!(ev("\"(1)\"+0"), "-1");
    assert_eq!(ev("\"$1\"+0"), "1");
    assert_eq!(ev("\" (2.5) \"*2"), "-5");
    assert_eq!(ev("\"$1.5E1\"+0"), "15");
    assert_eq!(ev("SUM(\"(1)\",3)"), "2");
    // Other forms stay unread: #VALUE!.
    for text in [
        "\"(-1)\"+0",
        "\"$-1\"+0",
        "\"($1)\"+0",
        "\"$ 1\"+0",
        "\"(\"+0",
    ] {
        assert_eq!(ev(text), V, "{text}");
    }
}

/// `specs/0064` ruling F 7: a text that reads as no number is asked of the
/// date reader by every operator that reads a number, and by a function's
/// number argument; the refusal is at the operator or the function's name.
#[test]
fn a_date_text_in_arithmetic_is_its_serial_or_refused() {
    assert_eq!(ev("\"2020-01-15\"+0"), "43845");
    assert_eq!(ev("\"15 January 2020\"*1"), "43845");
    assert_eq!(ev("-\"2020-01-15\""), "-43845");
    assert_eq!(ev("\"2020-01-15\"%"), "438.45");
    assert_eq!(ev("\"2020-01-15\"-\"2020-01-01\""), "14");
    assert_eq!(ev("ABS(\"Jan 15, 2020\")"), "43845");
    assert_eq!(ev("CHOOSE(\"1900-01-02\",1,2,3)"), "2");
    // A text written as an aggregate's argument is a number argument; a
    // text in an area is still skipped.
    assert_eq!(ev("SUM(\"2020-01-15\",1)"), "43846");
    assert_eq!(ev("LARGE(5,\"1900-01-01\")"), "5");
    assert_eq!(ev("SUBTOTAL(\"1900-01-09\",A1:A2)"), "0");
    let mut grid = Grid::default().with("", 1, 1, Value::Text("2020-01-15".to_string()));
    assert_eq!(show(&eval_in(&mut grid, "SUM(A1:A2)").unwrap()), "0");
    // A number is read first: `1.5` stays a number (ruling C 6).
    assert_eq!(ev("\"1.5\"+0"), "1.5");
    // A form read that names no day, and a text no date: `#VALUE!`.
    assert_eq!(ev("\"2020-02-30\"+0"), V);
    assert_eq!(ev("\"abc\"+0"), V);
    assert_eq!(ev("\"12 apples\"+0"), V);
    // Refused where Excel may read a date or a time.
    for (text, at) in [
        ("\"1/2/2020\"+0", 10),
        ("1+\"10:30\"", 1),
        ("-\"Jan 2020\"", 0),
        ("\"3 4\"%", 5),
        ("ABS(\"1/2/2020\")", 0),
        ("CHOOSE(\"1/2/2020\",1)", 0),
        ("SUM(1,\"1/2/2020\")", 0),
        ("INDEX(A1:A2,\"1/2/2020\")", 0),
    ] {
        let r = refused(text);
        assert_eq!((r.class, r.at), (Class::DateTextNotRead, at), "{text}");
    }
    // The comparison reads nothing as a number.
    assert_eq!(ev("\"2020-01-15\"=43845"), "FALSE");
}

#[test]
fn coercion_of_booleans_and_empty() {
    assert_eq!(ev("TRUE+TRUE"), "2");
    assert_eq!(ev("FALSE*5"), "0");
    assert_eq!(ev("TRUE&\"\""), "\"TRUE\"");
    assert_eq!(ev("TRUE=1"), "FALSE");
    assert_eq!(ev("\"1\"=1"), "FALSE");
    // A formula whose value is an empty cell's shows 0.
    assert_eq!(ev("A1"), "0");
    assert_eq!(ev("A1&\"\""), "\"\"");
    assert_eq!(ev("A1=0"), "TRUE");
    assert_eq!(ev("A1=\"\""), "TRUE");
    assert_eq!(ev("A1=FALSE"), "TRUE");
}

#[test]
fn concatenation_prints_numbers_in_general_format() {
    assert_eq!(ev("1/3&\"\""), "\"0.333333333333333\"");
    assert_eq!(ev("0.1+0.2&\"\""), "\"0.3\"");
    // Round 2 of part 6's check (specs/0066 ruling J 5): R87b.
    assert_eq!(ev("\"x\"&1E15"), "\"x1000000000000000\"");
    assert_eq!(ev("1E15&\"\""), "\"1000000000000000\"");
    assert_eq!(ev("-1234567890123456&\"\""), "\"-1234567890123460\"");
    assert_eq!(ev("1E16&\"\""), "\"1E+16\"");
    assert_eq!(ev("123456789012345&\"\""), "\"123456789012345\"");
    assert_eq!(ev("-0.000001&\"\""), "\"-0.000001\"");
    assert_eq!(ev("1.5E-10&\"\""), "\"1.5E-10\"");
}

#[test]
fn errors_pass_through_the_left_first() {
    assert_eq!(ev("#N/A+#REF!"), NA);
    assert_eq!(ev("1+#REF!"), RF);
    assert_eq!(ev("#N/A&#REF!"), NA);
    assert_eq!(ev("#N/A=#REF!"), NA);
    assert_eq!(ev("\"x\"+#N/A"), V);
    assert_eq!(ev("#N/A+\"x\""), NA);
    assert_eq!(ev("1/0+#N/A"), "#DIV/0!");
    assert_eq!(ev("-#NUM!"), "#NUM!");
    assert_eq!(ev("#NULL!%"), "#NULL!");
    assert_eq!(ev("(#SPILL!)"), "#SPILL!");
}

#[test]
fn arithmetic_errors() {
    assert_eq!(ev("1/0"), "#DIV/0!");
    assert_eq!(ev("0/0"), "#DIV/0!");
    assert_eq!(ev("1E308*10"), "#NUM!");
    assert_eq!(ev("-1E308-1E308"), "#NUM!");
    assert_eq!(ev("10^400"), "#NUM!");
    assert_eq!(ev("0^0"), "#NUM!");
    assert_eq!(ev("0^-1"), "#DIV/0!");
    // Round 2 of part 6's check (specs/0066 ruling J 5): R86c. A
    // negative number to a power whose reciprocal is an odd whole number
    // is -exp(power * ln(-number)); any other fractional power of a
    // negative number stays #NUM!.
    assert_eq!(
        eval_in(&mut Grid::default(), "(-8)^(1/3)").unwrap(),
        Value::Number(-1.999_999_999_999_999_8)
    );
    assert_eq!(ev("(-8)^0.5"), "#NUM!");
    assert_eq!(ev("(-8)^(2/3)"), "#NUM!");
    assert_eq!(ev("(-8)^3"), "-512");
    assert_eq!(ev("1E999"), "#NUM!");
}

#[test]
fn a_power_below_the_doubles_is_0_and_a_subnormal_one_is_kept() {
    // specs/0076 rulings A 1 and A 7: Excel was not asked the second.
    assert_eq!(ev("10^-400"), "0");
    assert_eq!(
        eval_in(&mut Grid::default(), "10^-320"),
        Ok(Value::Number(1e-320))
    );
}

#[test]
fn a_concatenation_longer_than_a_cell_holds_is_cut() {
    let mut grid = Grid::default().with("", 1, 1, Value::Text("a".repeat(MAX_TEXT)));
    assert_eq!(
        show(&eval_in(&mut grid, "A1&\"\"").unwrap()),
        format!("{:?}", "a".repeat(MAX_TEXT))
    );
    // Round 2 of part 6's check (specs/0066 ruling J 10): R87m.
    assert_eq!(
        eval_in(&mut grid, "A1&\"x\"").unwrap(),
        Value::Text("a".repeat(MAX_TEXT))
    );
    // A pair the cut would split is dropped whole.
    let mut grid = Grid::default().with("", 1, 1, Value::Text("a".repeat(MAX_TEXT - 1)));
    assert_eq!(
        eval_in(&mut grid, "A1&\"\u{1F600}\"").unwrap(),
        Value::Text("a".repeat(MAX_TEXT - 1))
    );
    assert_eq!(
        eval_in(&mut grid, "A1&\"b\"").unwrap(),
        Value::Text(format!("{}b", "a".repeat(MAX_TEXT - 1)))
    );
}

#[test]
fn a_reference_asks_the_caller_for_its_cell() {
    let mut grid = Grid::default()
        .with("", 3, 2, Value::Number(5.0))
        .with("Data", 1, 1, Value::Number(7.0))
        .with("It's", 2, 1, Value::Number(11.0))
        .with("Jan:Mar", 1, 1, Value::Number(13.0));
    assert_eq!(show(&eval_in(&mut grid, "$B$3*2").unwrap()), "10");
    assert_eq!(
        grid.asked.last().unwrap(),
        &Cell {
            sheet: None,
            row: 3,
            column: 2
        }
    );
    assert_eq!(show(&eval_in(&mut grid, "data!A1").unwrap()), "0");
    assert_eq!(show(&eval_in(&mut grid, "Data!A1").unwrap()), "7");
    let sheet = grid.asked.last().unwrap().sheet.clone().unwrap();
    assert_eq!(
        (sheet.workbook, sheet.name.as_str(), sheet.sheets),
        (None, "Data", Sheets::One)
    );
    assert_eq!(show(&eval_in(&mut grid, "'It''s'!A2").unwrap()), "11");
    assert_eq!(show(&eval_in(&mut grid, "Jan:Mar!A1").unwrap()), "13");
    assert_eq!(
        grid.asked.last().unwrap().sheet.as_ref().unwrap().sheets,
        Sheets::Range
    );
    eval_in(&mut grid, "[1]Data!A1").unwrap();
    let sheet = grid.asked.last().unwrap().sheet.clone().unwrap();
    assert_eq!((sheet.workbook, sheet.name.as_str()), (Some(1), "Data"));
    eval_in(&mut grid, "'[2]My data'!C4").unwrap();
    let cell = grid.asked.last().unwrap().clone();
    let sheet = cell.sheet.unwrap();
    assert_eq!(
        (sheet.workbook, sheet.name.as_str(), cell.row, cell.column),
        (Some(2), "My data", 4, 3)
    );
}

#[test]
fn a_deleted_sheets_reference_is_ref_and_the_caller_is_not_asked() {
    let mut grid = Grid::default();
    assert_eq!(show(&eval_in(&mut grid, "#REF!A1+1").unwrap()), RF);
    assert!(grid.asked.is_empty());
}

#[test]
fn each_refusal_class() {
    let cases: &[(&str, Class, usize)] = &[
        ("1+Bad", Class::Name, 2),
        ("Table1[Amount]*2", Class::Table, 0),
        ("{1,2}", Class::Array, 0),
        ("A1:B2", Class::Area, 0),
        ("1+A:A", Class::Area, 2),
        ("2:2", Class::Area, 0),
        ("(A1,B1)", Class::UnionOperator, 3),
        ("A1 B1", Class::IntersectionOperator, 2),
    ];
    for (text, class, at) in cases {
        assert_eq!(
            refused(text),
            Refusal {
                class: *class,
                at: *at,
                function: None
            },
            "{text:?}"
        );
    }
    let calls: &[(&str, Class, usize, &str)] = &[
        ("1+NOPE(1)", Class::Function, 2, "NOPE"),
        ("1+nope(1)", Class::Function, 2, "NOPE"),
        ("[1]!Abs(1)", Class::Function, 0, "[1]!ABS"),
        // The bare name of a newer function and a prefix on a name of the
        // standard's list are no function's (specs/0074 ruling A).
        ("DAYS(2,1)", Class::Function, 0, "DAYS"),
        ("IFS(TRUE,1)", Class::Function, 0, "IFS"),
        ("_xlfn.SUM(1)", Class::Function, 0, "_XLFN.SUM"),
        ("[1]!Days(1)", Class::Function, 0, "[1]!DAYS"),
        ("1+ABS()", Class::ArgumentCount, 2, "ABS"),
        ("ABS(1,2)", Class::ArgumentCount, 0, "ABS"),
        ("IF(TRUE)", Class::ArgumentCount, 0, "IF"),
        ("NA(1)", Class::ArgumentCount, 0, "NA"),
    ];
    for (text, class, at, name) in calls {
        assert_eq!(
            refused(text),
            Refusal {
                class: *class,
                at: *at,
                function: Some((*name).to_string())
            },
            "{text:?}"
        );
    }
    let mut grid = Grid {
        refuse_sheet: Some("Other".into()),
        ..Grid::default()
    };
    assert_eq!(
        eval_in(&mut grid, "1+Other!A1"),
        Err(Refusal {
            class: Class::CellRefused,
            at: 2,
            function: None
        })
    );
    let mut keys: Vec<&str> = Class::ALL.iter().map(|c| c.key()).collect();
    assert_eq!(keys.len(), 22);
    // One list: part 2's nine in order, then part 3's (ruling L 3), then
    // part 4's (specs/0064 ruling A 4), then part 5's (specs/0065 ruling
    // I 5), then part 6's (specs/0066 ruling G 5), then specs/0069's
    // (rulings A 2 and G 4), then specs/0070's (rulings A 5 and F 3), then
    // specs/0071's (ruling L 1), then specs/0074's (rulings H 2 and L 8).
    assert_eq!(
        keys,
        [
            "function",
            "name",
            "table",
            "array",
            "area",
            "range_operator",
            "union_operator",
            "intersection_operator",
            "cell_refused",
            "argument_count",
            "unbounded_area",
            "array_argument",
            "today_not_given",
            "date_text_not_read",
            "format_code_not_read",
            "cycle",
            "name_area",
            "code_page_not_read",
            "iteration_not_settled",
            "computed_criterion",
            "split_character",
            "lookup_not_computed"
        ]
    );
    keys.sort_unstable();
    keys.dedup();
    assert_eq!(keys.len(), 22);
    assert_eq!(
        refused("NOPE(1)").to_string(),
        "a formula was not evaluated (function) at byte 0"
    );
}

/// Whether a value is a 0 with a sign.
fn signed_zero(v: &Value) -> bool {
    matches!(v, Value::Number(n) if *n == 0.0 && n.is_sign_negative())
}

/// Zeros, one with a sign in E1, and whole and broken numbers.
fn zeros() -> Grid {
    let mut grid = Grid::default().with("", 1, 5, Value::Number(-0.0));
    for (row, numbers) in (1..).zip([[0.0, -1.0, -3.0], [-1.0, 1.0, -0.5], [0.0, 2.0, 0.0]]) {
        for (column, n) in (1..).zip(numbers) {
            grid = grid.with("", row, column, Value::Number(n));
        }
    }
    grid
}

#[test]
fn a_result_that_is_0_has_no_sign() {
    // specs/0076 ruling Q 11: each that gives one, and each that hands on the
    // one it is given.
    for text in [
        "0*-1",
        "0/-1",
        "-1E-300^3",
        "-A1",
        "-Z9",
        "-0",
        "PRODUCT(-1,0)",
        "POWER(-1E-300,3)",
        "MOD(-1,1)",
        "LOG(1,0.3)",
        "PV(0,3,0)",
        "FV(3,1,0)",
        "PMT(1,1,0)",
        "IPMT(1,1,TRUE,0)",
        "PPMT(-1E-300,1,2.5,A1)",
        "NPER(A1,1,0)",
        "E1",
        "+E1",
        "SQRT(E1)",
        "INT(E1)",
        "MEDIAN(E1)",
        "LARGE(E1,1)",
        "N(E1)",
        "IF(TRUE,E1)",
        "IFERROR(E1,1)",
        "CHOOSE(1,E1)",
        "INDEX(E1:E2,1)",
        "LOOKUP(0,E1:E1)",
        "MAX(E1)",
        "VALUE(\"-0\")",
        "OFFSET(E1,0,0)",
        "INDIRECT(\"E1\")",
        "(E1)",
        "E1%",
    ] {
        let got = eval_in(&mut zeros(), text).expect("a value");
        assert_eq!(got, Value::Number(0.0), "{text}");
        assert!(!signed_zero(&got), "{text}");
    }
    // Inside a formula it changes no value.
    for (text, want) in [
        ("1/-A1", "#DIV/0!"),
        ("ATAN2(-1,-A1)=PI()", "TRUE"),
        ("-A1&\"\"", "\"0\""),
        ("TEXT(-A1,\"0.00\")", "\"0.00\""),
        ("-A1=0", "TRUE"),
        ("SIGN(-A1)", "0"),
    ] {
        assert_eq!(show(&eval_in(&mut zeros(), text).unwrap()), want, "{text}");
    }
}

#[test]
fn no_function_or_operator_gives_a_0_with_a_sign() {
    let pool = [
        "0", "1", "-1", "0.3", "-2", "2.5", "1E-300", "-1E-300", "A1", "E1", "A1:A3", "B1:C3",
    ];
    let mut texts = Vec::new();
    for (name, _, least, most) in functions::FUNCTIONS {
        for count in least..=most.min(least + 3) {
            // Every call of up to two arguments, and 300 of a longer count.
            let all = pool.len().pow(count.min(4) as u32);
            for i in 0..all.min(if count > 2 { 300 } else { all }) {
                let mut k = i * if count > 2 { 7919 } else { 1 };
                let args: Vec<&str> = (0..count)
                    .map(|place| {
                        let pick = pool[(k + place) % pool.len()];
                        k /= pool.len();
                        pick
                    })
                    .collect();
                texts.push(format!("{name}({})", args.join(",")));
            }
        }
    }
    assert_eq!(functions::FUNCTIONS.len(), 243);
    for a in pool {
        texts.extend([format!("-{a}"), format!("{a}%")]);
        texts.extend(
            ["+", "-", "*", "/", "^"]
                .map(|op| pool.map(|b| format!("{a}{op}{b}")))
                .concat(),
        );
    }
    let mut zeros_given = 0;
    for text in texts {
        if let Ok(v) = eval_in(&mut zeros(), &text) {
            assert!(!signed_zero(&v), "{text}");
            zeros_given += usize::from(v == Value::Number(0.0));
        }
    }
    assert!(zeros_given > 1000, "{zeros_given}");
}

#[test]
fn the_first_refusal_in_evaluation_order_is_returned() {
    assert_eq!(refused("Bad+NOPE(1)").class, Class::Name);
    assert_eq!(refused("1/0+NOPE(1)").class, Class::Function);
}

#[test]
fn a_chains_union_or_intersection_is_refused_before_its_operands() {
    // specs/0062 ruling J 2: the operator is refused when the chain is
    // reached, before the function or name before it is read. Since
    // specs/0063 P2 the range operator is evaluated, so the function
    // before it is reached and refused.
    assert_eq!(
        refused("NOPE(1) A1"),
        Refusal {
            class: Class::IntersectionOperator,
            at: 7,
            function: None
        }
    );
    assert_eq!(refused("(Rate,A1)").class, Class::UnionOperator);
    assert_eq!(refused("(NOPE(1):A1)").class, Class::Function);
}

#[test]
fn evaluation_needs_a_small_stack() {
    // As the parser's test: 64 KiB, the evaluator does not recurse.
    let run = || {
        let deep = format!("{}1{}", "(".repeat(MAX_DEPTH), ")".repeat(MAX_DEPTH));
        assert_eq!(ev(&deep), "1");
        let deep = format!("{}1{}", "-(".repeat(MAX_DEPTH), ")".repeat(MAX_DEPTH));
        assert_eq!(ev(&deep), "1");
        let chain = vec!["1"; 20_000].join("+");
        assert_eq!(ev(&chain), "20000");
        let mut grid = Grid::default().with("", 1, 1, Value::Number(2.0));
        let chain = vec!["-A1%"; 2000].join("^");
        eval_in(&mut grid, &chain).unwrap();
    };
    std::thread::Builder::new()
        .stack_size(64 * 1024)
        .spawn(run)
        .unwrap()
        .join()
        .unwrap();
}

/// A grid with 1 to 5 in A1:A5 and 10 to 50 in A1:E1's row 1 (B1:E1),
/// the formula at `own`.
fn lines(own: Option<(u32, u32)>) -> Grid {
    let mut grid = Grid {
        own,
        ..Grid::default()
    };
    for i in 1..=5 {
        grid = grid.with("", i, 1, Value::Number(f64::from(i)));
    }
    for i in 2..=5 {
        grid = grid.with("", 1, i, Value::Number(f64::from(i * 10)));
    }
    grid
}

fn at(own: (u32, u32), text: &str) -> String {
    match eval_in(&mut lines(Some(own)), text) {
        Ok(v) => show(&v),
        Err(r) => panic!("{text:?}: {r:?}"),
    }
}

#[test]
fn implicit_intersection_on_a_column_takes_the_own_row() {
    // The formula in G3: A1:A5 gives A3.
    assert_eq!(at((3, 7), "A1:A5"), "3");
    assert_eq!(at((3, 7), "A1:A5*2"), "6");
    assert_eq!(at((3, 7), "-$A$1:$A$5"), "-3");
    assert_eq!(at((5, 7), "A:A"), "5");
    // Outside the column's rows: #VALUE!.
    assert_eq!(at((9, 7), "A1:A5"), V);
    assert_eq!(at((9, 7), "A1:A5+1"), V);
    // The own row is taken whatever sheet the area is on.
    let mut grid = Grid::default()
        .with("Data", 4, 2, Value::Number(8.0))
        .at(4, 1);
    assert_eq!(show(&eval_in(&mut grid, "Data!B1:B9").unwrap()), "8");
}

#[test]
fn implicit_intersection_on_a_row_takes_the_own_column() {
    // The formula in C9: A1:E1 gives C1.
    assert_eq!(at((9, 3), "A1:E1"), "30");
    assert_eq!(at((9, 5), "A1:E1&\"\""), "\"50\"");
    assert_eq!(at((9, 1), "1:1"), "1");
    // Outside the row's columns: #VALUE!.
    assert_eq!(at((9, 7), "A1:E1"), V);
}

#[test]
fn implicit_intersection_of_two_dimensions_and_of_one_cell() {
    // An area of rows and columns is #VALUE! wherever the formula is.
    assert_eq!(at((2, 2), "A1:E5"), V);
    assert_eq!(at((20, 20), "A1:E5"), V);
    // An area of one cell gives it wherever the formula is, and with no
    // own cell known.
    assert_eq!(at((20, 20), "B1:B1"), "20");
    assert_eq!(show(&eval_in(&mut lines(None), "B1:B1").unwrap()), "20");
    // An area of more than one cell with no own cell known is refused.
    assert_eq!(
        eval_in(&mut lines(None), "1+A1:A5").unwrap_err().class,
        Class::Area
    );
    // An empty cell taken is 0 as the formula's value.
    assert_eq!(at((7, 2), "B6:B9"), "0");
}

#[test]
fn the_range_operator_spans_two_references() {
    assert_eq!(at((3, 7), "(A1):(A5)"), "3");
    assert_eq!(at((3, 7), "A5:A1"), "3");
    assert_eq!(at((3, 7), "(A2:A3):A5"), "3");
    assert_eq!(at((9, 2), "A1:B1:E1"), "20");
    assert_eq!(at((9, 2), "IF(TRUE,A1,B2):E1"), "20");
    assert_eq!(at((9, 7), "(A1):(A5)"), V);
    // Same sheet named twice, case ignored.
    let mut grid = Grid::default()
        .with("Data", 3, 1, Value::Number(9.0))
        .at(3, 2);
    assert_eq!(show(&eval_in(&mut grid, "Data!A1:DATA!A4").unwrap()), "9");
    // Two sheets: #VALUE!.
    assert_eq!(show(&eval_in(&mut grid, "Data!A1:Other!A4").unwrap()), V);
    // The own sheet unnamed and a sheet named, either side: refused, at
    // the operator (specs/0065 ruling H 1).
    for (text, at) in [
        ("A1:Data!A4", 2),
        ("(Data!A1):A4", 9),
        ("(A1):(Data!A4)", 4),
    ] {
        assert_eq!(
            eval_in(&mut grid, text),
            Err(Refusal {
                class: Class::RangeOperator,
                at,
                function: None
            }),
            "{text}"
        );
    }
    // An operand that is not a reference: #VALUE!; an error: itself.
    assert_eq!(at((3, 7), "A1:IF(TRUE,2)"), V);
    assert_eq!(at((3, 7), "A1:IF(TRUE,#N/A)"), NA);
    assert_eq!(at((3, 7), "IF(TRUE,#DIV/0!):IF(TRUE,#N/A)"), "#DIV/0!");
    assert_eq!(at((3, 7), "#REF!A1:A5"), RF);
}

#[test]
fn a_refused_cell_is_found_when_its_value_is_used() {
    let mut grid = Grid {
        refuse_sheet: Some("Other".into()),
        own: Some((2, 2)),
        ..Grid::default()
    };
    // Taken: refused at the reference's token.
    assert_eq!(
        eval_in(&mut grid, "1+Other!A1:A5"),
        Err(Refusal {
            class: Class::CellRefused,
            at: 2,
            function: None
        })
    );
    // In a branch not taken: never read.
    let asked = grid.asked.len();
    assert_eq!(
        show(&eval_in(&mut grid, "IF(FALSE,Other!A1,7)").unwrap()),
        "7"
    );
    assert_eq!(grid.asked.len(), asked);
}

#[test]
fn if_iferror_and_choose_take_only_their_branch() {
    // A refused name, function or table in a branch not taken is never
    // reached.
    assert_eq!(ev("IF(TRUE,1,Rate)"), "1");
    assert_eq!(ev("IF(FALSE,NOPE(1),2)"), "2");
    assert_eq!(ev("IFERROR(5,Table1[x])"), "5");
    assert_eq!(ev("CHOOSE(2,Rate,3,NOPE(1))"), "3");
    assert_eq!(refused("IF(TRUE,Bad,1)").class, Class::Name);
    assert_eq!(refused("IFERROR(1/0,Bad)").class, Class::Name);
    assert_eq!(refused("CHOOSE(1,NOPE(1),3)").class, Class::Function);
    // A cell in a branch not taken is not asked.
    let mut grid = Grid::default();
    assert_eq!(show(&eval_in(&mut grid, "IF(1,2,B7)").unwrap()), "2");
    assert!(grid.asked.is_empty());
    // A branch gives a reference: implicit intersection takes it after.
    assert_eq!(at((4, 3), "IF(TRUE,A1:A5,0)"), "4");
    assert_eq!(at((4, 3), "CHOOSE(2,0,A1:A5)+1"), "5");
    assert_eq!(at((9, 3), "IFERROR(1/0,A1:E1)"), "30");
}

#[test]
fn calls_nest_without_the_machine_stack() {
    // As the parser's test: 64 KiB, the evaluator does not recurse.
    let run = || {
        let deep = format!(
            "{}1{}",
            "ABS(".repeat(MAX_DEPTH - 1),
            ")".repeat(MAX_DEPTH - 1)
        );
        assert_eq!(ev(&deep), "1");
        let deep = format!(
            "{}1{}",
            "IF(TRUE,".repeat(MAX_DEPTH - 1),
            ",0)".repeat(MAX_DEPTH - 1)
        );
        assert_eq!(ev(&deep), "1");
        let wide = format!("AND({})", vec!["TRUE"; 255].join(","));
        assert_eq!(ev(&wide), "TRUE");
        let chain = vec!["ROUND(1.5,0)"; 5000].join("+");
        assert_eq!(ev(&chain), "10000");
    };
    std::thread::Builder::new()
        .stack_size(64 * 1024)
        .spawn(run)
        .unwrap()
        .join()
        .unwrap();
}

/// specs/0066 ruling G 3: Excel gave `#VALUE!` for an area that is exactly a
/// merged range read from outside its rows and columns (R41a at D5, R41b at
/// C2, round 1). Sheet2!A1:B2 is the merged range, A1 holding "m" and B2 5.
#[test]
fn a_merged_range_is_read_by_implicit_intersection_as_any_area() {
    let one = |own: Option<(u32, u32)>, text: &str| {
        let mut grid = Grid {
            own,
            ..Grid::default()
        }
        .with("Sheet2", 1, 1, Value::Text("m".into()))
        .with("Sheet2", 2, 2, Value::Number(5.0));
        match eval_in(&mut grid, text) {
            Ok(v) => show(&v),
            Err(r) => format!("refused {}", r.class.key()),
        }
    };
    // R41a, R41b; R41c one row more is unchanged.
    assert_eq!(one(Some((5, 4)), "Sheet2!A1:B2"), V);
    assert_eq!(one(Some((2, 3)), "Sheet2!A1:B2"), V);
    assert_eq!(one(Some((6, 4)), "Sheet2!A1:B3"), V);
    // From inside its rows and columns the cell at the own row and column.
    assert_eq!(one(Some((2, 2)), "Sheet2!A1:B2"), V);
    assert_eq!(one(Some((9, 2)), "Sheet2!B1:B2"), V);
    assert_eq!(one(Some((2, 9)), "Sheet2!B1:B2"), "5");
    assert_eq!(one(Some((9, 1)), "Sheet2!A1:B1"), "\"m\"");
    // No own cell: refused, as any area of more than one cell.
    assert_eq!(one(None, "Sheet2!A1:B2"), "refused area");
    // Areas read as areas are unchanged.
    assert_eq!(one(Some((9, 9)), "SUM(Sheet2!A1:B2)"), "5");
    assert_eq!(one(Some((9, 9)), "COUNTA(Sheet2!A1:B2)"), "2");
}

/// Round 2 of part 6's check (`specs/0066` rulings I 5 and J 1 to J 3):
/// a result near 0 of the outermost `+` or `-` is 0, kept from 8 times
/// 2^-52 of the larger operand; `=` of near numbers is TRUE.
#[test]
fn an_outermost_sum_or_difference_near_0_is_0() {
    // R85a to R85h, R85i.
    for text in [
        "0.1+0.2-0.3",
        "(0.1+0.2)-0.3",
        "0.1+(0.2-0.3)",
        "0.3-(0.1+0.2)",
        "0.3-0.1-0.2",
        "1-0.9-0.1",
        "1.1-1-0.1",
        "0.7+0.1-0.8",
    ] {
        assert_eq!(ev(text), "0", "{text}");
    }
    let r85i = eval_in(&mut Grid::default(), "100.1-100-0.1").unwrap();
    assert_eq!(r85i, Value::Number(100.1 - 100.0 - 0.1));
    // R85p: A = m(1 + k 2^-52), B = m; 0 for k up to 4, kept from 8.
    for m in [1.0, 1024.0, 1.0 / 1_048_576.0] {
        for k in [1u32, 2, 4, 8, 16, 32, 64, 128] {
            let a = m * (1.0 + f64::from(k) * f64::EPSILON);
            let mut grid =
                Grid::default()
                    .with("", 1, 1, Value::Number(a))
                    .with("", 1, 2, Value::Number(m));
            let got = eval_in(&mut grid, "A1-B1").unwrap();
            let expected = if k <= 4 { 0.0 } else { a - m };
            assert_eq!(got, Value::Number(expected), "m {m} k {k}");
        }
    }
    // R85p25 to R85p30 at k = 1, m = 1: only SUM of two numbers is 0.
    let one = 1.0 + f64::EPSILON;
    let grid = || {
        Grid::default()
            .with("", 1, 1, Value::Number(one))
            .with("", 1, 2, Value::Number(1.0))
    };
    for (text, expected) in [
        ("(A1-B1)*1", f64::EPSILON),
        ("ABS(A1-B1)", f64::EPSILON),
        ("SUM(A1,-B1)", 0.0),
        ("-(A1-B1)", -f64::EPSILON),
        ("A1-B1+0", f64::EPSILON),
        ("(A1-B1)", f64::EPSILON),
    ] {
        assert_eq!(
            eval_in(&mut grid(), text).unwrap(),
            Value::Number(expected),
            "{text}"
        );
    }
    // Any other SUM keeps the IEEE result (ruling J 2).
    assert_eq!(
        eval_in(&mut grid(), "SUM(A1,-B1,0)").unwrap(),
        Value::Number(f64::EPSILON)
    );
    assert_eq!(
        eval_in(&mut grid(), "SUM(A1:A1,-B1)").unwrap(),
        Value::Number(0.0)
    );
    // R84p145 before the edit: 5 units in the last place of 750.39..., 0.
    let mut grid = Grid::default()
        .with("", 41, 2, Value::Number(750.393_687_205_382_1))
        .with("", 41, 4, Value::Number(750.393_687_205_381_5));
    assert_eq!(eval_in(&mut grid, "B41-D41").unwrap(), Value::Number(0.0));
    // And after it, kept.
    let mut grid = Grid::default()
        .with("", 41, 2, Value::Number(750.423_702_952_877_8))
        .with("", 41, 4, Value::Number(750.423_702_952_869_7));
    assert_eq!(
        eval_in(&mut grid, "B41-D41").unwrap(),
        Value::Number(750.423_702_952_877_8 - 750.423_702_952_869_7)
    );
    // R87k, R87l; <> the negation; the order operators unchanged.
    assert_eq!(ev("(0.1+0.2)=0.3"), "TRUE");
    assert_eq!(ev("0.1+0.2=0.3"), "TRUE");
    assert_eq!(ev("0.1+0.2<>0.3"), "FALSE");
    assert_eq!(ev("0.1+0.2>0.3"), "TRUE");
    // Not outermost: kept.
    assert_eq!(ev("IF(0.1+0.2=0.3,1,2)"), "2");
}
