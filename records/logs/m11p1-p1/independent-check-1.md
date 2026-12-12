I found no blocking problem in any of the three answers. There are a few small points where the report is less exact than the primaries, plus some notes for planning; all are listed below. I modified, created and committed nothing. The only file I wrote was a scratch copy of the function list, under the session scratchpad.

**Question 1: does the diff do what the spec, as amended, says, and nothing else?**

Yes.

- **Files changed.** `git diff --stat 6af5463 674f51a` shows 9 files:
  - Doc commit 9d39a10: `ROADMAP.md`, `specs/0060-size-figures-at-one-commit.md`, `specs/0061-calc-survey-and-parser.md` (the planning docs).
  - Code commit 674f51a: `Cargo.toml`, `Cargo.lock`, and `tools/calc-survey/{Cargo.toml, src/main.rs, src/analyse.rs, src/book.rs}`.
- **Core unchanged.** `git diff --quiet 3f3f6b6 674f51a -- crates/emend` succeeds, so crates/emend is unchanged.
- **Lock file.** It gains only the `calc-survey` block (`git diff 3f3f6b6 674f51a -- Cargo.lock`).
- **Root manifest.** Its one change is adding the member `tools/calc-survey` (`Cargo.toml` line 6).
- **Tool manifest** (`tools/calc-survey/Cargo.toml`):
  - `publish = false`.
  - Depends on emend alone, with features `refs` and `metadata` (line 17).
  - `zip` is a dev-dependency (line 20), pinned exactly as the core pins it (`crates/emend/Cargo.toml:52`). Ruling 5 accepts this.
- **What the spec says to count** (spec lines 49-63) is all there:
  - What formulas hold: the `holds.*` keys (`main.rs:71-84`), plus `formula.array` and `formula.shared_member`.
  - The cached value: `cached.*` (`book.rs:14-26`).
  - Volatile functions: `VOLATILE` (`analyse.rs:16-25`).
  - Operator and literal counts: `op.*` and `lit.*`.
  - Depth and argument bands, with their largest values: `analyse.rs:539-562` and `max.*`.
  - References and the largest area: `refs.total`, `refcount.*`, `area.*`, `max.area`.
  - The plan per part: `book.rs:38-69`.
- **Printing rule.**
  - Ids are printed only after a check that they are 12 lower-case hex digits (`main.rs:185-193`).
  - Every key is fixed, except `function.<NAME>` and `volatile.<NAME>`, and NAME always comes from the static list (`analyse.rs:204-215`; `tools/ref-survey/src/functions.rs:370-383`).
  - Errors are reduced to `()` and print fixed text (`main.rs:274-286`, `book.rs:103-129`).
  - The panic hook prints a fixed line and nothing of the payload (`main.rs:261-266`).
  - Output is written only after every book has been read.
- **Tests.** They use fictional inputs only. The negative test is `book.rs:278-288` (`MYSECRETMACRO` is counted as `function.other` and absent from the printed output), with a second one at `analyse.rs:735-742`.
- **Rules.** The 12 rules (`main.rs:43-56`) are accepted by ruling 4.
- **Notes for planning (not defects):**
  - The volatile set is a fixed list of 8 names. The spec says "among the 53", and rule 7 is accepted as written.
  - `functions.rs` is pulled in from `tools/ref-survey` by `#[path]`. That is reuse inside this repository, and the commit message says so.
  - Worksheet cells call only 41 listed names (from `survey.txt`). The Milestone 11 decision speaks of 53, presumably because some functions sit in places other than cells.

**Question 2: do the logs contain every line the spec and brief require?**

Yes. All of these are in `records/logs/m11p1-p1/run.log`; line numbers are counted with the echoed script lines removed.

- The environment:
  - `ANTHROPIC_API_KEY is unset: as-expected` (line 19).
  - The corpus holds 39 workbooks and no other file (lines 31-35).
- The commits:
  - The tree is clean at the start (line 43).
  - The parent chain is checked (lines 44-45).
  - The doc and code commit file lists are checked (lines 47-60).
  - crates/emend is unchanged (line 62).
  - The lock file gains `calc-survey` alone (lines 63-65).
