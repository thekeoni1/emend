# Independent check 1, M10 part 3 P3

The checker was a fresh subagent given only the files of one directory:
`spec-0056.md` (the spec at 2e1090a), `diff-ab05c0c-2e1090a.patch`,
`README-draft.md` (the record README as drafted), `gate.log`,
`comparison.txt` and `size-m10p3-2026-12-10-2e1090a.md` (draft). It was
told the brief's points (a) to (d) in its prompt. Its answer follows,
verbatim. After it, the README was changed where the answer's third
section found a figure or wording that disagreed (see "The independent
check" in `README.md`).

---

**Independent check, M10 part 3 P3**

I read only the six files in `/home/dev/.cache/emend-build/m10p3-p3/check1/`. Besides read-only grep, awk, sed and wc, I ran sha256sum and cmp, which change nothing. Both hashes match the draft's table: gate.log is c53ef7b1... and comparison.txt is 7cd63362.... comparison.txt is byte-identical to gate.log lines 10480 to 16041.

**1. Does the diff do what the spec (with ruling G) says, and nothing else? Verdict: partly (mostly yes).**

What it does as asked:
- **Ruling G 1.** `refs/repair.rs` replaces `#[cfg_attr(not(test), allow(dead_code))]` with `#[cfg(test)]` (diff lines 144-156).
- **The `hyperlinks_left` note.** Its documentation now says a removal also counts "every location that cannot be read ... whether or not it names the sheet" (`package/repair.rs`, diff lines 124-143).
- **Point 1, the sample.** `gen-sheet` is added. Its second sheet holds formulas, a hyperlink (`location="Data!A1"`) and a chart with two series naming the first sheet, plus a defined name on the first sheet (`lo_sheets.rs`, `sheet_book`).
- **Point 2, the sheet and the refusals.** The sheet is `lo::sample`'s choice. Refused edits are written `refused` in the plan, skipped by `run.sh` and counted as `lo_skipped`.
- **Point 3, what is compared.** Part 2's `items`/`shown` normalisation is reused. Hyperlink locations are added as `Place::Link`. Series are compared as a multiset. A missing side is counted (`one_only_*_link`, `series_lo_none`).
- **Point 4, cause keys.** New keys `kind_qualifier*` and `cause_*_link_*`, and `unlisted_key` catches any key the mode does not print.
- **Ruling G 3.** The README says "texts compared" and names what they are (gate.log 1079-1083).
- **Ruling G 4.** The `/tmp/work` copy applies to rename and remove only. Part 2's command for insert and delete is unchanged (gate.log 905-918).
- **Ruling G 6.** New counts `series_emend_new`, `series_lo_new`, `series_emend_only_new` and `series_lo_only_new`.
- **Point 5, the README limits.** All present: ASCII case; sheet ranges (`Jan:Mar!A1`) left and counted; chart series and hyperlinks on a removal left and counted; a chart part's cached name left on a rename; quoting "may differ from Excel's in style"; `rowcol` and `refs` together.
- **No claim about Excel's behaviour.** None is added. "Excel has not yet checked" was already in the README.
- **Other files.** ROADMAP and spec changes are status and planning text only. No manifest changed (gate.log 890), and the gate files are unchanged.

Disagreements and points the primaries cannot settle:
- **(a) The README note from P2's check.** The spec's P2 verification says that note goes to the README: "the README says a removal counts an unreadable location among the hyperlinks left". The diff puts it only in the `hyperlinks_left` doc comment. The README says only "the report counts the chart parts and the locations" (diff lines 52-53). The brief's (c) asks only for the doc comment, so the spec and the brief differ here. Planning should say which binds.
- **(b) Ruling A 5's wording.** Ruling A 5 says "the report's count is of qualifiers whose bytes changed, and the documents say so". The new README text says only "counts the qualifiers renamed or removed". The field docs outside this diff may already say it, but I cannot see them.
- **(c) Sheet ranges on a rename.** `package.rs` says "A reference qualified with a sheet range is left by both and counted", and the README says "left as written and counted". The spec's Design says "counted" for a removal only. No count for sheet ranges appears among the new `RepairReport` fields in this diff. Whether a rename counts them is not shown in any primary here.
- **(d) A misleading comment.** The doc comment on `compare_with` says `kind_qualifier_lo_absent` is "as the renamed sheet's old name". The code tests only that the sheet is absent from LibreOffice's sheet order, not that it is the old name. The record README's wording ("a sheet its workbook does not hold") is the accurate one.
- **(e) A classification change.** `compare_with` also runs the qualifier classification on a removal (`Some(("", ...))`). That changes how part 2's differences are classified for the sheet modes, though not the normalisation. It is harmless in this run: `kind_qualifier` is 0 on removals.

**2. Do gate.log and comparison.txt contain every line the spec and the brief require? Verdict: yes, with two notes.**

Present:
- **The gate.** "PASS" for each of nine steps (1103-1115), host and i686.
- **Tests on both targets.** The survey's 25 tests on each (1270, 1422).
- **Five feature sets.** Test counts "none 545|refs 598|rowcol 647|refs-rowcol 742|all 1342" (5390-5391). Clippy and doc for none, refs, rowcol, refs+rowcol and all (6152-6195).
- **msrv.** "PASS msrv 1.89" (10042) and its eight commands (10045).
- **Sizes.** Format probe 989480 (10172), budget 456264 (10173), the repair's cost 55612 printed (10171).
- **Brief (c).** `remove_qualifiers` under `#[cfg(test)]` (905-906); the `hyperlinks_left` documentation, with a control against P2's version (907-917).
- **Brief (b).** Corpus lines are ids, edits, keys and counts only, and no list line is a corpus member's (16043-16044).
- **Refusals.** Per place and edit only (10310). Every message predates P3 (10311). No message in the log or under `<run>/gate` (16449).
- **The sample.** Matches part 2's (10304). LibreOffice wrote and skipped as expected (10471-10472). The open check is "opened 69 ok 69 fail 0 error 0" (10476).
- **The comparison's checks.** Every pair compared (16046), `unlisted_key` 0 (16048), unreadable 0 (16049).
- **Scans.** No U+2014 and no non-ASCII byte in the seven messages and 11 files (16420-16426). Privacy "7 commit(s), 3238 blob(s) scanned, 0 finding(s)" (16434).
- **End state.** Tree clean (844, 16440). "FINDING lines: 0", 0 not as expected, "yes" (16459-16462).

Notes:
- **(i)** The README's limits and the absence of an Excel claim are not checked by any line. The log only prints the README diff (967-1087), so they rest on reading it.
- **(ii)** The spec's Acceptance requires "the record's files scanned before the record commit". That cannot be in this log yet; it is still to be done.

**3. Does every number and quoted string in README-draft.md and the size record appear in a primary? Verdict: partly.**

Every gate.log line number cited in both files says what is claimed:
- Times 2/16461 and exit status 16463.
- Commits 824-831 and 841-844, the gate 918 and 1115, tests 1270/1422 and 5390/5391.
- msrv 10042/10045, sizes 10049-10173 and 10292-10311.
- LibreOffice 10471-10479, comparison 16046-16049, totals 16051-16143.
- Scans 16429/16434/16449/16455, summary 16459-16462.

Every total in "The comparison's totals" matches 16051-16142. The size record's figures (989480, 996220, 1066240, 1121852, the .text sizes, 533216, 2488, 6740, 55612, rustc 1.98.1, quick-xml and zip) all match. The line counts 5562 = 4662 + 643 (13 list lines) + 256 + 1 check out. 185 checks as expected and 40 controls check out by grep.

Not in any primary, or disagreeing:
- **Ruling H.** README-draft lines 5-6, 122, 187-188 and 201-204 describe ruling H and quote its points H 1 and H 2. Ruling H is not in the spec (the draft says it goes in later), so none of its content can be checked.
- **Dry runs.** The d1 driver sha256 `ad56e97f...` (line 176) is in no primary. Of `a70fbac0ef01...` (line 180) only the prefix `a70fbac0` is in ruling G. d2's "yes, 185 as expected, 0 not, 0 FINDING" (line 187) is not in a primary; only the logged run's 185 is. d1's 173/2/0 is in ruling G.
- **"The 13 differing texts" (line 152) disagrees with comparison.txt.** Its 13 list lines are 8 differing texts (4915-4919 and 5301-5303, which match `texts_differing` 8), 4 places on one side only (4983, 4984, 5237, 5304) and 1 series list line (5305).
- **"The three one-sheet workbooks" (line 146).** The skipped members are gen-full, gen-rule and gen-shared (comparison.txt). Only gen-full is shown to be one sheet, by a test in the diff. Refusal messages are never printed, so "one-sheet" for the other two is not in a primary.
- **The one-side breakdowns do not sum as written.** "On one side alone: 580" lists 1 + 40 + 518 = 559, and the remaining 21 links are in the previous bullet. Removal is the same: 522 against 1 + 500 + 21. Correct, but the bullet does not add up on its own.
- **"What goes to part 5" (lines 160-169).** It omits ruling G 5's fourth item (rule and cell texts on one side alone have part 2's causes). It adds the quoting style (ruling A 1) and the qualified name on a removal (ruling A 2), both of which the spec supports.
- **"Every refusal's message is one the core gave before P3."** The line exists (10311), but it does not say the messages are the last-sheet message.

**Privacy of gate.log and comparison.txt**

I found no line that looks like it carries a corpus sheet name, formula text, defined name, file name or error message. Corpus members appear only as 12-hex ids. The only lines with sheet names or formulas are generated members' list lines (comparison.txt 4915-4919, 4983-4984, 5237, 5301-5305), and those names are the fictional ones built in the diff. The corpus directory is masked as `<corpus>`, and there are no home paths. Refusals appear only as "15 remove call" (gate.log 10310). The one awk error (gate.log, in the controls) names a planted path, `<run>/ctl-nosuch`.

One indirect exposure, which is not a leak in these files: `plan.tsv` holds corpus file names, and `refusals.tsv` holds messages that ruling E 1 says can name a sheet. Both stay under the run directory. The draft says they are never committed (line 40), and the record commit should be checked against that.
