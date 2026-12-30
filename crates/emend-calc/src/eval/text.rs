//! The seven text functions (`specs/0064-calc-functions-second-set.md`,
//! "Text and the rest (P2)", and planning's ruling F): `LEFT`, `LEN`,
//! `LOWER`, `UPPER`, `TRIM`, `VALUE` and `TEXT`; and the fourteen of
//! `specs/0069-calc-functions-fourth-set.md`, "Text (P1)", and its ruling
//! A: `CONCATENATE`, `RIGHT`, `MID`, `FIND`, `SEARCH`, `SUBSTITUTE`,
//! `REPLACE`, `REPT`, `EXACT`, `PROPER`, `CHAR`, `CODE`, `CLEAN` and `T`.
//!
//! # Arguments
//!
//! Each argument is one value (an area gives one cell by implicit
//! intersection). A text argument is the value as `&` writes it
//! ([`Value::to_text`]): a number by 15-digit General, a boolean by its
//! name, an empty value as the empty text. A number argument is read as
//! arithmetic reads it, a date text included (`super::number`, ruling
//! F 7). An error is the result, the first argument's first.
//!
//! # The functions
//!
//! - `LEFT(text, count)`: the first `count` characters of the text, a
//!   character outside the basic plane counted as one, `count` 1 when not
//!   given and truncated toward 0; below 0 is `#VALUE!`. `LEN(text)`: the
//!   text's UTF-16 code units, so such a character counts two. Excel gave
//!   both so (`specs/0066` ruling J 7, round 2's F23t012, F23t013, R51a,
//!   F24t005). `FIND`, `SEARCH`, `MID` and `REPLACE` count such a
//!   character as two units (`specs/0071` rulings K 4 and K 5, below);
//!   `RIGHT` counts it as one, as `LEFT` does (`specs/0069` ruling A 1).
//! - `LOWER(text)`: Rust's Unicode case mapping (`str::to_lowercase`).
//!   `UPPER(text)`: each character's upper case by Rust's mapping, but a
//!   character whose upper case is more than one character is kept as
//!   written, as Excel kept the sharp s (ruling J 7, round 2's F25a);
//!   other such characters are unread.
//! - `TRIM(text)`: the spaces (U+0020 alone) at either end removed, and
//!   each run of spaces inside made one.
//! - `VALUE(text)`: a text read as arithmetic reads it, a date by the date
//!   reader (ruling C 6): a number first, then a date, a text not read
//!   refused as [`Class::DateTextNotRead`], any other `#VALUE!`. A number
//!   is itself.
//! - `TEXT(value, code)`: the value written by the number format `code`,
//!   by the renderer emend's `numfmt` feature gives (decision 1). A code,
//!   or a value under it, where that renderer's text is not the text
//!   Excel's `TEXT` gives is refused as [`Class::FormatCodeNotRead`]
//!   (the private function `text` lists them; ruling F 4).
//!
//! # The fourteen of `specs/0069`
//!
//! A count, a start, an instance and a code are read as `LEFT`'s count is
//! and truncated toward 0; a count of 1E308 costs nothing. The rules
//! Microsoft documents:
//!
//! - `CONCATENATE(text, ...)`: the texts joined, as `&` joins them.
//! - `RIGHT(text, count)`: the last `count` characters (1 when not given);
//!   below 0 is `#VALUE!`.
//! - `MID(text, start, count)`: `count` UTF-16 units from `start`; a start
//!   past the length gives the empty text; a start below 1 or a count
//!   below 0 is `#VALUE!`.
//! - `FIND(find, within, start)`: the position of `find` at or after
//!   `start` (1 when not given), case matched, no wildcard; not found, a
//!   start below 1 or past the length is `#VALUE!`.
//! - `SEARCH(find, within, start)`: as `FIND`, case ignored, with the
//!   wildcards `?`, `*` and `~` of `MATCH`'s pattern.
//! - `SUBSTITUTE(text, old, new, instance)`: every occurrence of `old`, or
//!   the `instance`th, replaced, case matched, left to right without
//!   overlap.
//! - `REPLACE(old, start, count, new)`: `count` UTF-16 units from `start`
//!   replaced by `new`.
//! - `REPT(text, count)`: the text `count` times; a count below 0 or
//!   from 2147483648, or a result past 32767 UTF-16 units (checked before
//!   it is built), is `#VALUE!`.
//! - `EXACT(a, b)`: the two texts equal, case matched.
//! - `PROPER(text)`: a letter after a character that is no letter, or
//!   first, in upper case, every other letter in lower case.
//! - `CHAR(code)`: from 1 to 127 the ASCII character; below 1 or above 255
//!   `#VALUE!`. `CODE(text)`: the code of the first character, from
//!   U+0000 to U+007F; the empty text is `#VALUE!`. Above those the code
//!   names the machine's character set: refused as
//!   [`Class::CodePageNotRead`] (ruling A 2).
//! - `CLEAN(text)`: the characters U+0000 to U+001F removed.
//! - `T(value)`: a text as it is, any other value the empty text.
//!
//! The named choices of ruling A, each stated by a test and given a tagged
//! case in P4:
//!
//! 1. `RIGHT`, `MID`, `REPLACE` and the positions of `FIND` and `SEARCH`
//!    count characters as `LEFT` does, one outside the basic plane as
//!    one.
//!    (Changed for `MID` and `REPLACE`, `specs/0071` ruling K 5: they count
//!    UTF-16 units. Excel gave half of a pair, mid-9 and replace-10, which
//!    no text here holds, so a piece that begins or ends inside a pair is
//!    refused as [`Class::SplitCharacter`]. `MID` with a count of 0 gives
//!    the empty text there, which is unread.)
//!    (Changed for `FIND` and `SEARCH`, `specs/0071` ruling K 4: their
//!    start and their result count UTF-16 units, as Excel gave 3 for a
//!    character after a pair, find-10 and search-12. To `SEARCH` a `?` is
//!    one unit and a `*` any run of units, so `?b` is found at 2 in a pair
//!    and `b`, as Excel gave (ruling O 5, search-14). A start inside a pair
//!    is that unit to a wildcard, and to any other character the next
//!    whole one: both are unread. The other functions that take wildcards
//!    were not asked, and there `?` is one whole character, a stated
//!    limit.)
//! 2. `CONCATENATE` past 32767 units is cut as `&` cuts.
//! 3. `FIND` with an empty `find` gives `start` while it is at most the
//!    length plus 1, so two empty texts give 1. `SEARCH` gives it while it
//!    is at most the length: Excel gave `#VALUE!` one past the end
//!    (`specs/0071` ruling K 6, search-10). So `SEARCH` of two empty texts
//!    is `#VALUE!`, which is unread.
//! 4. `SEARCH`: `~` before a character that is no wildcard takes it as
//!    written, a `~` at the end is itself (`MATCH`'s pattern); a character
//!    whose lower case is two characters is kept as written, so it is
//!    matched as one character. The pieces before the first `*` decide the
//!    start: a rest that fails there fails at every later start.
//! 5. `SUBSTITUTE`: an empty `old` or an instance past the last
//!    occurrence gives the text; an instance below 1 and a result past
//!    32767 units are `#VALUE!`.
//! 6. `REPLACE`: a start past the length appends; a count past the end
//!    replaces the rest; a start below 1, a count below 0 and a result
//!    past 32767 units are `#VALUE!`.
//! 7. `REPT` of the empty text is the empty text up to a count of
//!    2147483647, as Excel gave it, and `#VALUE!` from 2147483648
//!    (`specs/0071` ruling O 2, rept-7 and rept-9 to rept-12).
//! 8. `EXACT` compares the texts `&` writes, so `EXACT(1,"1")` is `TRUE`.
//! 9. `PROPER`'s letter is Unicode's Alphabetic property: a digit or an
//!    apostrophe is no letter.
//! 10. `CHAR` and `CODE` above 127 are refused.
//! 11. `T` of an error is the error.
//!
//! # `FIXED` and `DOLLAR`
//!
//! `specs/0076-calc-financial-database-and-limits.md`, "Database, information
//! and text (P3)", and its ruling N. `[D]` Microsoft's page states the rule,
//! `[E]` ECMA-376 does, `[C]` a choice.
//!
//! - `FIXED(number, decimals, no_commas)`: the number rounded as `ROUND` rounds
//!   it (`decimal_round`) and written with that many decimals `[D]`, 2 when
//!   not given `[D]` and 0 when written empty `[C]`, zeros after its 15 digits
//!   `[C]`, and a comma before each three figures of the whole part unless
//!   `no_commas`, a logical, is `TRUE` `[D]`. A number below 0 has `-` before
//!   it `[D]`.
//! - `DOLLAR(number, decimals)`: the same with commas and `$` before it, a
//!   number below 0 in parentheses `[D]`. Excel takes the currency's form from
//!   the machine: this is that of English (United States), a stated limit.
//! - `decimals` is truncated `[E]`. Below 0 the number is rounded left of the
//!   point `[D]`. The most is 127 `[D]`; above it `#VALUE!` `[C]`.
//! - A number that rounds to 0 is written with no sign `[C]`. The first
//!   argument that is an error, or reads as no number, gives the result.
//!
//! # The three of `specs/0074`
//!
//! `specs/0074-calc-newer-functions.md`, "Logic, text, by criteria, lookup
//! and information (P2)", stored with the prefix `_xlfn.`; `[C]` marks a
//! choice, for its reference run and part 4's Excel check.
//!
//! - `NUMBERVALUE(text, decimal, group)`: the text's spaces (U+0020) are
//!   removed, inside it too, and an empty text is 0; the `%` signs at its end
//!   divide by 100 each; a second decimal separator, or a group separator
//!   after the first, is `#VALUE!`; the other group separators are removed.
//!   What is left is a number as criteria read one
//!   ([`crate::value::text_to_number`]), else `#VALUE!`: a currency sign,
//!   parentheses, a date, a time, a text with no digit and a group separator
//!   in an exponent are so `[C]`. A separator is its text's first character.
//!   Not given, they are `.` and `,`, those of the en-US texts this crate
//!   reads; a decimal separator `,` alone leaves no group separator `[C]`.
//!   An empty separator, and two alike, are `#VALUE!` `[C]`. A number is
//!   taken as the text `&` writes `[C]`.
//! - `UNICHAR(number)`: the character of the code point, truncated toward
//!   0. Below 1 or above 1114111 is `#VALUE!`, and a surrogate, 55296 to
//!   57343, `#N/A`, as Microsoft's page states; 65534 and 65535 are `#N/A`
//!   `[C]`.
//! - `UNICODE(text)`: the code point of the first character; the empty text
//!   is `#VALUE!` `[C]`.
//!
//! # Choices where Excel's behaviour was not certain
//!
//! Each is a rule chosen here, marked `[C]` in the P2 record for part 6's
//! Excel check.
//!
//! 1. (Withdrawn: `LEFT` counts characters, ruling J 7.)
//! 2. `VALUE` of a boolean is `#VALUE!`, and of an empty value 0.
//! 3. `TEXT` of a text that reads as a number or a date (ruling F 7)
//!    writes that number; of a text that reads as neither, the text
//!    itself, unless the code holds `@` or four sections, which is
//!    refused (ruling F 5). Of a boolean, its name; of an empty value, 0
//!    written by the code.
//! 4. `TEXT` writes a number by a code of General, fixed, thousands,
//!    percent, date or time, after rounding it to 15 significant digits
//!    (not a date or a time). General writes at most 11 characters, as
//!    the renderer measures a wide column.
//! 5. `TEXT` with a date or time code: a field of a date is a run of `y`
//!    or `d`, or a run of `m` that is not minutes by the renderer's rule (an
//!    hour field before it or a seconds field after it, literals aside;
//!    ruling G 2).

