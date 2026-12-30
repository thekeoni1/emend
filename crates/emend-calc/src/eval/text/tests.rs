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

// specs/0069 P1: the fourteen of text and planning's ruling A.

const D0: &str = "#DIV/0!";

#[test]
fn concatenate_joins_as_ampersand_does() {
    assert_eq!(t("CONCATENATE(\"a\",1,TRUE,A7,\"b\")"), q("a1TRUEb"));
    assert_eq!(t("CONCATENATE(A1)"), q("60"));
    assert_eq!(t("CONCATENATE(1.5,FALSE)"), q("1.5FALSE"));
    assert_eq!(t("CONCATENATE(A2,A6)"), q("xTRUE"));
    assert_eq!(t("CONCATENATE(A5,\"x\")"), D0);
    assert_eq!(t("CONCATENATE(\"x\",A5,#N/A)"), D0);
    // Cut as & cuts (ruling A 5).
    assert_eq!(t("LEN(CONCATENATE(REPT(\"a\",32767),\"b\"))"), "32767");
    assert_eq!(t("LEN(CONCATENATE(REPT(\"a\",32766),\"b\"))"), "32767");
    assert_eq!(
        t("CONCATENATE(REPT(\"a\",32767),\"b\")=REPT(\"a\",32767)"),
        "TRUE"
    );
}

#[test]
fn right_counts_characters_as_left_does() {
    assert_eq!(t("RIGHT(\"abc\")"), q("c"));
    assert_eq!(t("RIGHT(\"abc\",2)"), q("bc"));
    assert_eq!(t("RIGHT(\"abc\",10)"), q("abc"));
    assert_eq!(t("RIGHT(\"abc\",0)"), q(""));
    assert_eq!(t("RIGHT(\"abc\",1.9)"), q("c"));
    assert_eq!(t("RIGHT(\"abc\",-1)"), V);
    assert_eq!(t("RIGHT(\"abc\",\"2\")"), q("bc"));
    assert_eq!(t("RIGHT(\"abc\",\"x\")"), V);
    assert_eq!(t("RIGHT(1234.5,2)"), q(".5"));
    assert_eq!(t("RIGHT(TRUE,2)"), q("UE"));
    assert_eq!(t("RIGHT(A7,2)"), q(""));
    assert_eq!(t("RIGHT(A2)"), q("x"));
    assert_eq!(t("RIGHT(\"abc\",1E308)"), q("abc"));
    assert_eq!(t("RIGHT(\"abc\",-1E308)"), V);
    // A character outside the basic plane is one (ruling A 1).
    assert_eq!(t("RIGHT(\"x\u{1F600}\",1)"), q("\u{1F600}"));
    assert_eq!(t("RIGHT(\"\u{1F600}x\",2)"), q("\u{1F600}x"));
}

#[test]
fn mid_takes_a_start_and_a_count() {
    assert_eq!(t("MID(\"abcde\",2,3)"), q("bcd"));
    assert_eq!(t("MID(\"abcde\",1,0)"), q(""));
    assert_eq!(t("MID(\"abcde\",5,1)"), q("e"));
    assert_eq!(t("MID(\"abcde\",6,1)"), q(""));
    assert_eq!(t("MID(\"abcde\",4,10)"), q("de"));
    assert_eq!(t("MID(\"abcde\",1.9,1.9)"), q("a"));
    assert_eq!(t("MID(\"abcde\",0,1)"), V);
    assert_eq!(t("MID(\"abcde\",0.5,1)"), V);
    assert_eq!(t("MID(\"abcde\",1,-1)"), V);
    assert_eq!(t("MID(\"abcde\",1E308,1)"), q(""));
    assert_eq!(t("MID(\"abcde\",-1E308,1)"), V);
    assert_eq!(t("MID(\"abcde\",2,1E308)"), q("bcde"));
    assert_eq!(t("MID(\"abcde\",2,-1E308)"), V);
    assert_eq!(t("MID(12345,2,2)"), q("23"));
}

