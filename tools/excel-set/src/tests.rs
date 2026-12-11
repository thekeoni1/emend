use super::*;

/// The one region where `after` differs from `before`: `(start, before's
/// end, after's end)`, the common prefix and suffix taken out.
fn changed(before: &[u8], after: &[u8]) -> (usize, usize, usize) {
    let start = before.iter().zip(after).take_while(|(a, b)| a == b).count();
    let tail = before[start..]
        .iter()
        .rev()
        .zip(after[start..].iter().rev())
        .take_while(|(a, b)| a == b)
        .count();
    (start, before.len() - tail, after.len() - tail)
}

/// Ruling C 1: each substituted part differs from the template's at the
/// recorded substitution and nowhere else.
#[test]
fn each_substitution_changes_its_text_and_nothing_else() {
    let styles = template_part(STYLES).expect("styles");
    let workbook = template_part(WORKBOOK).expect("workbook");
    for (part, from, to) in [
        (&styles, FONT_FROM, ARIAL),
        (&styles, FONT_FROM, APTOS_NARROW),
        (&workbook, SHEET_FROM, HISTORY),
    ] {
        let after = substitute(part, from, to).expect("substituted");
        let at = part
            .windows(from.len())
            .position(|w| w == from)
            .expect("found");
        assert_eq!(after[..at], part[..at]);
        assert_eq!(&after[at..at + to.len()], to);
        assert_eq!(after[at + to.len()..], part[at + from.len()..]);
        let (start, end_before, end_after) = changed(part, &after);
        assert!(start >= at && end_before <= at + from.len() && end_after <= at + to.len());
    }
    // A text that is not there, or is there twice, is refused.
    assert!(substitute(&styles, b"<nothing/>", b"x").is_err());
    assert!(substitute(b"aXaXa", b"X", b"Y").is_err());
}

/// Case 9's workbook part is the substituted part as it stands, and the
/// three substituted inputs read back with their default font or sheet.
#[test]
fn the_three_substituted_inputs_hold_their_substitution() {
    let set = build().expect("built");
    let input = |name| {
        &set.inputs
            .iter()
            .find(|i| i.name == name)
            .expect("input")
            .bytes
    };
    let mut history = open(input("c09-history")).expect("opens");
    let index = history.part(WORKBOOK).expect("part");
    let mut stored = Vec::new();
    history
        .read_part(index)
        .expect("reads")
        .read_to_end(&mut stored)
        .expect("read");
    let workbook = template_part(WORKBOOK).expect("workbook");
    assert_eq!(
        stored,
        substitute(&workbook, SHEET_FROM, HISTORY).expect("substituted")
    );
    let names: Vec<String> = history
        .sheets()
        .expect("sheets")
        .into_iter()
        .map(|s| s.name)
        .collect();
    assert_eq!(names, ["History"]);
    for (name, font, size) in [
        ("c05-08-calibri-11", "Calibri", 11.0),
        ("c05-08-arial-10", "Arial", 10.0),
        ("c05-08-aptos-narrow-11", "Aptos Narrow", 11.0),
    ] {
        let mut p = open(input(name)).expect("opens");
        let default = p.default_font().expect("default font");
        assert_eq!(
            (default.name.as_deref(), default.size),
            (Some(font), Some(size)),
            "{name}"
        );
    }
    let built: Vec<(&str, Built)> = set.inputs.iter().map(|i| (i.name, i.built)).collect();
    assert_eq!(
        built
            .iter()
            .filter(|(_, b)| *b == Built::Substitution)
            .count(),
        3
    );
    for name in ["c05-08-arial-10", "c05-08-aptos-narrow-11", "c09-history"] {
        assert!(built.contains(&(name, Built::Substitution)), "{name}");
    }
}

/// Point 3: two generations give the same bytes.
#[test]
fn two_generations_are_byte_identical() {
    let one = build().expect("one");
    let two = build().expect("two");
    for (a, b) in one.inputs.iter().zip(&two.inputs) {
        assert_eq!(a.bytes, b.bytes, "{}", a.name);
    }
    assert_eq!(one.outputs, two.outputs);
    assert_eq!(manifest(&one), manifest(&two));
}

