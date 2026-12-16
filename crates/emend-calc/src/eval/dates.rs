//! The ten date functions (`specs/0064-calc-functions-second-set.md`,
//! "Dates (P1)", and planning's ruling A): `DATE`, `DAY`, `MONTH`, `YEAR`,
//! `WEEKDAY`, `EDATE`, `EOMONTH`, `NETWORKDAYS`, `TODAY` and `DATEVALUE`;
//! and the one reader of a text as a date, [`text_to_date`].
//!
//! A date is a serial number in the workbook's date system, which the
//! caller gives ([`Cells::date_system`], the 1900 system by default). The
//! conversion between a civil date and a serial is emend's `dates`
//! feature ([`emend::dates`]). The 1900 system keeps Excel's day 60,
//! 29 February 1900, and its serial 0, which Excel shows as 0 January
//! 1900; the 1904 system's serial 0 is 1 January 1904. The last serial
//! is 9999-12-31's: 2958465 in the 1900 system, 2957003 in the 1904
//! system.
//!
//! # Arguments
//!
//! A serial or a number argument is one value (an area gives one cell by
//! implicit intersection) read as arithmetic reads it
//! (`super::number`, `specs/0064` ruling F 7): a text that reads as no
//! number is read by [`text_to_date`], so a date text is its serial and a
//! text Excel may read as a date that the reader does not read is refused
//! as [`Class::DateTextNotRead`]. Its error is the result, the first
//! argument's first. A serial is taken to the millisecond, then its whole
//! day.
//!
//! # The functions
//!
//! - `DATE(year, month, day)`: a year from 0 to 1899 is added to 1900;
//!   one below 0 or from 10000 is `#NUM!`. Months outside 1 to 12 move
//!   the year, and the day is counted from the month's first day, so a day
//!   0 or below, or past the month's end, moves the date. A result outside
//!   the system's serials (below 0, past the last) is `#NUM!`.
//! - `DAY`, `MONTH`, `YEAR(serial)`: the date's part. A serial below 0 or
//!   past the last is `#NUM!`. In the 1900 system serial 0 is day 0 of
//!   month 1 of 1900 and serial 60 is 29 February 1900.
//! - `WEEKDAY(serial, type)`: type 1 (the default) Sunday 1 to Saturday 7;
//!   type 2 Monday 1 to Sunday 7; type 3 Monday 0 to Sunday 6; types 11 to
//!   17 count from 1 starting Monday (11) to Sunday (17). Any other type
//!   is `#NUM!`. The day of the week follows the serial, as Excel's does:
//!   in the 1900 system serial 1 is a Sunday, so the days before 1 March
//!   1900 are one day off the calendar.
//! - `EDATE(start, months)`: the same day `months` months on, the last
//!   day of the month when the month is shorter. `EOMONTH(start, months)`:
//!   the last day of the month `months` months on. In the 1900 system both
//!   take February 1900 as 28 days long and serial 0 as day 0 of January
//!   1900, as Excel gave `EDATE(DATE(1900,1,31),1)` and
//!   `EOMONTH(DATE(1900,1,15),1)` as 59 and `EOMONTH(0,0)` as 31
//!   (`specs/0066` ruling J 7, round 2's F19t021, F20t009, R45a, F20t010).
//!   A start of serial 60, and `EDATE(0,0)`, are unread.
//! - `NETWORKDAYS(start, end, holidays)`: the days Monday to Friday from
//!   `start` to `end`, both counted, less the holidays among them, each
//!   date once; negative when `end` is before `start`. The holidays are an
//!   area, or one value.
//! - A boolean given to `EDATE`, `EOMONTH` or `NETWORKDAYS` (written, or
//!   from a cell; any argument, a holiday given as one value included) is
//!   `#VALUE!`, as Excel gave it (ruling J 7, round 2's F19t017 to
//!   F19t020, F20t011 to F20t015, F21t004 to F21t007, F21t030). The other
//!   date functions read a boolean as a number, unread.
//! - `TODAY()`: the date the caller gives ([`Cells::today`]); with none
//!   the formula is refused as [`Class::TodayNotGiven`] (decision 2).
//! - `DATEVALUE(text)`: the serial of a date text, by [`text_to_date`]. A
//!   value that is not a text is `#VALUE!`; a text the reader does not read
//!   but Excel may read as a date is refused as [`Class::DateTextNotRead`]
//!   (decision 3, planning's ruling C).
//!
//! # Choices where Excel's behaviour was not certain
//!
//! Each is a rule chosen here, marked `[C]` in the P1 record for part 6's
//! Excel check.
//!
//! 1. Arguments that are not whole are truncated toward 0, a negative
//!    day included, but `DATE`'s month is taken down to the whole number
//!    below it: Excel gave `DATE(2020,-0.5,1)` as 1 November 2019, month
//!    -1 (ruling J 7, round 2's R43a). A negative fraction for `DATE`'s
//!    year or day is unread.
//! 2. In the 1904 system a year from 0 to 1899 is added to 1900, as in the
//!    1900 system, and a date before 1 January 1904 is `#NUM!`.
//! 3. (Withdrawn: February 1900 in `EDATE` and `EOMONTH`, ruling J 7.)
//! 4. (Withdrawn: serial 0 in `EDATE` and `EOMONTH`, ruling J 7.)
//! 5. (Withdrawn: a boolean in `EDATE`, `EOMONTH` and `NETWORKDAYS`,
//!    ruling J 7.)
//! 6. A holiday that is a text or a boolean in an area is `#VALUE!`; an
//!    empty cell is skipped; a holiday below 0 or past the last serial is
//!    `#NUM!`; a holiday given as one value is read as arithmetic reads
//!    it.
//! 7. `DATEVALUE` reads 29 February 1900 in the 1900 system as 60.
//! 8. [`text_to_date`] (planning's ruling C): a text outside the forms it
//!    reads is refused when it may be a date or a time to Excel, by the
//!    test written there, and is `#VALUE!` otherwise; a text in a form it
//!    reads that names no day is `#VALUE!`. A word there is a run of ASCII
//!    letters, so `5PM` holds the word `pm`. The forms are listed on
//!    [`text_to_date`]; a day and a month name with no year, in either
//!    order (planning's ruling F), take the year of the date the caller
//!    gives as today ([`Cells::today`]), and with none are refused as
//!    [`Class::TodayNotGiven`]. In those two forms a day that is not one of
//!    the month's in that year is refused as [`Class::DateTextNotRead`],
//!    not `#VALUE!`. The year that is today's, the forms with no space and
//!    with `-`, and the refusal of a day not in the month are `[C]`.