#[test]
fn mid_and_replace_count_utf16_units_and_refuse_half_of_a_pair() {
    // specs/0071 rulings K 5 and L 2. U+1F600 is the units 1 and 2.
    let refused = "refused split_character at 0";
    assert_eq!(t("MID(\"\u{1F600}xy\",1,2)"), q("\u{1F600}"));
    assert_eq!(t("MID(\"\u{1F600}xy\",3,1)"), q("x"));
    assert_eq!(t("MID(\"\u{1F600}xy\",3,9)"), q("xy"));
    assert_eq!(t("MID(\"\u{1F600}xy\",5,1)"), q(""));
    assert_eq!(t("MID(\"a\u{1F600}b\",2,2)"), q("\u{1F600}"));
    // The piece begins, or ends, inside a pair, the text's last included.
    for args in ["2,1", "2,9", "1,1", "1,4"] {
        let text = format!("MID(\"\u{1F600}x\u{1F600}\",{args})");
        assert_eq!(t(&text), refused, "{args}");
    }
    assert_eq!(t("MID(\"\u{1F600}x\",2,0)"), q(""));
    assert_eq!(t("REPLACE(\"\u{1F600}bc\",3,1,\"X\")"), q("\u{1F600}Xc"));
    assert_eq!(t("REPLACE(\"\u{1F600}bc\",1,2,\"X\")"), q("Xbc"));
    for args in ["2,1", "1,1", "2,0", "2,9"] {
        let text = format!("REPLACE(\"\u{1F600}bc\",{args},\"X\")");
        assert_eq!(t(&text), refused, "{args}");
    }
    // An argument that is #VALUE! first.
    assert_eq!(t("MID(\"\u{1F600}\",0,1)"), V);
    assert_eq!(t("REPLACE(\"\u{1F600}\",2,-1,\"X\")"), V);
    // Its place is the function's name.
    assert_eq!(
        t("1&MID(\"\u{1F600}\",2,1)"),
        "refused split_character at 2"
    );
}

#[test]
fn find_matches_case_and_takes_no_wildcard() {
    assert_eq!(t("FIND(\"b\",\"abcb\")"), "2");
    assert_eq!(t("FIND(\"b\",\"abcb\",3)"), "4");
    assert_eq!(t("FIND(\"b\",\"abcb\",2.9)"), "2");
    assert_eq!(t("FIND(\"B\",\"abc\")"), V);
    assert_eq!(t("FIND(\"?\",\"a?c\")"), "2");
    assert_eq!(t("FIND(\"*\",\"abc\")"), V);
    assert_eq!(t("FIND(\"bc\",\"abc\")"), "2");
    assert_eq!(t("FIND(\"z\",\"abc\")"), V);
    assert_eq!(t("FIND(\"c\",\"abc\",3)"), "3");
    assert_eq!(t("FIND(\"a\",\"abc\",0)"), V);
    assert_eq!(t("FIND(\"a\",\"abc\",4)"), V);
    assert_eq!(t("FIND(\"a\",\"abc\",1E308)"), V);
    assert_eq!(t("FIND(\"a\",\"abc\",-1E308)"), V);
    assert_eq!(t("FIND(1,\"a1\")"), "2");
    // The start and the result in UTF-16 units (specs/0071 ruling K 4).
    assert_eq!(t("FIND(\"x\",\"\u{1F600}x\")"), "3");
    assert_eq!(t("FIND(\"x\",\"\u{1F600}x\u{1F600}x\",3)"), "3");
    assert_eq!(t("FIND(\"x\",\"\u{1F600}x\u{1F600}x\",4)"), "6");
    assert_eq!(t("FIND(\"x\",\"\u{1F600}x\",4)"), V);
    assert_eq!(t("FIND(\"\u{1F600}\",\"x\u{1F600}\")"), "2");
    // A start inside a pair: the next whole character, or the start itself
    // for an empty find.
    assert_eq!(t("FIND(\"x\",\"\u{1F600}x\",2)"), "3");
    assert_eq!(t("FIND(\"\u{1F600}\",\"\u{1F600}\",2)"), V);
    assert_eq!(t("FIND(\"\",\"\u{1F600}x\",2)"), "2");
    assert_eq!(t("FIND(\"\",\"\u{1F600}x\",4)"), "4");
    assert_eq!(t("FIND(\"\",\"\u{1F600}x\",5)"), V);
    // An empty find gives start up to the length plus 1 (ruling A 4).
    assert_eq!(t("FIND(\"\",\"abc\")"), "1");
    assert_eq!(t("FIND(\"\",\"abc\",3)"), "3");
    assert_eq!(t("FIND(\"\",\"abc\",4)"), "4");
    assert_eq!(t("FIND(\"\",\"abc\",5)"), V);
    assert_eq!(t("FIND(\"\",\"abc\",0)"), V);
    assert_eq!(t("FIND(\"\",\"\")"), "1");
    assert_eq!(t("FIND(\"\",\"\",2)"), V);
    assert_eq!(t("FIND(\"\",\"abc\",1E308)"), V);
    assert_eq!(t("FIND(\"\",\"abc\",-1E308)"), V);
    // A long text found or not, by a linear search.
    assert_eq!(t("FIND(REPT(\"a\",16000)&\"b\",REPT(\"a\",32767))"), V);
    assert_eq!(t("FIND(\"b\",REPT(\"a\",32766)&\"b\")"), "32767");
}

