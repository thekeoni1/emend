//! Tests of the text functions (`specs/0064`, "Text and the rest (P2)",
//! and planning's ruling F): each function, each argument rule, the
//! choices, and each place `TEXT` refuses. No corpus is read.

use super::*;
use crate::eval::tests::{Grid, NA, V, eval_in, show};

/// In `epoch`; A1 60, A2 "x", A3 45000 (2023-03-15, a Wednesday), A5
/// #DIV/0!, A6 TRUE, A7 empty.
fn in_system(epoch: Epoch, text: &str) -> String {
    let mut grid = Grid {
        epoch: Some(epoch),
        ..Grid::default()
    }
    .with("", 1, 1, Value::Number(60.0))
    .with("", 2, 1, Value::Text("x".into()))
    .with("", 3, 1, Value::Number(45000.0))
    .with("", 5, 1, Value::Error(ErrorValue::Div0))
    .with("", 6, 1, Value::Boolean(true));
    match eval_in(&mut grid, text) {
        Ok(v) => show(&v),
        Err(r) => format!("refused {} at {}", r.class.key(), r.at),
    }
}

fn t(text: &str) -> String {
    in_system(Epoch::Y1900, text)
}

/// A text as `show` writes it.
fn q(text: &str) -> String {
    format!("{text:?}")
}

#[test]
fn left_counts_utf16_code_units() {
    assert_eq!(t("LEFT(\"abc\")"), q("a"));
    assert_eq!(t("LEFT(\"abc\",2)"), q("ab"));
    assert_eq!(t("LEFT(\"abc\",10)"), q("abc"));
    assert_eq!(t("LEFT(\"abc\",0)"), q(""));
    assert_eq!(t("LEFT(\"abc\",1.9)"), q("a"));
    assert_eq!(t("LEFT(\"abc\",-1)"), V);
    assert_eq!(t("LEFT(\"abc\",\"2\")"), q("ab"));
    assert_eq!(t("LEFT(1234.5,2)"), q("12"));
    assert_eq!(t("LEFT(TRUE,2)"), q("TR"));
    assert_eq!(t("LEFT(A7,2)"), q(""));
    // Round 2 of part 6's check (specs/0066 ruling J 7): a character
    // outside the basic plane counts as one (F23t012, F23t013, R51a).
    assert_eq!(t("LEFT(\"\u{1F600}x\",1)"), q("\u{1F600}"));
    assert_eq!(t("LEFT(\"\u{1F600}x\",2)"), q("\u{1F600}x"));
    assert_eq!(t("LEFT(\"\u{1F600}x\",3)"), q("\u{1F600}x"));
}

#[test]
fn len_counts_utf16_code_units() {
    assert_eq!(t("LEN(\"\")"), "0");
    assert_eq!(t("LEN(\"abc\")"), "3");
    assert_eq!(t("LEN(\"\u{e9}\")"), "1");
    assert_eq!(t("LEN(\"\u{1F600}x\")"), "3");
    assert_eq!(t("LEN(12.5)"), "4");
    assert_eq!(t("LEN(1/3)"), "17");
    assert_eq!(t("LEN(A6)"), "4");
    assert_eq!(t("LEN(A7)"), "0");
}

#[test]
fn lower_and_upper_use_unicode_case_mapping() {
    assert_eq!(t("LOWER(\"AbC\")"), q("abc"));
    assert_eq!(t("LOWER(\"\u{c0}B\")"), q("\u{e0}b"));
    // Round 2 of part 6's check (specs/0066 ruling J 7): F25a, F25t002.
    assert_eq!(t("UPPER(\"stra\u{df}e\")"), q("STRA\u{df}E"));
    assert_eq!(t("UPPER(\"\u{e9}t\u{e9}\")"), q("\u{c9}T\u{c9}"));
    assert_eq!(t("LOWER(TRUE)"), q("true"));
    assert_eq!(t("UPPER(1.5)"), q("1.5"));
}

#[test]
fn trim_takes_the_space_character_alone() {
    assert_eq!(t("TRIM(\"  a   b  \")"), q("a b"));
    assert_eq!(t("TRIM(\"   \")"), q(""));
    assert_eq!(t("TRIM(\"a\u{a0} b\")"), q("a\u{a0} b"));
    assert_eq!(t("TRIM(\"\ta \")"), q("\ta"));
    assert_eq!(t("TRIM(12)"), q("12"));
}