use emend::dates::{DateTime, Epoch};

use super::functions::Function;
use super::{Cells, Class, Item, Refusal, each, number, refuse, scalar};
use crate::value::{ErrorValue, Value};

/// Milliseconds in a day.
const DAY_MS: f64 = 86_400_000.0;

/// Days in 400 years of the Gregorian calendar.
const CYCLE: i64 = 146_097;

/// The last serial of a system: 9999-12-31's.
fn last(epoch: Epoch) -> i64 {
    match epoch {
        Epoch::Y1900 => 2_958_465,
        Epoch::Y1904 => 2_957_003,
    }
}

/// The year of a system's first day.
fn first_year(epoch: Epoch) -> i64 {
    match epoch {
        Epoch::Y1900 => 1900,
        Epoch::Y1904 => 1904,
    }
}

/// The serial of the first day of `month` (1 to 12) of `year`, before the
/// system's first day too (counted back by whole 400-year cycles);
/// `None` past 9999 or far before.
fn first_of_month(year: i64, month: u32, epoch: Epoch) -> Option<i64> {
    if !(-1_000_000..=9999).contains(&year) {
        return None;
    }
    let cycles = if year < first_year(epoch) {
        (first_year(epoch) - year + 399) / 400
    } else {
        0
    };
    let shifted = year + 400 * cycles;
    let serial = DateTime {
        year: i32::try_from(shifted).ok()?,
        month,
        day: 1,
        hour: 0,
        minute: 0,
        second: 0,
        millisecond: 0,
    }
    .serial(epoch)?;
    // A whole day, below 2^22.
    let serial = serial as i64;
    // The 1900 system counts its day 60 in every serial from 1 March 1900;
    // a date moved back before it loses that day.
    let phantom = i64::from(epoch == Epoch::Y1900 && cycles > 0 && (shifted, month) >= (1900, 3));
    Some(serial - CYCLE * cycles - phantom)
}

