//! The evaluator: a parsed formula and its precedents' values give the
//! formula's value (`specs/0062-calc-values-and-operators.md`, "Values and
//! operators (P2)", and planning's ruling G;
//! `specs/0063-calc-functions-first-set.md`, "Areas and calls (P2)", and
//! planning's ruling D).
//!
//! [`evaluate`] reads a [`Formula`]. Each cell the formula reads is asked of
//! the caller through [`Cells`]: part 2's caller answers from the cached
//! values, part 5's from the recalculation. The caller may give the
//! formula's own cell ([`Cells::own_cell`]), for implicit intersection.
//!
//! # What evaluates
//!
//! - Literals: a number, a text (its quotes removed and a doubled quote
//!   made one), `TRUE` and `FALSE`, an error (a qualifier before it is
//!   ignored).
//! - A reference: an [`Area`] of cells, one cell included, read through
//!   the caller when its values are used. A reference to another sheet or
//!   workbook is passed to the caller, who may refuse it. A reference whose
//!   sheet was deleted (`#REF!A1`) is `#REF!`. Whole columns are rows 1 to
//!   1048576; whole rows are columns 1 to 16384.
//! - Where one value is needed (an operator's operand, a function's
//!   argument that takes one value, the formula's own value), an area
//!   gives one cell by implicit intersection ([`area`]), a merged range
//!   as any other area (`specs/0066` ruling G 3). With no own cell known,
//!   an area of more than one cell there is refused as [`Class::Area`].
//! - The range operator `:` between two areas of cells on the same sheet:
//!   the smallest area holding both. An error operand is the result, the
//!   left first; any other operand, or two sheets, is `#VALUE!`. An area
//!   of the formula's own sheet unnamed against one that names a sheet is
//!   refused as [`Class::RangeOperator`]: the evaluator does not know its
//!   own sheet's name (`specs/0065` ruling H 1).
//! - A defined name ([`names`]): its text, asked of the caller
//!   ([`Cells::name`]), is read at the calling cell as if written there; a
//!   reference in it gives its area, as a written reference does, and a
//!   relative one is read from cell A1 (`specs/0065` ruling D 3). Inside
//!   its text, an area of more than one cell that an operator or a
//!   function's one-value place would reduce to one value is refused as
//!   [`Class::NameArea`]: Excel reads the text as an array (`specs/0066`
//!   ruling G 5). A name whose whole text is a reference gives its area
//!   out of the text, read as a written one.
//! - A table reference ([`table`]): the area of the table the caller gives
//!   ([`Cells::table`]) that its form names (ruling D 4).
//! - A call of one of the functions of [`functions`].
//! - Parentheses; the prefix `+` and `-`; the percent `%`; `^`, `*`, `/`,
//!   `+`, `-`; `&`; `=`, `<>`, `<`, `<=`, `>`, `>=`. Coercion is
//!   [`crate::value`]'s.
//!
//! # Errors and order
//!
//! An operator's left operand is read and coerced first: if it is or gives
//! an error, that error is the result; else the right operand's. Division
//! by zero is `#DIV/0!`; a result that is NaN or infinite is `#NUM!`.
//!
//! # Results near 0
//!
//! Where the formula's outermost operation is a `+` or `-` (not in
//! parentheses), and the result's magnitude is at most 4 times 2^-52 times
//! the operand larger in magnitude, the result is 0. The same holds for
//! `SUM` outermost with exactly two arguments that are each one number.
//! Where the outermost operation is `=` of two numbers whose difference
//! is near 0 so, it is TRUE; `<>` is its negation. Excel showed this in
//! part 6's check of `specs/0066` (rulings I 5 and J 1 to J 3): 0 up to 4
//! times, the result kept from 8 times; between 4 and 8 is unread. `=` was
//! read and `<>` follows from it; the order operators, any other `SUM`
//! and every operation not outermost (in parentheses, under a prefix
//! minus, under `*1` or `+0`, inside a function) keep the IEEE result.
//! Excel's result for the order operators, for any other `SUM` and for an
//! operation not outermost was not read (`specs/0066` ruling M 1).
//!
//! # Choices where Excel's behaviour was not certain
//!
//! Each of these is a rule chosen here and named in the P2 stop report;
//! the corpus comparison of P3 tests them. [`crate::value`] lists its own.
//!
//! - `0^0` is `#NUM!`; `0` to a negative power is `#DIV/0!`; a negative
//!   number to a fractional power is `#NUM!`, but where the power's
//!   reciprocal is an odd whole number the result is
//!   `-exp(power * ln(-number))`: Excel gave -1.9999999999999998 for
//!   `(-8)^(1/3)` (`specs/0066` ruling J 5, round 2's R86c). Other such
//!   powers, and whether Excel works a positive number's fractional power
//!   by `exp` and `ln` too, are unread; a positive number's is the nearest
//!   double (`precise::power`; `specs/0076` ruling A 4).
//! - The prefix `+` returns its operand unchanged, a text included, as
//!   Excel's `=+"a"` gives `a`; the prefix `-` coerces as arithmetic does.
//! - An operand's coercion error counts as its own: in `"a"+#N/A` the left
//!   operand gives `#VALUE!` first, and that is the result.
//! - A formula whose whole value is an empty cell's (`=A1`, `A1` empty)
//!   gives the number 0, as Excel shows it.
//! - A deleted sheet's reference (`#REF!A1`) is `#REF!`, the caller not
//!   asked.
//! - An error literal whose text is not one of the fifteen of
//!   [`ErrorValue`] is `#NAME?`. (The parser reads only the fifteen, so
//!   this is not expected to be reached.)
//! - A number literal too large for a double (`1E999`) is `#NUM!`.
//!
//! # Refusals
//!
//! What a later part gives meaning to is refused with a [`Refusal`]: its
//! [`Class`], a counted key, the byte position of the token it was found
//! at, and for a call the function's name. The first refusal in evaluation
//! order is returned, with one exception: a chain's union or intersection
//! operator is refused when the chain is reached, before any of its
//! operands is read, so `SUM(1) A1` is refused as `intersection_operator`,
//! not `function`. A call outside the set, or with an argument count
//! outside its limits, is refused when it is reached, before its
//! arguments. A refused cell is found when its value is used. What an
//! untaken branch of `IF`, `IFERROR`, `CHOOSE`, `IFS`, `IFNA` or `SWITCH`
//! holds is never reached.
//!
//! # Limits
//!
//! [`evaluate`] does not recurse: the operands, operators and calls waiting
//! are on stacks of its own on the heap, as the parser's are, so the
//! parser's depth limit bounds a call's nesting and the machine stack does
//! not.

use std::cmp::Ordering;
use std::fmt;

pub use emend::dates::Epoch;
use emend::refs::{Axis, Form, Qualifier, Sheets};

use crate::parser::{Argument, Binary, Expr, Formula, Prefix, Token};
use crate::value::{ErrorValue, MAX_TEXT, Value, compare};

mod aggregate;
mod angles;
pub mod area;
mod criteria;
mod database;
pub mod dates;
mod finance_more;
mod financial;
pub mod functions;
mod information;
mod join;
mod lookup;
mod math;
pub mod names;
mod numeric;
mod precise;
mod r1c1;
mod statistics;
pub mod table;
mod text;
mod whole;

pub use area::Area;
use area::{Located, MAX_COLUMN, MAX_ROW};
use functions::Function;
use names::{Names, State};
pub use table::Table;

/// The sheet a reference names, as written.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Sheet {
    /// The external workbook's index, as the `1` of `[1]Data!A1`.
    pub workbook: Option<u32>,
    /// The sheet's name, its quotes removed and a doubled quote made one,
    /// the workbook's index not included; for a sheet range, both names
    /// and the `:` between them; empty when no sheet is named.
    pub name: String,
    /// One sheet, a sheet range, or no sheet.
    pub sheets: Sheets,
}

impl Sheet {
    /// One sheet of the formula's own workbook, by its name as the
    /// workbook writes it, for a caller that gives a [`Table`] on another
    /// sheet.
    pub fn named(name: &str) -> Sheet {
        Sheet {
            workbook: None,
            name: name.to_string(),
            sheets: Sheets::One,
        }
    }
}

/// A cell a formula reads.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Cell {
    /// The sheet the reference names; `None` for the formula's own sheet.
    pub sheet: Option<Sheet>,
    /// The row, from 1.
    pub row: u32,
    /// The column, from 1 (`A`).
    pub column: u32,
}

/// The caller's cells.
pub trait Cells {
    /// The value of a cell the formula reads, or `None` to refuse it (as a
    /// cell of another workbook the caller cannot read). An empty cell is
    /// [`Value::Empty`].
    fn value(&mut self, cell: &Cell) -> Option<Value>;

    /// The formula's own cell, as (row, column) each from 1 on the
    /// formula's own sheet, for implicit intersection; `None`, the
    /// default, when it is not known.
    fn own_cell(&self) -> Option<(u32, u32)> {
        None
    }

