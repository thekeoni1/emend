//! The case table (specs/0066 ruling C; the design note's points 1 and 3):
//! every case of the list `records/logs/m11p6-p1/list.md` as ruled by
//! planning's rulings A and B, in the workbook it goes in. Each formula
//! cell is a case: its id begins with its list item, and it carries its
//! rule in one sentence (ruling B 4). Every value is fictional.

use emend_calc::recalc::To;

use super::unit::{self, ROWS};
use super::{Book, Content, Formula, Group, Part, Sheet, Subst, TableDef, V};

/// A sheet being written: values and cases.
struct S {
    sheet: Sheet,
    item: String,
    next: u8,
    z: u32,
}

impl S {
    fn new(name: &str, item: &str) -> S {
        S {
            sheet: Sheet {
                name: name.into(),
                cells: Vec::new(),
            },
            item: item.into(),
            next: 0,
            z: 0,
        }
    }

    fn put(&mut self, at: &str, c: Content) {
        assert!(
            !self.sheet.cells.iter().any(|(a, _)| a == at),
            "{} {at} is written twice",
            self.sheet.name
        );
        self.sheet.cells.push((at.into(), c));
    }

    fn n(mut self, at: &str, x: f64) -> S {
        self.put(at, Content::Value(V::N(x)));
        self
    }

    fn s(mut self, at: &str, x: &str) -> S {
        self.put(at, Content::Value(V::S(x.into())));
        self
    }

    fn b(mut self, at: &str, x: bool) -> S {
        self.put(at, Content::Value(V::B(x)));
        self
    }

    /// The next case id of the sheet's item: `R1a`, `R1b`, ...
    fn id(&mut self) -> String {
        let letter = char::from(b'a' + self.next);
        self.next += 1;
        assert!(self.next <= 26, "{}: more than 26 cases", self.item);
        format!("{}{letter}", self.item)
    }

    /// A case at `at`.
    fn f(mut self, at: &str, text: &str, rule: &str) -> S {
        let id = self.id();
        self.case(at, &id, text, rule, "list");
        self
    }

    /// A case in the next free cell of column Z.
    fn z(mut self, text: &str, rule: &str) -> S {
        let at = self.free_z();
        self.f(&at, text, rule)
    }

    fn free_z(&mut self) -> String {
        loop {
            self.z += 1;
            let at = format!("Z{}", self.z);
            if !self.sheet.cells.iter().any(|(a, _)| *a == at) {
                return at;
            }
        }
    }

    fn case(&mut self, at: &str, id: &str, text: &str, rule: &str, source: &str) {
        self.put(
            at,
            Content::Formula(Formula {
                id: id.into(),
                item: super::item_of(id),
                text: text.into(),
                rule: rule.into(),
                source: source.into(),
            }),
        );
    }

    fn done(self) -> Sheet {
        self.sheet
    }
}

/// A book of one sheet named Sheet1.
fn single(file: &str, group: Group, sheet: S) -> Book {
    let mut b = Book::new(file, group);
    let mut sh = sheet.done();
    sh.name = "Sheet1".into();
    b.sheets.push(sh);
    b
}

/// The 28 unproven functions in the list's order, F1 to F28.
pub const F28: [&str; 28] = [
    "NOT",
    "TRUE",
    "FALSE",
    "ABS",
    "MOD",
    "ROUND",
    "AVERAGE",
    "MIN",
    "MAX",
    "COUNTA",
    "LARGE",
    "RANK",
    "SUMPRODUCT",
    "COUNTIF",
    "COUNTIFS",
    "AVERAGEIF",
    "ROWS",
    "OFFSET",
    "EDATE",
    "EOMONTH",
    "NETWORKDAYS",
    "DATEVALUE",
    "LEFT",
    "LEN",
    "UPPER",
    "TRIM",
    "PMT",
    "SLOPE",
];

/// The item of an unproven function: `F07`.
fn f_item(function: &str) -> String {
    let i = F28
        .iter()
        .position(|f| *f == function)
        .expect("one of the 28");
    format!("F{:02}", i + 1)
}

/// The head case of each F item (the list's "Case" line), each on its own
/// sheet.
fn heads() -> Vec<Sheet> {
    let r = |f: &str| format!("{f} as emend-calc's module documents state it");
    vec![
        S::new("F01", "F01")
            .z("NOT(0)", &r("NOT"))
            .z("NOT(-0.5)", &r("NOT"))
            .z("NOT(\"true\")", &r("NOT"))
            .done(),
        S::new("F02", "F02").z("TRUE()+1", &r("TRUE")).done(),
        S::new("F03", "F03").z("FALSE()", &r("FALSE")).done(),
        S::new("F04", "F04")
            .z("ABS(-2.5)", &r("ABS"))
            .z("ABS(\"Jan 15, 2020\")", &r("ABS"))
            .done(),
        S::new("F05", "F05")
            .z("MOD(-7,3)", &r("MOD"))
            .z("MOD(7,-3)", &r("MOD"))
            .done(),
        S::new("F06", "F06")
            .z("ROUND(2.5,0)", &r("ROUND"))
            .z("ROUND(-2.5,0)", &r("ROUND"))
            .done(),
        S::new("F07", "F07")
            .n("C1", 1.0)
            .n("C2", 3.0)
            .n("C3", 5.0)
            .n("C4", 5.0)
            .z("AVERAGE(C1:C4)", &r("AVERAGE"))
            .done(),
        S::new("F08", "F08").z("MIN(TRUE,2)", &r("MIN")).done(),
        S::new("F09", "F09").z("MAX(-1,-3)", &r("MAX")).done(),
        S::new("F10", "F10")
            .n("A1", 1.0)
            .s("A2", "x")
            .z("COUNTA(A1:A3)", &r("COUNTA"))
            .done(),
        S::new("F11", "F11")
            .n("C1", 1.0)
            .n("C2", 3.0)
            .n("C3", 5.0)
            .n("C4", 5.0)
            .z("LARGE(C1:C4,3)", &r("LARGE"))
            .z("LARGE(C1:C4,0)", &r("LARGE"))
            .done(),
        S::new("F12", "F12")
            .n("C1", 1.0)
            .n("C2", 3.0)
            .n("C3", 5.0)
            .n("C4", 5.0)
            .z("RANK(3,C1:C4)", &r("RANK"))
            .z("RANK(1,C1:C4,1)", &r("RANK"))
            .done(),
        S::new("F13", "F13")
            .n("D1", 2.0)
            .n("D2", 3.0)
            .n("E1", 4.0)
            .n("E2", 5.0)
            .z("SUMPRODUCT(D1:D2,E1:E2)", &r("SUMPRODUCT"))
            .done(),
        S::new("F14", "F14")
            .n("A1", 2.0)
            .n("A2", 5.0)
            .s("A3", "a")
            .z("COUNTIF(A1:A4,\">2\")", &r("COUNTIF"))
            .done(),
        S::new("F15", "F15")
            .n("A1", 1.0)
            .n("A2", 2.0)
            .n("A3", 2.0)
            .n("B1", 10.0)
            .n("B2", 20.0)
            .n("B3", 40.0)
            .z("COUNTIFS(A1:A3,2,B1:B3,\"<30\")", &r("COUNTIFS"))
            .done(),
        S::new("F16", "F16")
            .n("A1", 1.0)
            .n("A2", 2.0)
            .n("A3", 2.0)
            .n("B1", 10.0)
            .n("B2", 20.0)
            .n("B3", 40.0)
            .z("AVERAGEIF(A1:A3,2,B1:B3)", &r("AVERAGEIF"))
            .z("AVERAGEIF(A1:A3,\"zz\",B1:B3)", &r("AVERAGEIF"))
            .done(),
        S::new("F17", "F17").z("ROWS(B2:C3)", &r("ROWS")).done(),
        S::new("F18", "F18")
            .n("A1", 10.0)
            .z("OFFSET(A1,0,0)", &r("OFFSET"))
            .done(),
        S::new("F19", "F19")
            .z("EDATE(43845,1)", &r("EDATE"))
            .z("EDATE(\"2020-01-31\",1)", &r("EDATE"))
            .done(),
        S::new("F20", "F20")
            .z("EOMONTH(43845,1)", &r("EOMONTH"))
            .done(),
        S::new("F21", "F21")
            .z(
                "NETWORKDAYS(\"2020-01-01\",\"2020-01-31\",\"2020-01-01\")",
                &r("NETWORKDAYS"),
            )
            .done(),
        S::new("F22", "F22")
            .z("DATEVALUE(\"1 May 2020\")", &r("DATEVALUE"))
            .done(),
        S::new("F23", "F23").z("LEFT(\"abc\",2)", &r("LEFT")).done(),
        S::new("F24", "F24")
            .z("LEN(\"abc\")", &r("LEN"))
            .z("LEN(\"\u{1F600}x\")", &r("LEN"))
            .done(),
        S::new("F25", "F25")
            .z("UPPER(\"stra\u{df}e\")", &r("UPPER"))
            .done(),
        S::new("F26", "F26")
            .z("TRIM(\"  a   b  \")", &r("TRIM"))
            .z("TRIM(\"\ta \")", &r("TRIM"))
            .done(),
        S::new("F27", "F27").z("PMT(0.1,3,100)", &r("PMT")).done(),
        S::new("F28", "F28")
            .n("A1", 1.0)
            .n("A2", 2.0)
            .n("A3", 3.0)
            .n("B1", 2.0)
            .n("B2", 4.0)
            .n("B3", 6.0)
            .z("SLOPE(A1:A3,B1:B3)", &r("SLOPE"))
            .done(),
    ]
}