/// The year and month (1 to 12) `months` months after `month` of `year`.
fn add_months(year: i64, month: i64, months: i64) -> (i64, u32) {
    let index = year * 12 + (month - 1) + months;
    // rem_euclid by 12 is 0 to 11.
    (index.div_euclid(12), index.rem_euclid(12) as u32 + 1)
}

/// The serial of a day counted from the first of `month` of `year`
/// (`day` 1 is the first), if it is one of the system's.
fn serial_of(year: i64, month: u32, day: f64, epoch: Epoch) -> Option<i64> {
    let base = first_of_month(year, month, epoch)?;
    let serial = base as f64 + day - 1.0;
    (serial >= 0.0 && serial <= last(epoch) as f64).then_some(serial as i64)
}

/// The whole day of a serial, taken to the millisecond; `None` below 0 or
/// past the last.
fn whole_day(serial: f64, epoch: Epoch) -> Option<i64> {
    let ms = (serial * DAY_MS).round();
    if !(0.0..(last(epoch) + 1) as f64 * DAY_MS).contains(&ms) {
        return None;
    }
    Some((ms / DAY_MS).floor() as i64)
}

/// The year, month and day of a whole day, as Excel names them: in the
/// 1900 system day 0 is (1900, 1, 0) and day 60 is (1900, 2, 29).
fn civil(day: i64, epoch: Epoch) -> Option<(i64, u32, u32)> {
    match (epoch, day) {
        (Epoch::Y1900, 0) => Some((1900, 1, 0)),
        (Epoch::Y1900, 60) => Some((1900, 2, 29)),
        _ => DateTime::from_serial(epoch, day as f64).map(|d| (i64::from(d.year), d.month, d.day)),
    }
}

/// The days in `month` of `year`, from the serials, so February 1900 has
/// 29 in the 1900 system.
fn month_days(year: i64, month: u32, epoch: Epoch) -> Option<i64> {
    if month == 12 {
        // The next first day may be past 9999.
        return Some(31);
    }
    let (next_year, next_month) = add_months(year, i64::from(month), 1);
    Some(first_of_month(next_year, next_month, epoch)? - first_of_month(year, month, epoch)?)
}

/// The day of the week of a whole day, 0 for Sunday to 6 for Saturday, as
/// Excel's serials give it.
fn day_of_week(day: i64, epoch: Epoch) -> i64 {
    let in_1900 = match epoch {
        Epoch::Y1900 => day,
        Epoch::Y1904 => day + 1462,
    };
    (in_1900 + 6).rem_euclid(7)
}

/// What a text read as a date gives ([`text_to_date`]).
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum DateText {
    /// The date's serial, a whole day.
    Serial(f64),
    /// A text outside the forms read that Excel may read as a date or a
    /// time: refused, [`Class::DateTextNotRead`].
    NotRead,
    /// Not a date: `#VALUE!`. A text in a form read that names no day of
    /// the system's, or a text that cannot be a date.
    NotADate,
    /// A day and a month name with no year, and no today given: refused,
    /// [`Class::TodayNotGiven`] (planning's ruling F 2).
    TodayNotGiven,
}

/// The English months, full names.
const MONTHS: [&str; 12] = [
    "january",
    "february",
    "march",
    "april",
    "may",
    "june",
    "july",
    "august",
    "september",
    "october",
    "november",
    "december",
];

