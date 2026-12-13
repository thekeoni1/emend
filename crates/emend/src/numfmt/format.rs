//! What a number shows under its number format (`specs/0057-autofit.md`,
//! "The text measured", ruling B): General, the rendered built-in formats,
//! one reader of a format code for the custom codes of the classes general,
//! fixed, percent and datetime, and the estimate for every other format.
//!
//! Month and day names and the AM and PM marks are English whatever a
//! locale bracket says. A code the reader cannot follow is estimated, never
//! an error.

use crate::dates::{DateTime, Epoch};
use crate::styles::NumberFormat;

/// What a number shows: a text, or an estimate's parts when its format is
/// not rendered.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Shown {
    /// The text the format gives, `_x` written as `x` (its width) and `*x`
    /// as nothing.
    Text(String),
    /// Not rendered: the number's General text, and the number of
    /// characters of the format code's first section, each to be counted
    /// as a digit; the wider of the two is measured.
    Estimated {
        /// The number's General text.
        general: String,
        /// The first section's characters, 0 when there is no code.
        digits: usize,
    },
}

/// The built-in formats rendered (ruling B), with the code each is
/// rendered by: Excel's own en-US rendering of the id. Id 49 (`@`) shows a
/// number as General.
fn rendered_builtin(id: u32) -> Option<&'static str> {
    Some(match id {
        0 | 49 => "General",
        1 => "0",
        2 => "0.00",
        3 => "#,##0",
        4 => "#,##0.00",
        9 => "0%",
        10 => "0.00%",
        14 => "m/d/yyyy",
        15 => "d-mmm-yy",
        16 => "d-mmm",
        17 => "mmm-yy",
        18 => "h:mm AM/PM",
        19 => "h:mm:ss AM/PM",
        20 => "h:mm",
        21 => "h:mm:ss",
        22 => "m/d/yyyy h:mm",
        37 => "#,##0 ;(#,##0)",
        38 => "#,##0 ;[Red](#,##0)",
        39 => "#,##0.00;(#,##0.00)",
        40 => "#,##0.00;[Red](#,##0.00)",
        45 => "mm:ss",
        46 => "[h]:mm:ss",
        47 => "mm:ss.0",
        _ => return None,
    })
}

/// The code of an estimated built-in format, for the estimate's digit
/// count: Excel's en-US code where the id has one, `None` for the ids whose
/// code depends on the locale (27 to 36, 50 to 58) and for an id no table
/// defines.
fn estimated_builtin(id: u32) -> Option<&'static str> {
    Some(match id {
        5 => "$#,##0_);($#,##0)",
        6 => "$#,##0_);[Red]($#,##0)",
        7 => "$#,##0.00_);($#,##0.00)",
        8 => "$#,##0.00_);[Red]($#,##0.00)",
        11 => "0.00E+00",
        12 => "# ?/?",
        13 => "# ??/??",
        41 => "_(* #,##0_);_(* (#,##0);_(* \"-\"_);_(@_)",
        42 => "_(\"$\"* #,##0_);_(\"$\"* (#,##0);_(\"$\"* \"-\"_);_(@_)",
        43 => "_(* #,##0.00_);_(* (#,##0.00);_(* \"-\"??_);_(@_)",
        44 => "_(\"$\"* #,##0.00_);_(\"$\"* (#,##0.00);_(\"$\"* \"-\"??_);_(@_)",
        48 => "##0.0E+0",
        _ => return None,
    })
}

/// What `value` shows under `format`, in the workbook's date system.
pub(crate) fn shown(value: f64, format: &NumberFormat, epoch: Epoch) -> Shown {
    match format {
        NumberFormat::BuiltIn(id) => match rendered_builtin(*id) {
            Some(code) => match render(code, value, epoch, *id == 46) {
                Some(text) => Shown::Text(text),
                None => estimate(value, Some(code)),
            },
            None => estimate(value, estimated_builtin(*id)),
        },
        NumberFormat::Code(code) => {
            let rendered = matches!(class(code), "general" | "fixed" | "percent" | "datetime");
            match rendered
                .then(|| render(code, value, epoch, false))
                .flatten()
            {
                Some(text) => Shown::Text(text),
                None => estimate(value, Some(code)),
            }
        }
    }
}

/// The estimate of `value` under the code `code`.
fn estimate(value: f64, code: Option<&str>) -> Shown {
    Shown::Estimated {
        general: general(value),
        digits: code
            .and_then(|code| split_sections(code).into_iter().next())
            .map_or(0, |first| first.chars().count()),
    }
}

/// The class of a custom format code, by the rule of the P1 survey
/// (`tools/autofit-survey`, ruling B): the code is read once, left to
/// right; quoted text, the character after `\`, the character after `_` or
/// `*` and bracketed text are set apart, and the class is the first that
/// holds over what remains, in ASCII lower case: `general` (that word alone,
/// with no literal, padding or bracket), `general_mixed`, `datetime` (any of
/// `y m d h s`, `am/pm`, `a/p`, or an elapsed-time bracket), `scientific`
/// (`e+` or `e-`), `percent`, `fraction` (`/`), `text` (`@` with none of
/// `0 # ?`), `fixed` (only `0 # ? , . ;`, the reader's plain literals
/// `$ - + ( ) : ! ^ & ' ~ { } < > =` and the space, and the euro, pound and
/// yen signs, with at least one of `0 # ?`; ruling F 2), `other`.
pub(crate) fn class(code: &str) -> &'static str {
    let mut bare = String::new();
    let (mut literal, mut padding, mut bracket, mut elapsed) = (false, false, false, false);
    let mut chars = code.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => {
                literal = true;
                for d in chars.by_ref() {
                    if d == '"' {
                        break;
                    }
                }
            }
            '\\' => {
                literal = true;
                chars.next();
            }
            '_' | '*' => {
                padding = true;
                chars.next();
            }
            '[' => {
                bracket = true;
                let mut inner = String::new();
                for d in chars.by_ref() {
                    if d == ']' {
                        break;
                    }
                    inner.push(d);
                }
                let lower = inner.to_ascii_lowercase();
                if !lower.is_empty() && lower.bytes().all(|b| matches!(b, b'h' | b'm' | b's')) {
                    elapsed = true;
                }
            }
            _ => bare.push(c.to_ascii_lowercase()),
        }
    }
    let digits = bare.contains(['0', '#', '?']);
    if bare.contains("general") {
        if bare.trim() == "general" && !literal && !padding && !bracket {
            "general"
        } else {
            "general_mixed"
        }
    } else if elapsed
        || bare.contains(['y', 'm', 'd', 'h', 's'])
        || bare.contains("am/pm")
        || bare.contains("a/p")
    {
        "datetime"
    } else if bare.contains("e+") || bare.contains("e-") {
        "scientific"
    } else if bare.contains('%') {
        "percent"
    } else if bare.contains('/') {
        "fraction"
    } else if bare.contains('@') && !digits {
        "text"
    } else if digits
        && bare
            .chars()
            .all(|c| matches!(c, '0' | '#' | '?' | ',' | '.' | ';') || plain_literal(c))
    {
        "fixed"
    } else {
        "other"
    }
}