- The gate: nine PASS lines, host and i686 among them (lines 84-92), with a planted control (line 95).
- The tests: 30 passed on the host (line 135) and on i686 (line 176).
- The survey:
  - It runs on the host and exits 0 (line 211).
  - The `survey.txt` sha256 matches (line 212).
  - It is whole and the plan accounts for every formula cell (lines 214-215).
  - The summary lines are printed (lines 217-223).
- The allowed-line check passes (line 227), with 3 planted controls (lines 228-230). I re-ran an equivalent check myself: no line falls outside the allowed forms.
- The agreement with Milestone 10:
  - 262987 = 262987 (line 234), plus the shared-formula and array keys.
  - The FINDING line, as the driver wrote it (raw line 641).
  - The spec's figures are read from the Milestone 10 file (line 247), with a control (line 248).
- The end:
  - The tree is clean (line 257).
  - The summary: 49 as expected, 0 not, FINDING 1, STOP 0 (lines 262-265).
  - Script exit status 0 (line 273).
  - 0 home paths (line 274).
- One small point: the amended acceptance "5665 at most 6568" has no `as-expected` line of its own. It shows only through the FINDING text ("not a stop") and `STOP: 0`. The logic is at driver lines 286-291, where a count above 6568 would set STOP=1. I think that is adequate under ruling 3, but it is implicit.

**Question 3: does every number and quoted string in the report appear in a primary?**

Yes, with two imprecisions.

- **Hashes.** I ran sha256sum myself and all match:
  - `run.log` 32cbbd9d...
  - `survey.txt` d6b96f2c...
  - the driver 4dc7f5d4...
  - the record f0ffa1d2...
  - `dry1-run.log` f3ef6096...
  - `dry2-run.log` ad0006f0...
  - Dry run 1's driver hash 1a052e4a... appears in that dry run's log.
- **Commits.** The four commits and their subjects match `git log`. The full hash 674f51a9218095208b2c5f9a69ef2e53eb63727e matches. origin/main is 3f3f6b6.
- **Counts and times.** These match `run.log`:
  - 1254, 12, 1081, 154, 7 (line 212).
  - 19:36:26Z and 19:45:10Z.
  - 49 / 0 / 1 / STOP 0 / exit status 0 / 0 home paths.
- **Dry runs.**
  - Dry run 1: 45 / 3. Dry run 2: 49 / 0 / 1 / STOP 0.
  - All three runs print the same `survey.txt` sha256.
  - Dry run 2 and the logged run print the same record sha256 (f0ffa1d2...).
  - The three faults match the dry run 1 log: the parent check against 3f3f6b6, the group list without `workbook`, `sheet` and `plan` (echoed script line 329), and the count-based check (echoed script line 338).
  - 5665, 6568 and 262987 match `survey.txt` and `records/logs/m10p1-p2/survey.txt`.
- **Imprecision 1.** "45 as expected, 3 not ... All three faults" pairs the three `no` lines with the three faults, but they do not match one to one. Fault 1 caused two `no` lines (the parent check and the doc-names check). Faults 2 and 3 together caused the third (the record check). The substance is right.
- **Imprecision 2.** The report calls the rulings "ruling A" and "A 2" to "A 5". The brief I was given numbers them "Ruling 2" to "Ruling 5". No primary holds the rulings yet; the report itself says they go into the spec later. So neither the label nor the wording can be checked against a primary. The content matches the brief.
- **Wording.** The agreement figure 262987 is this survey's `formula.texts`. Its `formula.cells` is 263528, which includes the 541 shared members. The record labels this correctly. The report's phrase "cell formulas 262987 agree" follows ruling 3's wording.

**Verdicts:**
1. Yes: the diff does what the spec, as amended by rulings 2 to 5, says, and nothing else.
2. Yes: the logs hold every required line; the "at most 6568" acceptance shows only through the FINDING text and `STOP: 0`.
3. Yes: every number and quoted string traces to a primary, with two caveats: "3 not" is not one `no` line per fault, and the "ruling A" labels cannot be checked yet.
