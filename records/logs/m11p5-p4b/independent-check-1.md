# Independent check: M11 part 5 P4b record (a4f466d, driver 17eb8773)

Scope: I read only the files in the check directory. Line numbers cite those files: run.log, dryN-run.log, diff.patch, spec.md, README-draft.md, commits.txt, harness.txt, lo.txt and record-sha256.txt. I did not see rehearsal-run.log or any driver file, so claims that rest only on them are marked unverifiable.

## 1. Does the diff do what rulings Q to W say, and nothing else?

PARTLY. Every ruling item I could trace is carried. A few changes go slightly beyond a ruling's words, a few doc comments were not updated for W 4, and one Q 3 claim cannot be fully confirmed from the diff hunks.

Carried as asked:
- **P 3, first point (bound on filled cells).** book.rs keeps a workbook-wide `filled_total` against `filled_cap` (diff.patch 337-346). `recalculate_capped` is crate-private for the tests (diff 196-210). The test `the_cells_filled_in_a_workbook_are_bounded_together` checks caps 6 and 5 (diff 655-691).
- **P 3, second point (filled cell reads as cached).** The `filled[i].is_none()` condition is removed, so a filled cell not fed reads as cached in any order (diff 270-276). Test at diff 625-653.
- **Q 1.** `classify` reports `f.kept` (the kind) before `why` (diff 228-236). Test `a_data_table_and_an_array_without_text_are_reported_by_their_kind` (diff 693-724).
- **Q 2.** Doc only: the module doc and `feed_all`'s doc (diff 120-141, 216-224). No code change, as Q 2 asks.
- **Q 3.** fed, kept, flag and `assert_untouched` assertions are added across the recalc tests (diff 298-616). Limit 1's test asserts the exact error string (diff 711-718). The tests module doc is updated (diff 352-358).
- **Q 4.** A test in emend (diff 805-832) and one in emend-calc (diff 726-743).
- **Q 5.** `Class::Unwritable` and `State::Unwritable` exist. `written_of(&value).check().is_err()` keeps the value unwritten (diff 261). Its readers are stale (diff 241-252, 285). `Cached::check` is made `pub` (diff 774-794). Tests at diff 745-772 and 834-847.
- **R / S / T / U.** The harness modes, controls, split, operator classes, U 7's `under.*` counts and control 3 are in harness.rs, whole.rs and main.rs (diff 1491-4420). quick-xml is the lock's one change (diff 1-11).
- **V 3.** In numeric.rs, for rate > -1, `less_one = (periods * rate.ln_1p()).exp_m1()` and `growth = less_one + 1` (diff 78-84). At -1 and below the old power form is kept. That branch goes beyond V 3's text but W 1 accepts it.
- **V 4.** Tests at diff 58-91:
  - the 15-digit figure 753.800609616158;
  - type 1;
  - a future value, held to 2 ulp rather than 15 digits, with the reason given in a comment (diff 66-73);
  - 1E-9 with the series derived in the comment;
  - rate -1 and -2.

  Rate 0 rests on the existing assertions (diff 48-50), with no new test. The test PMT(0.1,3,100) moves to ...378, which W 1 accepts.
- **W 4: `two_step_15` (diff 2183-2220).** It formats the double to 16 significant digits (`{:.15e}`), then rounds the 16th digit on the magnitude, with the sign split off. So halves go away from 0, and a carry moves the exponent.
- **W 4: `agreement_lo` (diff 2226-2234).** It is `agreement(...)` first (same_double, then digits_15), then `digits_15_two_step`. That is "tried after digits_15", as W 4 asks.
- **W 4: where it is used.** Every place that reads a LibreOffice copy:
  - edited value, diff 3051;
  - written cells, 3093;
  - the input-copy side of the split, 3099;
  - cells not written (T 4), 3130;
  - T 3 split reads, 3348, with `split.reads.<agreement>`;
  - control 3 written cells, 3706;
  - control 3 near-0 cells, 3729-3730 (`ieee_15` first, then `ieee_15_two_step`).