/// What the unit tests' cases gave: the sheets, and each row's outcome
/// (`carried <id>` or `not carried: <reason>`), by row.
pub fn unit_sheets(date1904: bool) -> (Vec<Sheet>, Vec<String>) {
    let mut sheets: Vec<S> = Vec::new();
    let mut outcome = Vec::new();
    let mut count: std::collections::BTreeMap<String, u32> = Default::default();
    // The 1904 system's ids take other letters, so that no id is used twice.
    let (tl, xl) = if date1904 { ("v", "w") } else { ("t", "x") };
    for u in ROWS {
        if (u.fixture == "dates1904") != date1904 {
            outcome.push(String::new());
            continue;
        }
        let item = f_item(u.function);
        let name = format!("{item} t-{}", u.fixture);
        let k = match sheets.iter().position(|s| s.sheet.name == name) {
            Some(k) => k,
            None => {
                let mut s = S::new(&name, &item);
                let (values, errors) = unit::fixture(u.fixture);
                for (at, v) in values {
                    s.put(at, Content::Value(v));
                }
                let n = count.entry(item.clone()).or_default();
                for (at, text) in errors {
                    *n += 1;
                    let id = format!("{item}{xl}{:03}", *n);
                    s.case(
                        at,
                        &id,
                        text,
                        "a cell of the test's grid holding an error, written as a formula",
                        &format!("{} grid", u.file),
                    );
                }
                sheets.push(s);
                sheets.len() - 1
            }
        };
        let s = &mut sheets[k];
        let at = match u.own {
            None => s.free_z(),
            Some((row, col)) => {
                let at = emend::CellRef { row, col }.a1();
                if s.sheet.cells.iter().any(|(a, _)| *a == at) {
                    outcome.push("not carried: the own cell holds a value of the grid".into());
                    continue;
                }
                at
            }
        };
        let n = count.entry(item.clone()).or_default();
        *n += 1;
        let id = format!("{item}{tl}{:03}", *n);
        s.case(
            &at,
            &id,
            u.formula,
            &format!("{} as the unit test asserts it", u.function),
            &format!("{} {}", u.file, u.test),
        );
        outcome.push(format!("carried {id}"));
    }
    (sheets.into_iter().map(S::done).collect(), outcome)
}

/// One plain call of each of the 24 proven functions: the control of the
/// instrument (spec, P2 group 1).
fn controls() -> Sheet {
    let rows: [(&str, &str); 24] = [
        ("IF", "IF(A1>0,\"y\",\"n\")"),
        ("IFERROR", "IFERROR(1/0,7)"),
        ("AND", "AND(TRUE,A1=1)"),
        ("NA", "NA()"),
        ("ISNUMBER", "ISNUMBER(A1)"),
        ("CHOOSE", "CHOOSE(2,\"x\",\"y\")"),
        ("SUM", "SUM(A1:A3)"),
        ("SUBTOTAL", "SUBTOTAL(9,A1:A3)"),
        ("SUMIF", "SUMIF(A1:A3,\">1\")"),
        ("SUMIFS", "SUMIFS(A1:A3,A1:A3,\">1\")"),
        ("INDEX", "INDEX(A1:A3,2)"),
        ("MATCH", "MATCH(3,A1:A3,0)"),
        ("VLOOKUP", "VLOOKUP(2,A1:B3,2,FALSE)"),
        ("ROW", "ROW(A3)"),
        ("COLUMN", "COLUMN(B1)"),
        ("DATE", "DATE(2020,1,15)"),
        ("DAY", "DAY(43845)"),
        ("MONTH", "MONTH(43845)"),
        ("YEAR", "YEAR(43845)"),
        ("WEEKDAY", "WEEKDAY(43845)"),
        ("TODAY", "TODAY()-TODAY()"),
        ("LOWER", "LOWER(\"AbC\")"),
        ("VALUE", "VALUE(\"12.5\")"),
        ("TEXT", "TEXT(1234.5,\"0.00\")"),
    ];
    let mut s = S::new("controls", "C")
        .n("A1", 1.0)
        .n("A2", 2.0)
        .n("A3", 3.0)
        .s("B1", "a")
        .s("B2", "b")
        .s("B3", "c");
    for (i, (name, text)) in rows.iter().enumerate() {
        let at = format!("Z{}", i + 1);
        s.case(
            &at,
            &format!("C{}", char::from(b'a' + i as u8)),
            text,
            &format!("one plain call of {name}, proven by the corpus: a control of the instrument"),
            "specs/0066 P2 group 1",
        );
    }
    s.done()
}

