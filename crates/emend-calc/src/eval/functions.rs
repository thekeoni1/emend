//! The functions (`specs/0063-calc-functions-first-set.md`, "Areas and calls
//! (P2)", "Aggregates (P3)" and "Lookup and the comparison (P4)"; and
//! `specs/0064-calc-functions-second-set.md`, "Dates (P1)" and "Text and
//! the rest (P2)"): the nine of logic and information and the three of
//! arithmetic here; the nine aggregates in `super::aggregate`, the five
//! by criteria in `super::criteria`, the seven of lookup and reference in
//! `super::lookup`, the ten of dates in [`super::dates`], the seven of
//! text in `super::text`, and `PMT` and `SLOPE` in `super::numeric`.
//! `specs/0068-calc-functions-third-set.md`, "Logic, information, counting
//! and statistics (P1)", adds `OR` here, the ten of information in
//! `super::information`, and its eighteen of counting and statistics:
//! `COUNT`, `COUNTBLANK`, `AVERAGEA`, `MAXA`, `MINA`, `PRODUCT`, `STDEV`,
//! `STDEVP`, `VAR`, `VARP` and `SMALL` in `super::aggregate`; `MEDIAN`,
//! `MODE`, `PERCENTILE` and `QUARTILE` in `super::statistics`;
//! `AVERAGEIFS` in `super::criteria`; `INTERCEPT` and `CORREL` in
//! `super::numeric`. Its "Math (P2)" adds the sixteen of math in
//! `super::math`, which share `ROUND`'s code (`decimal_round`).
//! `specs/0069-calc-functions-fourth-set.md`, "Text (P1)", adds the
//! fourteen of text in `super::text`, and its "Date and time (P2)" the
//! eleven of date and time in `super::dates`, and its "Lookup (P3)" the
//! six of lookup in `super::lookup` (`INDIRECT` in `super`).
//! `specs/0070-calc-functions-fifth-set.md`, "Financial (P1)", adds the
//! eight financial functions in `super::financial`, which share `PMT`'s
//! reader, type and shrink; its "Database (P2)" the five database
//! functions in `super::database`, which read their criteria with the
//! criteria's reader. `specs/0074-calc-newer-functions.md`, "Logic, text,
//! by criteria, lookup and information (P2)", adds fourteen newer than the
//! standard's list: `XOR` here, `IFS`, `IFNA` and `SWITCH` in `super`,
//! `CONCAT` and `TEXTJOIN` in `super::join`, `NUMBERVALUE`, `UNICHAR` and
//! `UNICODE` in `super::text`, `MAXIFS` and `MINIFS` in `super::criteria`,
//! `XLOOKUP` and `XMATCH` in `super::lookup`, and `ISFORMULA` in
//! `super::information`. Its "Statistics, rounding and dates (P3)" adds
//! seventeen: `STDEV.S`, `STDEV.P`, `VAR.S`, `VAR.P`, `MODE.SNGL`,
//! `PERCENTILE.INC`, `QUARTILE.INC` and `RANK.EQ` are second names of the
//! older functions' values, with limits of their own; `RANK.AVG` is in
//! `super::aggregate`, `COVARIANCE.P` and `COVARIANCE.S` in
//! `super::numeric`, `CEILING.MATH` and `FLOOR.MATH` in `super::math`, and
//! `ISOWEEKNUM`, `DAYS`, `NETWORKDAYS.INTL` and `WORKDAY.INTL` in
//! `super::dates`. `specs/0075-calc-math-and-statistics.md`, "Math (P1)",
//! adds twenty-four: the thirteen of angles and hyperbolas with `DEGREES`,
//! `RADIANS` and `SQRTPI` in `super::angles`, and `EVEN`, `ODD`, `FACT`,
//! `COMBIN`, `PERMUT`, `QUOTIENT`, `GCD` and `LCM` in `super::whole`. Its
//! "Statistics (P2)" adds twenty-three: `AVEDEV`, `DEVSQ`, `GEOMEAN`,
//! `HARMEAN`, `SKEW`, `KURT`, `TRIMMEAN`, `PERCENTRANK` and `STANDARDIZE` in
//! `super::statistics`; `STDEVA`, `STDEVPA`, `VARA` and `VARPA` in
//! `super::aggregate`; `PEARSON`, `RSQ`, `STEYX`, `FORECAST`, `SUMX2MY2`,
//! `SUMX2PY2` and `SUMXMY2` in `super::numeric`; and `COVAR`, `FISHER` and
//! `FISHERINV`, second names of `COVARIANCE.P`, `ATANH` and `TANH`.
//! `specs/0076-calc-financial-database-and-limits.md`, "Financial (P2)",
//! adds eleven in `super::finance_more`: `SLN`, `SYD`, `DB`, `DDB`,
//! `EFFECT`, `NOMINAL`, `CUMIPMT`, `CUMPRINC`, `ISPMT`, `MIRR` and `XNPV`. Its
//! "Database, information and text (P3)" adds thirteen: `DCOUNTA`, `DGET`,
//! `DPRODUCT`, `DSTDEV`, `DSTDEVP`, `DVAR` and `DVARP` in `super::database`;
//! `TYPE`, `ERROR.TYPE`, `ISREF` and `AREAS` in `super::information`; and
//! `FIXED` and `DOLLAR` in `super::text`.
//!
//! A call names a function of [`FUNCTIONS`], its name compared in ASCII
//! upper case, or is refused as [`Class::Function`] with its name kept; a
//! name with a qualifier (`[1]!F(...)`) is refused so. The whole name is
//! compared, a prefix included: a function newer than the standard's list
//! is known by the name a file stores, most often with `_xlfn.`, and
//! `_xlfn.SUM` names no function (`specs/0074-calc-newer-functions.md`,
//! "The stored names (P1)" and ruling A). An argument count outside the
//! function's limits is refused as [`Class::ArgumentCount`], as
//! is an even count for `SUMIFS`, `AVERAGEIFS`, `MAXIFS` and `MINIFS` and
//! an odd one for `COUNTIFS` and `IFS`, whose arguments go in pairs.
//!
//! `IF`, `IFERROR`, `CHOOSE`, `IFS`, `IFNA` and `SWITCH` evaluate only the
//! arguments they take; the evaluator does that (`super`). The others take their arguments read left
//! to right, and a function that reads a value from more than one argument
//! takes the first argument's error first.
//!
//! # Arguments
//!
//! - Where one value is needed, an area gives one cell by implicit
//!   intersection ([`super::area`]); with no own cell known, an area of more
//!   than one cell is refused as [`Class::Area`].
//! - A missing argument (the second of `MOD(1,)`) is an empty value: 0 in
//!   arithmetic, `FALSE` as a logical.
//! - A logical is read from a number (not 0 is `TRUE`), a boolean, an empty
//!   value (`FALSE`), or the texts `TRUE` and `FALSE` in any case; any
//!   other text is `#VALUE!`.
//!
//! # The functions
//!
//! - `TRUE()`, `FALSE()`: the boolean. `NA()`: `#N/A`.
//! - `NOT(x)`: the logical of `x`, negated.
//! - `AND(x, ...)`: `TRUE` when every logical read is `TRUE`. An argument
//!   written as a value gives a logical as above. An area, a reference to
//!   one cell included, gives the logical of each number and boolean in
//!   it, row by row, and skips its texts and empty cells. An error in an
//!   argument or an area is the result, the first in that order. With no
//!   logical read at all the result is `#VALUE!`.
//! - `OR(x, ...)`: `TRUE` when any logical read is `TRUE`; its arguments
//!   are read as `AND` reads them, by the same reader (`specs/0068`).
//! - `XOR(x, ...)`: `TRUE` when the logicals read that are `TRUE` are odd
//!   in number; its arguments are read as `AND` reads them.
//! - `IFS(x1, v1, x2, v2, ...)`: the conditions are read left to right, each
//!   as `IF`'s is; the value of the first that is `TRUE` is the result, as
//!   `IF`'s branch is, and `#N/A` when none is. A condition's error is the
//!   result.
//! - `SWITCH(x, v1, r1, v2, r2, ..., default)`: `x` is compared with the
//!   values left to right, and the result beside the first equal one is
//!   taken; with none, the default, or `#N/A` when none is written.
//! - `IFNA(x, alternative)`: `IFERROR` for `#N/A` alone.
//! - `IF(x, then, else)`: the logical of `x` takes `then` or `else`; the
//!   one taken is the result as it is, a reference included.
//! - `IFERROR(x, alternative)`: `x`'s value, or `alternative` when it is
//!   an error. The kept value is one value; the alternative is given as it
//!   is, an area included, as `IF`'s branch is.
//! - `CHOOSE(i, v1, ...)`: `i` read as a number and truncated toward 0
//!   picks one of the values; outside 1 to their count it is `#VALUE!`.
//! - `ISNUMBER(x)`: whether `x`'s value is a number; never an error.
//! - `ABS(x)`; `MOD(n, d)`; `ROUND(x, digits)`.
//!
//! # Choices where Excel's behaviour was not certain
//!
//! Each is a rule chosen here and named in the P2 stop report; the
//! comparison of P4 and the Excel check of part 6 test them.
//!
//! - `ROUND`: `digits` is truncated toward 0. The number is first rounded
//!   to 15 significant digits, as Excel shows it, and that decimal is then
//!   rounded half away from 0, so `ROUND(2.675,2)` is 2.68 though the
//!   double is below 2.675. Negative digits round to tens, hundreds and so
//!   on (`ROUND(1250,-2)` is 1300); a rounding to exactly 15 significant
//!   digits gives that 15-digit decimal (`ROUND(0.1+0.2,15)` is 0.3); one
//!   to more than 15 gives the number unchanged; one to fewer than the
//!   first gives 0. A result past the largest double is `#NUM!`.
//! - `MOD`: the result has the divisor's sign: the remainder of the
//!   division, exact as the doubles give it, plus the divisor when the
//!   signs differ. A result that is then the divisor itself is 0, so
//!   `MOD(-1E-20,1)` is 0, as Excel gave it (`specs/0066` ruling J 7). A
//!   divisor of 0 is `#DIV/0!`. A quotient of magnitude 1E15/7 or more is
//!   `#NUM!`: Excel gave it for `MOD(1E15,7)` and `MOD(1E15+1,7)` (ruling
//!   J 4). That is the point read; where Excel's limit lies between it and
//!   the largest quotient read with a number (7/3) is unread, and so is
//!   whether the limit is on the quotient or on the number.
//! - `AND`: a missing argument (`AND(TRUE,)`) is `FALSE`; an empty value
//!   given as a value, not as a cell of an area (as `IFERROR` gives for an
//!   empty cell), is the number 0, so `FALSE`, as Excel gave it
//!   (`specs/0066` ruling J 6, round 2's R3e). `OR` shares the reader, so
//!   these hold for it too; for `OR` they are unread.
//! - `IF`: takes 2 or 3 arguments, as Excel's own entry of the function
//!   does (OpenFormula allows 1). With 2 and a false condition the result
//!   is `FALSE`. A branch written but empty (`IF(TRUE,,1)`) is 0.
//! - `CHOOSE`: the index is read as arithmetic reads it, so `TRUE` is 1
//!   and the text `"2"` is 2. A value picked that is written but empty is 0.
//! - `IFERROR`: its first argument is one value (an area gives one cell by
//!   implicit intersection). An empty cell there gives an empty value: 0
//!   as the formula's value, the empty text in `&`. A missing first
//!   argument is 0.
//! - `ISNUMBER`: an area gives one cell by implicit intersection; where
//!   that is `#VALUE!` the result is `FALSE`.
//! - A text read as a logical is `TRUE` or `FALSE` only; `"1"` and `"yes"`
//!   are `#VALUE!`.
//! - `IFS` and `SWITCH`: a value or a result written empty is 0, as `IF`'s
//!   branch is. `SWITCH` compares as the operator `=` does: case ignored, no
//!   wildcard, a number never equal to a text, an empty cell equal to 0, the
//!   empty text and `FALSE`; two numbers as doubles, without the operator's
//!   rule near 0, which is the outermost operation's alone. An error in `x`,
//!   or in a value reached, is the result.
//! - `IFNA` of an empty cell follows `IFERROR`'s rule above.
//! - An argument count outside the limits is refused here; Excel does not
//!   let such a formula be entered, and what it does with one in a file is
//!   not known.