#[test]
fn search_ignores_case_and_takes_the_wildcards() {
    assert_eq!(t("SEARCH(\"B\",\"abc\")"), "2");
    assert_eq!(t("SEARCH(\"b\",\"ABC\")"), "2");
    assert_eq!(t("SEARCH(\"c\",\"abcabc\",4)"), "6");
    assert_eq!(t("SEARCH(\"b?\",\"abcb\")"), "2");
    assert_eq!(t("SEARCH(\"b?\",\"ab\")"), V);
    assert_eq!(t("SEARCH(\"?\",\"\")"), V);
    assert_eq!(t("SEARCH(\"*c\",\"abc\")"), "1");
    assert_eq!(t("SEARCH(\"*\",\"abc\",2)"), "2");
    assert_eq!(t("SEARCH(\"a*c\",\"xabc\")"), "2");
    assert_eq!(t("SEARCH(\"a*z\",\"abc\")"), V);
    assert_eq!(t("SEARCH(\"b*b\",\"abcb\")"), "2");
    assert_eq!(t("SEARCH(\"~*\",\"a*b\")"), "2");
    assert_eq!(t("SEARCH(\"~?\",\"a?b\")"), "2");
    assert_eq!(t("SEARCH(\"~~\",\"a~b\")"), "2");
    // Chosen: ~ before another character takes it as written; at the end
    // it is itself (as MATCH's pattern).
    assert_eq!(t("SEARCH(\"~a\",\"xa\")"), "2");
    assert_eq!(t("SEARCH(\"a~\",\"xa~\")"), "2");
    // An empty find gives start up to the length, where FIND's goes one
    // past it (specs/0071 ruling K 6).
    assert_eq!(t("SEARCH(\"\",\"abc\")"), "1");
    assert_eq!(t("SEARCH(\"\",\"abc\",3)"), "3");
    assert_eq!(t("SEARCH(\"\",\"abc\",4)"), V);
    assert_eq!(t("SEARCH(\"\",\"abc\",5)"), V);
    assert_eq!(t("SEARCH(\"\",\"\")"), V);
    assert_eq!(t("SEARCH(\"\",\"\u{1F600}\",2)"), "2");
    assert_eq!(t("SEARCH(\"\",\"abc\",-1E308)"), V);
    assert_eq!(t("SEARCH(\"\",\"abc\",1E308)"), V);
    assert_eq!(t("SEARCH(\"a\",\"abc\",0)"), V);
    assert_eq!(t("SEARCH(\"a\",\"abc\",1E308)"), V);
    assert_eq!(t("SEARCH(\"a\",\"abc\",-1E308)"), V);
    assert_eq!(t("SEARCH(\"x\",\"\u{1F600}X\")"), "3");
    // ? is one unit and * any run of units (specs/0071 ruling O 5), so
    // each may begin inside a pair.
    assert_eq!(t("SEARCH(\"?x\",\"\u{1F600}x\")"), "2");
    assert_eq!(t("SEARCH(\"??x\",\"\u{1F600}x\")"), "1");
    assert_eq!(t("SEARCH(\"???x\",\"\u{1F600}x\")"), V);
    assert_eq!(t("SEARCH(\"x?y\",\"x\u{1F600}y\")"), V);
    assert_eq!(t("SEARCH(\"x??y\",\"x\u{1F600}y\")"), "1");
    assert_eq!(t("SEARCH(\"x*?y\",\"x\u{1F600}y\")"), "1");
    assert_eq!(t("SEARCH(\"\u{1F600}?\",\"x\u{1F600}y\")"), "2");
    assert_eq!(t("SEARCH(\"?\",\"\u{1F600}\",2)"), "2");
    assert_eq!(t("SEARCH(\"*x\",\"\u{1F600}x\",2)"), "2");
    assert_eq!(t("SEARCH(\"*\",\"\u{1F600}\",2)"), "2");
    // A start inside a pair, for a character: the next whole one.
    assert_eq!(t("SEARCH(\"x\",\"\u{1F600}x\",2)"), "3");
    assert_eq!(t("SEARCH(\"\u{1F600}\",\"\u{1F600}\",2)"), V);
    // A character whose lower case is two is kept as written (ruling
    // A 3): U+0130 matches itself alone.
    assert_eq!(t("SEARCH(\"\u{130}\",\"x\u{130}\")"), "2");
    assert_eq!(t("SEARCH(\"i\",\"\u{130}\")"), V);
    // Several * that do not match, against 32767 characters: ended at
    // the first start (ruling A 3).
    assert_eq!(t("SEARCH(\"*a*b*c*\",REPT(\"a\",32767))"), V);
    assert_eq!(t("SEARCH(\"a*a*a*b\",REPT(\"a\",32767))"), V);
    assert_eq!(t("SEARCH(\"?*?*b\",REPT(\"a\",32767))"), V);
    assert_eq!(t("SEARCH(\"a?a*b*\",REPT(\"a\",32767))"), V);
    assert_eq!(t("SEARCH(\"b*\",REPT(\"a\",32766)&\"b\")"), "32767");
}