#[test]
fn value_reads_a_number_first_and_a_date_second() {
    assert_eq!(t("VALUE(\"1.5\")"), "1.5");
    assert_eq!(t("VALUE(\" 2 \")"), "2");
    assert_eq!(t("VALUE(\"50%\")"), "0.5");
    assert_eq!(t("VALUE(\"1E3\")"), "1000");
    assert_eq!(t("VALUE(\"2020-01-15\")"), "43845");
    assert_eq!(t("VALUE(\"15-Jan-2020\")"), "43845");
    assert_eq!(t("VALUE(3)"), "3");
    assert_eq!(t("VALUE(\"abc\")"), V);
    assert_eq!(t("VALUE(\"\")"), V);
    assert_eq!(t("VALUE(\"2020-02-30\")"), V);
    assert_eq!(t("VALUE(\"1/2/2020\")"), "refused date_text_not_read at 0");
    assert_eq!(t("1+VALUE(\"10:30\")"), "refused date_text_not_read at 2");
    // Choice 2.
    assert_eq!(t("VALUE(TRUE)"), V);
    assert_eq!(t("VALUE(A7)"), "0");
}

#[test]
fn an_error_is_the_result_the_first_arguments_first() {
    assert_eq!(t("LEFT(A5)"), "#DIV/0!");
    assert_eq!(t("LEFT(\"a\",NA())"), NA);
    assert_eq!(t("LEFT(NA(),A5)"), NA);
    assert_eq!(t("LEN(A5)"), "#DIV/0!");
    assert_eq!(t("VALUE(NA())"), NA);
    assert_eq!(t("TEXT(A5,\"0\")"), "#DIV/0!");
    assert_eq!(t("TEXT(1,NA())"), NA);
    assert_eq!(t("TEXT(A5,NA())"), "#DIV/0!");
}

#[test]
fn text_writes_a_number_by_the_renderers_codes() {
    assert_eq!(t("TEXT(1234.5,\"#,##0.00\")"), q("1,234.50"));
    assert_eq!(t("TEXT(-1234.5,\"#,##0\")"), q("-1,235"));
    assert_eq!(t("TEXT(0.125,\"0%\")"), q("13%"));
    assert_eq!(t("TEXT(-5,\"0;(0)\")"), q("(5)"));
    assert_eq!(t("TEXT(0,\"0;(0);\"\"zero\"\"\")"), q("zero"));
    assert_eq!(t("TEXT(3,\"\"\"n=\"\"0\")"), q("n=3"));
    assert_eq!(t("TEXT(4,\"\\$0.0\")"), q("$4.0"));
    assert_eq!(t("TEXT(2.5,\"General\")"), q("2.5"));
    assert_eq!(t("TEXT(5,0)"), q("5"));
    assert_eq!(t("TEXT(A7,\"0.0\")"), q("0.0"));
    // Rounded to 15 significant digits first (choice 4): the double below
    // 2.675 writes 2.68.
    assert_eq!(t("TEXT(2.675,\"0.00\")"), q("2.68"));
    assert_eq!(t("TEXT(123456789012345,\"0\")"), q("123456789012345"));
    // General writes at most 11 characters (choice 4).
    assert_eq!(t("TEXT(1/3,\"General\")"), q("0.333333333"));
}

#[test]
fn text_writes_a_date_or_a_time() {
    assert_eq!(t("TEXT(A3,\"yyyy-mm-dd\")"), q("2023-03-15"));
    assert_eq!(t("TEXT(A3,\"dddd, mmmm d\")"), q("Wednesday, March 15"));
    assert_eq!(t("TEXT(A3,\"d-mmm-yy\")"), q("15-Mar-23"));
    assert_eq!(t("TEXT(45000.75,\"m/d/yyyy h:mm\")"), q("3/15/2023 18:00"));
    assert_eq!(t("TEXT(0.75,\"h:mm AM/PM\")"), q("6:00 PM"));
    assert_eq!(t("TEXT(0.5,\"hh:mm:ss\")"), q("12:00:00"));
    assert_eq!(t("TEXT(1.5,\"mm:ss\")"), q("00:00"));
    assert_eq!(t("TEXT(61,\"yyyy-mm-dd\")"), q("1900-03-01"));
    assert_eq!(t("TEXT(2958465,\"yyyy-mm-dd\")"), q("9999-12-31"));
    assert_eq!(
        in_system(Epoch::Y1904, "TEXT(0,\"yyyy-mm-dd\")"),
        q("1904-01-01")
    );
    assert_eq!(in_system(Epoch::Y1904, "TEXT(2957003,\"yyyy\")"), q("9999"));
}

