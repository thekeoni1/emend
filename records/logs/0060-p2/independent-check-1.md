# specs/0060 P2: independent check 1

A fresh subagent was given only the spec, planning's P2 brief (as text
in its brief), the doc commit bb0d432 and the code commit 3f1d55b, the
P1 record, the logged run.log and the driver (untracked) and the draft
report. It worked read-only, ran no build, and was briefed with no home
path. Its answer follows, extracted from its transcript.

One edit: the answer held one U+2014 (in its point (d)), which this
repository's texts do not carry; it is written here as "--". Nothing
else is changed. The answer's sha256 as extracted is
19f5169eb776683105e518a0e6d9736dff5a2aef16cc7d5debebb31411b5a3c7;
as committed below (from the line after "## The answer"), it is
23e7538c820191f28211df20072b55fec17021d89c11b57e83d7f0f811998c6f.
"/home" appears once in it, as the pattern of the grep it ran, not as
a path.

Its one disagreement, the draft report's statement that the logged
run's driver sha256 equals the one the dry run's log printed, cannot
be checked from a committed primary: the dry log is not committed. The
report attributes the statement to that log; nothing else was changed.

## The answer

Verdict: P2 passes. The code commit does what the spec's P2 and ruling B ask and nothing else; the log covers (a) to (h), some of it indirectly; one statement in the draft report can't be checked against any primary.

I worked read-only: I edited, created or committed nothing and ran no build or gate.

**Q1. Does the code commit 3f1d55b do what P2 and ruling B say, and nothing else? Yes.**

- **Files touched:** `git show 3f1d55b` changes only `CHANGELOG.md`, `README.md` and `docs/measurements.md`. The doc commit bb0d432 changes only `ROADMAP.md` and the 0060 spec. I computed the sha256 of all five files myself and each matches the brief and the commit messages (README f207ef32..., measurements d2fa4821..., CHANGELOG b8dcacf3..., spec 1d1c4c3e..., ROADMAP 148a32a0...).
- **Costs, checked one by one:** every cost in `README.md` lines 198-211 and `docs/measurements.md` lines 53-66 matches the record's cost column (`records/size-0060-2026-12-12-e629446.md` lines 70-84):

  | Feature | Cost |
  |---|---|
  | `dates` | 4824 |
  | `rowcol` | 76792 |
  | `metadata` | 52048 |
  | `rules` | 48872 |
  | `tables` | 48608 |
  | `comments` | 66516 |
  | `images` | 58056 |
  | `richtext` | 13640 |
  | `sheetprops` | 27204 |
  | `read` | 113224 |
  | `copy` | 13508 |
  | `charts` | 168160 |
  | `refs` | 58332 |
  | `autofit` | 104040 and 54000 |

  A grep found none of the old figures (4840, 76872, 49748 and the rest) left in the README, `docs/` or the CHANGELOG.
- **refs:** 996316 - 989576 = 6740. Both numbers come from the record's probe table (lines 50 and 35). The subtraction is written out at `docs/measurements.md` line 65, as ruling B2 asks; the README row (line 210) gives 6740 alone.
- **Sources:**
  - README source 4 (line 312) is the record alone.
  - `docs/measurements.md` source 21 (line 295) is new and added at the end, so nothing is renumbered.
  - Sources 18 and 19 are still listed (lines 292-293).
  - Every row in the size table cites [21].
  - The earlier-readings sentence cites [18] [19] (lines 45-49).
  - The `probe-emend-fullstyles-write-xml` sentence keeps [18] (lines 70-71).
- **CHANGELOG:** one entry under Unreleased / Changed (lines 13-20). I checked each claim:
  - "Ten ... from the oldest of three records": the old README source 4 used m6p6 for ten features.
  - "up to 2412 (`tables`)": 48608 - 46196 = 2412, the largest change.
  - "largest difference is 128": `comments` in the record.
  - "6740": as above.
- **Commit messages:** both are ASCII and end with the Co-Authored-By line only.
- **Minor, not a disagreement:** the `docs/measurements.md` sentence "No cost differs from its newest earlier reading by more than 128" cites only [18] [19]. For `rowcol`, `read`, `refs` and `autofit`, the newest earlier reading is the gate log ([6]), not those two records. The claim itself is true by the record. Ruling B2's remark that Milestone 10 part 1 measured the same 6740 is not in the documents, but the ruling doesn't require it.

**Q2. Does the log contain every line the brief (a) to (h) requires? Yes.** Line numbers are in `records/logs/0060-p2/run.log`.

- **(a)** The fifteen costs as read from the record are at lines 375-390 (`cat rec-costs`). The per-feature comparisons are at lines 395-436 and require each cell to hold exactly the record's set of figures. "Fourteen rows" is at line 437. That the figures are read from the record and not typed in is shown only by the driver (`0060-p2-run.sh` lines 183 and 198-208), not by the log itself.
- **(b)** Line 393 prints 996316 - 989576 = 6740; line 394 checks it.
- **(c)** Lines 442-445; line 440 adds that every row cites [21].
- **(d)** Lines 366-369, run against e629446. The diff line itself shows the paths as `<those paths>`, so the actual list appears only in the note at line 366 (12 paths: Cargo.lock plus 11 Cargo.toml) -- an indirect showing.
- **(e)** Line 360.
- **(f)** The nine PASS lines and the exit-0 check, lines 451-461.
- **(g)** Lines 648-649 (89 and 89, the same).
- **(h)**
  - ANTHROPIC_API_KEY unset: line 328.
  - Tree clean at start (line 348) and at end (line 659).
  - No home path: line 674. That line is the driver's own count; I also grepped the log and the driver for `/home` and found 0 in each.

The script copied into the log is byte-identical to the untracked driver, whose sha256 is e9135e19..., matching log line 10. The record's sha256 at e2d6b51 is c741c50b..., matching the check at line 374.

**Q3. Does every number and quoted string in the draft report appear in a primary? Yes, with one exception.**

- **Verified:**
  - All seven sha256 values.
  - The log's sha256 (1fa0c515...) and its 674 lines.
  - 74 checks as expected, 0 not, exit status 0.
  - "0 home paths", "11" Cargo.toml (12 paths minus Cargo.lock, an inference from line 366), "nine PASS", 89 files.
  - 2 commits, 3368 blobs, 0 findings (line 654).
  - The parent e2d6b51.
- **Not in any primary:** "the same sha256 the dry run's log printed; that log is not committed" (report line 7). No primary I was given contains the dry run's log, so I couldn't check it. "Logged run, once" can likewise be supported only by there being one log.

Verdict: P2 passes on all three questions; the only unverifiable item is the dry-run sha256 statement in the draft report.