/// The rule sheets of rules.xlsx: one sheet to an item.
fn rules() -> Vec<Sheet> {
    let mut v = Vec::new();
    v.push(
        S::new("R1", "R1")
            .z(
                "ROUND(2.675,2)",
                "ROUND rounds to 15 significant digits, then half away from 0",
            )
            .z("ROUND(1250,-2)", "negative digits round to tens and up")
            .z(
                "ROUND(0.1+0.2,15)",
                "at 15 significant digits the 15-digit decimal is given (0063 G 1)",
            )
            .z(
                "ROUND(5,-2)",
                "a rounding to fewer digits than the first gives 0",
            )
            .done(),
    );
    v.push(
        S::new("R2", "R2")
            .z(
                "MOD(-1E-20,1)",
                "MOD is the exact remainder plus the divisor when the signs differ",
            )
            .z("MOD(5,0)", "a divisor of 0 is #DIV/0!")
            .done(),
    );
    let and_rule = "AND: an area skips texts and empty cells; a written text is a logical or #VALUE!; a missing argument is FALSE; the first error wins; no logical is #VALUE!";
    v.push(
        S::new("R3", "R3")
            .s("A1", "x")
            .b("A2", true)
            .z("AND(A1:A2)", and_rule)
            .z("AND(TRUE,)", and_rule)
            .z("AND(A1)", and_rule)
            .z("AND(FALSE,NA())", and_rule)
            .z(
                "AND(TRUE,IFERROR(A9,0))",
                "an empty value given by a function is skipped by AND (ruling B 5)",
            )
            .done(),
    );
    v.push(
        S::new("R4", "R4")
            .z(
                "NOT(\"true\")",
                "a text is read as a logical only when it is TRUE or FALSE, in any case",
            )
            .z(
                "NOT(\"1\")",
                "a text that is not TRUE or FALSE is #VALUE! as a logical",
            )
            .done(),
    );
    v.push(
        S::new("R5", "R5")
            .z(
                "IF(FALSE,1)",
                "IF with two arguments and a false condition gives FALSE",
            )
            .z("IF(TRUE,)", "a branch written empty is 0")
            .done(),
    );
    let choose = "CHOOSE's index is read as arithmetic reads it and truncated; outside 1 to the count #VALUE!; a value written empty is 0";
    v.push(
        S::new("R6", "R6")
            .z("CHOOSE(\"2\",\"a\",\"b\")", choose)
            .z("CHOOSE(2.9,\"a\",\"b\")", choose)
            .z("CHOOSE(3,\"a\",\"b\")", choose)
            .z("CHOOSE(1,,\"b\")", choose)
            .done(),
    );
    v.push(
        S::new("R7", "R7")
            .z(
                "IFERROR(A1,1)",
                "IFERROR of an empty cell gives an empty value, 0 as the formula's value",
            )
            .z(
                "\"x\"&IFERROR(A1,1)",
                "IFERROR's empty value is the empty text in &",
            )
            .done(),
    );
    let isn = "ISNUMBER of an area takes implicit intersection, and #VALUE! there is FALSE";
    v.push(
        S::new("R8", "R8")
            .s("A1", "a")
            .n("A2", 5.0)
            .s("A3", "b")
            .f("B2", "ISNUMBER(A1:A3)", isn)
            .f("B5", "ISNUMBER(A1:A3)", isn)
            .done(),
    );
    let ii = "implicit intersection: one column takes the own row, else #VALUE!; an area of rows and columns is #VALUE!";
    v.push(
        S::new("R10", "R10")
            .n("A1", 1.0)
            .n("A2", 7.0)
            .n("A3", 3.0)
            .f("B2", "A1:A3", ii)
            .f("B5", "A1:A3", ii)
            .f("D1", "A1:B2", ii)
            .z(
                "INDEX(7,0)",
                "an array in memory gives its top left (ruling B 5)",
            )
            .done(),
    );
    let mut r11 = S::new("R11", "R11");
    for at in ["A1", "A2", "A3", "B1", "B2", "B3", "C1", "C2", "C3"] {
        r11 = r11.n(at, 1.0);
    }
    v.push(
        r11.z(
            "SUM(A1:B2:C3)",
            "two areas of one sheet give the smallest area holding both",
        )
        .z(
            "SUM(A1:'R11 other'!B2)",
            "the own sheet unnamed against a named sheet is refused as range_operator (0065 H 1)",
        )
        .z(
            "SUM('R11'!A1:'R11 other'!B2)",
            "two named sheets that differ give #VALUE!",
        )
        .done(),
    );
    v.push(S::new("R11 other", "R11o").n("B2", 1.0).done());
    v.push(
        S::new("R12", "R12")
            .z("IF(TRUE,1,NOSUCHFN(1))", "a branch not taken is never reached")
            .z("_xlfn.CONCAT(\"a\",\"b\")", "a name with the _xlfn. prefix is outside the set and refused as function (ruling B 5)")
            .f("A1", "_xlfn.CONCAT(\"a\")", "a refused cell, read below")
            .f("B1", "A1+UndefinedName", "a refused cell is found when its value is used, so the reader of A1 is not refused as name (ruling B 5)")
            .z("IF(TRUE,1,DATEVALUE(\"5PM\"))", "a branch not taken is never reached, so a text the date reader refuses there is not read (ruling D 8)")
            .done(),
    );
    v.push(
        S::new("R13", "R13")
            .f("A1", "1/0", "an error cell read by the case below")
            .f("B1", "NA()", "an error cell read by the case below")
            .z(
                "SUM(A1:B1)",
                "the first error in reading order is the result",
            )
            .done(),
    );
    v.push(
        S::new("R14", "R14")
            .z("AVERAGE(1,)", "a missing argument is 0 to AVERAGE")
            .z("COUNTA(1,)", "COUNTA counts a missing argument")
            .z(
                "AVERAGE(IFERROR(A4,0),4)",
                "an empty value given by a function is skipped by AVERAGE",
            )
            .z(
                "SUBTOTAL(9,IFERROR(A4,0))",
                "an empty value given by a function is #VALUE! to SUBTOTAL (0063 K 1)",
            )
            .done(),
    );
    let c = |s: S| s.n("C1", 1.0).n("C2", 3.0).n("C3", 5.0).n("C4", 5.0);
    v.push(
        c(S::new("R15", "R15"))
            .z("LARGE(C1:C4,2.1)", "LARGE's k is rounded up")
            .z(
                "LARGE(7,1)",
                "a value written as the array is a list of one",
            )
            .z(
                "LARGE(NA(),1/0)",
                "an error in the array comes before an error in k",
            )
            .done(),
    );
    v.push(
        c(S::new("R16", "R16"))
            .n("G1", 0.3)
            .z(
                "RANK(\"3\",C1:C4)",
                "RANK's number is coerced as arithmetic coerces it",
            )
            .z("RANK(3,5)", "a ref that is not an area gives #VALUE!")
            .z("RANK(0.1+0.2,G1)", "numbers are compared exactly")
            .done(),
    );
    v.push(
        c(S::new("R17", "R17"))
            .n("H1", 100000001.0)
            .n("H2", 100000002.0)
            .n("H3", 100000003.0)
            .z(
                "SUBTOTAL(12,C1:C4)",
                "a function number outside 1 to 11 and 101 to 111 gives #VALUE!",
            )
            .z(
                "SUBTOTAL(2.9,C1:C4)",
                "the function number is truncated; COUNT counts numbers",
            )
            .z("SUBTOTAL(6,E1:E2)", "PRODUCT of no number is 0")
            .z("SUBTOTAL(7,C1)", "STDEV of fewer than 2 numbers is #DIV/0!")
            .z(
                "SUBTOTAL(9,5)",
                "an argument that is not an area gives #VALUE!",
            )
            .z(
                "SUBTOTAL(10,H1:H3)",
                "the variance is computed in one pass (Welford)",
            )
            .done(),
    );
    v.push(
        S::new("R18", "R18")
            .n("D1", 2.0)
            .n("D2", 3.0)
            .z(
                "SUMPRODUCT(3)",
                "a value written as an argument is an array of one",
            )
            .z(
                "SUMPRODUCT(\"a\")",
                "a text written as an argument counts as 0",
            )
            .z("SUMPRODUCT(D1:D2,)", "a missing argument gives #VALUE!")
            .done(),
    );
    v.push(
        S::new("R19", "R19")
            .b("A1", true)
            .n("A2", 1000.0)
            .z("COUNTIF(A1:A2,\"TRUE\")", "a criterion's text is read as TRUE or FALSE after a number")
            .z("COUNTIF(A1:A2,\"1,000\")", "a criterion text of two runs of digits goes to the date reader and is refused (ruling B 1)")
            .done(),
    );
    v.push(
        S::new("R20", "R20")
            .n("A1", 5.0)
            .z(
                "COUNTIF(A1:A4,\"<>5\")",
                "<> matches every cell its = does not, empty cells included",
            )
            .done(),
    );
    v.push(
        S::new("R21", "R21")
            .s("A1", "c")
            .n("A2", 5.0)
            .s("A3", "a")
            .z(
                "COUNTIF(A1:A3,\">B\")",
                "an ordering criterion of a text matches texts alone, case ignored",
            )
            .done(),
    );
    v.push(
        S::new("R22", "R22")
            .s("A1", "5")
            .n("A2", 5.0)
            .z(
                "COUNTIF(A1:A2,\"5*\")",
                "a text that reads as a number is still a text to a text criterion",
            )
            .done(),
    );
    v.push(
        S::new("R23", "R23")
            .f("A1", "NA()", "an error cell read by the cases below")
            .n("A2", 1.0)
            .z(
                "COUNTIF(A1:A2,\"#N/A\")",
                "an error criterion matches that error",
            )
            .z(
                "COUNTIF(A1:A2,\"<>1\")",
                "an error cell is matched by a <> criterion alone",
            )
            .done(),
    );
    let three = |s: S| {
        s.f("A2", "\"\"", "a cell holding the empty text")
            .n("A3", 1.0)
    };
    v.push(
        three(S::new("R24", "R24"))
            .z(
                "COUNTIF(A1:A3,\"\")",
                "\"\" matches an empty cell and a cell holding the empty text",
            )
            .done(),
    );
    v.push(
        three(S::new("R25", "R25"))
            .z("COUNTIF(A1:A3,\"=\")", "= alone matches empty cells only")
            .z(
                "COUNTIF(A1:A3,\"<>\")",
                "<> alone counts the empty text as not empty",
            )
            .done(),
    );
    v.push(
        three(S::new("R26", "R26"))
            .z(
                "COUNTIF(A1:A3,\"*\")",
                "* matches every text, the empty text included",
            )
            .done(),
    );
    v.push(
        S::new("R27", "R27")
            .n("A1", 1.0)
            .n("A2", 2.0)
            .n("A3", 0.0)
            .n("B1", 9.0)
            .n("B2", 2.0)
            .n("B3", 9.0)
            .f(
                "C2",
                "COUNTIF(A1:A3,B1:B3)",
                "a criterion that is an area takes one value by implicit intersection",
            )
            .z("COUNTIF(A1:A3,)", "a missing criterion is 0")
            .done(),
    );
    v.push(
        S::new("R28", "R28")
            .n("A1", 1.0)
            .n("A2", 2.0)
            .z(
                "SUMIF(5,\">0\")",
                "a criteria argument that is not an area gives #VALUE!",
            )
            .z(
                "SUMIF(A1:A2,\">0\",B1048576)",
                "a SUMIF sum area that would leave the sheet gives #VALUE!",
            )
            .done(),
    );
    v.push(
        S::new("R29", "R29")
            .n("A1", 1.0)
            .n("A2", 1.0)
            .n("A3", 1.0)
            .f(
                "C1",
                "COUNTIF(A:A,\"=\")",
                "cells past those in use are empty and counted when the criterion matches empty",
            )
            .done(),
    );
    v.push(
        S::new("R30", "R30")
            .s("A1", "5")
            .n("A2", 5.0)
            .z(
                "COUNTIF(A1:A2,\">0\")",
                "an ordering number criterion counts number cells only",
            )
            .z(
                "COUNTIF(A1:A2,\"=5\")",
                "= with a number counts a text that reads as that number",
            )
            .done(),
    );
    let tens = |s: S| s.n("A1", 10.0).n("A2", 20.0).n("A3", 30.0);
    v.push(
        tens(S::new("R31", "R31"))
            .z("INDEX(A1:A3,2.9)", "a picking number is truncated toward 0")
            .z("OFFSET(A1,1.9,0)", "a picking number is truncated toward 0")
            .done(),
    );
    v.push(
        S::new("R32", "R32")
            .n("A1", 1.0)
            .n("A2", 2.0)
            .s("A3", "x")
            .n("A4", 4.0)
            .z("MATCH(3,A1:A4)", "the approximate search is a binary search stepping down past values of another kind")
            .done(),
    );
    v.push(
        S::new("R33", "R33")
            .n("A1", 1.0)
            .s("A2", "1")
            .z(
                "MATCH(\"1\",A1:A2,0)",
                "an exact match is between values of the same kind alone",
            )
            .z(
                "MATCH(1,A1:A2,0)",
                "an exact match is between values of the same kind alone",
            )
            .done(),
    );
    v.push(
        tens(S::new("R34", "R34"))
            .z(
                "MATCH(25,A1:A3,0.5)",
                "MATCH's type is not truncated: 0.5 is 1",
            )
            .z("MATCH(A9,A1:A3,0)", "an empty value sought is #N/A")
            .z(
                "MATCH(1,A1:B3,0)",
                "an array of more than one row and column is #N/A",
            )
            .done(),
    );
    v.push(
        S::new("R35", "R35")
            .n("A1", 1.0)
            .n("B1", 2.0)
            .n("A2", 3.0)
            .n("B2", 4.0)
            .z(
                "SUM(INDEX(A1:B2,2))",
                "INDEX of a 2-D reference with no column gives a whole row",
            )
            .z("INDEX(A1:B2,-1,1)", "a negative row is #VALUE!")
            .z("INDEX(A1:B2,1,1,2)", "INDEX takes area 1 alone")
            .z("INDEX(7,1)", "a value is an array of one")
            .done(),
    );
    v.push(
        S::new("R36", "R36")
            .s("A1", "k")
            .s("A2", "m")
            .n("B2", 2.0)
            .z(
                "VLOOKUP(\"k\",A1:B2,2,FALSE)",
                "an empty cell found gives 0",
            )
            .z(
                "VLOOKUP(\"m\",A1:B2,2,)",
                "a missing fourth argument is FALSE",
            )
            .done(),
    );
    v.push(
        tens(S::new("R37", "R37"))
            .z("OFFSET(A1,0,0,0)", "a height of 0 is #REF!")
            .z("SUM(OFFSET(A3,0,0,-2))", "a negative height counts up")
            .z("OFFSET(5,0,0)", "an array of values is #VALUE!")
            .done(),
    );
    v.push(
        S::new("R38", "R38")
            .z("ROW(B2:C5)", "ROW of an area gives its top row")
            .z("COLUMN(B2:C5)", "COLUMN of an area gives its left column")
            .done(),
    );
    v.push(
        S::new("R39", "R39")
            .z("ROWS(5)", "ROWS of a value is 1")
            .done(),
    );
    v.push(
        S::new("R40", "R40")
            .n("A1", 1.0)
            .n("A2", -2.0)
            .n("A3", 3.0)
            .n("B1", 4.0)
            .n("B2", 5.0)
            .n("B3", 6.0)
            .z(
                "SUMPRODUCT((A1:A3>0)*B1:B3)",
                "an argument that would need array arithmetic is refused as array_argument",
            )
            .z(
                "SUMPRODUCT(-1,2*3)",
                "an argument that holds no reference is read",
            )
            .done(),
    );
    let d = |r: &str| r.to_string();
    v.push(
        S::new("R43", "R43")
            .z(
                "DATE(2020,-0.5,1)",
                &d("date arguments that are not whole are truncated toward 0"),
            )
            .done(),
    );
    v.push(
        S::new("R45", "R45")
            .z(
                "EOMONTH(DATE(1900,1,15),1)",
                "EDATE and EOMONTH take February 1900 as 29 days long",
            )
            .done(),
    );
    v.push(
        S::new("R46", "R46")
            .z(
                "EDATE(0,1)",
                "EDATE reads serial 0 of the 1900 system as 1899-12-31",
            )
            .done(),
    );
    v.push(
        S::new("R47", "R47")
            .z("EDATE(43845,TRUE)", "EDATE reads a boolean as a number")
            .z(
                "NETWORKDAYS(TRUE,7)",
                "NETWORKDAYS reads a boolean as a number",
            )
            .done(),
    );
    let hol = "NETWORKDAYS's holidays: a text in an area #VALUE!; one below 0 #NUM!; one value read as arithmetic";
    v.push(
        S::new("R48", "R48")
            .s("H1", "x")
            .z("NETWORKDAYS(43831,43861,H1:H2)", hol)
            .z("NETWORKDAYS(43831,43861,-1)", hol)
            .z(
                "NETWORKDAYS(\"2020-01-01\",\"2020-01-31\",\"2020-01-01\")",
                hol,
            )
            .done(),
    );
    v.push(
        S::new("R49", "R49")
            .z(
                "DATEVALUE(\"1900-02-29\")",
                "DATEVALUE reads 29 February 1900 as 60",
            )
            .done(),
    );
    let rd = "the text reader: a text outside the forms read that may be a date is refused; a read form that names no day is #VALUE!";
    v.push(
        S::new("R50", "R50")
            .z("DATEVALUE(\"5PM\")", rd)
            .z("DATEVALUE(\"2020-02-30\")", rd)
            .z("VALUE(\"1/2/2020\")", rd)
            .done(),
    );
    v.push(
        S::new("R51", "R51")
            .z(
                "LEFT(\"\u{1F600}x\",1)",
                "LEFT whose count ends inside a surrogate pair gives the text before the pair",
            )
            .done(),
    );
    v.push(
        S::new("R52", "R52")
            .z("VALUE(TRUE)", "VALUE of a boolean is #VALUE!")
            .z("VALUE(A7)", "VALUE of an empty value is 0")
            .done(),
    );
    let t3 = "TEXT of a text that reads as a number writes the number; another text is itself, refused under @; a boolean is its name; an empty value is 0";
    v.push(
        S::new("R53", "R53")
            .z("TEXT(\"5\",\"0.0\")", t3)
            .z("TEXT(\"abc\",\"0\")", t3)
            .z("TEXT(\"abc\",\"@\")", t3)
            .z("TEXT(TRUE,\"0\")", t3)
            .z("TEXT(A7,\"0\")", t3)
            .done(),
    );
    v.push(
        S::new("R54", "R54")
            .z(
                "TEXT(0.285,\"0%\")",
                "TEXT rounds a scaled number to 15 significant digits before the code's places",
            )
            .z(
                "TEXT(1/3,\"General\")",
                "General writes at most 11 characters",
            )
            .done(),
    );
    v.push(
        S::new("R55", "R55")
            .z(
                "TEXT(59,\"yyyy-mm-dd\")",
                "a date code with a serial below 61 in the 1900 system is refused",
            )
            .z("TEXT(61,\"mm hh\")", "an m before an hour field is a month")
            .z("TEXT(0.5,\"hh:mm:ss\")", "a time code writes the time")
            .done(),
    );
    v.push(
        S::new("R56", "R56")
            .z("PMT(0.1,0,100)", "PMT with 0 periods is #NUM!")
            .z(
                "PMT(-1,3,100)",
                "a PMT result that is not a finite number is #NUM!",
            )
            .done(),
    );
    v.push(
        S::new("R57", "R57")
            .z(
                "PMT(0.1,3,100,,2)",
                "PMT's type is 0 when it reads as 0, and 1 otherwise",
            )
            .z(
                "PMT(0.1,3,100,0,0.5)",
                "PMT's type is 0 when it reads as 0, and 1 otherwise",
            )
            .done(),
    );
    v.push(
        S::new("R58", "R58")
            .n("A1", 1.0)
            .n("A2", 2.0)
            .n("A3", 3.0)
            .n("D1", 2.0)
            .n("E1", 4.0)
            .n("F1", 6.0)
            .z(
                "SLOPE(A1:A3,D1:F1)",
                "SLOPE pairs two shapes with as many cells by place, row by row",
            )
            .z(
                "SLOPE(A1:A3,)",
                "an argument left out is an empty array of one, so the counts differ",
            )
            .done(),
    );
    v.push(
        S::new("R59", "R59")
            .z(
                "TEXT(5,\"\")",
                "TEXT with an empty format code gives what the renderer writes for an empty code",
            )
            .done(),
    );
    v.push(
        S::new("R60", "R60")
            .z("TEXT(43845.9999999,\"yyyy-mm-dd\")", "a serial within half a second of midnight is taken to the second before the date code is written")
            .z("TEXT(2958465.9999999,\"yyyy\")", "a serial that reaches the day after the last, taken to the second, is refused")
            .done(),
    );
    v.push(S::new("R61", "R61").z("PMT(0.0045,36,-25001)", "PMT computes the growth by exp_m1 of the periods times ln_1p of the rate (0065 V 3)").done());
    v.push(
        S::new("R62", "R62")
            .n("A1", 43845.0)
            .n("A2", 43846.0)
            .z(
                "COUNTIF(A1:A2,\"<=2020-01-15\")",
                "a criterion text that is a date is a number criterion",
            )
            .z(
                "COUNTIF(A1:A2,\"15 Jan*\")",
                "a criterion text that may be a date but is not read is refused",
            )
            .done(),
    );
    let dm = "a day-month text whose day is not of the month in today's year, or with a year, is refused";
    v.push(
        S::new("R73", "R73")
            .z("DATEVALUE(\"30 Feb\")", dm)
            .z("DATEVALUE(\"Feb 32\")", dm)
            .z("DATEVALUE(\"Jan 2020\")", dm)
            .done(),
    );
    let ty = "a day-month text takes today's year; the forms with no space and with - are read";
    v.push(
        S::new("R74", "R74")
            .z("DATEVALUE(\"1Jan\")=DATE(YEAR(TODAY()),1,1)", ty)
            .z("DATEVALUE(\"Jan-1\")=DATE(YEAR(TODAY()),1,1)", ty)
            .done(),
    );
    let sp = "a space beside the dash, or two dashes, is no form and is refused";
    v.push(
        S::new("R75", "R75")
            .z("DATEVALUE(\"1 - Jan\")", sp)
            .z("DATEVALUE(\"Jan- 1\")", sp)
            .z("DATEVALUE(\"1--Jan\")", sp)
            .done(),
    );
    v.push(
        S::new("R86", "R86")
            .z("0^0", "0^0 is #NUM!")
            .z("0^-1", "0 to a negative power is #DIV/0!")
            .z(
                "(-8)^(1/3)",
                "a negative number to a fractional power is #NUM!",
            )
            .z(
                "+\"a\"",
                "the prefix + returns its operand unchanged, a text included",
            )
            .z(
                "\"a\"+NA()",
                "an operand's coercion error counts as its own, the left first",
            )
            .z("A1", "a formula whose value is an empty cell's gives 0")
            .z("#REF!A1", "a deleted sheet's reference is #REF!")
            .done(),
    );
    let general = "a number made a text in General form: 15 significant digits, fixed from exponent -9 to 14, negative zero 0";
    let rdr = "the number reader takes spaces, a sign, a point, an exponent and %, and no separator, currency or parentheses";
    let cmp = "two numbers compare exactly as doubles; two texts by Unicode lower case";
    let long: String = "a".repeat(32767);
    let mut r87 = S::new("R87", "R87")
        .z("\"x\"&1/3", general)
        .z("\"x\"&1E15", general)
        .z("\"x\"&(0*-1)", general)
        .z("\" 1.5 \"+0", rdr)
        .z("\"1e2\"+0", rdr)
        .z("\"50%\"+0", rdr)
        .z("\"(1)\"+0", rdr)
        .z("\"$1\"+0", rdr)
        .z("\"a\"=\"A\"", cmp)
        .z("\"b\">\"A\"", cmp)
        .z("(0.1+0.2)=0.3", cmp)
        .z("0.1+0.2=0.3", cmp);
    r87.put("A1", Content::Value(V::S(long)));
    v.push(
        r87.z(
            "A1&\"x\"",
            "a text over 32767 UTF-16 units made by & is #VALUE!",
        )
        .done(),
    );
    v
}

