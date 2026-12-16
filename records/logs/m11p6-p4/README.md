# Milestone 11 part 6 P4: the release texts, the manifests and the packaging dry run of 0.3.0

Spec: `specs/0066-excel-check-and-release-0-3-0.md`, planning's rulings
O to R (in the spec at 9ea833d). The README, `docs/calculation.md`,
`docs/measurements.md` and the CHANGELOG cite this record for the
figures measured at the release commit 0c8cc0d, listed under "The
figures" below.

| Role | Commit | Subject |
|---|---|---|
| base (the Excel record) | 30f2861 | M11 part 6 record: the Excel check of Milestone 11, round 2's returned files, checks |
| doc (ruling O; ROADMAP) | d41d579 | M11 part 6 P4: commit planning docs (0066 ruling O; ROADMAP) |
| doc (ruling P) | e16abaa | M11 part 6 P4: commit planning docs (0066 ruling P) |
| M 1 to M 3 | 6221dac | M11 part 6 P4: the module texts state what Excel did not read (0066 M 1 to M 3) |
| the crate documents | d079ebe | M11 part 6 P4: emend's docs build with no feature (0066 P4, the crate documents) |
| P 1 | b5205d0 | M11 part 6 P4: emend-calc's five modules with no public item made private (0066 P 1) |
| T14 | fe3abad | M11 part 6 P4: emend-calc states Rust 1.89, and the msrv check covers it (0066 A 11, T14) |
| manifests | 99393a0 | M11 part 6 P4: emend and emend-calc read 0.3.0; emend-calc's package fields, README and licences (0066 P4) |
| P 7 | e1f77d5 | M11 part 6 P4: the example recalculate, packaged with emend-calc (0066 P 7) |
| README | 27fb052 | M11 part 6 P4: the README for 0.3.0 (0066 P4, rulings P 1, P 4 to P 7) |
| docs/calculation.md | f9a0860 | M11 part 6 P4: docs/calculation.md, the page on formula calculation (0066 P4, rulings P 1, P 3, P 4) |
| docs/measurements.md, docs/autofit.md | cee8f63 | M11 part 6 P4: docs/measurements.md and docs/autofit.md for 0.3.0 (0066 P4, rulings P 5, P 6) |
| crate documents | b9096c6 | M11 part 6 P4: the crate documents of emend and emend-calc agree with the README (0066 P4, ruling P 1) |
| CHANGELOG | 778547d | M11 part 6 P4: the CHANGELOG's entries for 0.3.0, under Unreleased (0066 P4, ruling P 9) |
| doc (ruling Q) | 4298adc | M11 part 6 P4: commit planning docs (0066 ruling Q) |
| Q 2 | b32eab2 | M11 part 6 P4: the example binds its two counts and prints them by name (0066 Q 2) |
| Q 3 to Q 6 | c699aad | M11 part 6 P4: the texts give the refused cells and the formulas Excel does not load as the records do (0066 Q 3 to Q 6) |
| doc (ruling R) | 9ea833d | M11 part 6 P4: commit planning docs (0066 ruling R) |
| R 1, R 2 | 0c8cc0d | M11 part 6 P4: the texts carry the measured figures and the CHANGELOG its date (0066 R 1, R 2) |

The subjects are pasted from `git log --format='%h %s'`. The logged run
checks the eighteen commits on 30f2861: their subjects, their files,
their messages, and the four doc commits' hashes by rule GN.

The CHANGELOG commit 778547d was amended before any run from fc2fcf6,
with the tree unchanged: a body line of its first message began
"Changed: " and so read as a trailer. The commit check printed the
count of such lines as 2 and the commit was made anyway. All eighteen
messages now have one such line, the Co-Authored-By trailer (the run's
checks).

## Files