#[test]
fn search_and_match_share_the_pattern_and_match_keeps_its_rule() {
    use super::super::criteria::{Fold, fold_one, pattern, pattern_by, wildcard};
    assert_eq!(pattern("a~*?B"), pattern_by("a~*?B", Fold::Full));
    // The full mapping makes U+0130 two pieces; the one-for-one keeps it.
    assert_eq!(pattern("\u{130}").len(), 2);
    assert_eq!(pattern_by("\u{130}", Fold::One).len(), 1);
    assert!(wildcard(&pattern("a*c"), "abc"));
    assert!(!wildcard(&pattern("a*c"), "abcd"));
    // To MATCH's pattern a ? is a whole pair (specs/0071 ruling O 5).
    assert!(wildcard(&pattern("?b"), "\u{1F600}b"));
    let text: Vec<u16> = "abcd".encode_utf16().collect();
    let prefix = |p: &str| matches_prefix(&unit_pieces(&pattern(p)), &text);
    assert!(prefix("a*c"));
    assert!(prefix(""));
    assert!(!prefix("a*z"));
    assert!(!prefix("abcde"));
    // A character folded alone keeps its count of units.
    assert!(('\0'..=char::MAX).all(|c| fold_one(c).len_utf16() == c.len_utf16()));
}

#[test]
fn substitute_replaces_every_occurrence_or_the_one_named() {
    assert_eq!(t("SUBSTITUTE(\"abab\",\"a\",\"x\")"), q("xbxb"));
    assert_eq!(t("SUBSTITUTE(\"abab\",\"a\",\"x\",2)"), q("abxb"));
    assert_eq!(t("SUBSTITUTE(\"abab\",\"a\",\"x\",1.9)"), q("xbab"));
    assert_eq!(t("SUBSTITUTE(\"abab\",\"a\",\"x\",3)"), q("abab"));
    assert_eq!(t("SUBSTITUTE(\"abab\",\"a\",\"x\",0)"), V);
    assert_eq!(t("SUBSTITUTE(\"abab\",\"a\",\"x\",0.9)"), V);
    assert_eq!(t("SUBSTITUTE(\"abab\",\"a\",\"x\",1E308)"), q("abab"));
    assert_eq!(t("SUBSTITUTE(\"abab\",\"a\",\"x\",-1E308)"), V);
    assert_eq!(t("SUBSTITUTE(\"abab\",\"\",\"x\")"), q("abab"));
    assert_eq!(t("SUBSTITUTE(\"aaa\",\"aa\",\"b\")"), q("ba"));
    assert_eq!(t("SUBSTITUTE(\"abab\",\"A\",\"x\")"), q("abab"));
    assert_eq!(t("SUBSTITUTE(\"abab\",\"a\",\"\")"), q("bb"));
    assert_eq!(t("SUBSTITUTE(1.5,\".\",\",\")"), q("1,5"));
    assert_eq!(
        t("SUBSTITUTE(\"a\u{1F600}a\",\"a\",\"b\",2)"),
        q("a\u{1F600}b")
    );
    // Past 32767 is #VALUE!, checked before the text is built (ruling
    // A 5).
    assert_eq!(
        t("SUBSTITUTE(REPT(\"a\",32767),\"a\",REPT(\"b\",32767))"),
        V
    );
    assert_eq!(t("SUBSTITUTE(REPT(\"a\",16384),\"a\",\"bb\")"), V);
    assert_eq!(
        t("LEN(SUBSTITUTE(REPT(\"a\",16383),\"a\",\"bb\"))"),
        "32766"
    );
    assert_eq!(t("LEN(SUBSTITUTE(REPT(\"a\",32767),\"a\",\"bb\",1))"), V);
    assert_eq!(t("LEN(SUBSTITUTE(REPT(\"a\",32767),\"a\",\"\"))"), "0");
    // At exactly 32767 units and one past it (specs/0069 ruling C 3).
    assert_eq!(
        t("LEN(SUBSTITUTE(REPT(\"a\",32765)&\"x\",\"x\",\"bb\"))"),
        "32767"
    );
    assert_eq!(t("SUBSTITUTE(REPT(\"a\",32766)&\"x\",\"x\",\"bb\")"), V);
    assert_eq!(
        t("LEN(SUBSTITUTE(REPT(\"a\",32766)&\"x\",\"x\",\"b\",1))"),
        "32767"
    );
}