use super::area::Area;
use super::{Cells, Class, Item, Refusal, each, number, scalar};
use crate::value::{ErrorValue, Value};

/// The functions, with their argument limits: name, function, fewest,
/// most. One newer than the standard's list is under the name a file
/// stores (`specs/0074` ruling A). A function under two names is one value,
/// the older name first (its ruling L 1).
pub const FUNCTIONS: [(&str, Function, usize, usize); 243] = [
    ("IF", Function::If, 2, 3),
    ("IFERROR", Function::IfError, 2, 2),
    ("AND", Function::And, 1, 255),
    ("NOT", Function::Not, 1, 1),
    ("TRUE", Function::True, 0, 0),
    ("FALSE", Function::False, 0, 0),
    ("NA", Function::Na, 0, 0),
    ("ISNUMBER", Function::IsNumber, 1, 1),
    ("CHOOSE", Function::Choose, 2, 255),
    ("ABS", Function::Abs, 1, 1),
    ("MOD", Function::Mod, 2, 2),
    ("ROUND", Function::Round, 2, 2),
    ("SUM", Function::Sum, 1, 255),
    ("AVERAGE", Function::Average, 1, 255),
    ("MIN", Function::Min, 1, 255),
    ("MAX", Function::Max, 1, 255),
    ("COUNTA", Function::CountA, 1, 255),
    ("LARGE", Function::Large, 2, 2),
    ("RANK", Function::Rank, 2, 3),
    ("SUBTOTAL", Function::Subtotal, 2, 255),
    ("SUMPRODUCT", Function::SumProduct, 1, 255),
    ("SUMIF", Function::SumIf, 2, 3),
    ("SUMIFS", Function::SumIfs, 3, 255),
    ("COUNTIF", Function::CountIf, 2, 2),
    ("COUNTIFS", Function::CountIfs, 2, 254),
    ("AVERAGEIF", Function::AverageIf, 2, 3),
    ("INDEX", Function::Index, 2, 4),
    ("MATCH", Function::Match, 2, 3),
    ("VLOOKUP", Function::VLookup, 3, 4),
    ("ROW", Function::Row, 0, 1),
    ("ROWS", Function::Rows, 1, 1),
    ("COLUMN", Function::Column, 0, 1),
    ("OFFSET", Function::Offset, 3, 5),
    ("DATE", Function::Date, 3, 3),
    ("DAY", Function::Day, 1, 1),
    ("MONTH", Function::Month, 1, 1),
    ("YEAR", Function::Year, 1, 1),
    ("WEEKDAY", Function::Weekday, 1, 2),
    ("EDATE", Function::EDate, 2, 2),
    ("EOMONTH", Function::EoMonth, 2, 2),
    ("NETWORKDAYS", Function::NetworkDays, 2, 3),
    ("TODAY", Function::Today, 0, 0),
    ("DATEVALUE", Function::DateValue, 1, 1),
    ("LEFT", Function::Left, 1, 2),
    ("LEN", Function::Len, 1, 1),
    ("LOWER", Function::Lower, 1, 1),
    ("UPPER", Function::Upper, 1, 1),
    ("TRIM", Function::Trim, 1, 1),
    ("VALUE", Function::Value, 1, 1),
    ("TEXT", Function::Text, 2, 2),
    ("PMT", Function::Pmt, 3, 5),
    ("SLOPE", Function::Slope, 2, 2),
    ("OR", Function::Or, 1, 255),
    ("ISBLANK", Function::IsBlank, 1, 1),
    ("ISTEXT", Function::IsText, 1, 1),
    ("ISERROR", Function::IsError, 1, 1),
    ("ISERR", Function::IsErr, 1, 1),
    ("ISNA", Function::IsNa, 1, 1),
    ("ISLOGICAL", Function::IsLogical, 1, 1),
    ("ISNONTEXT", Function::IsNonText, 1, 1),
    ("ISEVEN", Function::IsEven, 1, 1),
    ("ISODD", Function::IsOdd, 1, 1),
    ("N", Function::N, 1, 1),
    ("COUNT", Function::Count, 1, 255),
    ("COUNTBLANK", Function::CountBlank, 1, 1),
    ("AVERAGEIFS", Function::AverageIfs, 3, 255),
    ("AVERAGEA", Function::AverageA, 1, 255),
    ("MEDIAN", Function::Median, 1, 255),
    ("MODE", Function::Mode, 1, 255),
    ("SMALL", Function::Small, 2, 2),
    ("STDEV", Function::Stdev, 1, 255),
    ("STDEVP", Function::StdevP, 1, 255),
    ("VAR", Function::Var, 1, 255),
    ("VARP", Function::VarP, 1, 255),
    ("PRODUCT", Function::Product, 1, 255),
    ("MAXA", Function::MaxA, 1, 255),
    ("MINA", Function::MinA, 1, 255),
    ("INTERCEPT", Function::Intercept, 2, 2),
    ("CORREL", Function::Correl, 2, 2),
    ("PERCENTILE", Function::Percentile, 2, 2),
    ("QUARTILE", Function::Quartile, 2, 2),
    ("ROUNDUP", Function::RoundUp, 2, 2),
    ("ROUNDDOWN", Function::RoundDown, 2, 2),
    ("INT", Function::Int, 1, 1),
    ("TRUNC", Function::Trunc, 1, 2),
    ("CEILING", Function::Ceiling, 2, 2),
    ("FLOOR", Function::Floor, 2, 2),
    ("SQRT", Function::Sqrt, 1, 1),
    ("POWER", Function::Power, 2, 2),
    ("EXP", Function::Exp, 1, 1),
    ("LN", Function::Ln, 1, 1),
    ("LOG", Function::Log, 1, 2),
    ("LOG10", Function::Log10, 1, 1),
    ("SIGN", Function::Sign, 1, 1),
    ("PI", Function::Pi, 0, 0),
    ("MROUND", Function::MRound, 2, 2),
    ("SUMSQ", Function::SumSq, 1, 255),
    ("CONCATENATE", Function::Concatenate, 1, 255),
    ("RIGHT", Function::Right, 1, 2),
    ("MID", Function::Mid, 3, 3),
    ("FIND", Function::Find, 2, 3),
    ("SEARCH", Function::Search, 2, 3),
    ("SUBSTITUTE", Function::Substitute, 3, 4),
    ("REPLACE", Function::Replace, 4, 4),
    ("REPT", Function::Rept, 2, 2),
    ("EXACT", Function::Exact, 2, 2),
    ("PROPER", Function::Proper, 1, 1),
    ("CHAR", Function::Char, 1, 1),
    ("CODE", Function::Code, 1, 1),
    ("CLEAN", Function::Clean, 1, 1),
    ("T", Function::T, 1, 1),
    ("NOW", Function::Now, 0, 0),
    ("HOUR", Function::Hour, 1, 1),
    ("MINUTE", Function::Minute, 1, 1),
    ("SECOND", Function::Second, 1, 1),
    ("TIME", Function::Time, 3, 3),
    ("TIMEVALUE", Function::TimeValue, 1, 1),
    ("DAYS360", Function::Days360, 2, 3),
    ("WORKDAY", Function::WorkDay, 2, 3),
    ("WEEKNUM", Function::WeekNum, 1, 2),
    ("YEARFRAC", Function::YearFrac, 2, 3),
    ("DATEDIF", Function::DateDif, 3, 3),
    ("HLOOKUP", Function::HLookup, 3, 4),
    ("LOOKUP", Function::Lookup, 2, 3),
    ("COLUMNS", Function::Columns, 1, 1),
    ("ADDRESS", Function::Address, 2, 5),
    ("HYPERLINK", Function::Hyperlink, 1, 2),
    ("INDIRECT", Function::Indirect, 1, 2),
    ("PV", Function::Pv, 3, 5),
    ("FV", Function::Fv, 3, 5),
    ("NPV", Function::Npv, 2, 255),
    ("IRR", Function::Irr, 1, 2),
    ("RATE", Function::Rate, 3, 6),
    ("NPER", Function::Nper, 3, 5),
    ("IPMT", Function::Ipmt, 4, 6),
    ("PPMT", Function::Ppmt, 4, 6),
    ("DAVERAGE", Function::DAverage, 3, 3),
    ("DSUM", Function::DSum, 3, 3),
    ("DCOUNT", Function::DCount, 3, 3),
    ("DMAX", Function::DMax, 3, 3),
    ("DMIN", Function::DMin, 3, 3),
    ("_XLFN.IFS", Function::Ifs, 2, 254),
    ("_XLFN.IFNA", Function::IfNa, 2, 2),
    ("_XLFN.XOR", Function::Xor, 1, 254),
    ("_XLFN.SWITCH", Function::Switch, 3, 254),
    ("_XLFN.CONCAT", Function::Concat, 1, 254),
    ("_XLFN.TEXTJOIN", Function::TextJoin, 3, 254),
    ("_XLFN.NUMBERVALUE", Function::NumberValue, 1, 3),
    ("_XLFN.UNICHAR", Function::UniChar, 1, 1),
    ("_XLFN.UNICODE", Function::Unicode, 1, 1),
    ("_XLFN.MAXIFS", Function::MaxIfs, 3, 253),
    ("_XLFN.MINIFS", Function::MinIfs, 3, 253),
    ("_XLFN.XLOOKUP", Function::XLookup, 3, 6),
    ("_XLFN.XMATCH", Function::XMatch, 2, 4),
    ("_XLFN.ISFORMULA", Function::IsFormula, 1, 1),
    ("_XLFN.STDEV.S", Function::Stdev, 1, 254),
    ("_XLFN.STDEV.P", Function::StdevP, 1, 254),
    ("_XLFN.VAR.S", Function::Var, 1, 254),
    ("_XLFN.VAR.P", Function::VarP, 1, 254),
    ("_XLFN.MODE.SNGL", Function::Mode, 1, 254),
    ("_XLFN.PERCENTILE.INC", Function::Percentile, 2, 2),
    ("_XLFN.QUARTILE.INC", Function::Quartile, 2, 2),
    ("_XLFN.RANK.EQ", Function::Rank, 2, 3),
    ("_XLFN.RANK.AVG", Function::RankAvg, 2, 3),
    ("_XLFN.COVARIANCE.P", Function::CovarianceP, 2, 2),
    ("_XLFN.COVARIANCE.S", Function::CovarianceS, 2, 2),
    ("_XLFN.CEILING.MATH", Function::CeilingMath, 1, 3),
    ("_XLFN.FLOOR.MATH", Function::FloorMath, 1, 3),
    ("_XLFN.ISOWEEKNUM", Function::IsoWeekNum, 1, 1),
    ("_XLFN.DAYS", Function::Days, 2, 2),
    ("NETWORKDAYS.INTL", Function::NetworkDaysIntl, 2, 4),
    ("WORKDAY.INTL", Function::WorkDayIntl, 2, 4),
    ("SIN", Function::Sin, 1, 1),
    ("COS", Function::Cos, 1, 1),
    ("TAN", Function::Tan, 1, 1),
    ("ASIN", Function::Asin, 1, 1),
    ("ACOS", Function::Acos, 1, 1),
    ("ATAN", Function::Atan, 1, 1),
    ("ATAN2", Function::Atan2, 2, 2),
    ("SINH", Function::Sinh, 1, 1),
    ("COSH", Function::Cosh, 1, 1),
    ("TANH", Function::Tanh, 1, 1),
    ("ASINH", Function::Asinh, 1, 1),
    ("ACOSH", Function::Acosh, 1, 1),
    ("ATANH", Function::Atanh, 1, 1),
    ("DEGREES", Function::Degrees, 1, 1),
    ("RADIANS", Function::Radians, 1, 1),
    ("SQRTPI", Function::SqrtPi, 1, 1),
    ("EVEN", Function::Even, 1, 1),
    ("ODD", Function::Odd, 1, 1),
    ("FACT", Function::Fact, 1, 1),
    ("COMBIN", Function::Combin, 2, 2),
    ("PERMUT", Function::Permut, 2, 2),
    ("QUOTIENT", Function::Quotient, 2, 2),
    ("GCD", Function::Gcd, 1, 255),
    ("LCM", Function::Lcm, 1, 255),
    ("AVEDEV", Function::AveDev, 1, 255),
    ("DEVSQ", Function::DevSq, 1, 255),
    ("GEOMEAN", Function::GeoMean, 1, 255),
    ("HARMEAN", Function::HarMean, 1, 255),
    ("TRIMMEAN", Function::TrimMean, 2, 2),
    ("STDEVA", Function::StdevA, 1, 255),
    ("STDEVPA", Function::StdevPA, 1, 255),
    ("VARA", Function::VarA, 1, 255),
    ("VARPA", Function::VarPA, 1, 255),
    ("COVAR", Function::CovarianceP, 2, 2),
    ("PEARSON", Function::Pearson, 2, 2),
    ("RSQ", Function::Rsq, 2, 2),
    ("STEYX", Function::Steyx, 2, 2),
    ("FORECAST", Function::Forecast, 3, 3),
    ("SKEW", Function::Skew, 1, 255),
    ("KURT", Function::Kurt, 1, 255),
    ("PERCENTRANK", Function::PercentRank, 2, 3),
    ("STANDARDIZE", Function::Standardize, 3, 3),
    ("FISHER", Function::Atanh, 1, 1),
    ("FISHERINV", Function::Tanh, 1, 1),
    ("SUMX2MY2", Function::SumX2MY2, 2, 2),
    ("SUMX2PY2", Function::SumX2PY2, 2, 2),
    ("SUMXMY2", Function::SumXMY2, 2, 2),
    ("SLN", Function::Sln, 3, 3),
    ("SYD", Function::Syd, 4, 4),
    ("DB", Function::Db, 4, 5),
    ("DDB", Function::Ddb, 4, 5),
    ("EFFECT", Function::Effect, 2, 2),
    ("NOMINAL", Function::Nominal, 2, 2),
    ("CUMIPMT", Function::CumIpmt, 6, 6),
    ("CUMPRINC", Function::CumPrinc, 6, 6),
    ("ISPMT", Function::Ispmt, 4, 4),
    ("MIRR", Function::Mirr, 3, 3),
    ("XNPV", Function::Xnpv, 3, 3),
    ("DCOUNTA", Function::DCountA, 3, 3),
    ("DGET", Function::DGet, 3, 3),
    ("DPRODUCT", Function::DProduct, 3, 3),
    ("DSTDEV", Function::DStdev, 3, 3),
    ("DSTDEVP", Function::DStdevP, 3, 3),
    ("DVAR", Function::DVar, 3, 3),
    ("DVARP", Function::DVarP, 3, 3),
    ("TYPE", Function::Type, 1, 1),
    ("ERROR.TYPE", Function::ErrorType, 1, 1),
    ("ISREF", Function::IsRef, 1, 1),
    ("AREAS", Function::Areas, 1, 1),
    ("FIXED", Function::Fixed, 1, 3),
    ("DOLLAR", Function::Dollar, 1, 2),
];