    /// The last row and the last column in use on a sheet (`None` for the
    /// formula's own), each from 1, and `(0, 0)` for a sheet with no cell
    /// in use: every cell past either is empty. `None`, the default, when
    /// it is not known: then an area of more than
    /// [`area::MAX_UNBOUNDED`] cells is not read ([`area`]).
    fn used(&mut self, sheet: Option<&Sheet>) -> Option<(u32, u32)> {
        let _ = sheet;
        None
    }

    /// Whether a cell holds a formula that calls `SUBTOTAL`, which
    /// `SUBTOTAL` skips so that a total over subtotals does not count them
    /// twice (planning's rulings I 3 and L 3). `false`, the default, when it
    /// is not known: then such a cell is read as any other, a stated limit
    /// (`aggregate`).
    fn holds_subtotal(&mut self, cell: &Cell) -> bool {
        let _ = cell;
        false
    }

    /// Whether a cell holds a formula, which `ISFORMULA` gives
    /// (`specs/0074` ruling H 4): asked of the cell alone, its value not
    /// read. `None`, the default, when it is not known: then the call is
    /// refused as [`Class::CellRefused`].
    fn holds_formula(&mut self, cell: &Cell) -> Option<bool> {
        let _ = cell;
        None
    }

    /// Whether the formula's own workbook holds the sheet, by its name: asked
    /// of one sheet, never of another workbook's nor of a range of sheets
    /// (`specs/0076` rulings N 3 and N 10). `INDIRECT` to a sheet that is
    /// `Some(false)` is `#REF!`, and a reference written to one is refused by
    /// `ISREF`, `AREAS` and `TYPE` of an area, which read no cell of it.
    /// `None`, the default, when it is not known: then `INDIRECT` gives the
    /// area, whose cells the caller may refuse, and the three refuse a
    /// reference that names a sheet.
    fn holds_sheet(&mut self, sheet: &Sheet) -> Option<bool> {
        let _ = sheet;
        None
    }

    /// Whether a row of a sheet (`None` for the formula's own) is shown,
    /// hidden by a filter or hidden by hand, which `SUBTOTAL` reads
    /// (planning's ruling N 4). [`RowState::Shown`], the default, when it
    /// is not known: then every row is read (`aggregate`).
    fn row_state(&mut self, sheet: Option<&Sheet>, row: u32) -> RowState {
        let _ = (sheet, row);
        RowState::Shown
    }

    /// The workbook's date system, which the date functions read
    /// (`specs/0064` ruling A 3). [`Epoch::Y1900`], the default, when it is
    /// not given.
    fn date_system(&self) -> Epoch {
        Epoch::Y1900
    }

    /// Today's date as a serial in the workbook's date system, which
    /// `TODAY` gives (`specs/0064` decision 2 and ruling A 3). `None`, the
    /// default, when it is not given: then a call of `TODAY` is refused as
    /// [`Class::TodayNotGiven`].
    fn today(&self) -> Option<f64> {
        None
    }

    /// The caller's date and time as a serial in the workbook's date
    /// system, whole, to the millisecond, which `NOW` gives (`specs/0069`
    /// ruling D 1). `None`, the default, when it is not given: then a call
    /// of `NOW` is refused as [`Class::TodayNotGiven`].
    fn now(&self) -> Option<f64> {
        None
    }

    /// The text of a defined name, as the workbook stores it with no
    /// leading `=` (`specs/0065` ruling D 2): asked by the name as written
    /// (`name`, its qualifier not included) and the sheet its qualifier
    /// names (`sheet`), `None` when it has none, for the calling cell's
    /// sheet. The caller applies the scope rule, the sheet's name before
    /// the workbook's. `None`, the default, when it gives nothing: then
    /// the name is `#NAME?`, or a table's name alone ([`names`]). In the
    /// text of `INDIRECT` a name not given is `#REF!`, so a caller that
    /// gives no names gets `#REF!` there (`specs/0069` ruling I 3).
    fn name(&mut self, sheet: Option<&Sheet>, name: &str) -> Option<String> {
        let _ = (sheet, name);
        None
    }

    /// The text of a workbook name, one no sheet holds, as [`Cells::name`]
    /// gives a text (`specs/0066` rulings G 4 and J 11): asked for a name
    /// with no qualifier inside a name's text, which Excel looks up among
    /// the workbook's names alone. `None`, the default, when there is none:
    /// then the name is `#NAME?`.
    fn workbook_name(&mut self, name: &str) -> Option<String> {
        let _ = name;
        None
    }

    /// A table (`specs/0065` ruling D 2): asked by its name as written, or
    /// with `None` for the table that holds the calling cell. `None`, the
    /// default, when it gives nothing: then the reference is refused as
    /// [`Class::Table`] ([`table`]).
    fn table(&mut self, name: Option<&str>) -> Option<Table> {
        let _ = name;
        None
    }
}

/// A row's state, as [`Cells::row_state`] gives it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum RowState {
    /// Shown.
    #[default]
    Shown,
    /// Hidden by a filter: `SUBTOTAL` skips it with every function number.
    Filtered,
    /// Hidden by hand: `SUBTOTAL` skips it with 101 to 111 alone.
    HiddenByHand,
}

/// Why a formula was not evaluated.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum Class {
    /// A call of a function outside the set ([`Refusal::function`] holds
    /// its name), or of `ERROR.TYPE` for an error newer than its page's list
    /// (`specs/0076` ruling N 6).
    Function,
    /// A defined name not read: its text refused by the parser, a reference
    /// in it with no sheet, a relative one with the calling cell not known,
    /// a chain of names too deep or one that reaches itself, or a qualifier
    /// the caller is not asked about ([`names`]).
    Name,
    /// A structured (table) reference not read: a table the caller does
    /// not give or a form not read ([`table`]).
    Table,
    /// An array constant.
    Array,
    /// An area of more than one cell where one value is needed and the
    /// formula's own cell is not known.
    Area,
    /// The range operator `:` between two operands. Since part 3 P2 the
    /// operator is evaluated; since part 5 P3 this class is given for a
    /// range between an area of the formula's own sheet unnamed and one
    /// that names a sheet (specs/0065 ruling H 1).
    RangeOperator,
    /// The union operator `,`.
    UnionOperator,
    /// The intersection operator (whitespace between two operands).
    IntersectionOperator,
    /// The caller refused a cell, or does not say whether one that
    /// `ISFORMULA` asks about holds a formula ([`Cells::holds_formula`]), or
    /// does not say that the workbook holds the sheet of a reference that
    /// `ISREF`, `AREAS` or `TYPE` is asked about ([`Cells::holds_sheet`]).
    CellRefused,
    /// A call of a function in the set with an argument count outside its
    /// limits ([`Refusal::function`] holds its name).
    ArgumentCount,
    /// An area read cell by cell whose cells in use the caller does not
    /// give and that holds more than [`area::MAX_UNBOUNDED`] cells.
    UnboundedArea,
    /// An argument read as an array by Excel (each of `SUMPRODUCT`'s,
    /// `SLOPE`'s, `INTERCEPT`'s and `CORREL`'s, the first of `LARGE`,
    /// `SMALL`, `PERCENTILE`, `QUARTILE`, `INDEX`, `ROWS`, `COLUMNS` and
    /// `IRR`,
    /// the second of `MATCH`, `VLOOKUP`, `HLOOKUP` and `XMATCH`, the second
    /// and third of `LOOKUP` and `XLOOKUP`) that is not a reference, a name,
    /// a table reference, those joined by the range operator, a literal, or
    /// one of those in parentheses, and that holds a reference, a name, a
    /// table reference or a call somewhere: the evaluator has no array
    /// arithmetic ([`Refusal::function`] holds the function's name;
    /// planning's rulings I 1 and K 2).
    ArrayArgument,
    /// An area of more than one cell inside a defined name's text that an
    /// operator or a function's one-value place would reduce to one value
    /// (`specs/0066` ruling G 5): Excel reads the text as an array, and
    /// the evaluator has no array arithmetic. A name whose whole text is a
    /// reference is not refused: its area leaves the text whole.
    NameArea,
    /// A call of `TODAY` when the caller gives no date ([`Cells::today`];
    /// `specs/0064` decision 2), or of `NOW` when it gives no date and
    /// time ([`Cells::now`]; `specs/0069` ruling D 1).
    TodayNotGiven,
    /// A text outside the forms [`dates::text_to_date`] reads that Excel
    /// may read as a date or a time: one whose order of day, month and
    /// year depends on the region, with a two-digit year, a time, or a form
    /// not read (`specs/0064` decision 3 and planning's ruling C).
    DateTextNotRead,
    /// A call of `TEXT` whose code, or whose value under the code, is one
    /// where the renderer's text is not the text Excel's `TEXT` gives
    /// (`specs/0064` decision 1 and ruling F 4; `text`).
    FormatCodeNotRead,
    /// A cell on a cycle of cells, as the graph finds it
    /// ([`crate::graph`]; `specs/0065` ruling I 5). The evaluator does not
    /// give it; a caller that recalculates a workbook does.
    Cycle,
    /// A call of `CHAR` with a code from 128 to 255, or of `CODE` whose
    /// text begins with a character above U+007F: the character set those
    /// codes name is the machine's (`specs/0069` ruling A 2).
    CodePageNotRead,
    /// A call of `IRR` or `RATE` whose iteration did not settle within its
    /// steps, was cut by a derivative of 0 or a value that is not finite,
    /// or settled where the value is not small beside its terms, so at no
    /// root: Excel's method is not documented, so the result is not known
    /// (`specs/0070` rulings A 5 and C 3). A step to a rate of -1 or below
    /// goes half way to -1 instead (ruling B 3).
    IterationNotSettled,
    /// A database function's criteria column whose header is no field name,
    /// or is empty, with a condition under it: Excel's computed criterion,
    /// a formula evaluated for each record, which the evaluator does not
    /// read (`specs/0070` ruling F 3).
    ComputedCriterion,
    /// A call of `MID` or `REPLACE` whose piece begins or ends inside a
    /// character outside the basic plane: Excel counts such a character as
    /// two units and gives half of it, which no text here can hold
    /// (`specs/0071` rulings K 5 and L 1).
    SplitCharacter,
    /// A call of `XLOOKUP` or `XMATCH` not computed (`specs/0074` rulings
    /// H 1 to H 3): a value looked up that is an area of more than one
    /// cell, a lookup area that is not one row or one column, a return area
    /// of another shape than the lookup area's, or a binary search mode over
    /// a line that is not sorted.
    LookupNotComputed,
}

