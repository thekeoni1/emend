//! Tests of the date functions (`specs/0064`, "Dates (P1)", and planning's
//! ruling A): each function, each argument rule, the two date systems, the
//! days around 29 February 1900, the date texts and the two refusal
//! classes. No corpus is read. The serials of 2020 and 2021 are the
//! calendar's: 2020-01-01 is 43831 in the 1900 system.

use super::*;
use crate::eval::tests::{Grid, NA, V, eval_in, show};

const NUM: &str = "#NUM!";

fn in_system(epoch: Epoch, text: &str) -> String {
    let mut grid = Grid {
        epoch: Some(epoch),
        ..Grid::default()
    }
    .with("", 1, 1, Value::Number(60.0))
    .with("", 2, 1, Value::Text("x".into()))
    .with("", 3, 1, Value::Number(43831.0))
    .with("", 4, 1, Value::Number(43833.0))
    .with("", 5, 1, Value::Error(ErrorValue::Div0))
    .with("", 6, 1, Value::Boolean(true));
    match eval_in(&mut grid, text) {
        Ok(v) => show(&v),
        Err(r) => format!("refused {}", r.class.key()),
    }
}

/// In the 1900 system; A1 60, A2 "x", A3 43831, A4 43833 (a Friday),
/// A5 #DIV/0!, A6 TRUE, A7 empty.
fn d(text: &str) -> String {
    in_system(Epoch::Y1900, text)
}

/// In the 1904 system, the same cells.
fn d4(text: &str) -> String {
    in_system(Epoch::Y1904, text)
}

#[test]
fn date_counts_from_the_first_of_the_month() {
    assert_eq!(d("DATE(2020,1,15)"), "43845");
    assert_eq!(d("DATE(1900,1,1)"), "1");
    assert_eq!(d("DATE(9999,12,31)"), "2958465");
    assert_eq!(d("DATE(2020,3,0)"), "43890");
    assert_eq!(d("DATE(2020,1,-1)"), "43829");
    assert_eq!(d("DATE(2020,1,46)"), "43876");
}

#[test]
fn date_rolls_months_over_into_years() {
    assert_eq!(d("DATE(2020,13,1)"), "44197");
    assert_eq!(d("DATE(2020,0,1)"), "43800");
    assert_eq!(d("DATE(2020,-11,1)"), "43466");
    assert_eq!(d("DATE(2020,25,1)"), d("DATE(2022,1,1)"));
}

#[test]
fn date_adds_1900_to_a_year_below_1900() {
    assert_eq!(d("DATE(99,1,1)"), "36161");
    assert_eq!(d("DATE(0,1,1)"), "1");
    assert_eq!(d("DATE(1899,12,31)"), d("DATE(3799,12,31)"));
    assert_eq!(d("DATE(-1,1,1)"), NUM);
    assert_eq!(d("DATE(10000,1,1)"), NUM);
}

#[test]
fn date_outside_the_serials_is_num() {
    assert_eq!(d("DATE(9999,12,32)"), NUM);
    assert_eq!(d("DATE(1900,1,0)"), "0");
    assert_eq!(d("DATE(1900,1,-1)"), NUM);
    assert_eq!(d("DATE(1900,0,31)"), "0");
    assert_eq!(d("DATE(1900,0,30)"), NUM);
    assert_eq!(d("DATE(2020,1,1E10)"), NUM);
    assert_eq!(d("DATE(2020,1E10,1)"), NUM);
}

#[test]
fn date_truncates_its_arguments_toward_zero() {
    assert_eq!(d("DATE(2020.9,1.9,15.9)"), "43845");
    // The month is taken down: month -0.5 is month -1, November 2019
    // (specs/0066 ruling J 7, round 2's R43a).
    assert_eq!(d("DATE(2020,-0.5,1)"), "43770");
    assert_eq!(d("DATE(2020,-1,1)"), "43770");
}

#[test]
fn the_days_around_29_february_1900() {
    assert_eq!(d("DATE(1900,2,28)"), "59");
    assert_eq!(d("DATE(1900,2,29)"), "60");
    assert_eq!(d("DATE(1900,3,1)"), "61");
    assert_eq!(d("DATE(1900,3,0)"), "60");
    for (serial, day, month) in [(59, 28, 2), (60, 29, 2), (61, 1, 3), (0, 0, 1), (1, 1, 1)] {
        assert_eq!(d(&format!("DAY({serial})")), day.to_string());
        assert_eq!(d(&format!("MONTH({serial})")), month.to_string());
        assert_eq!(d(&format!("YEAR({serial})")), "1900");
    }
    assert_eq!(d("WEEKDAY(59)"), "3");
    assert_eq!(d("WEEKDAY(60)"), "4");
    assert_eq!(d("WEEKDAY(61)"), "5");
}