/// A function the evaluator knows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Function {
    /// `IF`
    If,
    /// `IFERROR`
    IfError,
    /// `AND`
    And,
    /// `NOT`
    Not,
    /// `TRUE`
    True,
    /// `FALSE`
    False,
    /// `NA`
    Na,
    /// `ISNUMBER`
    IsNumber,
    /// `CHOOSE`
    Choose,
    /// `ABS`
    Abs,
    /// `MOD`
    Mod,
    /// `ROUND`
    Round,
    /// `SUM`
    Sum,
    /// `AVERAGE`
    Average,
    /// `MIN`
    Min,
    /// `MAX`
    Max,
    /// `COUNTA`
    CountA,
    /// `LARGE`
    Large,
    /// `RANK`
    Rank,
    /// `SUBTOTAL`
    Subtotal,
    /// `SUMPRODUCT`
    SumProduct,
    /// `SUMIF`
    SumIf,
    /// `SUMIFS`
    SumIfs,
    /// `COUNTIF`
    CountIf,
    /// `COUNTIFS`
    CountIfs,
    /// `AVERAGEIF`
    AverageIf,
    /// `INDEX`
    Index,
    /// `MATCH`
    Match,
    /// `VLOOKUP`
    VLookup,
    /// `ROW`
    Row,
    /// `ROWS`
    Rows,
    /// `COLUMN`
    Column,
    /// `OFFSET`
    Offset,
    /// `DATE`
    Date,
    /// `DAY`
    Day,
    /// `MONTH`
    Month,
    /// `YEAR`
    Year,
    /// `WEEKDAY`
    Weekday,
    /// `EDATE`
    EDate,
    /// `EOMONTH`
    EoMonth,
    /// `NETWORKDAYS`
    NetworkDays,
    /// `TODAY`
    Today,
    /// `DATEVALUE`
    DateValue,
    /// `LEFT`
    Left,
    /// `LEN`
    Len,
    /// `LOWER`
    Lower,
    /// `UPPER`
    Upper,
    /// `TRIM`
    Trim,
    /// `VALUE`
    Value,
    /// `TEXT`
    Text,
    /// `PMT`
    Pmt,
    /// `SLOPE`
    Slope,
    /// `OR`
    Or,
    /// `ISBLANK`
    IsBlank,
    /// `ISTEXT`
    IsText,
    /// `ISERROR`
    IsError,
    /// `ISERR`
    IsErr,
    /// `ISNA`
    IsNa,
    /// `ISLOGICAL`
    IsLogical,
    /// `ISNONTEXT`
    IsNonText,
    /// `ISEVEN`
    IsEven,
    /// `ISODD`
    IsOdd,
    /// `N`
    N,
    /// `COUNT`
    Count,
    /// `COUNTBLANK`
    CountBlank,
    /// `AVERAGEIFS`
    AverageIfs,
    /// `AVERAGEA`
    AverageA,
    /// `MEDIAN`
    Median,
    /// `MODE`
    Mode,
    /// `SMALL`
    Small,
    /// `STDEV`
    Stdev,
    /// `STDEVP`
    StdevP,
    /// `VAR`
    Var,
    /// `VARP`
    VarP,
    /// `PRODUCT`
    Product,
    /// `MAXA`
    MaxA,
    /// `MINA`
    MinA,
    /// `INTERCEPT`
    Intercept,
    /// `CORREL`
    Correl,
    /// `PERCENTILE`
    Percentile,
    /// `QUARTILE`
    Quartile,
    /// `ROUNDUP`
    RoundUp,
    /// `ROUNDDOWN`
    RoundDown,
    /// `INT`
    Int,
    /// `TRUNC`
    Trunc,
    /// `CEILING`
    Ceiling,
    /// `FLOOR`
    Floor,
    /// `SQRT`
    Sqrt,
    /// `POWER`
    Power,
    /// `EXP`
    Exp,
    /// `LN`
    Ln,
    /// `LOG`
    Log,
    /// `LOG10`
    Log10,
    /// `SIGN`
    Sign,
    /// `PI`
    Pi,
    /// `MROUND`
    MRound,
    /// `SUMSQ`
    SumSq,
    /// `CONCATENATE`
    Concatenate,
    /// `RIGHT`
    Right,
    /// `MID`
    Mid,
    /// `FIND`
    Find,
    /// `SEARCH`
    Search,
    /// `SUBSTITUTE`
    Substitute,
    /// `REPLACE`
    Replace,
    /// `REPT`
    Rept,
    /// `EXACT`
    Exact,
    /// `PROPER`
    Proper,
    /// `CHAR`
    Char,
    /// `CODE`
    Code,
    /// `CLEAN`
    Clean,
    /// `T`
    T,
    /// `NOW`
    Now,
    /// `HOUR`
    Hour,
    /// `MINUTE`
    Minute,
    /// `SECOND`
    Second,
    /// `TIME`
    Time,
    /// `TIMEVALUE`
    TimeValue,
    /// `DAYS360`
    Days360,
    /// `WORKDAY`
    WorkDay,
    /// `WEEKNUM`
    WeekNum,
    /// `YEARFRAC`
    YearFrac,
    /// `DATEDIF`
    DateDif,
    /// `HLOOKUP`
    HLookup,
    /// `LOOKUP`
    Lookup,
    /// `COLUMNS`
    Columns,
    /// `ADDRESS`
    Address,
    /// `HYPERLINK`
    Hyperlink,
    /// `INDIRECT`
    Indirect,
    /// `PV`
    Pv,
    /// `FV`
    Fv,
    /// `NPV`
    Npv,
    /// `IRR`
    Irr,
    /// `RATE`
    Rate,
    /// `NPER`
    Nper,
    /// `IPMT`
    Ipmt,
    /// `PPMT`
    Ppmt,
    /// `DAVERAGE`
    DAverage,
    /// `DSUM`
    DSum,
    /// `DCOUNT`
    DCount,
    /// `DMAX`
    DMax,
    /// `DMIN`
    DMin,
    /// `IFS`, stored as `_xlfn.IFS`
    Ifs,
    /// `IFNA`, stored as `_xlfn.IFNA`
    IfNa,
    /// `XOR`, stored as `_xlfn.XOR`
    Xor,
    /// `SWITCH`, stored as `_xlfn.SWITCH`
    Switch,
    /// `CONCAT`, stored as `_xlfn.CONCAT`
    Concat,
    /// `TEXTJOIN`, stored as `_xlfn.TEXTJOIN`
    TextJoin,
    /// `NUMBERVALUE`, stored as `_xlfn.NUMBERVALUE`
    NumberValue,
    /// `UNICHAR`, stored as `_xlfn.UNICHAR`
    UniChar,
    /// `UNICODE`, stored as `_xlfn.UNICODE`
    Unicode,
    /// `MAXIFS`, stored as `_xlfn.MAXIFS`
    MaxIfs,
    /// `MINIFS`, stored as `_xlfn.MINIFS`
    MinIfs,
    /// `XLOOKUP`, stored as `_xlfn.XLOOKUP`
    XLookup,
    /// `XMATCH`, stored as `_xlfn.XMATCH`
    XMatch,
    /// `ISFORMULA`, stored as `_xlfn.ISFORMULA`
    IsFormula,
    /// `RANK.AVG`, stored as `_xlfn.RANK.AVG`
    RankAvg,
    /// `COVARIANCE.P`, stored as `_xlfn.COVARIANCE.P`
    CovarianceP,
    /// `COVARIANCE.S`, stored as `_xlfn.COVARIANCE.S`
    CovarianceS,
    /// `CEILING.MATH`, stored as `_xlfn.CEILING.MATH`
    CeilingMath,
    /// `FLOOR.MATH`, stored as `_xlfn.FLOOR.MATH`
    FloorMath,
    /// `ISOWEEKNUM`, stored as `_xlfn.ISOWEEKNUM`
    IsoWeekNum,
    /// `DAYS`, stored as `_xlfn.DAYS`
    Days,
    /// `NETWORKDAYS.INTL`, stored without a prefix
    NetworkDaysIntl,
    /// `WORKDAY.INTL`, stored without a prefix
    WorkDayIntl,
    /// `SIN`
    Sin,
    /// `COS`
    Cos,
    /// `TAN`
    Tan,
    /// `ASIN`
    Asin,
    /// `ACOS`
    Acos,
    /// `ATAN`
    Atan,
    /// `ATAN2`
    Atan2,
    /// `SINH`
    Sinh,
    /// `COSH`
    Cosh,
    /// `TANH`
    Tanh,
    /// `ASINH`
    Asinh,
    /// `ACOSH`
    Acosh,
    /// `ATANH`
    Atanh,
    /// `DEGREES`
    Degrees,
    /// `RADIANS`
    Radians,
    /// `SQRTPI`
    SqrtPi,
    /// `EVEN`
    Even,
    /// `ODD`
    Odd,
    /// `FACT`
    Fact,
    /// `COMBIN`
    Combin,
    /// `PERMUT`
    Permut,
    /// `QUOTIENT`
    Quotient,
    /// `GCD`
    Gcd,
    /// `LCM`
    Lcm,
    /// `AVEDEV`
    AveDev,
    /// `DEVSQ`
    DevSq,
    /// `GEOMEAN`
    GeoMean,
    /// `HARMEAN`
    HarMean,
    /// `TRIMMEAN`
    TrimMean,
    /// `STDEVA`
    StdevA,
    /// `STDEVPA`
    StdevPA,
    /// `VARA`
    VarA,
    /// `VARPA`
    VarPA,
    /// `PEARSON`
    Pearson,
    /// `RSQ`
    Rsq,
    /// `STEYX`
    Steyx,
    /// `FORECAST`
    Forecast,
    /// `SKEW`
    Skew,
    /// `KURT`
    Kurt,
    /// `PERCENTRANK`
    PercentRank,
    /// `STANDARDIZE`
    Standardize,
    /// `SUMX2MY2`
    SumX2MY2,
    /// `SUMX2PY2`
    SumX2PY2,
    /// `SUMXMY2`
    SumXMY2,
    /// `SLN`
    Sln,
    /// `SYD`
    Syd,
    /// `DB`
    Db,
    /// `DDB`
    Ddb,
    /// `EFFECT`
    Effect,
    /// `NOMINAL`
    Nominal,
    /// `CUMIPMT`
    CumIpmt,
    /// `CUMPRINC`
    CumPrinc,
    /// `ISPMT`
    Ispmt,
    /// `MIRR`
    Mirr,
    /// `XNPV`
    Xnpv,
    /// `DCOUNTA`
    DCountA,
    /// `DGET`
    DGet,
    /// `DPRODUCT`
    DProduct,
    /// `DSTDEV`
    DStdev,
    /// `DSTDEVP`
    DStdevP,
    /// `DVAR`
    DVar,
    /// `DVARP`
    DVarP,
    /// `TYPE`
    Type,
    /// `ERROR.TYPE`
    ErrorType,
    /// `ISREF`
    IsRef,
    /// `AREAS`
    Areas,
    /// `FIXED`
    Fixed,
    /// `DOLLAR`
    Dollar,
}

