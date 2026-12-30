//! The ten date functions (`specs/0064-calc-functions-second-set.md`,
//! "Dates (P1)", and planning's ruling A): `DATE`, `DAY`, `MONTH`, `YEAR`,
//! `WEEKDAY`, `EDATE`, `EOMONTH`, `NETWORKDAYS`, `TODAY` and `DATEVALUE`;
//! the one reader of a text as a date, [`text_to_date`]; and the eleven of
//! `specs/0069-calc-functions-fourth-set.md`, "Date and time (P2)", and
//! its ruling D: `NOW`, `HOUR`, `MINUTE`, `SECOND`, `TIME`, `TIMEVALUE`,
//! `DAYS360`, `WORKDAY`, `WEEKNUM`, `YEARFRAC` and `DATEDIF`; and the four
//! of `specs/0074-calc-newer-functions.md`, "Statistics, rounding and dates
//! (P3)", and its ruling L: `ISOWEEKNUM`, `DAYS`, `NETWORKDAYS.INTL` and
//! `WORKDAY.INTL`.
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
//! # The eleven of `specs/0069`
//!
//! The rules Microsoft documents:
//!
//! - `NOW()`: the date and time the caller gives ([`Cells::now`]), whole;
//!   with none the formula is refused as [`Class::TodayNotGiven`], as
//!   `TODAY` is (ruling D 1).
//! - `HOUR`, `MINUTE`, `SECOND(serial)`: the part of the serial's time of
//!   day; a serial below 0 or past the last day is `#NUM!`.
//! - `TIME(hour, minute, second)`: each truncated and at most 32767, the
//!   total taken modulo a day, so the result is below 1.
//! - `TIMEVALUE(text)`: the fraction of a day a time text names, any date
//!   in it dropped; a value that is not a text is `#VALUE!`.
//! - `DAYS360(start, end, method)`: the days on a year of twelve 30-day
//!   months, by the U.S. method (the default) or the European (`method`
//!   not 0); a 31st is the 30th in the European.
//! - `WORKDAY(start, days, holidays)`: the date `days` working days on,
//!   back when negative, the holidays read as `NETWORKDAYS` reads them; a
//!   result out of range is `#NUM!`.
//! - `WEEKNUM(serial, type)`: types 1, 2 and 11 to 17 count from the week
//!   holding 1 January, beginning Sunday, Monday, or Monday to Sunday; 21
//!   is the ISO week. Another type, or a serial out of range, is `#NUM!`.
//! - `YEARFRAC(start, end, basis)`: the fraction of a year by bases 0 (U.S.
//!   30/360), 1 (actual/actual), 2 (actual/360), 3 (actual/365) and 4
//!   (European 30/360); a basis outside 0 to 4 is `#NUM!`.
//! - `DATEDIF(start, end, unit)`: whole years `Y`, months `M`, days `D`,
//!   and `MD`, `YM`, `YD` ignoring the larger units; a start after the end
//!   is `#NUM!`.
//!
//! The named choices of ruling D, each stated by a test and given a tagged
//! case in P4:
//!
//! 1. `HOUR`, `MINUTE` and `SECOND` take the serial to the millisecond,
//!    then to the nearest second, half up; under half a second below a
//!    whole day reads as 00:00:00.
//! 2. `HOUR`, `MINUTE` and `SECOND` of a time text, alone or after a date,
//!    give its own parts (hour-6 gave 10 for `10:30`), by the reader of
//!    `TIMEVALUE` with each part inside its range: one past it is refused,
//!    which Excel was not asked (`specs/0076` ruling Q 3). A time text in any
//!    other number argument stays refused as [`Class::DateTextNotRead`].
//! 3. `TIME` takes negative parts whose total is not below 0; a total
//!    below 0 is `#NUM!`.
//! 4. `TIMEVALUE` reads `h:mm` and `h:mm:ss`, the hour of one or two
//!    digits, or with `AM` or `PM` (with or without a space) and the hour 1
//!    to 12, alone or after a date in one of [`text_to_date`]'s forms with a
//!    year. The seconds of the whole are taken modulo a day, as Excel did for
//!    `24:00`, 0, and `10:60`, 11:00 (`specs/0071` ruling K 14, timevalue-5
//!    and timevalue-6): with no `AM` or `PM` either the hour, to 99, or the
//!    minute, to 99, may be past its range, not both (`specs/0076` ruling
//!    Q 2). A second from 60, a fraction of a second, and any other text that
//!    may be a time are refused as [`Class::DateTextNotRead`].
//! 5. `DAYS360`'s U.S. method leaves an end on February's last day as it
//!    is; a start on its month's last day is the 30th.
//! 6. A serial out of range is `#NUM!` in each of the eleven, `YEARFRAC`
//!    included (ruling D 3).
//! 7. `WORKDAY` with 0 days gives the start itself; from a weekend, 1 day
//!    is the next working day; a boolean argument is `#VALUE!`. Whole
//!    weeks are jumped, so a count of any size costs no walk (ruling D 4).
//! 8. `WEEKNUM` before 1 March 1900 follows the serial's days, as
//!    `WEEKDAY` does, so serial 0 is week 0. A type written empty is 1,
//!    as Excel gave it (`specs/0071` ruling K 7, weeknum-7); a reference
//!    to an empty cell is 0, so `#NUM!`, which is unread.
//! 9. `YEARFRAC` takes its days in order, so it is never negative. Basis 0
//!    makes an end on February's last day the 30th when the start is also
//!    February's last day. Basis 1's year is 366 days within one year when
//!    the span holds a 29 February or both days are in one leap year,
//!    else 365; over more years, the average length of the years spanned.
//!    A boolean given to `WEEKNUM` or `YEARFRAC`, in any argument, is
//!    `#VALUE!`: Excel gave it for a cell holding one (`specs/0071`
//!    ruling K 8, weeknum-13, weeknum-14, yearfrac-13, yearfrac-14). One
//!    written or given by a function is refused alike, which is unread.
//! 10. `DATEDIF`'s `MD` takes the month before the end's when the end's
//!     day is below the start's, and may be negative; `YD` moves 29
//!     February to 1 March in a year without one; the unit is read case
//!     ignored, and an unknown unit is `#NUM!`.
//! 11. `NOW` without a date and time is refused.
//!
//! # The four of `specs/0074`
//!
//! - `ISOWEEKNUM(serial)`: `WEEKNUM(serial, 21)`. A boolean is `#VALUE!`, a
//!   choice.
//! - `DAYS(end, start)`: the days from `start` to `end`. A text is read as
//!   `DATEVALUE` reads it, as documented, so `"5"` is `#VALUE!`; a number
//!   out of range is `#NUM!`, found after both arguments' errors. Choices:
//!   each number is taken to its whole day, and a boolean is 1 or 0.
//! - `NETWORKDAYS.INTL(start, end, weekend, holidays)` and
//!   `WORKDAY.INTL(start, days, weekend, holidays)`: the older two, by their
//!   code, with the days off given. A weekend of 1 to 7 is two days,
//!   Saturday and Sunday for 1 and each next pair a day on; 11 to 17 is one
//!   day, from Sunday; a text of seven `0`s and `1`s marks the days off from
//!   Monday; any other text is `#VALUE!`, as documented. Seven days off give
//!   0 to `NETWORKDAYS.INTL`, as documented, and `#VALUE!` to
//!   `WORKDAY.INTL`, whose page calls the text invalid.
//! - Choices for the weekend: any other number is `#NUM!` (documented for
//!   `WORKDAY.INTL`'s 0 alone); a number is truncated toward 0; one written
//!   empty is 1, and a reference to an empty cell 0; a boolean is
//!   `#VALUE!`. The errors come in the order start, end or days, weekend, a
//!   date out of range, holidays.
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
pub(super) fn whole_day(serial: f64, epoch: Epoch) -> Option<i64> {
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

/// The seconds of a day.
const DAY: i64 = 86_400;

/// A date function applied to its arguments, all read.
pub(crate) fn apply<C: Cells + ?Sized>(
    f: Function,
    args: Vec<Item>,
    at: usize,
    cells: &mut C,
) -> Result<Value, Refusal> {
    let epoch = cells.date_system();
    if f == Function::Today || f == Function::Now {
        let given = if f == Function::Now {
            cells.now()
        } else {
            cells.today()
        };
        return match given {
            Some(t) => Ok(Value::number(t)),
            None => Err(refuse(Class::TodayNotGiven, at)),
        };
    }
    let mut args = args.into_iter();
    let intl = matches!(f, Function::NetworkDaysIntl | Function::WorkDayIntl);
    if intl || f == Function::NetworkDays || f == Function::WorkDay {
        let start = scalar(args.next().unwrap_or(Item::Missing), cells)?;
        let end = scalar(args.next().unwrap_or(Item::Missing), cells)?;
        let off = if intl {
            days_off(args.next(), cells)?
        } else {
            Ok(SATURDAY_AND_SUNDAY)
        };
        let holidays = args.next();
        if matches!(f, Function::WorkDay | Function::WorkDayIntl) {
            return work_day(&start, &end, off, holidays, epoch, at, cells);
        }
        return network_days(&start, &end, off, holidays, epoch, at, cells);
    }
    // WEEKNUM's type written empty is 1 (specs/0071 ruling K 7).
    let no_type = matches!(args.as_slice().get(1), None | Some(Item::Missing));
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
    if f == Function::Days {
        return days(&arg(0), &arg(1), epoch, at, cells);
    }
    if f == Function::TimeValue {
        return Ok(match arg(0) {
            Value::Error(e) => Value::Error(e),
            Value::Text(t) => match time_value(&t, epoch) {
                TimeText::Seconds(sec, _) => Value::Number((sec % DAY) as f64 / DAY as f64),
                TimeText::NotRead => return Err(refuse(Class::DateTextNotRead, at)),
                TimeText::NotATime => Value::Error(ErrorValue::Value),
            },
            _ => Value::Error(ErrorValue::Value),
        });
    }
    if f == Function::DateDif {
        if let Some(e) = values.iter().find_map(|v| match v {
            Value::Error(e) => Some(*e),
            _ => None,
        }) {
            return Ok(Value::Error(e));
        }
        let (start, end) = match (number(&arg(0), at, cells)?, number(&arg(1), at, cells)?) {
            (Err(e), _) | (_, Err(e)) => return Ok(Value::Error(e)),
            (Ok(s), Ok(e)) => (s, e),
        };
        let unit = arg(2).to_text().unwrap_or_default().to_ascii_uppercase();
        return Ok(date_dif(start, end, &unit, epoch));
    }
    let clock = matches!(f, Function::Hour | Function::Minute | Function::Second);
    if clock
        && let Value::Text(t) = arg(0)
        && let TimeText::Seconds(sec, true) = time_value(&t, epoch)
    {
        return Ok(part_of_day(f, sec));
    }
    let mut numbers = Vec::new();
    for v in &values {
        // A boolean is #VALUE! to EDATE and EOMONTH (ruling J 7), and to
        // WEEKNUM and YEARFRAC (specs/0071 ruling K 8); to ISOWEEKNUM by
        // choice (specs/0074 ruling L 4).
        if matches!(
            f,
            Function::EDate
                | Function::EoMonth
                | Function::WeekNum
                | Function::YearFrac
                | Function::IsoWeekNum
        ) && matches!(v, Value::Boolean(_))
        {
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
        Function::Hour | Function::Minute | Function::Second => {
            seconds_of_day(n(0).unwrap_or(0.0), epoch)
                .map_or(Value::Error(ErrorValue::Num), |sec| part_of_day(f, sec))
        }
        Function::Time => time(
            n(0).unwrap_or(0.0),
            n(1).unwrap_or(0.0),
            n(2).unwrap_or(0.0),
        ),
        Function::Days360 => {
            match (
                whole_day(n(0).unwrap_or(0.0), epoch),
                whole_day(n(1).unwrap_or(0.0), epoch),
            ) {
                (Some(s), Some(e)) => days360(s, e, n(2).is_some_and(|m| m != 0.0), false, epoch)
                    .map_or(Value::Error(ErrorValue::Num), Value::Number),
                _ => Value::Error(ErrorValue::Num),
            }
        }
        Function::WeekNum => {
            let kind = n(1).filter(|_| !no_type).unwrap_or(1.0);
            week_num(n(0).unwrap_or(0.0), kind, epoch)
        }
        Function::IsoWeekNum => week_num(n(0).unwrap_or(0.0), 21.0, epoch),
        Function::YearFrac => year_frac(
            n(0).unwrap_or(0.0),
            n(1).unwrap_or(0.0),
            n(2).unwrap_or(0.0),
            epoch,
        ),
        _ => Value::Error(ErrorValue::Value),
    })
}

/// The seconds into its day of a serial, taken to the millisecond and then
/// to the nearest second, half up; a serial under half a second below a
/// whole day reads as that day's end, 0 (`specs/0069` choice 1). `None`
/// below 0 or past the last day.
fn seconds_of_day(serial: f64, epoch: Epoch) -> Option<i64> {
    whole_day(serial, epoch)?;
    // Within the range, so at most about 2.6E14: exact in an i64.
    let ms = (serial * DAY_MS).round() as i64;
    let in_day = ms.rem_euclid(DAY_MS as i64);
    Some(((in_day + 500) / 1000) % 86_400)
}

/// `HOUR`, `MINUTE` or `SECOND` of the whole seconds of a time of day.
fn part_of_day(f: Function, sec: i64) -> Value {
    Value::Number(match f {
        Function::Hour => sec / 3600,
        Function::Minute => sec % 3600 / 60,
        _ => sec % 60,
    } as f64)
}

/// `TIME(hour, minute, second)`: each truncated, each at most 32767; the
/// total taken modulo a day; a total below 0 is `#NUM!`.
fn time(hour: f64, minute: f64, second: f64) -> Value {
    let (h, m, s) = (hour.trunc(), minute.trunc(), second.trunc());
    if h > 32767.0 || m > 32767.0 || s > 32767.0 {
        return Value::Error(ErrorValue::Num);
    }
    let total = h * 3600.0 + m * 60.0 + s;
    if total < 0.0 {
        return Value::Error(ErrorValue::Num);
    }
    // At most about 1.2E8 seconds: exact.
    Value::Number((total as i64 % 86_400) as f64 / 86_400.0)
}

/// What a text read as a time gives ([`time_value`]).
enum TimeText {
    /// The seconds its parts make, a day or more where the hour or the
    /// minute is past its range, and whether each part is inside its own.
    Seconds(i64, bool),
    /// A text outside the forms read that may be a time or a date:
    /// refused, [`Class::DateTextNotRead`].
    NotRead,
    /// Not a time: `#VALUE!`.
    NotATime,
}

/// A time alone: `h:mm` or `h:mm:ss`, the hour of one or two digits, the
/// minute and second of two, then `AM` or `PM` (case ignored, with or
/// without one space) or nothing. `None` for a text of no such shape;
/// [`TimeText::NotRead`] for a second from 60, for an hour from 24 and a
/// minute from 60 at once, and with `AM` or `PM` for an hour outside 1 to 12
/// or a minute from 60.
fn time_alone(text: &str) -> Option<TimeText> {
    let lower = text.to_ascii_lowercase();
    let (clock, half) = if let Some(c) = lower.strip_suffix("am") {
        (c.strip_suffix(' ').unwrap_or(c), Some(false))
    } else if let Some(c) = lower.strip_suffix("pm") {
        (c.strip_suffix(' ').unwrap_or(c), Some(true))
    } else {
        (lower.as_str(), None)
    };
    let parts: Vec<&str> = clock.split(':').collect();
    let digits_of = |w: &str, lo: usize, hi: usize| {
        (w.len() >= lo && w.len() <= hi && w.bytes().all(|b| b.is_ascii_digit()))
            .then(|| w.parse::<i64>().ok())
            .flatten()
    };
    let (h, m, s) = match parts[..] {
        [h, m] => (digits_of(h, 1, 2)?, digits_of(m, 2, 2)?, 0),
        [h, m, s] => (
            digits_of(h, 1, 2)?,
            digits_of(m, 2, 2)?,
            digits_of(s, 2, 2)?,
        ),
        _ => return None,
    };
    let hour = match half {
        None if h < 24 || m < 60 => h,
        Some(pm) if (1..=12).contains(&h) && m < 60 => h % 12 + if pm { 12 } else { 0 },
        _ => return Some(TimeText::NotRead),
    };
    if s >= 60 {
        return Some(TimeText::NotRead);
    }
    let inside = hour < 24 && m < 60;
    Some(TimeText::Seconds(hour * 3600 + m * 60 + s, inside))
}

/// `TIMEVALUE`'s text (`specs/0069` choice 4): a time alone, or a date in
/// one of [`text_to_date`]'s forms with a year, a space and a time alone;
/// the date is dropped. Any other text is refused when it may be a date or
/// a time ([`may_be_a_date`]), else not a time.
fn time_value(text: &str, epoch: Epoch) -> TimeText {
    let text = text.trim_matches(' ');
    if let Some(got) = time_alone(text) {
        return got;
    }
    // The time is the last word, or the last two when the last is AM or PM.
    let words: Vec<(usize, &str)> = text.match_indices(' ').collect();
    for &(i, _) in words.iter().rev().take(2) {
        let (date, clock) = (text[..i].trim_end_matches(' '), &text[i + 1..]);
        if let Some(got) = time_alone(clock)
            && let Some((y, m, d)) = read_form(date)
        {
            return match day_of(y, m, d, epoch) {
                DateText::Serial(_) => got,
                _ => TimeText::NotATime,
            };
        }
    }
    if may_be_a_date(text) {
        TimeText::NotRead
    } else {
        TimeText::NotATime
    }
}

/// Whether a whole day is the last of February in its year (29 February
/// 1900 in the 1900 system).
fn last_of_february(y: i64, m: u32, d: u32, epoch: Epoch) -> bool {
    m == 2 && month_days(y, 2, epoch).is_some_and(|n| i64::from(d) == n)
}

/// `DAYS360`'s count between two whole days: the European method, or the
/// U.S. one, where a start on its month's last day is the 30th and an end
/// on the 31st is the 30th when the start is; an end on February's last
/// day is not changed (`specs/0069` choice 5) unless `both_february` and
/// the start is also February's last day (`YEARFRAC` basis 0, choice 9).
fn days360(start: i64, end: i64, european: bool, both_february: bool, epoch: Epoch) -> Option<f64> {
    let (y1, m1, d1) = civil(start, epoch)?;
    let (y2, m2, d2) = civil(end, epoch)?;
    let (mut a, mut b) = (i64::from(d1), i64::from(d2));
    if european {
        a = a.min(30);
        b = b.min(30);
    } else {
        let start_february = last_of_february(y1, m1, d1, epoch);
        if start_february || a == 31 {
            a = 30;
        }
        if both_february && start_february && last_of_february(y2, m2, d2, epoch) {
            b = 30;
        }
        if b == 31 && a >= 30 {
            b = 30;
        }
    }
    Some(((y2 - y1) * 360 + (i64::from(m2) - i64::from(m1)) * 30 + (b - a)) as f64)
}

/// `WEEKNUM(serial, type)`: types 1, 2 and 11 to 17 count weeks from the
/// one holding 1 January; 21 is the ISO week.
fn week_num(serial: f64, kind: f64, epoch: Epoch) -> Value {
    let kind = kind.trunc();
    let begins = match kind {
        1.0 | 17.0 => 0,
        2.0 | 11.0 => 1,
        12.0..=16.0 => kind as i64 - 10,
        21.0 => -1,
        _ => return Value::Error(ErrorValue::Num),
    };
    let Some(day) = whole_day(serial, epoch) else {
        return Value::Error(ErrorValue::Num);
    };
    let Some((year, _, _)) = civil(day, epoch) else {
        return Value::Error(ErrorValue::Num);
    };
    let Some(jan1) = first_of_month(year, 1, epoch) else {
        return Value::Error(ErrorValue::Num);
    };
    if begins >= 0 {
        let offset = (day_of_week(jan1, epoch) - begins).rem_euclid(7);
        return Value::Number(((day - jan1 + offset).div_euclid(7) + 1) as f64);
    }
    // ISO: the week's Thursday names its year; week 1 holds that year's
    // first Thursday.
    let thursday = day - (day_of_week(day, epoch) + 6).rem_euclid(7) + 3;
    for y in [year + 1, year, year - 1] {
        if let Some(start) = year_start(y, epoch)
            && thursday >= start
        {
            return Value::Number(((thursday - start) / 7 + 1) as f64);
        }
    }
    Value::Error(ErrorValue::Num)
}

/// The serial of 1 January of `year`, the year 10000 included.
fn year_start(year: i64, epoch: Epoch) -> Option<i64> {
    if year == 10000 {
        Some(first_of_month(9999, 12, epoch)? + 31)
    } else {
        first_of_month(year, 1, epoch)
    }
}

/// `YEARFRAC(start, end, basis)`: never negative; a serial out of range is
/// `#NUM!` (`specs/0069` ruling D 3).
fn year_frac(start: f64, end: f64, basis: f64, epoch: Epoch) -> Value {
    let basis = basis.trunc();
    if !(0.0..=4.0).contains(&basis) {
        return Value::Error(ErrorValue::Num);
    }
    let (Some(a), Some(b)) = (whole_day(start, epoch), whole_day(end, epoch)) else {
        return Value::Error(ErrorValue::Num);
    };
    let (s, e) = (a.min(b), a.max(b));
    let actual = (e - s) as f64;
    let got = match basis as i64 {
        0 => days360(s, e, false, true, epoch).map(|d| d / 360.0),
        1 => actual_actual(s, e, epoch).map(|year| actual / year),
        2 => Some(actual / 360.0),
        3 => Some(actual / 365.0),
        _ => days360(s, e, true, false, epoch).map(|d| d / 360.0),
    };
    got.map_or(Value::Error(ErrorValue::Num), Value::Number)
}

/// Basis 1's year length (`specs/0069` choice 9): within one year, 366
/// when the span holds a 29 February or both days are in one leap year,
/// else 365; over more, the average length of the years spanned.
fn actual_actual(s: i64, e: i64, epoch: Epoch) -> Option<f64> {
    let (ys, ms, ds) = civil(s, epoch)?;
    let (ye, me, de) = civil(e, epoch)?;
    let leap = |y: i64| month_days(y, 2, epoch) == Some(29);
    let within = ye == ys || (ye == ys + 1 && (me, de) <= (ms, ds));
    if within {
        let holds = |y: i64| {
            leap(y)
                && first_of_month(y, 3, epoch).is_some_and(|march| (s..=e).contains(&(march - 1)))
        };
        let long = if ye == ys {
            leap(ys)
        } else {
            holds(ys) || holds(ye)
        };
        return Some(if long { 366.0 } else { 365.0 });
    }
    let days = year_start(ye + 1, epoch)? - year_start(ys, epoch)?;
    Some(days as f64 / (ye - ys + 1) as f64)
}

/// `DATEDIF(start, end, unit)`.
fn date_dif(start: f64, end: f64, unit: &str, epoch: Epoch) -> Value {
    let (Some(s), Some(e)) = (whole_day(start, epoch), whole_day(end, epoch)) else {
        return Value::Error(ErrorValue::Num);
    };
    if s > e {
        return Value::Error(ErrorValue::Num);
    }
    let (Some((ys, ms, ds)), Some((ye, me, de))) = (civil(s, epoch), civil(e, epoch)) else {
        return Value::Error(ErrorValue::Num);
    };
    let months = (ye - ys) * 12 + i64::from(me) - i64::from(ms) - i64::from(de < ds);
    let got = match unit {
        "Y" => Some(months.div_euclid(12)),
        "M" => Some(months),
        "D" => Some(e - s),
        "YM" => Some(months.rem_euclid(12)),
        "MD" => {
            // choice 10: the previous month's days when the end's day is
            // below the start's; may be negative.
            if de >= ds {
                Some(i64::from(de) - i64::from(ds))
            } else {
                let (py, pm) = add_months(ye, i64::from(me), -1);
                month_days(py, pm, epoch).map(|n| n - i64::from(ds) + i64::from(de))
            }
        }
        "YD" => {
            // The start moved to the end's year, or the year before; 29
            // February becomes 1 March in a year without one (choice 10).
            let moved = |y: i64| first_of_month(y, ms, epoch).map(|f| f + i64::from(ds) - 1);
            match moved(ye) {
                Some(m) if m <= e => Some(e - m),
                _ => moved(ye - 1).map(|m| e - m),
            }
        }
        _ => None,
    };
    got.map_or(Value::Error(ErrorValue::Num), |n| Value::Number(n as f64))
}

/// `DAYS(end, start)`.
fn days<C: Cells + ?Sized>(
    end: &Value,
    start: &Value,
    epoch: Epoch,
    at: usize,
    cells: &mut C,
) -> Result<Value, Refusal> {
    let mut serials = [0.0; 2];
    for (serial, v) in serials.iter_mut().zip([end, start]) {
        let read = match v {
            Value::Text(t) => match text_to_date(t, epoch, cells.today()) {
                DateText::Serial(s) => Ok(s),
                DateText::NotRead => return Err(refuse(Class::DateTextNotRead, at)),
                DateText::TodayNotGiven => return Err(refuse(Class::TodayNotGiven, at)),
                DateText::NotADate => Err(ErrorValue::Value),
            },
            v => number(v, at, cells)?,
        };
        match read {
            Ok(n) => *serial = n,
            Err(e) => return Ok(Value::Error(e)),
        }
    }
    let [end, start] = serials.map(|n| whole_day(n, epoch));
    Ok(match (end, start) {
        (Some(end), Some(start)) => Value::Number((end - start) as f64),
        _ => Value::Error(ErrorValue::Num),
    })
}

/// The days of the week that do not work, by [`day_of_week`]: Sunday first.
type DaysOff = [bool; 7];

/// `NETWORKDAYS`' and `WORKDAY`'s days off.
const SATURDAY_AND_SUNDAY: DaysOff = [true, false, false, false, false, false, true];

/// How many days of a week work.
fn working_days(off: &DaysOff) -> i64 {
    off.iter().map(|&o| i64::from(!o)).sum()
}

/// Whether a whole day is a day off.
fn is_off(day: i64, off: &DaysOff, epoch: Epoch) -> bool {
    // day_of_week is 0 to 6.
    off[day_of_week(day, epoch) as usize]
}

/// The weekend argument of `NETWORKDAYS.INTL` and `WORKDAY.INTL`, or its
/// error.
fn days_off<C: Cells + ?Sized>(
    weekend: Option<Item>,
    cells: &mut C,
) -> Result<Result<DaysOff, ErrorValue>, Refusal> {
    let weekend = match weekend {
        None | Some(Item::Missing) => return Ok(Ok(SATURDAY_AND_SUNDAY)),
        Some(item) => scalar(item, cells)?,
    };
    let kind = match weekend {
        Value::Error(e) => return Ok(Err(e)),
        Value::Boolean(_) => return Ok(Err(ErrorValue::Value)),
        Value::Text(t) => {
            // Seven marks from Monday, day 1 of `day_of_week`.
            let mut off = [false; 7];
            if t.len() != 7 {
                return Ok(Err(ErrorValue::Value));
            }
            for (i, mark) in t.bytes().enumerate() {
                off[(i + 1) % 7] = match mark {
                    b'0' => false,
                    b'1' => true,
                    _ => return Ok(Err(ErrorValue::Value)),
                };
            }
            return Ok(Ok(off));
        }
        Value::Empty => 0.0,
        Value::Number(n) => n.trunc(),
    };
    let mut off = [false; 7];
    if (1.0..=7.0).contains(&kind) {
        // 1 is Saturday (6) and Sunday (0).
        let k = kind as usize;
        off[(k + 5) % 7] = true;
        off[(k + 6) % 7] = true;
    } else if (11.0..=17.0).contains(&kind) {
        off[kind as usize - 11] = true;
    } else {
        return Ok(Err(ErrorValue::Num));
    }
    Ok(Ok(off))
}

/// The holidays of `NETWORKDAYS` and `WORKDAY`, each a whole day: an area
/// or one value (choice 6).
fn holiday_days<C: Cells + ?Sized>(
    holidays: Option<Item>,
    epoch: Epoch,
    at: usize,
    cells: &mut C,
) -> Result<Result<Vec<i64>, ErrorValue>, Refusal> {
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
            let v = match v {
                Value::Boolean(_) => Value::Error(ErrorValue::Value),
                v => match number(&v, at, cells)? {
                    Ok(n) => Value::Number(n),
                    Err(e) => Value::Error(e),
                },
            };
            take(v, false);
        }
        Some(Item::Area(area, at)) => each(&area, at, cells, |v| take(v, true))?,
    }
    if let Some(e) = error {
        return Ok(Err(e));
    }
    days.sort_unstable();
    days.dedup();
    Ok(Ok(days))
}

