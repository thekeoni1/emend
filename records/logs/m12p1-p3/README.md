# specs/0068 P3 logs: the reference run and the size

specs/0068-calc-functions-third-set.md, "The reference run and the size
(P3)", planning's rulings F (in the spec at 12db462), G (at 5b978e9) and
H (at 69c7dda), and ruling I as planning's message gives it (planning
writes I into the spec after this record; the message is not in the
repository and was handed to the independent check as a file).
`<phase>` is `<home>/.cache/emend-build/m12p1-p3`, `<build>` is
`<home>/.cache/emend-build` and `<corpus>` is
`<home>/emend-testing/corpus`.

The commits of P3, oldest first (the run log's `git log` prints the last
six, newest first, run.log 668-673; 12db462 is checked as f654383's
parent, line 682, and its subject is as dry1-run.log 631 prints it):

- 12db462 M12 part 1 P2: commit planning docs (0068 ruling E, P2 verification, ruling F; ROADMAP)
- f654383 M12 part 1 P3: the carry, tests alone (0068 ruling F 1)
- 5b978e9 M12 part 1 P3: commit planning docs (0068 ruling G)
- 413d090 M12 part 1 P3: the reference cases and the tool (0068 ruling G)
- 69c7dda M12 part 1 P3: commit planning docs (0068 ruling H)
- 3658172 M12 part 1 P3: tag the 53 by cause (0068 ruling H 4)
- c786015 M12 part 1 P3: SUBTOTAL 2 and 102 take COUNT's rule (0068 ruling H 5)

Their parent is 4983987 (P2's record, local), eleven commits after main
as pushed, 9611f15. The carry's message holds a body line that starts
"table-driven: ", a recorded fault (ruling G 1); git's trailer parse
takes the Co-Authored-By line alone, and the log shows it.

Planning's word for the logged run (ruling I item 4) named the tip
c786015, a clean tree, the driver's sha256 e148600c... and its one mode
`run`, in a fresh run directory. The log prints the invocation and the
driver's sha256 (run.log 11 and 13). The run directory shows only as
`<run>`; the driver refuses one that exists. The implementing session
ran it once in `<phase>/logged`, which the log cannot show.

## Files

| File | sha256 |
|---|---|
| run.log, the logged run at c786015 | 1ca381ac99e006ab29d79728a31ae1fd97c72115973232f04b77a51dc5b854d8 |
| dry1-run.log, the first dry run at 413d090 | 5bd7cb07cbf1984709d749a1bdc421c9d2ea1c5ad308a0e83e64212c14b14c32 |
| dry2-run.log, the second dry run at c786015 | e6efb4f7b748e37bbc21d5202ff34d3b085cd14e4abd32fef4db79f928e50269 |
| m12p1-p3-run-dry1.sh, the driver of the first dry run | 287102d989e4aa63fa73c28ffbf4e9934255fc2aed077f7d4049bac067079c6d |
| m12p1-p3-run.sh, the driver of the second dry run and the logged run | e148600c2616703aa48b6cb000243d1538c991b98b63a724aac82dfbdd7593ed |
| design-note.md, the design note planning accepted by ruling G | 51fca67f555f574bd82925d27770334995cf132b7bdc035b65d3a8cd245ad9ee |
| independent-check-1.md, the independent check | (in the commit) |

## The dry runs

The first ran at 413d090 from 2026-12-18T01:37:14Z to 01:50:58Z and
ended with exit 0: 125 checks and controls as expected, 0 not, 53
FINDING lines, no home path (dry1-run.log 2 and 2431-2438). The 53 were
the untagged differences of the reference run; ruling H read them,
found none where emend-calc leaves a rule the spec states, and ruled
the named fixes: the 53 tagged by cause (3658172) and SUBTOTAL 2 and
102 given COUNT's rule (c786015), with the driver extended to those
commits, to the counts before and after the fix, and to ruling H 7's
figures. The second ran at c786015 from 01:55:19Z to 02:09:04Z and
ended with exit 0: 136, 0, 0 FINDING lines, no home path (dry2-run.log
2 and 2598-2605). Ruling I read it and gave the word.

## The logged run

It went from 2026-12-18T02:09:53Z to 02:23:39Z (run.log 2 and 2601) and
ended with exit 0 (line 2604). The summary (lines 2598-2602): 136 checks
and controls as expected, 0 not, 0 FINDING lines, "run log checks all as
expected: yes". No line holds a home path (line 2605).

- The commits (lines 666-838): the chain, each commit's files and the
  doc files' sha256 against the briefs, each message, the tags commit
  changing the tag field alone of 53 case lines, the fix's two files,
  the files under crates being the carry's and the fix's alone, no
  unsafe, ASCII, the case file not ignored, lib.rs's "52" kept.
- The gate exits 0 with PASS on its nine steps (lines 850-851).
- The tests on both targets: emend-calc 268, calc-survey 124, ref-survey
  31, on the host (lines 1136, 1271, 1313) and on
  i686-unknown-linux-musl (lines 1611, 1746, 1788); calc-survey's cases
  module ran its 6 on each (lines 1314 and 1789).
- The core's budget: 989560 - 533216 = 456344, unchanged (lines
  1878-1879).
