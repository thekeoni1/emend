//! What one formula's text holds, counted from `emend::refs::spans` and a
//! small reading of the spans the lexer copies as text (operators, numbers,
//! strings, errors, booleans, parentheses, braces and separators).
//!
//! Nothing here keeps or returns any part of the text: the result is flags,
//! counts under fixed keys, and the names of listed functions.

use std::collections::{BTreeMap, BTreeSet};

use emend::refs::{self, Form, Kind, Sheets, Span};

use crate::functions;

/// The volatile functions of the standard's list: a formula holding one
/// cannot be compared with its cached value.
pub const VOLATILE: &[&str] = &[
    "CELL",
    "INDIRECT",
    "INFO",
    "NOW",
    "OFFSET",
    "RAND",
    "RANDBETWEEN",
    "TODAY",
];

/// Excel's last row and the number of its columns, for whole rows and
/// columns.
const ROWS: u64 = 1_048_576;
const COLUMNS: u64 = 16_384;

/// The error literals a formula can write, in upper case.
const ERRORS: &[&str] = &[
    "#NULL!",
    "#DIV/0!",
    "#VALUE!",
    "#REF!",
    "#NAME?",
    "#NUM!",
    "#N/A",
    "#GETTING_DATA",
    "#SPILL!",
    "#CALC!",
    "#FIELD!",
    "#BLOCKED!",
    "#UNKNOWN!",
    "#CONNECT!",
    "#BUSY!",
];

/// Counts under fixed keys.
pub type Counts = BTreeMap<String, u64>;

pub fn add(counts: &mut Counts, key: &str, n: u64) {
    *counts.entry(key.to_string()).or_insert(0) += n;
}

/// What the formula's text holds, for the classes and the plan.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Flags {
    /// The lexer refused the text.
    pub unlexed: bool,
    pub function: bool,
    pub listed_function: bool,
    pub other_function: bool,
    pub name: bool,
    pub defined_name: bool,
    pub unresolved_name: bool,
    pub table: bool,
    pub other_sheet: bool,
    pub own_sheet_qualified: bool,
    pub deleted_sheet: bool,
    pub other_workbook: bool,
    pub volatile: bool,
    /// The text reader met a character it does not place.
    pub other_token: bool,
}

/// One formula's facts.
#[derive(Debug, Default)]
pub struct Facts {
    pub flags: Flags,
    /// Counts of operators, literals, functions, arguments and tokens.
    pub counts: Counts,
    /// The deepest nesting of parentheses.
    pub depth: u64,
    /// The largest argument count of any call, when there is a call.
    pub max_args: Option<u64>,
    /// The A1 references.
    pub refs: u64,
    /// The largest area by cell count of its A1 references, when it has one.
    pub max_area: Option<u64>,
}

/// The workbook-side facts a text is read against: the formula's own sheet
/// name and the defined names, both in ASCII upper case. Neither is printed.
pub struct Context<'a> {
    pub own_sheet: &'a str,
    pub defined: &'a BTreeSet<String>,
}

/// What the previous significant token was, for the unary operators, the
/// intersection and the empty arguments.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Prev {
    /// Start of text, an operator, `(`, `{`, `,` or `;`.
    Opening,
    /// An operand's end: a reference, name, literal, `)`, `}` or `%`.
    Operand,
    /// A function's name, whose `(` comes next.
    Function,
}

/// One open bracket.
#[derive(Clone, Copy)]
enum Open {
    /// A function call's `(`: the arguments ended so far and whether the
    /// current argument has a token.
    Call { args: u64, filled: bool },
    /// A grouping `(`.
    Group,
    /// An array constant's `{`.
    Brace,
}

struct Reader<'a, 'c> {
    facts: Facts,
    ctx: &'a Context<'c>,
    stack: Vec<Open>,
    prev: Prev,
    /// Whitespace met right after an operand's end.
    space_after_operand: bool,
}

impl Reader<'_, '_> {
    fn key(&mut self, key: &str) {
        add(&mut self.facts.counts, key, 1);
    }

