# Independent check of M14 part 2 P3, at ed467b7

Read from the files alone. The driver, cargo and podman were not run. My own code (integers and fractions, no decimal module, not `exact.py`'s) is in `<phase>/check/scratch/`. I went outside the reading list once: I listed `<phase>` and `<phase>/scripts` by name, and compared `<phase>/dry1/results.txt` with the logged one, because README.md makes a claim about it.

In short: the diffs and logs hold. The report has one false statement and one wrong digit count. Three cases tagged with an LO- cause are not covered by their page.

## 1. Do the diffs do what rulings U and V say, and nothing else?

**YES**, with one untagged case to note.

- Both diff files equal `git show` of eb1ca5d and ed467b7. Each touches `tools/calc-survey/cases/0075.txt` and `tools/calc-survey/src/cases/tests.rs` only.
- No crate changes: `git diff dcd7f33 ed467b7 -- crates Cargo.toml Cargo.lock` is empty (run.log 494).
- Ten case lines change, in the tag alone; id, function, formula and inputs are equal in all 794 lines. The comment header, its tag list and the test's list of causes (6 to 5) change with them.
- Ruling V 1 and the word say 11 cases. There are ten; README.md says so.
- 792 cases and two controls. The 47 names are the spec's. The fewest cases for one name is five (`ACOSH`, `ATANH`, `COSH`, `TANH`, `VARP`).
- Ruling T 5: each choice I looked for in rulings A, K, L, O, P, Q, R and S has a tagged case, and all twelve decimals of O 2 are there. The header's 52 tags are exactly those used. Four cases are marked not sent (U 5).
- **percentrank-33** is untagged but rests on choice K 8. For `PERCENTRANK` of 1 to 5 at 1.4, the exact rank of the doubles is just below 0.1 and cuts to 0.099; the 15-digit rule gives 0.1. LibreOffice agrees, so nothing flagged it. It is missing from the K8-digits row of part-4-cases.md.

## 2. Do the logs hold every line the spec requires, and do run.log and run.sh agree?

**YES.**

- run.log: 207 as expected, 0 not, 0 FINDING, exit 0 (3249). My count of the lines agrees. dry-1.log: 204, 0, 0, exit 0.
- Controls: read equals written (2610), both back at 6 (2612), one planted value is one difference more (2640), one changed last bit is one miss more (3187).
- 534, 256, 2 and none untagged (3148). No LO- case agrees (2263, 2986). The totals by function are at 2647 on.
- Tests 516, 151 and 31 on both targets (1077 to 2029); budget 420120 (2098, 2099); four sizes at one path (2185 to 2219).
- run.sh has the sha256 the log prints (line 3). The script echoed in the log equals run.sh but for the drive's mount point, on four lines (run.sh 344, 366, 368, 381).
- run.sh itself still holds that mount point literally. The logs do not. Ruling T 3 says "a driver writes `<drive>` for it"; planning should say whether the recorded script may keep it.
- The driver checks LibreOffice sentences by cause and function, not by case, and only that the text occurs in the page. For `PERCENTRANK` the texts are "0.555" and "0.666", and for `FACT` "#NUM!". The log is therefore no evidence for question 4.

## 3. Does every number and quoted string appear in a primary?

**NO.** Most do. These do not, or are loose:

1. README.md, "What differs from the papers here", says `stop-report.md` has the tag `LO-equal-numbers`. It does not contain that text. design-note.md (once) and dry-1.log do.
2. README.md and part-4-cases.md say `STEYX` of steyx-21 is "wrong from its seventh digit". The two values are 3.0384081... and 3.0384085...: seven significant digits agree and the **eighth** is the first wrong one (the seventh after the point). The relative error is 1.5e-7. Ruling U 7 and design-note.md have the same slip.
3. README.md puts the ways of agreeing (224, 155, 153, 2) after a citation of line 3148. They are at 2642 to 2645.
4. The counts 68 and 190 are in no log line. They are right: I counted them from compare.txt.
5. "25.2.3" in differences.md is in no log of this run, which names the image by its id. It is in design-note.md and older records.
6. README.md says the two `results.txt` are equal and that no log states it. They are equal, byte for byte.

Checked and right:

- every sha256 in README.md's table (its own row for this check is empty);
- every other line number of run.log cited;
- the start and end times, and the sizes and steps;
- reference.md, all 57 rows and the sums;
- differences.md, all 258 rows against compare.txt, the case file and the map;
- each difference's LibreOffice value against its probe line, in both probes;
- part-4-cases.md, every tag's list of cases;
- second-reference.md, its values against run.log 3155 to 3180.

Several sentences in differences.md are cut where the page has a sign that is not ASCII: "0, GEOMEAN returns the #NUM! error value.", and likewise `HARMEAN`, `FISHER`, `STANDARDIZE`, `PERMUT`. The condition is lost, so a reader cannot judge the cause from the record alone. The saved pages do have it.

## 4. Does the page state the rule for each LO- case, and does LibreOffice depart from it?

**NO for three of the 68; YES for the rest**, with remarks. LibreOffice's value departs from emend-calc's in all 68.

Not covered:

- **percentrank-9** (significance 1), **percentrank-10** (significance 1.9) and **percentrank-32** (significance 1): 0.5, 0.5 and 0.2 here; 0.6, 0.6 and 0.3 in LibreOffice. The page never says the rank is cut rather than rounded. It only shows 0.555 and 0.666, both at three digits. These three should carry a choice's tag and be asked of Excel.

Covered by an example or an analogy, not by a rule:

- percentrank-2 and percentrank-3 are the page's own two examples. percentrank-31 is the same fraction, 2/3, over another list. Ruling U 2 holds that "an example is no rule" for `SLOPE` and `INTERCEPT`; by that measure all six of `LO-percentrank-round` would be choices.
- fact-2 is the page's own example, `FACT(-1)`.
- `statistics.rs` calls the cut "as documented". It rests on the same two examples.

Covered, but the page gives two answers:

- covar-3: one list has five numbers and the other none. The page gives `#N/A` for different counts and `#DIV/0!` for an empty list. LibreOffice's `#VALUE!` departs from both, so the tag stands, but the page does not settle that `#DIV/0!` is the right one.

The others I read one by one against their pages, and the sentence covers the case. The boolean-cell values follow from leaving out or counting the boolean (avedev-16: 1.5 and 1.68).

## 5. Do the causes cover the 26 misses, and is the "nearest double" right?

**YES** for the values. **YES** for the causes, with two remarks.

- My code gives the same nearest double for all 26 misses.
- Of the 483 that `exact.py` calls equal, I recomputed 456. **448 agree**, over all 57 names. The other 8 differ only because my code does not follow a choice: even-4, odd-4, quotient-5, quotient-6 (15 digits), lcm-12 (no number), sumxmy2-6, sumxmy2-7 (one written value) and percentrank-33 (question 1). I did not compute the other 27.
- fix-stdevp-7: the true value is 1.3e-17 of a unit from halfway, so the words on halfway cover it.
- The eight R 1 cases, the five on last digits and the two of `FORECAST` lie inside the bounds `precise.rs` gives (some 10^-29 and about 10^-12). fix-covariance-p-14 is tagged P1-below-bound and listed under R 1; the same paragraph covers both.
- `INTERCEPT`: the sentence quoted covers fix-intercept-2. fix-intercept-12 is covered by the sentence after it (the slope falls below the doubles, so the mean of `ys`), which is not quoted.

Remarks:

- **`HARMEAN` is as thin as `SQRTPI`.** The words quoted say it uses plain arithmetic and has the same bits on every target. They do not say the last digit can be off. README.md says this of `SQRTPI` alone; harmean-11 (3.3600000000000003 for 3.36) belongs beside it, and in part 4's list of words to correct.
- For `SQRTPI` the "module's words" are a line of code. README.md says so fairly, but names two cases; `SQRTPI("2")` is a third.

## Differences I read as a fault by a Microsoft page

**One possible, and it is weak: lcm-17**, `LCM(0, 9007199254740993)`. emend-calc gives `#NUM!`; LibreOffice gives 0.

- The page gives `#NUM!` when the *result* is 2^53 or more, and this result is 0. For `GCD` the page speaks of a parameter; for `LCM` it does not.
- `whole.rs` contradicts itself. It says "`LCM` with a 0 is 0, whatever the other numbers", and also `#NUM!` for a number from 2^53. The code does the second.
- It is tagged a choice (C-lcm-0), so Excel will be asked. The module's sentence is wrong as written, and part 4's list does not name it.

These also stand against the letter of a page. All are tagged as choices, but README.md's "I read no difference as a fault of the crate" names none of them:

- fix-slope-12 and fix-intercept-11: no pair is `#DIV/0!` here, `#N/A` by both pages (K 4).
- trimmean-5, -6 and -15: a percent of 1 is `#NUM!` here; the page refuses only above 1 (K 6).
- C-pair-left-out: in 24 of its 25 cases (all but sumxmy2-14) the two lists hold different counts of numbers once texts, booleans and empty cells are ignored. The saved pages read literally give `#N/A`; emend-calc drops the pair. The two covariances' own pages are not among those saved.
- C-averagea-text: the pages say both that a text in a reference counts as 0 and that it is ignored. `aggregate.rs` says so.

I found no other difference that a saved page calls wrong.