impl Class {
    /// Every class, in order: part 2's nine, then those of part 3, then
    /// those of part 4, then part 5's `cycle`, part 6's `name_area`, and
    /// `specs/0069`'s `code_page_not_read`,
    /// and `specs/0070`'s `iteration_not_settled` and `computed_criterion`,
    /// and `specs/0071`'s `split_character`, and `specs/0074`'s
    /// `lookup_not_computed`.
    /// One list, so a count prints a key for each (planning's rulings E 5
    /// and L 3, `specs/0064` ruling A 4 and `specs/0065` ruling I 5).
    pub const ALL: [Class; 22] = [
        Class::Function,
        Class::Name,
        Class::Table,
        Class::Array,
        Class::Area,
        Class::RangeOperator,
        Class::UnionOperator,
        Class::IntersectionOperator,
        Class::CellRefused,
        Class::ArgumentCount,
        Class::UnboundedArea,
        Class::ArrayArgument,
        Class::TodayNotGiven,
        Class::DateTextNotRead,
        Class::FormatCodeNotRead,
        Class::Cycle,
        Class::NameArea,
        Class::CodePageNotRead,
        Class::IterationNotSettled,
        Class::ComputedCriterion,
        Class::SplitCharacter,
        Class::LookupNotComputed,
    ];

    /// The class's fixed key, lower case with `_`, as a count prints it.
    pub fn key(self) -> &'static str {
        match self {
            Class::Function => "function",
            Class::Name => "name",
            Class::Table => "table",
            Class::Array => "array",
            Class::Area => "area",
            Class::RangeOperator => "range_operator",
            Class::UnionOperator => "union_operator",
            Class::IntersectionOperator => "intersection_operator",
            Class::CellRefused => "cell_refused",
            Class::ArgumentCount => "argument_count",
            Class::UnboundedArea => "unbounded_area",
            Class::ArrayArgument => "array_argument",
            Class::TodayNotGiven => "today_not_given",
            Class::DateTextNotRead => "date_text_not_read",
            Class::FormatCodeNotRead => "format_code_not_read",
            Class::Cycle => "cycle",
            Class::NameArea => "name_area",
            Class::CodePageNotRead => "code_page_not_read",
            Class::IterationNotSettled => "iteration_not_settled",
            Class::ComputedCriterion => "computed_criterion",
            Class::SplitCharacter => "split_character",
            Class::LookupNotComputed => "lookup_not_computed",
        }
    }
}

/// A formula [`evaluate`] refused: why, and where.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Refusal {
    /// Why.
    pub class: Class,
    /// The byte offset in the formula's text of the token it was found at.
    pub at: usize,
    /// For [`Class::Function`] and [`Class::ArgumentCount`], the function's
    /// name as written, its qualifier included, in ASCII upper case. It may
    /// be a name the workbook's author chose: a count prints it only when
    /// it is a listed function.
    pub function: Option<String>,
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "a formula was not evaluated ({}) at byte {}",
            self.class.key(),
            self.at
        )
    }
}

impl std::error::Error for Refusal {}

/// An operand waiting on the stack: one value, an area, or an argument
/// written empty.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Item {
    /// One value.
    Value(Value),
    /// An area, and the byte offset of the token it came from.
    Area(Area, usize),
    /// An empty argument, as the second of `MOD(1,)`.
    Missing,
}

/// Where an expression is read: in the formula's own text (`None`), or in
/// a defined name's, with the byte offset of the formula's name token
/// that reached it and the name's entry in [`Names`]. Every refusal and
/// area found in a name's text is placed at that token.
type Ctx = Option<(usize, usize)>;