    /// A token that is part of an argument marks it filled.
    fn fill(&mut self) {
        if let Some(Open::Call { filled, .. }) = self.stack.last_mut() {
            *filled = true;
        }
    }

    /// An operand starts: an intersection when whitespace separated it from
    /// the previous operand.
    fn operand_start(&mut self) {
        if self.space_after_operand && self.prev == Prev::Operand {
            self.key("op.intersection");
        }
        self.space_after_operand = false;
        self.fill();
    }

    fn operand_end(&mut self) {
        self.prev = Prev::Operand;
        self.space_after_operand = false;
    }

    fn operator(&mut self, key: &str) {
        self.key(key);
        self.fill();
        self.prev = Prev::Opening;
        self.space_after_operand = false;
    }

    fn span(&mut self, text: &str, span: &Span) {
        match &span.kind {
            Kind::Reference(r) => {
                self.operand_start();
                self.qualifier(text, span);
                self.facts.refs += 1;
                let area = area_of(r.form, &r.components);
                self.facts.max_area = Some(self.facts.max_area.map_or(area, |m| m.max(area)));
                self.operand_end();
            }
            Kind::Structured { .. } => {
                self.operand_start();
                self.facts.flags.table = true;
                self.key("span.table");
                self.operand_end();
            }
            Kind::Name => {
                self.operand_start();
                self.qualifier(text, span);
                self.facts.flags.name = true;
                let written = unqualified(text, span).to_ascii_uppercase();
                if self.ctx.defined.contains(&written) {
                    self.facts.flags.defined_name = true;
                    self.key("name.defined");
                } else {
                    self.facts.flags.unresolved_name = true;
                    self.key("name.unresolved");
                }
                self.operand_end();
            }
            Kind::Function => {
                self.operand_start();
                self.qualifier(text, span);
                self.facts.flags.function = true;
                self.key("calls.function");
                let (listed, prefixed) = functions::listed(unqualified(text, span));
                if prefixed {
                    self.key("function.prefixed");
                }
                match listed {
                    Some(name) => {
                        self.facts.flags.listed_function = true;
                        self.key(&format!("function.{name}"));
                        if VOLATILE.contains(&name) {
                            self.facts.flags.volatile = true;
                            self.key(&format!("volatile.{name}"));
                        }
                    }
                    None => {
                        self.facts.flags.other_function = true;
                        self.key("function.other");
                    }
                }
                self.prev = Prev::Function;
                self.space_after_operand = false;
            }
            Kind::Text => self.text(&text[span.range.clone()]),
            _ => {
                self.facts.flags.other_token = true;
                self.key("token.other_span");
            }
        }
    }

    /// The qualifier written before a span, if any.
    fn qualifier(&mut self, text: &str, span: &Span) {
        let Some(q) = &span.qualifier else {
            return;
        };
        if q.workbook.is_some() {
            self.facts.flags.other_workbook = true;
            return;
        }
        match q.sheets {
            Sheets::Deleted => self.facts.flags.deleted_sheet = true,
            Sheets::One | Sheets::Range => {
                let written = &text[q.range.clone()];
                let bare = if q.quoted && written.len() >= 2 {
                    written[1..written.len() - 1].replace("''", "'")
                } else {
                    written.to_string()
                };
                if q.sheets == Sheets::One && bare.to_ascii_uppercase() == self.ctx.own_sheet {
                    self.facts.flags.own_sheet_qualified = true;
                } else {
                    self.facts.flags.other_sheet = true;
                }
            }
            _ => self.facts.flags.other_workbook = true,
        }
    }

