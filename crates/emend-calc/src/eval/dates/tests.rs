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
    // ruling A 2), then iteration_not_settled (`specs/0070` ruling A 5;
    // reference_style_not_read went before it, `specs/0076` ruling Q 5), then
    // computed_criterion (its ruling F 3), then split_character
    // (`specs/0071` ruling L 1), then lookup_not_computed (`specs/0074`
    // ruling H 2).
    assert_eq!(Class::ALL.len(), 22);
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

// specs/0069 P2: the eleven of date and time and planning's ruling D.

const D0: &str = "#DIV/0!";

/// A grid whose caller gives `now` and, floored, `today`.
fn at_now(now: f64) -> Grid {
    Grid {
        today: Some(now.floor()),
        now: Some(now),
        ..Grid::default()
    }
}

#[test]
fn now_is_the_callers_date_and_time_and_today_its_date() {
    let v = |text: &str| show(&eval_in(&mut at_now(46369.395833333336), text).unwrap());
    assert_eq!(v("NOW()=46369.395833333336"), "TRUE");
    assert_eq!(v("INT(NOW())-TODAY()"), "0");
    assert_eq!(v("NOW()>=TODAY()"), "TRUE");
    assert_eq!(v("NOW()-TODAY()<1"), "TRUE");
    assert_eq!(v("HOUR(NOW())"), "9");
    assert_eq!(v("MINUTE(NOW())"), "30");
    // Not given: refused under TODAY's class (ruling D 1).
    assert_eq!(d("NOW()"), "refused today_not_given");
    assert_eq!(d("1+NOW()"), "refused today_not_given");
    let mut today_alone = Grid {
        today: Some(46369.0),
        ..Grid::default()
    };
    assert_eq!(
        eval_in(&mut today_alone, "NOW()").unwrap_err().class,
        Class::TodayNotGiven
    );
    assert_eq!(d("NOW(1)"), "refused argument_count");
    // Ruling F 2: in the 1904 system NOW gives the caller's serial of
    // that system as it is given.
    let mut in_1904 = Grid {
        epoch: Some(Epoch::Y1904),
        ..at_now(44907.395833333336)
    };
    let v = |grid: &mut Grid, text: &str| show(&eval_in(grid, text).unwrap());
    assert_eq!(v(&mut in_1904, "NOW()=44907.395833333336"), "TRUE");
    assert_eq!(v(&mut in_1904, "INT(NOW())-TODAY()"), "0");
    assert_eq!(v(&mut in_1904, "YEAR(NOW())"), "2026");
    assert_eq!(v(&mut in_1904, "HOUR(NOW())"), "9");
    let mut not_given = Grid {
        epoch: Some(Epoch::Y1904),
        ..Grid::default()
    };
    assert_eq!(
        eval_in(&mut not_given, "NOW()").unwrap_err().class,
        Class::TodayNotGiven
    );
}

#[test]
fn hour_minute_and_second_round_to_the_nearest_second() {
    assert_eq!(d("HOUR(0.5)"), "12");
    assert_eq!(d("MINUTE(0.5)"), "0");
    assert_eq!(d("HOUR(43831.75)"), "18");
    assert_eq!(d("MINUTE(15/1440)"), "15");
    assert_eq!(d("SECOND(1/86400)"), "1");
    // Half a second up, less down (choice 1).
    assert_eq!(d("SECOND(0.5/86400)"), "1");
    assert_eq!(d("SECOND(0.499/86400)"), "0");
    // Under half a second below a whole day is the next day's 00:00:00.
    assert_eq!(d("HOUR(1-0.4/86400)"), "0");
    assert_eq!(d("SECOND(1-0.4/86400)"), "0");
    assert_eq!(d("HOUR(1-0.6/86400)"), "23");
    assert_eq!(d("MINUTE(1-0.6/86400)"), "59");
    assert_eq!(d("SECOND(1-0.6/86400)"), "59");
    assert_eq!(d("HOUR(2958465.99)"), "23");
    assert_eq!(d("HOUR(-0.1)"), NUM);
    assert_eq!(d("HOUR(2958466)"), NUM);
    assert_eq!(d("MINUTE(1E308)"), NUM);
    assert_eq!(d("SECOND(-1E308)"), NUM);
    // Ruling F 1: each of the three at both ends.
    assert_eq!(d("HOUR(1E308)"), NUM);
    assert_eq!(d("HOUR(-1E308)"), NUM);
    assert_eq!(d("MINUTE(-1E308)"), NUM);
    assert_eq!(d("SECOND(1E308)"), NUM);
    assert_eq!(d("HOUR(A6)"), "0");
    assert_eq!(d("HOUR(A5)"), D0);
    assert_eq!(d("HOUR(A2)"), V);
    assert_eq!(d4("HOUR(2957003.5)"), "12");
    assert_eq!(d4("HOUR(2957004)"), NUM);
}