/// A code's sections, split at each `;` outside quotes, brackets and the
/// character after `\`, `_` or `*`.
fn split_sections(code: &str) -> Vec<String> {
    let mut sections = vec![String::new()];
    let mut chars = code.chars();
    while let Some(c) = chars.next() {
        let current = sections.last_mut().expect("never empty");
        match c {
            ';' => {
                sections.push(String::new());
                continue;
            }
            '"' => {
                current.push(c);
                for d in chars.by_ref() {
                    current.push(d);
                    if d == '"' {
                        break;
                    }
                }
            }
            '[' => {
                current.push(c);
                for d in chars.by_ref() {
                    current.push(d);
                    if d == ']' {
                        break;
                    }
                }
            }
            '\\' | '_' | '*' => {
                current.push(c);
                if let Some(d) = chars.next() {
                    current.push(d);
                }
            }
            _ => current.push(c),
        }
    }
    sections
}

/// What `value` shows under `code`, or `None` when the reader cannot follow
/// the code. `elapsed` allows an elapsed-time bracket (`[h]`, built-in 46
/// alone, ruling B).
pub(crate) fn render(code: &str, value: f64, epoch: Epoch, elapsed: bool) -> Option<String> {
    if !value.is_finite() {
        return None;
    }
    let sections = split_sections(code);
    if sections.len() > 4 {
        return None;
    }
    // The section by the value's sign; with an explicit section for
    // negatives the value is written without its sign.
    let (section, signed) = match sections.len() {
        1 => (&sections[0], true),
        _ if value > 0.0 => (&sections[0], false),
        _ if value < 0.0 => (&sections[1], false),
        2 => (&sections[0], false),
        _ => (&sections[2], false),
    };
    let section = strip_brackets(section, elapsed)?;
    let lower = section.text.to_ascii_lowercase();
    if lower.trim() == "general" && section.text.trim().len() == 7 && !section.elapsed {
        let text = general(if signed { value } else { value.abs() });
        return Some(format!("{}{text}", section.prefix));
    }
    let body = if is_date_section(&section.text) || section.elapsed {
        render_date(&section.text, value, epoch)?
    } else {
        render_number(&section.text, if signed { value } else { value.abs() })?
    };
    Some(format!("{}{body}", section.prefix))
}

/// A section with its brackets read: what remains, a currency symbol to
/// write first, and whether it held an elapsed-time bracket.
struct Section {
    text: String,
    prefix: String,
    elapsed: bool,
}

/// Reads a section's brackets: a colour (`[Red]`, `[Color10]`) and a locale
/// (`[$-409]`) are dropped, a currency (`[$EUR-409]`, `[$$]`) writes its
/// symbol where it stands, and an elapsed-time bracket (`[h]`, `[mm]`,
/// `[ss]`) is kept as its letters when `elapsed` allows it. A condition
/// (`[>100]`) and any other bracket make the code one the reader cannot
/// follow. A currency symbol is kept in place as quoted text; `prefix` is
/// unused by it and stays empty.
fn strip_brackets(section: &str, elapsed: bool) -> Option<Section> {
    let mut out = Section {
        text: String::new(),
        prefix: String::new(),
        elapsed: false,
    };
    let mut chars = section.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => {
                out.text.push(c);
                for d in chars.by_ref() {
                    out.text.push(d);
                    if d == '"' {
                        break;
                    }
                }
            }
            '\\' | '_' | '*' => {
                out.text.push(c);
                if let Some(d) = chars.next() {
                    out.text.push(d);
                }
            }
            '[' => {
                let mut inner = String::new();
                let mut closed = false;
                for d in chars.by_ref() {
                    if d == ']' {
                        closed = true;
                        break;
                    }
                    inner.push(d);
                }
                if !closed {
                    return None;
                }
                let lower = inner.to_ascii_lowercase();
                if let Some(rest) = inner.strip_prefix('$') {
                    let symbol = rest.split('-').next().unwrap_or("");
                    if !symbol.is_empty() {
                        out.text.push('"');
                        out.text.push_str(&symbol.replace('"', ""));
                        out.text.push('"');
                    }
                } else if !is_colour(&lower) {
                    let elapsed_field = !lower.is_empty()
                        && lower.bytes().all(|b| matches!(b, b'h' | b'm' | b's'))
                        && lower.bytes().all(|b| b == lower.as_bytes()[0]);
                    if !elapsed_field || !elapsed {
                        return None;
                    }
                    out.elapsed = true;
                    // Kept as the marker and the run: the date reader reads
                    // it as an elapsed field.
                    out.text.push(ELAPSED);
                    out.text.push_str(&lower);
                }
            }
            _ => out.text.push(c),
        }
    }
    Some(out)
}

/// Stands before an elapsed-time bracket's letters in a section whose
/// brackets [`strip_brackets`] has read: a private-use character no code
/// writes unquoted, since the reader refuses one.
const ELAPSED: char = '\u{E000}';