/// Every case names an input of the set; every output differs from its
/// input but case 9's, written with no edit and so equal to it; every
/// manifest line has eight fields.
#[test]
fn the_manifest_names_the_set() {
    let set = build().expect("built");
    let text = manifest(&set);
    let mut lines = text.lines();
    assert_eq!(lines.next(), Some(MANIFEST_HEADER));
    let mut count = 0;
    for line in lines {
        let fields: Vec<&str> = line.split('\t').collect();
        assert_eq!(fields.len(), 8, "{line}");
        assert!(
            set.inputs
                .iter()
                .any(|i| format!("{}.xlsx", i.name) == fields[1])
        );
        assert!(
            set.outputs
                .iter()
                .any(|(o, _)| format!("{o}.xlsx") == fields[2])
        );
        assert!(
            [
                "cell",
                "name",
                "rule",
                "validation",
                "link",
                "series",
                "width"
            ]
            .contains(&fields[6])
        );
        count += 1;
    }
    assert_eq!(
        count,
        set.cases.iter().map(|c| c.items.len()).sum::<usize>()
    );
    assert_eq!(set.outputs.len(), set.cases.len());
    for (case, (_, out)) in set.cases.iter().zip(&set.outputs) {
        let input = &set
            .inputs
            .iter()
            .find(|i| i.name == case.input)
            .expect("input")
            .bytes;
        assert_eq!(input == out, case.edit == Edit::None, "{}", case.id);
    }
}

/// The repair edits read back as the cases intend, through emend.
#[test]
fn the_outputs_hold_their_edit() {
    let set = build().expect("built");
    let output = |name| {
        &set.outputs
            .iter()
            .find(|(o, _)| *o == name)
            .expect("output")
            .1
    };
    let names = |bytes: &Vec<u8>| -> Vec<String> {
        open(bytes)
            .expect("opens")
            .sheets()
            .expect("sheets")
            .into_iter()
            .map(|s| s.name)
            .collect()
    };
    assert_eq!(
        names(output("c01a-rename-quoted-new")),
        ["Main", "New Data", "Old Data"]
    );
    assert_eq!(
        names(output("c01b-rename-bare-new")),
        ["Main", "Figures", "Old Data"]
    );
    assert_eq!(
        names(output("c01c-rename-quoted-old")),
        ["Main", "Data", "Archive"]
    );
    assert_eq!(names(output("c02-remove")), ["Main", "First", "Last"]);
    let mut fitted = open(output("c05-08-arial-10-fitted")).expect("opens");
    let part = sheet_part(&mut fitted, "Text").expect("part");
    let columns = fitted.columns(&part).expect("columns");
    assert_eq!(columns.len(), 6);
}

/// A part of a package's bytes, as text.
fn part_text(bytes: &[u8], name: &[u8]) -> String {
    let mut package = open(bytes).expect("opens");
    let index = package.part(name).expect("part");
    let mut out = Vec::new();
    package
        .read_part(index)
        .expect("reads")
        .read_to_end(&mut out)
        .expect("reads");
    String::from_utf8(out).expect("UTF-8")
}

/// Case 2's output holds Excel's own forms where Excel was seen
/// (`specs/0058` ruling H 2) and the inferred ones (ruling H 3, I 1).
#[test]
fn the_removal_output_holds_excels_forms() {
    let set = build().expect("built");
    let out = &set
        .outputs
        .iter()
        .find(|(o, _)| *o == "c02-remove")
        .expect("output")
        .1;
    let main = part_text(out, SHEET1);
    for (at, f) in [
        ("A2", "#REF!"),
        ("A3", "SUM(#REF!)"),
        ("A4", "SUM(First:Last!B2)"),
        ("A5", "SUM(First!B2)"),
        ("A6", "#REF!+First!B3*2"),
        ("A7", "SUM(GoneRange)"),
        ("A8", "SUM(Last!B2)"),
        ("A9", "SUM(#REF!)"),
        ("A10", "SUM(#REF!)"),
        ("A11", "#REF!"),
        // Each reference of the range operator alone; whether Excel writes
        // and accepts it the second check asks.
        ("A12", "SUM(#REF!:#REF!)"),
    ] {
        let want = format!("<c r=\"{at}\"><f>{f}</f>");
        assert!(main.contains(&want), "{want}");
    }
    assert!(main.contains("<formula>A2&gt;#REF!</formula>"));
    assert!(!main.contains("Gone!"));
    let book = part_text(out, WORKBOOK);
    assert!(book.contains("<definedName name=\"GoneRange\">#REF!</definedName>"));
    assert!(!book.contains("GoneLocal"));
    let chart = part_text(out, b"xl/charts/chart1.xml");
    assert!(chart.contains("<c:f>#REF!</c:f>"));
    assert!(chart.contains("<c:f>First!$B$2:$B$4</c:f>"));
    assert!(!chart.contains("Gone"));
}