#[test]
fn time_rolls_over_and_stops_at_32767() {
    assert_eq!(d("TIME(12,0,0)"), "0.5");
    assert_eq!(d("TIME(0,0,0)"), "0");
    assert_eq!(d("TIME(24,0,0)"), "0");
    assert_eq!(d("TIME(25,0,0)=TIME(1,0,0)"), "TRUE");
    assert_eq!(d("TIME(0,90,0)=TIME(1,30,0)"), "TRUE");
    assert_eq!(d("TIME(1.9,0,0)=TIME(1,0,0)"), "TRUE");
    assert_eq!(d("TIME(32767,0,0)=TIME(7,0,0)"), "TRUE");
    assert_eq!(d("TIME(0,0,32767)=TIME(9,6,7)"), "TRUE");
    assert_eq!(d("TIME(32768,0,0)"), NUM);
    assert_eq!(d("TIME(0,32768,0)"), NUM);
    assert_eq!(d("TIME(0,0,32768)"), NUM);
    // Negative parts with a total not below 0 (choice 3).
    assert_eq!(d("TIME(1,-30,0)=TIME(0,30,0)"), "TRUE");
    assert_eq!(d("TIME(0,-1,0)"), NUM);
    assert_eq!(d("TIME(1E308,0,0)"), NUM);
    assert_eq!(d("TIME(-1E308,0,0)"), NUM);
    assert_eq!(d("TIME(0,1E308,0)"), NUM);
    assert_eq!(d("TIME(0,-1E308,0)"), NUM);
    assert_eq!(d("TIME(0,0,1E308)"), NUM);
    assert_eq!(d("TIME(0,0,-1E308)"), NUM);
    assert_eq!(d("TIME(#N/A,1/0,0)"), NA);
    assert_eq!(d("TIME(1,2)"), "refused argument_count");
}

#[test]
fn timevalue_reads_the_forms_that_mean_one_time() {
    assert_eq!(d("TIMEVALUE(\"12:00\")"), "0.5");
    assert_eq!(d("TIMEVALUE(\"12:00:00\")"), "0.5");
    assert_eq!(d("TIMEVALUE(\" 6:00 PM \")"), "0.75");
    assert_eq!(d("TIMEVALUE(\"6:00PM\")"), "0.75");
    assert_eq!(d("TIMEVALUE(\"6:00 pm\")"), "0.75");
    assert_eq!(d("TIMEVALUE(\"12:00 AM\")"), "0");
    assert_eq!(d("TIMEVALUE(\"12:00 PM\")"), "0.5");
    assert_eq!(d("TIMEVALUE(\"23:59:59\")=TIME(23,59,59)"), "TRUE");
    // A date before the time is dropped.
    assert_eq!(d("TIMEVALUE(\"2020-01-15 12:00\")"), "0.5");
    assert_eq!(d("TIMEVALUE(\"15 January 2020 6:00 PM\")"), "0.75");
    assert_eq!(d("TIMEVALUE(\"Jan 15, 2020 6:00:00 AM\")"), "0.25");
    // Refused (choice 4).
    for text in [
        // Two parts past their ranges, and one past what is read.
        "24:60",
        "99:99",
        "24:60:00",
        "100:00",
        "12:100",
        // A second from 60 (specs/0076 ruling Q 2).
        "12:00:60",
        "12:00:99",
        "24:00:60",
        "12:60 PM",
        "24:00 AM",
        "2020-01-15 12:00:60",
        "12:00:00.5",
        "13:00 PM",
        "0:30 AM",
        "6 PM",
        "1/2/2020 12:00",
        "12:5",
    ] {
        assert_eq!(
            d(&format!("TIMEVALUE(\"{text}\")")),
            "refused date_text_not_read",
            "{text}"
        );
    }
    assert_eq!(d("TIMEVALUE(\"2020-02-30 12:00\")"), V);
    assert_eq!(d("TIMEVALUE(\"abc\")"), V);
    assert_eq!(d("TIMEVALUE(0.5)"), V);
    assert_eq!(d("TIMEVALUE(A6)"), V);
    assert_eq!(d("TIMEVALUE(A5)"), D0);
    assert_eq!(d4("TIMEVALUE(\"2020-01-15 18:00\")"), "0.75");
    assert_eq!(d("TIMEVALUE()"), "refused argument_count");
}

#[test]
fn timevalue_takes_the_whole_of_an_hour_or_a_minute_past_its_range_modulo_a_day() {
    // specs/0076 ruling Q 2: 24:00 and 10:60 as Excel gave them, the others by
    // the same rule.
    for (text, want) in [
        ("24:00", "0"),
        ("24:00:00", "0"),
        ("10:60", "0.458333333333333"),
        ("23:60", "0"),
        ("23:99:59", "0.0277662037037037"),
        ("25:30", "0.0625"),
        ("99:00", "0.125"),
        ("99:59:59", "0.166655092592593"),
        ("0:99", "0.06875"),
        ("2020-01-15 24:00", "0"),
        ("2020-01-15 12:60", "0.541666666666667"),
    ] {
        assert_eq!(d(&format!("TIMEVALUE(\"{text}\")")), want, "{text}");
    }
}