/// What waits to be done.
enum Task<'a> {
    /// Evaluate an expression and push its item; whether it is in a place
    /// Excel reads as an array (specs/0065 ruling H 2).
    Eval(&'a Expr, Ctx, bool),
    /// Push an empty argument.
    Missing,
    /// Apply prefix operators, the last written first, to the top value.
    Prefix(&'a [(Token, Prefix)], Ctx),
    /// Divide the top value by 100 this many times; the byte offset of the
    /// first `%`.
    Percent(usize, usize),
    /// Apply a binary operator to the two top items; the byte offset of the
    /// operator.
    Binary(Binary, usize),
    /// Apply a function to its arguments, the top items; the byte offset
    /// of its name; whether it is INDEX or OFFSET in a place Excel reads as
    /// an array (specs/0065 ruling H 2).
    Apply(Function, usize, usize, bool),
    /// `IF`'s condition is on top: take a branch.
    If(&'a [Argument], Ctx),
    /// `IFERROR`'s value is on top, or `IFNA`'s (the `bool`), which `#N/A`
    /// alone gives up: keep it, or take the alternative.
    IfError(&'a [Argument], bool, Ctx),
    /// The condition of `IFS` at this argument is on top: take its value, or
    /// read the next condition.
    Ifs(&'a [Argument], usize, Ctx),
    /// The argument of `SWITCH` at this place is on top: its expression (the
    /// first, no value held), or a value to compare with the expression
    /// held. Take its result, or read the next.
    Switch(&'a [Argument], usize, Option<Value>, Ctx),
    /// `CHOOSE`'s index is on top: take a value; the byte offset of its
    /// name.
    Choose(&'a [Argument], usize, Ctx),
    /// A name's text has given the top item: an area leaves it, marked by
    /// whether the name was written inside another name's text
    /// (`specs/0066` ruling G 5).
    Leave(bool),
}

/// A formula's value, its cells read through `cells`. A result that is 0 has
/// no sign, whatever gave it: `PRODUCT(-1,0)` and `=A1` of a cell that holds
/// `-0` are 0 (`specs/0076` ruling Q 11). Inside a formula the sign stays, and
/// changes no other value.
///
/// # Errors
///
/// A [`Refusal`] for what this part does not evaluate, or a cell the
/// caller refused.
pub fn evaluate<C: Cells + ?Sized>(formula: &Formula, cells: &mut C) -> Result<Value, Refusal> {
    let names = Names::resolve(formula, cells);
    let item = evaluate_item(formula, &names, cells)?;
    Ok(match scalar(item, cells)? {
        // The pattern takes the 0 with a sign too, equal to it.
        Value::Empty | Value::Number(0.0) => Value::Number(0.0),
        v => v,
    })
}

/// A formula's last item, its names resolved: an area stays an area. The
/// one machine [`evaluate`] and `INDIRECT` ([`indirect`]) read with.
fn evaluate_item<C: Cells + ?Sized>(
    formula: &Formula,
    names: &Names,
    cells: &mut C,
) -> Result<Item, Refusal> {
    let outer = Outer::of(&formula.expr);
    let own = cells.own_cell();
    let entered = std::cell::Cell::new(0);
    let mut tasks = vec![Task::Eval(&formula.expr, None, false)];
    let mut items: Vec<Item> = Vec::new();
    while let Some(task) = tasks.pop() {
        match task {
            Task::Eval(expr, ctx, array) => {
                let read = Read {
                    names,
                    own,
                    ctx,
                    array,
                    entered: &entered,
                };
                eval_one(expr, &read, cells, &mut tasks, &mut items)?;
            }
            Task::Missing => items.push(Item::Missing),
            Task::Leave(in_name) => {
                let item = match pop(&mut items) {
                    Item::Area(area, at) => Item::Area(area.within_name(in_name), at),
                    other => other,
                };
                items.push(item);
            }
            Task::Prefix(ops, ctx) => {
                let mut v = scalar(pop(&mut items), cells)?;
                for (token, op) in ops.iter().rev() {
                    v = prefix(*op, v, ctx.map_or(token.at, |c| c.0), cells)?;
                }
                items.push(Item::Value(v));
            }
            Task::Percent(n, at) => {
                let v = scalar(pop(&mut items), cells)?;
                let mut out = number(&v, at, cells)?.map_or_else(Value::Error, Value::number);
                for _ in 0..n {
                    out = match out {
                        Value::Number(x) => Value::number(x / 100.0),
                        other => other,
                    };
                }
                items.push(Item::Value(out));
            }
            Task::Binary(Binary::Range, at) => {
                let right = pop(&mut items);
                let left = pop(&mut items);
                items.push(range(left, right, at)?);
            }
            Task::Binary(kind, at) => {
                let right = pop(&mut items);
                let left = scalar(pop(&mut items), cells)?;
                let right = scalar(right, cells)?;
                let mut v = binary(kind, &left, &right, at, cells)?;
                // The last task is the formula's outermost operation.
                if outer == Outer::Chain && tasks.is_empty() {
                    v = near_zero(kind, &left, &right, v, at, cells)?;
                }
                items.push(Item::Value(v));
            }
            Task::Apply(f, count, at, array) => {
                let args = items.split_off(items.len().saturating_sub(count));
                // In an array place, INDEX's or OFFSET's argument after the
                // first that is an area of more than one cell is read by
                // Excel as an array (specs/0065 ruling H 2).
                if array
                    && args.iter().skip(1).any(
                        |a| matches!(a, Item::Area(area, _) if u64::from(area.rows()) * u64::from(area.columns()) > 1),
                    )
                {
                    let name = if f == Function::Offset { "OFFSET" } else { "INDEX" };
                    return Err(functions::refused(Class::ArrayArgument, at, name));
                }
                let pair = if outer == Outer::Sum && f == Function::Sum && tasks.is_empty() {
                    two_numbers(&args, cells)?
                } else {
                    None
                };
                let mut item = functions::apply(f, args, at, cells)?;
                if let (Some((a, b)), Item::Value(Value::Number(r))) = (pair, &item)
                    && near(*r, a, b)
                {
                    item = Item::Value(Value::Number(0.0));
                }
                items.push(item);
            }
            Task::If(args, ctx) => {
                let condition = scalar(pop(&mut items), cells)?;
                match functions::logical(&condition) {
                    Err(e) => items.push(Item::Value(Value::Error(e))),
                    Ok(b) => {
                        let taken = if b { 1 } else { 2 };
                        match args.get(taken) {
                            Some(arg) => branch(arg, ctx, &mut tasks, &mut items),
                            None => items.push(Item::Value(Value::Boolean(false))),
                        }
                    }
                }
            }
            Task::IfError(args, na_alone, ctx) => {
                let v = match pop(&mut items) {
                    Item::Missing => Value::Number(0.0),
                    item => scalar(item, cells)?,
                };
                match (&v, args.get(1)) {
                    (Value::Error(e), Some(arg)) if !na_alone || *e == ErrorValue::NA => {
                        branch(arg, ctx, &mut tasks, &mut items);
                    }
                    _ => items.push(Item::Value(v)),
                }
            }
            Task::Ifs(args, i, ctx) => {
                let condition = scalar(pop(&mut items), cells)?;
                match (functions::logical(&condition), args.get(i + 1)) {
                    (Err(e), _) => items.push(Item::Value(Value::Error(e))),
                    (Ok(true), Some(value)) => branch(value, ctx, &mut tasks, &mut items),
                    _ => match args.get(i + 2) {
                        Some(next) => {
                            tasks.push(Task::Ifs(args, i + 2, ctx));
                            tasks.push(argument(next, ctx));
                        }
                        None => items.push(Item::Value(Value::Error(ErrorValue::NA))),
                    },
                }
            }
            Task::Switch(args, i, held, ctx) => {
                let v = scalar(pop(&mut items), cells)?;
                // The expression, and whether this value equals it.
                let (expression, equal) = match held {
                    None => match v {
                        Value::Error(e) => (Value::Error(e), Err(e)),
                        v => (v, Ok(false)),
                    },
                    Some(x) => {
                        let equal = compare(&x, &v).map(|o| o == Ordering::Equal);
                        (x, equal)
                    }
                };
                // The value to compare next: the one after the expression,
                // or after this value's result.
                let next = if i == 0 { 1 } else { i + 2 };
                match (equal, args.get(i + 1), args.get(next)) {
                    (Err(e), ..) => items.push(Item::Value(Value::Error(e))),
                    (Ok(true), Some(result), _) => branch(result, ctx, &mut tasks, &mut items),
                    (_, _, None) => items.push(Item::Value(Value::Error(ErrorValue::NA))),
                    // One left over is the default.
                    (_, _, Some(default)) if next + 1 == args.len() => {
                        branch(default, ctx, &mut tasks, &mut items);
                    }
                    (_, _, Some(value)) => {
                        tasks.push(Task::Switch(args, next, Some(expression), ctx));
                        tasks.push(argument(value, ctx));
                    }
                }
            }
            Task::Choose(args, at, ctx) => {
                let index = scalar(pop(&mut items), cells)?;
                match number(&index, at, cells)? {
                    Err(e) => items.push(Item::Value(Value::Error(e))),
                    Ok(n) => {
                        let n = n.trunc();
                        let count = args.len() - 1;
                        if n >= 1.0 && n <= count as f64 {
                            branch(&args[n as usize], ctx, &mut tasks, &mut items);
                        } else {
                            items.push(Item::Value(Value::Error(ErrorValue::Value)));
                        }
                    }
                }
            }
        }
    }
    Ok(pop(&mut items))
}

/// `INDIRECT(ref_text, a1)` (`specs/0069`, "Lookup (P3)", and its rulings
/// G 2 to G 4): the reference a text names, read by the parser and
/// evaluated by the evaluator's own machine ([`evaluate_item`]), so that
/// it reads as the same text written in a formula reads.
///
/// - The text is accepted when it is a reference form: a reference of any
///   form, a defined name, a structured (table) reference, those joined by
///   the range or intersection operator (the last refused when evaluated, as
///   a written one is), or in parentheses. Any other text (one the parser
///   refuses, a number, a call, another operator, an empty text, a text that
///   starts `=`) is `#REF!`, as Excel gives it for every workbook; so are
///   references joined by a comma, as Excel gave (`specs/0076` ruling Q 1,
///   indirect-13).
/// - A reference with no sheet is on the calling formula's sheet. A
///   structured reference and a name take the paths the same text written
///   in a formula takes: given, or refused (`table`, `name`).
/// - A reference into another workbook, and one to a sheet the workbook does
///   not hold ([`Cells::holds_sheet`]), is `#REF!`, as Excel gave
///   (`specs/0076` ruling N 3); the same written in a formula is refused
///   when a cell of it is read. Where the caller does not know its sheets,
///   the second is refused so too; and so is a sheet written with its
///   workbook's file name in quotes, which may be this workbook.
/// - A text that names a workbook by its file name with no quotes,
///   `[Book1.xlsx]Data!A1`, reads as the same in quotes. A name or a table
///   after a workbook's file name, and anything after one with no brackets
///   (`Book1.xlsx!Rate`) that is no sheet the workbook holds, is refused as
///   [`Class::CellRefused`]: the workbook may be this one (its rulings O 4
///   and Q 7).
/// - A text whose result is not an area is `#REF!`: a name whose text
///   gives a value, and a name the caller does not give, which the
///   evaluator gives `#NAME?`. A table's name alone gives the table's
///   data, as written in a formula it does (a tagged case).
/// - A range of sheets (`Sheet1:Sheet3!A1`) is `#REF!`.
/// - A name the text reaches, at any depth, that calls `INDIRECT` is
///   refused as `name` (ruling G 2), so the reading nests one level.
/// - `a1` FALSE, an empty cell and one written empty among it, is the R1C1
///   style ([`r1c1`]); a name and a table are read in it too, and a text in
///   the A1 style is `#REF!`. An error in `a1` is itself, after an error in
///   `ref_text`.
/// - A value that is not a text is `#REF!`; an error is itself.
///
/// A refusal found inside the text is given at `INDIRECT`'s name, `at`.
fn indirect<C: Cells + ?Sized>(args: Vec<Item>, at: usize, cells: &mut C) -> Result<Item, Refusal> {
    let mut args = args.into_iter();
    let text = scalar(args.next().unwrap_or(Item::Missing), cells)?;
    let a1 = match args.next() {
        None => Ok(true),
        Some(item) => functions::logical(&scalar(item, cells)?),
    };
    let error = |e: ErrorValue| Ok(Item::Value(Value::Error(e)));
    let text = match text {
        Value::Error(e) => return error(e),
        Value::Text(t) => Some(t),
        _ => None,
    };
    let mut a1 = match a1 {
        Err(e) => return error(e),
        Ok(a1) => a1,
    };
    let mut text = text.map(|t| r1c1::quoted(&t).unwrap_or(t));
    if let (false, Some(t)) = (a1, &text) {
        match r1c1::read(t, cells.own_cell()) {
            r1c1::Read::A1(t) => (text, a1) = (Some(t), true),
            r1c1::Read::OffTheSheet => return error(ErrorValue::Ref),
            r1c1::Read::NoOwnCell => return Err(refuse(Class::Area, at)),
            r1c1::Read::Not => {}
        }
    }
    let Some(formula) = text.and_then(|t| crate::parser::parse(&t).ok()) else {
        return error(ErrorValue::Ref);
    };
    match reference_form(&formula.expr, a1, cells) {
        TextForm::Not => return error(ErrorValue::Ref),
        TextForm::Workbook => return Err(refuse(Class::CellRefused, at)),
        TextForm::Read => {}
    }
    let names = Names::resolve(&formula, cells);
    if names.calls("INDIRECT") {
        return Err(refuse(Class::Name, at));
    }
    match evaluate_item(&formula, &names, cells) {
        Ok(Item::Area(area, _)) => match sheet_held(&area, cells) {
            Some(false) => error(ErrorValue::Ref),
            _ => Ok(Item::Area(area, at)),
        },
        Ok(_) => error(ErrorValue::Ref),
        Err(r) => Err(Refusal { at, ..r }),
    }
}

/// Whether the workbook holds the sheet of an area: false for another
/// workbook's, `None` for a range of sheets, for a name with a workbook's
/// file name in it (`'[Book1.xlsx]My Data'!A1`), which may be the formula's
/// own workbook, and where the caller does not know.
pub(crate) fn sheet_held<C: Cells + ?Sized>(area: &Area, cells: &mut C) -> Option<bool> {
    match area.corners().and_then(|(sheet, ..)| sheet) {
        None => Some(true),
        Some(sheet) if sheet.workbook.is_some() => Some(false),
        Some(sheet) if sheet.sheets != Sheets::One || sheet.name.contains('[') => None,
        Some(sheet) => cells.holds_sheet(sheet),
    }
}

/// What [`reference_form`] finds a text to be.
enum TextForm {
    /// A reference form, read.
    Read,
    /// A reference form after the file name of a workbook that may be the
    /// formula's own.
    Workbook,
    /// Not a reference form, or one that is `#REF!`: over a range of sheets,
    /// joined by a comma, or in the A1 style where the text is not.
    Not,
}

/// Whether an expression is a reference form `INDIRECT` reads: a
/// reference, where `a1` says the text is in that style, a name, a
/// structured reference, those joined by the range or intersection operator,
/// or one of those in parentheses. Read with a stack of its own, not
/// recursion.
fn reference_form<C: Cells + ?Sized>(expr: &Expr, a1: bool, cells: &mut C) -> TextForm {
    let mut workbook = false;
    let mut waiting = vec![expr];
    while let Some(e) = waiting.pop() {
        match e {
            Expr::Reference { .. } if !a1 => return TextForm::Not,
            // `R[1.5]`: no table bears the name of a form of the style.
            Expr::Structured { token, qualifier }
                if !a1 && r1c1::before_a_bracket(own_text(token, qualifier.as_ref())) =>
            {
                return TextForm::Not;
            }
            Expr::Reference {
                token, qualifier, ..
            }
            | Expr::Name { token, qualifier }
            | Expr::Structured { token, qualifier } => {
                let Some(q) = qualifier else { continue };
                if q.sheets == Sheets::Range && !matches!(e, Expr::Structured { .. }) {
                    return TextForm::Not;
                }
                if q.workbook.is_some() || q.sheets != Sheets::One {
                    continue;
                }
                // A cell of a workbook named in brackets is refused when it
                // is read.
                let sheet = sheet_of(token, q);
                let read = matches!(e, Expr::Reference { .. }) && sheet.name.contains('[');
                workbook |= r1c1::names_a_workbook(&sheet.name)
                    && !read
                    && cells.holds_sheet(&sheet) != Some(true);
            }
            Expr::Group { inner, .. } => waiting.push(inner),
            // The intersection is refused when evaluated, as a written one
            // is.
            Expr::Chain { first, steps }
                if steps
                    .iter()
                    .all(|s| matches!(s.kind, Binary::Range | Binary::Intersection)) =>
            {
                waiting.push(first);
                waiting.extend(steps.iter().map(|s| &s.right));
            }
            _ => return TextForm::Not,
        }
    }
    if workbook {
        TextForm::Workbook
    } else {
        TextForm::Read
    }
}

/// The formula's outermost operation, where a result near 0 is 0
/// (`specs/0066` rulings I 5 and J 1 to J 3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Outer {
    /// A chain whose last step is `+`, `-`, `=` or `<>`, not in
    /// parentheses.
    Chain,
    /// `SUM` with two arguments, neither written empty.
    Sum,
    /// Anything else.
    Other,
}

impl Outer {
    fn of(expr: &Expr) -> Outer {
        match expr {
            Expr::Chain { steps, .. }
                if steps.last().is_some_and(|s| {
                    matches!(
                        s.kind,
                        Binary::Add | Binary::Subtract | Binary::Equal | Binary::NotEqual
                    )
                }) =>
            {
                Outer::Chain
            }
            Expr::Call {
                name,
                qualifier: None,
                arguments,
                ..
            } if name.text.eq_ignore_ascii_case("SUM")
                && arguments.len() == 2
                && arguments.iter().all(|a| a.value.is_some()) =>
            {
                Outer::Sum
            }
            _ => Outer::Other,
        }
    }
}

/// Whether `r`, the result of `a + b` or `a - b`, is near 0: its
/// magnitude at most 4 times 2^-52 times the operand larger in magnitude
/// (ruling J 1). Excel gave 0 up to 4 and kept the result from 8.
fn near(r: f64, a: f64, b: f64) -> bool {
    r.abs() <= 4.0 * f64::EPSILON * a.abs().max(b.abs())
}

/// The outermost operation's value with Excel's rule near 0: a `+` or `-`
/// whose result is near 0 gives 0; `=` of two numbers whose difference is
/// near 0 is TRUE, and `<>` its negation (rulings J 1 and J 3). Any other
/// value is returned as it is.
fn near_zero<C: Cells + ?Sized>(
    kind: Binary,
    left: &Value,
    right: &Value,
    v: Value,
    at: usize,
    cells: &C,
) -> Result<Value, Refusal> {
    Ok(match (kind, &v) {
        (Binary::Add | Binary::Subtract, Value::Number(r)) => {
            match (number(left, at, cells)?, number(right, at, cells)?) {
                (Ok(a), Ok(b)) if near(*r, a, b) => Value::Number(0.0),
                _ => v,
            }
        }
        (Binary::Equal | Binary::NotEqual, Value::Boolean(_)) => match (left, right) {
            (Value::Number(a), Value::Number(b)) if near(a - b, *a, *b) => {
                Value::Boolean(kind == Binary::Equal)
            }
            _ => v,
        },
        _ => v,
    })
}

/// `SUM`'s two arguments when each is one number: a number, or an area of
/// one cell holding one (ruling J 2).
fn two_numbers<C: Cells + ?Sized>(
    args: &[Item],
    cells: &mut C,
) -> Result<Option<(f64, f64)>, Refusal> {
    let mut out = Vec::with_capacity(2);
    for arg in args {
        let v = match arg {
            Item::Value(v) => v.clone(),
            Item::Area(area, _) if area.rows() == 1 && area.columns() == 1 => {
                scalar(arg.clone(), cells)?
            }
            _ => return Ok(None),
        };
        match v {
            Value::Number(n) => out.push(n),
            _ => return Ok(None),
        }
    }
    Ok(match out.as_slice() {
        [a, b] => Some((*a, *b)),
        _ => None,
    })
}

/// The top item; an empty value if there is none (not expected).
fn pop(items: &mut Vec<Item>) -> Item {
    items.pop().unwrap_or(Item::Value(Value::Empty))
}

/// An argument read where one value is needed.
fn argument(arg: &Argument, ctx: Ctx) -> Task<'_> {
    match &arg.value {
        Some(expr) => Task::Eval(expr, ctx, false),
        None => Task::Missing,
    }
}

/// A branch of `IF`, `IFERROR`, `CHOOSE`, `IFS`, `IFNA` or `SWITCH` is taken:
/// its expression is evaluated, or one written empty is 0.
fn branch<'a>(arg: &'a Argument, ctx: Ctx, tasks: &mut Vec<Task<'a>>, items: &mut Vec<Item>) {
    match &arg.value {
        Some(expr) => tasks.push(Task::Eval(expr, ctx, false)),
        None => items.push(Item::Value(Value::Number(0.0))),
    }
}

/// One value from an item: an area gives one cell by implicit
/// intersection.
pub(crate) fn scalar<C: Cells + ?Sized>(item: Item, cells: &mut C) -> Result<Value, Refusal> {
    match item {
        Item::Value(v) => Ok(v),
        Item::Missing => Ok(Value::Empty),
        Item::Area(area, at)
            if area.in_name() && u64::from(area.rows()) * u64::from(area.columns()) > 1 =>
        {
            Err(refuse(Class::NameArea, at))
        }
        Item::Area(area, at) => match area.locate(cells.own_cell()) {
            Located::At(row, column) => area.value(row, column, cells).map_err(|_| refuse_cell(at)),
            Located::None => Ok(Value::Error(ErrorValue::Value)),
            Located::Unknown => Err(refuse(Class::Area, at)),
        },
    }
}

/// The range operator, at the byte `operator`, on two items. Between an
/// area of the formula's own sheet unnamed and one that names a sheet it
/// is refused as range_operator: the evaluator does not know its own
/// sheet's name, and Excel gives the range when the named sheet is the
/// formula's own (specs/0065 ruling H 1).
fn range(left: Item, right: Item, operator: usize) -> Result<Item, Refusal> {
    Ok(match (left, right) {
        (Item::Value(Value::Error(e)), _) => Item::Value(Value::Error(e)),
        (Item::Area(a, _), Item::Area(b, _)) if a.sheet_unknown(&b) => {
            return Err(refuse(Class::RangeOperator, operator));
        }
        (Item::Area(a, at), Item::Area(b, _)) => a
            .span(&b)
            .map_or(Item::Value(Value::Error(ErrorValue::Value)), |s| {
                Item::Area(s, at)
            }),
        (_, Item::Value(Value::Error(e))) => Item::Value(Value::Error(e)),
        _ => Item::Value(Value::Error(ErrorValue::Value)),
    })
}

pub(crate) fn refuse(class: Class, at: usize) -> Refusal {
    Refusal {
        class,
        at,
        function: None,
    }
}

/// A cell the caller refused, found at the token at `at`.
pub(crate) fn refuse_cell(at: usize) -> Refusal {
    refuse(Class::CellRefused, at)
}

/// Each value of an area's cells in use, row by row, given to `take` until
/// it returns false.
pub(crate) fn each<C: Cells + ?Sized>(
    area: &Area,
    at: usize,
    cells: &mut C,
    mut take: impl FnMut(Value) -> bool,
) -> Result<(), Refusal> {
    let (rows, columns) = area
        .extent(cells)
        .map_err(|_| refuse(Class::UnboundedArea, at))?;
    for row in 1..=rows {
        for column in 1..=columns {
            let v = area
                .value(row, column, cells)
                .map_err(|_| refuse_cell(at))?;
            if !take(v) {
                return Ok(());
            }
        }
    }
    Ok(())
}

/// An area's extent, or its formula refused as unbounded.
pub(crate) fn extent_of<C: Cells + ?Sized>(
    area: &Area,
    at: usize,
    cells: &mut C,
) -> Result<(u32, u32), Refusal> {
    area.extent(cells)
        .map_err(|_| refuse(Class::UnboundedArea, at))
}

/// What an expression is read with: the names the formula reaches, its own
/// cell, and where it is read ([`Ctx`]).
struct Read<'n> {
    names: &'n Names,
    own: Option<(u32, u32)>,
    ctx: Ctx,
    /// Whether the expression is in a place Excel reads as an array
    /// (specs/0065 ruling H 2).
    array: bool,
    /// The name texts entered so far in this evaluation (planning's ruling
    /// E 2).
    entered: &'n std::cell::Cell<usize>,
}

impl Read<'_> {
    /// The byte offset a refusal or an area found at a token is placed at.
    fn at(&self, token_at: usize) -> usize {
        self.ctx.map_or(token_at, |c| c.0)
    }
}

/// One expression: a leaf's item is pushed; an operator's or a call's work
/// is pushed on the task stack.
fn eval_one<'a, C: Cells + ?Sized>(
    expr: &'a Expr,
    read: &Read<'a>,
    cells: &mut C,
    tasks: &mut Vec<Task<'a>>,
    items: &mut Vec<Item>,
) -> Result<(), Refusal> {
    let ctx = read.ctx;
    match expr {
        Expr::Number(t) => items.push(Item::Value(
            t.text
                .parse::<f64>()
                .map_or(Value::Error(ErrorValue::Num), Value::number),
        )),
        Expr::Text(t) => items.push(Item::Value(Value::Text(unquote_text(&t.text)))),
        Expr::Boolean(t) => items.push(Item::Value(Value::Boolean(
            t.text.eq_ignore_ascii_case("TRUE"),
        ))),
        Expr::Error { token, qualifier } => {
            let own = own_text(token, qualifier.as_ref());
            items.push(Item::Value(Value::Error(
                ErrorValue::from_text(own).unwrap_or(ErrorValue::Name),
            )));
        }
        Expr::Reference {
            token,
            reference,
            qualifier,
        } => {
            let at = read.at(token.at);
            if qualifier
                .as_ref()
                .is_some_and(|q| q.sheets == Sheets::Deleted)
            {
                items.push(Item::Value(Value::Error(ErrorValue::Ref)));
                return Ok(());
            }
            let mut shift = None;
            if ctx.is_some() {
                // In a name's text (ruling D 3): a reference names its sheet,
                // and a relative one is read from A1 at the calling cell.
                if qualifier.is_none() {
                    return Err(refuse(Class::Name, at));
                }
                if reference.components.iter().any(|c| !c.absolute) {
                    // A calling cell given as row or column 0 is not a cell
                    // (ruling E 4).
                    match read.own.and_then(|(row, column)| {
                        Some((row.checked_sub(1)?, column.checked_sub(1)?))
                    }) {
                        Some(by) => shift = Some(by),
                        None => return Err(refuse(Class::Name, at)),
                    }
                }
            }
            let sheet = qualifier.as_ref().map(|q| sheet_of(token, q));
            items.push(Item::Area(
                area_of(sheet, reference, shift).within_name(read.ctx.is_some()),
                at,
            ));
        }
        Expr::Structured { token, qualifier } => {
            let at = read.at(token.at);
            let found = if qualifier.is_some() {
                None
            } else {
                table::split(&token.text)
                    .and_then(|(name, spec)| cells.table(name).map(|t| (t, spec)))
            };
            let Some((t, spec)) = found else {
                return Err(refuse(Class::Table, at));
            };
            push_table(&t, &spec, read, at, items)?;
        }
        Expr::Name { token, qualifier } => {
            let at = read.at(token.at);
            let sheet = qualifier.as_ref().map(|q| sheet_of(token, q));
            if sheet.as_ref().is_some_and(|s| s.sheets == Sheets::Deleted) {
                items.push(Item::Value(Value::Error(ErrorValue::Ref)));
                return Ok(());
            }
            if !names::asked(sheet.as_ref()) {
                return Err(refuse(Class::Name, at));
            }
            let written = own_text(token, qualifier.as_ref());
            let entry = read
                .names
                .index(read.ctx.map(|c| c.1), sheet.as_ref(), written);
            match entry.map(|i| (i, read.names.state(i))) {
                Some((i, State::Body { formula, relative })) => {
                    if *relative && read.own.is_none() {
                        return Err(refuse(Class::Name, at));
                    }
                    // Each text entered is counted; past the limit the
                    // formula is refused (ruling E 2).
                    let entered = read.entered.get() + 1;
                    if entered > names::MAX_READS {
                        return Err(refuse(Class::Name, at));
                    }
                    read.entered.set(entered);
                    tasks.push(Task::Leave(read.ctx.is_some()));
                    tasks.push(Task::Eval(&formula.expr, Some((at, i)), read.array));
                }
                Some((_, State::Missing)) => {
                    // A table's name alone gives its data.
                    match sheet
                        .is_none()
                        .then(|| cells.table(Some(written)))
                        .flatten()
                    {
                        Some(t) => push_table(&t, &table::Spec::data(), read, at, items)?,
                        None => items.push(Item::Value(Value::Error(ErrorValue::Name))),
                    }
                }
                Some((_, State::Refused)) | None => return Err(refuse(Class::Name, at)),
            }
        }
        // TYPE of an array constant is told by its written form: an array is
        // evaluated nowhere. The name holds its qualifier, where it has one.
        Expr::Call {
            name, arguments, ..
        } if name.text.eq_ignore_ascii_case("TYPE")
            && matches!(
                arguments.as_slice(),
                [Argument { value: Some(e), .. }] if matches!(bare(e), Expr::Array(_))
            ) =>
        {
            items.push(Item::Value(Value::Number(information::ARRAY)));
        }
        Expr::Call {
            name,
            qualifier,
            arguments,
            ..
        } => call(
            name,
            qualifier.is_some(),
            arguments,
            read.names,
            tasks,
            ctx,
            read.array,
        )?,
        Expr::Array(array) => return Err(refuse(Class::Array, read.at(array.open.at))),
        Expr::Group { inner, .. } => tasks.push(Task::Eval(inner, ctx, read.array)),
        Expr::Prefix { ops, operand } => {
            tasks.push(Task::Prefix(ops, ctx));
            tasks.push(Task::Eval(operand, ctx, false));
        }
        Expr::Percent { operand, ops } => {
            tasks.push(Task::Percent(ops.len(), read.at(ops[0].at)));
            tasks.push(Task::Eval(operand, ctx, false));
        }
        Expr::Chain { first, steps } => {
            for step in steps {
                let class = match step.kind {
                    Binary::Union => Some(Class::UnionOperator),
                    Binary::Intersection => Some(Class::IntersectionOperator),
                    _ => None,
                };
                if let Some(class) = class {
                    return Err(refuse(class, read.at(step.op.at)));
                }
            }
            // The operands of the range operator alone keep the array
            // place: each gives a reference.
            let array = read.array && steps.iter().all(|s| s.kind == Binary::Range);
            for step in steps.iter().rev() {
                tasks.push(Task::Binary(step.kind, read.at(step.op.at)));
                tasks.push(Task::Eval(&step.right, ctx, array));
            }
            tasks.push(Task::Eval(first, ctx, array));
        }
    }
    Ok(())
}

