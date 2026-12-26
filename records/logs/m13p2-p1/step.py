import sys
step, root = sys.argv[1:]
def edit(path, pairs):
    p = f"{root}/crates/emend/src/{path}"; s = open(p).read()
    for a, b in pairs:
        assert s.count(a) == 1, (path, s.count(a), a[:70]); s = s.replace(a, b)
    open(p, "w").write(s)
if step == "1a":
    edit("package.rs", [
("    rewrite_worksheet_from(archive.read(index)?, index, work)\n", "    rewrite_worksheet_from(Box::new(archive.read(index)?), index, work)\n"),
("""/// being the entry's index for an error.
fn rewrite_worksheet_from(
    input: impl Read,
""", """/// being the entry's index for an error. The reader is boxed so that the two
/// share one compiled copy (`specs/0073-core-trims.md`, 1a).
fn rewrite_worksheet_from(
    input: Box<dyn Read + '_>,
"""),
("                        Some(shift) => shift_worksheet_from(BLANK_WORKSHEET, index, &shift, None),\n                        None => rewrite_worksheet_from(BLANK_WORKSHEET, index, &work),\n",
 "                        Some(shift) => {\n                            shift_worksheet_from(Box::new(BLANK_WORKSHEET), index, &shift, None)\n                        }\n                        None => rewrite_worksheet_from(Box::new(BLANK_WORKSHEET), index, &work),\n"),
("let rewritten = rewrite_worksheet_from(BLANK_WORKSHEET, index, &work);", "let rewritten = rewrite_worksheet_from(Box::new(BLANK_WORKSHEET), index, &work);"),
("    shift_worksheet_from(archive.read(index)?, index, shift, repair)\n", "    shift_worksheet_from(Box::new(archive.read(index)?), index, shift, repair)\n"),
("""/// [`shift_worksheet`]'s work on any reader of a worksheet's bytes.
""", """/// [`shift_worksheet`]'s work on any reader of a worksheet's bytes, boxed as
/// [`rewrite_worksheet_from`]'s is.
"""),
("fn shift_worksheet_from(\n    input: impl Read,\n", "fn shift_worksheet_from(\n    input: Box<dyn Read + '_>,\n"),
])
elif step == "1b":
    edit("package.rs", [("""    let names = edits.names;
    let (temp, file) = temp_for_part()?;
    let mut out = BufWriter::new(file);
    let mut stream = Stream::new(archive.read(index)?, index)?;
""", """    let names = edits.names;
    let (temp, file) = temp_for_part()?;
    let mut out = BufWriter::new(file);
    // Boxed as the worksheet rewriter's reader is, so that the two share one
    // compiled `skip_element` (`specs/0073-core-trims.md`, 1b).
    let input: Box<dyn Read + '_> = Box::new(archive.read(index)?);
    let mut stream = Stream::new(input, index)?;
""")])
elif step == "2a":
    edit("package.rs", [("        let kept: BTreeSet<Vec<u8>> = self.reachable(b\"\", &skipped, &stops)?.into_iter().collect();\n",
"""        // Inserted one by one: collecting would link a sort of the names
        // (`specs/0073-core-trims.md`, 2a).
        let mut kept: BTreeSet<Vec<u8>> = BTreeSet::new();
        for name in self.reachable(b"", &skipped, &stops)? {
            kept.insert(name);
        }
""")])
elif step == "2b":
    edit("package.rs", [("""            let mut codes = self.edits.num_fmt_additions.clone();
            codes.sort_by_key(|(id, _)| *id);
""", """            // In id order as recorded: `prepared_style` gives each new code an
            // id above every one before it (`specs/0073-core-trims.md`, 2b).
            let codes = &self.edits.num_fmt_additions;
            debug_assert!(codes.windows(2).all(|pair| pair[0].0 < pair[1].0));
"""), ("                codes: &codes,\n", "                codes,\n")])
    edit("package/tests.rs", [("""#[test]
fn a_code_is_matched_or_numbered_after_the_largest_id() {
""", """#[test]
fn several_new_codes_are_written_in_id_order() {
    // The part's own ids are not in order, and neither are the codes' texts;
    // a repeated code adds nothing between two new ones.
    let formats = "<numFmt numFmtId=\\"200\\" formatCode=\\"0.0\\"/>\\
                   <numFmt numFmtId=\\"180\\" formatCode=\\"#,##0\\"/>";
    let codes = ["z", "a", "m", "z", "k", "b", "#,##0", "y", "c"];
    let got = added_styles(
        &format!("<numFmts count=\\"2\\">{formats}</numFmts><cellXfs count=\\"1\\"><xf/></cellXfs>"),
        |p| {
            for (index, text) in (1..).zip(codes) {
                add(p, None, code(text), index);
            }
        },
    );
    let start = got.find("<numFmts").expect("numFmts opens");
    let end = got.find("</numFmts>").expect("numFmts closes");
    let added: String = (201..)
        .zip(["z", "a", "m", "k", "b", "y", "c"])
        .map(|(id, text)| format!("<numFmt numFmtId=\\"{id}\\" formatCode=\\"{text}\\"/>"))
        .collect();
    assert_eq!(
        &got[start..end],
        format!("<numFmts count=\\"9\\">{formats}{added}")
    );
}

#[test]
fn a_code_is_matched_or_numbered_after_the_largest_id() {
""")])
elif step == "2c":
    edit("styles.rs", [("""        edits.sort_by_key(|(at, _, _)| *at);
""", """        // Two at most, so a swap and not a sort (`specs/0073-core-trims.md`,
        // 2c); at one position the first pushed stays first.
        if let [first, second] = edits.as_mut_slice()
            && first.0 > second.0
        {
            std::mem::swap(first, second);
        }
""")])
    edit("package/tests.rs", [("""#[test]
fn a_new_alignment_goes_before_the_bases_protection() {
""", """#[test]
fn a_base_with_the_protection_first_has_each_child_replaced_where_it_stands() {
    let base = "<xf><protection locked=\\"1\\"/>\\n<alignment wrapText=\\"1\\"/></xf>";
    assert_eq!(
        derived_from(base, &children(Some(centred()), Some(unlocked()))),
        "<xf applyAlignment=\\"1\\" applyProtection=\\"1\\"><protection locked=\\"0\\"/>\\n\\
         <alignment horizontal=\\"center\\" vertical=\\"center\\"/></xf>"
    );
}

#[test]
fn a_new_alignment_goes_before_the_bases_protection() {
""")])