use emend::dates::Epoch;

use super::criteria::{Fold, Piece, fold_one, pattern_by};
use super::functions::{Mode, decimal_round, logical};
use super::{Cells, Class, Item, Refusal, cut_to_cell, number, refuse, scalar};
use crate::eval::functions::Function;
use crate::value::{ErrorValue, MAX_TEXT, Value, text_to_number};

/// A text function applied to its arguments, all read.
pub(crate) fn apply<C: Cells + ?Sized>(
    f: Function,
    args: Vec<Item>,
    at: usize,
    cells: &mut C,
) -> Result<Value, Refusal> {
    if matches!(f, Function::Fixed | Function::Dollar) {
        return with_decimals(f == Function::Dollar, args, at, cells);
    }
    let mut values = Vec::new();
    for arg in args {
        values.push(scalar(arg, cells)?);
    }
    let arg = |i: usize| values.get(i).cloned().unwrap_or(Value::Empty);
    if let Some(e) = values.iter().find_map(|v| match v {
        Value::Error(e) => Some(*e),
        _ => None,
    }) {
        return Ok(Value::Error(e));
    }
    let as_text = |v: Value| v.to_text().unwrap_or_default();
    // The number argument `i`, truncated toward 0, or `default` when not
    // given; an error it reads as is the result.
    let whole =
        |i: usize, default: f64, cells: &mut C| -> Result<Result<f64, ErrorValue>, Refusal> {
            match values.get(i) {
                None => Ok(Ok(default)),
                Some(v) => Ok(number(v, at, cells)?.map(f64::trunc)),
            }
        };
    macro_rules! whole {
        ($i:expr, $default:expr) => {
            match whole($i, $default, cells)? {
                Ok(n) => n,
                Err(e) => return Ok(Value::Error(e)),
            }
        };
    }
    Ok(match f {
        Function::Concatenate => Value::Text(cut_to_cell(
            values.iter().map(|v| as_text(v.clone())).collect(),
        )),
        Function::Right => {
            let count = whole!(1, 1.0);
            if count < 0.0 {
                Value::Error(ErrorValue::Value)
            } else {
                let chars: Vec<char> = as_text(arg(0)).chars().collect();
                let from = chars.len() - take(count, chars.len());
                Value::Text(chars[from..].iter().collect())
            }
        }
        Function::Mid => {
            let (start, count) = (whole!(1, 1.0), whole!(2, 0.0));
            if start < 1.0 || count < 0.0 {
                Value::Error(ErrorValue::Value)
            } else {
                let text = as_text(arg(0));
                if count == 0.0 {
                    // No piece, so no half of a pair (ruling L 2).
                    Value::Text(String::new())
                } else {
                    let (from, to) = piece(&text, start, count, at)?;
                    Value::Text(text[from..to].to_string())
                }
            }
        }
        Function::Find | Function::Search => {
            let start = whole!(2, 1.0);
            let (find, within) = (as_text(arg(0)), as_text(arg(1)));
            match position(f == Function::Search, &find, &within, start) {
                Some(n) => Value::Number(n as f64),
                None => Value::Error(ErrorValue::Value),
            }
        }
        Function::Substitute => {
            let instance = if values.len() > 3 {
                Some(whole!(3, 1.0))
            } else {
                None
            };
            let (text, old, new) = (as_text(arg(0)), as_text(arg(1)), as_text(arg(2)));
            substitute(&text, &old, &new, instance)
        }
        Function::Replace => {
            let (start, count) = (whole!(1, 1.0), whole!(2, 0.0));
            if start < 1.0 || count < 0.0 {
                Value::Error(ErrorValue::Value)
            } else {
                let (old, new) = (as_text(arg(0)), as_text(arg(3)));
                let (from, to) = piece(&old, start, count, at)?;
                let out = [&old[..from], &new, &old[to..]].concat();
                if out.encode_utf16().count() > MAX_TEXT {
                    Value::Error(ErrorValue::Value)
                } else {
                    Value::Text(out)
                }
            }
        }
        Function::Rept => {
            let count = whole!(1, 0.0);
            let text = as_text(arg(0));
            let each = text.encode_utf16().count();
            if !(0.0..REPT_COUNT).contains(&count) || count * each as f64 > MAX_TEXT as f64 {
                Value::Error(ErrorValue::Value)
            } else if each == 0 {
                Value::Text(String::new())
            } else {
                // At most MAX_TEXT here, so the cast is exact.
                Value::Text(text.repeat(count as usize))
            }
        }
        Function::Exact => Value::Boolean(as_text(arg(0)) == as_text(arg(1))),
        Function::Proper => Value::Text(proper(&as_text(arg(0)))),
        Function::Char => {
            let code = whole!(0, 0.0);
            if !(1.0..=255.0).contains(&code) {
                Value::Error(ErrorValue::Value)
            } else if code > 127.0 {
                return Err(refuse(Class::CodePageNotRead, at));
            } else {
                // 1 to 127: ASCII.
                Value::Text(char::from(code as u8).to_string())
            }
        }
        Function::Code => match as_text(arg(0)).chars().next() {
            None => Value::Error(ErrorValue::Value),
            Some(c) if u32::from(c) > 0x7F => return Err(refuse(Class::CodePageNotRead, at)),
            Some(c) => Value::Number(f64::from(u32::from(c))),
        },
        Function::NumberValue => {
            let separator = |i: usize| values.get(i).map(|v| as_text(v.clone()));
            number_value(&as_text(arg(0)), separator(1), separator(2))
                .map_or(Value::Error(ErrorValue::Value), Value::number)
        }
        Function::UniChar => {
            let code = whole!(0, 0.0);
            if !(1.0..=1_114_111.0).contains(&code) {
                Value::Error(ErrorValue::Value)
            } else {
                // From 1 to 1114111 and whole, so the cast is exact.
                match char::from_u32(code as u32) {
                    None | Some('\u{FFFE}' | '\u{FFFF}') => Value::Error(ErrorValue::NA),
                    Some(c) => Value::Text(c.to_string()),
                }
            }
        }
        Function::Unicode => match as_text(arg(0)).chars().next() {
            None => Value::Error(ErrorValue::Value),
            Some(c) => Value::Number(f64::from(u32::from(c))),
        },
        Function::Clean => Value::Text(
            as_text(arg(0))
                .chars()
                .filter(|c| u32::from(*c) > 31)
                .collect(),
        ),
        Function::T => match arg(0) {
            Value::Text(t) => Value::Text(t),
            _ => Value::Text(String::new()),
        },
        Function::Left => {
            let count = match values.get(1) {
                None => 1.0,
                Some(v) => match number(v, at, cells)? {
                    Ok(n) => n.trunc(),
                    Err(e) => return Ok(Value::Error(e)),
                },
            };
            if count < 0.0 {
                Value::Error(ErrorValue::Value)
            } else {
                Value::Text(left(&as_text(arg(0)), count))
            }
        }
        Function::Len => Value::Number(as_text(arg(0)).encode_utf16().count() as f64),
        Function::Lower => Value::Text(as_text(arg(0)).to_lowercase()),
        Function::Upper => Value::Text(upper(&as_text(arg(0)))),
        Function::Trim => Value::Text(trim(&as_text(arg(0)))),
        Function::Value => match arg(0) {
            Value::Boolean(_) => Value::Error(ErrorValue::Value),
            v => match number(&v, at, cells)? {
                Ok(n) => Value::number(n),
                Err(e) => Value::Error(e),
            },
        },
        Function::Text => {
            let code = as_text(arg(1));
            match text(&arg(0), &code, cells.date_system(), at, cells)? {
                Some(t) => Value::Text(t),
                None => return Err(refuse(Class::FormatCodeNotRead, at)),
            }
        }
        _ => Value::Error(ErrorValue::Value),
    })
}