#[test]
fn day_month_and_year() {
    assert_eq!(d("DAY(43845)"), "15");
    assert_eq!(d("MONTH(43845)"), "1");
    assert_eq!(d("YEAR(43845)"), "2020");
    assert_eq!(d("DAY(43845.99)"), "15");
    assert_eq!(d("DAY(2958465)"), "31");
    assert_eq!(d("YEAR(2958465)"), "9999");
    assert_eq!(d("DAY(2958466)"), NUM);
    assert_eq!(d("DAY(-1)"), NUM);
    assert_eq!(d("DAY(-0.1)"), NUM);
    // A day's last millisecond rounds to the next day.
    assert_eq!(d("DAY(43845.9999999999)"), "16");
}

#[test]
fn a_serial_argument_is_read_as_arithmetic_reads_it() {
    assert_eq!(d("DAY(A1)"), "29");
    assert_eq!(d("DAY(A7)"), "0");
    assert_eq!(d("DAY(A6)"), "1");
    assert_eq!(d("DAY(\"60\")"), "29");
    assert_eq!(d("DAY(A2)"), V);
    assert_eq!(d("DAY(A5)"), "#DIV/0!");
    // A date text is read as a date by the coercion from P2 (ruling F 7).
    assert_eq!(d("DAY(\"2020-01-15\")"), "15");
    assert_eq!(d("YEAR(\"15 Jan 2020\")"), "2020");
    assert_eq!(d("EDATE(\"2020-01-31\",1)"), "43890");
    assert_eq!(
        d("NETWORKDAYS(\"2020-01-01\",\"2020-01-31\",\"2020-01-01\")"),
        "22"
    );
    assert_eq!(d("DAY(\"1/2/2020\")"), "refused date_text_not_read");
    assert_eq!(
        d("NETWORKDAYS(1,10,\"1/2/2020\")"),
        "refused date_text_not_read"
    );
    // The first argument's error first.
    assert_eq!(d("DATE(NA(),A5,1)"), NA);
    assert_eq!(d("DATE(1,A5,NA())"), "#DIV/0!");
    assert_eq!(d("EDATE(A2,NA())"), V);
}

#[test]
fn an_area_gives_one_cell_where_one_value_is_needed() {
    let mut grid = Grid {
        own: Some((2, 5)),
        ..Grid::default()
    }
    .with("", 2, 1, Value::Number(43845.0));
    assert_eq!(show(&eval_in(&mut grid, "DAY(A1:A3)").unwrap()), "15");
    let mut grid = Grid::default();
    let r = eval_in(&mut grid, "DAY(A1:A3)").unwrap_err();
    assert_eq!(r.class, Class::Area);
}

#[test]
fn weekday_return_types() {
    // 2020-01-15 is a Wednesday.
    let w = |t: &str| d(&format!("WEEKDAY(43845{t})"));
    assert_eq!(w(""), "4");
    assert_eq!(w(",1"), "4");
    assert_eq!(w(",2"), "3");
    assert_eq!(w(",3"), "2");
    for (kind, n) in [
        (11, 3),
        (12, 2),
        (13, 1),
        (14, 7),
        (15, 6),
        (16, 5),
        (17, 4),
    ] {
        assert_eq!(w(&format!(",{kind}")), n.to_string(), "{kind}");
    }
    assert_eq!(w(",1.9"), "4");
    for kind in ["0", "4", "10", "18", "-1"] {
        assert_eq!(w(&format!(",{kind}")), NUM, "{kind}");
    }
    assert_eq!(d("WEEKDAY(1)"), "1");
    assert_eq!(d("WEEKDAY(0)"), "7");
    assert_eq!(d("WEEKDAY(-1)"), NUM);
    assert_eq!(d("WEEKDAY(43845,A2)"), V);
}