#[test]
fn replace_works_by_position_and_count() {
    assert_eq!(t("REPLACE(\"abcde\",2,3,\"X\")"), q("aXe"));
    assert_eq!(t("REPLACE(\"abcde\",1,0,\"X\")"), q("Xabcde"));
    assert_eq!(t("REPLACE(\"abcde\",6,0,\"X\")"), q("abcdeX"));
    assert_eq!(t("REPLACE(\"abcde\",10,2,\"X\")"), q("abcdeX"));
    assert_eq!(t("REPLACE(\"abcde\",4,10,\"X\")"), q("abcX"));
    assert_eq!(t("REPLACE(\"abcde\",0,1,\"X\")"), V);
    assert_eq!(t("REPLACE(\"abcde\",0.5,1,\"X\")"), V);
    assert_eq!(t("REPLACE(\"abcde\",1,-1,\"X\")"), V);
    assert_eq!(t("REPLACE(\"abcde\",1E308,1,\"X\")"), q("abcdeX"));
    assert_eq!(t("REPLACE(\"abcde\",-1E308,1,\"X\")"), V);
    assert_eq!(t("REPLACE(\"abcde\",2,1E308,\"X\")"), q("aX"));
    assert_eq!(t("REPLACE(\"abcde\",2,-1E308,\"X\")"), V);
    assert_eq!(t("REPLACE(12345,2,2,0)"), q("1045"));
    assert_eq!(t("REPLACE(REPT(\"a\",32767),1,0,\"b\")"), V);
    assert_eq!(t("LEN(REPLACE(REPT(\"a\",32767),1,1,\"b\"))"), "32767");
}

#[test]
fn rept_repeats_up_to_the_cells_length() {
    assert_eq!(t("REPT(\"ab\",3)"), q("ababab"));
    assert_eq!(t("REPT(\"ab\",0)"), q(""));
    assert_eq!(t("REPT(\"ab\",2.9)"), q("abab"));
    assert_eq!(t("REPT(\"ab\",-1)"), V);
    assert_eq!(t("REPT(\"ab\",-1E308)"), V);
    assert_eq!(t("REPT(\"ab\",1E308)"), V);
    // Whatever the text, a count from 2^31 (specs/0071 ruling O 2).
    assert_eq!(t("REPT(\"\",32768)"), q(""));
    assert_eq!(t("REPT(\"\",2147483647)"), q(""));
    assert_eq!(t("REPT(\"\",2147483647.9)"), q(""));
    assert_eq!(t("REPT(\"\",2147483648)"), V);
    assert_eq!(t("REPT(\"\",1E308)"), V);
    assert_eq!(t("REPT(\"\",-1)"), V);
    assert_eq!(t("REPT(1,3)"), q("111"));
    assert_eq!(t("LEN(REPT(\"a\",32767))"), "32767");
    assert_eq!(t("REPT(\"a\",32768)"), V);
    // Measured in UTF-16 units.
    assert_eq!(t("LEN(REPT(\"\u{1F600}\",16383))"), "32766");
    assert_eq!(t("REPT(\"\u{1F600}\",16384)"), V);
}

#[test]
fn exact_compares_case_proper_clean_and_t() {
    assert_eq!(t("EXACT(\"a\",\"a\")"), "TRUE");
    assert_eq!(t("EXACT(\"a\",\"A\")"), "FALSE");
    assert_eq!(t("EXACT(\"a \",\"a\")"), "FALSE");
    assert_eq!(t("EXACT(1,\"1\")"), "TRUE");
    assert_eq!(t("EXACT(TRUE,\"TRUE\")"), "TRUE");
    assert_eq!(t("EXACT(A7,\"\")"), "TRUE");
    assert_eq!(t("PROPER(\"hello WORLD\")"), q("Hello World"));
    assert_eq!(t("PROPER(\"2-way it's\")"), q("2-Way It'S"));
    assert_eq!(t("PROPER(\"76BudGet\")"), q("76Budget"));
    assert_eq!(
        t("PROPER(\"\u{e9}lan \u{c9}T\u{c9}\")"),
        q("\u{c9}lan \u{c9}t\u{e9}")
    );
    assert_eq!(t("PROPER(TRUE)"), q("True"));
    assert_eq!(t("PROPER(\"\")"), q(""));
    assert_eq!(t("CLEAN(CHAR(1)&\"a\"&CHAR(31)&\"b\"&CHAR(32))"), q("ab "));
    assert_eq!(
        t("CLEAN(CHAR(127)&\"\u{81}\u{9d}\")"),
        q("\u{7f}\u{81}\u{9d}")
    );
    assert_eq!(t("CLEAN(12)"), q("12"));
    assert_eq!(t("T(\"a\")"), q("a"));
    assert_eq!(t("T(A2)"), q("x"));
    assert_eq!(t("T(1)"), q(""));
    assert_eq!(t("T(A6)"), q(""));
    assert_eq!(t("T(A7)"), q(""));
    assert_eq!(t("T(A5)"), D0);
    assert_eq!(t("T(1/0)"), D0);
}

