1. PARTLY. The code does what the spec, rulings F and G and the brief ask, and I found no change outside their scope. Two statements in the module docs do not match the code.

   Confirmed:
   - **Files touched.** `git show --stat 599d5e4` lists six files: `crates/emend-calc/src/{eval.rs, eval/tests.rs, lib.rs, value.rs, value/tests.rs}` and `crates/emend/src/refs/tests.rs` (+14, -0, tests only). No Cargo.toml changed.
   - **Dependencies.** `crates/emend-calc/Cargo.toml` still has `emend = { path = "../emend", features = ["refs"] }` and nothing else.
   - **No unsafe.** The only mention is `#![forbid(unsafe_code)]` (lib.rs line 10; run.log lines 619-620).
   - **No corpus read.** `std::fs` and `File::` match no code line in the diff. Run.log lines 621-626 show 0 code lines.
   - **Not recursive.** I read the whole of eval.rs. `evaluate` (lines 191-226) runs a heap task stack, and `eval_one` pushes tasks and never calls itself. `prefix`, `binary`, `arithmetic` and `compare` do not recurse.
   - **Chains.** A `Chain` holds operators of one precedence (parser.rs lines 20-21 and 919-931). Pushing steps in reverse gives left-to-right order.
   - **Operators.** `+ - * / ^`, `&`, the six comparisons, prefix `+`/`-` and `%` are all handled (eval.rs lines 292-299 and 383-450).
   - **Errors.** The left operand's error comes first (lines 413-420; value.rs lines 309-315). Division by zero is `#DIV/0!` (lines 432-437). Non-finite results become `#NUM!` through `Value::number` (value.rs lines 160-166).
   - **Coercion.** Matches the spec (value.rs lines 174-198 and 309-344). Comparison does not coerce and orders numbers before texts before booleans. Empty takes the other side's kind.
   - **Refusals.** There are nine classes with keys (eval.rs lines 99-148), one each for the classes ruling G 4 names plus `cell_refused`. Another sheet or workbook is passed to the trait (lines 276-285).
   - **Module docs.** Both modules carry a "Choices where Excel's behaviour was not certain" section (value.rs lines 19-42; eval.rs lines 27-41). It covers General format, text read as a number, comparison order, exact number comparison, the 32767 limit, `0^0`, prefix `+`, operand error order, an empty result and `#REF!A1`.
   - **Tests.**
     - Six-by-six kind tables for `+ - * / ^ & < =` (eval/tests.rs lines 119-250). The other four comparisons are derived from `<` and `=` for every pair (lines 252-281).
     - Prefix and percent for every kind (lines 283-304).
     - Coercion (lines 339-375, and value/tests.rs).
     - Errors (lines 377-403).
     - Every refusal class including `cell_refused` (lines 463-507).
     - A 64 KiB stack (lines 515-535).
   - **Ruling F.** The test is at refs/tests.rs lines 459-471. It asserts that `<value>1:3` is one Text span with no row range.
   - **Driver diff (dry1 to final).** It holds only the ruling H fix and the plumbing it needs. `set -- $m` became `mod=${m% *}; want=${m#* }`, and both appear in the description and the eval'd string. The control now runs the same string through `accept` (check's twin, script line 106) with `mod=eval want=1` over a planted file.

   Doubts:
   - **The edits go beyond ruling H's literal text.** Planning should confirm these are what was proposed. The eval'd string is hoisted into a `local COUNT`. A new variable `TF` replaces the literal `$W/test-emend-calc` path. The line reads `local m mod want TF`, not `local mod want`. The planted file is split into `ctl-tests-host` plus an i686 copy. The control uses `accept`, not `check`.
   - **"Three hunks" (README).** `diff -u` gives 1 hunk; plain `diff` gives 3 change blocks (259, 261-262, 267-268).
   - **value.rs lines 38-39** say texts are lower-cased "by Unicode's simple rule". Line 339 uses `char::to_lowercase`, which applies the full mapping (for example U+0130 becomes two characters). The doc does not match the code.
   - **eval.rs line 47** says "The first refusal in evaluation order is returned". Lines 300-311 check a chain's range, union and intersection operators before evaluating its first operand. So `SUM(1) A1` would give `intersection_operator`, not `function`. No test covers this case.
   - **eval.rs line 251.** An error text that is not one of the 15 becomes `#NAME?`. This is not listed as a choice. It is probably unreachable.
   - **The ten choices.** Ruling H names "ten choices". The docs hold 9 bullets (4 in value, 5 in eval). I cannot check the stop report's list of ten.