/// Whether a bracket's lower-case text is a colour Excel knows.
fn is_colour(lower: &str) -> bool {
    matches!(
        lower,
        "black" | "blue" | "cyan" | "green" | "magenta" | "red" | "white" | "yellow"
    ) || lower
        .strip_prefix("color")
        .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

/// Whether a section (brackets read) holds a date or time letter outside
/// quotes and escapes.
fn is_date_section(section: &str) -> bool {
    let mut chars = section.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => {
                for d in chars.by_ref() {
                    if d == '"' {
                        break;
                    }
                }
            }
            '\\' | '_' | '*' => {
                chars.next();
            }
            'y' | 'Y' | 'm' | 'M' | 'd' | 'D' | 'h' | 'H' | 's' | 'S' => return true,
            'a' | 'A'
                if {
                    let rest: String = chars.clone().take(4).collect();
                    rest.to_ascii_lowercase().starts_with("m/pm")
                        || rest.to_ascii_lowercase().starts_with("/p")
                } =>
            {
                return true;
            }
            _ => {}
        }
    }
    false
}

/// The characters a number or date section may hold unquoted and writes as
/// they are: the signs Excel takes unquoted, the euro, pound and yen signs
/// among them (ruling F 2).
fn plain_literal(c: char) -> bool {
    matches!(
        c,
        '$' | '-'
            | '+'
            | '('
            | ')'
            | ':'
            | '!'
            | '^'
            | '&'
            | '\''
            | '~'
            | '{'
            | '}'
            | '<'
            | '>'
            | '='
            | ' '
            | '\u{20ac}'
            | '\u{a3}'
            | '\u{a5}'
    )
}

/// A token of a number section.
#[derive(Debug, PartialEq)]
enum Token {
    Literal(String),
    Digit(char),
    Point,
    Comma,
}

/// Writes `value` (signed only when the section is the code's only one) by
/// a number section of the classes fixed and percent.
fn render_number(section: &str, value: f64) -> Option<String> {
    let mut tokens = Vec::new();
    let mut percents = 0i32;
    let mut point_seen = false;
    let mut chars = section.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => {
                let mut text = String::new();
                let mut closed = false;
                for d in chars.by_ref() {
                    if d == '"' {
                        closed = true;
                        break;
                    }
                    text.push(d);
                }
                if !closed {
                    return None;
                }
                tokens.push(Token::Literal(text));
            }
            '\\' | '_' => tokens.push(Token::Literal(chars.next()?.to_string())),
            '*' => {
                chars.next()?;
            }
            '0' | '#' | '?' => tokens.push(Token::Digit(c)),
            '.' if !point_seen => {
                point_seen = true;
                tokens.push(Token::Point);
            }
            '.' => tokens.push(Token::Literal(".".into())),
            ',' => tokens.push(Token::Comma),
            '%' => {
                percents += 1;
                tokens.push(Token::Literal("%".into()));
            }
            c if plain_literal(c) => tokens.push(Token::Literal(c.to_string())),
            _ => return None,
        }
    }
    let point = tokens.iter().position(|t| *t == Token::Point);
    let int_end = point.unwrap_or(tokens.len());
    let int_places: Vec<char> = tokens[..int_end]
        .iter()
        .filter_map(|t| match t {
            Token::Digit(c) => Some(*c),
            _ => None,
        })
        .collect();
    let frac_places: Vec<char> = tokens[int_end..]
        .iter()
        .filter_map(|t| match t {
            Token::Digit(c) => Some(*c),
            _ => None,
        })
        .collect();
    let first_int = tokens[..int_end]
        .iter()
        .position(|t| matches!(t, Token::Digit(_)));
    let last_int = tokens[..int_end]
        .iter()
        .rposition(|t| matches!(t, Token::Digit(_)));
    // A comma between two integer places is the thousands separator; a
    // comma after the last integer place scales by a thousand; any other
    // is written.
    let mut grouping = false;
    let mut scale = 0i32;
    let mut comma_role = Vec::new();
    for (i, t) in tokens.iter().enumerate() {
        if *t == Token::Comma {
            let role = match (first_int, last_int) {
                (Some(f), Some(l)) if i > f && i < l => {
                    grouping = true;
                    0
                }
                (Some(_), Some(l)) if i > l && i < int_end => {
                    scale += 1;
                    1
                }
                _ => 2,
            };
            comma_role.push((i, role));
        }
    }
    let negative = value < 0.0;
    let x = value.abs() * 100f64.powi(percents) / 1000f64.powi(scale);
    // The scaled magnitude to 15 significant digits first, as Excel holds
    // it: 0.285 as a percent is 28.499999999999996 in binary and 28.5 to
    // Excel (specs/0064 ruling G 1).
    let x: f64 = format!("{x:.14e}").parse().unwrap_or(x);
    let (int_digits, frac_digits) = round_half_up(x, frac_places.len());
    // The integer part: the digits, then each further place from the right
    // as its placeholder says.
    let digits: Vec<char> = int_digits.trim_start_matches('0').chars().collect();
    let mut int_text: Vec<char> = Vec::new();
    let k = int_places.len();
    for i in 0..k.max(digits.len()) {
        if i < digits.len() {
            int_text.push(digits[digits.len() - 1 - i]);
        } else {
            match int_places[k - 1 - i] {
                '0' => int_text.push('0'),
                '?' => int_text.push(' '),
                _ => {}
            }
        }
    }
    int_text.reverse();
    // Literals between the integer places: the digits are dealt to the
    // places from the right, the first place taking any left over.
    let int_positions: Vec<usize> = tokens[..int_end]
        .iter()
        .enumerate()
        .filter_map(|(i, t)| matches!(t, Token::Digit(_)).then_some(i))
        .collect();
    let split = match (first_int, last_int) {
        (Some(f), Some(l)) => tokens[f..=l].iter().any(|t| matches!(t, Token::Literal(_))),
        _ => false,
    };
    if split && grouping {
        return None;
    }
    let mut dealt: Vec<String> = vec![String::new(); int_positions.len()];
    if split {
        let n = int_positions.len();
        for (q, slot) in dealt.iter_mut().enumerate() {
            let r = n - 1 - q;
            if q == 0 && digits.len() > n {
                slot.extend(&digits[..digits.len() - n]);
            }
            if r < digits.len() {
                slot.push(digits[digits.len() - 1 - r]);
            } else {
                match int_places[q] {
                    '0' => slot.push('0'),
                    '?' => slot.push(' '),
                    _ => {}
                }
            }
        }
    }
    let int_text: String = if grouping {
        group(&int_text)
    } else {
        int_text.into_iter().collect()
    };
    // The fraction: trailing zeros under `#` dropped, under `?` spaces.
    let mut frac: Vec<char> = frac_digits.chars().collect();
    for j in (0..frac.len()).rev() {
        if frac[j] != '0' {
            break;
        }
        match frac_places[j] {
            '#' => {
                frac.pop();
            }
            '?' => frac[j] = ' ',
            _ => break,
        }
    }
    let mut out = String::new();
    let mut frac_written = false;
    for (i, t) in tokens.iter().enumerate() {
        match t {
            Token::Literal(text) => out.push_str(text),
            Token::Digit(_) if split && i < int_end => {
                let q = int_positions.iter().position(|&at| at == i).unwrap_or(0);
                out.push_str(&dealt[q]);
            }
            Token::Digit(_) if Some(i) == first_int => out.push_str(&int_text),
            Token::Digit(_) if i > int_end && !frac_written => {
                frac_written = true;
                out.extend(frac.iter());
            }
            Token::Digit(_) => {}
            Token::Point => out.push('.'),
            Token::Comma => {
                if comma_role.iter().any(|&(at, role)| at == i && role == 2) {
                    out.push(',');
                }
            }
        }
    }
    if first_int.is_none() && !int_text.is_empty() && point.is_some() {
        // A section with no integer place (".00") writes no integer digit
        // but those that do not fit: Excel writes them before the point.
        let at = out.find('.').unwrap_or(0);
        out.insert_str(at, &int_text);
    }
    if negative {
        out.insert(0, '-');
    }
    Some(out)
}

