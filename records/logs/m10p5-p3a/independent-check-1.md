# M10 part 5 P3a: independent check 1

A fresh subagent given only the spec excerpt (rulings G to I of specs/0058),
planning's message holding ruling J, the diff a8b8ddb..78faaee, the record as
drafted (README, gate.log and the other files here, the size record), dry run
d3's log, the driver's diff from the STOP 2 version and the draft report,
read-only. Its answer follows verbatim, extracted from its transcript; the
answer's sha256 is b635fc51847ee31f52202fd4d8991369c9d4317b2ba0a71e83a05a7036b8801d.

---

**Q1. PARTLY. The diff does what rulings G, H, I and J say, and I found nothing extra. Two points could not be checked against their source.**

- **Removal forms (H 3, I 1, I 2), commit 95aded1.** `remove_qualifiers_counting` in `crates/emend/src/refs/repair.rs` does the following:
  - A span qualified by the removed sheet becomes `#REF!` whole. That covers names, calls and error literals too, as I 1 says.
  - For a sheet range, `moved_range` handles the cases this way:
    - removed sheet at both ends: `#REF!` whole;
    - removed sheet at one end: that end moves to the neighbouring sheet, and becomes a single sheet when the two ends meet;
    - removed sheet strictly between the ends, or at neither end: left alone.
  - Quoting goes through `range_text`, following 0056's rules A and B.
  - In `package/repair.rs`, `order` is taken from worksheets only (filter `SheetKind::Worksheet`), as I 2 asks.
  - Chart `c:f` go through the same rule and their caches are left. Hyperlinks are not touched.
  - The commit message says a chart rewrite alone sets no fullCalcOnLoad (I 6).
  - gate.log lines 4590 to 4622 show emend's output matching each of Excel's forms from H 2 (lines 4607 to 4615) and the inferred forms (lines 4616 to 4620).
- **General rule (H 4, I 3), commit a023d65.** The doc comment states rules 1 to 5. The code truncates the integer digits, takes one decimal fewer on a carry, uses 9 decimals from 1E-4 to 1, and below 1E-4 uses the shortest text if it fits in 11 characters, otherwise scientific. The tests cover the three values Excel showed and the eight predictions.
  - **Unverified:** the P3a design note that I 3 points to was not among my inputs. I checked the code against its own doc comment and commit message, not against the note.
- **Set additions (H 5, I 4, J 1, J 2), commits 81df77a and 78faaee.**
  - Case 2 gains A8 to A11, the name GoneLocal scoped to the removed sheet, a conditional-format rule and A12 `SUM(Gone!B2:Gone!B4)`.
  - Columns F1 to M1 hold the General probes: a negative, 12 digits, 11 characters as an integer, 5e-10, 1e-9 at 11 characters, a carry, and 0.12345678901.
  - There is no validation, as J 2 says.
  - The unit test for A12 (`SUM(#REF!:#REF!)`, 2) is in the same commit as the cell (78faaee).
- **Driver (J 3).** The diff from 1b7d73c6 (`p3a-driver-diff-d2-to-logged.txt`) changes only these: the sixth subject, the added files line, `WANT_COUNT=6`, 407 items, 15 case 2 items, and the wording "five" to "six" in a comment and a label. The changed-file count stays 12, which is correct: 78faaee touches only files already in the list.
- **Unverified:** I 6 says "the report's counts are renamed as proposed". The diff renames no field. It adds `sheet_ranges_changed` and gives `chart_parts` a new meaning (parts with an unreadable `c:f` during a removal). The proposal is not among my inputs, so I cannot confirm this is what was proposed.
- **Cosmetic, older than this phase:** the label at gate.log line 3927 reads "the Numbers sheet 24 more", but the expected value is 48. This label was already in 1b7d73c6, and J 3 rightly left it unchanged.

**Q2. YES.**