/// A table reference's item pushed: its area, or the error it gives.
fn push_table(
    t: &Table,
    spec: &table::Spec,
    read: &Read<'_>,
    at: usize,
    items: &mut Vec<Item>,
) -> Result<(), Refusal> {
    match table::area(t, spec, read.own) {
        table::Got::Area(area) => items.push(Item::Area(area.within_name(read.ctx.is_some()), at)),
        table::Got::Error(e) => items.push(Item::Value(Value::Error(e))),
        table::Got::Refused => return Err(refuse(Class::Table, at)),
    }
    Ok(())
}

/// A call reached: refused, or its work pushed.
fn call<'a>(
    name: &Token,
    qualified: bool,
    arguments: &'a [Argument],
    names: &Names,
    tasks: &mut Vec<Task<'a>>,
    ctx: Ctx,
    array: bool,
) -> Result<(), Refusal> {
    let at = ctx.map_or(name.at, |c| c.0);
    let upper = name.text.to_ascii_uppercase();
    let found = if qualified {
        None
    } else {
        functions::find(&upper)
    };
    let Some((f, fewest, most)) = found else {
        return Err(functions::refused(Class::Function, at, &upper));
    };
    if arguments.len() < fewest || arguments.len() > most || !functions::fits(f, arguments.len()) {
        return Err(functions::refused(Class::ArgumentCount, at, &upper));
    }
    // Arguments Excel reads as arrays (specs/0063 rulings I 1, K 2 and
    // L 3).
    let as_array = |i: usize| match f {
        Function::SumProduct => true,
        Function::Large
        | Function::Index
        | Function::Rows
        | Function::Columns
        | Function::Small
        | Function::Percentile
        | Function::Quartile
        | Function::TrimMean
        | Function::PercentRank => i == 0,
        Function::Match | Function::VLookup | Function::HLookup | Function::XMatch => i == 1,
        Function::XLookup => i == 1 || i == 2,
        Function::Lookup => i >= 1,
        Function::Slope | Function::Intercept | Function::Correl => true,
        Function::CovarianceP | Function::CovarianceS => true,
        Function::Pearson | Function::Rsq | Function::Steyx => true,
        Function::SumX2MY2 | Function::SumX2PY2 | Function::SumXMY2 => true,
        Function::Forecast => i >= 1,
        Function::Irr | Function::Mirr => i == 0,
        Function::Xnpv => i >= 1,
        Function::DAverage
        | Function::DSum
        | Function::DCount
        | Function::DMax
        | Function::DMin
        | Function::DCountA
        | Function::DGet
        | Function::DProduct
        | Function::DStdev
        | Function::DStdevP
        | Function::DVar
        | Function::DVarP => i == 0 || i == 2,
        _ => false,
    };
    let within = ctx.map(|c| c.1);
    let form = |sheet: Option<&Sheet>, written: &str| names.form(within, sheet, written);
    if arguments
        .iter()
        .enumerate()
        .any(|(i, arg)| as_array(i) && arg.value.as_ref().is_some_and(|e| !read_as_array(e, &form)))
    {
        return Err(functions::refused(Class::ArrayArgument, at, &upper));
    }
    // INDEX or OFFSET in an array place gives a reference there (ruling
    // E 3): its first argument keeps the place (ruling H 2).
    let reference = array && matches!(f, Function::Index | Function::Offset);
    let push = |i: usize, arg: &'a Argument, tasks: &mut Vec<Task<'a>>| match &arg.value {
        Some(expr) => tasks.push(Task::Eval(expr, ctx, as_array(i) || (reference && i == 0))),
        None => tasks.push(Task::Missing),
    };
    match f {
        Function::If => tasks.push(Task::If(arguments, ctx)),
        Function::IfError => tasks.push(Task::IfError(arguments, false, ctx)),
        Function::IfNa => tasks.push(Task::IfError(arguments, true, ctx)),
        Function::Ifs => tasks.push(Task::Ifs(arguments, 0, ctx)),
        Function::Switch => tasks.push(Task::Switch(arguments, 0, None, ctx)),
        Function::Choose => tasks.push(Task::Choose(arguments, at, ctx)),
        // Each reference a comma joins in the argument, evaluated alone.
        Function::IsRef | Function::Areas => {
            let joined = arguments[0].value.as_ref().map(joined).unwrap_or_default();
            tasks.push(Task::Apply(f, joined.len(), at, false));
            tasks.extend(joined.iter().rev().map(|e| Task::Eval(e, ctx, false)));
            return Ok(());
        }
        _ => {
            tasks.push(Task::Apply(f, arguments.len(), at, reference));
            for (i, arg) in arguments.iter().enumerate().rev() {
                push(i, arg, tasks);
            }
            return Ok(());
        }
    }
    // The lazy six: their first argument now, the rest when taken.
    push(0, &arguments[0], tasks);
    Ok(())
}