/// R44 and the unit tests' cases in the 1904 system.
fn system_1904() -> Book {
    let mut b = Book::new("functions-1904.xlsx", Group::Function);
    b.date1904 = true;
    b.sheets.push(
        S::new("R44", "R44")
            .z(
                "DATE(120,1,1)",
                "in the 1904 system a year from 0 to 1899 is added to 1900",
            )
            .z(
                "DATE(1903,12,31)",
                "in the 1904 system a date before 1904-01-01 is #NUM!",
            )
            .done(),
    );
    b.sheets.extend(unit_sheets(true).0);
    b
}

/// The names and tables of R63 to R72 and R76, and R41's merged range. The
/// list's names N1 to N17 are Nest1 to Nest17 here: N1 is a cell's
/// reference, which no name may be.
/// R71's rule since specs/0066 ruling G 4.
const IN_WORKBOOK_NAME: &str =
    "a name inside a workbook name's text is looked up among the workbook's names alone";

/// R72's rule since specs/0066 ruling G 5.
const REDUCED_IN_NAME: &str =
    "inside a name's text an area reduced to one value is refused as name_area";

fn names_tables() -> Book {
    let mut b = Book::new("names-tables.xlsx", Group::Rule);
    let mut s1 = S::new("Sheet1", "R63")
        .s("A1", "Qty")
        .s("B1", "Price")
        .n("A2", 5.0)
        .n("A3", 7.0)
        .n("A4", 9.0)
        .n("B2", 10.0)
        .n("B3", 20.0)
        .n("B4", 30.0)
        .n("E1", 1.0)
        .n("E2", 2.0)
        .n("E3", 3.0)
        .n("G2", 7.0);
    let depth = "names nest 16 deep; a 17th is refused; a name on a cycle is refused when reached";
    let forms = "the table forms the corpus does not hold";
    let merged = "an area that is exactly a merged range is read as any area: implicit intersection, #VALUE! outside its rows and columns";
    let any_case = "names, table names and columns match in any case";
    let cases: [(&str, &str, &str, &str); 19] = [
        ("R63a", "J10", "Nest2", depth),
        ("R63b", "J11", "Nest1", depth),
        ("R63c", "J12", "IF(TRUE,1,Loop)", depth),
        (
            "R64a",
            "J13",
            "SUM(Sheet1!Sales)",
            "a qualified name the caller does not give is #NAME?, even a table's name",
        ),
        (
            "R65a",
            "J14",
            "ROWS(Sales[[#Headers],[#Data]])",
            "two special items together are refused as table",
        ),
        (
            "R66a",
            "D3",
            "Sales[@]",
            "this row from a cell outside the table's columns is #VALUE!",
        ),
        ("R69a", "J15", "rate*2", any_case),
        ("R69b", "J16", "SUM(sales[QTY])", any_case),
        (
            "R70a",
            "H2",
            "PrevCol",
            "a relative name is read from A1 and wraps at the grid's edge",
        ),
        ("R71a", "J1", "Y", IN_WORKBOOK_NAME),
        ("R72a", "F2", "Dbl", REDUCED_IN_NAME),
        ("R76a", "J20", "ROWS(Sales[#All])", forms),
        ("R76b", "J21", "ROWS(Sales[#Data])", forms),
        ("R76c", "J22", "SUM(Sales[[#Data],[Qty]])", forms),
        ("R76d", "J23", "SUM(Sales[[#All],[Qty]])", forms),
        ("R76e", "J24", "SUM(Sales[[Qty]:[Price]])", forms),
        ("R41a", "D5", "Sheet2!A1:B2", merged),
        ("R41b", "C2", "Sheet2!A1:B2", merged),
        (
            "R41c",
            "D6",
            "Sheet2!A1:B3",
            "one row more is not the merged range",
        ),
    ];
    for (id, at, text, rule) in cases {
        s1.case(at, id, text, rule, "list");
    }
    let mut s2 = S::new("Sheet2", "R67").s("A1", "m");
    s2.case(
        "B3",
        "R67a",
        "Sales[@Qty]",
        "this row of a table on another sheet is #VALUE!",
        "list",
    );
    s2.case("J1", "R71b", "Y", IN_WORKBOOK_NAME, "list");
    b.sheets = vec![s1.done(), s2.done()];
    let mut names: Vec<(String, String, Option<String>)> = Vec::new();
    for k in 1..17 {
        names.push((format!("Nest{k}"), format!("Nest{}", k + 1), None));
    }
    names.push(("Nest17".into(), "1".into(), None));
    names.push(("Loop".into(), "Loop".into(), None));
    names.push(("Rate".into(), "2".into(), None));
    names.push(("PrevCol".into(), "Sheet1!XFD1".into(), None));
    names.push(("X".into(), "1".into(), Some("Sheet1".into())));
    names.push(("X".into(), "2".into(), Some("Sheet2".into())));
    names.push(("Y".into(), "X*10".into(), None));
    names.push(("Dbl".into(), "Sheet1!$E$1:$E$3*2".into(), None));
    b.names = names;
    b.tables.push(TableDef {
        sheet: 0,
        area: "A1:B4".into(),
        name: "Sales".into(),
        columns: vec!["Qty".into(), "Price".into()],
    });
    b.merges.push((1, "A1:B2".into()));
    b
}

