# M14 part 3 P5: the stop report before the logged run

State: the ONE dry run is done, 614 as expected, 0 not, 0 FINDING. No logged
run was started. HEAD is a48244d, 51 commits over origin's e7eda0b; the tree is
clean; nothing is pushed. The corpus was not read by any tool in this phase.

## Commits

- 57c4238: ruling T in the spec (doc).
- 1d80e66: comments and four tests, P4's leftovers (rulings S and T). Outside
  comments and tests `crates/` is 2f15325's; the driver checks it.
- a48244d: `tools/calc-survey/cases/0076.txt` (648 cases, two controls, 48
  functions, 120 tags, two cases not sent) and its test.

Tests: emend-calc 612, calc-survey 154, ref-survey 31, on both targets.

## Runs

- Trial, all lanes and all six rows, the corpus lane over 39 fictional
  workbooks: 630/0/0, <phase>/try1/run.log (5b9e72d2). In this mode the lines
  that name P4's logged output compare with an output made for the trial.
- Dry run, all lanes but the corpus: 614/0/0, <phase>/dry1/run.log (556f0715).
- One driver for both: scripts/m14p3-p5-run.sh (bef9914c), made by
  scripts/mk-driver.py (56dce653). The logged run would be the same file, mode
  `run`.

## The reference run (dry run's figures)

- Read 650 of 650, both controls 6 from 999. Agree 404, differ 208, refused 36,
  untagged 0. No case tagged with a LibreOffice cause agrees.
- Agreeing: same double 169, 15 digits 106, two-step 1, error 86, text 31,
  logical 11.
- The 244 differences and refusals are byte for byte those of
  expected-differences.txt, made from the probe before the run.
- Of the differing cases 34 have a cause in LibreOffice (error-kind 28,
  no-error 4, type 2); each function of each cause has its sentence of the page
  or Excel's logged answer, and the driver finds it there. The other
  differences are choices, stated limits or digits, for Excel in part 4.

## The second reference

It reads the 406 values that are no error and not refused: 354 numbers, 39
texts, 13 logicals. 344 are the same, 62 miss, none is left out. 71 of the 406
are held in by-hand.txt, worked from the case and not from the output.
The note had 61 misses of 265; stdev-1 is new, one of the 141 read since.

exact-causes.txt was made after the probe's misses were seen and before the
trial and the dry run. By cause: 42 are last digits of the financial formulas'
plain doubles (each within 8 last digits); the other 20:

- log-10 | design | LOG with a base is a quotient (A 3)
- log-11 | design | LOG with a base is a quotient (A 3)
- log-12 | design | LOG with a base is a quotient (A 3)
- log-17 | design | LOG with a base is a quotient (A 3)
- power-22 | design | a root of a number below 0 keeps Excel's double (A 4)
- power-23 | design | a root of a number below 0 keeps Excel's double (A 4)
- operator-power-15 | design | a root of a number below 0 keeps Excel's double (A 4)
- nper-8 | limit | A 2: terms cancel at a small rate
- nper-9 | limit | A 2: terms cancel at a small rate
- npv-8 | limit | H 1: a discount beside a middle, times 1E300
- irr-7 | design | D 2: settled within 1E-7 of 0
- rate-14 | limit | T 3: a double root
- rate-15 | limit | R 5: an amount lost
- rate-18 | fault | S 2: an amount lost above -0.5
- ddb-5 | limit | terms cancel
- effect-16 | limit | a step below the doubles
- xnpv-11 | limit | terms cancel
- dstdev-8 | limit | O 3: squares under the doubles
- dstdevp-6 | limit | O 3: squares under the doubles
- stdev-1 | limit | O 3: squares under the doubles

rate-18 is the one fault (S 2, tagged, for part 4). No miss is without a cause.

## Size and older files

- Dry run: the part adds 25296 bytes with recalculate not linked and 25268
  linked; e7eda0b 385400 and 517624, 1d80e66 410696 and 542892. All within the
  48 bytes of the recorded figures. The core's budget 420120, unchanged.
- 0068, 0069, 0070, 0074, 0075: the results are P4's logged ones, byte for byte.

## Controls

A planted wrong value is one difference more. A tag taken out is one untagged.
One last bit of a number, one character of a text, one of a logical and one of
a time are each one miss more. A changed number in the code is seen by the
comment check. 6 of 6 rules changed fail their named test. In the trial alone:
one changed line of the corpus output and one copy with a byte added are seen.

## Differences from the note, and what to know

1. Two rows were added to the note's four, for the case file's test.
2. The trial has a mode of its own, `try`, which takes the place of `rows`; it
   does not read the remote.
3. The values lane of P4 is not in the driver, since no code changed.
4. One comment line of 0076.txt's header is over 80 characters. Left, since the
   file is committed and only its look is concerned.
5. The six gaps and the three cases of ruling T 11 (type-12, type-13,
   error-type-12) go in the record's README, not yet written.

The host's drive: 45436 MiB free before and after both runs.

## ASK

The word for the ONE logged run at a48244d (or at a doc commit over it), then
the independent check and the record commit.