/// Digits with a comma between each group of three, counted from the
/// right; spaces (from `?`) are not grouped apart.
fn group(digits: &[char]) -> String {
    let mut out = Vec::new();
    for (n, c) in digits.iter().rev().enumerate() {
        if n > 0 && n % 3 == 0 && c.is_ascii_digit() {
            out.push(',');
        }
        out.push(*c);
    }
    out.into_iter().rev().collect()
}

/// `x`, finite and not negative, rounded to `decimals` places, a half away
/// from zero, on the shortest decimal text that reads back as `x`: the
/// integer digits (at least one) and exactly `decimals` fraction digits.
pub(crate) fn round_half_up(x: f64, decimals: usize) -> (String, String) {
    // `{:e}` writes the shortest digits that read back: d.ddddde<exp>.
    let text = format!("{x:e}");
    let (mantissa, exp) = text.split_once('e').unwrap_or((&text, "0"));
    let exp: i64 = exp.parse().unwrap_or(0);
    let mut digits: Vec<u8> = mantissa
        .bytes()
        .filter(u8::is_ascii_digit)
        .map(|b| b - b'0')
        .collect();
    if digits.iter().all(|&d| d == 0) {
        return ("0".into(), "0".repeat(decimals));
    }
    // value = 0.d1 d2 ... x 10^(exp + 1); `point` digits are integer digits.
    let mut point = exp + 1;
    let keep = point + decimals as i64;
    if keep < 0 {
        return ("0".into(), "0".repeat(decimals));
    }
    let keep = keep as usize;
    if digits.len() > keep {
        let up = digits[keep] >= 5;
        digits.truncate(keep);
        if up {
            let mut i = keep;
            loop {
                if i == 0 {
                    digits.insert(0, 1);
                    point += 1;
                    break;
                }
                i -= 1;
                if digits[i] == 9 {
                    digits[i] = 0;
                } else {
                    digits[i] += 1;
                    break;
                }
            }
        }
    }
    let all: i64 = point + decimals as i64;
    while (digits.len() as i64) < all {
        digits.push(0);
    }
    let mut int = String::new();
    let mut frac = String::new();
    for (i, d) in digits.iter().enumerate() {
        let i = i as i64;
        if i < point {
            int.push((b'0' + d) as char);
        } else if i >= point.max(0) {
            frac.push((b'0' + d) as char);
        }
    }
    if point < 0 {
        frac = format!("{}{frac}", "0".repeat((-point) as usize));
    }
    frac.truncate(decimals);
    while frac.len() < decimals {
        frac.push('0');
    }
    if int.is_empty() {
        int.push('0');
    }
    (int, frac)
}

/// The text of `value` in General, as Excel writes it in a wide column
/// (`specs/0058-excel-check-and-release-0-2-0.md`, ruling I 3, the rule
/// of its P3a design note): at most 11 characters, a minus sign written
/// first and not counted; rounding a half away from zero on the shortest
/// digits that read back, trailing zeros and a bare point dropped.
///
/// 1. Zero, or a value not finite: `0`.
/// 2. At least 1: with `n` the digits of its integer part, truncated, not
///    rounded, scientific form when `n` is over 11; else rounded to
///    `10 - n` decimals (none from 10 digits on), and when rounding
///    carries the integer part to a text over 11 characters, again with
///    one decimal fewer, down to none; scientific form when the integer
///    part alone is then over 11 digits.
/// 3. From 1E-4 to below 1: rounded to 9 decimals.
/// 4. Below 1E-4: the shortest decimal text that reads back (`0.0000123`)
///    when it has at most 11 characters, else scientific form.
/// 5. Scientific form: `d.ddddE+XX`, its mantissa rounded to the places
///    that fit.
///
/// Excel showed `9.876543211`, `0.0000123` and `0.00004567` (ruling H 4);
/// rule 4's cut at 11 characters is inferred.
pub(crate) fn general(value: f64) -> String {
    if value == 0.0 || !value.is_finite() {
        return "0".into();
    }
    let sign = if value < 0.0 { "-" } else { "" };
    let a = value.abs();
    let room = 11;
    let exp = exponent(a);
    if a >= 1.0 {
        // Rule 2: the integer part's digits as written, before rounding.
        let n = usize::try_from(exp + 1).unwrap_or(usize::MAX);
        if n <= room {
            let mut decimals = room.saturating_sub(n + 1);
            loop {
                let (int, frac) = round_half_up(a, decimals);
                if int.len() > room {
                    break;
                }
                let frac = frac.trim_end_matches('0');
                let len = int.len() + if frac.is_empty() { 0 } else { frac.len() + 1 };
                if len <= room {
                    return decimal(sign, &int, frac);
                }
                if decimals == 0 {
                    break;
                }
                decimals -= 1;
            }
        }
    } else if a >= 1e-4 {
        // Rule 3.
        let (int, frac) = round_half_up(a, room - 2);
        return decimal(sign, &int, frac.trim_end_matches('0'));
    } else {
        // Rule 4: `0.`, the zeros after the point, the shortest digits.
        let digits = shortest_digits(a);
        let zeros = usize::try_from(-exp - 1).unwrap_or(usize::MAX);
        if zeros.saturating_add(2).saturating_add(digits.len()) <= room {
            return format!("{sign}0.{}{digits}", "0".repeat(zeros));
        }
    }
    scientific(sign, a, room)
}