/// The most decimals `FIXED` and `DOLLAR` write `[D]`.
const DECIMALS: f64 = 127.0;

/// `FIXED(number, decimals, no_commas)`, or `DOLLAR(number, decimals)`.
fn with_decimals<C: Cells + ?Sized>(
    dollar: bool,
    args: Vec<Item>,
    at: usize,
    cells: &mut C,
) -> Result<Value, Refusal> {
    let mut args = args.into_iter();
    let n = match number(
        &scalar(args.next().unwrap_or(Item::Missing), cells)?,
        at,
        cells,
    )? {
        Ok(n) => n,
        Err(e) => return Ok(Value::Error(e)),
    };
    let decimals = match args.next() {
        None => 2.0,
        Some(item) => match number(&scalar(item, cells)?, at, cells)? {
            Ok(d) => d.trunc(),
            Err(e) => return Ok(Value::Error(e)),
        },
    };
    let no_commas = match args.next() {
        None => false,
        Some(item) => match logical(&scalar(item, cells)?) {
            Ok(b) => b,
            Err(e) => return Ok(Value::Error(e)),
        },
    };
    if decimals > DECIMALS {
        return Ok(Value::Error(ErrorValue::Value));
    }
    let n = match decimal_round(n, decimals, Mode::HalfAway) {
        Value::Number(n) => n,
        other => return Ok(other),
    };
    // From 0 to 127, so the cast is exact.
    let text = plain(n, decimals.max(0.0) as usize, !no_commas);
    Ok(Value::Text(match (dollar, n < 0.0) {
        (false, false) => text,
        (false, true) => format!("-{text}"),
        (true, false) => format!("${text}"),
        (true, true) => format!("(${text})"),
    }))
}