#[test]
fn edate_keeps_the_day_or_the_month_end() {
    assert_eq!(d("EDATE(43845,1)"), "43876");
    assert_eq!(d("EDATE(43845,-1)"), "43814");
    assert_eq!(d("EDATE(43845,0)"), "43845");
    assert_eq!(d("EDATE(43845,12)"), "44211");
    assert_eq!(d("EDATE(43845,1.9)"), "43876");
    assert_eq!(d("EDATE(43845,-1.9)"), "43814");
    assert_eq!(d("EDATE(DATE(2020,1,31),1)"), "43890");
    assert_eq!(d("EDATE(DATE(2021,1,31),1)"), "44255");
    assert_eq!(d("EDATE(DATE(2020,3,31),1)"), d("DATE(2020,4,30)"));
    assert_eq!(d("EDATE(43845.7,0)"), "43845");
    assert_eq!(d("EDATE(-1,1)"), NUM);
    assert_eq!(d("EDATE(2958465,1)"), NUM);
    assert_eq!(d("EDATE(1,-1)"), NUM);
}

/// Round 2 of part 6's check (specs/0066 ruling J 7): a boolean is
/// #VALUE!, written or from a cell (A6 is TRUE).
#[test]
fn edate_takes_a_boolean_as_value() {
    assert_eq!(d("EDATE(TRUE,1)"), V);
    assert_eq!(d("EDATE(FALSE,1)"), V);
    assert_eq!(d("EDATE(43845,TRUE)"), V);
    assert_eq!(d("EDATE(A6,0)"), V);
}

#[test]
fn eomonth_gives_the_last_day() {
    assert_eq!(d("EOMONTH(43845,0)"), "43861");
    assert_eq!(d("EOMONTH(43845,1)"), "43890");
    assert_eq!(d("EOMONTH(43845,-1)"), "43830");
    assert_eq!(d("EOMONTH(43845,13)"), d("DATE(2021,2,28)"));
    assert_eq!(d("EOMONTH(2958465,0)"), "2958465");
    assert_eq!(d("EOMONTH(2958465,1)"), NUM);
    assert_eq!(d("EOMONTH(-1,0)"), NUM);
}

#[test]
fn edate_and_eomonth_in_february_1900() {
    // Round 2 of part 6's check (specs/0066 ruling J 7): February 1900
    // has 28 days here; serial 0 is day 0 of January 1900 (F19t021,
    // F20t009, R45a, F20t010; F19t022, F19t023 agreed).
    assert_eq!(d("EOMONTH(DATE(1900,1,15),1)"), "59");
    assert_eq!(d("EDATE(DATE(1900,1,31),1)"), "59");
    assert_eq!(d("EDATE(60,1)"), "89");
    assert_eq!(d("EDATE(0,1)"), "31");
    assert_eq!(d("EOMONTH(0,0)"), "31");
    // In the 1904 system the 1900 calendar is not reached; 1904 is a leap
    // year.
    assert_eq!(d4("EOMONTH(0,1)"), d4("DATE(1904,2,29)"));
}

/// As for `EDATE` (ruling J 7).
#[test]
fn eomonth_takes_a_boolean_as_value() {
    assert_eq!(d("EOMONTH(TRUE,0)"), V);
    assert_eq!(d("EOMONTH(FALSE,1)"), V);
    assert_eq!(d("EOMONTH(FALSE,2)"), V);
    assert_eq!(d("EOMONTH(43845,TRUE)"), V);
    assert_eq!(d("EOMONTH(A6,0)"), V);
}

/// As for `EDATE` (ruling J 7): a start, an end or a holiday given as one
/// value.
#[test]
fn networkdays_takes_a_boolean_as_value() {
    assert_eq!(d("NETWORKDAYS(TRUE,7)"), V);
    assert_eq!(d("NETWORKDAYS(A6,7)"), V);
    assert_eq!(d("NETWORKDAYS(7,TRUE)"), V);
    assert_eq!(d("NETWORKDAYS(FALSE,TRUE)"), V);
    assert_eq!(d("NETWORKDAYS(43831,43861,TRUE)"), V);
    // Serials 1 to 7 are Sunday to Saturday as Excel counts them.
    assert_eq!(d("NETWORKDAYS(1,7)"), "5");
}