#[test]
fn text_of_a_text_a_boolean_and_an_empty_value() {
    // Choice 3.
    assert_eq!(t("TEXT(\"abc\",\"0.00\")"), q("abc"));
    assert_eq!(t("TEXT(A2,\"0\")"), q("x"));
    assert_eq!(t("TEXT(\"1.5\",\"0.00\")"), q("1.50"));
    assert_eq!(t("TEXT(\"2020-01-15\",\"yyyy\")"), q("2020"));
    assert_eq!(
        t("TEXT(\"abc\",\"@\")"),
        "refused format_code_not_read at 0"
    );
    assert_eq!(
        t("TEXT(\"abc\",\"0;0;0;@\")"),
        "refused format_code_not_read at 0"
    );
    assert_eq!(
        t("TEXT(\"abc\",\"0;0;0;0\")"),
        "refused format_code_not_read at 0"
    );
    assert_eq!(
        t("TEXT(\"1/2/2020\",\"0\")"),
        "refused date_text_not_read at 0"
    );
    assert_eq!(t("TEXT(TRUE,\"0.00\")"), q("TRUE"));
    assert_eq!(t("TEXT(A6,\"0\")"), q("TRUE"));
    assert_eq!(t("TEXT(FALSE,\"0\")"), q("FALSE"));
}

/// Each place of ruling F 4, refused; the same value under a code that is
/// read beside it.
#[test]
fn text_refuses_each_place_the_renderer_is_not_excels_text() {
    let refused = "refused format_code_not_read at 2";
    for (code_refused, code_read) in [
        // A space the width of a character.
        ("#,##0_)", "#,##0"),
        // A fill.
        ("* #,##0", "#,##0"),
        // A colour.
        ("[Red]0.00", "0.00"),
        // A locale and a currency.
        ("[$-409]0", "0"),
        ("[$\u{20ac}-407]0", "\u{20ac}0"),
        // A condition.
        ("[>100]0;0.00", "0;0.00"),
        // Codes the renderer does not render.
        ("0.00E+00", "0.00"),
        ("# ?/?", "0"),
        ("@", "0"),
        ("\"n=\"General", "General"),
        ("", "0"),
    ] {
        let written = code_refused.replace('"', "\"\"");
        let read = code_read.replace('"', "\"\"");
        assert_eq!(
            t(&format!("1+TEXT(5,\"{written}\")")),
            refused,
            "{code_refused}"
        );
        assert_ne!(t(&format!("1+TEXT(5,\"{read}\")")), refused, "{code_read}");
    }
    // An elapsed time.
    assert_eq!(t("1+TEXT(1.5,\"[h]:mm\")"), refused);
    assert_eq!(t("TEXT(1.5,\"h:mm\")"), q("12:00"));
    // Quoted or escaped, the characters are read.
    assert_eq!(t("TEXT(5,\"0\"\"_*[\"\"\")"), q("5_*["));
    assert_eq!(t("TEXT(5,\"0\\_\")"), q("5_"));
}