/// The size of a number as its 15-digit decimal with `decimals` figures after
/// the point, zeros past its digits, and a comma before each three figures of
/// its whole part when `commas`. The number is rounded to those figures before.
fn plain(n: f64, decimals: usize, commas: bool) -> String {
    let printed = format!("{:.14e}", n.abs());
    let (mantissa, exponent) = printed.split_once('e').unwrap_or((&printed, "0"));
    let exponent: i64 = exponent.parse().unwrap_or(0);
    let figures: Vec<char> = mantissa.chars().filter(char::is_ascii_digit).collect();
    // The figure of 10^place.
    let figure = |place: i64| {
        let i = usize::try_from(exponent - place).ok();
        i.and_then(|i| figures.get(i)).copied().unwrap_or('0')
    };
    let mut out = String::new();
    for place in (0..=exponent.max(0)).rev() {
        out.push(figure(place));
        if commas && place > 0 && place % 3 == 0 {
            out.push(',');
        }
    }
    if decimals > 0 {
        out.push('.');
        out.extend((1..=decimals as i64).map(|p| figure(-p)));
    }
    out
}

/// `NUMBERVALUE(text, decimal, group)`, the separators' texts `None` when
/// not given; `None` where the result is `#VALUE!`.
fn number_value(text: &str, decimal: Option<String>, group: Option<String>) -> Option<f64> {
    let point = match decimal {
        None => '.',
        Some(t) => t.chars().next()?,
    };
    let comma = match group {
        None => (point != ',').then_some(','),
        Some(t) => {
            let c = t.chars().next()?;
            if c == point {
                return None;
            }
            Some(c)
        }
    };
    let text: String = text.chars().filter(|c| *c != ' ').collect();
    if text.is_empty() {
        return Some(0.0);
    }
    let digits = text.trim_end_matches('%');
    let percents = text.len() - digits.len();
    let mut plain = String::with_capacity(digits.len());
    // Whether the decimal separator, or an exponent, was passed.
    let mut past = false;
    for c in digits.chars() {
        if c == point {
            if past {
                return None;
            }
            past = true;
            plain.push('.');
        } else if Some(c) == comma {
            if past {
                return None;
            }
        } else if c == '.' {
            return None;
        } else {
            past |= matches!(c, 'e' | 'E');
            plain.push(c);
        }
    }
    let mut n = text_to_number(&plain)?;
    for _ in 0..percents {
        n /= 100.0;
    }
    Some(n)
}