- The counts over the 39: --whole read 39 workbooks (line 1919); written
  by Excel 1640 1633 3 2 2 0 and all 263528 263043 175 277 3 30 (read,
  agree, differ, kept, refused, stale; lines 1920-1921), the record's
  rows; the output byte for byte P2's logged one (line 1934) and the
  same before and after the fix, against the first dry run's output at
  413d090 (lines 1935-1940).
- The reference run (lines 1941-2248): the case file read is the
  committed one, 387 case lines, 387 written (lines 1944-1948);
  LibreOffice ran once and wrote the copy (line 1954); the comparison is
  whole, 387 read, no cell still stale, both controls back at 6, the
  counts add up (lines 2089-2094); the planted copy has exactly one
  difference more, sumsq-1 (lines 2121-2122); agree 317, differ 68,
  refused 0, none untagged, ruling H 7's figures (lines 2175-2176).
- The size (lines 2249-2596), i686-unknown-linux-musl, profile size,
  section bytes of the consumers of records/logs/m11p6-p4, built at
  c786015: emend-calc without recalculate 667628 - 393748 = 273880,
  recorded 249828, +24052; with recalculate 1291072 - 863648 = 427424,
  recorded 403416, +24008 (lines 2594-2595). Ruling I 3 records them.

The logged log differs from the second dry log only in the run's times,
the free space, cargo's printing order, the build and test timings, and
the sha256 of LibreOffice's copy, which LibreOffice writes anew each
run; the comparison's output is the same in both.

## The table by function

From the logged run's comparison (run.log 2124-2169; the two controls
not counted). The agreements: boolean 69, digits_15 23, error 72, same_double 153 (lines 2171-2174).

| Function | Read | Agree | Differ | Refused |
|---|---|---|---|---|
| AVERAGEA | 6 | 4 | 2 | 0 |
| AVERAGEIFS | 8 | 8 | 0 | 0 |
| CEILING | 15 | 14 | 1 | 0 |
| CORREL | 6 | 5 | 1 | 0 |
| COUNT | 7 | 5 | 2 | 0 |
| COUNTBLANK | 6 | 6 | 0 | 0 |
| EXP | 9 | 9 | 0 | 0 |
| FLOOR | 14 | 11 | 3 | 0 |
| INT | 9 | 7 | 2 | 0 |
| INTERCEPT | 6 | 5 | 1 | 0 |
| ISBLANK | 9 | 8 | 1 | 0 |
| ISERR | 8 | 8 | 0 | 0 |
| ISERROR | 7 | 7 | 0 | 0 |
| ISEVEN | 12 | 9 | 3 | 0 |
| ISLOGICAL | 7 | 7 | 0 | 0 |
| ISNA | 8 | 8 | 0 | 0 |
| ISNONTEXT | 7 | 6 | 1 | 0 |
| ISODD | 12 | 9 | 3 | 0 |
| ISTEXT | 8 | 7 | 1 | 0 |
| LN | 9 | 6 | 3 | 0 |
| LOG | 13 | 9 | 4 | 0 |
| LOG10 | 9 | 7 | 2 | 0 |
| MAXA | 6 | 4 | 2 | 0 |
| MEDIAN | 6 | 3 | 3 | 0 |
| MINA | 6 | 4 | 2 | 0 |
| MODE | 6 | 3 | 3 | 0 |
| MROUND | 16 | 14 | 2 | 0 |
| N | 9 | 9 | 0 | 0 |
| OR | 8 | 8 | 0 | 0 |
| PERCENTILE | 9 | 5 | 4 | 0 |
| PI | 5 | 5 | 0 | 0 |
| POWER | 11 | 9 | 2 | 0 |
| PRODUCT | 6 | 5 | 1 | 0 |
| QUARTILE | 9 | 6 | 3 | 0 |
| ROUNDDOWN | 10 | 10 | 0 | 0 |
| ROUNDUP | 12 | 11 | 1 | 0 |
| SIGN | 9 | 9 | 0 | 0 |
| SMALL | 7 | 3 | 4 | 0 |
| SQRT | 9 | 8 | 1 | 0 |
| STDEV | 6 | 4 | 2 | 0 |
| STDEVP | 6 | 4 | 2 | 0 |
| SUBTOTAL | 4 | 4 | 0 | 0 |
| SUMSQ | 7 | 5 | 2 | 0 |
| TRUNC | 11 | 11 | 0 | 0 |
| VAR | 6 | 4 | 2 | 0 |
| VARP | 6 | 4 | 2 | 0 |
| all | 385 | 317 | 68 | 0 |