    /// A span the lexer copies as text.
    fn text(&mut self, s: &str) {
        let b = s.as_bytes();
        let mut i = 0;
        while i < b.len() {
            let c = b[i];
            match c {
                b' ' | b'\t' | b'\r' | b'\n' => {
                    if self.prev == Prev::Operand {
                        self.space_after_operand = true;
                    }
                    i += 1;
                }
                b'"' => {
                    self.operand_start();
                    let mut j = i + 1;
                    let mut closed = false;
                    while j < b.len() {
                        if b[j] == b'"' {
                            if j + 1 < b.len() && b[j + 1] == b'"' {
                                j += 2;
                                continue;
                            }
                            closed = true;
                            j += 1;
                            break;
                        }
                        j += 1;
                    }
                    if !closed {
                        self.facts.flags.other_token = true;
                        self.key("token.unterminated_text");
                    }
                    self.key("lit.text");
                    self.operand_end();
                    i = j;
                }
                b'#' => {
                    let rest = s[i..].to_ascii_uppercase();
                    match ERRORS.iter().find(|e| rest.starts_with(**e)) {
                        Some(e) => {
                            self.operand_start();
                            self.key("lit.error");
                            self.operand_end();
                            i += e.len();
                        }
                        None => {
                            self.facts.flags.other_token = true;
                            self.key("token.other");
                            i += 1;
                        }
                    }
                }
                b'0'..=b'9' | b'.' => {
                    self.operand_start();
                    let mut j = i;
                    while j < b.len() && (b[j].is_ascii_digit() || b[j] == b'.') {
                        j += 1;
                    }
                    if j < b.len() && (b[j] == b'e' || b[j] == b'E') {
                        let mut k = j + 1;
                        if k < b.len() && (b[k] == b'+' || b[k] == b'-') {
                            k += 1;
                        }
                        if k < b.len() && b[k].is_ascii_digit() {
                            while k < b.len() && b[k].is_ascii_digit() {
                                k += 1;
                            }
                            j = k;
                        }
                    }
                    self.key("lit.number");
                    self.operand_end();
                    i = j;
                }
                b'A'..=b'Z' | b'a'..=b'z' | b'_' => {
                    let mut j = i;
                    while j < b.len()
                        && (b[j].is_ascii_alphanumeric() || b[j] == b'_' || b[j] == b'.')
                    {
                        j += 1;
                    }
                    let word = s[i..j].to_ascii_uppercase();
                    if word == "TRUE" || word == "FALSE" {
                        self.operand_start();
                        self.key("lit.boolean");
                        self.operand_end();
                    } else {
                        self.facts.flags.other_token = true;
                        self.key("token.other");
                    }
                    i = j;
                }
                b'(' => {
                    if self.prev == Prev::Function {
                        self.stack.push(Open::Call {
                            args: 0,
                            filled: false,
                        });
                    } else {
                        self.operand_start();
                        self.stack.push(Open::Group);
                    }
                    self.depth();
                    self.prev = Prev::Opening;
                    self.space_after_operand = false;
                    i += 1;
                }
                b')' => {
                    match self.stack.pop() {
                        Some(Open::Call { args, filled }) => {
                            let n = if args == 0 && !filled {
                                0
                            } else {
                                if !filled {
                                    self.key("lit.empty_argument");
                                }
                                args + 1
                            };
                            self.call_ended(n);
                        }
                        Some(Open::Group) => {}
                        Some(Open::Brace) | None => {
                            self.facts.flags.other_token = true;
                            self.key("token.unbalanced");
                        }
                    }
                    self.operand_end();
                    i += 1;
                }
                b'{' => {
                    self.operand_start();
                    self.key("lit.array");
                    self.stack.push(Open::Brace);
                    self.prev = Prev::Opening;
                    self.space_after_operand = false;
                    i += 1;
                }
                b'}' => {
                    if !matches!(self.stack.pop(), Some(Open::Brace)) {
                        self.facts.flags.other_token = true;
                        self.key("token.unbalanced");
                    }
                    self.operand_end();
                    i += 1;
                }
                b',' => {
                    match self.stack.last_mut() {
                        Some(Open::Call { args, filled }) => {
                            if !*filled {
                                add(&mut self.facts.counts, "lit.empty_argument", 1);
                            }
                            *args += 1;
                            *filled = false;
                        }
                        Some(Open::Brace) => {}
                        Some(Open::Group) | None => self.key("op.union"),
                    }
                    self.prev = Prev::Opening;
                    self.space_after_operand = false;
                    i += 1;
                }
                b';' => {
                    if !matches!(self.stack.last(), Some(Open::Brace)) {
                        self.facts.flags.other_token = true;
                        self.key("token.other");
                    }
                    self.prev = Prev::Opening;
                    self.space_after_operand = false;
                    i += 1;
                }
                b'+' | b'-' => {
                    let unary = self.prev != Prev::Operand;
                    let key = match (c, unary) {
                        (b'+', true) => "op.unary_plus",
                        (b'+', false) => "op.add",
                        (_, true) => "op.unary_minus",
                        (_, false) => "op.subtract",
                    };
                    self.operator(key);
                    i += 1;
                }
                b'*' => {
                    self.operator("op.multiply");
                    i += 1;
                }
                b'/' => {
                    self.operator("op.divide");
                    i += 1;
                }
                b'^' => {
                    self.operator("op.power");
                    i += 1;
                }
                b'&' => {
                    self.operator("op.concatenate");
                    i += 1;
                }
                b'=' => {
                    self.operator("op.equal");
                    i += 1;
                }
                b'<' => {
                    let (key, n) = match b.get(i + 1) {
                        Some(b'=') => ("op.less_or_equal", 2),
                        Some(b'>') => ("op.not_equal", 2),
                        _ => ("op.less", 1),
                    };
                    self.operator(key);
                    i += n;
                }
                b'>' => {
                    let (key, n) = match b.get(i + 1) {
                        Some(b'=') => ("op.greater_or_equal", 2),
                        _ => ("op.greater", 1),
                    };
                    self.operator(key);
                    i += n;
                }
                b'%' => {
                    self.key("op.percent");
                    self.operand_end();
                    i += 1;
                }
                b':' => {
                    self.operator("op.range");
                    i += 1;
                }
                b'@' => {
                    self.operator("op.implicit_intersection");
                    i += 1;
                }
                _ => {
                    self.facts.flags.other_token = true;
                    self.key("token.other");
                    // Step over the whole character.
                    i += s[i..].chars().next().map_or(1, char::len_utf8);
                }
            }
        }
    }