/// The first `count` characters of `text`, a character outside the basic
/// plane counted as one (`specs/0066` ruling J 7).
fn left(text: &str, count: f64) -> String {
    let mut out = String::new();
    let mut taken = 0.0;
    for c in text.chars() {
        taken += 1.0;
        if taken > count {
            break;
        }
        out.push(c);
    }
    out
}

/// `UPPER`: each character's upper case, unless that is more than one
/// character (ruling J 7).
fn upper(text: &str) -> String {
    text.chars().map(upper_one).collect()
}

/// A character's upper case when that is one character, else itself.
fn upper_one(c: char) -> char {
    let mut mapped = c.to_uppercase();
    match (mapped.next(), mapped.next()) {
        (Some(u), None) => u,
        _ => c,
    }
}

/// The count from which `REPT` is `#VALUE!` whatever its text, 2^31
/// (`specs/0071` ruling O 2).
const REPT_COUNT: f64 = 2_147_483_648.0;

/// A count already truncated and not below 0, made at most `most`; a
/// count of 1E308 costs nothing.
fn take(count: f64, most: usize) -> usize {
    if count >= most as f64 {
        most
    } else {
        count as usize
    }
}

/// Where the `count` UTF-16 units of `text` from `start` (from 1; both
/// already truncated and in range) begin and end, in bytes, each at most
/// the text's length; refused where either is inside a pair, whose half
/// no text holds (`specs/0071` ruling K 5).
fn piece(text: &str, start: f64, count: f64, at: usize) -> Result<(usize, usize), Refusal> {
    let place = |unit: f64| {
        let mut passed = 0.0;
        for (i, c) in text.char_indices() {
            if passed >= unit {
                return (passed == unit).then_some(i);
            }
            passed += c.len_utf16() as f64;
        }
        (passed <= unit).then_some(text.len())
    };
    match (place(start - 1.0), place(start - 1.0 + count)) {
        (Some(from), Some(to)) => Ok((from, to)),
        _ => Err(refuse(Class::SplitCharacter, at)),
    }
}