/// The expressions that `,` joins in an argument, inside parentheses of
/// their own, from the left; any other expression alone (`specs/0076` ruling
/// N 9). Read with a stack of its own, not recursion.
fn joined(expr: &Expr) -> Vec<&Expr> {
    let mut out = Vec::new();
    let mut waiting = vec![expr];
    while let Some(e) = waiting.pop() {
        match bare(e) {
            Expr::Chain { first, steps } if steps.iter().all(|s| s.kind == Binary::Union) => {
                waiting.extend(steps.iter().rev().map(|s| &s.right));
                waiting.push(first);
            }
            _ => out.push(e),
        }
    }
    out
}

/// An expression with the parentheses round it taken off.
fn bare(mut expr: &Expr) -> &Expr {
    while let Expr::Group { inner, .. } = expr {
        expr = inner;
    }
    expr
}

/// A name's form in a place Excel reads as an array, by its sheet and its
/// text as written: (admitted there, holds no reference) (`Names::form`).
type NameForm<'f> = dyn Fn(Option<&Sheet>, &str) -> (bool, bool) + 'f;

/// The form of a name as written in a formula; a name not asked of the
/// caller is refused when reached, and passes here.
fn name_form(token: &Token, qualifier: Option<&Qualifier>, form: &NameForm<'_>) -> (bool, bool) {
    let sheet = qualifier.map(|q| sheet_of(token, q));
    if !names::asked(sheet.as_ref()) {
        return (true, true);
    }
    form(sheet.as_ref(), own_text(token, qualifier))
}