    fn depth(&mut self) {
        let d = self
            .stack
            .iter()
            .filter(|o| !matches!(o, Open::Brace))
            .count() as u64;
        self.facts.depth = self.facts.depth.max(d);
    }

    fn call_ended(&mut self, n: u64) {
        self.facts.max_args = Some(self.facts.max_args.map_or(n, |m| m.max(n)));
        self.key(args_band(n));
    }
}

/// The span's own token, its qualifier and `!` left out.
fn unqualified<'t>(text: &'t str, span: &Span) -> &'t str {
    match &span.qualifier {
        Some(q) => &text[q.range.end + 1..span.range.end],
        None => &text[span.range.clone()],
    }
}

/// The cells an A1 reference covers.
fn area_of(form: Form, components: &[refs::Component]) -> u64 {
    let span = |a: &refs::Component, b: &refs::Component| u64::from(a.index.abs_diff(b.index)) + 1;
    match (form, components) {
        (Form::Cell, _) => 1,
        (Form::Area, [c1, r1, c2, r2]) => span(c1, c2) * span(r1, r2),
        (Form::Columns, [c1, c2]) => span(c1, c2) * ROWS,
        (Form::Rows, [r1, r2]) => span(r1, r2) * COLUMNS,
        _ => 1,
    }
}

/// The band of a call's argument count.
pub fn args_band(n: u64) -> &'static str {
    match n {
        0 => "args.0",
        1 => "args.1",
        2 => "args.2",
        3 => "args.3",
        4..=8 => "args.4_8",
        9..=16 => "args.9_16",
        _ => "args.17_plus",
    }
}