/// Characters' UTF-16 code units.
fn units(chars: &[char]) -> usize {
    chars.iter().map(|c| c.len_utf16()).sum()
}

/// One piece of `SEARCH`'s pattern, in UTF-16 units (`specs/0071` ruling
/// O 5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Unit {
    /// `*`: any run of units.
    Any,
    /// `?`: one unit.
    One,
    /// A unit as written, lower-cased.
    Is(u16),
}

/// A pattern's pieces in units: a character outside the basic plane is
/// two.
fn unit_pieces(pieces: &[Piece]) -> Vec<Unit> {
    let mut out = Vec::with_capacity(pieces.len());
    for p in pieces {
        match p {
            Piece::Any => out.push(Unit::Any),
            Piece::One => out.push(Unit::One),
            Piece::Char(c) => out.extend(c.encode_utf16(&mut [0; 2]).iter().map(|u| Unit::Is(*u))),
        }
    }
    out
}

/// Whether the pieces match a prefix of `text` (already lower-cased as the
/// pieces were), the last `*` returned to when a later piece fails and
/// ended as soon as the pieces are spent. A `*` returned to is moved on one
/// unit at a time, so the cost is at most the text's length times the
/// pieces'.
fn matches_prefix(pieces: &[Unit], text: &[u16]) -> bool {
    let (mut p, mut t) = (0usize, 0usize);
    let mut star: Option<(usize, usize)> = None;
    loop {
        let Some(piece) = pieces.get(p) else {
            return true;
        };
        let taken = match piece {
            Unit::Any => {
                star = Some((p, t));
                p += 1;
                continue;
            }
            Unit::One => t < text.len(),
            Unit::Is(u) => text.get(t) == Some(u),
        };
        if taken {
            p += 1;
            t += 1;
            continue;
        }
        match star {
            Some((sp, st)) if st < text.len() => {
                p = sp + 1;
                t = st + 1;
                star = Some((sp, st + 1));
            }
            _ => return false,
        }
    }
}

/// `FIND` (`search` false) and `SEARCH`: the position, from 1 and in
/// UTF-16 units (`specs/0071` ruling K 4), of `find` in `within` at or
/// after `start` (in units, already truncated); `None` is `#VALUE!`. An
/// empty `find` gives `start` while it is at most the length, plus 1 for
/// `FIND` (`specs/0069` ruling A 4, `specs/0071` ruling K 6).
fn position(search: bool, find: &str, within: &str, start: f64) -> Option<usize> {
    let written: Vec<char> = within.chars().collect();
    let length = units(&written) as f64;
    if find.is_empty() {
        let last = if search { length } else { length + 1.0 };
        return (start >= 1.0 && start <= last).then_some(start as usize);
    }
    if start < 1.0 || start > length {
        return None;
    }
    let fold = |c: &char| if search { fold_one(*c) } else { *c };
    let chars: Vec<char> = written.iter().map(fold).collect();
    // The first character that begins at `start` or after it: a start
    // inside a pair passes over the pair.
    let mut passed = 1.0;
    let from = written
        .iter()
        .position(|c| {
            let begins = passed >= start;
            passed += c.len_utf16() as f64;
            begins
        })
        .unwrap_or(written.len());
    // The units before the first place, at or after character `from`, where
    // `needle` occurs in `chars`, by the standard library's linear search.
    let first = |needle: &str| -> Option<usize> {
        let hay: String = chars[from..].iter().collect();
        hay.find(needle)
            .map(|b| units(&chars[..from]) + hay[..b].encode_utf16().count())
    };
    if !search {
        return first(find).map(|s| s + 1);
    }
    let pieces = pattern_by(find, Fold::One);
    // The pieces before the first `*` match a fixed number of units;
    // the rest, when there is a rest, begins with `*`.
    let head = pieces
        .iter()
        .position(|p| *p == Piece::Any)
        .unwrap_or(pieces.len());
    let (fixed, rest) = pieces.split_at(head);
    let (head, rest) = (unit_pieces(fixed), unit_pieces(rest));
    // A character's lower case has as many units as the character, so a
    // place in `text` is one in `within`.
    let text: Vec<u16> = chars.iter().collect::<String>().encode_utf16().collect();
    // At most the length, so the cast is exact.
    let begin = start as usize - 1;
    let found = if head.is_empty() {
        Some(begin)
    } else if head.contains(&Unit::One) {
        // A `?` among them: tried at each start, at most the text's length
        // times the fixed pieces.
        (begin..text.len()).find(|&s| matches_prefix(&head, &text[s..]))
    } else {
        let needle: String = fixed
            .iter()
            .map(|p| match p {
                Piece::Char(c) => *c,
                _ => '*',
            })
            .collect();
        first(&needle)
    };
    // The first start where the fixed pieces match decides: a rest that
    // fails there fails at every later start, since its `*` could already
    // take whatever a later start would skip (ruling A 3).
    let s = found?;
    matches_prefix(&rest, &text[s + head.len()..]).then_some(s + 1)
}