#[test]
fn char_and_code_read_ascii_and_refuse_above_127() {
    assert_eq!(t("CHAR(65)"), q("A"));
    assert_eq!(t("CHAR(65.9)"), q("A"));
    assert_eq!(t("CHAR(\"65\")"), q("A"));
    assert_eq!(t("CHAR(1)"), q("\u{1}"));
    assert_eq!(t("CHAR(127)"), q("\u{7f}"));
    assert_eq!(t("CHAR(0)"), V);
    assert_eq!(t("CHAR(0.9)"), V);
    assert_eq!(t("CHAR(256)"), V);
    assert_eq!(t("CHAR(1E308)"), V);
    assert_eq!(t("CHAR(-1E308)"), V);
    assert_eq!(t("CHAR(\"x\")"), V);
    // Above 127 the code page decides (ruling A 2).
    assert_eq!(t("CHAR(128)"), "refused code_page_not_read at 0");
    assert_eq!(t("CHAR(255.5)"), "refused code_page_not_read at 0");
    assert_eq!(t("1+CHAR(200)"), "refused code_page_not_read at 2");
    assert_eq!(t("CODE(\"A\")"), "65");
    assert_eq!(t("CODE(\"Abc\")"), "65");
    assert_eq!(t("CODE(1)"), "49");
    assert_eq!(t("CODE(CHAR(127))"), "127");
    assert_eq!(t("CODE(CHAR(1))"), "1");
    assert_eq!(t("CODE(\"\")"), V);
    assert_eq!(t("CODE(A7)"), V);
    assert_eq!(t("CODE(\"\u{e9}\")"), "refused code_page_not_read at 0");
    assert_eq!(t("CODE(\"\u{80}\")"), "refused code_page_not_read at 0");
    assert_eq!(t("CODE(\"\u{1F600}\")"), "refused code_page_not_read at 0");
    assert_eq!(Class::CodePageNotRead.key(), "code_page_not_read");
}

#[test]
fn the_fourteen_return_an_error_argument_the_first_first() {
    for (text, want) in [
        ("RIGHT(A5,1/0)", D0),
        ("RIGHT(\"a\",#N/A)", NA),
        ("MID(#N/A,1/0,1)", NA),
        ("FIND(#N/A,1/0)", NA),
        ("SEARCH(\"a\",A5)", D0),
        ("SUBSTITUTE(\"a\",1/0,#N/A)", D0),
        ("REPLACE(\"a\",1,1,#N/A)", NA),
        ("REPT(A5,#N/A)", D0),
        ("EXACT(#N/A,A5)", NA),
        ("PROPER(A5)", D0),
        ("CHAR(#N/A)", NA),
        ("CODE(A5)", D0),
        ("CLEAN(#N/A)", NA),
    ] {
        assert_eq!(t(text), want, "{text}");
    }
}

#[test]
fn the_fourteens_argument_counts_at_each_side_of_their_limits() {
    for text in [
        "CONCATENATE()",
        "RIGHT()",
        "RIGHT(\"a\",1,1)",
        "MID(\"a\",1)",
        "MID(\"a\",1,1,1)",
        "FIND(\"a\")",
        "FIND(\"a\",\"a\",1,1)",
        "SEARCH(\"a\")",
        "SEARCH(\"a\",\"a\",1,1)",
        "SUBSTITUTE(\"a\",\"b\")",
        "SUBSTITUTE(\"a\",\"b\",\"c\",1,1)",
        "REPLACE(\"a\",1,1)",
        "REPLACE(\"a\",1,1,\"b\",1)",
        "REPT(\"a\")",
        "REPT(\"a\",1,1)",
        "EXACT(\"a\")",
        "EXACT(\"a\",\"a\",\"a\")",
        "PROPER()",
        "PROPER(\"a\",\"a\")",
        "CHAR()",
        "CHAR(65,1)",
        "CODE()",
        "CODE(\"a\",1)",
        "CLEAN()",
        "CLEAN(\"a\",1)",
        "T()",
        "T(1,2)",
    ] {
        assert_eq!(t(text), "refused argument_count at 0", "{text}");
    }
    let most = format!("CONCATENATE({})", vec!["\"a\""; 255].join(","));
    assert_eq!(t(&format!("LEN({most})")), "255");
    let over = format!("CONCATENATE({})", vec!["\"a\""; 256].join(","));
    assert_eq!(t(&over), "refused argument_count at 0");
    // One value per argument; a date text the region decides is refused
    // as LEFT's count is.
    assert_eq!(t("RIGHT(A1:A3)"), "refused area at 6");
    assert_eq!(
        t("MID(\"abc\",\"1/2/2020\",1)"),
        "refused date_text_not_read at 0"
    );
}

#[test]
fn numbervalue_reads_a_text_by_its_separators() {
    // specs/0074 P2; Microsoft's two examples first.
    assert_eq!(t("_xlfn.NUMBERVALUE(\"2.500,27\",\",\",\".\")"), "2500.27");
    assert_eq!(t("_xlfn.NUMBERVALUE(\"3.5%\")"), "0.035");
    for (text, expected) in [
        ("", "0"),
        ("  ", "0"),
        (" 1 2 3 ", "123"),
        ("1,234.5", "1234.5"),
        ("1,2,3", "123"),
        ("-1.5", "-1.5"),
        ("1.5E2", "150"),
        ("50%%", "0.005"),
        ("1.2.3", V),
        ("1.2,3", V),
        ("1E2,3", V),
        ("5%0", V),
        ("%", V),
        ("x", V),
        ("$5", V),
        ("(5)", V),
        ("2020-01-15", V),
        ("12:30", V),
    ] {
        let read = t(&format!("_xlfn.NUMBERVALUE({text:?},\".\",\",\")"));
        assert_eq!(read, expected, "{text:?}");
        assert_eq!(t(&format!("_xlfn.NUMBERVALUE({text:?})")), expected);
    }
}