/// Whether `count` arguments fit a function whose limits they are within:
/// `SUMIFS`, `AVERAGEIFS`, `MAXIFS` and `MINIFS` take an area and pairs,
/// `COUNTIFS` and `IFS` pairs.
pub(crate) fn fits(f: Function, count: usize) -> bool {
    match f {
        Function::SumIfs | Function::AverageIfs | Function::MaxIfs | Function::MinIfs => {
            !count.is_multiple_of(2)
        }
        Function::CountIfs | Function::Ifs => count.is_multiple_of(2),
        _ => true,
    }
}

/// Whether a name in ASCII upper case is a function's of [`FUNCTIONS`].
pub(crate) fn known(upper: &str) -> bool {
    find(upper).is_some()
}

/// The function a name in ASCII upper case names, and its limits.
pub(crate) fn find(upper: &str) -> Option<(Function, usize, usize)> {
    FUNCTIONS
        .iter()
        .find(|(name, ..)| *name == upper)
        .map(|&(_, f, fewest, most)| (f, fewest, most))
}

/// A value read as a logical.
pub(crate) fn logical(v: &Value) -> Result<bool, ErrorValue> {
    match v {
        Value::Number(n) => Ok(*n != 0.0),
        Value::Boolean(b) => Ok(*b),
        Value::Empty => Ok(false),
        Value::Text(t) if t.eq_ignore_ascii_case("TRUE") => Ok(true),
        Value::Text(t) if t.eq_ignore_ascii_case("FALSE") => Ok(false),
        Value::Text(_) => Err(ErrorValue::Value),
        Value::Error(e) => Err(*e),
    }
}

