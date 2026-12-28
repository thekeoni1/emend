# Milestone 14 part 1 P4: the reference run and the size (specs/0074)

Rulings O, P and Q. P4 holds the 31 newer functions against the pinned
LibreOffice image, measures the evaluator's size, and adds the tests P3 lacked.
No code of a crate changes outside tests. LibreOffice is not Excel: whether
Excel gives these values is part 4's to ask.

`<phase>` is `<home>/.cache/emend-build/m14p1-p4`. Line numbers are `run.log`'s.

## The commits

- 0ff86cd: ruling O; 79ff413: ruling P; fb5a808: ruling Q.
- 76a2f23: ruling O 1's tests.
- 27d51b7: `tools/calc-survey/cases/0074.txt` and its test.
- 87c826f: the tags of three cases. The logged run's code commit.

## Files

| File | What it is | sha256 |
|---|---|---|
| run.log | the logged run at 87c826f | 6ea0165620ca44a3d97d6eaaf57cb4a29a789538c22156839f617d64aa862e5e |
| m14p1-p4-run.sh | its driver | 301c1f3c8d54f111b45dc3c9f2acf7cf1897364a39ed72da66e756501e6ca673 |
| dry1-run.log | the dry run at 27d51b7 | 0c19040679604dded25b8d1142138dbde2903f1dbbb00a94b593dc011b8b357e |
| m14p1-p4-run-dry1.sh | its driver | cc5784d255bb0650cd0a16f5f2dcbc5da6db079af6769ea563b26631b9624a42 |
| reference.md | the table by function; every difference and refusal with tag and cause | fdac92a9d47f73a3ff32db5ca49f2e0953658942d75a46519563b8c533813f72 |
| stop-report.md | the report after the dry run | 80f6be7a804aa6072dd82d8e113c999c7e82cc6fff06c75b0233afae3036f166 |
| design-note.md | the note ruling P accepts | a746d15b9e5a23f515bbbad29d0ad535b95fd367c807f9da499807e2b154eeea |
| independent-check.md | the independent check | (in the commit message) |

The driver's map of each case's tag and probe line, which the check read as
`cases-map.tsv`, is not recorded: `.gitignore` keeps its extension out.
`<phase>/scripts/cases-map-2.tsv` has sha256
6f87682f6e1c06101da413f0f71275aec4a716d830eda83e6904870e6575eb20,
as the driver holds it. `reference.md` has the probe line of each cause.

## The logged run

From 04:33:35Z to 04:45:50Z on 2026-12-28: 308 as expected, 0 not, 0 FINDING,
exit 0 (3095). The dry run had 299, 0 and 3 FINDING, exit 1: three cases with
no tag that differ from LibreOffice (dry1-run.log 3036 to 3038). Ruling Q reads
none as a fault and names their tags. A `diff` of the two comparisons, in no log,
shows those tags and their count alone.

- The gate: nine PASS (666 to 685).
- Tests on the host and on i686: emend-calc 434, calc-survey 150, ref-survey 31
  (1148 to 2020).
- The core's budget: 420120, unchanged (2095).
- From d9a3a62 on, four test files, the case file and its test alone changed
  outside specs, records and documents (657). So no corpus was read (ruling
  P 2), and P3's counts over the 39 are of the same code.

## The carried tests (ruling O 1)

Each fails with its rule changed in a copy (2223 to 2543):

| Rule | Test |
|---|---|
| the argument counts of the 31, written out | `eval::functions::tests::p3_the_newer_functions_take_the_counts_written_here` |
| `WORKDAY.INTL`'s seven days off judged before a start out of range | `eval::dates::tests::p3_workday_intl_judges_seven_days_off_before_the_start` |
| `COVARIANCE.P` and `.S` past the doubles are `#NUM!` | `eval::numeric::tests::p3_a_covariance_past_the_doubles_is_num` |
| `DAYS` of a text with no year, no date given | `eval::dates::tests::p3_days_of_a_text_with_no_year_and_no_today_is_refused` and, through `recalculate`, `recalc::tests::p3_days_of_a_text_with_no_year_and_no_date_given_is_reported` |

For the counts, every fewest and every most was moved up and down by its step,
and each of the four messages names all 31.

