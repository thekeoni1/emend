**Independent check: M11 part 1 P2 record commit (staged diff on 8a3020c)**

All three answers are YES. I found no disagreement that blocks the commit; the observations at the end are notes only. I modified, staged and committed nothing.

**1. Does the diff do what the spec and ruling C say, and nothing else? YES**

- **Scope.** `git diff --cached --name-status` shows five added files: `records/calc-parser-2026-12-12-8a3020c.md` and `records/logs/m11p1-p2/{README.md, m11p1-p2-run.sh, proof.txt, run.log}`.
  - No other path is staged. `git status --porcelain` shows no unstaged or untracked change.
  - This is ruling C 1's list less `independent-check-1.md`, as the brief says. The README's Files table lists that file with "(in the commit message)".
- **The driver is unchanged.**
  - `sha256sum m11p1-p2-run.sh` printed `18617e324f6886a1be294a90c3f2420b156c0bb0671766ece033a3ec3ef67b15`.
  - That equals ruling C 1 ("18617e32..."), the run.log line 12 `# script sha256: 18617e32...7b15`, and dry1-run.log line 12.
  - The "this script, as run" copy in run.log, with its `#     ` prefix removed, diffs empty against the staged driver.
- **One logged run.** run.log has one `run started 2026-12-12T20:19:05Z` and one `run ended 2026-12-12T20:28:21Z`. The run was on `8a3020c4a7e5b5547b5d4b86fae5b5a93440254c`, and `git rev-parse HEAD` printed the same hash.
- **The staged bytes are the bytes the run wrote.** I hashed the index blobs with `git show :<f> | sha256sum`:
  - record: `0e6f1356...cfc5b3fa`, which equals run.log `# the record's sha256: 0e6f1356...cfc5b3fa`.
  - proof.txt: `fba4668d...704194ca`, which equals run.log `# proof.txt: 145 lines; 120 by workbook id, 16 total, 9 summary; sha256 fba4668d...704194ca`.
  - The record's text equals the run.log block "the record, as written".
- **Hand trial build (C 7).** The README states that the two size consumers were built once by hand before dry run 1, "counts as no run, and no figure of it is used here".
- **Lexer error-literal FINDING (C 9).** The README records it and names `each_literal_kind` and `each_refusal_class`. I checked its description against the sources:
  - `crates/emend/src/refs.rs:544-555` `error_end` takes ASCII alphanumerics, `/` and `_`, then at most one `!` or `?`. This matches "every letter, digit, `/` and `_`, with one `!` or `?` after them".
  - `refs.rs:288` `self.text(i..end)` makes it a text span, which matches "one text span".
  - `crates/emend-calc/src/parser.rs:671-672` has the comment "`#N/A/2` is one text span that is `#N/A`, `/` and `2`", which matches "splits the first at Excel's error names".
  - `crates/emend-calc/src/parser/tests.rs:210` has `assert_eq!(shape_of("#N/A/2"), "(#N/A/2)")`; the `shape` helper prints a binary step as `(left op right)`. That matches "parses as `#N/A`, `/` and `2`".
  - `tests.rs:295-297` has a comment "The lexer reads `#N/A/ROUND` as one text span..." and `assert_eq!(class("#N/A/ROUND(1,0)"), Class::UnknownCharacter)`. That matches "refused as `unknown_character`".
  - Both tests show `... ok` twice in run.log, once per target.
- **crates/emend is unchanged.** run.log: `crates/emend (its sources, manifest and template) unchanged since 3f3f6b6 (no name): as-expected`.
- **ASCII.** `grep -c -P '[^\x00-\x7F]'` printed 0 for all five files and for the draft report.

**2. Do the logs contain every line the spec and the brief require? YES**

- **Checks.** run.log has `# checks and controls as expected: 63` and `# checks and controls not as expected: 0`. My own count agrees: `grep -c ': as-expected$'` printed 63 and `grep -c ': no$'` printed 0.
- **FINDING, STOP, exit status, home paths.**
  - `# FINDING lines: 0`. The only line starting `# FINDING` is this summary line itself.
  - `# STOP: 0`
  - `# run log checks all as expected: yes`
  - `# script exit status: 0`
  - `# home paths in the log above (lines holding the home directory followed by /): 0`. `grep -c -F '/home/'` printed 0 for run.log, README, record and proof.txt.