/// R42's SUBTOTAL cases (the list's case): C1:C4 = 1, 2, 3, 4 with row 3
/// hidden by a filter that holds a criterion, and again hidden by hand.
fn filter() -> Book {
    let mut b = Book::new("rules-filter.xlsx", Group::Rule);
    let sheet = |name: &str, suffix: &str| {
        let mut s = S::new(name, "R42")
            .n("C1", 1.0)
            .n("C2", 2.0)
            .n("C3", 3.0)
            .n("C4", 4.0);
        s.case(
            "E1",
            &format!("R42a{suffix}"),
            "SUBTOTAL(9,C1:C4)",
            "SUBTOTAL 9 skips a row hidden by a filter that holds a criterion; a row hidden by hand is summed",
            "list",
        );
        s.case(
            "E2",
            &format!("R42b{suffix}"),
            "SUBTOTAL(109,C1:C4)",
            "SUBTOTAL 109 skips rows hidden by a filter or by hand",
            "list",
        );
        s.done()
    };
    b.sheets.push(sheet("filtered", ""));
    b.sheets.push(sheet("hand", "h"));
    b.hidden_rows.push((0, 3));
    b.hidden_rows.push((1, 3));
    b.filter = Some((0, "C1:C4".into()));
    b.substs.push(Subst {
        part: Part::Sheet(0),
        what: "sheet:autoFilter-criterion",
        from: "<autoFilter ref=\"C1:C4\"/>".into(),
        to: "<autoFilter ref=\"C1:C4\"><filterColumn colId=\"0\"><filters><filter val=\"2\"/><filter val=\"4\"/></filters></filterColumn></autoFilter>".into(),
    });
    b
}

/// The files Excel itself would not write (rulings A 3, B 2), one case to
/// a file.
fn eye() -> Vec<Book> {
    let one = |file: &str, item: &str, text: &str, rule: &str| {
        single(file, Group::Eye, S::new("Sheet1", item).z(text, rule))
    };
    let mut v = vec![
        one(
            "eye-R9.xlsx",
            "R9",
            "ABS(1,2)",
            "an argument count outside a function's limits is refused, not an error value",
        ),
        one(
            "eye-R38c.xlsx",
            "R38",
            "ROW(5)",
            "ROW of a value is #VALUE!",
        ),
        one(
            "eye-R86-error.xlsx",
            "R86",
            "#FOO!",
            "an error literal outside the fifteen is #NAME? (the parser reads only the fifteen)",
        ),
        one(
            "eye-R86-number.xlsx",
            "R86",
            "1E999",
            "a number literal too large for a double is #NUM!",
        ),
    ];
    // Their ids must not meet the other R38 and R86 cases.
    for (b, suffix) in v.iter_mut().zip(["", "c", "e", "n"]) {
        for (_, c) in b.sheets[0].cells.iter_mut() {
            if let Content::Formula(f) = c {
                f.id = format!("{}{}x", f.item, suffix);
            }
        }
    }
    let mut r68 = single(
        "eye-R68.xlsx",
        Group::Eye,
        S::new("Sheet1", "R68").s("A1", "a").s("B1", "b").z(
            "ROWS(Empty)",
            "a table with no data rows gives #REF! for its data",
        ),
    );
    r68.tables.push(TableDef {
        sheet: 0,
        area: "A1:B2".into(),
        name: "Empty".into(),
        columns: vec!["a".into(), "b".into()],
    });
    r68.substs.push(Subst {
        part: Part::Table1,
        what: "table:no-data-row",
        from: "ref=\"A1:B2\" totalsRowShown".into(),
        to: "ref=\"A1:B1\" totalsRowShown".into(),
    });
    r68.substs.push(Subst {
        part: Part::Table1,
        what: "table:no-data-row-filter",
        from: "<autoFilter ref=\"A1:B2\"/>".into(),
        to: "<autoFilter ref=\"A1:B1\"/>".into(),
    });
    v.push(r68);
    v
}