#[test]
fn text_refuses_a_serial_whose_date_is_not_excels() {
    let refused = "refused format_code_not_read at 0";
    // Below 0, and past the last day.
    assert_eq!(t("TEXT(-1,\"yyyy\")"), refused);
    assert_eq!(t("TEXT(-0.5,\"h:mm\")"), refused);
    assert_eq!(t("TEXT(2958466,\"yyyy\")"), refused);
    assert_eq!(in_system(Epoch::Y1904, "TEXT(2957004,\"yyyy\")"), refused);
    // A date field before 1 March 1900: day 60, day 0 and the day of the
    // week (choice 5).
    assert_eq!(t("TEXT(A1,\"yyyy-mm-dd\")"), refused);
    assert_eq!(t("TEXT(0,\"d\")"), refused);
    assert_eq!(t("TEXT(1,\"dddd\")"), refused);
    assert_eq!(t("TEXT(60.9,\"mmm\")"), refused);
    assert_eq!(t("TEXT(0.5,\"m\")"), refused);
    // A time alone is written below 61.
    assert_eq!(t("TEXT(0.25,\"h:mm\")"), q("6:00"));
    assert_eq!(t("TEXT(60.5,\"hh:mm:ss\")"), q("12:00:00"));
    // An m before an hour field is a month (ruling G 2): refused below
    // 61; an m after an hour field is minutes.
    for serial in ["0", "5", "60", "60.5"] {
        assert_eq!(t(&format!("TEXT({serial},\"mm hh\")")), refused, "{serial}");
        assert_eq!(
            t(&format!("TEXT({serial},\"m h:ss\")")),
            refused,
            "{serial}"
        );
    }
    assert_eq!(t("TEXT(0.5,\"hh:mm\")"), q("12:00"));
    assert_eq!(t("TEXT(0.5,\"h \"\"x\"\" mm\")"), q("12 x 00"));
    assert_eq!(t("TEXT(0.5,\"mm:ss\")"), q("00:00"));
    assert_eq!(t("TEXT(0.5,\"h:mm.0\")"), q("12:00.0"));
    assert_eq!(t("TEXT(61,\"mm hh\")"), q("03 00"));
    // The serial to the second (ruling G 3): within half a second of the
    // end of the last day is past it.
    assert_eq!(t("TEXT(2958465.9999999,\"yyyy\")"), refused);
    assert_eq!(t("TEXT(2958465.5,\"yyyy\")"), q("9999"));
    // Either the serial or the serial to the second past a line refuses
    // (ruling H 1): the renderer rounds to the code's fraction, which may
    // be finer than the second.
    assert_eq!(t("TEXT(-0.000001,\"h:mm\")"), refused);
    assert_eq!(t("TEXT(-0.000001,\"h:mm:ss.000\")"), refused);
    assert_eq!(t("TEXT(60.9999999,\"d\")"), refused);
    assert_eq!(t("TEXT(60.9999999,\"d h:mm:ss.000\")"), refused);
    assert_eq!(t("TEXT(61,\"d h:mm:ss.000\")"), q("1 0:00:00.000"));
    assert_eq!(t("TEXT(61,\"d\")"), q("1"));
    // A date or time code of more than one section (ruling G 4).
    assert_eq!(t("TEXT(A3,\"yyyy;0.00\")"), refused);
    assert_eq!(t("TEXT(-1,\"yyyy;0.00\")"), refused);
    assert_eq!(t("TEXT(0.5,\"h:mm;h\")"), refused);
    // The 1904 system has no such day.
    assert_eq!(in_system(Epoch::Y1904, "TEXT(1,\"dddd\")"), q("Saturday"));
}

/// Ruling H 2: Excel scales by a comma after the decimal point; the
/// renderer writes it.
#[test]
fn text_refuses_a_comma_after_the_decimal_point() {
    let refused = "refused format_code_not_read at 0";
    assert_eq!(t("TEXT(2850,\"0.00,\")"), refused);
    assert_eq!(t("TEXT(2850,\"0.0,0\")"), refused);
    assert_eq!(t("TEXT(-2850,\"0;0.00,\")"), refused);
    assert_eq!(t("TEXT(28500,\"#,##0,\")"), q("29"));
    assert_eq!(t("TEXT(2850,\"#,##0.00\")"), q("2,850.00"));
    assert_eq!(t("TEXT(2850,\"0.00\"\",\"\"\")"), q("2850.00,"));
}

#[test]
fn text_refuses_more_than_15_significant_digits() {
    let refused = "refused format_code_not_read at 0";
    assert_eq!(t("TEXT(1E15,\"0\")"), refused);
    assert_eq!(t("TEXT(123456789012345678,\"0\")"), refused);
    assert_eq!(t("TEXT(0.1,\"0.0000000000000000\")"), refused);
    assert_eq!(t("TEXT(0.1,\"0.00000000000000\")"), q("0.10000000000000"));
    assert_eq!(
        t("TEXT(0.001,\"0.000000000000000\")"),
        q("0.001000000000000")
    );
}