#[test]
fn networkdays_counts_monday_to_friday() {
    // January 2020: 31 days, 8 of them a Saturday or a Sunday.
    assert_eq!(d("NETWORKDAYS(43831,43861)"), "23");
    assert_eq!(d("NETWORKDAYS(43861,43831)"), "-23");
    assert_eq!(d("NETWORKDAYS(43831,43831)"), "1");
    // 2020-01-04 is a Saturday.
    assert_eq!(d("NETWORKDAYS(43834,43834)"), "0");
    assert_eq!(d("NETWORKDAYS(43834,43835)"), "0");
    assert_eq!(d("NETWORKDAYS(43831.9,43861.1)"), "23");
    for (start, end) in [(43830, 43900), (61, 1000), (100, 107), (2958400, 2958465)] {
        let by_hand = (start..=end)
            .filter(|&s| !matches!(day_of_week(s, Epoch::Y1900), 0 | 6))
            .count();
        assert_eq!(
            d(&format!("NETWORKDAYS({start},{end})")),
            by_hand.to_string(),
            "{start} {end}"
        );
    }
    assert_eq!(d("NETWORKDAYS(-1,5)"), NUM);
    assert_eq!(d("NETWORKDAYS(1,2958466)"), NUM);
    assert_eq!(d("NETWORKDAYS(A2,A5)"), V);
    assert_eq!(d("NETWORKDAYS(A5,A2)"), "#DIV/0!");
}

#[test]
fn networkdays_takes_holidays_as_an_area_or_a_value() {
    // A3 43831 (a Wednesday), A4 43833 (a Friday), A1 60.
    assert_eq!(d("NETWORKDAYS(43831,43861,43831)"), "22");
    assert_eq!(d("NETWORKDAYS(43831,43861,A3:A4)"), "21");
    assert_eq!(d("NETWORKDAYS(43831,43861,A3:A3)"), "22");
    // A union of areas is refused, as everywhere in the evaluator (the
    // same date twice is tried in an area below).
    assert_eq!(
        d("NETWORKDAYS(43831,43861,(A3,A3))"),
        "refused union_operator"
    );
    // A holiday outside the dates (A1, serial 60) is not counted, nor is
    // one on a Saturday (2020-01-04).
    assert_eq!(d("NETWORKDAYS(43831,43861,A1)"), "23");
    assert_eq!(d("NETWORKDAYS(43831,43861,43834)"), "23");
    assert_eq!(d("NETWORKDAYS(43861,43831,A3:A4)"), "-21");
    // An empty cell is skipped; a text or a boolean is #VALUE!; an error is
    // itself.
    assert_eq!(d("NETWORKDAYS(43831,43861,A3:A7)"), "#DIV/0!");
    assert_eq!(d("NETWORKDAYS(43831,43861,A6:A7)"), V);
    assert_eq!(d("NETWORKDAYS(43831,43861,A2:A4)"), V);
    assert_eq!(d("NETWORKDAYS(43831,43861,A7:A8)"), "23");
    assert_eq!(d("NETWORKDAYS(43831,43861,-1)"), NUM);
    assert_eq!(d("NETWORKDAYS(43831,43861,)"), "23");
}

#[test]
fn networkdays_holidays_duplicated_in_an_area() {
    let mut grid = Grid::default()
        .with("", 1, 1, Value::Number(43831.0))
        .with("", 2, 1, Value::Number(43831.0))
        .with("", 3, 1, Value::Number(43900.0));
    let v = eval_in(&mut grid, "NETWORKDAYS(43831,43861,A1:A3)").unwrap();
    assert_eq!(show(&v), "22");
}

#[test]
fn today_is_the_callers_date_or_refused() {
    let r = eval_in(&mut Grid::default(), "TODAY()+1").unwrap_err();
    assert_eq!(r.class, Class::TodayNotGiven);
    assert_eq!(r.class.key(), "today_not_given");
    // Refused where it is reached: an untaken branch is not.
    let v = eval_in(&mut Grid::default(), "IF(FALSE,TODAY(),1)").unwrap();
    assert_eq!(show(&v), "1");
    let mut grid = Grid {
        today: Some(45000.0),
        ..Grid::default()
    };
    assert_eq!(show(&eval_in(&mut grid, "TODAY()").unwrap()), "45000");
    assert_eq!(show(&eval_in(&mut grid, "YEAR(TODAY())").unwrap()), "2023");
    let r = eval_in(&mut grid, "TODAY(1)").unwrap_err();
    assert_eq!(r.class, Class::ArgumentCount);
}