/// A month's English name, full or its first three letters, case ignored.
fn month_name(word: &str) -> Option<u32> {
    let lower = word.to_ascii_lowercase();
    MONTHS
        .iter()
        .position(|m| *m == lower || (lower.len() == 3 && m.starts_with(&lower)))
        .and_then(|i| u32::try_from(i + 1).ok())
}

/// Whether a word is ASCII digits alone.
fn digits(word: &str) -> bool {
    !word.is_empty() && word.bytes().all(|b| b.is_ascii_digit())
}

/// A text read as a date in `epoch` (`specs/0064` decision 3 A and
/// planning's rulings A 5 and C). Spaces around the text are ignored. The
/// forms read:
///
/// - year, month and day in digits, the year of four, the month and the
///   day of one or two, separated by `-` or by `/` (the same twice):
///   `2020-01-15`, `2020/1/5`;
/// - day, month name and year, the day of one or two digits and the year
///   of four, separated by spaces or `-`: `15 January 2020`,
///   `15-Jan-2020`;
/// - month name, day, a comma and year: `January 15, 2020`, `Jan 15,2020`;
/// - day and month name, or month name and day, the day of one or two
///   digits, with any number of spaces between, none included, or one `-`:
///   `1 Jan`, `1Jan`, `1-January`, `Jan 1`, `Jan  1`, `Jan-1` (planning's
///   ruling F). The year is that of `today`, the date the caller gives as
///   today; with none the text is [`DateText::TodayNotGiven`]. A day that is
///   not one of the month's in that year (0, 30 February) is
///   [`DateText::NotRead`].
///
/// A month name there is English, full or its first three letters, case
/// ignored. A text in one of the first three forms gives its date's
/// serial, or [`DateText::NotADate`] when it names no day of the system's
/// (30 February, month 13, a date before the first day).
///
/// Any other text is [`DateText::NotRead`] when it holds an ASCII digit
/// and one of: a word that is a month's English name (full, its first
/// three letters, or `sept`), a `:`, a word `am`, `pm`, `a` or `p`, or two
/// or more runs of digits; else
/// [`DateText::NotADate`]. A word is a run of ASCII letters, case ignored.
pub fn text_to_date(text: &str, epoch: Epoch, today: Option<f64>) -> DateText {
    let text = text.trim_matches(' ');
    if let Some((year, month, day)) = read_form(text) {
        return day_of(year, month, day, epoch);
    }
    if let Some((month, day)) = day_and_month(text) {
        // The longest the month is in any year.
        if !(1..=i64::from(LONGEST[month as usize - 1])).contains(&day) {
            return DateText::NotRead;
        }
        let Some(today) = today else {
            return DateText::TodayNotGiven;
        };
        let year = whole_day(today, epoch).and_then(|d| civil(d, epoch));
        return match year {
            Some((year, _, _)) => match day_of(year, month, day, epoch) {
                DateText::Serial(s) => DateText::Serial(s),
                _ => DateText::NotRead,
            },
            None => DateText::NotRead,
        };
    }
    if may_be_a_date(text) {
        DateText::NotRead
    } else {
        DateText::NotADate
    }
}

/// The most days of each month in any year.
const LONGEST: [u32; 12] = [31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];

/// The month and day of a text that is a day and a month name, or a month
/// name and a day, with no year (planning's ruling F 1): the day of one or
/// two ASCII digits; between the two any number of spaces, none included,
/// or one `-`.
fn day_and_month(text: &str) -> Option<(u32, i64)> {
    let digits_end = text
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(text.len());
    let letters_end = text
        .find(|c: char| !c.is_ascii_alphabetic())
        .unwrap_or(text.len());
    let (first, rest, day_first) = if digits_end > 0 {
        (&text[..digits_end], &text[digits_end..], true)
    } else if letters_end > 0 {
        (&text[..letters_end], &text[letters_end..], false)
    } else {
        return None;
    };
    let second = match rest.strip_prefix('-') {
        Some(after) => after,
        None => rest.trim_start_matches(' '),
    };
    let (day, month) = if day_first {
        (first, second)
    } else {
        (second, first)
    };
    let well_formed = day.len() <= 2
        && digits(day)
        && !month.is_empty()
        && month.bytes().all(|b| b.is_ascii_alphabetic());
    if !well_formed {
        return None;
    }
    Some((month_name(month)?, day.parse().ok()?))
}