#[test]
fn hour_minute_and_second_of_a_time_text_are_its_parts() {
    // specs/0076 ruling Q 3; hour-6 is Excel's 10.
    for (text, want) in [
        ("10:30", "10,30,0"),
        ("0:00", "0,0,0"),
        ("9:05:07", "9,5,7"),
        ("09:05", "9,5,0"),
        ("23:59:59", "23,59,59"),
        (" 6:45 PM ", "18,45,0"),
        ("12:00 AM", "0,0,0"),
        ("12:01:02pm", "12,1,2"),
        ("2020-01-15 18:20:21", "18,20,21"),
        ("Jan 15, 2020 6:00:30 AM", "6,0,30"),
        // As before: a number, a date.
        ("0.5", "12,0,0"),
        ("2020-01-15", "0,0,0"),
    ] {
        let call = format!("HOUR(\"{text}\")&\",\"&MINUTE(\"{text}\")&\",\"&SECOND(\"{text}\")");
        assert_eq!(d(&call), format!("\"{want}\""), "{text}");
    }
    // A part past its range, which TIMEVALUE takes, and the forms it does not.
    for text in [
        "24:00",
        "10:60",
        "24:60",
        "10:30:60",
        "2020-01-15 24:00",
        "6 PM",
        "12:5",
    ] {
        for f in ["HOUR", "MINUTE", "SECOND"] {
            assert_eq!(
                d(&format!("{f}(\"{text}\")")),
                "refused date_text_not_read",
                "{f} {text}"
            );
        }
    }
    assert_eq!(d("HOUR(\"abc\")"), V);
    assert_eq!(d("SECOND(\"\")"), V);
}

#[test]
fn every_second_of_a_day_as_a_text_gives_its_parts_and_its_fraction() {
    for sec in 0..86_400_i64 {
        let (h, m, s) = (sec / 3600, sec % 3600 / 60, sec % 60);
        let text = format!("{h}:{m:02}:{s:02}");
        let TimeText::Seconds(got, true) = time_value(&text, Epoch::Y1900) else {
            panic!("{text}");
        };
        assert_eq!(got, sec, "{text}");
        let part = |f| part_of_day(f, got);
        assert_eq!(part(Function::Hour), Value::Number(h as f64));
        assert_eq!(part(Function::Minute), Value::Number(m as f64));
        assert_eq!(part(Function::Second), Value::Number(s as f64));
    }
}

#[test]
fn no_other_reader_takes_a_time_text() {
    // specs/0076 ruling Q 4: what each did, it does.
    for text in [
        "\"10:30\"+0",
        "-\"10:30\"",
        "\"10:30\"%",
        "ABS(\"10:30\")",
        "SUM(\"10:30\")",
        "VALUE(\"10:30\")",
        "DATEVALUE(\"10:30\")",
        "_xlfn.DAYS(\"10:30\",0)",
        "DAY(\"10:30\")",
        "WEEKDAY(\"10:30\")",
        "TIME(\"10:30\",0,0)",
        "EDATE(\"10:30\",1)",
        "NETWORKDAYS(\"10:30\",5)",
        "WORKDAY(5,1,\"10:30\")",
        "COUNTIF(A1:A3,\"10:30\")",
    ] {
        assert_eq!(d(text), "refused date_text_not_read", "{text}");
    }
    assert_eq!(d("\"10:30\"=0.4375"), "FALSE");
    assert_eq!(d("\"10:30\"=\"10:30\""), "TRUE");
    assert_eq!(d("ISNUMBER(MATCH(0.4375,\"10:30\",0))"), "FALSE");
}

#[test]
fn days360_at_the_ends_of_february_in_both_methods() {
    let us = |a: &str, b: &str| d(&format!("DAYS360(DATE({a}),DATE({b}))"));
    let eu = |a: &str, b: &str| d(&format!("DAYS360(DATE({a}),DATE({b}),TRUE)"));
    // An end on February's last day is unchanged (choice 5).
    assert_eq!(us("2021,1,15", "2021,2,28"), "43");
    assert_eq!(us("2021,2,28", "2021,3,31"), "30");
    assert_eq!(us("2021,1,31", "2021,3,31"), "60");
    assert_eq!(us("2021,1,15", "2021,3,31"), "76");
    assert_eq!(us("2020,2,29", "2021,2,28"), "358");
    assert_eq!(us("2020,2,28", "2020,3,1"), "3");
    assert_eq!(us("2021,3,1", "2021,1,1"), "-60");
    assert_eq!(eu("2021,1,31", "2021,3,31"), "60");
    assert_eq!(eu("2021,1,15", "2021,3,31"), "75");
    assert_eq!(eu("2021,2,28", "2021,3,31"), "32");
    assert_eq!(d("DAYS360(DATE(2021,1,15),DATE(2021,3,31),1)"), "75");
    assert_eq!(d("DAYS360(DATE(2021,1,15),DATE(2021,3,31),1E308)"), "75");
    assert_eq!(d("DAYS360(DATE(2021,1,15),DATE(2021,3,31),-1E308)"), "75");
    // 29 February 1900 is that February's last day.
    assert_eq!(d("DAYS360(60,61)"), "1");
    assert_eq!(d("DAYS360(59,61)"), "3");
    assert_eq!(d("DAYS360(-1,1)"), NUM);
    assert_eq!(d("DAYS360(1,1E308)"), NUM);
    assert_eq!(d("DAYS360(-1E308,1)"), NUM);
    // Ruling F 1: the start and the end each at both ends.
    assert_eq!(d("DAYS360(1E308,1)"), NUM);
    assert_eq!(d("DAYS360(1,-1E308)"), NUM);
    assert_eq!(d("DAYS360(A5,#N/A)"), D0);
    assert_eq!(d4("DAYS360(DATE(2021,1,15),DATE(2021,2,28))"), "43");
    assert_eq!(d("DAYS360(1)"), "refused argument_count");
    assert_eq!(d("DAYS360(1,2,3,4)"), "refused argument_count");
}