/// The whole day `count` (1 or more) working days from `day` in direction
/// `dir`, the start not counted: whole weeks jumped, the rest walked (less
/// than two weeks). At least one day of the week works.
fn add_working(day: i64, count: i64, dir: i64, off: &DaysOff, epoch: Epoch) -> i64 {
    let week = working_days(off);
    let weeks = (count - 1) / week;
    let mut cur = day + dir * 7 * weeks;
    let mut left = count - week * weeks;
    while left > 0 {
        cur += dir;
        if !is_off(cur, off, epoch) {
            left -= 1;
        }
    }
    cur
}

/// `WORKDAY(start, days, holidays)` (`specs/0069` choice 7 and ruling
/// D 4), and `WORKDAY.INTL` with its days off: never a walk a day at a time
/// over `days`.
fn work_day<C: Cells + ?Sized>(
    start: &Value,
    days: &Value,
    off: Result<DaysOff, ErrorValue>,
    holidays: Option<Item>,
    epoch: Epoch,
    at: usize,
    cells: &mut C,
) -> Result<Value, Refusal> {
    // A boolean is #VALUE!, as NETWORKDAYS gives (choice 7).
    let read = |v: &Value, cells: &C| match v {
        Value::Boolean(_) => Ok(Err(ErrorValue::Value)),
        v => number(v, at, cells),
    };
    let (start, days) = match (read(start, cells)?, read(days, cells)?) {
        (Err(e), _) | (_, Err(e)) => return Ok(Value::Error(e)),
        (Ok(s), Ok(d)) => (s, d.trunc()),
    };
    let off = match off {
        // No day works: "1111111" is an invalid text here.
        Ok(off) if working_days(&off) == 0 => return Ok(Value::Error(ErrorValue::Value)),
        Ok(off) => off,
        Err(e) => return Ok(Value::Error(e)),
    };
    let Some(start) = whole_day(start, epoch) else {
        return Ok(Value::Error(ErrorValue::Num));
    };
    let holidays = match holiday_days(holidays, epoch, at, cells)? {
        Ok(h) => h,
        Err(e) => return Ok(Value::Error(e)),
    };
    if days == 0.0 {
        return Ok(Value::Number(start as f64));
    }
    let last = last(epoch);
    // Each working day is a day at least: past the system by that alone.
    if days.abs() > (last + 1) as f64 {
        return Ok(Value::Error(ErrorValue::Num));
    }
    let dir = if days > 0.0 { 1 } else { -1 };
    // At most the system's days: exact.
    let mut cur = add_working(start, days.abs() as i64, dir, &off, epoch);
    let working: Vec<i64> = holidays
        .into_iter()
        .filter(|&d| !is_off(d, &off, epoch))
        .collect();
    // The holidays past the start in the direction, nearest first; each one
    // reached moves the result one working day on.
    let mut ahead: Vec<i64> = working
        .into_iter()
        .filter(|&d| (d - start) * dir > 0)
        .collect();
    if dir < 0 {
        ahead.reverse();
    }
    let mut next = 0;
    loop {
        let reached = ahead[next..]
            .iter()
            .take_while(|&&d| (cur - d) * dir >= 0)
            .count();
        if reached == 0 {
            break;
        }
        next += reached;
        cur = add_working(cur, reached as i64, dir, &off, epoch);
    }
    Ok(if (0..=last).contains(&cur) {
        Value::Number(cur as f64)
    } else {
        Value::Error(ErrorValue::Num)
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

/// `NETWORKDAYS(start, end, holidays)`, and `NETWORKDAYS.INTL` with its
/// days off.
fn network_days<C: Cells + ?Sized>(
    start: &Value,
    end: &Value,
    off: Result<DaysOff, ErrorValue>,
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
    let off = match off {
        Ok(off) => off,
        Err(e) => return Ok(Value::Error(e)),
    };
    let (Some(start), Some(end)) = (whole_day(start, epoch), whole_day(end, epoch)) else {
        return Ok(Value::Error(ErrorValue::Num));
    };
    let days = match holiday_days(holidays, epoch, at, cells)? {
        Ok(d) => d,
        Err(e) => return Ok(Value::Error(e)),
    };
    let (low, high, sign) = if start <= end {
        (start, end, 1)
    } else {
        (end, start, -1)
    };
    let working = |d: i64| !is_off(d, &off, epoch);
    let span = high - low + 1;
    let mut count = span / 7 * working_days(&off);
    for d in low + span / 7 * 7..=high {
        count += i64::from(working(d));
    }
    count -= days
        .iter()
        .filter(|&&d| d >= low && d <= high && working(d))
        .count() as i64;
    Ok(Value::Number((sign * count) as f64))
}

#[cfg(test)]
mod tests;
