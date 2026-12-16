//! A formula's values and Excel's coercion rules
//! (`specs/0062-calc-values-and-operators.md`, "Values and operators (P2)").
//!
//! A [`Value`] is a number, a text, a boolean, an [`ErrorValue`] or empty.
//! Dates are numbers.
//!
//! # Coercion
//!
//! - In arithmetic ([`Value::to_number`]): an empty value is 0; a boolean is
//!   1 or 0; a text is the number it reads as ([`text_to_number`]), and
//!   `#VALUE!` when it reads as none; an error is itself.
//! - In `&` ([`Value::to_text`]): an empty value is the empty text; a
//!   boolean is `TRUE` or `FALSE`; a number is printed by [`general`]; an
//!   error is itself.
//! - In a comparison ([`compare`]) nothing is coerced: numbers come before
//!   texts and texts before booleans, whatever their values. An empty value
//!   takes the other side's kind: 0, the empty text or `FALSE`.
//!
//! # Choices where Excel's behaviour was not certain
//!
//! Each of these is a rule chosen here and named in the P2 stop report;
//! the corpus comparison of P3 tests them.
//!
//! - [`general`]: a number is rounded to 15 significant digits. When the
//!   rounded number's decimal exponent is from -9 to 15 it is written in
//!   fixed notation with no trailing zeros (`0.333333333333333`,
//!   `0.000001`, `123456789012345`, `1000000000000000`); otherwise in
//!   scientific notation with the mantissa's trailing zeros removed and a
//!   signed exponent of at least two digits (`1E+16`,
//!   `1.23456789012346E+17`, `1.5E-10`). Excel wrote `1E15` so in full
//!   (`specs/0066` ruling J 5, round 2's R87b). The rest of exponent 15,
//!   and exponent 16 and up, are unread (ruling M 2). The
//!   decimal rounding is Rust's, of the double's exact value. Negative
//!   zero is written `0`.
//! - [`text_to_number`]: spaces around the text are ignored; the rest is an
//!   optional sign, digits with an optional decimal point (or a point and
//!   digits), an optional exponent, and an optional `%` that divides by
//!   100. Thousands separators, currency signs, parentheses for a negative
//!   number, dates and times are not read. Criteria read a text by this
//!   rule.
//! - [`text_to_number_in_arithmetic`]: as [`text_to_number`], and besides
//!   a number in parentheses is its negative and a number after `$` is
//!   itself, as an English (United States) Excel gave `"(1)"+0` and
//!   `"$1"+0` (`specs/0066` ruling J 9, round 2's R87g, R87h). Other forms
//!   (`($1)`, `$(1)`, `-$1`, `$ 1`, `1$`, other currency signs, `$1,000`),
//!   these forms in criteria, and these forms as a function's number
//!   argument given as text, are unread (ruling M 3): the two forms were
//!   read under `+0` alone. A text read by neither is
//!   `#VALUE!` from [`Value::to_number`]. The evaluator reads a text in
//!   arithmetic and in
//!   a function's number argument by this rule first and then by its date
//!   reader (`specs/0064` ruling F 7): a date text is its serial, and a
//!   text that reader does not read but Excel may read as a date (a time,
//!   or two groups of digits such as `1,000`) is refused there.
//! - [`compare`]: two texts are compared character by character after each
//!   is lower-cased by Unicode's full mapping (`char::to_lowercase`, so
//!   one character may become two), not by a locale's collation.
//!   Two numbers are compared exactly, as doubles, with no 15-digit
//!   tolerance.
//! - A text longer than 32767 UTF-16 code units made by `&` is cut to its
//!   first 32767, as Excel gave a long text joined to one more character
//!   (`specs/0066` ruling J 10, round 2's R87m). Where the cut would fall
//!   inside a surrogate pair the whole character is dropped; that case is
//!   unread.

use std::cmp::Ordering;
use std::fmt;

/// The longest text a cell holds, in UTF-16 code units.
pub const MAX_TEXT: usize = 32767;

/// A formula's value.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum Value {
    /// A number; never NaN or infinite.
    Number(f64),
    /// A text.
    Text(String),
    /// `TRUE` or `FALSE`.
    Boolean(bool),
    /// An error value.
    Error(ErrorValue),
    /// An empty cell.
    Empty,
}

/// Excel's error values: the standard's seven and the later ones Excel
/// writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum ErrorValue {
    /// `#NULL!`
    Null,
    /// `#DIV/0!`
    Div0,
    /// `#VALUE!`
    Value,
    /// `#REF!`
    Ref,
    /// `#NAME?`
    Name,
    /// `#NUM!`
    Num,
    /// `#N/A`
    NA,
    /// `#GETTING_DATA`
    GettingData,
    /// `#SPILL!`
    Spill,
    /// `#CALC!`
    Calc,
    /// `#FIELD!`
    Field,
    /// `#BLOCKED!`
    Blocked,
    /// `#CONNECT!`
    Connect,
    /// `#UNKNOWN!`
    Unknown,
    /// `#BUSY!`
    Busy,
}