/// The band of a formula's nesting depth.
pub fn depth_band(n: u64) -> &'static str {
    match n {
        0 => "depth.0",
        1 => "depth.1",
        2 => "depth.2",
        3..=4 => "depth.3_4",
        5..=8 => "depth.5_8",
        9..=16 => "depth.9_16",
        _ => "depth.17_plus",
    }
}

/// The band of a formula's count of A1 references.
pub fn refs_band(n: u64) -> &'static str {
    match n {
        0 => "refcount.0",
        1 => "refcount.1",
        2 => "refcount.2",
        3..=4 => "refcount.3_4",
        5..=16 => "refcount.5_16",
        _ => "refcount.17_plus",
    }
}

/// The band of a formula's largest area.
pub fn area_band(n: Option<u64>) -> &'static str {
    match n {
        None => "area.none",
        Some(1) => "area.1",
        Some(2..=100) => "area.2_100",
        Some(101..=10_000) => "area.101_10000",
        Some(10_001..=1_000_000) => "area.10001_1000000",
        Some(_) => "area.1000001_plus",
    }
}

/// Reads one formula's text.
pub fn analyse(text: &str, ctx: &Context<'_>) -> Facts {
    let spans = match refs::spans(text) {
        Ok(spans) => spans,
        Err(_) => {
            let mut facts = Facts::default();
            facts.flags.unlexed = true;
            return facts;
        }
    };
    let mut reader = Reader {
        facts: Facts::default(),
        ctx,
        stack: Vec::new(),
        prev: Prev::Opening,
        space_after_operand: false,
    };
    for span in &spans {
        reader.span(text, span);
    }
    if !reader.stack.is_empty() {
        reader.facts.flags.other_token = true;
        reader.key("token.unbalanced");
    }
    reader.facts
}

#[cfg(test)]
mod tests {
    use super::*;

    fn facts(text: &str) -> Facts {
        let defined: BTreeSet<String> = ["RATE".to_string()].into_iter().collect();
        analyse(
            text,
            &Context {
                own_sheet: "HOME",
                defined: &defined,
            },
        )
    }

    fn n(f: &Facts, key: &str) -> u64 {
        f.counts.get(key).copied().unwrap_or(0)
    }

    #[test]
    fn operators_alone() {
        let f = facts("A1+B2*-3^2&\"x\"");
        assert!(!f.flags.function);
        assert_eq!(n(&f, "op.add"), 1);
        assert_eq!(n(&f, "op.multiply"), 1);
        assert_eq!(n(&f, "op.unary_minus"), 1);
        assert_eq!(n(&f, "op.power"), 1);
        assert_eq!(n(&f, "op.concatenate"), 1);
        assert_eq!(n(&f, "lit.number"), 2);
        assert_eq!(n(&f, "lit.text"), 1);
        assert_eq!(f.refs, 2);
        assert_eq!(f.depth, 0);
        assert_eq!(f.max_area, Some(1));
    }

    #[test]
    fn comparisons_percent_and_booleans() {
        let f = facts("(A1<=5%)<>TRUE");
        assert_eq!(n(&f, "op.less_or_equal"), 1);
        assert_eq!(n(&f, "op.not_equal"), 1);
        assert_eq!(n(&f, "op.percent"), 1);
        assert_eq!(n(&f, "lit.boolean"), 1);
        assert_eq!(f.depth, 1);
        assert_eq!(f.max_args, None);
    }

    #[test]
    fn calls_arguments_and_depth() {
        let f = facts("IF(SUM(A1:B3,C1),,ROUND(1,2))");
        assert!(f.flags.listed_function);
        assert!(!f.flags.other_function);
        assert_eq!(n(&f, "calls.function"), 3);
        assert_eq!(n(&f, "function.IF"), 1);
        assert_eq!(n(&f, "function.SUM"), 1);
        assert_eq!(n(&f, "function.ROUND"), 1);
        assert_eq!(n(&f, "args.3"), 1);
        assert_eq!(n(&f, "args.2"), 2);
        assert_eq!(n(&f, "lit.empty_argument"), 1);
        assert_eq!(f.depth, 2);
        assert_eq!(f.max_args, Some(3));
        assert_eq!(f.max_area, Some(6));
        assert_eq!(n(&f, "op.union"), 0);
    }

