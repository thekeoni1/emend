# Independent check 1 of Milestone 11 part 6 P4

A fresh agent, given only the spec, the diff 30f2861..0c8cc0d, the draft
of README.md, and the logs of the three runs with the gate and
packaging outputs, answered the three questions of CLAUDE.md. Its answer
follows verbatim.

## Independent check (P4, 30f2861..0c8cc0d)

**Q1. Does the diff do what P4 and rulings O to R say, and nothing else?** Yes, with exceptions.

The diff covers what the rulings ask for:
- **Manifests.** `emend` and `emend-calc` read 0.3.0, `publish = false` is gone, `emend` is depended on by version and path, the package fields match `emend`'s, and the lock agrees.
- **README and licences.** `crates/emend-calc/README.md` and both licence files are added.
- **T14.** Rust 1.89 is stated, `scripts/msrv.sh` covers both crates by default, and the workflow calls it with no argument (msrv.yml:32). Only the workflow's comment changed.
- **P 1.** Exactly five modules are made private: aggregate, criteria, lookup, numeric, text. Their broken links are turned into code spans.
- **M 1 to M 3.** Done in 6221dac, comments only.
- **Q 2 to Q 6.** Done. `docs/calculation.md` lines 223 to 224 have ABS(1,2) and #FOO!, and the phrase "85 compared values that differ" is in both pages.
- **R 2.** Done in 0c8cc0d: four files, 34 lines in and 34 out.

Exceptions and doubts:
1. **Orphaned footnote.** README note 5 (`records/logs/m10p5-p4/gate.log`, line 415) is no longer cited anywhere: `grep -c '\[5\]' README.md` gives 0. The core-size sentence moved from [5] to [11] and the note was left behind.
2. **New CHANGELOG section.** CHANGELOG gains a "### Measured" section. No ruling asks for it, but it is harmless.
3. **Loose README sentence.** It says desktop Excel "calculated 1045 generated cases in two rounds". Round 1 had 1003 cases, of which 389 were read (`docs/measurements.md` 204 to 206). The same kind of looseness ruling Q 4 corrected elsewhere.
4. **Ruling O 1, two points not reflected.** The texts do not say that the late fixes rest on tests (G 9), or that the comparison against round 2's values is planning's (I 12). `docs/measurements.md` 208 and `docs/calculation.md` 262 state "leave none" with no attribution. The other O 1 points are present: `<>` with a date at calculation.md 189, and 147 probe workbooks (136 opened as they are, 11 by repair).
5. **Gate script.** The `check.sh` hygiene step now reads four versions instead of three. It is a reasonable reading of T14 ("the msrv check covers it"), but no ruling names `check.sh`.

**Q2. Do the logs contain every line the spec requires?** Yes.

- **P 5.** run.log 2942 to 2943: Excel-written 1640/1633/3/2/2/0; all workbooks 263528/263043/175. The sum check is at 2944.
- **P 6 and R 2.** Sizes at 2333 to 2340.
- **P 8.** Commands 1 to 4 are at log lines 3009 to 3068. Each exits 0. "no offline command shows a request" is checked. Command 4 prints no line naming emend-calc and has one "Packaging emend v0.3.0".
- **P 10.** Target size at 3206: 8334059364.
- **Q 8.** The dry-run 2 driver's sha256 matches.
- **R 3.** Each marker is compared with its text (2959 to 2992), and "figure findings: 0".

One flaw: line 3005 of the logged run still prints "the markers stand until the commit after this dry run's stop writes them". That is a stale dry-run message.

**Q3. Does every number and quoted string in the report appear in a primary?** Yes, with two exceptions.

Verified:
- All 11 sha256 values in record/ match. The three logs equal their staged copies.
- Commit hashes and subjects match `git log`.
- Run counts by grep: 182/2, 203/0, 215/0. FINDING lines are 0 in all three runs, exit codes are 1/0/0, and the start and end times match.
- Cited lines: 2333 and 2335 to 2340, and 2942 to 2943.
- Tests 59/2071/230; public items 23/17/3/11/11; sixteen msrv commands; 40 markers; 47 cited paths; "1 written, 0 kept"; `<f>A1*3</f><v>15</v>`; privacy 18 commits with 0 findings; 39 workbooks.
- The fc2fcf6 amend: the reflog and the identical trees (c22d900...) confirm it, and fc2fcf6's message has 2 trailer-like lines (3 and 11).

Not matched:
1. **Repository target size.** "29857144539 bytes" (report line 168) appears in no log or record file.
2. **Home-path scan scope.** The report says the scan covered `crates`, `tools`, `docs`, the README and the CHANGELOG. The log's check line says "crates, tools or the texts". The command actually run does cover docs, README.md and CHANGELOG.md (log line 3199), but it searches only for `/home/`.

**Scan of the committed text:** none found. There is no U+2014 in the added lines and no non-ASCII byte. There is no `/home/`, `/Users/` or `C:\` path. All 18 messages are ASCII with one trailer-like line each, and none has a Claude-Session line. Nothing looks like real cell content: the example uses the fictional `recalc-control-1.xlsx` (A1 = 5, B1 = A1*3), and the case ids (F06t024 and so on) come from the generated set.