/// A function taking its arguments, all read, applied to them.
pub(crate) fn apply<C: Cells + ?Sized>(
    f: Function,
    args: Vec<Item>,
    at: usize,
    cells: &mut C,
) -> Result<Item, Refusal> {
    let value = |v: Value| Ok(Item::Value(v));
    let mut args = args.into_iter();
    let mut next = |cells: &mut C| scalar(args.next().unwrap_or(Item::Missing), cells);
    match f {
        Function::True => value(Value::Boolean(true)),
        Function::False => value(Value::Boolean(false)),
        Function::Na => value(Value::Error(ErrorValue::NA)),
        Function::Not => value(match logical(&next(cells)?) {
            Ok(b) => Value::Boolean(!b),
            Err(e) => Value::Error(e),
        }),
        Function::IsNumber => value(Value::Boolean(matches!(next(cells)?, Value::Number(_)))),
        Function::Abs => value(match number(&next(cells)?, at, cells)? {
            Ok(n) => Value::number(n.abs()),
            Err(e) => Value::Error(e),
        }),
        Function::Mod | Function::Round => {
            let first = next(cells)?;
            let second = next(cells)?;
            let (n, d) = match (number(&first, at, cells)?, number(&second, at, cells)?) {
                (Err(e), _) | (_, Err(e)) => return value(Value::Error(e)),
                (Ok(n), Ok(d)) => (n, d),
            };
            value(if f == Function::Mod {
                modulo(n, d)
            } else {
                round(n, d)
            })
        }
        Function::And => and(args.collect(), cells, Join::All).map(Item::Value),
        Function::Or => and(args.collect(), cells, Join::Any).map(Item::Value),
        Function::Xor => and(args.collect(), cells, Join::Odd).map(Item::Value),
        Function::IsBlank
        | Function::IsText
        | Function::IsError
        | Function::IsErr
        | Function::IsNa
        | Function::IsLogical
        | Function::IsNonText
        | Function::IsEven
        | Function::IsOdd
        | Function::N
        | Function::IsFormula
        | Function::Type
        | Function::ErrorType
        | Function::IsRef
        | Function::Areas => {
            super::information::apply(f, args.collect(), at, cells).map(Item::Value)
        }
        Function::Sum
        | Function::Average
        | Function::Min
        | Function::Max
        | Function::CountA
        | Function::Large
        | Function::Rank
        | Function::RankAvg
        | Function::Subtotal
        | Function::SumProduct
        | Function::Count
        | Function::CountBlank
        | Function::AverageA
        | Function::MaxA
        | Function::MinA
        | Function::Product
        | Function::Stdev
        | Function::StdevP
        | Function::Var
        | Function::VarP
        | Function::Small
        | Function::StdevA
        | Function::StdevPA
        | Function::VarA
        | Function::VarPA => {
            super::aggregate::apply(f, &args.collect::<Vec<_>>(), at, cells).map(Item::Value)
        }
        Function::SumIf
        | Function::SumIfs
        | Function::CountIf
        | Function::CountIfs
        | Function::AverageIf
        | Function::AverageIfs
        | Function::MaxIfs
        | Function::MinIfs => {
            super::criteria::apply(f, &args.collect::<Vec<_>>(), at, cells).map(Item::Value)
        }
        Function::Index
        | Function::Match
        | Function::VLookup
        | Function::HLookup
        | Function::Lookup
        | Function::Row
        | Function::Rows
        | Function::Columns
        | Function::Column
        | Function::Offset
        | Function::Address
        | Function::Hyperlink
        | Function::XLookup
        | Function::XMatch => super::lookup::apply(f, args.collect(), at, cells),
        Function::Indirect => super::indirect(args.collect(), at, cells),
        Function::Date
        | Function::Day
        | Function::Month
        | Function::Year
        | Function::Weekday
        | Function::EDate
        | Function::EoMonth
        | Function::NetworkDays
        | Function::Today
        | Function::DateValue
        | Function::Now
        | Function::Hour
        | Function::Minute
        | Function::Second
        | Function::Time
        | Function::TimeValue
        | Function::Days360
        | Function::WorkDay
        | Function::WeekNum
        | Function::YearFrac
        | Function::DateDif
        | Function::IsoWeekNum
        | Function::Days
        | Function::NetworkDaysIntl
        | Function::WorkDayIntl => {
            super::dates::apply(f, args.collect(), at, cells).map(Item::Value)
        }
        Function::Left
        | Function::Len
        | Function::Lower
        | Function::Upper
        | Function::Trim
        | Function::Value
        | Function::Text
        | Function::Concatenate
        | Function::Right
        | Function::Mid
        | Function::Find
        | Function::Search
        | Function::Substitute
        | Function::Replace
        | Function::Rept
        | Function::Exact
        | Function::Proper
        | Function::Char
        | Function::Code
        | Function::Clean
        | Function::T
        | Function::NumberValue
        | Function::UniChar
        | Function::Unicode
        | Function::Fixed
        | Function::Dollar => super::text::apply(f, args.collect(), at, cells).map(Item::Value),
        Function::Concat | Function::TextJoin => {
            super::join::apply(f, args.collect(), cells).map(Item::Value)
        }
        Function::RoundUp
        | Function::RoundDown
        | Function::Int
        | Function::Trunc
        | Function::Ceiling
        | Function::Floor
        | Function::Sqrt
        | Function::Power
        | Function::Exp
        | Function::Ln
        | Function::Log
        | Function::Log10
        | Function::Sign
        | Function::Pi
        | Function::MRound
        | Function::SumSq
        | Function::CeilingMath
        | Function::FloorMath => super::math::apply(f, args.collect(), at, cells).map(Item::Value),
        Function::Sin
        | Function::Cos
        | Function::Tan
        | Function::Asin
        | Function::Acos
        | Function::Atan
        | Function::Atan2
        | Function::Sinh
        | Function::Cosh
        | Function::Tanh
        | Function::Asinh
        | Function::Acosh
        | Function::Atanh
        | Function::Degrees
        | Function::Radians
        | Function::SqrtPi => super::angles::apply(f, args.collect(), at, cells).map(Item::Value),
        Function::Even
        | Function::Odd
        | Function::Fact
        | Function::Combin
        | Function::Permut
        | Function::Quotient
        | Function::Gcd
        | Function::Lcm => super::whole::apply(f, args.collect(), at, cells).map(Item::Value),
        Function::Median
        | Function::Mode
        | Function::Percentile
        | Function::Quartile
        | Function::AveDev
        | Function::DevSq
        | Function::GeoMean
        | Function::HarMean
        | Function::Skew
        | Function::Kurt
        | Function::TrimMean
        | Function::PercentRank
        | Function::Standardize => {
            super::statistics::apply(f, &args.collect::<Vec<_>>(), at, cells).map(Item::Value)
        }
        Function::Pmt
        | Function::Slope
        | Function::Intercept
        | Function::Correl
        | Function::CovarianceP
        | Function::CovarianceS
        | Function::Pearson
        | Function::Rsq
        | Function::Steyx
        | Function::Forecast
        | Function::SumX2MY2
        | Function::SumX2PY2
        | Function::SumXMY2 => super::numeric::apply(f, args.collect(), at, cells).map(Item::Value),
        Function::Pv
        | Function::Fv
        | Function::Npv
        | Function::Irr
        | Function::Rate
        | Function::Nper
        | Function::Ipmt
        | Function::Ppmt => super::financial::apply(f, args.collect(), at, cells).map(Item::Value),
        Function::Sln
        | Function::Syd
        | Function::Db
        | Function::Ddb
        | Function::Effect
        | Function::Nominal
        | Function::CumIpmt
        | Function::CumPrinc
        | Function::Ispmt
        | Function::Mirr
        | Function::Xnpv => {
            super::finance_more::apply(f, args.collect(), at, cells).map(Item::Value)
        }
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
        | Function::DVarP => super::database::apply(f, args.collect(), at, cells).map(Item::Value),
        // The evaluator takes these six itself, lazily.
        Function::If
        | Function::IfError
        | Function::Choose
        | Function::Ifs
        | Function::IfNa
        | Function::Switch => value(Value::Error(ErrorValue::Value)),
    }
}