/// `int` and `frac` as General writes them: the point only before a
/// fraction.
fn decimal(sign: &str, int: &str, frac: &str) -> String {
    if frac.is_empty() {
        format!("{sign}{int}")
    } else {
        format!("{sign}{int}.{frac}")
    }
}

/// The power of ten of `a`'s first significant digit, as its shortest text
/// that reads back writes it.
fn exponent(a: f64) -> i64 {
    format!("{a:e}")
        .split_once('e')
        .map_or(0, |(_, e)| e.parse().unwrap_or(0))
}

/// `a`'s shortest digits that read back, without the point or trailing
/// zeros.
fn shortest_digits(a: f64) -> String {
    let text = format!("{a:e}");
    let mantissa = text.split_once('e').map_or(text.as_str(), |(m, _)| m);
    let digits: String = mantissa.chars().filter(char::is_ascii_digit).collect();
    let digits = digits.trim_end_matches('0');
    if digits.is_empty() {
        "0".into()
    } else {
        digits.into()
    }
}

/// `a` in General's scientific form within `room` characters after the
/// sign.
fn scientific(sign: &str, a: f64, room: usize) -> String {
    let text = format!("{a:e}");
    let exp: i64 = text
        .split_once('e')
        .map_or(0, |(_, e)| e.parse().unwrap_or(0));
    let mut exp = exp;
    let exp_text = |e: i64| format!("E{}{:02}", if e < 0 { '-' } else { '+' }, e.abs());
    let decimals = room.saturating_sub(exp_text(exp).len() + 2);
    let mantissa: f64 = text
        .split_once('e')
        .map_or(a, |(m, _)| m.parse().unwrap_or(a));
    let (mut int, mut frac) = round_half_up(mantissa, decimals);
    if int == "10" {
        exp += 1;
        int = "1".into();
        frac = "0".repeat(decimals);
    }
    let frac = frac.trim_end_matches('0');
    if frac.is_empty() {
        format!("{sign}{int}{}", exp_text(exp))
    } else {
        format!("{sign}{int}.{frac}{}", exp_text(exp))
    }
}

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

const DAYS: [&str; 7] = [
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
];

/// The day of the week, 0 for Sunday, of a civil date (Sakamoto's method).
fn weekday(year: i32, month: u32, day: u32) -> usize {
    const T: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let y = if month < 3 { year - 1 } else { year };
    let w = (y + y / 4 - y / 100 + y / 400 + T[(month - 1) as usize] + day as i32).rem_euclid(7);
    w as usize
}

/// A token of a date section.
#[derive(Debug, Clone, PartialEq)]
enum DatePart {
    Literal(String),
    /// A letter run, lower case, with its length: y, m, d, h, s; or an
    /// elapsed field, upper case: H, M, S.
    Field(char, usize),
    /// `.0` to `.000` after seconds.
    Fraction(usize),
    /// AM/PM or A/P, as written.
    Meridiem(String),
}

/// Writes `value` by a date section; `None` for a section the reader
/// cannot follow. A serial `dates` refuses shows as General (point 5).
fn render_date(section: &str, value: f64, epoch: Epoch) -> Option<String> {
    let parts = date_parts(section)?;
    let places = parts
        .iter()
        .find_map(|p| match p {
            DatePart::Fraction(n) => Some(*n),
            _ => None,
        })
        .unwrap_or(0);
    let twelve = parts.iter().any(|p| matches!(p, DatePart::Meridiem(_)));
    // Rounded to the shown precision of the seconds, as Excel rounds.
    let unit = 86_400.0 * 10f64.powi(places as i32);
    let serial = (value * unit).round() / unit;
    // A section with no date field writes the time alone, from the serial
    // itself: a time below serial 1 has no date in the 1900 system, and an
    // elapsed time runs past the dates' range.
    let time_only = parts.iter().enumerate().all(|(i, p)| match p {
        DatePart::Field('y' | 'd', _) => false,
        DatePart::Field('m', _) => is_minute(&parts, i),
        _ => true,
    });
    if time_only {
        if serial < 0.0 {
            return Some(general(value));
        }
        return Some(render_time(&parts, serial, places, twelve));
    }
    let Some(dt) = DateTime::from_serial(epoch, serial) else {
        return Some(general(value));
    };
    let total_seconds = (serial * 86_400.0 * 10f64.powi(places as i32)).round();
    let mut out = String::new();
    for (i, part) in parts.iter().enumerate() {
        match part {
            DatePart::Literal(text) => out.push_str(text),
            DatePart::Field('y', n) => {
                if *n <= 2 {
                    out.push_str(&format!("{:02}", dt.year.rem_euclid(100)));
                } else {
                    out.push_str(&format!("{:04}", dt.year));
                }
            }
            DatePart::Field('m', n) if is_minute(&parts, i) => {
                push_two(&mut out, dt.minute, *n);
            }
            DatePart::Field('m', n) => match n {
                1 => out.push_str(&dt.month.to_string()),
                2 => out.push_str(&format!("{:02}", dt.month)),
                3 => out.push_str(&MONTHS[(dt.month - 1) as usize][..3]),
                5 => out.push_str(&MONTHS[(dt.month - 1) as usize][..1]),
                _ => out.push_str(MONTHS[(dt.month - 1) as usize]),
            },
            DatePart::Field('d', n) => match n {
                1 => out.push_str(&dt.day.to_string()),
                2 => out.push_str(&format!("{:02}", dt.day)),
                3 => out.push_str(&DAYS[weekday(dt.year, dt.month, dt.day)][..3]),
                _ => out.push_str(DAYS[weekday(dt.year, dt.month, dt.day)]),
            },
            DatePart::Field('h', n) => {
                let hour = if twelve {
                    twelve_hour(dt.hour)
                } else {
                    dt.hour
                };
                push_two(&mut out, hour, *n);
            }
            DatePart::Field('s', n) => push_two(&mut out, dt.second, *n),
            DatePart::Field('H', n) => {
                let hours = (total_seconds / (3600.0 * 10f64.powi(places as i32))).floor();
                out.push_str(&format!("{:0width$}", hours as u64, width = *n));
            }
            DatePart::Field('M', n) => {
                let minutes = (total_seconds / (60.0 * 10f64.powi(places as i32))).floor();
                out.push_str(&format!("{:0width$}", minutes as u64, width = *n));
            }
            DatePart::Field('S', n) => {
                let seconds = (total_seconds / 10f64.powi(places as i32)).floor();
                out.push_str(&format!("{:0width$}", seconds as u64, width = *n));
            }
            DatePart::Fraction(n) => {
                let tenths = (dt.millisecond / 10u32.pow(3 - *n as u32)).to_string();
                out.push('.');
                out.push_str(&format!("{tenths:0>width$}", width = *n));
            }
            DatePart::Meridiem(text) => out.push_str(&meridiem(text, dt.hour >= 12)),
            DatePart::Field(..) => return None,
        }
    }
    Some(out)
}