    #[test]
    fn an_empty_call_has_no_argument_and_a_trailing_comma_an_empty_one() {
        let f = facts("NOW()+MAX(1,)");
        assert_eq!(n(&f, "args.0"), 1);
        assert_eq!(n(&f, "args.2"), 1);
        assert_eq!(n(&f, "lit.empty_argument"), 1);
        assert!(f.flags.volatile);
        assert_eq!(n(&f, "volatile.NOW"), 1);
    }

    #[test]
    fn union_intersection_and_range_operators() {
        let f = facts("SUM((A1,B2))+SUM(A1:B2 B1:C3)+SUM(A1:INDEX(B:B,2))");
        assert_eq!(n(&f, "op.union"), 1);
        assert_eq!(n(&f, "op.intersection"), 1);
        assert_eq!(n(&f, "op.range"), 1);
        assert_eq!(f.max_area, Some(ROWS));
    }

    #[test]
    fn spaces_around_an_operator_are_not_an_intersection() {
        let f = facts("A1 + B1");
        assert_eq!(n(&f, "op.intersection"), 0);
        assert_eq!(n(&f, "op.add"), 1);
    }

    #[test]
    fn literals_errors_and_arrays() {
        let f = facts("IFERROR(1/0,#N/A)+SUM({1,2;3,4})+1.5E+3");
        assert_eq!(n(&f, "lit.error"), 1);
        assert_eq!(n(&f, "lit.array"), 1);
        assert_eq!(n(&f, "lit.number"), 7);
        assert!(!f.flags.other_token);
    }

    #[test]
    fn qualifiers_names_and_tables() {
        let f = facts("Data!A1+'Home'!B2+[1]Ext!C3+Rate+Other+Sales[Total]+#REF!A1");
        assert!(f.flags.other_sheet);
        assert!(f.flags.own_sheet_qualified);
        assert!(f.flags.other_workbook);
        assert!(f.flags.defined_name);
        assert!(f.flags.unresolved_name);
        assert!(f.flags.table);
        assert!(f.flags.deleted_sheet);
        assert_eq!(n(&f, "name.defined"), 1);
        assert_eq!(n(&f, "name.unresolved"), 1);
    }

    #[test]
    fn whole_rows_and_columns_have_their_areas() {
        assert_eq!(facts("SUM(B:C)").max_area, Some(2 * ROWS));
        assert_eq!(facts("SUM(2:4)").max_area, Some(3 * COLUMNS));
    }

    #[test]
    fn a_name_outside_the_list_is_other_and_prefixed_names_are_listed() {
        let f = facts("MYMACRO(1)+_xlfn.STDEV(A1:A3)");
        assert!(f.flags.other_function);
        assert_eq!(n(&f, "function.other"), 1);
        assert_eq!(n(&f, "function.STDEV"), 1);
        assert_eq!(n(&f, "function.prefixed"), 1);
        assert!(f.counts.keys().all(|k| !k.contains("MYMACRO")));
    }

    #[test]
    fn an_unreadable_text_is_unlexed() {
        assert!(facts("\"open").flags.unlexed);
    }

    #[test]
    fn the_bands_cover_their_edges() {
        assert_eq!(depth_band(4), "depth.3_4");
        assert_eq!(depth_band(17), "depth.17_plus");
        assert_eq!(args_band(8), "args.4_8");
        assert_eq!(args_band(9), "args.9_16");
        assert_eq!(refs_band(16), "refcount.5_16");
        assert_eq!(area_band(Some(100)), "area.2_100");
        assert_eq!(area_band(Some(1_000_001)), "area.1000001_plus");
        assert_eq!(area_band(None), "area.none");
    }
}