#[test]
fn numbervalues_separators_and_other_values() {
    // The first character alone; empty, or two alike, is #VALUE!.
    assert_eq!(t("_xlfn.NUMBERVALUE(\"1.234,5\",\",x\",\".y\")"), "1234.5");
    assert_eq!(t("_xlfn.NUMBERVALUE(\"1\",\"\")"), V);
    assert_eq!(t("_xlfn.NUMBERVALUE(\"1\",\".\",\"\")"), V);
    assert_eq!(t("_xlfn.NUMBERVALUE(\"1\",\".\",\".\")"), V);
    // A decimal "," alone leaves no group separator, and "." is no digit.
    assert_eq!(t("_xlfn.NUMBERVALUE(\"1,5\",\",\")"), "1.5");
    assert_eq!(t("_xlfn.NUMBERVALUE(\"1.234,5\",\",\")"), V);
    // A number is taken as its text, a boolean is none.
    assert_eq!(t("_xlfn.NUMBERVALUE(2.5,\",\",\".\")"), "25");
    assert_eq!(t("_xlfn.NUMBERVALUE(A1)"), "60");
    assert_eq!(t("_xlfn.NUMBERVALUE(A7)"), "0");
    assert_eq!(t("_xlfn.NUMBERVALUE(TRUE)"), V);
    assert_eq!(t("_xlfn.NUMBERVALUE(A5)"), "#DIV/0!");
    assert_eq!(t("_xlfn.NUMBERVALUE(\"1\",A5)"), "#DIV/0!");
}

#[test]
fn unichar_at_each_boundary() {
    for (code, expected) in [
        ("-1", V.to_string()),
        ("0", V.to_string()),
        ("0.9", V.to_string()),
        ("1", q("\u{1}")),
        ("66", q("B")),
        ("66.9", q("B")),
        ("\"66\"", q("B")),
        ("55295", q("\u{D7FF}")),
        ("55296", NA.to_string()),
        ("57343", NA.to_string()),
        ("57344", q("\u{E000}")),
        ("65533", q("\u{FFFD}")),
        ("65534", NA.to_string()),
        ("65535", NA.to_string()),
        ("65536", q("\u{10000}")),
        ("128512", q("\u{1F600}")),
        ("1114111", q("\u{10FFFF}")),
        ("1114112", V.to_string()),
        ("\"x\"", V.to_string()),
        ("A5", "#DIV/0!".to_string()),
    ] {
        assert_eq!(t(&format!("_xlfn.UNICHAR({code})")), expected, "{code}");
    }
}

#[test]
fn unicode_gives_the_first_code_point() {
    assert_eq!(t("_xlfn.UNICODE(\"B\")"), "66");
    assert_eq!(t("_xlfn.UNICODE(\"\u{1F600}x\")"), "128512");
    assert_eq!(t("_xlfn.UNICODE(A1)"), "54");
    assert_eq!(t("_xlfn.UNICODE(TRUE)"), "84");
    assert_eq!(t("_xlfn.UNICODE(\"\")"), V);
    assert_eq!(t("_xlfn.UNICODE(A7)"), V);
    assert_eq!(t("_xlfn.UNICODE(A5)"), "#DIV/0!");
}

/// Asserts each formula's value, as [`t`] shows it: a text in quotes.
#[track_caller]
fn written(cases: &[(&str, &str)]) {
    for (formula, want) in cases {
        let want = if want.starts_with('#') {
            (*want).into()
        } else {
            q(want)
        };
        assert_eq!(t(formula), want, "{formula}");
    }
}