- **d3** (sha256 0d29d4b5..., same as `sha256sum` gives) has 190 lines ending "as-expected" after the driver print, none ending ": no", "FINDING lines: 0" and "checks and controls not as expected: 0" (lines 4997 and 4998), "all as expected: yes" (line 5000) and exit status 0 (line 5006). Its invocation form matches the logged run's (line 10).
- **The logged run** gives the same counts: 190 lines ending "as-expected", 5 of them controls, 0 no, 0 FINDING, exit 0. Its lines show:
  - free space 212 GiB against the 40 GiB stop (lines 650 and 651);
  - 39 workbooks in the corpus (line 654);
  - the API key unset (line 655);
  - a clean tree at the start and end, and HEAD unmoved (lines 663, 4992, 4993);
  - 6 commits with their subjects (from line 671);
  - the gate PASS (line 827);
  - 1389 tests on the host and 1389 on i686 (lines 2235, 3654, 3667);
  - both generations matching (line 3830);
  - LibreOffice opening 13 of 13 outputs (line 4641);
  - a check that the stage and zip did not exist before the run, then the stage and zip checks (lines 4648 to 4715);
  - the sizes, budget and costs (lines 4733 to 4907);
  - the corpus removal as counts only, with no names, and LibreOffice opening 99 of 99 outputs (lines 4911 to 4963);
  - the privacy scan: 6 commits, 0 findings (line 4985);
  - the target's size, 3825373184, printed and the target removed last (lines 5001 to 5005).
- **One gap:** the log does not show that the stage root was the corpus work directory. The path is scrubbed to `<stage-root>`, so that part of J 3 rests on the implementer's word.

**Q3. PARTLY. Everything I could check matches; a few figures have no primary among my inputs.**

**Checked and matching:**
- The sha256 of all four record files and the d3 log.
- The six commits and their subjects.
- The run's start and end times (lines 2 and 4999).
- The driver print, 633 lines (lines 13 to 645), which equals the driver file.
- The rest of the README's cited line numbers and values:

| What | Value | Where |
|---|---|---|
| Tests | 6, 19 ok | lines 3685, 3756 |
| Items | 407; 15 and 48 | lines 3778, 3927 |
| Checklist lines to fill | 25 | line 3930 |
| Stage files | 24 | line 4676 |
| Corpus workbooks hashed | 39 | lines 4706, 4707 |
| A12 as written | `SUM(#REF!:#REF!)` | line 4601 |
| Zip | 137785 bytes, a9632da2... | line 4715 |
| c02 also changes | `xl/charts/chart1.xml` | line 4136 |

- Size table:
  - Section bytes: 989576, 1066352, 1124684, 1102784, 1093616 and 1156784.
  - .text bytes: 771795, 840563, 890307, 873587, 859423 and 916063.
  - Toolchain: lines 657 and 658.
  - Budget: 456360, 2392 under 458752 (lines 4903 and 4904).
  - Costs: 58332 (+2720), 104040 (+764) and 54000 (+780) (lines 4905 to 4907).
  - The recorded figures 55612, 103276, 53220 and 533216 appear in the size records cited.
- Corpus counts: 112, 13, 0, 99, texts lost 0, chart_formulas_changed 11, chart_parts 0. The earlier run's 112, 13, 99 and chart_parts 7 are in `records/logs/m10p3-p2/removal.txt` lines 547 to 557.
- The draft report's figures all match these.

**No primary among my inputs:**
- d1: driver bb080d25..., log 937759d9..., "found 37", "two with another extension".
- d2: the log hash fff1cbf5... appears only in planning's message (as a prefix). The "186 as-expected" count has no primary.
- "with the corpus work directory as the stage root" (see Q2).

**Comparison to qualify:** the README sets the earlier run's `chart_parts 7` beside this run's `chart_parts 0`. Commit 95aded1 changed what `chart_parts` counts, so these are not like for like. The README says only "its series left" and should state the change of meaning.

`independent-check-1.md` is listed in the README's file table and does not exist yet, as expected before the record commit.