#[test]
fn workday_counts_working_days_without_a_walk() {
    // 43833 is Friday 3 January 2020; 43834 and 43835 the weekend.
    assert_eq!(d("WORKDAY(43833,1)"), "43836");
    assert_eq!(d("WORKDAY(43833,5)"), "43840");
    assert_eq!(d("WORKDAY(43833,6)"), "43843");
    assert_eq!(d("WORKDAY(43833,10)"), "43847");
    assert_eq!(d("WORKDAY(43836,-1)"), "43833");
    assert_eq!(d("WORKDAY(43833,1.9)"), "43836");
    // 0 days, a weekend start, a negative count (choice 7).
    assert_eq!(d("WORKDAY(43833,0)"), "43833");
    assert_eq!(d("WORKDAY(43834,0)"), "43834");
    assert_eq!(d("WORKDAY(43834,1)"), "43836");
    assert_eq!(d("WORKDAY(43835,1)"), "43836");
    assert_eq!(d("WORKDAY(43834,5)"), "43840");
    assert_eq!(d("WORKDAY(43834,-1)"), "43833");
    // Holidays: A3:A4 are Wednesday 1 and Friday 3 January 2020.
    assert_eq!(d("WORKDAY(43833,1,43836)"), "43837");
    assert_eq!(d("WORKDAY(43830,3,A3:A4)"), "43837");
    assert_eq!(d("WORKDAY(43837,-3,A3:A4)"), "43830");
    assert_eq!(d("WORKDAY(43831,1,A3:A4)"), "43832");
    assert_eq!(d("WORKDAY(43833,1,43834)"), "43836");
    assert_eq!(d("WORKDAY(43833,0,43833)"), "43833");
    // A count of any size costs no walk (ruling D 4).
    assert_eq!(d("WORKDAY(1,2000000)"), "2799999");
    assert_eq!(d("WORKDAY(43833,1E308)"), NUM);
    assert_eq!(d("WORKDAY(43833,-1E308)"), NUM);
    assert_eq!(d("WORKDAY(1E308,1)"), NUM);
    assert_eq!(d("WORKDAY(-1E308,1)"), NUM);
    assert_eq!(d("WORKDAY(43833,1,1E308)"), NUM);
    assert_eq!(d("WORKDAY(43833,1,-1E308)"), NUM);
    assert_eq!(d("WORKDAY(2958465,1)"), NUM);
    assert_eq!(d("WORKDAY(1,-1)"), NUM);
    // A boolean is #VALUE! (choice 7).
    assert_eq!(d("WORKDAY(TRUE,1)"), V);
    assert_eq!(d("WORKDAY(43833,TRUE)"), V);
    assert_eq!(d("WORKDAY(43833,1,TRUE)"), V);
    assert_eq!(d("WORKDAY(A5,#N/A)"), D0);
    assert_eq!(d("WORKDAY(43833,1,A1:A2)"), V);
    assert_eq!(d4("WORKDAY(DATE(2020,1,3),1)"), d4("DATE(2020,1,6)"));
    assert_eq!(d("WORKDAY(1)"), "refused argument_count");
}

