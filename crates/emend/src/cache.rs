//! A formula cell's cached value, the Cargo feature `cache`
//! (`specs/0065-calc-recalculation.md`, planning's rulings M 3, M 8 and
//! N 2).
//!
//! emend does not evaluate. A caller that does (`emend-calc`) records the
//! value it computed for a formula cell with
//! [`crate::package::Package::set_cached_value`], which writes the cell's
//! `<v>` and `t` and copies its `<f>` byte for byte: a normal formula, a
//! shared formula's master and a shared member. The same caller records a
//! new formula with its value, or a formula replaced by a value, through
//! [`crate::package::Package::set_formula_with_value`] and
//! [`crate::package::Package::replace_formula`]: the calculation chain is
//! dropped as for any formula edit, and the formula rule does not set
//! `fullCalcOnLoad` (ruling N 2). The caller decides the flag, through
//! [`crate::package::Package::recalculate_on_open`].
//!
//! How each value is written:
//!
//! - A number: no `t`, and `<v>` holds the text [`crate::Value::Number`]
//!   writes: `f64`'s `Display` when the value is zero or its magnitude is at
//!   least `1e-7` and below `1e21`, else its `{:E}` form. Both are the
//!   shortest text that reads back as the same double, so a read of the
//!   cell gives back the double written. A number that is not finite is
//!   refused.
//! - A text: `t="str"`, `<v>` holding the text escaped for XML as
//!   [`crate::Value::Text`] escapes it, a text holding a character XML 1.0
//!   forbids refused. A text that begins or ends with a space, a tab, a
//!   line feed or a carriage return takes `xml:space="preserve"` on `<v>`,
//!   as a `<t>` does: Excel's own form for a cached text with a space at
//!   either end (`specs/0066` ruling J 13; every such `<v>` of the
//!   corpus's Excel files carries it). A tab at either end was not read
//!   back by Excel. The reader gives the same text with and without the
//!   attribute.
//! - A boolean: `t="b"`, `<v>` holding `1` or `0`.
//! - An error: `t="e"`, `<v>` holding one of [`ERRORS`]; any other text is
//!   refused.

use crate::archive::Error;
use crate::cells::{forbidden_in_xml, number_text, text_escaped};

/// The error values a cached value may hold, as Excel writes them.
pub const ERRORS: [&str; 15] = [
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
    "#CONNECT!",
    "#UNKNOWN!",
    "#BUSY!",
];

/// A formula cell's cached value.
#[derive(Clone, Debug, PartialEq)]
pub enum Cached {
    /// A number, written with no `t`.
    Number(f64),
    /// A text, written as `t="str"`.
    Text(String),
    /// A boolean, written as `t="b"`.
    Boolean(bool),
    /// An error, one of [`ERRORS`], written as `t="e"`.
    Error(String),
}

impl Cached {
    /// Refuses a value the format cannot carry, with the message
    /// [`crate::package::Package::write_to`] reports for it, so a caller
    /// can leave such a value out before it records it
    /// (`specs/0065-calc-recalculation.md`, ruling Q 5).
    ///
    /// # Errors
    ///
    /// A number that is not finite, a text holding a character XML cannot
    /// carry, or an error that is not one of [`ERRORS`].
    pub fn check(&self) -> Result<(), Error> {
        match self {
            Cached::Number(number) if !number.is_finite() => Err(Error::Package(
                "a number that is not finite cannot be written",
            )),
            Cached::Text(text) if text.chars().any(forbidden_in_xml) => {
                Err(Error::Package("a text holds a character XML cannot carry"))
            }
            Cached::Error(text) if !ERRORS.contains(&text.as_str()) => {
                Err(Error::Package("a cached error is not an error value"))
            }
            _ => Ok(()),
        }
    }

    /// The `t` bytes the value takes, or none for a number.
    pub(crate) fn kind(&self) -> Option<&'static [u8]> {
        match self {
            Cached::Number(_) => None,
            Cached::Text(_) => Some(b"str"),
            Cached::Boolean(_) => Some(b"b"),
            Cached::Error(_) => Some(b"e"),
        }
    }

    /// The `<v>` element, with `prefix` (its colon included) on its name.
    pub(crate) fn element(&self, prefix: &[u8]) -> Vec<u8> {
        let text: Vec<u8> = match self {
            Cached::Number(number) => number_text(*number).into_bytes(),
            Cached::Text(text) => text_escaped(text),
            Cached::Boolean(value) => if *value { b"1" } else { b"0" }.to_vec(),
            Cached::Error(text) => text.as_bytes().to_vec(),
        };
        let mut out = [b"<".as_slice(), prefix, b"v"].concat();
        if let Cached::Text(text) = self {
            let space = |c: Option<char>| c.is_some_and(|c| matches!(c, ' ' | '\t' | '\n' | '\r'));
            if space(text.chars().next()) || space(text.chars().last()) {
                out.extend_from_slice(b" xml:space=\"preserve\"");
            }
        }
        out.push(b'>');
        out.extend_from_slice(&text);
        out.extend_from_slice(&[b"</".as_slice(), prefix, b"v>"].concat());
        out
    }
}

/// A new normal formula's cell with its cached value: `r`, `s` when there
/// is one, the value's `t`, then `<f>` escaped as [`crate::Value::Formula`]
/// escapes it and `<v>`. The formula and the value have been checked.
pub(crate) fn formula_element(
    reference: crate::cells::CellRef,
    style: Option<&[u8]>,
    text: &str,
    cached: &Cached,
    prefix: &[u8],
) -> Vec<u8> {
    let p = prefix;
    let mut out = [b"<".as_slice(), p, b"c r=\""].concat();
    out.extend_from_slice(reference.a1().as_bytes());
    out.push(b'"');
    if let Some(style) = style {
        out.extend_from_slice(b" s=\"");
        out.extend_from_slice(style);
        out.push(b'"');
    }
    if let Some(kind) = cached.kind() {
        out.extend_from_slice(b" t=\"");
        out.extend_from_slice(kind);
        out.push(b'"');
    }
    out.extend_from_slice(&[b"><".as_slice(), p, b"f>"].concat());
    out.extend_from_slice(quick_xml::escape::partial_escape(text).as_bytes());
    out.extend_from_slice(&[b"</".as_slice(), p, b"f>"].concat());
    out.extend_from_slice(&cached.element(p));
    out.extend_from_slice(&[b"</".as_slice(), p, b"c>"].concat());
    out
}