- **W 4: where it is not used.** The first pass's read-back of its own output uses plain `agreement` (diff 2696). compare.rs's agreement logic is not touched: the only compare.rs hunks are visibility changes (diff 1408-1489). The test asserts that `agreement(...)` stays None for the same pairs (diff 4289-4292).
- **V 5, V 6, V 9, W 5, W 7** are driver items and appear in the log (see question 2).

Changes no ruling asks for in so many words:
- `classify` also puts the kind before `"unparsed"` (diff 235-236). An array formula whose text does not parse is now reported `array`, not `unparsed`. Q 1 speaks only of "no formula text". It is consistent with Q 1's intent but wider than its words.
- `split.reads.<agreement>` keys (diff 3348-3351) go beyond W 4's "counted on a line of its own". They are harmless and named in a4f466d's message.
- f845497 also changes calc-survey's harness tests, the fixtures README and recalc-control-3.xlsx (run.log 1509-1517). V 10 asked for "one emend-calc code commit". W 1 accepts the regenerated fixture.
- 0e0187f (gap and kind counts) was made after the rehearsal with no ruling naming it beforehand. T 8 covers it afterwards.

Stale docs after W 4 (no wrong behaviour):
- The harness module doc still lists only `same_double`, `digits_15`, `text`, `boolean` and `error` (diff 1718-1719).
- The fixtures README describes near-0 counting as "IEEE double to 15 digits, 0, or another value", with no two-step class (diff 4482-4485). It also still says "Both are fictional" under a three-row table (diff 4430).

Not fully verifiable:
- Q 3 says each of the 18 tests asserts the fed count, the kept list, the flag and, where it writes, the untouched entries. The hunks do not show all 18 in full. For example, `a_chain_a_name_a_table_column_and_a_shared_member_are_written` has no hunk, and the first call of `the_formulas_fed_by_every_edit` shows no kept-list assertion in the hunk (diff 395-416).

Latent defect (not reached in the run):
- `two_step_15` panics on a non-finite input. `format!("{:.15e}", inf)` gives "inf", which has no digits, so `&text[..1]` panics on an empty string (diff 2218-2219).
- It is reached from `agreement_lo` whenever `agreement` fails on two numbers. Unwritable keeps emend-calc's own values finite. However, at diff 3130 the T 4 path passes the output's cached value, as parsed by `compare::cached`, and Rust's f64 parse accepts "inf" and "NaN".

## 2. Do the logs contain every line the spec and ruling X require?

YES, with two small labelling gaps that do not affect any outcome.

- **X 2 (expected end).** run.log 6643 "as expected: 270", 6644 "not as expected: 0", 6645 "FINDING lines: 1", 6646 "STOP: 0". The only FINDING is 5988, "workbook 91d2bdffa46a, run a, check differ_new (1)". Exit 0 at 6657. This matches dry5-run.log at the same lines. Only lines 2, 1356-1357, test timings and test order differ between the two logs (diff of the two logs).
- **X 1 (driver).** run.log line 12 gives script sha256 17eb87736bc9...ab01e, the same as dry5-run.log line 12. Line 10's invocation names a4f466d.
- **W 5.** 5682 "control 3's pmt form: 0 cells differ (rulings V 6 and W 5): as-expected" and 5683 "control 3's number form: 0 cells differ ...: as-expected". The two_step counts are 9 and 4 (5670, 5677).
- **W 7.** 5001-5002: both PMT tests are checked as emend-calc tests and pass. The parenthetical on those lines still cites "rulings M 10, N 4, O 3 to O 5, P 3 and Q 1 to Q 5", not V 4 or W 7.
- **V 5.**
  - `cmp` lines for proof (5106-5107), compare (5118-5233, the diff printed, "66 lines ... PMT: 7, others: 59"), criteria (5237-5238), survey (5242-5243), functions (5247-5248), graph (5257-5258) and whole (5266-5383, "82 lines ... PMT: 8, others: 74").
  - I checked that every differing line in both diffs belongs to 16c3be622455, ae7e17525a35, or is a `total` or `summary` line. That is W 8's statement.
  - The criteria, functions and graph lines are notes with no "as-expected" marker, so the driver does not gate on them.
