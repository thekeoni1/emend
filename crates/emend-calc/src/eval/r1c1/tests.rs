use super::*;

fn a1(text: &str) -> String {
    match read(text, Some((5, 3))) {
        Read::A1(t) => t,
        other => format!("{other:?}"),
    }
}

#[test]
fn each_form_is_written_in_the_a1_style() {
    for (text, want) in [
        ("R2C3", "$C$2:$C$2"),
        ("RC", "$C$5:$C$5"),
        ("R[-4]C[-2]", "$A$1:$A$1"),
        ("R[+1]C[+1]", "$D$6:$D$6"),
        ("R[-0]C[0]", "$C$5:$C$5"),
        ("R02C003", "$C$2:$C$2"),
        ("R", "$5:$5"),
        ("R7", "$7:$7"),
        ("C", "$C:$C"),
        ("C28", "$AB:$AB"),
        ("R2C3:R1C1", "$A$1:$C$2"),
        ("R[1]:R2", "$2:$6"),
        ("C5:C[-1]", "$B:$E"),
        ("R2C3:C5", "$C:$E"),
        ("R2C3:R9", "$2:$9"),
        ("R:C", "$1:$1048576"),
        ("Data!R1C1", "Data!$A$1:$A$1"),
        ("'It''s'!R1C1:R2C2", "'It''s'!$A$1:$B$2"),
        ("'a!b'!C", "'a!b'!$C:$C"),
        ("R1048576C16384", "$XFD$1048576:$XFD$1048576"),
    ] {
        assert_eq!(a1(text), want, "{text}");
    }
    for text in [
        "R0C1",
        "R[-5]C1",
        "C[-3]",
        "R1048577",
        "C16385",
        "R2C3:R0",
        "R[1048572]C",
    ] {
        assert_eq!(a1(text), "OffTheSheet", "{text}");
    }
    for text in [
        "",
        "A1",
        "R[C1",
        "R]C1",
        "R[1",
        "R[]C1",
        "C[-]",
        "R[1.5]C1",
        "C[x]",
        "RCC",
        "CR",
        "R1C1R",
        "Data!",
        "'Data!R1C1",
        "R1C1:R1C1:R1C1",
    ] {
        assert_eq!(a1(text), "Not", "{text}");
    }
    assert_eq!(read("RC1", None), Read::NoOwnCell);
    assert_eq!(read("R1C1", None), Read::A1("$A$1:$A$1".to_string()));
}

#[test]
fn a_sheets_name_may_hold_a_quote_and_an_exclamation_mark() {
    // specs/0076 ruling S 1: the sheet named a'!b, its quote written twice.
    assert_eq!(a1("'a''!b'!R1C1"), "'a''!b'!$A$1:$A$1");
}

#[test]
fn a_workbooks_file_name_gets_its_quotes() {
    let q = |t: &str| quoted(t);
    assert_eq!(q("[B.xlsx]S!A1").as_deref(), Some("'[B.xlsx]S'!A1"));
    assert_eq!(
        q(" [It's 1.xls]S 2!A1 ").as_deref(),
        Some("'[It''s 1.xls]S 2'!A1")
    );
    assert_eq!(q("[Book1]S!A1").as_deref(), Some("'[Book1]S'!A1"));
    for text in [
        "[1]S!A1",
        "'[B.xlsx]S'!A1",
        "S!A1",
        "[B.xlsx]!A1",
        "[]S!A1",
        "[B.xlsx]S",
        "T[N]",
    ] {
        assert_eq!(q(text), None, "{text}");
    }
    for (name, want) in [
        ("Book1.xlsx", true),
        ("Book1.XLSB", true),
        ("[Book1]Data", true),
        ("Data", false),
        ("xlsx", false),
        ("v1.2", false),
        ("Book1.txt", false),
    ] {
        assert_eq!(names_a_workbook(name), want, "{name}");
    }
    for ending in [
        "xlsx", "xlsm", "xlsb", "xls", "xltx", "xltm", "xlt", "xlam", "xla",
    ] {
        assert!(names_a_workbook(&format!("Book1.{ending}")), "{ending}");
    }
}