/// `SUBSTITUTE`: every occurrence of `old`, or the `instance`th (already
/// truncated), replaced by `new`, found left to right without overlap; the
/// length is checked before the text is built.
fn substitute(text: &str, old: &str, new: &str, instance: Option<f64>) -> Value {
    if instance.is_some_and(|i| i < 1.0) {
        return Value::Error(ErrorValue::Value);
    }
    if old.is_empty() {
        return Value::Text(text.to_string());
    }
    let found: Vec<usize> = match instance {
        None => text.match_indices(old).map(|(i, _)| i).collect(),
        Some(i) => {
            let nth = if i > text.len() as f64 {
                usize::MAX
            } else {
                i as usize - 1
            };
            text.match_indices(old)
                .nth(nth)
                .map(|(i, _)| i)
                .into_iter()
                .collect()
        }
    };
    let (old_units, new_units) = (old.encode_utf16().count(), new.encode_utf16().count());
    let total = (text.encode_utf16().count() - found.len() * old_units) as f64
        + found.len() as f64 * new_units as f64;
    if total > MAX_TEXT as f64 {
        return Value::Error(ErrorValue::Value);
    }
    let mut out = String::new();
    let mut last = 0;
    for i in found {
        out.push_str(&text[last..i]);
        out.push_str(new);
        last = i + old.len();
    }
    out.push_str(&text[last..]);
    Value::Text(out)
}

/// `PROPER`: a letter after a character that is no letter, or first, in
/// upper case (as `UPPER` maps one), every other letter in lower case (as
/// `LOWER` maps); the letter test is Unicode's Alphabetic property.
fn proper(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut after_letter = false;
    for c in text.chars() {
        if c.is_alphabetic() {
            if after_letter {
                out.extend(c.to_lowercase());
            } else {
                out.push(upper_one(c));
            }
            after_letter = true;
        } else {
            out.push(c);
            after_letter = false;
        }
    }
    out
}

/// `TRIM`: spaces at either end removed and each run inside made one.
fn trim(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for word in text.split(' ').filter(|w| !w.is_empty()) {
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(word);
    }
    out
}

/// The last serial of a date system.
fn last(epoch: Epoch) -> f64 {
    match epoch {
        Epoch::Y1900 => 2_958_465.0,
        Epoch::Y1904 => 2_957_003.0,
    }
}

/// A code's characters outside quotes, the character after `\` set apart,
/// in ASCII lower case; and whether any of `_`, `*` or `[` is among them.
fn bare(code: &str) -> (String, bool) {
    let mut out = String::new();
    let mut not_read = false;
    let mut chars = code.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => {
                for d in chars.by_ref() {
                    if d == '"' {
                        break;
                    }
                }
            }
            '\\' => {
                chars.next();
            }
            '_' | '*' | '[' => not_read = true,
            _ => out.push(c.to_ascii_lowercase()),
        }
    }
    (out, not_read)
}

/// A part of a date code, as the renderer reads it.
#[derive(Clone, Copy, PartialEq)]
enum Part {
    /// A run of one of `y m d h s`.
    Field(char),
    /// `.0` to `.000`, or `AM/PM` or `A/P`.
    Other,
    /// Anything else.
    Literal,
}