- **V 9.** 1642: "the three controls alone (ruling V 9): as-expected".
- **R 11.** 6093 "989576 - 533216 = 456360" and 6094 "unchanged at 456360: as-expected". The M 13 sizes are at 6630-6635.
- **R 7 controls.** 5549-5552 show the input caches 999 and the copy holds 6 for controls 1 and 2, with the as-expected line right after. The generator writes the committed bytes (5466). Control 3's run is at 5468.
- **R 9 image pin.** Plan at 5470. 5476-5477 show `podman image inspect` with id 3f9baefc... and digest sha256:6ce8008a..., and 5478 says "the image is the pinned one, by id and digest: as-expected".
  - No network: 5471 is a plan line, and the `--network=none` flag appears in the echoed driver source (run.log line 729, inside the script echo). Each container's actual command line is not printed.
- **R 8 open check.** 6023 "ok 32, fail 0, error 0", then the as-expected line.
- **S 7.** 5539 "LibreOffice runs: 59; not clean: 0" and 5541 "60".
- **Home paths.** 6658 "home paths ... : 0". Also 0 at the last line of each dry run log.
- **T 6, U 7 and W 6 detail for the remaining difference.**
  - 5652: "run a: differ.new 1: reads 1".
  - 5657-5658: under.not_written_differ 1, sum 1.
  - Totals: `lo.a.differ_new.gap.e12_to_e9 1` and `lo.a.split.reads.digits_15 1` (the totals block, 5560-5649).
- **Q 7 (gap).** The log's title line (line 1) still names "rulings Q, R and S, with P 3". Q 7 asks the driver to name the rulings its phase runs under. T to W are named only in the echoed comment block (lines 24-60), not in the title.

## 3. Does every number and quoted string in README-draft.md appear in a primary?

PARTLY. Every figure I could check matches its primary. That covers:
- the run table;
- the first-pass and second-pass tables;
- the not-written counts;
- the control 3 counts;
- the sizes;
- the budget;
- the test counts;
- the per-module counts;
- the 14 commit subjects and hashes;
- every sha256 in the Files table (each matches record-sha256.txt and my own sha256sum of the provided files);
- the driver line counts 1339/1339/1324/1291/1263/1231 (the lines echoed in each log);
- every run.log line number I checked (1655-1656, 1693/1730 to 4918/4960, 4963-4978, 5026, 5107, 5228-5233, 5238, 5243, 5248, 5258, 5362/5365, 5372/5375, 5383, 5463, 5471, 5478, 5539, 5541, 5549-5552, 5652-5659, 5661-5683, 5988, 6023, 6093-6094, 6630-6635, 6643-6646, 6657, 6658);
- the dry-log citations (dry1 5164-5168 and 5823-5838; dry2 5280/5282/5284 and 5944-5959; dry3 5363/5365 and 6353-6368; dry4 5643/5645, 5670 and 6634-6649).