/// The year, month and day of a text in one of the forms
/// [`text_to_date`] reads; `None` for a text in none of them.
fn read_form(text: &str) -> Option<(i64, u32, i64)> {
    let number = |w: &str, most: usize| -> Option<i64> {
        (digits(w) && w.len() <= most)
            .then(|| w.parse().ok())
            .flatten()
    };
    let year = |w: &str| -> Option<i64> { (w.len() == 4).then(|| number(w, 4)).flatten() };
    for sep in ['-', '/'] {
        if let [y, m, d] = text.split(sep).collect::<Vec<_>>()[..]
            && let (Some(y), Some(m), Some(d)) = (year(y), number(m, 2), number(d, 2))
        {
            // At most two digits, so 0 to 99.
            return Some((y, m as u32, d));
        }
    }
    if let Some((before, y)) = text.split_once(',') {
        let words: Vec<&str> = before.split(' ').filter(|w| !w.is_empty()).collect();
        if let [m, d] = words[..]
            && let (Some(m), Some(d), Some(y)) =
                (month_name(m), number(d, 2), year(y.trim_start_matches(' ')))
        {
            return Some((y, m, d));
        }
        return None;
    }
    let words: Vec<&str> = text.split([' ', '-']).filter(|w| !w.is_empty()).collect();
    if let [d, m, y] = words[..]
        && let (Some(d), Some(m), Some(y)) = (number(d, 2), month_name(m), year(y))
    {
        return Some((y, m, d));
    }
    None
}

/// The serial of a year, month and day a text names, if it is a day of
/// the system's.
fn day_of(year: i64, month: u32, day: i64, epoch: Epoch) -> DateText {
    if !(1..=12).contains(&month) || day < 1 {
        return DateText::NotADate;
    }
    match month_days(year, month, epoch) {
        Some(n) if day <= n => {}
        _ => return DateText::NotADate,
    }
    // The 1900 system's serial 0 is no date a text names.
    match serial_of(year, month, day as f64, epoch) {
        Some(s) if epoch == Epoch::Y1904 || s >= 1 => DateText::Serial(s as f64),
        _ => DateText::NotADate,
    }
}

/// Whether a text outside the forms read may be a date or a time to Excel
/// (planning's ruling C 1): it holds an ASCII digit and one of a month
/// word (full, three letters or `sept`), a `:`, a word `am`, `pm`, `a` or
/// `p`, or two or more runs of digits.
pub(crate) fn may_be_a_date(text: &str) -> bool {
    if !text.bytes().any(|b| b.is_ascii_digit()) {
        return false;
    }
    let words = text
        .split(|c: char| !c.is_ascii_alphabetic())
        .filter(|w| !w.is_empty())
        .map(str::to_ascii_lowercase);
    let mut month_or_time = false;
    for w in words {
        if month_name(&w).is_some() || w == "sept" || matches!(w.as_str(), "am" | "pm" | "a" | "p")
        {
            month_or_time = true;
        }
    }
    let runs = text
        .split(|c: char| !c.is_ascii_digit())
        .filter(|r| !r.is_empty())
        .count();
    month_or_time || text.contains(':') || runs >= 2
}