2. YES, with one labelling point.
   - **Commits' checks.** Run.log lines 586-638: parents, the doc files and their sha256, the code files, emend changed in tests only, ruling F's test, dependencies, unsafe, corpus, recursion, the message, and ASCII.
   - **Nine PASS.** Lines 646-654, check at line 656.
   - **Tests on both targets with counts:**
     - `refs::` 58 (lines 726 and 794)
     - `refs::repair::` 31 (lines 834 and 874)
     - emend-calc 50 (lines 935 and 996), per module 17, 23 and 10 (lines 1178-1180)
     - calc-survey 33 (lines 1041 and 1086)
     - ref-survey 31 (lines 1128 and 1170)
     - ruling F's lexer test by name (line 1171)
   - **Proof unchanged.** 262987 read, parsed and equal, 0 unequal, 0 refused (line 1241). `cmp` shows it is the same bytes as m11p1-p2's proof (line 1245). Both sha256 are fba4668d....
   - **Budget.** 456360 (line 1318).
   - **Section bytes.** Parser 24052 beside 24164 (difference -112), evaluator 60882, together 84934 (lines 1520-1522).
   - **Tally.** 89/0/0, STOP 0, exit 0, 0 home paths (lines 1530-1545).
   - **The record holds what ruling I 2 lists.** Both dry logs, both drivers, run.log, proof.txt, and the size record with all three figures and the commit.
   - **Labelling point.** The "lexer" count of 58 is the `refs::` filter (line 659), which includes the 31 `refs::repair::` tests. The lexer alone is 27 per target (54 `refs::tests::` ok lines over both targets). No line prints 27. README's "the lexer (`refs::`), 58" misleads on this.
   - **Not yet present.** `independent-check-1.md` is neither in the tree nor staged (expected at this point).

3. PARTLY. Every hash prefix, count, time and line citation I checked matches the primaries:
   - sha256 values: 8dd3edc4, fba4668d, 884856eb, 656d6880, 722d30e2, 013c3a70, and a387a778 for P1a's driver.
   - Counts and sizes: 1545, 1539 and 145 lines; 86/3 with exit 1 at dry1 lines 1172-1174; 89/0.
   - Times: 23:07:07-23:17:09, 23:18:54-23:28:58, 23:29:30-23:39:32.
   - Section bytes: 533216, 989576, 411155, 771795, 393748, 417800, 478682, 323871, 343199, 377807.
   - Ceiling: 2392 under 458752, equal to size-0060 at its lines 57-58. 24164 is in the calc-parser record at line 43.
   - Run.log line citations: 2, 10, 579, 588, 656, 1178-1180, 1241, 1245, 1251, 1271, 1285, 1289, 1299, 1313, 1318, 1419-1522, 1534.
   - Commit subjects of 0228977 and ca350c8.
   - "printed 7 and 3x" (lines 1516-1518).
   - Dry1's own counts of 17, 23 and 10 per target.

   Exceptions:
   - **Size record, command quoted wrong.** It quotes `cargo build --offline --bin <bin> --profile size --target i686-unknown-linux-musl`. Run.log lines 1458 and 1486 show the parser and eval builds also pass `--features calc`.
   - **README lexer label.** "the lexer (`refs::`), 58" is mislabelled; see 2. The draft's "refs 58" is correct.
   - **README and draft disagree on the check file.** README lists `independent-check-1.md` with sha "(in the commit message)". The draft lists it as a record file with `<sha>`. One of the two needs fixing.
   - **README "three hunks".** See 1.
   - **Not shown by any primary.** README's sentence that the gate was run once by hand before the code commit.
