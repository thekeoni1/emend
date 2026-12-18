# specs/0069 P2 design note: the 11 date and time functions

Written for planning's reading before any function code (ruling C 5).
P2's first commit, c6c4eb1, holds ruling C 2 and C 3 alone: CODE's doc
line and the added tests. emend-calc's 283 tests pass on both targets
after it. The asserts joined existing tests, so the count did not move.

[D] marks a rule from Microsoft's documentation of the function. [C]
marks a named choice: it is stated by a test, given a tagged case in P4,
and decided by part 4's Excel values.

## What the 11 share

- **Code.** All 11 go into `eval/dates.rs`, beside the ten of
  `specs/0064`, through its `apply`.
- **Arguments.** Each argument is one value: an area gives one cell by
  implicit intersection.
  - A serial or a number argument is read by `number`, the reader
    arithmetic uses, so a date text is its serial and a text Excel may
    read as a date that the reader does not read is refused as
    `date_text_not_read`.
  - An error argument is the result, the first argument's first.
  - A number that should be whole is truncated toward 0, as dates.rs's
    choice 1 has it.
- **Serials.** A serial is taken to the millisecond and its whole day by
  `whole_day`: below 0 or past the last serial (2958465 in the 1900
  system, 2957003 in the 1904) is `None`.
  - Each function below states what `None` gives. It is `#NUM!` where the
    documentation names no other error, as `DAY` and `WEEKDAY` give
    today.
  - The 1900 system keeps serial 0 (0 January 1900) and serial 60 (29
    February 1900). Days of the week follow the serial (`day_of_week`),
    as `WEEKDAY` does.
- **Both date systems** come through `Cells::date_system`. Every test of
  a date function runs in both systems where the result differs.
- **Refusal classes.** Only existing ones: `argument_count`, `area`,
  `date_text_not_read`, `today_not_given` (for `NOW`, below) and
  `function`. No new class is proposed.
- **Argument limits:**
  - `NOW` 0;
  - `HOUR`, `MINUTE`, `SECOND` 1;
  - `TIME` 3;
  - `TIMEVALUE` 1;
  - `DAYS360` 2 to 3;
  - `WORKDAY` 2 to 3;
  - `WEEKNUM` 1 to 2;
  - `YEARFRAC` 2 to 3;
  - `DATEDIF` 3.

## NOW: the caller's date and time

**The API today:**
- `recalc::recalculate(package, edits, today: Option<emend::dates::DateTime>)`.
- `DateTime` already holds the hour, minute, second and millisecond.
- recalc reads its serial in the workbook's system and floors it
  (recalc.rs 286), and gives it as `Cells::today() -> Option<f64>`.
- `TODAY` takes that. Without it, `TODAY` is refused as
  `today_not_given`.

**Proposal:**
- **`Cells::now(&self) -> Option<f64>`**, a new method with the default
  `None`: the caller's date and time as a serial, whole (not floored),
  taken to the millisecond. `NOW()` gives it. With `None` the formula is
  refused as `today_not_given`, `TODAY`'s class [the spec].
  - A new method with a default does not break the trait's implementers
    (`Cells` is public, emend-calc 0.3.0).
- **`recalculate` keeps its signature.** The one `DateTime` it is given
  is both:
  - `now()` is its serial unfloored;
  - `today()` is that serial floored, as now.
  - So when both are given they cannot disagree: `TODAY` reads the date
    of `NOW`'s instant. The parameter keeps its name `today`, and its doc
    says it is also `NOW`'s date and time.
  - The alternative, a second parameter, changes a published signature
    and is not proposed.
- **The forwarding implementations** of `Cells` that pass `today` on also
  pass `now` on:
  - in emend-calc: recalc.rs 1063, recalc/book.rs 366 (the workbook's
    cells, which hold the serial) and aggregate.rs 605 (the SUBTOTAL
    wrapper);
  - in calc-survey: compare.rs 598 and compare/whole.rs 540.
  - The survey's own `Cells` leaves `now` at `None` unless it gives
    `today`. If it gives `today` it gives no time, and `now` stays `None`
    there [C]. So `NOW` is refused under `today_not_given` in the survey,
    as P4's counts "with no date given" expect.