/// A date function applied to its arguments, all read.
pub(crate) fn apply<C: Cells + ?Sized>(
    f: Function,
    args: Vec<Item>,
    at: usize,
    cells: &mut C,
) -> Result<Value, Refusal> {
    let epoch = cells.date_system();
    if f == Function::Today {
        return match cells.today() {
            Some(t) => Ok(Value::number(t)),
            None => Err(refuse(Class::TodayNotGiven, at)),
        };
    }
    let mut args = args.into_iter();
    if f == Function::NetworkDays {
        let start = scalar(args.next().unwrap_or(Item::Missing), cells)?;
        let end = scalar(args.next().unwrap_or(Item::Missing), cells)?;
        let holidays = args.next();
        return network_days(&start, &end, holidays, epoch, at, cells);
    }
    let mut values = Vec::new();
    for arg in args {
        values.push(scalar(arg, cells)?);
    }
    let arg = |i: usize| values.get(i).cloned().unwrap_or(Value::Empty);
    if f == Function::DateValue {
        return Ok(match arg(0) {
            Value::Error(e) => Value::Error(e),
            Value::Text(t) => match text_to_date(&t, epoch, cells.today()) {
                DateText::Serial(s) => Value::Number(s),
                DateText::NotRead => return Err(refuse(Class::DateTextNotRead, at)),
                DateText::TodayNotGiven => return Err(refuse(Class::TodayNotGiven, at)),
                DateText::NotADate => Value::Error(ErrorValue::Value),
            },
            _ => Value::Error(ErrorValue::Value),
        });
    }
    let mut numbers = Vec::new();
    for v in &values {
        // A boolean is #VALUE! to EDATE and EOMONTH (ruling J 7).
        if matches!(f, Function::EDate | Function::EoMonth) && matches!(v, Value::Boolean(_)) {
            return Ok(Value::Error(ErrorValue::Value));
        }
        match number(v, at, cells)? {
            Ok(n) => numbers.push(n),
            Err(e) => return Ok(Value::Error(e)),
        }
    }
    let n = |i: usize| numbers.get(i).copied();
    Ok(match f {
        Function::Date => date(
            n(0).unwrap_or(0.0),
            n(1).unwrap_or(0.0),
            n(2).unwrap_or(0.0),
            epoch,
        ),
        Function::Day | Function::Month | Function::Year => {
            match whole_day(n(0).unwrap_or(0.0), epoch).and_then(|d| civil(d, epoch)) {
                Some((y, m, d)) => Value::Number(match f {
                    Function::Day => f64::from(d),
                    Function::Month => f64::from(m),
                    _ => y as f64,
                }),
                None => Value::Error(ErrorValue::Num),
            }
        }
        Function::Weekday => weekday(n(0).unwrap_or(0.0), n(1).unwrap_or(1.0), epoch),
        Function::EDate | Function::EoMonth => {
            months_on(f, n(0).unwrap_or(0.0), n(1).unwrap_or(0.0), epoch)
        }
        _ => Value::Error(ErrorValue::Value),
    })
}

/// `DATE(year, month, day)`.
fn date(year: f64, month: f64, day: f64, epoch: Epoch) -> Value {
    // The month taken down, the others toward 0 (choice 1).
    let (year, month, day) = (year.trunc(), month.floor(), day.trunc());
    if !(0.0..10000.0).contains(&year) || month.abs() > 1e9 || day.abs() > 1e9 {
        return Value::Error(ErrorValue::Num);
    }
    let year = if year < 1900.0 { year + 1900.0 } else { year };
    // Each is whole and within 1e9.
    let (year, month) = add_months(year as i64, 1, month as i64 - 1);
    serial_of(year, month, day, epoch)
        .map_or(Value::Error(ErrorValue::Num), |s| Value::Number(s as f64))
}

/// `WEEKDAY(serial, type)`.
fn weekday(serial: f64, kind: f64, epoch: Epoch) -> Value {
    let Some(day) = whole_day(serial, epoch) else {
        return Value::Error(ErrorValue::Num);
    };
    let sunday_first = day_of_week(day, epoch);
    let monday_first = (sunday_first + 6) % 7;
    let kind = kind.trunc();
    // Whole; anything outside 1 to 17 is refused below.
    let kind = if (1.0..=17.0).contains(&kind) {
        kind as i64
    } else {
        0
    };
    let n = match kind {
        1 => sunday_first + 1,
        2 => monday_first + 1,
        3 => monday_first,
        11..=17 => (monday_first - (kind - 11)).rem_euclid(7) + 1,
        _ => return Value::Error(ErrorValue::Num),
    };
    Value::Number(n as f64)
}