impl ErrorValue {
    /// Every error value, in order.
    pub const ALL: [ErrorValue; 15] = [
        ErrorValue::Null,
        ErrorValue::Div0,
        ErrorValue::Value,
        ErrorValue::Ref,
        ErrorValue::Name,
        ErrorValue::Num,
        ErrorValue::NA,
        ErrorValue::GettingData,
        ErrorValue::Spill,
        ErrorValue::Calc,
        ErrorValue::Field,
        ErrorValue::Blocked,
        ErrorValue::Connect,
        ErrorValue::Unknown,
        ErrorValue::Busy,
    ];

    /// The error's text, as Excel writes it.
    pub fn text(self) -> &'static str {
        match self {
            ErrorValue::Null => "#NULL!",
            ErrorValue::Div0 => "#DIV/0!",
            ErrorValue::Value => "#VALUE!",
            ErrorValue::Ref => "#REF!",
            ErrorValue::Name => "#NAME?",
            ErrorValue::Num => "#NUM!",
            ErrorValue::NA => "#N/A",
            ErrorValue::GettingData => "#GETTING_DATA",
            ErrorValue::Spill => "#SPILL!",
            ErrorValue::Calc => "#CALC!",
            ErrorValue::Field => "#FIELD!",
            ErrorValue::Blocked => "#BLOCKED!",
            ErrorValue::Connect => "#CONNECT!",
            ErrorValue::Unknown => "#UNKNOWN!",
            ErrorValue::Busy => "#BUSY!",
        }
    }

    /// The error a text names, case ignored; `None` for any other text.
    pub fn from_text(text: &str) -> Option<ErrorValue> {
        ErrorValue::ALL
            .into_iter()
            .find(|e| e.text().eq_ignore_ascii_case(text))
    }
}

impl fmt::Display for ErrorValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.text())
    }
}

impl Value {
    /// A number, or `#NUM!` when it is NaN or infinite.
    pub fn number(n: f64) -> Value {
        if n.is_finite() {
            Value::Number(n)
        } else {
            Value::Error(ErrorValue::Num)
        }
    }

    /// The value in arithmetic.
    ///
    /// # Errors
    ///
    /// The value's own error, or `#VALUE!` for a text that reads as no
    /// number.
    pub fn to_number(&self) -> Result<f64, ErrorValue> {
        match self {
            Value::Number(n) => Ok(*n),
            Value::Boolean(b) => Ok(f64::from(u8::from(*b))),
            Value::Empty => Ok(0.0),
            Value::Text(t) => text_to_number_in_arithmetic(t).ok_or(ErrorValue::Value),
            Value::Error(e) => Err(*e),
        }
    }

    /// The value in `&`.
    ///
    /// # Errors
    ///
    /// The value's own error.
    pub fn to_text(&self) -> Result<String, ErrorValue> {
        match self {
            Value::Number(n) => Ok(general(*n)),
            Value::Boolean(true) => Ok("TRUE".to_string()),
            Value::Boolean(false) => Ok("FALSE".to_string()),
            Value::Empty => Ok(String::new()),
            Value::Text(t) => Ok(t.clone()),
            Value::Error(e) => Err(*e),
        }
    }
}

/// The number a text reads as in arithmetic and in a function's number
/// argument, or `None`: [`text_to_number`]'s, a number in parentheses as
/// its negative, a number after `$` as itself (ruling J 9). Excel was read
/// with these two forms under `+0` alone; as a function's argument they
/// are unread (ruling M 3).
pub fn text_to_number_in_arithmetic(text: &str) -> Option<f64> {
    if let Some(n) = text_to_number(text) {
        return Some(n);
    }
    let t = text.trim_matches(' ');
    let plain = |s: &str| !s.starts_with(['+', '-', ' ']) && !s.ends_with(' ');
    if let Some(inner) = t.strip_prefix('(').and_then(|s| s.strip_suffix(')')) {
        return plain(inner)
            .then(|| text_to_number(inner))
            .flatten()
            .map(|n| -n);
    }
    if let Some(rest) = t.strip_prefix('$') {
        return plain(rest).then(|| text_to_number(rest)).flatten();
    }
    None
}