| File | What it holds | sha256 |
|---|---|---|
| run.log | the logged run at 0c8cc0d (ruling R 3) | 77620dd782e5f33bb9b05e30cd54dae5849961620e30fad551b515885515971d |
| m11p6-p4-run.sh | the driver of the logged run: dry run 2's, changed by ruling R 3 alone (its head names the change) | 4a27326ad1e9da599d5a7e61be4badfca8b9ede6d759917a4b8bfd6cfb3794b6 |
| texts.py | the driver's helper in the logged run: the snippets, the markers, the filled texts, the records cited | d72d95b430d4888b42505b5f31f36a09a70e011b101530a3195aaa9afd142b12 |
| dry1-run.log | dry run 1 at 778547d | a834afbe3cabc8eb1948da3bdab5ee3b06c1af626135d2d58805a5d0775934ca |
| m11p6-p4-run-dry1.sh | the driver of dry run 1 | 68f3518a66bf04940846352fa0e7f1cc2e2613cea01bebfe726f95aac2d74f63 |
| texts-dry1.py | the helper of dry run 1 | b85579f81d5e691fbe13c7c3fc08e557ea4a0db0ef92e2316fca275eb4ba3bef |
| dry2-run.log | dry run 2 at c699aad (ruling Q 8) | b72dce82708e162d11495c2e0c17ca78041dd7aa5b733f4f1db9343bbbeebd8e |
| m11p6-p4-run-dry2.sh | the driver of dry run 2: dry run 1's, changed by rulings Q 2 and Q 3 alone (its head names the changes) | 48c9dc8143b95373da7a7d8d294a9dbee145604b5f6c943f5c790f43bd5c46b8 |
| texts-dry2.py | the helper of dry run 2 | 19e1826a81639a60d0249def858b5ec12d87a028da4526c78f1ecf6fc385198d |
| design-note.md | the P4 design note that ruling P reads | 5a5765cfacd545af6e90b8b6fd8633903077f79124dbdff88cf9b583e8c5d84f |
| fn-table.md | the note's table of the 52 functions and what proves each | 48dc9185d9cd3295ba4e7db1a406080edd4f0acab50519f36073077a0ea363de |
| independent-check-1.md | the independent check's answer, verbatim, under a short header | named in the commit message |

Each log prints its driver and its helper whole in its head, with their
sha256. The workbooks of the corpus are private and are not committed;
the logs give them by counts, and the per-workbook lines by a 12-digit
hash alone.

Log form (`specs/0050` ruling H): a line beginning `$ ` is followed by
that command's own output; every line the driver prints begins `# `. The
roots are declared in each log's first lines.

## Three runs

| Run | Commit | Log | Started | Ended | as expected | not | FINDING | exit |
|---|---|---|---|---|---|---|---|---|
| dry run 1 | 778547d | dry1-run.log | 2026-12-16T22:40:52Z | 2026-12-16T22:52:02Z | 182 | 2 | 0 | 1 |
| dry run 2 | c699aad | dry2-run.log | 2026-12-16T22:56:01Z | 2026-12-16T23:10:15Z | 203 | 0 | 0 | 0 |
| logged | 0c8cc0d | run.log | 2026-12-16T23:12:19Z | 2026-12-16T23:26:23Z | 215 | 0 | 0 | 0 |

The "not" column leaves out the summary line "run log checks all as
expected: no". Dry run 1's two checks not as expected have one cause:

    the gate exits 0: no
    the gate printed PASS for each of its nine steps: no

`scripts/check.sh` stopped at its formatting step: rustfmt split one
line of `crates/emend-calc/examples/recalculate.rs`, which had not been
formatted in its final form. The gate's steps after it did not run in
that dry run. b32eab2 is the fix (ruling Q 2). In dry run 2 and in the
logged run the gate printed PASS for its nine steps.

## What the logged run proves

- The gate at 0c8cc0d: host, i686, fmt, clippy, doc, native, licences,
  hygiene and privacy each PASS.
- The tests: on the host and on i686 musl, 59 result lines and 2071
  passed; `emend-calc`'s library, 230.
- One line the logged run prints is stale: "the markers stand until
  the commit after this dry run's stop writes them" (run.log, in the
  text checks) is dry run 2's note, left in the driver; the markers
  were filled at 0c8cc0d and the run's checks prove it.
- The docs with warnings denied: `emend` with no feature, with each of
  its sixteen features alone, and with all; `emend-calc`. The five
  modules made private have no page. The public items of `emend-calc`:
  structs 23, enums 17, traits 3, functions 11, constants 11.
- `scripts/msrv.sh` with Rust 1.89: PASS for `emend` and for
  `emend-calc`, sixteen commands each exit 0.
- The example `recalculate` on the fictional control
  `tools/calc-survey/tests/fixtures/recalc-control-1.xlsx`, A1 set to
  5, prints "1 written, 0 kept"; B1 is `<f>A1*3</f><v>15</v>`.
- The texts: the README's and `crates/emend-calc/README.md`'s snippet
  is the example's function without its comment and flag lines. Each
  text at 0c8cc0d is the text at 9ea833d with every one of its 40
  markers replaced by the figure this run measured and the CHANGELOG's
  heading `## 0.3.0 (2026-12-17)`, whitespace aside. In the workbooks
  Excel wrote, agree + differ + kept + refused = read (1633 + 3 + 2 + 2
  = 1640). A planted refused count of 1 is refused by the same checks.
  Every record path the texts cite exists but this one.