fn cell_formula(id: &str, text: &str, rule: &str) -> Content {
    Content::Formula(Formula {
        id: id.into(),
        item: super::item_of(id),
        text: text.into(),
        rule: rule.into(),
        source: "list".into(),
    })
}

fn sheet_of(name: &str, cells: Vec<(&str, Content)>) -> Sheet {
    Sheet {
        name: name.into(),
        cells: cells.into_iter().map(|(a, c)| (a.to_string(), c)).collect(),
    }
}

fn num(x: f64) -> Content {
    Content::Value(V::N(x))
}

/// The cases in a file of their own (ruling A 4): the cycle files, opened
/// with alerts off (C 6), and the files whose case is a prompt, opened with
/// alerts on (D 2).
fn alone() -> Vec<Book> {
    let cyc = "Excel finds a cycle by what the evaluation reads; a true cycle is left refused";
    let mut v = Vec::new();
    let mut c = Book::new("cycle-R79c.xlsx", Group::Cycle);
    c.sheets.push(sheet_of(
        "Sheet1",
        vec![
            ("C1", num(1.0)),
            ("C2", num(1.0)),
            ("C3", num(1.0)),
            ("C4", num(1.0)),
            ("C5", cell_formula("R79c", "SUM(C1:C5)", cyc)),
        ],
    ));
    v.push(c);
    let mut d = Book::new("cycle-R79d.xlsx", Group::Cycle);
    d.sheets.push(sheet_of(
        "Sheet1",
        vec![
            ("A1", cell_formula("R79d", "B1", cyc)),
            ("B1", cell_formula("R79d2", "A1", cyc)),
        ],
    ));
    v.push(d);
    let mut f = Book::new("cycle-R79f.xlsx", Group::Cycle);
    f.sheets.push(sheet_of(
        "Sheet1",
        vec![
            (
                "A1",
                cell_formula(
                    "R79f",
                    "INDEX(A1:A2,2)",
                    "in a component with a true cycle, the cells that can be computed are",
                ),
            ),
            (
                "A2",
                cell_formula(
                    "R79f2",
                    "3*1",
                    "in a component with a true cycle, the cells that can be computed are",
                ),
            ),
            ("A3", cell_formula("R79f3", "A3+1", cyc)),
            (
                "C1",
                cell_formula(
                    "R79f4",
                    "A3*2",
                    "a reader of a cell left on a cycle is stale",
                ),
            ),
        ],
    ));
    v.push(f);
    let mut r82 = Book::new("prompt-R82.xlsx", Group::Prompt);
    r82.sheets.push(sheet_of("Sheet1", vec![("A1", num(5.0))]));
    r82.edits.push((
        "Sheet1".into(),
        "B1".into(),
        To::Formula("INDIRECT(\"A1\")".into()),
    ));
    r82.extra.push((
        "Sheet1".into(),
        "B1".into(),
        "R82a".into(),
        "a new formula the call cannot compute is written with no value and the flag is set".into(),
    ));
    v.push(r82);
    let mut r83 = Book::new("prompt-R83.xlsx", Group::Prompt);
    r83.sheets.push(sheet_of(
        "Sheet1",
        vec![
            ("A1", num(5.0)),
            (
                "C1",
                cell_formula(
                    "R83b",
                    "A1+1",
                    "a formula of the chain the edit does not feed keeps its value",
                ),
            ),
        ],
    ));
    r83.chain = vec!["C1".into()];
    r83.first_pass = false;
    r83.given = vec![(0, "C1".into(), V::N(6.0))];
    r83.edits
        .push(("Sheet1".into(), "B1".into(), To::Formula("A1*2".into())));
    r83.extra.push((
        "Sheet1".into(),
        "B1".into(),
        "R83a".into(),
        "a new formula with its value: the chain is dropped, the flag is not set, and the file opens with no repair".into(),
    ));
    v.push(r83);
    v
}

/// Control 3 of specs/0065's P4b (ruling U 4), for R84 and R85: Sheet1 the
/// schedule with its payment by PMT, Sheet2 the payment as the number
/// emend-calc computes, Sheet3 sums and differences near 0. The edit raises
/// the principal by 1 on both schedules.
fn control_3() -> Book {
    let rate = 0.0045;
    let periods = 36u32;
    let principal = 25000.0;
    let payment = {
        let f = emend_calc::parser::parse(&format!("PMT({rate:?},{periods},-{principal:?})"))
            .expect("the payment parses");
        struct None_;
        impl emend_calc::eval::Cells for None_ {
            fn value(&mut self, _: &emend_calc::eval::Cell) -> Option<emend_calc::value::Value> {
                None
            }
        }
        match emend_calc::eval::evaluate(&f, &mut None_) {
            Ok(emend_calc::value::Value::Number(n)) => n,
            _ => panic!("the payment is a number"),
        }
    };
    let mut b = Book::new("recalc-R84.xlsx", Group::Recalc);
    for (sheet, by_function) in [("Sheet1", true), ("Sheet2", false)] {
        let tag = if by_function { "p" } else { "q" };
        let mut cells: Vec<(String, Content)> = vec![
            ("B1".into(), num(rate)),
            ("B2".into(), num(f64::from(periods))),
            ("B3".into(), num(principal)),
        ];
        let rule = "whose side of last digits Excel falls on after the same edit (0065 T 10)";
        let mut k = 0u32;
        let mut case = |text: String| {
            k += 1;
            cell_formula(&format!("R84{tag}{k:03}"), &text, rule)
        };
        cells.push((
            "B4".into(),
            if by_function {
                case("PMT(B1,B2,-B3)".into())
            } else {
                num(payment)
            },
        ));
        for p in 0..periods {
            let row = 6 + p;
            cells.push((format!("A{row}"), num(f64::from(p + 1))));
            cells.push((
                format!("B{row}"),
                case(if p == 0 {
                    "B3".into()
                } else {
                    format!("E{}", row - 1)
                }),
            ));
            cells.push((format!("C{row}"), case(format!("B{row}*$B$1"))));
            cells.push((format!("D{row}"), case(format!("$B$4-C{row}"))));
            cells.push((format!("E{row}"), case(format!("B{row}-D{row}"))));
        }
        b.sheets.push(Sheet {
            name: sheet.into(),
            cells,
        });
        b.edits
            .push((sheet.into(), "B3".into(), To::Number(principal + 1.0)));
    }
    let near = [
        "0.1+0.2-0.3",
        "(0.1+0.2)-0.3",
        "0.1+(0.2-0.3)",
        "0.3-(0.1+0.2)",
        "0.3-0.1-0.2",
        "1-0.9-0.1",
        "1.1-1-0.1",
        "0.7+0.1-0.8",
        "100.1-100-0.1",
        "A1+B1-C1",
        "(A1+B1)-C1",
        "A1+(B1-C1)",
        "C1-A1-B1",
        "C1-(A1+B1)",
    ];
    let mut cells: Vec<(String, Content)> = vec![
        ("A1".into(), num(0.1)),
        ("B1".into(), num(0.2)),
        ("C1".into(), num(0.3)),
    ];
    for (i, text) in near.iter().enumerate() {
        cells.push((
            format!("E{}", i + 2),
            cell_formula(
                &format!("R85{}", char::from(b'a' + i as u8)),
                text,
                "a sum or difference near 0 is the IEEE result; LibreOffice gives 0 for most (0065 V 8)",
            ),
        ));
    }
    b.sheets.push(Sheet {
        name: "Sheet3".into(),
        cells,
    });
    b
}

