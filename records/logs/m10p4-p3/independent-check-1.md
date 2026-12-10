# Independent check 1, Milestone 10 part 4 P3

A fresh general-purpose subagent, given none of the conversation, read
eight frozen files under `<phase>/ic/` (sha256 in `<phase>/ic-inputs.sha256`):
the spec at 1a617da (7bd11da8fde6454cb69c9c18a704b6a219695be250957438e10d2a619052e41a),
the diff 4524dee..1a617da
(d3816f6dd1f7808afb1f5f11496698394f66131765228003ae49f99f2a785c0e),
the README draft
(fbad02dadc9d3dbea8b2ce223aa6642142c30a2bfcc305b6748cbb2da58871a4),
gate.log (dbfa5a64c118116e4242ac88881b96d751f9b236d9ccae6c3c58ffc536651674),
compare.txt, fit.txt and write.txt (as in the README's table) and the size
record (9a5277cc6d3668a517c5086b3809baa727b35161548332ea51cfbf5e10489f6f),
and answered the three questions of CLAUDE.md. Its answer follows
verbatim, extracted from the agent's transcript (its last assistant
text, sha256
830112932cd1278f6503489f9624a50df3ba3fb4e93a681db2d588eace05cfe2).

---

1. PARTLY. The diff does what P3 and rulings H and I call for, but I found several small faults.
- Tests: (a) is at range.diff 206-246, covering both `Error::Xml` from `sheet_settings` and the cells' error, and the docs name both (154-157, 167-171). (b) is at 280-332, both orders, for the fit and for `set_column_width`. (c) is at 188-198: the 15-point case now gives 10, which matches its own comment (10.14). Ruling H 2's change is one line (180-181) with its test (248-278); gate.log 1046-1047 shows 0 non-doc lines changed after it.
- ref-survey: the refusal attribution replays the reads (722-783). It assumes the fit's read order, which the diff cannot show because the fit's body is outside it. The `workbook` call has no control (gate.log 7608: 0). The `<cols>` cut is at 1421-1479 and the column lines at 1245-1255.
- Fault: `<n>` in a column line is a per-workbook ordinal (1238), not the column number. The module doc at 588 does not say so.
- Fault: in `--autofit-compare`, "small" is decided by the compared columns' own cells (1274, 1281), not the workbook's fit. The tool doc's "the two scale workbooks ... are left out" (625-627) is wrong for this mode. It is harmless only because none of the four compared ids is a large workbook (fit.txt cells_measured 45/268/204/237).
- `cut_cols` uses `usize` positions (1427, 1450). It is a tool, but the CLAUDE.md u64 rule names file positions.
- Docs: families, licences, the name mapping, Aptos Narrow, the limits, "does not hold" (33), no mean, and the sizes cited from the new record (24, 143-145) are all present. One doc line is left unwrapped (137). The point 6 limit "estimated formats" is there (68-70).
- Nothing outside the spec, apart from the ROADMAP P2 row update (100), which ruling G's verification implies.

2. YES for the log, with notes on the outputs.
- The log holds the gate (1113), the tests on both targets (1161-1163, 1209-1211), msrv (6619), the sizes checked (6733-6739), the survey (6748, 6773-6774), the comparison (6776-6970), the fit with refusals by call (6972-7270), the write (7295-7455), the harness and `<cols>`-alone (7469-7474), LibreOffice (7480-7481), the controls (7570-7650), the document figures (7654-7665), the scans (7669-7681) and the clean tree (7687).
- It ends with 0 FINDING (7695), 0 not as expected (7696), "all as expected: yes" (7698) and exit 0 (7699).
- The record's files are scanned outside the log, the accepted practice (spec 470-471).
- Outputs: they hold ids, keys, counts and classes only.
- Fault (borderline): compare.txt 1-47 holds per-column character counts of the corpus's widest strings (11, 13, 30, 141, 92). These are counts, and ruling I 1 quotes them, but they are derived from cell text lengths. Point 7 allows counts, so this is acceptable but worth planning's eye.
- write.txt's two "sample none" lines are ids. No names appear in any of the three.

3. PARTLY. Most figures in README-draft.md check out against the primaries.
- Checked lines: 2, 7697, 7699, 11, 1100, 1113, 1161-1163, 1209-1211, 1252, 1253, 1269, 2667, 2695, 6619, 6733-6739, 6748 (1498 at 6749), 6773, 6774, 6909, 6918-6930, 6931-6948, 6968-6970, 7267-7293, 7455, 7459, 7469, 7470, 7474, 7480, 7570, 7635-7643, 7654-7665, 7669-7681, 7687, 7695-7698.
- Counted myself: 158 as-expected lines, 24 of them controls. The survey shifts (48 to 50, 14 to 12, 523194 to 523198, 365 to 361) are at 6753-6764. The fit table matches fit.txt.
- I recomputed the signed mean (154.737/12 = 12.895; -4.369/10 = -0.437) and the buckets from compare.txt.
- Fault: "155 cells with a value" (README-draft 132; README diff 78) is printed nowhere. It is 153 + 2 derived, and line 6914 checks equality without printing a number.
- Fault: "line 6914" is cited for 155, but that line holds no figure.
- Fault: "the same without the two scale workbooks" (130-131) holds only by inference from fit.txt. The tool's "small" is not defined that way in compare mode (see 1).
- Unsupported by any primary: dry runs d1-d4, the driver hashes 9cd90a25, 7d198f06 and 77441c56, and their counts. The draft says so itself (61-62). Only 77441c56 and d3's "150 ... 1 not" are in the spec (527-528).
- size-record.md: all probe totals, the .text bytes (gate.log 6629, 6655, 6681, 6707), the toolchain (820), 533216 (6727) and the arithmetic check out (2488, 103276, 53220).
- Unsupported, record clause: "measured outside a logged run, on the tree of aefd5db exported with `git archive`". No primary shows a measurement at aefd5db; the log measures at 1a617da. The doc-only claim is supported by gate.log 1046-1047.
- Unsupported, record clause: "adds 48 bytes to the read-and-autofit probe and none to the autofit probe". The "none" follows from P2's 989480 and 103276 (spec 451-453). The "48 to that probe" needs P2's read-probe figure, which no primary gives; only the 48-byte change in the difference is shown.
- Unsupported, record clause: "Profile ... unchanged since P2". No log line checks it.
- Unsupported, record clause: the existence of records/size-m10p4-2026-12-10-e38e794.md is not shown.