## The 68 tagged differences, by tag

Listed for part 4's Excel set with both values; the whole case file is
that set (ruling H 3). Every value is fictional. From run.log 2178-2245.

A1-iseven-boolean: ISEVEN and ISODD of a boolean (ruling A 1), 2.

| Id | Function | emend-calc | LibreOffice |
|---|---|---|---|
| iseven-10 | ISEVEN | #VALUE! | FALSE |
| isodd-10 | ISODD | #VALUE! | TRUE |

A6-mode-equality: MODE's equality (ruling A 6), 1.

| Id | Function | emend-calc | LibreOffice |
|---|---|---|---|
| mode-4 | MODE | #N/A | #VALUE! |

A6-percentile-error-order: the order of PERCENTILE's errors (ruling A 6), 1.

| Id | Function | emend-calc | LibreOffice |
|---|---|---|---|
| percentile-8 | PERCENTILE | #N/A | #VALUE! |

A6-quartile-error-order: the order of QUARTILE's errors (ruling A 6), 1.

| Id | Function | emend-calc | LibreOffice |
|---|---|---|---|
| quartile-8 | QUARTILE | #N/A | #VALUE! |

D5-round-past: ROUNDUP and ROUNDDOWN past the 15-digit decimal (ruling D 5), 1.

| Id | Function | emend-calc | LibreOffice |
|---|---|---|---|
| roundup-12 | ROUNDUP | 0.1 | 0.100000000000001 |

D4-int-trunc: INT on the double just below a whole number (ruling D 4), 2.

| Id | Function | emend-calc | LibreOffice |
|---|---|---|---|
| int-8 | INT | 2.0 | 3.0 |
| int-9 | INT | 2.0 | 3.0 |

D3-signs: the sign rows of CEILING, FLOOR and MROUND (rulings D 3, G 6), 5.

| Id | Function | emend-calc | LibreOffice |
|---|---|---|---|
| ceiling-10 | CEILING | #NUM! | #VALUE! |
| floor-10 | FLOOR | #NUM! | #VALUE! |
| floor-12 | FLOOR | #DIV/0! | #VALUE! |
| mround-9 | MROUND | #NUM! | -3.0 |
| mround-10 | MROUND | #NUM! | 3.0 |

D5-floor-0-0: FLOOR(0,0) (ruling D 5), 1.

| Id | Function | emend-calc | LibreOffice |
|---|---|---|---|
| floor-13 | FLOOR | #DIV/0! | 0.0 |

D5-log-empty-base: LOG with a base written empty (ruling D 5), 1.

| Id | Function | emend-calc | LibreOffice |
|---|---|---|---|
| log-13 | LOG | #NUM! | #VALUE! |

LO-boolean-cell: a boolean cell counted as a number by LibreOffice (ruling H 4), 9.

| Id | Function | emend-calc | LibreOffice |
|---|---|---|---|
| count-1 | COUNT | 1.0 | 2.0 |
| count-3 | COUNT | 1.0 | 2.0 |
| median-3 | MEDIAN | 3.0 | 1.0 |
| small-5 | SMALL | 5.0 | 1.0 |
| stdev-3 | STDEV | 1.4142135623730951 | 1.15470053837925 |
| stdevp-3 | STDEVP | 1.0 | 0.942809041582063 |
| var-3 | VAR | 2.0 | 1.33333333333333 |
| varp-3 | VARP | 1.0 | 0.888888888888889 |
| sumsq-2 | SUMSQ | 6.25 | 7.25 |

LO-direct-argument: a numeric text or a boolean written as an argument (ruling H 4), 10.

| Id | Function | emend-calc | LibreOffice |
|---|---|---|---|
| averagea-3 | AVERAGEA | 1.3333333333333333 | 0.666666666666667 |
| maxa-3 | MAXA | 2.0 | 1.0 |
| mina-3 | MINA | 1.0 | 0.0 |
| median-6 | MEDIAN | 1.0 | #VALUE! |
| stdev-4 | STDEV | 0.5773502691896257 | #VALUE! |
| stdevp-4 | STDEVP | 0.4714045207910317 | #VALUE! |
| var-4 | VAR | 0.3333333333333333 | #VALUE! |
| varp-4 | VARP | 0.2222222222222222 | #VALUE! |
| product-6 | PRODUCT | 2.0 | #VALUE! |
| sumsq-4 | SUMSQ | 5.0 | #VALUE! |