/// A section of time fields alone, written from a serial not negative.
fn render_time(parts: &[DatePart], serial: f64, places: usize, twelve: bool) -> String {
    let scale = 10f64.powi(places as i32);
    let total = (serial * 86_400.0 * scale).round();
    let mut out = String::new();
    for (i, part) in parts.iter().enumerate() {
        match part {
            DatePart::Literal(text) => out.push_str(text),
            DatePart::Field('H', n) => {
                out.push_str(&format!(
                    "{:0width$}",
                    (total / (3600.0 * scale)).floor() as u64,
                    width = *n
                ));
            }
            DatePart::Field('M', n) => {
                out.push_str(&format!(
                    "{:0width$}",
                    (total / (60.0 * scale)).floor() as u64,
                    width = *n
                ));
            }
            DatePart::Field('S', n) => {
                out.push_str(&format!(
                    "{:0width$}",
                    (total / scale).floor() as u64,
                    width = *n
                ));
            }
            DatePart::Field('m', n) if is_minute(parts, i) => {
                push_two(
                    &mut out,
                    ((total / (60.0 * scale)).floor() as u64 % 60) as u32,
                    *n,
                );
            }
            DatePart::Field('s', n) => {
                push_two(&mut out, ((total / scale).floor() as u64 % 60) as u32, *n);
            }
            DatePart::Field('h', n) => {
                let hour = ((total / (3600.0 * scale)).floor() as u64 % 24) as u32;
                push_two(&mut out, if twelve { twelve_hour(hour) } else { hour }, *n);
            }
            DatePart::Fraction(n) => {
                let frac = (total as u64 % scale as u64).to_string();
                out.push('.');
                out.push_str(&format!("{frac:0>width$}", width = *n));
            }
            DatePart::Meridiem(text) => {
                let hour = (total / (3600.0 * scale)).floor() as u64 % 24;
                out.push_str(&meridiem(text, hour >= 12));
            }
            // A date field: excluded by the caller.
            DatePart::Field(..) => {}
        }
    }
    out
}

/// An hour of 0 to 23 on a twelve-hour clock.
fn twelve_hour(hour: u32) -> u32 {
    match hour % 12 {
        0 => 12,
        h => h,
    }
}

/// `AM/PM` or `A/P` as written for the hour, in the written case.
fn meridiem(text: &str, pm: bool) -> String {
    let written = match (text.len() > 3, pm) {
        (true, true) => "PM",
        (true, false) => "AM",
        (false, true) => "P",
        (false, false) => "A",
    };
    if text.starts_with(|c: char| c.is_ascii_lowercase()) {
        written.to_ascii_lowercase()
    } else {
        written.into()
    }
}

/// Writes `v` with at least `n` digits (1 or 2).
fn push_two(out: &mut String, v: u32, n: usize) {
    if n >= 2 {
        out.push_str(&format!("{v:02}"));
    } else {
        out.push_str(&v.to_string());
    }
}

/// Whether the `m` field at `at` is minutes: it follows an hour field or is
/// followed by a seconds field, literals between them aside.
fn is_minute(parts: &[DatePart], at: usize) -> bool {
    let before = parts[..at]
        .iter()
        .rev()
        .find(|p| !matches!(p, DatePart::Literal(_)));
    let after = parts[at + 1..]
        .iter()
        .find(|p| !matches!(p, DatePart::Literal(_)));
    matches!(before, Some(DatePart::Field('h' | 'H', _)))
        || matches!(after, Some(DatePart::Field('s' | 'S', _)))
}