#[test]
fn weeknum_by_its_return_types_and_the_iso_week() {
    let w = |date: &str, kind: &str| d(&format!("WEEKNUM(DATE({date}){kind})"));
    assert_eq!(w("2020,1,1", ""), "1");
    assert_eq!(w("2020,1,4", ""), "1");
    assert_eq!(w("2020,1,5", ""), "2");
    assert_eq!(w("2020,1,5", ",17"), "2");
    assert_eq!(w("2020,1,5", ",2"), "1");
    assert_eq!(w("2020,1,6", ",2"), "2");
    assert_eq!(w("2020,1,6", ",11"), "2");
    assert_eq!(w("2020,1,6", ",12"), "1");
    assert_eq!(w("2020,1,7", ",12"), "2");
    assert_eq!(w("2020,12,31", ""), "53");
    assert_eq!(w("2020,1,5", ",1.9"), "2");
    // ISO weeks across the year's ends.
    assert_eq!(w("2020,1,1", ",21"), "1");
    assert_eq!(w("2021,1,1", ",21"), "53");
    assert_eq!(w("2019,12,30", ",21"), "1");
    assert_eq!(w("2026,12,31", ",21"), "53");
    assert_eq!(w("2027,1,3", ",21"), "53");
    assert_eq!(w("2015,12,31", ",21"), "53");
    for kind in ["0", "3", "10", "18", "20", "22", "1E308", "-1E308"] {
        assert_eq!(w("2020,1,1", &format!(",{kind}")), NUM, "{kind}");
    }
    // A type written empty is 1 (specs/0071 ruling K 7); an empty cell's
    // is read as 0.
    assert_eq!(w("2020,1,5", ","), "2");
    assert_eq!(d("WEEKNUM(DATE(2020,1,1),A7)"), NUM);
    assert_eq!(d4("WEEKNUM(DATE(2020,1,5),)"), "2");
    assert_eq!(d("WEEKNUM(-1)"), NUM);
    assert_eq!(d("WEEKNUM(1E308)"), NUM);
    assert_eq!(d("WEEKNUM(-1E308)"), NUM);
    // Before 1 March 1900 the days follow the serial (choice 8).
    assert_eq!(d("WEEKNUM(1)"), "1");
    assert_eq!(d("WEEKNUM(0)"), "0");
    assert_eq!(d("WEEKNUM(#N/A,A5)"), NA);
    assert_eq!(d4("WEEKNUM(DATE(2020,1,5))"), "2");
    assert_eq!(d("WEEKNUM()"), "refused argument_count");
    assert_eq!(d("WEEKNUM(1,2,3)"), "refused argument_count");
}

#[test]
fn weeknum_and_yearfrac_refuse_a_boolean_in_each_argument() {
    // specs/0071 ruling K 8: in a cell (A6), written, and a function's.
    for b in ["A6", "TRUE", "FALSE", "1=1"] {
        for text in [
            format!("WEEKNUM({b})"),
            format!("WEEKNUM(45000,{b})"),
            format!("YEARFRAC({b},400)"),
            format!("YEARFRAC(1,{b})"),
            format!("YEARFRAC(1,400,{b})"),
        ] {
            assert_eq!(d(&text), V, "{text}");
        }
    }
    // The first in argument order: A5 is #DIV/0!.
    assert_eq!(d("WEEKNUM(A5,A6)"), D0);
    assert_eq!(d("YEARFRAC(A6,A5)"), V);
}

#[test]
fn yearfrac_by_its_five_bases() {
    let y = |a: &str, b: &str, basis: &str| d(&format!("YEARFRAC(DATE({a}),DATE({b}){basis})"));
    assert_eq!(y("2020,1,1", "2020,7,1", ""), "0.5");
    assert_eq!(y("2020,7,1", "2020,1,1", ""), "0.5");
    // Basis 0 with both days February's last (choice 9).
    assert_eq!(y("2021,2,28", "2022,2,28", ",0"), "1");
    // Basis 1 (choice 9).
    assert_eq!(
        d("YEARFRAC(DATE(2020,1,1),DATE(2020,7,1),1)=182/366"),
        "TRUE"
    );
    assert_eq!(
        d("YEARFRAC(DATE(2021,1,1),DATE(2021,7,1),1)=181/365"),
        "TRUE"
    );
    assert_eq!(y("2019,6,1", "2020,6,1", ",1"), "1");
    assert_eq!(
        d("YEARFRAC(DATE(2019,1,1),DATE(2021,1,2),1)=732/(1096/3)"),
        "TRUE"
    );
    assert_eq!(
        d("YEARFRAC(DATE(2020,1,1),DATE(2020,7,1),2)=182/360"),
        "TRUE"
    );
    assert_eq!(
        d("YEARFRAC(DATE(2020,1,1),DATE(2020,7,1),3)=182/365"),
        "TRUE"
    );
    assert_eq!(
        d("YEARFRAC(DATE(2021,1,31),DATE(2021,3,31),4)=60/360"),
        "TRUE"
    );
    assert_eq!(
        d("YEARFRAC(DATE(2021,1,31),DATE(2021,3,31),4.9)=60/360"),
        "TRUE"
    );
    for basis in ["-1", "5", "1E308", "-1E308"] {
        assert_eq!(
            y("2020,1,1", "2020,7,1", &format!(",{basis}")),
            NUM,
            "{basis}"
        );
    }
    // A serial out of range is #NUM! (ruling D 3).
    assert_eq!(d("YEARFRAC(-1,1)"), NUM);
    assert_eq!(d("YEARFRAC(1,1E308)"), NUM);
    assert_eq!(d("YEARFRAC(-1E308,1)"), NUM);
    // Ruling F 1: the start and the end each at both ends.
    assert_eq!(d("YEARFRAC(1E308,1)"), NUM);
    assert_eq!(d("YEARFRAC(1,-1E308)"), NUM);
    assert_eq!(d("YEARFRAC(1,A5)"), D0);
    assert_eq!(d4("YEARFRAC(DATE(2020,1,1),DATE(2020,7,1))"), "0.5");
    assert_eq!(d("YEARFRAC(1)"), "refused argument_count");
}