## The reference run

377 lines written and read: 375 cases and two controls, which came back 6
(2805, 2807). One wrong value planted is one difference more (2835).

| | Cases |
|---|---|
| agree | 265 |
| differ | 99: 48 choices, 51 causes in LibreOffice |
| refused | 11, all tagged |
| no tag, among those that differ or are refused | 0 |

These are ruling Q 6's totals (3062). No case tagged with a cause in LibreOffice
agrees (3005). No copy value is `#NAME?`, so the image
computes all 31 (2811). `reference.md` has the table by
function and each difference.

- A tag `LO-` is a reading of two values: LibreOffice's code was not read.
- Of the 265, 55 are tagged choices, listed by tag alone (2981 to 3004). They
  agree with LibreOffice and stay open until Excel answers.
- Four formulas are marked not sent to Excel: `ISFORMULA(5)`, `ISFORMULA(1/0)`,
  `RANK.EQ(5,5)`, `RANK.AVG(5,5)`. That Excel refuses them is an expectation.
  Part 4 sends each in a workbook of its own.

## The older case files

`calc-survey` built at dd3c9f7 and at 87c826f gives the same bytes for
`0068.txt` (432 lines), `0069.txt` (301, 14 refused) and `0070.txt` (145, 9
refused) (2586 to 2603). With one value changed in a copy the comparison fails.
It does not compare a refusal's class, and leaves out `dsum-11`. No case there
calls `NETWORKDAYS`, `RANK` or `SLOPE`. Their tests, among others:
`networkdays_counts_monday_to_friday`,
`rank_ties_order_and_a_number_not_in_the_list` and `slope_reads_pairs`.

## The size

The evaluator's consumers, i686 musl, profile `size`, both commits built in turn
at one path (3075 to 3088):

| `recalculate` | Recorded at 531c777 | dd3c9f7 | 87c826f | Change |
|---|---|---|---|---|
| not linked | 332940 | 332956 | 353152 | +20196 |
| linked | 463316 | 463268 | 488320 | +25052 |

The linked start is 48 bytes from the recorded figure, the most ruling P 6
allows. In the dry run it was 463284 and the change 25036; the end was the same.
The change covers P1 to P3 and the graph's fix 78d14a9.

## What the independent check found

Its answer is `independent-check.md`, verbatim: PARTLY, YES, PARTLY. It found no
value wrong against a rule stated without ambiguity. After it, sentences of this
file and of `reference.md` were corrected; no check read the corrections. The
case file, its tags and the tests are unchanged. For planning:

- **quartile-inc-3 may be a fault.** `QUARTILE.INC` with -0.5 is 1 here. The page
  makes a quart below 0 `#NUM!` and truncates one that is no integer, without
  the order. `QUARTILE`, published in 0.4.0, gives the same 1, and Excel was not
  asked. The tag `LO-quart-negative` says more than is known.
- xmatch-4, xmatch-8 and xor-8 are choices by ruling Q 3's own test, not only
  causes in LibreOffice.
- Choices with no case, or none that tests them: `NUMBERVALUE` with `,` alone
  (numbervalue-7 does not tell it apart) and of a time; the first error by place
  in `COVARIANCE`; three steps of the order of errors in the two `.INTL`; the
  tie under match mode 1; a lookup value of more than one cell; `XMATCH`'s modes
  -1, 1 and those not listed, and its binary search; `ISFORMULA` of a cell an
  array formula fills, which one generated sheet cannot hold.
- Rules with no case: `UNICHAR` below 0, a number of 0 in the two `.MATH`, an
  error cell in `COVARIANCE.S`, `XMATCH`'s own `#N/A`, `DAYS` with its start out
  of range, ten of the 14 weekend numbers. The answer names no value it found
  wrong in them.
- The test of the counts takes a panic as a count let through, so a function
  that panics at a legal count passes it.
- `stop-report.md` is recorded as planning read it. Its cause for
  `LO-separators` is wrong where it says that LibreOffice fails with one
  argument: it does so on a text that holds `.` or `,`.

## For part 4

The case file whole, and the list of the design note's section 6. The choice
`Q-numbervalue-empty-cell` joins it (ruling Q 3).