**Each place `NOW` is named today, and what changes:**
- recalc.rs `READS_OUTSIDE` (line 244), the functions whose call in a
  kept formula makes it fed by every edit:
  - `NOW` leaves it [the spec: "leaves the list of functions that keep a
    formula"];
  - `NOW` joins `RECALCULATED` (line 254) beside `OFFSET` and `TODAY`, so
    a formula that calls it is fed by every edit, as one that calls
    `TODAY` is [the spec];
  - recalc.rs's module doc (lines 19-24) changes to match.
  - recalc's tests that name `NOW` as kept are updated, and a test is
    added for a formula calling `NOW` being fed and computed with a date
    and time given, and refused without.
- **calc-survey**, unchanged by P2:
  - `analyse.rs` 20 and `main.rs` 164 list `NOW` among Excel's volatile
    functions. That is a fact about Excel, not about emend-calc, and it
    stays.
  - `compare/values.rs` 66, 115 and 501 count `values.differ.fn.NOW` for
    a cell that calls `TODAY` or `NOW`. That stays too.
  - P4's driver names each changed key (the spec).
- The `function` class no longer refuses `NOW`, because it is in
  `FUNCTIONS`.

## The functions

### `HOUR`, `MINUTE`, `SECOND(serial)`

- **Rule:** the hour (0 to 23), the minute or the second (0 to 59) of
  the serial's fraction of a day [D].
- **Rounding [C]:** the serial is taken to the millisecond (as
  `whole_day`), then to the nearest whole second, half up, and the parts
  are read from that.
  - A second's edge: 0.5 seconds rounds up, 0.499 down.
  - A serial just below a whole day (n + 0.99999999, under half a second
    short) rounds to the next day's 00:00:00, so `HOUR` gives 0 and
    `SECOND` 0.
  - The day part is not read, so the rounding never needs a day past the
    last serial. A serial within half a second of 2958466 is still
    `#NUM!` by the range test, which comes first.
- **Errors:** a serial below 0 or past the last day's end (the same range
  as `whole_day`) is `#NUM!` [C; the documentation names none].
  - A text that is a time ("10:30") is read by `number`, which refuses it
    as `date_text_not_read` today. P2 does not change `number` [C,
    tagged].
  - The alternative: let `number` read `TIMEVALUE`'s forms below, which
    changes arithmetic on such texts everywhere. Not proposed for P2.
- **Reuse:** the millisecond reading of `whole_day` (one helper,
  `seconds_of_day(serial) -> Option<i64>`).

### `TIME(hour, minute, second)`

- **Rule:** each argument truncated toward 0; the result is
  (hour x 3600 + minute x 60 + second) seconds, taken modulo one day, as
  a fraction of a day, so always below 1 [D: "Any value greater than 23
  will be divided by 24 and the remainder will be treated as the hour",
  and the same for minutes and seconds].