/// The recalculation cases (spec group 3, and R42's shared formula, R77,
/// R78, R80, R81).
fn recalc() -> Vec<Book> {
    let mut v = Vec::new();
    let one = |file: &str, cells: Vec<(&str, Content)>, edits: Vec<(&str, To)>| {
        let mut b = Book::new(file, Group::Recalc);
        b.sheets.push(sheet_of("Sheet1", cells));
        b.edits = edits
            .into_iter()
            .map(|(c, t)| ("Sheet1".to_string(), c.to_string(), t))
            .collect();
        b
    };
    let chain =
        "the edit feeds the readers of the edited cell by the graph's edges, at any distance";
    v.push(one(
        "recalc-chain.xlsx",
        vec![
            ("A1", num(5.0)),
            ("B1", cell_formula("G1a", "A1*2", chain)),
            ("C1", cell_formula("G1b", "B1+1", chain)),
            ("D1", cell_formula("G1c", "C1*C1", chain)),
            (
                "E1",
                cell_formula(
                    "G1d",
                    "A2+1",
                    "a formula the edit does not feed keeps its value",
                ),
            ),
        ],
        vec![("A1", To::Number(6.0))],
    ));
    let mut name = one(
        "recalc-name.xlsx",
        vec![
            ("A1", num(100.0)),
            ("E1", num(0.5)),
            (
                "B1",
                cell_formula(
                    "G2a",
                    "A1*Rate",
                    "a formula that reads a name is fed by an edit of the cell the name refers to",
                ),
            ),
        ],
        vec![("E1", To::Number(0.25))],
    );
    name.names.push(("Rate".into(), "Sheet1!$E$1".into(), None));
    v.push(name);
    let mut table = one(
        "recalc-table.xlsx",
        vec![
            ("A1", Content::Value(V::S("Qty".into()))),
            ("B1", Content::Value(V::S("Price".into()))),
            ("A2", num(1.0)),
            ("A3", num(2.0)),
            ("A4", num(3.0)),
            ("B2", num(10.0)),
            ("B3", num(20.0)),
            ("B4", num(30.0)),
            (
                "D1",
                cell_formula(
                    "G3a",
                    "SUM(Sales[Qty])",
                    "a formula that reads a table column is fed by an edit of the column",
                ),
            ),
            (
                "D2",
                cell_formula(
                    "G3b",
                    "SUMPRODUCT(Sales[Qty],Sales[Price])",
                    "a formula that reads a table column is fed by an edit of the column",
                ),
            ),
        ],
        vec![("A3", To::Number(8.0))],
    );
    table.tables.push(TableDef {
        sheet: 0,
        area: "A1:B4".into(),
        name: "Sales".into(),
        columns: vec!["Qty".into(), "Price".into()],
    });
    v.push(table);
    let shared = "a shared member's text is its master's moved by its offset (P4a rule 8)";
    let mut sh = one(
        "recalc-shared.xlsx",
        vec![
            ("A1", num(1.0)),
            ("A2", num(5.0)),
            ("A3", num(7.0)),
            ("B1", cell_formula("R42s1", "A1*2", shared)),
            ("B2", cell_formula("R42s2", "A2*2", shared)),
            ("B3", cell_formula("R42s3", "A3*2", shared)),
        ],
        vec![("A2", To::Number(6.0))],
    );
    for c in ["B1", "B2", "B3"] {
        sh.no_self.push(("Sheet1".into(), c.into()));
    }
    for (c, x) in [("A1", 1.0), ("A2", 5.0), ("A3", 7.0)] {
        sh.seed.push(("Sheet1".into(), c.into(), V::N(x)));
    }
    sh.substs.push(Subst {
        part: Part::Sheet(0),
        what: "sheet:shared-formula",
        from: "<f>A1*2</f>".into(),
        to: "<f t=\"shared\" ref=\"B1:B3\" si=\"0\">A1*2</f>".into(),
    });
    for f in ["A2*2", "A3*2"] {
        sh.substs.push(Subst {
            part: Part::Sheet(0),
            what: "sheet:shared-member",
            from: format!("<f>{f}</f>"),
            to: "<f t=\"shared\" si=\"0\"/>".into(),
        });
    }
    v.push(sh);
    let cyc = "a component the graph marks as a cycle is computed by what it reads";
    let mut cells = vec![("A1", num(1.0))];
    let rows = ["A2", "A3", "A4", "A5"];
    let ids = ["G4a", "G4b", "G4c", "G4d"];
    for (at, id) in rows.iter().zip(ids) {
        cells.push((*at, cell_formula(id, "INDEX(A$1:A$5,ROW()-1)+1", cyc)));
    }
    v.push(one(
        "recalc-cycle.xlsx",
        cells,
        vec![("A1", To::Number(10.0))],
    ));
    let mut nocache = one(
        "recalc-nocache.xlsx",
        vec![
            ("A1", num(5.0)),
            (
                "B1",
                cell_formula(
                    "G5a",
                    "A1*2",
                    "a formula with no cached value that the edit feeds is computed and written",
                ),
            ),
            (
                "C1",
                cell_formula(
                    "G5b",
                    "B1+1",
                    "a formula with no cached value that the edit feeds is computed and written",
                ),
            ),
        ],
        vec![("A1", To::Number(6.0))],
    );
    nocache.uncache = vec![(0, "B1".into())];
    v.push(nocache);
    let mut chain_drop = one(
        "recalc-chain-dropped.xlsx",
        vec![
            ("A1", num(5.0)),
            (
                "B1",
                cell_formula(
                    "G6a",
                    "A1*2",
                    "a formula the edit does not feed keeps its value when the chain is dropped",
                ),
            ),
            (
                "C1",
                cell_formula(
                    "G6b",
                    "B1+1",
                    "a formula replaced by a value drops the chain",
                ),
            ),
        ],
        vec![("C1", To::Number(3.0))],
    );
    chain_drop.chain = vec!["B1".into(), "C1".into()];
    chain_drop.first_pass = false;
    chain_drop.given = vec![(0, "B1".into(), V::N(10.0)), (0, "C1".into(), V::N(11.0))];
    v.push(chain_drop);
    v.push(one(
        "recalc-R77.xlsx",
        vec![
            ("A1", num(1.0)),
            (
                "B1",
                cell_formula("R77a", "A1*2", "a cell OFFSET reaches is not an edge"),
            ),
            (
                "C1",
                cell_formula(
                    "R77b",
                    "OFFSET(B1,0,0)+1",
                    "a formula calling OFFSET is fed by every edit",
                ),
            ),
        ],
        vec![("A1", To::Number(5.0))],
    ));
    // No date is given to this file's calls (the list's case), so TODAY()
    // is refused; the edit of E1 feeds B1 as every edit does.
    let mut r78 = one(
        "recalc-R78.xlsx",
        vec![
            ("E1", num(0.0)),
            (
                "B1",
                cell_formula(
                    "R78b",
                    "TODAY()",
                    "with no date given TODAY() is refused, and is fed by every edit",
                ),
            ),
            (
                "A1",
                cell_formula(
                    "R78a",
                    "IF(TRUE,1,B1)",
                    "a cell with an edge to a refused cell is stale even when the evaluation would not read it",
                ),
            ),
        ],
        vec![("E1", To::Number(1.0))],
    );
    r78.no_today = true;
    v.push(r78);
    let mut r80 = one(
        "recalc-R80.xlsx",
        vec![
            ("A1", num(5.0)),
            (
                "B1",
                cell_formula(
                    "R80a",
                    "INDIRECT(\"A1\")*2",
                    "a kept formula of the every-edit list is stale and sets the flag",
                ),
            ),
            (
                "C1",
                cell_formula(
                    "R80b",
                    "OFFSET(A1,0,0)*2",
                    "a formula calling OFFSET is fed by every edit",
                ),
            ),
            (
                "D1",
                cell_formula(
                    "R80c",
                    "N+1",
                    "a formula that reads a name whose text calls OFFSET is fed by every edit",
                ),
            ),
        ],
        vec![("A1", To::Number(6.0))],
    );
    r80.names
        .push(("N".into(), "OFFSET(Sheet1!$A$1,0,0)".into(), None));
    v.push(r80);
    v.push(one(
        "recalc-R81.xlsx",
        vec![
            ("C1", num(0.0)),
            (
                "B1",
                cell_formula(
                    "R81a",
                    "IF(C1>0,A1,1)",
                    "an empty result is written as the number 0",
                ),
            ),
        ],
        vec![("C1", To::Number(1.0))],
    ));
    // R79 a, b and e (the design note: "the other R79 cases"); the case
    // values are the list's after the edits.
    let graph =
        "Excel finds a cycle by what the evaluation reads: a component the graph marks is computed";
    let mut r79 = one(
        "recalc-R79.xlsx",
        vec![
            ("B3", num(6.0)),
            ("B1", cell_formula("R79a", "INDEX(B1:B3,3)", graph)),
            ("A1", num(0.0)),
            (
                "A2",
                cell_formula("R79b", "INDEX(A$1:A$5,ROW()-1)+1", graph),
            ),
            (
                "A3",
                cell_formula("R79b2", "INDEX(A$1:A$5,ROW()-1)+1", graph),
            ),
            (
                "A4",
                cell_formula("R79b3", "INDEX(A$1:A$5,ROW()-1)+1", graph),
            ),
            (
                "A5",
                cell_formula("R79b4", "INDEX(A$1:A$5,ROW()-1)+1", graph),
            ),
            ("D1", cell_formula("R79e", "IF(TRUE,1,D1)", graph)),
        ],
        vec![
            ("B3", To::Number(7.0)),
            ("A1", To::Number(1.0)),
            ("D1", To::Formula("IF(TRUE,1,D1)".into())),
        ],
    );
    r79.first_pass = true;
    v.push(r79);
    v.push(control_3());
    v
}

/// Every book of the set, in the order written.
pub fn books() -> Vec<Book> {
    let mut v = Vec::new();
    let mut functions = Book::new("functions.xlsx", Group::Function);
    functions.sheets = heads();
    functions.sheets.push(controls());
    functions.sheets.extend(unit_sheets(false).0);
    let function_probes = probes_of(&mut functions);
    v.push(functions);
    v.push(system_1904());
    let mut rules_book = Book::new("rules.xlsx", Group::Rule);
    rules_book.sheets = rules();
    let rule_probes = probes_of(&mut rules_book);
    v.push(rules_book);
    v.push(names_tables());
    v.push(filter());
    v.extend(eye());
    v.extend(alone());
    v.extend(recalc());
    v.extend(function_probes);
    v.extend(rule_probes);
    v.extend(round_two());
    v
}

/// The ten sheets of round 1 whose formulas Excel removed on repair
/// (specs/0066 rulings F 4 and G 7; the design note's item b): each of
/// their cases goes in a probe workbook of its own.
pub const PROBED: [(&str, &str); 10] = [
    ("functions.xlsx", "F06 t-ev"),
    ("functions.xlsx", "F12 t-aggregate"),
    ("functions.xlsx", "F14 t-criteria"),
    ("functions.xlsx", "F18 t-lookup"),
    ("rules.xlsx", "R14"),
    ("rules.xlsx", "R16"),
    ("rules.xlsx", "R17"),
    ("rules.xlsx", "R28"),
    ("rules.xlsx", "R37"),
    ("rules.xlsx", "R86"),
];