LO-direct-text: a text that is no number written to AVERAGEA, MAXA or MINA (ruling H 4), 3.

| Id | Function | emend-calc | LibreOffice |
|---|---|---|---|
| averagea-4 | AVERAGEA | #VALUE! | 0.0 |
| maxa-4 | MAXA | #VALUE! | 0.0 |
| mina-4 | MINA | #VALUE! | 0.0 |

LO-error-kind: LibreOffice's #VALUE! where the documented error is #NUM!, #DIV/0! or #N/A (ruling H 4), 20.

| Id | Function | emend-calc | LibreOffice |
|---|---|---|---|
| median-5 | MEDIAN | #NUM! | #VALUE! |
| mode-2 | MODE | #N/A | #VALUE! |
| small-3 | SMALL | #NUM! | #VALUE! |
| small-4 | SMALL | #NUM! | #VALUE! |
| intercept-3 | INTERCEPT | #N/A | #VALUE! |
| correl-3 | CORREL | #N/A | #VALUE! |
| percentile-5 | PERCENTILE | #NUM! | #VALUE! |
| percentile-6 | PERCENTILE | #NUM! | #VALUE! |
| percentile-7 | PERCENTILE | #NUM! | #VALUE! |
| quartile-7 | QUARTILE | #NUM! | #VALUE! |
| quartile-9 | QUARTILE | #NUM! | #VALUE! |
| sqrt-8 | SQRT | #NUM! | #VALUE! |
| ln-3 | LN | #NUM! | #VALUE! |
| ln-7 | LN | #NUM! | #VALUE! |
| ln-8 | LN | #NUM! | #VALUE! |
| log-3 | LOG | #NUM! | #VALUE! |
| log-11 | LOG | #DIV/0! | #VALUE! |
| log-12 | LOG | #NUM! | #VALUE! |
| log10-3 | LOG10 | #NUM! | #VALUE! |
| log10-8 | LOG10 | #NUM! | #VALUE! |

LO-power-zero: POWER at 0 with a power of 0 or below (ruling H 4), 2.

| Id | Function | emend-calc | LibreOffice |
|---|---|---|---|
| power-7 | POWER | #NUM! | 1.0 |
| power-8 | POWER | #DIV/0! | #NUM! |

H4-mode-ties: MODE with tied counts, a named choice (ruling H 4), 1.

| Id | Function | emend-calc | LibreOffice |
|---|---|---|---|
| mode-3 | MODE | 3.0 | 1.0 |

J7-small-k: SMALL with a k that is not whole, which follows LARGE's rule of specs/0066 ruling J 7 (ruling H 4), 1.

| Id | Function | emend-calc | LibreOffice |
|---|---|---|---|
| small-6 | SMALL | 5.0 | 3.0 |

H4-iseven-text-empty: ISEVEN and ISODD of a numeric text and of an empty cell, a named choice (ruling H 4), 4.

| Id | Function | emend-calc | LibreOffice |
|---|---|---|---|
| iseven-6 | ISEVEN | TRUE | #VALUE! |
| iseven-7 | ISEVEN | TRUE | #VALUE! |
| isodd-6 | ISODD | FALSE | #VALUE! |
| isodd-7 | ISODD | FALSE | #VALUE! |

LO-empty-text-cell: the empty text written as a cell's own value, which LibreOffice reads as an empty cell (ruling H 4), 3.

| Id | Function | emend-calc | LibreOffice |
|---|---|---|---|
| isblank-5 | ISBLANK | FALSE | TRUE |
| istext-5 | ISTEXT | TRUE | FALSE |
| isnontext-5 | ISNONTEXT | FALSE | TRUE |

## The independent check

independent-check-1.md holds the answer verbatim: YES, YES, PARTLY.
After it this README was changed only at the statements its question 3
named: the nine LibreOffice and named-choice tags are described in
ruling H 4's words (the labels G1 to G9, which were the stop report's,
are gone), the cases module's lines are cited, and the source of
12db462's subject is given. The run directory statement stays as the
implementing session's own, which the log cannot show. Its points on
the code go to planning, unchanged in this record: the SUBTOTAL test
does not tell 2 from 102 or test a nested SUBTOTAL; mode-4's case
gives no repeat on either side, so it shows LibreOffice's error kind
rather than MODE's equality; the tags commit also changes the header's
tag list and comment; the plant is a third mode where the note said
two; the driver's head comment still says four commits; and the tool
risks it lists, none of which changes this run's counts.

## Not done in P3

No document sentence (ruling A 4); the Excel check of the whole case
file is part 4's.