#[test]
fn fixed_rounds_and_writes_its_decimals() {
    written(&[
        // Microsoft's page and the standard.
        ("FIXED(1234.567,1)", "1,234.6"),
        ("FIXED(1234.567,-1)", "1,230"),
        ("FIXED(-1234.567,-1,TRUE)", "-1230"),
        ("FIXED(44.332)", "44.33"),
        ("FIXED(1234567)", "1,234,567.00"),
        ("FIXED(1234567.555555,4,TRUE)", "1234567.5556"),
        ("FIXED(0.555555,10)", "0.5555550000"),
        ("FIXED(1234567,-3)", "1,235,000"),
        // The whole part: a comma before each three figures.
        ("FIXED(999.994)", "999.99"),
        ("FIXED(999.995)", "1,000.00"),
        ("FIXED(100000,0)", "100,000"),
        ("FIXED(1E20,0)", "100,000,000,000,000,000,000"),
        ("FIXED(-1234.567)", "-1,234.57"),
        // ROUND's rounding: 15 figures first.
        ("FIXED(1.005)", "1.01"),
        ("FIXED(2.5,0)", "3"),
        ("FIXED(-2.5,0)", "-3"),
        // Zeros past the 15 figures.
        ("FIXED(1/3,20)", "0.33333333333333300000"),
        ("FIXED(1E15/7,5)", "142,857,142,857,143.00000"),
        ("FIXED(1E-5,7)", "0.0000100"),
        // The decimals: truncated, left of the point, past the number.
        ("FIXED(1234.567,1.9)", "1,234.6"),
        ("FIXED(1234.567,-1.9)", "1,230"),
        ("FIXED(1234.567,-0.9)", "1,235"),
        ("FIXED(5,-1)", "10"),
        ("FIXED(4,-1)", "0"),
        ("FIXED(1234,-400)", "0"),
        ("FIXED(1234,-1E308)", "0"),
        // Not given and written empty.
        ("FIXED(1234.5,)", "1,235"),
        ("FIXED(1234.5,,)", "1,235"),
        ("FIXED(1234.5,Z9)", "1,235"),
        // A number that rounds to 0 has no sign.
        ("FIXED(-0.001)", "0.00"),
        ("FIXED(-0.005)", "-0.01"),
        ("FIXED(0)", "0.00"),
        ("FIXED(-0.4,0)", "0"),
        // no_commas is a logical.
        ("FIXED(1234.5,1,FALSE)", "1,234.5"),
        ("FIXED(1234.5,1,)", "1,234.5"),
        ("FIXED(1234.5,1,2)", "1234.5"),
        ("FIXED(1234.5,1,\"true\")", "1234.5"),
        ("FIXED(1234.5,1,\"x\")", V),
        // The number as arithmetic reads it.
        ("FIXED(\"1234.5\",1)", "1,234.5"),
        ("FIXED(TRUE,1)", "1.0"),
        ("FIXED(Z9,1)", "0.0"),
        ("FIXED(,1)", "0.0"),
        ("FIXED(\"x\",1)", V),
        ("FIXED(1,\"x\")", V),
        // The first argument that gives an error gives the result.
        ("FIXED(#N/A,1/0)", NA),
        ("FIXED(\"x\",#N/A)", V),
        ("FIXED(1,#N/A,1/0)", NA),
        ("FIXED(1,\"x\",#N/A)", V),
        ("FIXED(1,1,#N/A)", NA),
        ("FIXED(1,128,#N/A)", NA),
        ("FIXED(1.7E308,-308)", "#NUM!"),
    ]);
    // The most decimals, and one more.
    let zeros = "0".repeat(127);
    assert_eq!(t("FIXED(1,127)"), q(&format!("1.{zeros}")));
    assert_eq!(t("DOLLAR(1,127.9)"), q(&format!("$1.{zeros}")));
    assert_eq!(t("FIXED(1,128)"), V);
    assert_eq!(t("DOLLAR(1,128)"), V);
    assert_eq!(t("LEN(FIXED(1E308,127,TRUE))"), "437");
    assert_eq!(t("LEN(FIXED(1E308,127))"), "539");
    // The least number.
    assert_eq!(t("FIXED(5E-324,127)"), q(&format!("0.{zeros}")));
}

#[test]
fn dollar_writes_a_currency_and_parentheses_below_0() {
    written(&[
        ("DOLLAR(1234.567)", "$1,234.57"),
        ("DOLLAR(1234.567,-2)", "$1,200"),
        ("DOLLAR(-1234.567,-2)", "($1,200)"),
        ("DOLLAR(-1234.567,4)", "($1,234.5670)"),
        ("DOLLAR(-0.123,4)", "($0.1230)"),
        ("DOLLAR(99.888)", "$99.89"),
        ("DOLLAR(-0.001)", "$0.00"),
        ("DOLLAR(-4,-1)", "$0"),
        ("DOLLAR(-5,-1)", "($10)"),
        ("DOLLAR(0)", "$0.00"),
        ("DOLLAR(1234.5,)", "$1,235"),
        ("DOLLAR(1.005)", "$1.01"),
        ("DOLLAR(\"x\")", V),
        ("DOLLAR(#N/A,1/0)", NA),
        ("DOLLAR(1,#N/A)", NA),
    ]);
}

#[test]
fn fixeds_and_dollars_argument_counts() {
    for (formula, refuses) in [
        ("FIXED()", true),
        ("FIXED(1,1,1,1)", true),
        ("DOLLAR()", true),
        ("DOLLAR(1,1,1)", true),
        ("FIXED(1,1,1)", false),
        ("DOLLAR(1,1)", false),
    ] {
        let class = crate::eval::tests::eval_in(&mut Default::default(), formula)
            .err()
            .map(|r| r.class);
        assert_eq!(class, refuses.then_some(Class::ArgumentCount), "{formula}");
    }
}