/// Whether an argument Excel reads as an array may be here (specs/0063
/// rulings I 1 and K 2, specs/0065 ruling E 1): a reference form
/// ([`reference_or_literal`]), or an expression that holds no reference,
/// table reference or call anywhere (`-1`, `2*3`), whose value is the same
/// read as an array or as one value. A name is tested by its text
/// (`form`).
fn read_as_array(expr: &Expr, form: &NameForm<'_>) -> bool {
    reference_or_literal(expr, form) || holds_no_reference(expr, form)
}

/// Whether an expression holds no reference, table reference or call
/// anywhere, nor a name whose text holds one. Read with a stack of its
/// own, not recursion.
fn holds_no_reference(expr: &Expr, form: &NameForm<'_>) -> bool {
    let mut waiting = vec![expr];
    while let Some(e) = waiting.pop() {
        match e {
            Expr::Name { token, qualifier } => {
                if !name_form(token, qualifier.as_ref(), form).1 {
                    return false;
                }
            }
            Expr::Reference { .. } | Expr::Structured { .. } | Expr::Call { .. } => return false,
            Expr::Number(_)
            | Expr::Text(_)
            | Expr::Boolean(_)
            | Expr::Error { .. }
            | Expr::Array(_) => {}
            Expr::Group { inner, .. } => waiting.push(inner),
            Expr::Prefix { operand, .. } | Expr::Percent { operand, .. } => waiting.push(operand),
            Expr::Chain { first, steps } => {
                waiting.push(first);
                waiting.extend(steps.iter().map(|s| &s.right));
            }
        }
    }
    true
}

/// Whether an expression is a reference, a name, a table reference, those
/// joined by the range operator, a literal, or one of those in parentheses.
/// A table reference passes (specs/0063 ruling K 2): it gives the area it
/// names when reached. A name passes when its text is admitted in an array
/// place (specs/0065 ruling E 1). A call of INDEX or OFFSET passes when its
/// first argument is a reference form that is not a literal: each gives a
/// reference (specs/0065 ruling E 3; its other arguments are read when it
/// is). A call of INDIRECT passes: it gives a reference or an error
/// (`specs/0069` ruling G 2). Read with a stack of its own, not recursion.
fn reference_or_literal(expr: &Expr, form: &NameForm<'_>) -> bool {
    let mut waiting = vec![expr];
    while let Some(e) = waiting.pop() {
        match e {
            Expr::Name { token, qualifier } => {
                if !name_form(token, qualifier.as_ref(), form).0 {
                    return false;
                }
            }
            // INDIRECT gives a reference or an error, whatever its text
            // (specs/0069 ruling G 2; the note's choice).
            Expr::Call {
                name,
                qualifier: None,
                ..
            } if matches!(
                functions::find(&name.text.to_ascii_uppercase()),
                Some((Function::Indirect, _, _))
            ) => {}
            Expr::Call {
                name,
                qualifier: None,
                arguments,
                ..
            } if matches!(
                functions::find(&name.text.to_ascii_uppercase()),
                Some((Function::Index | Function::Offset, _, _))
            ) =>
            {
                match arguments.first().and_then(|a| a.value.as_ref()) {
                    Some(first) if !literal(first) => waiting.push(first),
                    _ => return false,
                }
            }
            Expr::Reference { .. }
            | Expr::Structured { .. }
            | Expr::Number(_)
            | Expr::Text(_)
            | Expr::Boolean(_)
            | Expr::Error { .. } => {}
            Expr::Group { inner, .. } => waiting.push(inner),
            Expr::Chain { first, steps } if steps.iter().all(|s| s.kind == Binary::Range) => {
                waiting.push(first);
                waiting.extend(steps.iter().map(|s| &s.right));
            }
            _ => return false,
        }
    }
    true
}