#[test]
fn datedif_by_its_six_units() {
    let u = |unit: &str| {
        d(&format!(
            "DATEDIF(DATE(2020,1,15),DATE(2021,3,10),\"{unit}\")"
        ))
    };
    assert_eq!(u("Y"), "1");
    assert_eq!(u("M"), "13");
    assert_eq!(u("D"), "420");
    assert_eq!(u("YM"), "1");
    assert_eq!(u("MD"), "23");
    assert_eq!(u("YD"), "54");
    assert_eq!(u("y"), "1");
    assert_eq!(u("md"), "23");
    assert_eq!(u("X"), NUM);
    assert_eq!(u(""), NUM);
    // MD may be negative; YD's 29 February (choice 10).
    assert_eq!(d("DATEDIF(DATE(2021,1,31),DATE(2021,3,1),\"MD\")"), "-2");
    assert_eq!(d("DATEDIF(DATE(2020,2,29),DATE(2021,3,1),\"YD\")"), "0");
    assert_eq!(d("DATEDIF(DATE(2021,1,31),DATE(2021,2,28),\"M\")"), "0");
    assert_eq!(d("DATEDIF(DATE(2021,3,10),DATE(2020,1,15),\"D\")"), NUM);
    assert_eq!(d("DATEDIF(1,1E308,\"D\")"), NUM);
    assert_eq!(d("DATEDIF(-1E308,1,\"D\")"), NUM);
    assert_eq!(d("DATEDIF(1E308,1,\"D\")"), NUM);
    assert_eq!(d("DATEDIF(1,-1E308,\"D\")"), NUM);
    assert_eq!(d("DATEDIF(1,2958465,\"D\")"), "2958464");
    assert_eq!(d("DATEDIF(A5,1,\"D\")"), D0);
    assert_eq!(d("DATEDIF(1,2,#N/A)"), NA);
    assert_eq!(d4("DATEDIF(DATE(2020,1,15),DATE(2021,3,10),\"M\")"), "13");
    assert_eq!(d("DATEDIF(1,2)"), "refused argument_count");
}

#[test]
fn isoweeknum_is_weeknums_type_21() {
    // specs/0074 P3.
    for (date, week) in [
        ("2012,3,9", "10"),
        ("2020,1,1", "1"),
        ("2021,1,3", "53"),
        ("2021,1,4", "1"),
        ("2024,12,30", "1"),
        ("2026,12,31", "53"),
        ("2027,1,3", "53"),
    ] {
        for read in [d, d4] {
            let own = read(&format!("_xlfn.ISOWEEKNUM(DATE({date}))"));
            assert_eq!(own, week, "{date}");
        }
    }
    for serial in (0..800).chain([2958465]) {
        assert_eq!(
            d(&format!("_xlfn.ISOWEEKNUM({serial})")),
            d(&format!("WEEKNUM({serial},21)")),
            "{serial}"
        );
    }
    assert_eq!(d("_xlfn.ISOWEEKNUM(44200.9)"), "1");
    assert_eq!(d("_xlfn.ISOWEEKNUM(\"2021-01-04\")"), "1");
    assert_eq!(
        d("_xlfn.ISOWEEKNUM(\"1/4/2021\")"),
        "refused date_text_not_read"
    );
    assert_eq!(d("_xlfn.ISOWEEKNUM(-1)"), NUM);
    assert_eq!(d("_xlfn.ISOWEEKNUM(2958466)"), NUM);
    assert_eq!(d("_xlfn.ISOWEEKNUM(A2)"), V);
    assert_eq!(d("_xlfn.ISOWEEKNUM(A5)"), D0);
    // A boolean, in a cell and written (ruling L 4).
    assert_eq!(d("_xlfn.ISOWEEKNUM(A6)"), V);
    assert_eq!(d("_xlfn.ISOWEEKNUM(TRUE)"), V);
    assert_eq!(d("_xlfn.ISOWEEKNUM()"), "refused argument_count");
    assert_eq!(d("_xlfn.ISOWEEKNUM(1,21)"), "refused argument_count");
}

#[test]
fn days_from_the_second_date_to_the_first() {
    // specs/0074 P3 and rulings L 2 to L 4. A1 60, A2 "x", A3 43831, A5
    // #DIV/0!, A6 TRUE, A7 empty.
    for (arguments, expected) in [
        ("\"15-MAR-2021\",\"1-FEB-2021\"", "42"),
        ("\"2021-03-15\",DATE(2021,2,1)", "42"),
        ("10,3", "7"),
        ("3,10", "-7"),
        ("A3,A1", "43771"),
        ("61,59", "2"),
        // The whole day of each number.
        ("10.1,3.9", "7"),
        ("10.9,3.1", "7"),
        // A text by DATEVALUE: a number written as text is none.
        ("\"5\",3", V),
        ("3,\"5\"", V),
        ("\"\",3", V),
        ("A2,3", V),
        ("\"1/2/2020\",3", "refused date_text_not_read"),
        ("3,\"1/2/2020\"", "refused date_text_not_read"),
        ("\"2021-03-15 18:00\",3", "refused date_text_not_read"),
        // A boolean is 1 or 0; one missing and an empty cell are 0.
        ("TRUE,FALSE", "1"),
        ("A6,0", "1"),
        ("A7,3", "-3"),
        (",3", "-3"),
        // Out of range, after both arguments' errors.
        ("-1,3", NUM),
        ("3,-1", NUM),
        ("2958466,3", NUM),
        ("-1,A2", V),
        ("-1,A5", D0),
        ("#N/A,A5", NA),
        ("A5,#N/A", D0),
        ("1", "refused argument_count"),
        ("1,2,3", "refused argument_count"),
    ] {
        assert_eq!(
            d(&format!("_xlfn.DAYS({arguments})")),
            expected,
            "{arguments}"
        );
    }
    assert_eq!(d4("_xlfn.DAYS(\"2021-03-15\",\"2021-02-01\")"), "42");
    assert_eq!(d4("_xlfn.DAYS(\"1904-01-02\",0)"), "1");
}