/// Reads a date section into its parts; `None` for a letter or placeholder
/// the reader does not know.
fn date_parts(section: &str) -> Option<Vec<DatePart>> {
    let chars: Vec<char> = section.chars().collect();
    let mut parts = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        match c {
            '"' => {
                let mut text = String::new();
                i += 1;
                while i < chars.len() && chars[i] != '"' {
                    text.push(chars[i]);
                    i += 1;
                }
                if i >= chars.len() {
                    return None;
                }
                parts.push(DatePart::Literal(text));
                i += 1;
            }
            '\\' | '_' => {
                parts.push(DatePart::Literal(chars.get(i + 1)?.to_string()));
                i += 2;
            }
            '*' => {
                chars.get(i + 1)?;
                i += 2;
            }
            ELAPSED => {
                // An elapsed field, recorded as the upper-case letter.
                let letter = *chars.get(i + 1)?;
                let run = chars[i + 1..].iter().take_while(|&&d| d == letter).count();
                parts.push(DatePart::Field(letter.to_ascii_uppercase(), run));
                i += 1 + run;
            }
            _ if c.is_ascii_alphabetic() => {
                let rest: String = chars[i..].iter().collect::<String>().to_ascii_lowercase();
                if rest.starts_with("am/pm") {
                    parts.push(DatePart::Meridiem(chars[i..i + 5].iter().collect()));
                    i += 5;
                    continue;
                }
                if rest.starts_with("a/p") {
                    parts.push(DatePart::Meridiem(chars[i..i + 3].iter().collect()));
                    i += 3;
                    continue;
                }
                let lower = c.to_ascii_lowercase();
                if !matches!(lower, 'y' | 'm' | 'd' | 'h' | 's') {
                    return None;
                }
                let run = chars[i..]
                    .iter()
                    .take_while(|d| d.to_ascii_lowercase() == lower)
                    .count();
                parts.push(DatePart::Field(lower, run));
                i += run;
            }
            '.' if chars.get(i + 1) == Some(&'0') => {
                let run = chars[i + 1..].iter().take_while(|&&d| d == '0').count();
                if run > 3 {
                    return None;
                }
                parts.push(DatePart::Fraction(run));
                i += 1 + run;
            }
            '/' | '-' | '.' | ',' => {
                parts.push(DatePart::Literal(c.to_string()));
                i += 1;
            }
            c if plain_literal(c) => {
                parts.push(DatePart::Literal(c.to_string()));
                i += 1;
            }
            _ => return None,
        }
    }
    Some(parts)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn builtin(id: u32, value: f64) -> Shown {
        shown(value, &NumberFormat::BuiltIn(id), Epoch::Y1900)
    }

    fn code(code: &str, value: f64) -> Shown {
        shown(value, &NumberFormat::Code(code.into()), Epoch::Y1900)
    }

    fn text(s: &str) -> Shown {
        Shown::Text(s.into())
    }

    #[test]
    fn general_writes_at_most_eleven_characters_and_the_shortest_text() {
        for (value, expected) in [
            (0.0, "0"),
            (2.5, "2.5"),
            (100.0, "100"),
            (-7.0, "-7"),
            (1.0 / 3.0, "0.333333333"),
            (-1.0 / 3.0, "-0.333333333"),
            (1_234_567.891_234, "1234567.891"),
            (12_345_678_901.0, "12345678901"),
            (123_456_789_012.0, "1.23457E+11"),
            (99_999_999_999.6, "1E+11"),
            (0.0001, "0.0001"),
            (0.000_123_456_789, "0.000123457"),
            // Rule 4: decimal when the shortest text fits (`specs/0058`
            // ruling I 3).
            (0.00001, "0.00001"),
            (0.000_012_345_678_9, "1.23457E-05"),
            (1e100, "1E+100"),
            (-2.5e-20, "-2.5E-20"),
        ] {
            assert_eq!(general(value), expected, "{value}");
        }
    }

    #[test]
    fn general_gives_what_excel_showed_in_the_first_check() {
        // `specs/0058` ruling H 4: Excel's fit of the three values.
        for (value, expected) in [
            (9.876_543_210_987_654, "9.876543211"),
            (0.000_012_3, "0.0000123"),
            (0.000_045_67, "0.00004567"),
        ] {
            assert_eq!(general(value), expected, "{value}");
        }
    }

    #[test]
    fn general_gives_the_predictions_for_the_second_checks_probes() {
        // `specs/0058` ruling I 3 and 4: predictions, inferred; a value
        // Excel shows otherwise is a finding.
        for (value, expected) in [
            (-9.876_543_210_987_654, "-9.876543211"),
            (123_456_789_012.0, "1.23457E+11"),
            (99_999_999_999.0, "99999999999"),
            (5e-10, "5E-10"),
            (1e-9, "0.000000001"),
            (0.000_012_345_678, "1.23457E-05"),
            (9.999_999_999_99, "10"),
            (0.123_456_789_01, "0.123456789"),
        ] {
            assert_eq!(general(value), expected, "{value}");
        }
    }

    #[test]
    fn general_counts_the_integer_digits_before_rounding() {
        // Rule 2: 9.9... has one integer digit, so nine decimals; a carry
        // that lengthens the text takes one decimal fewer.
        for (value, expected) in [
            (9.5, "9.5"),
            (99.999_999_999_9, "100"),
            (999_999_999.95, "1000000000"),
            (1_234_567_890.6, "1234567891"),
            (9_999_999_999.5, "10000000000"),
        ] {
            assert_eq!(general(value), expected, "{value}");
        }
    }

    #[test]
    fn the_rounding_is_on_the_shortest_decimal_and_a_half_goes_up() {
        assert_eq!(round_half_up(2.5, 0), ("3".into(), String::new()));
        assert_eq!(round_half_up(1.005, 2), ("1".into(), "01".into()));
        assert_eq!(round_half_up(9.99, 1), ("10".into(), "0".into()));
        assert_eq!(round_half_up(0.005, 2), ("0".into(), "01".into()));
        assert_eq!(round_half_up(0.004, 2), ("0".into(), "00".into()));
        assert_eq!(round_half_up(0.0123, 3), ("0".into(), "012".into()));
        assert_eq!(round_half_up(0.0, 2), ("0".into(), "00".into()));
    }

    #[test]
    fn the_rendered_number_built_ins() {
        assert_eq!(builtin(0, 2.5), text("2.5"));
        assert_eq!(builtin(49, 2.5), text("2.5"));
        assert_eq!(builtin(1, 2.5), text("3"));
        assert_eq!(builtin(2, 1.005), text("1.01"));
        assert_eq!(builtin(3, 1_234_567.0), text("1,234,567"));
        assert_eq!(builtin(4, -1234.5), text("-1,234.50"));
        assert_eq!(builtin(9, 0.125), text("13%"));
        assert_eq!(builtin(10, 0.5), text("50.00%"));
        assert_eq!(builtin(37, 1234.0), text("1,234 "));
        assert_eq!(builtin(37, -1234.0), text("(1,234)"));
        assert_eq!(builtin(38, -1234.0), text("(1,234)"));
        assert_eq!(builtin(39, -5.0), text("(5.00)"));
        assert_eq!(builtin(40, 0.0), text("0.00"));
    }

    #[test]
    fn the_rendered_date_and_time_built_ins() {
        // Serial 45000 is 2023-03-15, a Wednesday.
        assert_eq!(builtin(14, 45000.0), text("3/15/2023"));
        assert_eq!(builtin(15, 45000.0), text("15-Mar-23"));
        assert_eq!(builtin(16, 45000.0), text("15-Mar"));
        assert_eq!(builtin(17, 45000.0), text("Mar-23"));
        assert_eq!(builtin(18, 0.75), text("6:00 PM"));
        assert_eq!(builtin(19, 0.5), text("12:00:00 PM"));
        assert_eq!(builtin(20, 0.25), text("6:00"));
        assert_eq!(builtin(21, 0.25), text("6:00:00"));
        assert_eq!(builtin(22, 45000.5), text("3/15/2023 12:00"));
        assert_eq!(builtin(45, 60.0 / 86400.0), text("01:00"));
        assert_eq!(builtin(46, 1.5), text("36:00:00"));
        assert_eq!(builtin(47, 1.5 / 86400.0), text("00:01.5"));
    }

    #[test]
    fn a_serial_the_dates_refuse_shows_as_general() {
        assert_eq!(builtin(14, -1.0), text("-1"));
        assert_eq!(builtin(14, 60.0), text("60"));
        assert_eq!(builtin(14, 3e6), text("3000000"));
    }

    #[test]
    fn the_1904_system_moves_the_dates() {
        let format = NumberFormat::Code("yyyy-mm-dd".into());
        assert_eq!(shown(0.0, &format, Epoch::Y1904), text("1904-01-01"));
        assert_eq!(shown(1.0, &format, Epoch::Y1900), text("1900-01-01"));
    }

    #[test]
    fn the_custom_codes_the_reader_follows() {
        assert_eq!(code("#,##0.00\" kg\"", 3.5), text("3.50 kg"));
        assert_eq!(code("[$\u{20ac}-407]#,##0.00", 3.0), text("\u{20ac}3.00"));
        assert_eq!(code("[Blue]0.00;[Red]-0.00", -2.5), text("-2.50"));
        assert_eq!(code("0.0%", 0.5), text("50.0%"));
        assert_eq!(code("000-0000", 5_551_234.0), text("555-1234"));
        assert_eq!(code("_(#,##0_)", 1000.0), text("(1,000)"));
        assert_eq!(code("* #,##0", 1000.0), text("1,000"));
        assert_eq!(code("\\$0", 4.0), text("$4"));
        assert_eq!(code("0;(0);\"zero\"", 0.0), text("zero"));
        assert_eq!(code("#,##0,", 1_234_567.0), text("1,235"));
        assert_eq!(code(".00", 0.5), text(".50"));
        assert_eq!(code("General", -1.5), text("-1.5"));
        assert_eq!(
            code("yyyy-mm-dd hh:mm:ss", 45000.75),
            text("2023-03-15 18:00:00")
        );
        assert_eq!(code("dddd, mmmm d", 45000.0), text("Wednesday, March 15"));
        assert_eq!(code("[$-409]mmmmm", 45000.0), text("M"));
        assert_eq!(code("h:mm a/p", 0.75), text("6:00 p"));
        assert_eq!(code("[Color10]d-mmm-yyyy", 45000.0), text("15-Mar-2023"));
        // Ruling F 2: a sign Excel takes unquoted renders.
        assert_eq!(code("$#,##0", 1234.0), text("$1,234"));
        assert_eq!(code("$#,##0.00;($#,##0.00)", -5.0), text("($5.00)"));
        assert_eq!(code("\u{20ac}#,##0", 7.0), text("\u{20ac}7"));
        assert_eq!(code("\u{a3}0.00", 7.0), text("\u{a3}7.00"));
        assert_eq!(code("\u{a5}#,##0", 1000.0), text("\u{a5}1,000"));
        assert_eq!(code("0.0%;($0.0%)", -0.5), text("($50.0%)"));
    }

    #[test]
    fn a_scaled_number_is_rounded_to_15_digits_before_its_places() {
        // specs/0064 ruling G 1: each product is below the half in binary.
        assert_eq!(code("0%", 0.285), text("29%"));
        assert_eq!(code("0%", 0.575), text("58%"));
        assert_eq!(code("0%", 1.005), text("101%"));
        assert_eq!(code("0.0%", 0.0285), text("2.9%"));
        assert_eq!(code("#,##0,", 28_500.0), text("29"));
    }

    #[test]
    fn everything_else_is_estimated_as_the_wider_of_general_and_the_first_section() {
        let est = |general: &str, digits| Shown::Estimated {
            general: general.into(),
            digits,
        };
        assert_eq!(builtin(11, 12345.0), est("12345", 8));
        assert_eq!(builtin(5, 12.0), est("12", 8));
        assert_eq!(builtin(27, 45000.0), est("45000", 0));
        assert_eq!(builtin(58, 45000.0), est("45000", 0));
        assert_eq!(code("# ?/?", 0.5), est("0.5", 5));
        assert_eq!(code("0.00E+00", 0.5), est("0.5", 8));
        assert_eq!(code("@", 7.0), est("7", 1));
        assert_eq!(code("\"n=\"General", 7.0), est("7", 11));
        assert_eq!(code("[>100]0;0.00", 7.0), est("7", 7));
        assert_eq!(code("[h]:mm", 1.5), est("1.5", 6));
        assert_eq!(code("0.00 \u{fffd}", 7.0), est("7", 6));
    }

    #[test]
    fn the_classes_of_the_survey_rule() {
        for (code, expected) in [
            ("General", "general"),
            ("\"n=\"General", "general_mixed"),
            ("0.00", "fixed"),
            ("#,##0;(#,##0)", "fixed"),
            ("#,##0\" kg\"", "fixed"),
            ("0%", "percent"),
            ("yyyy-mm-dd", "datetime"),
            ("[h]:mm", "datetime"),
            ("0.00E+00", "scientific"),
            ("# ?/?", "fraction"),
            ("@", "text"),
            ("$#,##0", "fixed"),
            ("\u{20ac}#,##0.00", "fixed"),
            ("\u{a3}0;(\u{a3}0)", "fixed"),
            ("\u{a5}#,##0", "fixed"),
            ("#,##0 x", "other"),
            ("[Red]General", "general_mixed"),
        ] {
            assert_eq!(class(code), expected, "{code}");
        }
    }
}
