# M14 part 3 P3: the stop report after the dry run (specs/0076, ruling N)

The 13 functions, MIRR below a rate of -1 and INDIRECT's `#REF!` are coded and
tested on both targets. The one dry run ended 582 as expected, 0 not, 0 findings,
exit 0. Nothing is pushed. I stop here for your reading; no logged run is started.

## The commits, on ee419ae (local; the tree is clean)

1. 0e35dc69a58c13f3b139f9d07f733098a3e7ee74: MIRR below a rate of -1.
2. 13927a258a8b3e80085045a7727e90748081e728: `Cells::holds_sheet`, INDIRECT.
3. 850bf37aa0c6aadbbff69d61990b410be0a2ed4a: four more cases of MIRR.
4. 113c8c7e21c331cf599f310cba4ead60cb451462: the 13. FUNCTIONS 230 to 243.

**You asked for three; there are four.** The rows trial came after commit 1 was
made, and four changed rules of MIRR failed no test: the sign of the cost, the
place of a sum on each side of -2, and the size of a term of the cost. Commit 3
adds four cases for them, worked to 120 digits outside. It also takes out a
condition with no effect (a cost at the first place not grown); the answers to
the 2003 calls below -1 and to P2's 65798 are the same bytes without it.

## The dry run

`<phase>/dry1/run.log`, 4514 lines, sha256
70b43793e292d41d1b40b1b7adc6fd4d05df404606510d8033aa7d56e7479d4c, 02:48:59Z to
03:08:24Z on 2026-12-30. Driver `<phase>/dry-driver.sh`, sha256
d32052524f96d71329dacf9eef6f14752ba79fbbedeb864f84ccdff78dbcbc44.

- The gate's nine steps pass, privacy included.
- Both targets: emend-calc 589 (569 before), calc-survey 152 (151), ref-survey
  31. Core budget 420120, unchanged.
- 135 of 135 changed rules fail their named test.
- The 39, on copies: without the 192 lines of P2's eleven names and the 13 (8
  each), the output is the base byte for byte.
- Older case files: 0068, 0070, 0074 and 0075 give P2's last logged results byte
  for byte. 0069 differs in two lines, indirect-9 and indirect-10, refused before
  and `#REF!` now (ruling N 3); its refused go from 14 to 12.
- Size on i686 musl against ee419ae: 7896 more with recalculate not linked, 9036
  linked. Now 403688 and 536180.
- The tests lose 11 lines: the count of functions, two lines of a module's
  heading, two loop heads made longer, and six lines that held INDIRECT to
  another workbook as refused.

## The values against second implementations (rulings M 2 and N 11)

| calls | not held | control |
|---|---|---|
| 54000 of the seven of databases, FIXED, DOLLAR | 0 | with the answers changed, values of each of the nine fail |
| 2003 of MIRR below -1 | 0 | at ee419ae neither list holds |
| 65798 of P2's eleven, again | 0 | (P2's) |

The bits are the same on both targets. TYPE, ERROR.TYPE, ISREF and AREAS have no
second implementation: tables of forms in the tests hold them.

**The first score of the 54000 was not clean.** 793 did not hold. One cause was
the code: DPRODUCT gave a 0 with a sign. It is fixed, with a row. The others I
settled by changing the scorer, so please judge them:

- A slip of the scorer's: its field for "an empty cell" was sometimes not empty.
- FIXED and DOLLAR within the last digits of the largest double: the text is
  written from the 15 figures even where that figure reads back past the doubles
  (`FIXED(1.7976931348623157E308,0)` begins 179,769,313,486,232). I took the
  code's answer as right, since nothing is rounded there.
- DPRODUCT where a product on the way leaves the doubles: `#NUM!` or 0 though the
  whole product is a double, by the order of the records. 142 calls.
- DSTDEV and DSTDEVP where the variance is past the doubles, or under the normal
  ones: `#NUM!`, 0 or few figures, though the deviation is a double. 195 calls
  each.

The last two are what the shared aggregates do for PRODUCT and STDEV today. For
those calls the scorer repeats the crate's steps, so it is no independent proof
of them. If you want them right, PRODUCT and STDEV change with them.

## What ruling N asked this report to name

- **An error newer than the page's list** in ERROR.TYPE is refused under the
  class `function`, and the refusal's `function` says ERROR.TYPE. No new class.
- **`holds_sheet`** is a public method of `Cells` with a default of None, "not
  known". Part 4's changelog names it.

## Findings

1. **Fixed by commit 2: a wrong number.** `ROWS(INDIRECT("Gone!A1:A3"))` gave 3
   for a sheet that is not there. It is `#REF!` now.
2. **Not fixed, older than this phase, a wrong answer.** The unquoted
   `INDIRECT("[Book1.xlsx]Data!A1")` gives `#REF!` even where Book1.xlsx is the
   formula's own workbook: the parser refuses the text. The quoted form
   `'[Book1.xlsx]My Data'!A1` is refused, as the crate does not know its
   workbook's name. I propose the same refusal for the unquoted one, in P4 with
   INDIRECT's other two.
3. **Not fixed, older.** `PRODUCT(-1,0)` gives a 0 with a sign. I have not looked
   at how it is written to a file.
4. A comma binds tighter than `+` in the parser, so `ISREF((A1,A2+1))` is an
   operator over a union and refused; `(A1,(A2+1))` is read.

## Choices for P5's tagged cases and part 4

Asked first: TYPE of an area of more than one cell, 64. Then: MIRR's `#NUM!` where
the terms of a sum cancel past 2^-20; DGET of an empty field; the newer errors;
`ISREF(IFERROR(A1,0))` and `ISREF(+A1)`, FALSE; AREAS of an error and of a value;
DCOUNTA of an error and of an empty text; DPRODUCT of no number, 0; ERROR.TYPE
over an area, which takes the intersection; FIXED and DOLLAR with an empty second
argument, with 128 decimals, past 15 figures, and for a negative number that
rounds to 0. AREAS over references joined by a space stays refused.

## What I need from you

A ruling on this report, on finding 2, and on DPRODUCT and the two deviations;
then the word for the logged run, or changes. The driver runs as it stands for
the commits above; a doc commit is added to its chain by
`<phase>/scripts/mk-driver.py`.