#[test]
fn p3_days_of_a_text_with_no_year_and_no_today_is_refused() {
    // specs/0074 ruling O 1.
    assert_eq!(d("_xlfn.DAYS(\"15-MAR\",3)"), "refused today_not_given");
    assert_eq!(d("_xlfn.DAYS(3,\"15-MAR\")"), "refused today_not_given");
    // Read once a date is given: 45000 is in 2023.
    let read = eval_in(&mut on(45000.0), "_xlfn.DAYS(\"15-MAR\",DATE(2023,3,1))");
    assert_eq!(show(&read.expect("evaluated")), "14");
}

/// Each weekend number with its days off as a text, from Monday
/// (`specs/0074` P3), written out from Microsoft's table.
const WEEKENDS: [(u32, &str); 14] = [
    (1, "0000011"),
    (2, "1000001"),
    (3, "1100000"),
    (4, "0110000"),
    (5, "0011000"),
    (6, "0001100"),
    (7, "0000110"),
    (11, "0000001"),
    (12, "1000000"),
    (13, "0100000"),
    (14, "0010000"),
    (15, "0001000"),
    (16, "0000100"),
    (17, "0000010"),
];

/// Whether a serial of the 1900 system after February 1900 works; 43836 is
/// Monday 6 January 2020.
fn works(serial: i64, marks: &str) -> bool {
    marks.as_bytes()[(serial - 43836).rem_euclid(7) as usize] == b'0'
}

#[test]
fn each_weekend_number_and_text_gives_its_days_off() {
    for (number, marks) in WEEKENDS {
        for weekend in [
            number.to_string(),
            format!("{number}.9"),
            format!("\"{marks}\""),
        ] {
            for day in 43836..43843 {
                assert_eq!(
                    d(&format!("NETWORKDAYS.INTL({day},{day},{weekend})")),
                    if works(day, marks) { "1" } else { "0" },
                    "{weekend} {day}"
                );
            }
        }
        // The same weekdays in the 1904 system.
        assert_eq!(
            d4(&format!(
                "NETWORKDAYS.INTL(DATE(2020,1,6),DATE(2020,1,9),{number})"
            )),
            d(&format!("NETWORKDAYS.INTL(43836,43839,{number})")),
            "{number}"
        );
        assert_eq!(
            d4(&format!(
                "WORKDAY.INTL(DATE(2020,1,6),9,{number})-DATE(2020,1,6)"
            )),
            d(&format!("WORKDAY.INTL(43836,9,{number})-43836")),
            "{number}"
        );
    }
}

#[test]
fn a_weekend_not_listed_and_the_order_of_errors() {
    // specs/0074 rulings L 4 and L 5, for both functions.
    for f in ["NETWORKDAYS.INTL", "WORKDAY.INTL"] {
        let w = |weekend: &str| d(&format!("{f}(43836,3,{weekend})"));
        for weekend in [
            "0", "0.9", "8", "9", "10", "18", "-1", "1E308", "1111111", "A7",
        ] {
            assert_eq!(w(weekend), NUM, "{f} {weekend}");
        }
        for weekend in [
            "\"1\"",
            "\"11\"",
            "\"\"",
            "\"000001\"",
            "\"00000011\"",
            "\"000001x\"",
            "\"0000012\"",
            "\"000 011\"",
            "A2",
            "TRUE",
            "FALSE",
            "A6",
        ] {
            assert_eq!(w(weekend), V, "{f} {weekend}");
        }
        assert_eq!(w("A5"), D0, "{f}");
        assert_eq!(w("NA()"), NA, "{f}");
        // Not given, and written empty: 1.
        let without = d(&format!("{f}(43836,3)"));
        assert_eq!(w(""), without, "{f}");
        assert_eq!(w("1"), without, "{f}");
        // Start, the second, the weekend, a date out of range, a holiday.
        let e = |arguments: &str| d(&format!("{f}({arguments})"));
        assert_eq!(e("A5,NA(),A2,A2"), D0, "{f}");
        assert_eq!(e("1,NA(),A5,A2"), NA, "{f}");
        assert_eq!(e("-1,1,A2,A5"), V, "{f}");
        assert_eq!(e("-1,1,1,A5"), NUM, "{f}");
        assert_eq!(e("1,1,1,A5"), D0, "{f}");
        assert_eq!(e("1,1,1,A2"), V, "{f}");
        assert_eq!(e("1,1,1,-1"), NUM, "{f}");
        // A boolean date or count.
        assert_eq!(e("TRUE,3"), V, "{f}");
        assert_eq!(e("1,A6"), V, "{f}");
        assert_eq!(e("1"), "refused argument_count", "{f}");
        assert_eq!(e("1,2,3,4,5"), "refused argument_count", "{f}");
    }
}