/// The number a text reads as in criteria and as the base of arithmetic's
/// reading, or `None`; the module's "Choices" give the rule.
pub fn text_to_number(text: &str) -> Option<f64> {
    let t = text.trim_matches(' ');
    let (t, percent) = match t.strip_suffix('%') {
        Some(rest) => (rest.trim_end_matches(' '), true),
        None => (t, false),
    };
    let b = t.as_bytes();
    let mut i = usize::from(matches!(b.first(), Some(b'+' | b'-')));
    let digits = |mut j: usize| {
        while j < b.len() && b[j].is_ascii_digit() {
            j += 1;
        }
        j
    };
    let int_end = digits(i);
    let mut seen = int_end > i;
    i = int_end;
    if i < b.len() && b[i] == b'.' {
        let frac_end = digits(i + 1);
        seen |= frac_end > i + 1;
        i = frac_end;
    }
    if !seen {
        return None;
    }
    if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
        let mut j = i + 1;
        if j < b.len() && (b[j] == b'+' || b[j] == b'-') {
            j += 1;
        }
        let exp_end = digits(j);
        if exp_end == j {
            return None;
        }
        i = exp_end;
    }
    if i != b.len() {
        return None;
    }
    let n: f64 = t.parse().ok()?;
    let n = if percent { n / 100.0 } else { n };
    n.is_finite().then_some(n)
}

/// A number as Excel's General format writes it in `&`, to 15 significant
/// digits; the module's "Choices" give the rule.
pub fn general(n: f64) -> String {
    if n == 0.0 || !n.is_finite() {
        return if n.is_nan() {
            "NaN".to_string()
        } else if n.is_infinite() {
            if n > 0.0 { "inf" } else { "-inf" }.to_string()
        } else {
            "0".to_string()
        };
    }
    // Fifteen significant digits: one before the point and fourteen after.
    let sci = format!("{:.14e}", n.abs());
    let (mantissa, exp) = sci.split_once('e').unwrap_or((&sci, "0"));
    let exp: i32 = exp.parse().unwrap_or(0);
    let digits: String = mantissa.chars().filter(char::is_ascii_digit).collect();
    let digits = digits.trim_end_matches('0');
    let digits = if digits.is_empty() { "0" } else { digits };
    let mut out = String::new();
    if n < 0.0 {
        out.push('-');
    }
    if (-9..16).contains(&exp) {
        if exp >= 0 {
            let int_len = usize::try_from(exp).unwrap_or(0) + 1;
            if digits.len() <= int_len {
                out.push_str(digits);
                out.extend(std::iter::repeat_n('0', int_len - digits.len()));
            } else {
                out.push_str(&digits[..int_len]);
                out.push('.');
                out.push_str(&digits[int_len..]);
            }
        } else {
            out.push_str("0.");
            let zeros = usize::try_from(-exp - 1).unwrap_or(0);
            out.extend(std::iter::repeat_n('0', zeros));
            out.push_str(digits);
        }
    } else {
        out.push_str(&digits[..1]);
        if digits.len() > 1 {
            out.push('.');
            out.push_str(&digits[1..]);
        }
        out.push('E');
        out.push(if exp < 0 { '-' } else { '+' });
        let e = exp.unsigned_abs();
        if e < 10 {
            out.push('0');
        }
        out.push_str(&e.to_string());
    }
    out
}

/// The order of two values in a comparison.
///
/// # Errors
///
/// The left value's error, else the right value's.
pub fn compare(left: &Value, right: &Value) -> Result<Ordering, ErrorValue> {
    if let Value::Error(e) = left {
        return Err(*e);
    }
    if let Value::Error(e) = right {
        return Err(*e);
    }
    let zero = Value::Number(0.0);
    let empty_text = Value::Text(String::new());
    let fals = Value::Boolean(false);
    let stand_in = |other: &Value| match other {
        Value::Text(_) => &empty_text,
        Value::Boolean(_) => &fals,
        _ => &zero,
    };
    let (l, r) = match (left, right) {
        (Value::Empty, Value::Empty) => return Ok(Ordering::Equal),
        (Value::Empty, other) => (stand_in(other), other),
        (other, Value::Empty) => (other, stand_in(other)),
        pair => pair,
    };
    let rank = |v: &Value| match v {
        Value::Number(_) => 0,
        Value::Text(_) => 1,
        _ => 2,
    };
    Ok(match (l, r) {
        (Value::Number(a), Value::Number(b)) => a.partial_cmp(b).unwrap_or(Ordering::Equal),
        (Value::Text(a), Value::Text(b)) => a
            .chars()
            .flat_map(char::to_lowercase)
            .cmp(b.chars().flat_map(char::to_lowercase)),
        (Value::Boolean(a), Value::Boolean(b)) => a.cmp(b),
        (a, b) => rank(a).cmp(&rank(b)),
    })
}

#[cfg(test)]
mod tests;