/// How [`and`] joins the logicals it reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Join {
    /// `AND`: every one is true.
    All,
    /// `OR`: one is true.
    Any,
    /// `XOR`: those true are odd in number.
    Odd,
}

/// `AND`, `OR` or `XOR` over its arguments: one reader for the three.
fn and<C: Cells + ?Sized>(args: Vec<Item>, cells: &mut C, join: Join) -> Result<Value, Refusal> {
    let mut any = false;
    // Over the logicals so far.
    let mut result = join == Join::All;
    let mut first_error: Option<ErrorValue> = None;
    let mut take = |b: bool| {
        any = true;
        match join {
            Join::All => result &= b,
            Join::Any => result |= b,
            Join::Odd => result ^= b,
        }
    };
    for arg in args {
        if first_error.is_some() {
            break;
        }
        match arg {
            Item::Missing | Item::Value(Value::Empty) => take(false),
            Item::Value(v) => match logical(&v) {
                Ok(b) => take(b),
                Err(e) => first_error = Some(e),
            },
            Item::Area(area, at) => {
                if let Some(e) = and_area(&area, at, cells, &mut take)? {
                    first_error = Some(e);
                }
            }
        }
    }
    Ok(match first_error {
        Some(e) => Value::Error(e),
        None if !any => Value::Error(ErrorValue::Value),
        None => Value::Boolean(result),
    })
}

