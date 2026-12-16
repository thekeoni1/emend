//! The seven text functions (`specs/0064-calc-functions-second-set.md`,
//! "Text and the rest (P2)", and planning's ruling F): `LEFT`, `LEN`,
//! `LOWER`, `UPPER`, `TRIM`, `VALUE` and `TEXT`.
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
//!   F24t005); other text functions over such characters are unread.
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

use super::{Cells, Class, Item, Refusal, number, refuse, scalar};
use crate::eval::functions::Function;
use crate::value::{ErrorValue, Value};

/// A text function applied to its arguments, all read.
pub(crate) fn apply<C: Cells + ?Sized>(
    f: Function,
    args: Vec<Item>,
    at: usize,
    cells: &mut C,
) -> Result<Value, Refusal> {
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
    Ok(match f {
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

/// The first `count` UTF-16 code units of `text`; a pair the count would
/// split is left out (choice 1).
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
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        let mut mapped = c.to_uppercase();
        match (mapped.next(), mapped.next()) {
            (Some(u), None) => out.push(u),
            _ => out.push(c),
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