#[test]
fn the_1904_system() {
    assert_eq!(d4("DATE(1904,1,1)"), "0");
    assert_eq!(d4("DATE(2020,1,15)"), "42383");
    assert_eq!(d4("DATE(1903,12,31)"), NUM);
    assert_eq!(d4("DATE(1900,2,29)"), NUM);
    assert_eq!(d4("DATE(9999,12,31)"), "2957003");
    assert_eq!(d4("DATE(9999,12,32)"), NUM);
    assert_eq!(d4("DATE(4,1,1)"), "0");
    assert_eq!(d4("DATE(104,1,1)"), d4("DATE(2004,1,1)"));
    assert_eq!(d4("DAY(0)"), "1");
    assert_eq!(d4("MONTH(0)"), "1");
    assert_eq!(d4("YEAR(0)"), "1904");
    assert_eq!(d4("DAY(60)"), "1");
    assert_eq!(d4("MONTH(60)"), "3");
    assert_eq!(d4("YEAR(2957003)"), "9999");
    assert_eq!(d4("YEAR(2957004)"), NUM);
    // 1904-01-01 is a Friday.
    assert_eq!(d4("WEEKDAY(0)"), "6");
    assert_eq!(d4("WEEKDAY(42383)"), "4");
    assert_eq!(d4("EDATE(42383,1)"), "42414");
    assert_eq!(d4("EOMONTH(42383,1)"), "42428");
    assert_eq!(d4("NETWORKDAYS(42369,42399)"), "23");
    assert_eq!(d4("DATEVALUE(\"2020-01-15\")"), "42383");
    assert_eq!(d4("DATEVALUE(\"1904-01-01\")"), "0");
    assert_eq!(d4("DATEVALUE(\"1900-02-29\")"), V);
    assert_eq!(d4("DATEVALUE(\"1903-12-31\")"), V);
}

#[test]
fn datevalue_reads_the_forms_that_mean_one_date() {
    for text in [
        "2020-01-15",
        "2020/01/15",
        "2020-1-15",
        "2020/1/15",
        "  2020-01-15  ",
        "15 January 2020",
        "15 jan 2020",
        "15-Jan-2020",
        "15-JANUARY-2020",
        "15  Jan  2020",
        "January 15, 2020",
        "Jan 15,2020",
        "jan 15, 2020",
        "January  15,  2020",
    ] {
        assert_eq!(d(&format!("DATEVALUE(\"{text}\")")), "43845", "{text}");
    }
    assert_eq!(d("DATEVALUE(\"1 May 2020\")"), d("DATE(2020,5,1)"));
    assert_eq!(d("DATEVALUE(\"Sep 30, 2020\")"), d("DATE(2020,9,30)"));
    assert_eq!(d("DATEVALUE(\"1900-01-01\")"), "1");
    assert_eq!(d("DATEVALUE(\"1900-02-28\")"), "59");
    assert_eq!(d("DATEVALUE(\"1900-02-29\")"), "60");
    assert_eq!(d("DATEVALUE(\"1900-03-01\")"), "61");
    assert_eq!(d("DATEVALUE(\"9999-12-31\")"), "2958465");
}

fn refused_as_not_read(text: &str) -> bool {
    match eval_in(&mut Grid::default(), &format!("DATEVALUE(\"{text}\")")) {
        Err(r) => r.class == Class::DateTextNotRead && r.class.key() == "date_text_not_read",
        Ok(_) => false,
    }
}