#[test]
fn networkdays_intl_counts_the_days_that_work() {
    // January 2006: Microsoft's own examples.
    assert_eq!(d("NETWORKDAYS.INTL(DATE(2006,1,1),DATE(2006,1,31))"), "22");
    assert_eq!(
        d("NETWORKDAYS.INTL(DATE(2006,2,28),DATE(2006,1,31))"),
        "-21"
    );
    // Seven days off, and none.
    assert_eq!(d("NETWORKDAYS.INTL(43831,43861,\"1111111\")"), "0");
    assert_eq!(d("NETWORKDAYS.INTL(43831,43861,\"0000000\")"), "31");
    for (number, marks) in WEEKENDS {
        for (start, end) in [(43830, 43900), (61, 1000), (100, 107), (2958400, 2958465)] {
            let by_hand = (start..=end).filter(|&s| works(s, marks)).count();
            assert_eq!(
                d(&format!("NETWORKDAYS.INTL({start},{end},{number})")),
                by_hand.to_string(),
                "{number} {start} {end}"
            );
        }
    }
    // Holidays A3 43831 (a Wednesday) and A4 43833 (a Friday): not counted
    // on a day off, 7 being Friday and Saturday.
    assert_eq!(d("NETWORKDAYS.INTL(43831,43861,1,A3:A4)"), "21");
    assert_eq!(
        d("NETWORKDAYS.INTL(43831,43861,7,A3:A4)"),
        d("NETWORKDAYS.INTL(43831,43861,7)-1")
    );
    assert_eq!(d("NETWORKDAYS.INTL(1,2958466)"), NUM);
}

#[test]
fn workday_intl_equals_a_walk_a_day_at_a_time() {
    let one_day = [(0, "1111110"), (0, "0111111"), (0, "0000000")];
    for (number, marks) in WEEKENDS.into_iter().chain(one_day) {
        let weekend = match number {
            0 => format!("\"{marks}\""),
            n => n.to_string(),
        };
        for start in 43836..43843 {
            for dir in [1, -1] {
                let mut day = start;
                for count in 1..=20 {
                    day += dir;
                    while !works(day, marks) {
                        day += dir;
                    }
                    assert_eq!(
                        d(&format!("WORKDAY.INTL({start},{},{weekend})", count * dir)),
                        day.to_string(),
                        "{start} {count} {dir} {weekend}"
                    );
                }
            }
        }
        let mut day = 43836;
        for _ in 0..100_000 {
            day += 1;
            while !works(day, marks) {
                day += 1;
            }
        }
        assert_eq!(
            d(&format!("WORKDAY.INTL(43836,100000,{weekend})")),
            day.to_string(),
            "{weekend}"
        );
    }
}

#[test]
fn workday_intls_other_rules() {
    // Microsoft's own examples.
    assert_eq!(d("WORKDAY.INTL(DATE(2012,1,1),30,0)"), NUM);
    assert_eq!(d("WORKDAY.INTL(DATE(2012,1,1),90,11)"), "41013");
    assert_eq!(d("WORKDAY.INTL(DATE(2012,1,1),30,17)"), "40944");
    // No day works, for 0 days too.
    assert_eq!(d("WORKDAY.INTL(43836,5,\"1111111\")"), V);
    assert_eq!(d("WORKDAY.INTL(43836,0,\"1111111\")"), V);
    // 0 days, days truncated, holidays on and off a day off.
    assert_eq!(d("WORKDAY.INTL(43834,0,1)"), "43834");
    assert_eq!(d("WORKDAY.INTL(43836,1.9,1)"), "43837");
    assert_eq!(d("WORKDAY.INTL(43836,-1.9,1)"), "43833");
    assert_eq!(d("WORKDAY.INTL(43830,3,1,A3:A4)"), "43837");
    assert_eq!(d("WORKDAY.INTL(43830,2,7,A3:A4)"), "43835");
    // Out of range.
    assert_eq!(d("WORKDAY.INTL(2958465,1)"), NUM);
    assert_eq!(d("WORKDAY.INTL(0,-1,11)"), NUM);
    assert_eq!(d("WORKDAY.INTL(43836,1E308,11)"), NUM);
}

#[test]
fn p3_workday_intl_judges_seven_days_off_before_the_start() {
    // specs/0074 ruling O 1: a start out of range alone is #NUM!.
    assert_eq!(d("WORKDAY.INTL(-1,5,\"0000011\")"), NUM);
    assert_eq!(d("WORKDAY.INTL(-1,5,\"1111111\")"), V);
    assert_eq!(d("WORKDAY.INTL(2958466,5,\"1111111\")"), V);
}