Items that do not match, or are not in a primary:
1. **README 39.** "calc-survey --recalc, the first pass". The mode in the primaries is `--recalc-harness` (run.log 5387, diff 4374).
2. **README 64-65.** "the two logs give the same sha256 for each". This is true for the nine outputs, but no log gives a sha256 for control-3-values.txt. Its only hash is in record-sha256.txt (e7ce147e...). Its content does equal the 303 `control3` lines of run.log 5685-5987, and I checked that by diff.
3. **README 69-72.** "the dry runs and the logged run ran frozen copies of it (-dryN.sh, -logged.sh)". No primary shows this. Every log's line 10 shows the invocation `bash <phase>/scripts/m11p5-p4b-run.sh`. The README admits the logs print that name, but the frozen-copy claim itself rests on nothing in the record.
4. **README 66-67.** That `.gitignore` leaves out `*.tsv` is not in a primary.
5. **README 5.** "Planning gave X on 2026-12-13". ruling-X.md carries no date. X followed dry5, which started at 2026-12-14T02:47:20Z (dry5-run.log line 2), and the logged run started at 2026-12-14T03:07:59Z (run.log line 2). In UTC, X was given on 2026-12-14. 12-13 is correct only in a local time zone west of UTC.
6. **README 60, 86, 94-95 and 76-79 (the rehearsal).** Its sha256 b912eb93... appears in record-sha256.txt. Its figures (70, 0, 0, 5, 0), its line numbers 480-485, "follows ruling S", "a copy of the first driver" and the `harness_bad` line checks cannot be verified, because rehearsal-run.log was not provided. The same applies to README 102-104 (the two development passes). Those are the README's own statements, consistent with T 8.
7. **README 170-171.** "`finding.error` and `write_fails` are 0 for each run kind and producer". harness.txt has `write_fails` per producer and run kind. `finding.error` exists only per run kind (`harness.a.finding.error`, `harness.b.finding.error`), not per producer.
8. **README 209 and 211.** The gap band `e12_to_e9` and "number against number" are not in the cited lines 5652-5659. They are in the totals at about 5615-5616 (`lo.a.differ_new.gap.e12_to_e9`, `lo.a.differ_new.number_number`). The values are right; the citation is off.
9. **README 318-322.** The list of what this check was given is incomplete. I was also given dry1 to dry4's logs, harness.txt, lo.txt and control-3-values.txt.

**X 4 coverage: YES.** The README covers every item X 4 lists:
- R 5's counts by producer and run kind: 154-172.
- R 6's: 183-198.
- 267 before the fix and 1 after, with V 5's lines: 200-228.
- digits_15_two_step, what it is, why (W 3) and its counts: 230-247.
- The limits Q 1, Q 5, U 2 on own, V 7 and V 8: 292-314.
- T 10's five rules, with [C] on rule 4 and on V 8: 273-290 and 312-314.
- The five dry runs and the rehearsal, each with what it followed and its log's sha256, plus the two development passes: 82-125.
- The sizes: 259-271.

**Privacy: no breach found.**
- The README holds no corpus sheet name, cell address, formula text or value, and no non-ASCII character. The only letter-and-number tokens are ruling and phase names such as P4a and M11.
- harness.txt and lo.txt hold only `total`, `summary`, `finding`, `control` and 12-hex id lines with keys and counts.
- In the logs, the only cell addresses and values are control 3's fictional lines (exempt) and controls 1 and 2's B1/999/6 (fictional).
- The only .xlsx names are the committed fictional fixtures.
- No log line has a non-ASCII character.

## Other observations

- The run.log title still names only rulings Q, R and S (Q 7). The pass labels at run.log 5001-5002 cite older rulings for the PMT tests, and at 5025 R 4 to R 7 and S for the two-step test.
- `two_step_15` can panic on a non-finite number (question 1). It was not reached in this run.
- The first pass's read-back check uses `agreement`, which accepts `digits_15` (diff 2696), where an exact match might be expected. It is the harness's own output, not a copy, so W 4 is not involved. Most written values should read back as the same double, so the looser rule weakens R 4's "each value is the one written" check.
- The harness module doc and the fixtures README do not mention `digits_15_two_step` or `ieee_15_two_step`, and the fixtures README still says "Both are fictional" over three controls.
- The 66 differing compare lines and 82 differing whole lines are not gated by the driver. I confirmed W 8's statement by hand from run.log 5118-5232 and 5266-5382.