/// A text outside the forms read is refused when Excel may read it as a
/// date or a time (planning's ruling C 1): each case on both sides of its
/// line, the refused text first.
#[test]
fn datevalue_refuses_a_text_excel_may_read_as_a_date() {
    for (refused, not) in [
        // An ASCII digit. A day and a month name alone are a form read
        // since planning's ruling F; these hold a word more.
        ("Jan 5 x", "Jan x"),
        ("5 pm", "pm"),
        (":5", ":"),
        ("1 Jan x", "one Jan x"),
        // A month word: full, three letters, or sept.
        ("15 Jan x", "15 Jab x"),
        ("15 sep x", "15 se x"),
        ("15 Sept", "15 Septe"),
        ("15 September x", "15 Septembe x"),
        // A colon.
        ("10:", "10"),
        ("1:", "1;"),
        // A word am, pm, a or p.
        ("5 pm", "5 pn"),
        ("5 AM", "5 AN"),
        ("5 a", "5 b"),
        ("5 p", "5 q"),
        ("5PM", "5PMX"),
        // Two or more runs of digits.
        ("1 2", "12"),
        ("1.5", "15"),
        ("1-2", "12-"),
        ("1/15/2020", "1152020"),
    ] {
        assert!(refused_as_not_read(refused), "{refused:?}");
        assert_eq!(d(&format!("DATEVALUE(\"{not}\")")), V, "{not:?}");
    }
    // The orders the region decides, two-digit years, times and forms not
    // read.
    for text in [
        "1/15/2020",
        "15/1/2020",
        "15.01.2020",
        "01-15-20",
        "20-01-15",
        "1/15",
        "2020.01.15",
        "15 Jan 20",
        "15-Jan-20",
        "Jan 15, 20",
        "2020-01-15 10:00",
        "2020-01-15T10:00",
        "January 15, 2020 10:00",
        "2020-001-15",
        "2020-01-015",
        "2020-01/15",
        "15 Janu 2020",
        "15 Jan 202",
        "15 Jan 02020",
        "Jan 2020",
        "15 Jan x",
        "Jan-15-2020",
        "January 15 2020",
        "15 January, 2020",
        "1/2/3/4",
        "10:30",
        "3 PM",
    ] {
        assert!(refused_as_not_read(text), "{text:?}");
    }
    assert_eq!(
        text_to_date("1/2/2020", Epoch::Y1900, None),
        DateText::NotRead
    );
    assert_eq!(text_to_date("x", Epoch::Y1900, None), DateText::NotADate);
}

#[test]
fn datevalue_gives_value_for_anything_else() {
    // A text in a form read that names no day.
    for text in [
        "2020-02-30",
        "2021-02-29",
        "2020-13-01",
        "2020-00-10",
        "2020-01-00",
        "1899-12-31",
        "31 Apr 2020",
        "0 Jan 2020",
        "Feb 30, 2020",
    ] {
        assert_eq!(d(&format!("DATEVALUE(\"{text}\")")), V, "{text:?}");
    }
    // A text that cannot be a date: no digit, or one run of digits alone.
    for text in ["", "   ", "x", "2020", "12345", "Jan", "abc:def", "pm"] {
        assert_eq!(d(&format!("DATEVALUE(\"{text}\")")), V, "{text:?}");
    }
    // A value that is not a text.
    assert_eq!(d("DATEVALUE(43845)"), V);
    assert_eq!(d("DATEVALUE(TRUE)"), V);
    assert_eq!(d("DATEVALUE(A7)"), V);
    assert_eq!(d("DATEVALUE(A5)"), "#DIV/0!");
    assert_eq!(d("DATEVALUE(A2)"), V);
}

#[test]
fn argument_counts() {
    for text in [
        "DATE(1,2)",
        "DATE(1,2,3,4)",
        "DAY()",
        "WEEKDAY(1,2,3)",
        "EDATE(1)",
        "EOMONTH(1,2,3)",
        "NETWORKDAYS(1)",
        "NETWORKDAYS(1,2,3,4)",
        "DATEVALUE()",
    ] {
        assert_eq!(d(text), "refused argument_count", "{text}");
    }
}

#[test]
fn the_new_classes_are_in_the_one_list() {
    // P2's class follows them (`specs/0064` ruling F 4), then part 5's
    // cycle (`specs/0065` ruling I 5), then part 6's name_area
    // (`specs/0066` ruling G 5), then code_page_not_read (`specs/0069`
    // ruling A 2).
    assert_eq!(Class::ALL.len(), 18);
    assert_eq!(Class::ALL[12], Class::TodayNotGiven);
    assert_eq!(Class::ALL[13], Class::DateTextNotRead);
}

#[test]
fn the_date_functions_run_on_a_small_stack() {
    let run = || {
        let by_hand = (1..=2_958_465)
            .filter(|&s| !matches!(day_of_week(s, Epoch::Y1900), 0 | 6))
            .count();
        assert_eq!(d("NETWORKDAYS(1,2958465)"), by_hand.to_string());
        assert_eq!(d("EOMONTH(DATE(2020,1,15),1)"), "43890");
    };
    std::thread::Builder::new()
        .stack_size(64 * 1024)
        .spawn(run)
        .unwrap()
        .join()
        .unwrap();
}

