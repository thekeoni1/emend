//! What a number shows under a number format code
//! (`specs/0064-calc-functions-second-set.md`, decision 1 A and ruling F 3):
//! the renderer column autofit measures, exposed as one call.
//!
//! The renderer was written to measure a cell's width. It renders General,
//! the fixed, thousands and percent codes, and the date and time codes; any
//! other code gives `None`. It writes `_x` as `x` and drops `*x`, drops a
//! colour and a locale, and writes month and day names and the AM and PM
//! marks in English whatever a locale bracket says. A code with a
//! condition or an elapsed-time bracket gives `None`.

pub(crate) mod format;

use crate::dates::Epoch;
use crate::styles::NumberFormat;

/// What `value` shows under the format code `code` in the date system
/// `epoch`, as column autofit renders it; `None` when the renderer does not
/// follow the code.
pub fn render(code: &str, value: f64, epoch: Epoch) -> Option<String> {
    match format::shown(value, &NumberFormat::Code(code.into()), epoch) {
        format::Shown::Text(text) => Some(text),
        format::Shown::Estimated { .. } => None,
    }
}