- **Proof counts.** The `total` lines are `proof.read 262987`, `proof.parsed 262987`, `proof.equal 262987`, `proof.unequal 0`, `proof.refused 0`, and nine `refused.<class>` lines, each 0. The summary lines include `read_is_parsed_plus_refused yes` and `whole yes`. The note line is `# P1's survey (records/logs/m11p1-p1/survey.txt) formula.texts 262987; the proof: read 262987, parsed 262987, equal 262987, unequal 0, refused 0 (by class, summed: 0)`. `records/logs/m11p1-p1/survey.txt` has `total formula.texts 262987`.
- **Budget.** `# the budget: probe-emend-format-write-xml 989576 - probe-zip-xml 533216 = 456360` and `# the core's budget is unchanged at 456360: as-expected`.
- **Parser bytes.** `# the parser's section bytes (information): parser consumer 417488 - lexer consumer 393324 = 24164`.
- **Tests on both targets.**
  - emend-calc: `test result: ok. 17 passed; 0 failed`, on the host and on i686-unknown-linux-musl.
  - calc-survey: `test result: ok. 33 passed; 0 failed`, on the host and on i686.
  - tests.rs has 17 `#[test]` attributes.
  - The depth tests, the 64 KiB stack test, the print-back test, each_refusal_class and the precedence test each have an "on both targets: as-expected" line.
  - `pub const MAX_DEPTH: usize = 64;` is at parser.rs:56.
- **Nine PASS lines.** `PASS host`, `PASS i686`, `PASS fmt`, `PASS clippy`, `PASS doc`, `PASS native (allowlisted -sys: none)`, `PASS licences`, `PASS hygiene`, `PASS privacy`; then `the gate exits 0: as-expected` and `the gate printed PASS for each of its nine steps: as-expected`.
- **Privacy of proof.txt.** Every line has three tab-separated fields. The first is `total`, `summary` or a 12-hex id; the third is digits or yes/no. My check of the lines outside that form printed 0. run.log prints only the total and summary lines of proof.txt.

**3. Does every number and quoted string in the draft report and README appear in a primary? YES; none missing**

Checked against run.log, proof.txt, the record, dry1-run.log, git output and the sources:

- **Hashes and times.**
  - 8a3020c4...; the driver, run.log, proof.txt and record sha256 values (all recomputed); the times 20:19:05Z and 20:28:21Z.
  - README base and previous commits: `git log -1` printed `3f3f6b6 0060 close-out: commit planning docs (0060 rulings C, D, E, P2 verification; ROADMAP)`, `ae1ba27 M11 part 1 P1 record: the calculation survey, run log, driver, check` and `09ad946 M11 part 1 P2: commit planning docs (0061 rulings A and B, P1 verification; ROADMAP)`.
- **Counts.**
  - 63 / 0 / 0 / STOP 0 / exit 0 / 0 home paths; nine PASS; 17 and 33.
  - 262987 read / parsed / equal, 0 unequal, 0 refused, nine classes 0.
  - 145 / 120 / 16 / 9 for proof.txt.
  - 456360 = 989576 - 533216; 24164 = 417488 - 393324.
- **Dry run 1.**
  - `sha256sum dry1-run.log` printed `428a00a76c4b84fc4fc2190c6af58190b54af9ddc3ec4d93f35aba99e0aa5d21`.
  - It runs from `2026-12-12T20:07:12Z` to `20:16:30Z`, with 63 as expected, 0 not, `FINDING lines: 0`, `STOP: 0` and `script exit status: 0`.
- **"Byte-identical to dry run 1's."** dry1-run.log prints the same proof.txt sha `fba4668d...` and the same record sha `0e6f1356...`, and its "record, as written" block diffs empty against run.log's.
- **Ruling C items.** The 64 KiB stack test is at tests.rs:541 and 554 (`.stack_size(64 * 1024)`). C 2 to C 8 and 1.89 appear in ruling-c.md.
- **Quoted test strings.** `#N/A/2` and `#N/A/ROUND(1,0)` are in tests.rs.

**Observations (not disagreements)**

- Ruling B 5 says the root lock file gains "emend-calc and the proof tool". The proof became a mode of calc-survey (ruling C 5), so the lock gains only emend-calc. run.log checks this as expected. It is consistent with C 5 but differs from B 5's wording.
- The README says "Dry run 1", but only one dry run was made. That is accurate, just numbered.
- The fact of the hand trial build (C 7) is attested only by the README and ruling C 7; it cannot be seen in any log. That is expected, because it was a hand build outside the driver.
- The README and the draft report both point to `independent-check-1.md`, which is not staged yet. That is expected: it is added after this check.