/// A grid whose caller gives `today`.
fn on(today: f64) -> Grid {
    Grid {
        today: Some(today),
        ..Grid::default()
    }
}

/// Planning's ruling F: a day and a month name, in either order, with no
/// year, take today's year.
#[test]
fn a_day_and_a_month_name_take_todays_year() {
    // 15 January 2020 (a leap year) and 15 January 2021.
    let (y2020, y2021) = (43845.0, 44211.0);
    let at = |today: f64, text: &str| show(&eval_in(&mut on(today), text).unwrap());
    for text in [
        "1 Jan",
        "1Jan",
        "1  Jan",
        "1-Jan",
        "Jan 1",
        "Jan1",
        // Two spaces in each order (planning's ruling H 5), and three.
        "Jan  1",
        "Jan   1",
        "Jan-1",
        "1 January",
        "January 1",
        "jan 1",
        "01 JAN",
        "January-01",
    ] {
        assert_eq!(
            at(y2020, &format!("DATEVALUE(\"{text}\")")),
            "43831",
            "{text}"
        );
        assert_eq!(
            text_to_date(text, Epoch::Y1900, Some(y2020)),
            DateText::Serial(43831.0),
            "{text}"
        );
    }
    assert_eq!(
        at(y2021, "DATEVALUE(\"1 Jan\")"),
        at(y2021, "DATE(2021,1,1)")
    );
    assert_eq!(at(y2020, "\"Dec 31\"+0"), at(y2020, "DATE(2020,12,31)"));
    // 29 February in a leap year, and not in another.
    assert_eq!(
        at(y2020, "DATEVALUE(\"29 Feb\")"),
        at(y2020, "DATE(2020,2,29)")
    );
    assert_eq!(
        at(y2020, "DATEVALUE(\"Feb-29\")"),
        at(y2020, "DATE(2020,2,29)")
    );
    assert_eq!(
        text_to_date("29 Feb", Epoch::Y1900, Some(y2021)),
        DateText::NotRead
    );
    // A day not of the month, a day of three digits, a year, a space
    // beside a -, two -: not read, refused.
    for text in [
        "0 Jan", "32 Jan", "Feb 30", "Apr 31", "001 Jan", "Jan 2020", "1 - Jan", "1 -Jan",
        "Jan- 1", "1--Jan", "1 Jan x",
    ] {
        assert_eq!(
            text_to_date(text, Epoch::Y1900, Some(y2020)),
            DateText::NotRead,
            "{text}"
        );
        let r = eval_in(&mut on(y2020), &format!("DATEVALUE(\"{text}\")")).unwrap_err();
        assert_eq!(r.class, Class::DateTextNotRead, "{text}");
    }
    // In the 1904 system.
    assert_eq!(
        text_to_date("1 Jan", Epoch::Y1904, Some(42383.0)),
        DateText::Serial(42369.0)
    );
}

/// Planning's ruling F 2: with no today, a text in those forms is refused
/// as today_not_given by every reader.
#[test]
fn a_day_and_a_month_name_with_no_today_are_refused() {
    assert_eq!(
        text_to_date("1 Jan", Epoch::Y1900, None),
        DateText::TodayNotGiven
    );
    // A day no month holds is not read whatever today is.
    assert_eq!(
        text_to_date("32 Jan", Epoch::Y1900, None),
        DateText::NotRead
    );
    let mut grid = Grid::default().with("", 1, 1, Value::Number(43831.0)).with(
        "",
        2,
        1,
        Value::Number(43832.0),
    );
    for text in [
        "DATEVALUE(\"1 Jan\")",
        "\"Jan 1\"+0",
        "COUNTIF(A1:A2,\"<=1Jan\")",
        "SUMIF(A1:A2,\">Jan-1\")",
    ] {
        let r = eval_in(&mut grid, text).unwrap_err();
        assert_eq!(r.class, Class::TodayNotGiven, "{text}");
    }
    // With today given the criterion is a number criterion.
    grid.today = Some(43845.0);
    assert_eq!(
        show(&eval_in(&mut grid, "COUNTIF(A1:A2,\"<=1Jan\")").unwrap()),
        "1"
    );
    assert_eq!(
        show(&eval_in(&mut grid, "COUNTIF(A1:A2,\">Jan-1\")").unwrap()),
        "1"
    );
}