- **Errors:**
  - `#NUM!` for any argument above 32767 [D: each is "A number from 0
    (zero) to 32767"].
  - `#NUM!` when the total is below 0 [C]. Negative arguments whose total
    is not negative are taken, so `TIME(1,-30,0)` is 0.5 hours [C,
    tagged].

### `TIMEVALUE(text)`

**Rule:** the fraction of a day the time in a text names; a date before
the time is read and dropped [D: "Date information in time_text is
ignored"].

**The forms read [C], each meaning one time everywhere:**
- `h:mm` and `h:mm:ss`: the hour of 1 or 2 digits from 0 to 23, the
  minute and second of 2 digits from 00 to 59;
- the same followed by `AM` or `PM` (English, case ignored, with or
  without one space before it), the hour from 1 to 12; 12 AM is 0 hours
  and 12 PM is 12;
- either of those after a date text that `text_to_date` reads in one of
  its three full forms (year given), and one space.

**Refused as `date_text_not_read`:**
- fractions of a second (the decimal separator is the region's);
- an hour from 24 up;
- `h` with `AM` or `PM` and no `:mm`;
- a date in a form `text_to_date` refuses;
- any other text that `may_be_a_date` takes as possibly a date or a time
  (that test already holds `:`, `am` and `pm`).

**Errors:**
- a value that is not a text is `#VALUE!`, as `DATEVALUE` [D: time_text
  is "A text string"];
- a text that is no time (no digit, or not a time by `may_be_a_date`) is
  `#VALUE!` [D];
- a minute or second from 60 up in a form read is `#VALUE!` [C].

**Reuse:** `text_to_date` for the date part, and `may_be_a_date` for
what is refused.

### `DAYS360(start, end, method)`

**Rule:** the days between two dates on a year of twelve 30-day months
[D]. `method` FALSE (the default) is the U.S. (NASD) method, TRUE the
European. A boolean or a number is read as a logical.

- **European** [D]: a start or an end on the 31st becomes the 30th.
- **U.S.** [D in part, C at February's end]:
  - A start on the last day of its month becomes the 30th; that includes
    28 or 29 February.
  - An end on the 31st becomes the 30th when the start (after the step
    above) is the 30th or the 31st. Otherwise it stays 31, which counts
    the same as the 1st of the next month, as documented.
  - **February's end as the END date is not changed [C, tagged].** Under
    the documented sentence ("the ending date is the last day of a
    month"), 28 February would become 1 March. Excel is widely reported
    to change only a 31st, so `DAYS360(DATE(2021,1,15),DATE(2021,2,28))`
    is 43, not 46. Part 4 decides; one tagged case at each of these.
- **The 1900 system:** serial 60 (29 February 1900) is that February's
  last day, and serial 0 is day 0 of January [C].
- **Result:** (y2 - y1) x 360 + (m2 - m1) x 30 + (d2 - d1), negative when
  the end is before the start [D].
- **Errors:** a serial out of range is `#NUM!` [C; the documentation
  names `#VALUE!` for neither].
- **Reuse:** `whole_day`, `civil`, `month_days`.

### `WORKDAY(start, days, holidays)`

**Rule:** the date `days` working days (Monday to Friday, less the
holidays) after `start`, before it when `days` is negative; `days` is
truncated [D].

**Edge cases [C, each tagged]:**
- **0 days** gives the start itself, even on a weekend or a holiday. That
  is the documented arithmetic: no day is counted.
- **A start on a weekend** with 1 day gives the next working day: the
  start itself is never counted, so Saturday with 1 is Monday.
- **A negative count** moves back the same way, so Monday with -1 is the
  Friday before.

**Holidays** are read as `NETWORKDAYS` reads them (shared code, the
`take` closure moved into a helper): an area or one value, a text or
boolean in an area `#VALUE!`, empty cells skipped, a holiday out of range
`#NUM!`.

**Cost:** never a day-by-day walk over `days`.
- Whole weeks are jumped (5 working days a week).
- The remainder is walked (at most 6 days).
- Then each holiday that falls on a working day between the start and
  the result moves the result one more working day. The holidays are
  sorted and taken in order, so the cost is the holidays' count.
- A `days` whose result would pass the last serial (or 0) by whole weeks
  alone is `#NUM!` before any walk, so `WORKDAY(1,1E308)` costs nothing.

**Errors:**
- a start out of range is `#NUM!` [D: "If start_date plus days yields an
  invalid date, WORKDAY returns #NUM!"];
- a result out of range is `#NUM!` [D];
- a boolean argument is `#VALUE!`, as `NETWORKDAYS` gives (ruling J 7
  read it there) [C for `WORKDAY`].

**Reuse:** `network_days`' holiday reading and `day_of_week`.

### `WEEKNUM(serial, type)`

**Rule:** the week number of the date [D].
- Types 1 (the default; weeks begin Sunday), 2 (Monday) and 11 to 17
  (Monday to Sunday): week 1 is the week holding 1 January, and the
  number is ((the day of the year + the weekday offset of 1 January) / 7)
  rounded up [D, "System 1"].
- **Type 21** is the ISO week [D, "System 2"]: weeks begin Monday, and
  week 1 is the week holding the year's first Thursday. A date in late
  December may be week 1 of the next year, and a date in early January
  week 52 or 53 of the year before.
- **The 1900 system before 1 March 1900:** the day of the week follows
  the serial (`day_of_week`) and the day of the year follows `civil`'s
  (1900, 1, 0) and (1900, 2, 29), as `WEEKDAY` does [C, tagged].

**Errors [D]:** a type not in that list (0, 3, 10, 18, 20, 22, 1E308) is
`#NUM!` ("If Return_type is out of the range specified in the table
above, a #NUM! error is returned"); a serial out of range is `#NUM!`
("If Serial_number is out of range for the current date base value, a
#NUM! error is returned"). The type is truncated first [C].

**Reuse:** `whole_day`, `civil`, `day_of_week`, `first_of_month`.

### `YEARFRAC(start, end, basis)`

**Rule:** the fraction of a year between two dates by the basis's day
count; start and end are taken in order, so the result is never
negative [C: `YEARFRAC(b, a)` = `YEARFRAC(a, b)`]. The basis is
truncated.

**The bases:**
- **0**, U.S. 30/360: `DAYS360`'s U.S. day count / 360, with one
  difference that is a choice [C, tagged]. When the start and the end
  are both the last day of February, the end too becomes the 30th, as
  the NASD rule has it.
- **1**, actual/actual, which has no documented formula. The one used
  [C, tagged]:
  - when the end is at most one year after the start (the same month
    and day of the next year, or before):
    - the denominator is 366 when the span holds a 29 February, or
      when start and end are in one leap year;
    - otherwise it is 365;
  - otherwise the denominator is the average year length over the years
    spanned: the days from 1 January of the start's year to 1 January of
    the year after the end's, divided by the number of those years;
  - the numerator is the actual days.
  - This is the formula widely reported to match Excel's results. Part 4
    decides with cases in a leap year, across a 29 February, and across
    several years.
- **2**, actual/360; **3**, actual/365 [D].
- **4**, European 30/360: `DAYS360(start, end, TRUE)` / 360 [D].

**Errors [D]:** a basis below 0 or above 4 is `#NUM!`; a start or end that
is not a valid date is `#VALUE!` ("If start_date or end_date are not
valid dates, YEARFRAC returns the #VALUE! error value"). So here a serial
out of range is `#VALUE!`, not `#NUM!` [D, followed].

**Reuse:** the `DAYS360` helper with a flag for the both-February case,
`whole_day`, `civil`.

### `DATEDIF(start, end, unit)`

**In the standard's list:** yes, as the tool has it. ref-survey's list
of ECMA-376 Part 1, 18.17.7 holds `DATEDIF` (tools/ref-survey/src/
functions.rs line 85). That list was written from memory (its doc says
so) and Milestone 11 checks it against the standard. Microsoft documents
`DATEDIF` as a function kept for Lotus compatibility.

**Rule:** the whole years (`Y`), whole months (`M`) or days (`D`) from
`start` to `end` [D]. `MD`, `YM` and `YD` are the days ignoring months
and years, the months ignoring years, and the days ignoring years [D].
The unit is read case ignored [C].

- **`Y` and `M`:** a year or month counts when the end's month and day
  (or day) reach the start's. A start on 31 January to an end on 28
  February is 0 months [D's arithmetic].
- **`MD` [C, tagged]:** the end's day less the start's day when that is
  not negative. Otherwise the days of the month before the end's month,
  less the start's day, plus the end's day.
  - Microsoft's documentation warns that `MD` "may result in a negative
    number, a zero, or an inaccurate result". The formula above is the
    one Excel is widely reported to use.
  - It can be negative: a start on 31 January to an end on 1 March in a
    non-leap year gives 28 - 31 + 1 = -2. It is returned as computed.
- **`YD` [C, tagged]:** the start moved to the end's year, or to the
  year before when that falls after the end; then the days to the end.
  A start on 29 February moved to a year with no 29 February becomes 1
  March [C].
- **`YM`:** whole months, ignoring years [D].

**Errors [D]:** a start after the end is `#NUM!` ("If the start_date is
greater than the end_date, the result will be #NUM!"); a unit not among
the six (or empty) is `#NUM!` [C, as Excel is reported]; a serial out of
range is `#NUM!` [C].

**Reuse:** `whole_day`, `civil`, `month_days`, `first_of_month`.

## Tests (both targets, both date systems where they differ)

- **Each function:** each rule and each error, at and on each side of
  each boundary:
  - TIME's 32767;
  - HOUR/MINUTE/SECOND at 0.5 s, 0.499 s, a serial 1 ms below a whole
    day, and the last serial's end;
  - WEEKNUM's types 0, 1, 2, 3, 10, 11, 17, 18, 20, 21 and 22;
  - YEARFRAC's bases -1, 0, 4 and 5;
  - DATEDIF's six units, a seventh unit, and the start after the end;
  - WORKDAY 0, 1, -1 from a Saturday, a Sunday and a holiday, and
    1E308/-1E308;
  - DAYS360 at each end of February in both methods.
- **Written values against values read from cells**, an error argument
  in each place, and the argument counts at each side.
- **NOW:**
  - given and not given;
  - `TODAY` equal to the floor of `NOW` when the one `DateTime` is
    given;
  - recalc: a formula calling `NOW` is fed by every edit and computed
    with a date and time given, and refused under `today_not_given`
    without; `NOW` is no longer in the kept list.
- **ISO weeks:** 29 December to 4 January across several years, both
  ways.

## The named choices, for P4's tags

1. HOUR, MINUTE and SECOND round to the nearest second, half up, after
   the millisecond; a serial under half a second below a whole day reads
   as 00:00:00.
2. A time text in a number argument (`HOUR("10:30")`) stays refused as
   `date_text_not_read`.
3. TIME with negative arguments whose total is not negative.
4. TIMEVALUE's forms, the hour from 24 refused, and a minute or second
   from 60 up as `#VALUE!`.
5. DAYS360 U.S. leaves an END on February's last day unchanged.
6. DAYS360 and DATEDIF give `#NUM!` for a serial out of range; YEARFRAC
   gives `#VALUE!` (documented).
7. WORKDAY with 0 days, from a weekend, a negative count; a boolean
   argument as `#VALUE!`.
8. WEEKNUM before 1 March 1900.
9. YEARFRAC is never negative; basis 0's both-February rule; basis 1's
   formula.
10. DATEDIF MD's formula, including a negative result; YD's 29 February;
    the unit read case ignored; an unknown unit as `#NUM!`.
11. NOW refused without a date and time; the survey gives none.

## For P4 (stated now, the spec asks)

`NOW` and `TODAY` cases get one fixed, fictional date and time on both
sides. LibreOffice has no way to set its clock through the pinned
image's route. So such cases are compared by their parts alone:
- a cell `INT(NOW())-TODAY()` (0 on both sides);
- `NOW()-TODAY()` between 0 and 1;
- every other date function's case written with `DATE` and `TIME`
  literals, not `NOW`.

This note proposes no clock setting.

## Not in P2

Lookup (P3), the reference run (P4). No document sentence.