/// Takes the probed sheets out of `book`: each case of them in a workbook
/// `probe-<case>.xlsx` of its own, one sheet named as its sheet was,
/// holding that sheet's inputs and the one case. A test grid's error cell,
/// a case of its own, is an input of the sheet's other probes
/// ([`Content::Input`]), so that no probe reads another case's formula.
pub fn probes_of(book: &mut Book) -> Vec<Book> {
    let probed = |name: &str| PROBED.contains(&(book.file.as_str(), name));
    let (taken, kept): (Vec<Sheet>, Vec<Sheet>) = std::mem::take(&mut book.sheets)
        .into_iter()
        .partition(|s| probed(&s.name));
    book.sheets = kept;
    let mut v = Vec::new();
    for sheet in taken {
        for (at, c) in &sheet.cells {
            let Content::Formula(f) = c else { continue };
            let mut b = Book::new(&format!("probe-{}.xlsx", f.id), Group::Probe);
            b.sheets.push(Sheet {
                name: sheet.name.clone(),
                cells: sheet
                    .cells
                    .iter()
                    .filter_map(|(a, c)| match c {
                        _ if a == at => Some((a.clone(), c.clone())),
                        Content::Value(_) => Some((a.clone(), c.clone())),
                        Content::Formula(g) if g.source.ends_with(" grid") => {
                            Some((a.clone(), Content::Input(g.text.clone())))
                        }
                        _ => None,
                    })
                    .collect(),
            });
            v.push(b);
        }
    }
    v
}

/// The probed sheets as they were before [`probes_of`]: file and sheet.
pub fn probed_sheets() -> Vec<(String, Sheet)> {
    let mut v = Vec::new();
    for sheet in unit_sheets(false).0 {
        v.push(("functions.xlsx".to_string(), sheet));
    }
    for sheet in rules() {
        v.push(("rules.xlsx".to_string(), sheet));
    }
    v.retain(|(file, sheet)| PROBED.contains(&(file.as_str(), sheet.name.as_str())));
    v
}

/// The new probes of round 2 (specs/0066 rulings G 3 to G 6, as the design
/// note's item a proposes), each a probe workbook.
pub fn round_two() -> Vec<Book> {
    let mut v = Vec::new();
    // G 3, R41: the corpus's shape in fiction: a formula outside the
    // range's rows and columns naming exactly a merged range, on its own
    // sheet and on another.
    let merged = "an area that is exactly a merged range is read as any area: implicit intersection, #VALUE! outside its rows and columns";
    let mut b = Book::new("probe-R41.xlsx", Group::Probe);
    b.sheets.push(sheet_of(
        "Sheet1",
        vec![
            ("A1", Content::Value(V::S("m".into()))),
            ("D5", cell_formula("R41d", "A1:B2", merged)),
        ],
    ));
    b.sheets.push(sheet_of(
        "Sheet2",
        vec![("D5", cell_formula("R41e", "Sheet1!A1:B2", merged))],
    ));
    b.merges.push((0, "A1:B2".into()));
    v.push(b);
    // G 4, R71: a sheet's name inside a sheet's name's text, called from
    // its sheet and from another.
    let in_sheet_name = "a name inside a sheet's name's text is looked up from that sheet, its names before the workbook's";
    let mut b = Book::new("probe-R71.xlsx", Group::Probe);
    b.sheets.push(sheet_of(
        "Sheet1",
        vec![("A1", cell_formula("R71c", "Z", in_sheet_name))],
    ));
    b.sheets.push(sheet_of(
        "Sheet2",
        vec![("A1", cell_formula("R71d", "Sheet1!Z", in_sheet_name))],
    ));
    b.names = vec![
        ("Z".into(), "X*10".into(), Some("Sheet1".into())),
        ("X".into(), "1".into(), Some("Sheet1".into())),
        ("X".into(), "2".into(), Some("Sheet2".into())),
    ];
    v.push(b);
    // G 5, R72: a name whose whole text is a reference, from inside and
    // outside the area's rows.
    let whole = "a name whose whole text is a reference gives its area; outside an array place it takes one cell by implicit intersection";
    let mut b = Book::new("probe-R72.xlsx", Group::Probe);
    b.sheets.push(sheet_of(
        "Sheet1",
        vec![
            ("E1", num(1.0)),
            ("E2", num(2.0)),
            ("E3", num(3.0)),
            ("F2", cell_formula("R72b", "Whole", whole)),
            ("F5", cell_formula("R72c", "Whole", whole)),
        ],
    ));
    b.names = vec![("Whole".into(), "Sheet1!$E$1:$E$3".into(), None)];
    v.push(b);
    v.push(r85_probe());
    v.extend(this_row_probes());
    v
}

/// The magnitudes and steps of R85's probe (specs/0066 ruling G 6): for
/// each magnitude m and k, A = m + k units in the last place of m, exact.
pub const R85_MAGNITUDES: [f64; 3] = [1.0, 1024.0, 1.0 / 1_048_576.0];
pub const R85_STEPS: [u32; 8] = [1, 2, 4, 8, 16, 32, 64, 128];

/// The inputs of R85's probe as written: cell and the double meant.
pub fn r85_inputs() -> Vec<(String, f64)> {
    let mut v = Vec::new();
    let mut row = 0;
    for m in R85_MAGNITUDES {
        for k in R85_STEPS {
            row += 1;
            v.push((format!("A{row}"), m * (1.0 + f64::from(k) * f64::EPSILON)));
            v.push((format!("B{row}"), m));
        }
    }
    v
}

/// R85's probe (the design note's item a): `A-B` at three magnitudes and
/// eight steps, and the places of k = 1 at magnitude 1.
fn r85_probe() -> Book {
    let mut cells: Vec<(String, Content)> = r85_inputs()
        .into_iter()
        .map(|(at, x)| (at, num(x)))
        .collect();
    let mut n = 0;
    let mut id = || {
        n += 1;
        format!("R85p{n:02}")
    };
    let mut row = 0;
    for m in R85_MAGNITUDES {
        for k in R85_STEPS {
            row += 1;
            let rule = format!(
                "emend's - is IEEE: A = {} + {k} units in the last place, less B = {}; Excel's zero near 0 is probed",
                super::number(m),
                super::number(m)
            );
            cells.push((
                format!("C{row}"),
                cell_formula(&id(), &format!("A{row}-B{row}"), &rule),
            ));
        }
    }
    let places = [
        "(A1-B1)*1",
        "ABS(A1-B1)",
        "SUM(A1,-B1)",
        "-(A1-B1)",
        "A1-B1+0",
        "(A1-B1)",
    ];
    for (i, text) in places.iter().enumerate() {
        cells.push((
            format!("D{}", i + 1),
            cell_formula(
                &id(),
                text,
                "emend's - is IEEE: one unit in the last place of 1, in a place; whether Excel's zero applies there is probed",
            ),
        ));
    }
    let mut b = Book::new("probe-R85.xlsx", Group::Probe);
    b.sheets.push(Sheet {
        name: "Sheet1".into(),
        cells,
    });
    b
}

/// R66's and R67's probes (specs/0066 ruling G 6; the design note's item
/// a), each a workbook of its own: the long form from outside the table's
/// columns, from another sheet and below the table; the whole row from
/// outside; and inside a third column, the short form and the long.
fn this_row_probes() -> Vec<Book> {
    let column = "this row from a cell of a data row outside the table's columns gives that row's cell of the column";
    let row = "this row from a cell outside the table's columns gives the row's cells: #VALUE! by implicit intersection";
    let below = "this row from a cell outside the table's data rows is #VALUE!";
    let other = "this row of a table on another sheet is #VALUE!";
    let inside = "this row from a cell of the table's data rows gives that row's cell";
    let probes: [(&str, &str, &str, &str, &str, bool); 6] = [
        (
            "R66b",
            "Sheet1",
            "D3",
            "Sales[[#This Row],[Qty]]",
            column,
            false,
        ),
        ("R66c", "Sheet1", "D3", "Sales[#This Row]", row, false),
        (
            "R66d",
            "Sheet1",
            "A6",
            "Sales[[#This Row],[Qty]]",
            below,
            false,
        ),
        (
            "R67b",
            "Sheet2",
            "B3",
            "Sales[[#This Row],[Qty]]",
            other,
            false,
        ),
        ("R66e", "Sheet1", "C3", "Sales[@Qty]", inside, true),
        (
            "R66f",
            "Sheet1",
            "C3",
            "Sales[[#This Row],[Qty]]",
            inside,
            true,
        ),
    ];
    let mut v = Vec::new();
    for (id, sheet, at, text, rule, third) in probes {
        let mut b = Book::new(&format!("probe-{id}.xlsx"), Group::Probe);
        let mut s1: Vec<(&str, Content)> = vec![
            ("A1", Content::Value(V::S("Qty".into()))),
            ("B1", Content::Value(V::S("Price".into()))),
            ("A2", num(5.0)),
            ("A3", num(7.0)),
            ("A4", num(9.0)),
            ("B2", num(10.0)),
            ("B3", num(20.0)),
            ("B4", num(30.0)),
        ];
        let mut columns = vec!["Qty".to_string(), "Price".to_string()];
        if third {
            s1.push(("C1", Content::Value(V::S("Calc".into()))));
            columns.push("Calc".into());
        }
        let case = cell_formula(id, text, rule);
        if sheet == "Sheet1" {
            s1.push((at, case));
            b.sheets.push(sheet_of("Sheet1", s1));
        } else {
            b.sheets.push(sheet_of("Sheet1", s1));
            b.sheets.push(sheet_of(sheet, vec![(at, case)]));
        }
        b.tables.push(TableDef {
            sheet: 0,
            area: if third { "A1:C4" } else { "A1:B4" }.into(),
            name: "Sales".into(),
            columns,
        });
        v.push(b);
    }
    v
}