/// `AND`, `OR` or `XOR` over one area's cells in use, row by row; its first
/// error, if any.
fn and_area<C: Cells + ?Sized>(
    area: &Area,
    at: usize,
    cells: &mut C,
    take: &mut impl FnMut(bool),
) -> Result<Option<ErrorValue>, Refusal> {
    let mut error = None;
    each(area, at, cells, |v| match v {
        Value::Number(n) => {
            take(n != 0.0);
            true
        }
        Value::Boolean(b) => {
            take(b);
            true
        }
        Value::Error(e) => {
            error = Some(e);
            false
        }
        Value::Text(_) | Value::Empty => true,
    })?;
    Ok(error)
}

/// `MOD(n, d)`: the divisor's sign.
fn modulo(n: f64, d: f64) -> Value {
    if d == 0.0 {
        return Value::Error(ErrorValue::Div0);
    }
    if (n / d).abs() >= 1e15 / 7.0 {
        return Value::Error(ErrorValue::Num);
    }
    let r = n % d;
    let r = if r != 0.0 && (r < 0.0) != (d < 0.0) {
        r + d
    } else {
        r
    };
    if r == d {
        Value::Number(0.0)
    } else {
        Value::number(r)
    }
}

/// How [`decimal_round`] treats the figures it drops.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mode {
    /// Half away from 0: `ROUND`.
    HalfAway,
    /// Away from 0 when any dropped figure is not 0: `ROUNDUP`.
    Up,
    /// The dropped figures dropped: `ROUNDDOWN` and `TRUNC`.
    Down,
}