/// Whether a date code (in [`bare`]'s form) holds a field of a date: a run
/// of `y` or `d`, or a run of `m` that is not minutes by the renderer's
/// rule (choice 5, ruling G 2): an `m` run is minutes when the part before
/// it, literals aside, is an hour field or the part after it is a seconds
/// field.
fn has_date_field(bare: &str) -> bool {
    let chars: Vec<char> = bare.chars().collect();
    let mut parts = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let rest: String = chars[i..].iter().collect();
        let c = chars[i];
        if rest.starts_with("am/pm") {
            parts.push(Part::Other);
            i += 5;
        } else if rest.starts_with("a/p") {
            parts.push(Part::Other);
            i += 3;
        } else if matches!(c, 'y' | 'm' | 'd' | 'h' | 's') {
            let run = chars[i..].iter().take_while(|&&d| d == c).count();
            parts.push(Part::Field(c));
            i += run;
        } else if c == '.' && chars.get(i + 1) == Some(&'0') {
            parts.push(Part::Other);
            i += 1 + chars[i + 1..].iter().take_while(|&&d| d == '0').count();
        } else {
            parts.push(Part::Literal);
            i += 1;
        }
    }
    let fields: Vec<Part> = parts.into_iter().filter(|p| *p != Part::Literal).collect();
    fields.iter().enumerate().any(|(i, p)| match p {
        Part::Field('y' | 'd') => true,
        Part::Field('m') => {
            let minute = (i > 0 && fields[i - 1] == Part::Field('h'))
                || fields.get(i + 1) == Some(&Part::Field('s'));
            !minute
        }
        _ => false,
    })
}

/// `TEXT(value, code)`: the text, or `None` where the renderer's text is
/// not the text Excel's `TEXT` gives (ruling F 4), each place a test
/// below:
///
/// - a `_` (the renderer writes the character, Excel a space its width),
///   a `*` (the renderer drops the fill), or any bracket: a colour (the
///   renderer drops it), a locale or a currency (the renderer writes
///   English names whatever the locale), a condition or an elapsed time
///   (the renderer does not follow them in a code);
/// - a code the renderer does not render: scientific, fraction, text,
///   General with more, and any other;
/// - a date or time code with a serial, as it is or taken to the second
///   (rulings G 3 and H 1), the renderer writes as General (below 0, past
///   the last day, 29 February 1900), or with a date field and a serial
///   before 1 March 1900, where Excel's day of the week and day 0 differ
///   from the calendar's; and a date or time code of more than one section
///   (ruling G 4);
/// - a number written with more than 15 significant digits, where Excel
///   writes zeros past the fifteenth; a number code with a comma after the
///   decimal point, which Excel reads as a scaling comma and the renderer
///   writes (ruling H 2);
/// - a text that reads as no number, under a code with `@` or four
///   sections.
fn text<C: Cells + ?Sized>(
    v: &Value,
    code: &str,
    epoch: Epoch,
    at: usize,
    cells: &C,
) -> Result<Option<String>, Refusal> {
    let (bare, not_read) = bare(code);
    if not_read {
        return Ok(None);
    }
    let n = match v {
        Value::Boolean(true) => return Ok(Some("TRUE".to_string())),
        Value::Boolean(false) => return Ok(Some("FALSE".to_string())),
        Value::Text(t) => match number(v, at, cells)? {
            Ok(n) => n,
            Err(_) => {
                let sections = 1 + bare.matches(';').count();
                return Ok((!bare.contains('@') && sections < 4).then(|| t.clone()));
            }
        },
        other => other.to_number().unwrap_or(0.0),
    };
    let datetime =
        bare.contains(['y', 'm', 'd', 'h', 's']) || bare.contains("am/pm") || bare.contains("a/p");
    if datetime {
        // One section alone: the number section of a code with more skips
        // the 15-digit rule and the digit count (ruling G 4).
        if bare.contains(';') {
            return Ok(None);
        }
        // The serial itself and the serial to the second: the renderer
        // rounds to the code's fraction of a second, which may be finer, so
        // each line refuses when either is past it (rulings G 3 and H 1).
        let rounded = (n * 86_400.0).round() / 86_400.0;
        let below = |line: f64| n < line || rounded < line;
        if below(0.0)
            || n >= last(epoch) + 1.0
            || rounded >= last(epoch) + 1.0
            || (epoch == Epoch::Y1900 && has_date_field(&bare) && below(61.0))
        {
            return Ok(None);
        }
        return Ok(emend::numfmt::render(code, n, epoch));
    }
    // A comma after the decimal point: Excel scales by it, the renderer
    // writes it (ruling H 2).
    if bare.split(';').any(|section| {
        section
            .find('.')
            .is_some_and(|point| section[point..].contains(','))
    }) {
        return Ok(None);
    }
    // Fifteen significant digits, as Excel holds the number it writes.
    let n: f64 = format!("{n:.14e}").parse().unwrap_or(n);
    let Some(out) = emend::numfmt::render(code, n, epoch) else {
        return Ok(None);
    };
    let significant = out
        .bytes()
        .filter(u8::is_ascii_digit)
        .skip_while(|&b| b == b'0')
        .count();
    Ok((significant <= 15).then_some(out))
}

#[cfg(test)]
mod tests;