- The packaging, in an archive of 0c8cc0d (ruling P 8):
  1. `cargo package -p emend --list --offline`
  2. `cargo package -p emend-calc --list --offline`: the list holds
     `examples/recalculate.rs`, `README.md`, both licence files and
     `Cargo.toml`
  3. `cargo package -p emend -p emend-calc --offline`
  4. `CARGO_NET_OFFLINE=false cargo publish -p emend --dry-run`: one
     "Packaging emend v0.3.0" line, and no line names `emend-calc`

  Each exits 0, and the three offline commands print no Updating or
  Downloading line. Commands 3 and 4 warn that `emend`'s examples
  `edit_cell` and `new_workbook` are not in its package; command 4
  ends "aborting upload due to dry run". No command of note G 5 ran.
- The privacy scan of 30f2861..0c8cc0d: 18 commits, 0 findings. No
  U+2014 in the tree, and `git grep -n -E '/home/'` finds nothing in
  `crates`, `tools`, `docs`, `README.md` or `CHANGELOG.md`. The tree was clean at the start
  and at the end.

## The figures

Measured at 0c8cc0d by `run.log`. The sizes are section bytes of
stripped `i686-unknown-linux-musl` binaries built with the profile
`size`, as in `records/size-0060-2026-12-12-e629446.md`.

| Figure | Value | How | run.log line |
|---|---|---|---|
| the core's budget | 456344, 2408 under the ceiling 458752 | `probe-emend-format-write-xml` 989560 - `probe-zip-xml` 533216 | 2333 |
| `autofit` over the core probe | 103976 | `probe-emend-autofit-write-xml` 1093536 - 989560 | 2335 |
| `autofit` over a build that has `read` | 53872 | `probe-emend-readautofit-write-xml` 1156656 - `probe-emend-read-write-xml` 1102784 | 2336 |
| `numfmt` over a build that has `dates` | 52544 | numfmt consumer 457800 - dates consumer 405256 | 2337 |
| `cache` over the core | 11420 | cache consumer 874844 - core consumer 863424 | 2338 |
| `emend-calc` without `recalculate` | 249828 | eval consumer 643576 - lexer consumer 393748 | 2339 |
| `emend-calc` with `recalculate` | 403416 | recalc consumer 1267064 - edit consumer 863648 | 2340 |

The consumers are those of `records/logs/m11p5-p3` (numfmt),
`records/logs/m11p6-p3b` (cache) and `records/logs/m11p5-p4b`
(emend-calc), built from the tree at 0c8cc0d; the log prints their
manifest and sources.

The comparison of the whole workbook (`calc-survey --whole`) over the
39 workbooks of the test corpus, by producer and by count (ruling P 5):

| Workbooks | Read | Agree | Differ | Kept | Refused | Stale | run.log line |
|---|---|---|---|---|---|---|---|
| written by Excel | 1640 | 1633 | 3 | 2 | 2 | 0 | 2942 |
| all | 263528 | 263043 | 175 | | | | 2943 |

The 3 cells that differ are areas that are exactly a merged range,
which `emend-calc` reads as `#VALUE!` as Excel does when it calculates;
the cached value is the range's top-left cell. The 2 refused are
`name_area`.

## Disk

The runs built into one phase target outside the repository (ruling
P 10), which ended at 8334059364 bytes. The gate used it too:
`scripts/check.sh` keeps the `CARGO_TARGET_DIR` it is given. The
repository's own target measured 29857144539 bytes by `du -sb`
after the logged run (a reading outside the logs); it grew from the
implementing session's builds before its commits and the Rust 1.89
trial (ruling R 4). Nothing was deleted.

## Independent check

A fresh agent was given the spec, the diff 30f2861..0c8cc0d, this
README as a draft, and the logs of the three runs with the gate and
packaging outputs. Its answer, verbatim (also in
`independent-check-1.md`):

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

## Response to the check

The draft was changed in three places after the check: the disk
section says the repository target's size was read by `du -sb` after
the run, outside the logs (its Q3 item 1); the home-path scan is
described by its command and its paths (Q3 item 2); and the stale line
of the logged run is stated (Q2). Nothing else in the draft changed.

The rest is for planning; no text was changed after the logged run,
since a text commit would leave the logged run at an earlier commit:

- Q1 item 1 holds: the README's source 5 (`records/logs/m10p5-p4/gate.log`)
  lost its one citation in 27fb052, where the budget sentence moved to
  source 11.
- Q1 item 3 holds: the README's measured bullet says Excel "calculated
  1045 generated cases in two rounds"; round 2 had 1045 cases, round 1
  1003, of which 389 were read.
- Q1 items 2, 4 and 5 are as the note and rulings O and P had them; the
  CHANGELOG's Measured section, the attribution of O 1's two points, and
  the hygiene step's fourth argument (T14) are for planning to read.