/// Whether an expression is a literal number, text, boolean or error, or
/// one in parentheses.
fn literal(expr: &Expr) -> bool {
    matches!(
        bare(expr),
        Expr::Number(_) | Expr::Text(_) | Expr::Boolean(_) | Expr::Error { .. }
    )
}

/// The area a reference names; in a name's text, `shift` moves each
/// component not held by `$` by (rows, columns), wrapping at the sheet's
/// edge (ruling D 3).
pub(crate) fn area_of(
    sheet: Option<Sheet>,
    reference: &emend::refs::Reference,
    shift: Option<(u32, u32)>,
) -> Area {
    let of = |axis| {
        reference
            .components
            .iter()
            .filter(move |c| c.axis == axis)
            .map(move |c| match shift {
                Some((rows, columns)) if !c.absolute => {
                    let (by, max) = if axis == Axis::Row {
                        (rows, MAX_ROW)
                    } else {
                        (columns, MAX_COLUMN)
                    };
                    let moved = (u64::from(c.index) - 1 + u64::from(by)) % u64::from(max) + 1;
                    u32::try_from(moved).unwrap_or(c.index)
                }
                _ => c.index,
            })
    };
    let mut rows = of(Axis::Row);
    let mut columns = of(Axis::Column);
    let (first_row, last_row) = match reference.form {
        Form::Columns => (1, MAX_ROW),
        _ => {
            let first = rows.next().unwrap_or(1);
            (first, rows.next().unwrap_or(first))
        }
    };
    let (first_column, last_column) = match reference.form {
        Form::Rows => (1, MAX_COLUMN),
        _ => {
            let first = columns.next().unwrap_or(1);
            (first, columns.next().unwrap_or(first))
        }
    };
    Area::cells(sheet, (first_row, first_column), (last_row, last_column))
}

/// A text literal's value: the quotes removed, a doubled quote made one.
fn unquote_text(text: &str) -> String {
    let inner = text
        .strip_prefix('"')
        .and_then(|t| t.strip_suffix('"'))
        .unwrap_or(text);
    inner.replace("\"\"", "\"")
}

/// A token's own text, after its qualifier and `!`.
pub(crate) fn own_text<'t>(token: &'t Token, qualifier: Option<&Qualifier>) -> &'t str {
    match qualifier {
        Some(q) => {
            let after = q.range.end.saturating_sub(token.at) + 1;
            token.text.get(after..).unwrap_or(&token.text)
        }
        None => &token.text,
    }
}

/// The sheet a qualifier names, read from the token's text.
pub(crate) fn sheet_of(token: &Token, q: &Qualifier) -> Sheet {
    let start = q.range.start.saturating_sub(token.at);
    let end = q.range.end.saturating_sub(token.at);
    let mut text = token.text.get(start..end).unwrap_or("");
    if q.quoted {
        text = text
            .strip_prefix('\'')
            .and_then(|t| t.strip_suffix('\''))
            .unwrap_or(text);
    }
    if q.workbook.is_some()
        && text.starts_with('[')
        && let Some(close) = text.find(']')
    {
        text = &text[close + 1..];
    }
    let name = if q.quoted {
        text.replace("''", "'")
    } else {
        text.to_string()
    };
    Sheet {
        workbook: q.workbook,
        name,
        sheets: q.sheets,
    }
}

/// A value read as a number for an operator or for a function's number
/// argument (`specs/0064` ruling F 7): as [`Value::to_number`] reads it, and
/// a text that reads as no number is asked of the date reader
/// ([`dates::text_to_date`], in the caller's date system). A date gives its
/// serial; a text the reader does not read but Excel may read as a date is
/// refused as [`Class::DateTextNotRead`] at `at`; any other text is
/// `#VALUE!`. An aggregate over an area still skips the area's texts.
///
/// # Errors
///
/// The refusal; the value's own error, or `#VALUE!`, is the inner result.
pub(crate) fn number<C: Cells + ?Sized>(
    v: &Value,
    at: usize,
    cells: &C,
) -> Result<Result<f64, ErrorValue>, Refusal> {
    match v {
        Value::Text(t) if crate::value::text_to_number_in_arithmetic(t).is_none() => {
            match dates::text_to_date(t, cells.date_system(), cells.today()) {
                dates::DateText::Serial(serial) => Ok(Ok(serial)),
                dates::DateText::NotRead => Err(refuse(Class::DateTextNotRead, at)),
                dates::DateText::TodayNotGiven => Err(refuse(Class::TodayNotGiven, at)),
                dates::DateText::NotADate => Ok(Err(ErrorValue::Value)),
            }
        }
        _ => Ok(v.to_number()),
    }
}

/// A prefix operator on a value; `at` is the operator's byte offset.
fn prefix<C: Cells + ?Sized>(op: Prefix, v: Value, at: usize, cells: &C) -> Result<Value, Refusal> {
    Ok(match op {
        Prefix::Plus => v,
        Prefix::Minus => number(&v, at, cells)?.map_or_else(Value::Error, |n| Value::number(-n)),
    })
}

/// A binary operator on two values (the range operator is applied to the
/// items before, and the union and intersection operators are refused
/// before they are reached); `at` is the operator's byte offset.
fn binary<C: Cells + ?Sized>(
    kind: Binary,
    left: &Value,
    right: &Value,
    at: usize,
    cells: &C,
) -> Result<Value, Refusal> {
    Ok(match kind {
        Binary::Concatenate => match (left.to_text(), right.to_text()) {
            (Err(e), _) | (_, Err(e)) => Value::Error(e),
            (Ok(mut l), Ok(r)) => {
                l.push_str(&r);
                Value::Text(cut_to_cell(l))
            }
        },
        Binary::Equal
        | Binary::NotEqual
        | Binary::Less
        | Binary::LessOrEqual
        | Binary::Greater
        | Binary::GreaterOrEqual => match compare(left, right) {
            Err(e) => Value::Error(e),
            Ok(o) => Value::Boolean(match kind {
                Binary::Equal => o == Ordering::Equal,
                Binary::NotEqual => o != Ordering::Equal,
                Binary::Less => o == Ordering::Less,
                Binary::LessOrEqual => o != Ordering::Greater,
                Binary::Greater => o == Ordering::Greater,
                _ => o != Ordering::Less,
            }),
        },
        _ => {
            let l = match number(left, at, cells)? {
                Ok(n) => n,
                Err(e) => return Ok(Value::Error(e)),
            };
            let r = match number(right, at, cells)? {
                Ok(n) => n,
                Err(e) => return Ok(Value::Error(e)),
            };
            arithmetic(kind, l, r)
        }
    })
}

/// A text cut to the first [`MAX_TEXT`] UTF-16 code units a cell holds; a
/// character the cut would split is dropped whole (ruling J 10).
pub(crate) fn cut_to_cell(mut text: String) -> String {
    let mut units = 0;
    let mut end = text.len();
    for (i, c) in text.char_indices() {
        units += c.len_utf16();
        if units > MAX_TEXT {
            end = i;
            break;
        }
    }
    text.truncate(end);
    text
}

/// Whether `x` is an odd whole number.
fn odd_whole(x: f64) -> bool {
    x.fract() == 0.0 && x.rem_euclid(2.0) == 1.0
}

/// `+ - * / ^` on two numbers.
pub(crate) fn arithmetic(kind: Binary, l: f64, r: f64) -> Value {
    match kind {
        Binary::Add => Value::number(l + r),
        Binary::Subtract => Value::number(l - r),
        Binary::Multiply => Value::number(l * r),
        Binary::Divide => {
            if r == 0.0 {
                Value::Error(ErrorValue::Div0)
            } else {
                Value::number(l / r)
            }
        }
        Binary::Power => {
            if l == 0.0 && r == 0.0 {
                Value::Error(ErrorValue::Num)
            } else if l == 0.0 && r < 0.0 {
                Value::Error(ErrorValue::Div0)
            } else if l < 0.0 && r.fract() != 0.0 && odd_whole(1.0 / r) {
                // `(-8)^(1/3)` (specs/0066 ruling J 5).
                Value::number(-precise::exp(r * precise::ln(-l)))
            } else {
                Value::number(precise::power(l, r))
            }
        }
        _ => Value::Error(ErrorValue::Value),
    }
}

#[cfg(test)]
mod tests;
