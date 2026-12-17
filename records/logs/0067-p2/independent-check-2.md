# specs/0067 P2: independent check 2 (the changed sentences, run 3)

Ruling K 4 asked for a second independent check on the changed
sentences alone. A fresh subagent was given only the spec (specs/0067
at 8e415dc, rulings G to J), the diff of README.md and
docs/measurements.md b10718a..8e415dc, the two records, independent
check 1, the log of run 3 and the log of the failed run 2. It worked
read-only and was briefed with no home path. Its answer follows
verbatim, extracted from its transcript. The answer's sha256 is
f798c3017fff3541b6cc937d2c7135647ed9224657fddd94ec725b8eb4d36df1.
It holds no home or tmp path and no byte outside ASCII, so nothing in it
is changed.

A briefing omission by the implementing session: rulings K and L were
given by planning's messages, drafted outside the tree and written into
the spec after the run. Unlike independent check 1, which had its ruling
message as a file, this check was not given those messages. Its
disagreements 1 and 2 under question 2, and its question 3 ("ruling L
is not in spec-0067.md"), follow from that: ruling K accepted the
driver 83293250 and named the stale label, and ruling L recorded run
2's failure, ordered fix (a) and gave the word for run 3 with the
driver a2af3edc. The check was not repeated. Its disagreement 3 (the
stale "ruling H 9" label) is the one ruling K 1 let stand.

---

The harness put a project CLAUDE.md, a memory index and a git status into my context. I did not use any of them as evidence. Everything below comes from the files in `<ic>`.

## 1. Do the changed sentences do what ruling J items 1 to 4 say, and nothing else? **Yes**

There are six hunks. Each maps to a J item, and every changed sentence is supported by a record.

**README, hunk 1 (J 3), changed-sentences.diff 17-23:**
> "`office_oxide` also sets cells in an existing workbook: in the same measurement it wrote a new zip and kept the content of every part but the content types part and the relationships parts, which it wrote again. emend leaves all of those bytes as they were [13]."

- Support: record-office-oxide.md 7 (documented read-modify-write), 11 and 23 (`set_cell`).
- The rest of the sentence is unchanged text. The ironcalc sentence (diff 21-23) is a word-for-word rewrap of diff 13-16.
- Numbers: none.

**README, hunk 2 (J 4), diff 31-33:**
> "of the 263528 formula cells read in the 39 workbooks, `ironcalc`'s value agreed with the cached value in 262042 and `emend-calc`'s in 263043."

- Support: record-ironcalc.md 45 ("Each formula cell `calc-survey --whole` reads"), 51 and 52.
- Numbers: 263528, 262042, 263043 and 39 are all in the record.

**measurements.md, hunk 3 (J 3), diff 49-53:**
> "comparison ran two ops over the 39 workbooks: a roundtrip, which opens and saves with no change, and an edit. The `office_oxide` program adds a number, a text and a boolean in a new row after the last of the first sheet; emend's edit is its sample, described above."

- Support: record-office-oxide.md 28 and 34-37 (39 workbooks, two ops), 11 and 23 (the office_oxide edit: first worksheet, the row below M), 24 (emend `--edit-sample`).
- The umya reference and the judgement are gone, as J 3 says.
- "described above" points at text outside the diff, which I could not see.

**measurements.md, hunk 4 (J 2), diff 61-62:**
> "The edit's largest wall time was 4.16 s for emend and 2.07 s for `office_oxide` [32]."

- Support: record-office-oxide.md 35 (emend edit, 4.16) and 37 (office_oxide edit, 2.07).

**measurements.md, hunk 5 (J 4), diff 71:**
> "`ironcalc` evaluated each workbook it imported"

- Support: record-ironcalc.md 20 (load, then evaluate) and 24 (one workbook refused at import).

**measurements.md, hunk 6 (J 1), diff 81-82:**
> "Excel wrote 17 of the 39 workbooks. Another producer wrote 17 and 5 name none; in those the cached value is what that producer saved."

- Support: record-ironcalc.md 71, almost word for word. The 22 is gone.

**Numbers in no record as written:** none. I checked each number by hand, because the driver's number check only proves that a number appears somewhere in a record. The 22 passed that check in run 1 the same way (independent-check-1.md 43).

**Changes beyond J's items:** none. The only extras are rewraps.

## 2. Does run-3.log show every check passing with its control, the gate's nine steps on both targets, and the tip 8e415dc? **Yes, with three disagreements**

What the log shows:
- Tip 8e415dc at line 13, clean tree at 10, API key unset at 8.
- Step 2: the check at 41, with controls at 42 and 43. The five-file comparison now has a control (42), which answers J 5.
- Step 3: text hashes and an ASCII check at 45-53. The CHANGELOG hash is unchanged.
- Paths: check at 56-60, control at 61-67.
- Numbers: check at 69-74, control at 75-81.
- Removed lines: check at 83-88, control at 89-94.
- Gate: nine PASS lines at 97-105, with host at 97 and i686 at 98. 9 PASS and 0 FAIL at 106, exit 0 at 107, clean tree after the gate at 110.
- Totals: 0 FINDING, 0 STOP, exit 0 at 112-121.

Disagreements:
1. **The driver is in no ruling.** Its sha256 is a2af3edc... (line 5). Neither that nor run-2's 83293250... is named in spec-0067.md, and J 6 allows only the text hashes and BASE to change in the driver. Run 3's step 2 also changed after run 2: it now allows run 1's five record files and has a new control (41-42). That change goes beyond J 6.
2. **Line 41 cites "ruling L 2", and spec-0067.md has no ruling L.** The spec's last ruling is J (582-618).
3. **Lines 25 and 29 mislabel BASE.** They call 6601cab "the ruling H 9 doc commit", but line 16 shows 6601cab is the rulings I and J doc commit. The ruling H 9 doc commit is f2e20e4 (line 19). Line 29 also says "the three texts alone" while listing two files. The "one at least" wording covers this, but it reads oddly.

## 3. Does run-2-failed.log stop where and why ruling L says? **Cannot verify: ruling L is not in spec-0067.md**

What the log shows:
- The run stops at step 2. At line 41 the 3b0a8a9..HEAD file list includes the five `records/logs/0067-p2/*` files from run 1's record commit 4af271c (listed at 35-39), and the allowed set (texts, specs/0067, ROADMAP.md) gives "no".
- Line 42 is the STOP. No target was built (48), and the exit status is 1 (51).

This is a real defect in the driver's expected file list. It is the same comparison that J 5 says had no control.

On the run naming: J 6 (615-616) provides for one second logged run, named run 2. That is this failed run. Run 3 started at 20:43:23Z, 78 seconds after run 2 (20:42:05Z), with a changed driver. Nothing in the spec I was given rules on that fix or authorises a third run.

## Corpus content

None in the diff, the logs or my answer. The records hold only hex ids and hashes, plus the fictional edit values from the openpyxl op (record-office-oxide.md 11).

## Disagreements, in short

- No ruling L exists in spec-0067.md, yet run-3.log line 41 cites it. Both run-2's and run-3's driver hashes are unruled, and the step-2 change exceeds J 6's "nothing else".
- Run 3 was run without a ruling recorded in the spec I was given.
- Run-3.log lines 25 and 29 mislabel 6601cab as the ruling H 9 doc commit.