/// `ROUND(n, digits)`: 15 significant digits, then half away from 0.
fn round(n: f64, digits: f64) -> Value {
    decimal_round(n, digits, Mode::HalfAway)
}

/// `n` to `digits` places of its 15-digit decimal, by `mode`: the code
/// `ROUND` uses, shared with `ROUNDUP`, `ROUNDDOWN` and `TRUNC`
/// (`specs/0068` ruling D 2).
pub(crate) fn decimal_round(n: f64, digits: f64, mode: Mode) -> Value {
    if n == 0.0 {
        return Value::Number(0.0);
    }
    // At most 15 significant digits are kept, so a digits argument past
    // 400 either way rounds as 400 does.
    let digits = digits.trunc().clamp(-400.0, 400.0) as i64;
    let printed = format!("{:.14e}", n.abs());
    let Some((mantissa, exponent)) = printed.split_once('e') else {
        return Value::number(n);
    };
    let Ok(exponent) = exponent.parse::<i64>() else {
        return Value::number(n);
    };
    let figures: Vec<u64> = mantissa
        .bytes()
        .filter(u8::is_ascii_digit)
        .map(|b| u64::from(b - b'0'))
        .collect();
    // The number is 0.f1 f2 ... f15 times 10 to (exponent + 1); keep is
    // how many of the figures stay.
    let keep = exponent + 1 + digits;
    if keep > figures.len() as i64 {
        return Value::number(n);
    }
    if keep == figures.len() as i64 {
        // Exactly the 15 figures: the 15-digit decimal itself.
        let decimal: f64 = printed.parse().unwrap_or(f64::INFINITY);
        return Value::number(decimal.copysign(n));
    }
    // The figures kept (none when keep is 0 or below) and those dropped.
    let kept_count = keep.max(0) as usize;
    let dropped = &figures[kept_count..];
    let mut kept = figures[..kept_count].iter().fold(0u64, |m, f| m * 10 + f);
    let carry = match mode {
        // Half away: the first figure dropped decides, and only when it is
        // the figure right after the place (keep 0 or more).
        Mode::HalfAway => keep >= 0 && dropped[0] >= 5,
        Mode::Up => dropped.iter().any(|&f| f != 0),
        Mode::Down => false,
    };
    if carry {
        kept += 1;
    }
    if kept == 0 {
        return Value::Number(0.0);
    }
    // The place of the last figure kept: 10^(exponent + 1 - keep) is
    // 10^(-digits).
    let scale = exponent + 1 - keep;
    let magnitude: f64 = format!("{kept}e{scale}").parse().unwrap_or(f64::INFINITY);
    Value::number(magnitude.copysign(n))
}

/// The class of a refused call, for [`super::evaluate`].
pub(crate) fn refused(class: Class, at: usize, name: &str) -> Refusal {
    Refusal {
        class,
        at,
        function: Some(name.to_string()),
    }
}

#[cfg(test)]
pub(crate) mod tests;
