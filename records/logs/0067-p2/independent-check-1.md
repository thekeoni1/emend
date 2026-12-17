# specs/0067 P2: independent check 1

A fresh subagent was given only the spec (specs/0067 at b10718a, with
rulings G and H), planning's ruling I (a text file), the diff of the
three texts 3b0a8a9..b10718a, the two records, the driver, the logs of
d1 and of the logged run, and the draft README. It worked read-only and
was briefed with no home path. Its answer follows verbatim, extracted
from its transcript. The answer's sha256 is
260c3038290f238a05086177c46d441b67d70a3bf33b23513cc786305580e275.
It holds no home or tmp path. It holds one character outside ASCII,
U+2212 (a minus sign, in "39 - 17"), kept as written.

The answer was given after the logged run and before this record's
commit. Its disagreements are not fixed here: the texts are planning's,
and under ruling G 4 a sentence a record does not support is a question
for planning, not an edit. They are listed in the README's findings and
put to planning with this record.

---

The harness put a project CLAUDE.md, a memory index and a git status into my context. I did not use any of them as evidence. Everything below comes from the files in `<ic>`, cited by file name and line.

## 1. Does the change do what rulings G and H say, and nothing else? **Partly**

**What matches.** I read every added sentence against the two records. Every table figure matches a record, including:
- the round-trip rows: record-office-oxide.md 34-37, 43-46, 56-59, 65-68; record-ironcalc.md 33-34, 40-41;
- the values and split tables: record-ironcalc.md 49-52, 79-82;
- the root-cell function counts (68, 25, 24, 2, 2, 15): record-ironcalc.md 100-112;
- the 588 error cells: record-ironcalc.md 56.

The H 1 to H 9 corrections are all in the texts.

The G 4 cautions are present:
- **Decision 2 (function set):** README at texts.diff 88-89, measurements.md at 172-173 and 201.
- **Day source:** texts.diff 89-90 and 202-204, supported by record-ironcalc.md 5 and 21.
- **Unread workbook (215 cells):** texts.diff 90-91 and 205-206, supported by record-ironcalc.md 24 and 61.
- **What office_oxide kept (ruling E 4):** texts.diff 34-36, 44, 136-137 and 150-153 say it dropped nothing, recompressed 625 or 745 entries, and changed only the content types and relationships parts. This is supported by record-office-oxide.md 36, 45, 58 and 67.

**Sentences a record does not support:**
1. texts.diff 241-243: "Excel wrote 17 of the 39 workbooks; in the other 22 the cached value is what another producer saved."
   - 22 is a derived figure (17 + 5, or 39 − 17). The record prints "17 were written by another producer and 5 name no producer" (record-ironcalc.md 71) and never prints 22.
   - This is the same class of figure as the sums ruling H 9 removed.
   - The number check passed it only because "22" appears in unrelated per-workbook rows (record-ironcalc.md 137, 146, 164; record-office-oxide.md 105, 123, 159).
2. texts.diff 44: "read many Office formats". Neither record says anything about formats other than xlsx.
3. texts.diff 54: "`office_oxide` is the nearest to emend's job". This is a judgement, not a record finding.
4. texts.diff 119-120: "the same two ops over the same 39 workbooks as the `umya-spreadsheet` comparison". Neither record mentions the umya comparison. Only the spec (Amendment 1) supports it.
5. texts.diff 121: "a small cell edit on the first sheet". The record says this of office_oxide's edit (record-office-oxide.md 11, 23). For emend's sample it gives only `--edit-sample` (line 24).
6. texts.diff 17-19 (CHANGELOG): the tools "are outside the workspace and are not part of the published crates". The records do not say this. Spec decision 1 supports it.

**A selective omission (not a false statement).** texts.diff 160-164 gives the round-trip wall times, and the peak RSS for both round trip and edit. It leaves out the edit's largest wall time, which is the one figure where emend is slower: 4.16 s against office_oxide's 2.07 s (record-office-oxide.md 35, 37).

**Minor wording points:**
- texts.diff 85-86 calls 263528 "formula cells in all 39 workbooks". The record counts the formula cells `calc-survey --whole` reads (record-ironcalc.md 45).
- texts.diff 191 says "each workbook" was evaluated whole, but one workbook was not imported.

**"Nothing else."** Only the three texts change. The driver's FROM..HEAD check also allows specs/0067 and ROADMAP.md (0067-p2-run.sh 105), which loosens G 2's literal "no file but the three". Ruling I 1 accepts this.

**Do the driver's checks match G 2 and G 3, each with a control?**
- **Paths:** check plus control at 0067-p2-run.sh 203-211. Matches.
- **Numbers:** check plus control at 213-221.
  - Weakness: the "known" set is every digit run in both records. That includes fragments of the hex ids and hashes, 506 distinct values in all, so a number passes if it appears anywhere. The 22 above is a real case of this.
- **Removed lines:** check plus control at 223-231. Matches.
- **Files changed:** the control at 106-107 exercises only `among_texts` (the BASE..HEAD check). The exact five-file comparison at line 105 has no control, although the control's label says "comparisons".
- **Gate (G 3):** at 233-242, nine named PASS lines with host and i686 among them. Matches.

## 2. Do the logs contain every line ruling G requires? **Yes**

All of these are in run.log:
- **Driver hash:** line 5, the sha256 ruling I 2 names.
- **Tip and clean tree:** tip b10718a at line 13, clean tree at line 10.
- **Files changed:** lines 21-33, with the control at line 33.
- **Paths:** lines 44-57, with the control at 51-57.
- **Numbers:** lines 58-71, with the control at 65-71.
- **Removed lines:** lines 72-84, with the control at 79-84.
- **Gate:** lines 85-100, with PASS host at 87, PASS i686 at 88, 9 PASS and 0 FAIL at 96, and exit 0 at 97.
- **Totals:** 0 FINDING and 0 STOP, exit 0 at line 111. 21 lines end "as-expected" and none ends ": no".

dry-d1-run.log differs from run.log only at lines 2-3 (run name and start time) and line 109 (end time).

The gate's own step logs are not kept. The draft records this as a limit.

## 3. Does every number and quoted string in draft-README.md appear in a primary? **Yes, with one caveat**

- **Line references:** every cited run.log line range is correct (draft 8, 18-19, 45-68).
- **Commits:** the commit list matches run.log 15-20, reversed.
- **Counts:** 21 / 0, 10 / 42 / 21, 29 / 20, 136 / 69, 14 / 3, 4.5G and the run times all match run.log.
- **Hashes:** I computed sha256 for run.log (5415433896...), dry-d1-run.log (546a550966...) and the driver (67088164...). All three equal draft lines 35-37.
- **Caveat, draft line 23:** "it found 310" comes from a by-hand trial that, as the draft says, was not logged. Spec H 9 names two sums, "4 and 310". The draft mentions only 310. That may be right, since 4 occurs in the records and would pass the number check, but no primary shows it.

## Corpus content

None found in the texts, the logs or the draft. The records hold only workbook ids and hashes, plus fictional edit values that come from the openpyxl edit op.

## Disagreements to raise with planning

1. The "22" in measurements.md (texts.diff 242) is a derived figure that is in no record. It passed only by an unrelated occurrence, so it has the same defect as the sums ruling H 9 removed.
2. The number check, as built, cannot catch this class of figure.
3. The files-changed control does not cover the five-file comparison.