/// `EDATE(start, months)` and `EOMONTH(start, months)`.
fn months_on(f: Function, start: f64, months: f64, epoch: Epoch) -> Value {
    let months = months.trunc();
    let Some(day) = whole_day(start, epoch) else {
        return Value::Error(ErrorValue::Num);
    };
    if months.abs() > 1e9 {
        return Value::Error(ErrorValue::Num);
    }
    // Serial 0 of the 1900 system is day 0 of January 1900 (ruling J 7).
    let Some((y, m, d)) = civil(day, epoch) else {
        return Value::Error(ErrorValue::Num);
    };
    // Whole and within 1e9.
    let (year, month) = add_months(y, i64::from(m), months as i64);
    // February 1900 has 28 days here (ruling J 7).
    let length = if epoch == Epoch::Y1900 && (year, month) == (1900, 2) {
        Some(28)
    } else {
        month_days(year, month, epoch)
    };
    let Some(length) = length else {
        return Value::Error(ErrorValue::Num);
    };
    let day = if f == Function::EoMonth {
        length
    } else {
        i64::from(d).min(length)
    };
    serial_of(year, month, day as f64, epoch)
        .map_or(Value::Error(ErrorValue::Num), |s| Value::Number(s as f64))
}

/// `NETWORKDAYS(start, end, holidays)`.
fn network_days<C: Cells + ?Sized>(
    start: &Value,
    end: &Value,
    holidays: Option<Item>,
    epoch: Epoch,
    at: usize,
    cells: &mut C,
) -> Result<Value, Refusal> {
    // A boolean is #VALUE! (ruling J 7).
    let read = |v: &Value, cells: &C| match v {
        Value::Boolean(_) => Ok(Err(ErrorValue::Value)),
        v => number(v, at, cells),
    };
    let (start, end) = match (read(start, cells)?, read(end, cells)?) {
        (Err(e), _) | (_, Err(e)) => return Ok(Value::Error(e)),
        (Ok(s), Ok(e)) => (s, e),
    };
    let (Some(start), Some(end)) = (whole_day(start, epoch), whole_day(end, epoch)) else {
        return Ok(Value::Error(ErrorValue::Num));
    };
    let mut days: Vec<i64> = Vec::new();
    let mut error = None;
    let mut take = |v: Value, area: bool| -> bool {
        let got = match v {
            Value::Empty if area => return true,
            Value::Error(e) => Err(e),
            Value::Text(_) | Value::Boolean(_) if area => Err(ErrorValue::Value),
            // One value, read as a number by the caller (below).
            v => match v.to_number() {
                Ok(n) => whole_day(n, epoch).ok_or(ErrorValue::Num),
                Err(e) => Err(e),
            },
        };
        match got {
            Ok(d) => {
                days.push(d);
                true
            }
            Err(e) => {
                error = Some(e);
                false
            }
        }
    };
    match holidays {
        None | Some(Item::Missing) => {}
        Some(Item::Value(v)) => {
            let v = match read(&v, cells)? {
                Ok(n) => Value::Number(n),
                Err(e) => Value::Error(e),
            };
            take(v, false);
        }
        Some(Item::Area(area, at)) => each(&area, at, cells, |v| take(v, true))?,
    }
    if let Some(e) = error {
        return Ok(Value::Error(e));
    }
    let (low, high, sign) = if start <= end {
        (start, end, 1)
    } else {
        (end, start, -1)
    };
    let working = |d: i64| !matches!(day_of_week(d, epoch), 0 | 6);
    let span = high - low + 1;
    let mut count = span / 7 * 5;
    for d in low + span / 7 * 7..=high {
        count += i64::from(working(d));
    }
    days.sort_unstable();
    days.dedup();
    count -= days
        .iter()
        .filter(|&&d| d >= low && d <= high && working(d))
        .count() as i64;
    Ok(Value::Number((sign * count) as f64))
}

#[cfg(test)]
mod tests;
