# M14 part 1 P4: the stop report after the dry run (specs/0074, ruling P 8)

The dry run ended with 299 checks as expected, 0 not, and 3 FINDING lines, so
its exit status is 1. The three are cases with no tag that differ from
LibreOffice. I read none of them as a fault of emend-calc. I stop for a ruling
on their tags (ASK 1).

## The commits

- 79ff413: ruling P, the spec at planning's sha256.
- 76a2f23: ruling O 1's tests, four test files.
- 27d51b7: `tools/calc-survey/cases/0074.txt` and its test. The run's code
  commit.

From d9a3a62 on, those four test files, the case file and its test are all that
changed outside specs, records and documents (the driver checks it), so no
corpus was read (ruling P 2). Nothing is pushed.

## The run

`<phase>/dry1/run.log`, 3071 lines, sha256
0c19040679604dded25b8d1142138dbde2903f1dbbb00a94b593dc011b8b357e, from
04:18:27Z to 04:31:10Z on 2026-12-28. The driver,
`<phase>/scripts/m14p1-p4-run.sh`, has sha256
cc5784d255bb0650cd0a16f5f2dcbc5da6db079af6769ea563b26631b9624a42.

- The gate: nine PASS, privacy included.
- Tests on both targets: emend-calc 434, calc-survey 150, ref-survey 31.
- The core's budget: 420120, unchanged.

## The carried tests, each by name (rulings O 1 and O 3)

| Rule | Test | Fails with |
|---|---|---|
| the counts of the 31 | `eval::functions::tests::p3_the_newer_functions_take_the_counts_written_here` | every fewest raised, lowered, every most raised, lowered: four runs, each naming all 31 |
| seven days off before the start | `eval::dates::tests::p3_workday_intl_judges_seven_days_off_before_the_start` | the check moved after the start |
| `COVARIANCE` past the doubles | `eval::numeric::tests::p3_a_covariance_past_the_doubles_is_num` | the result given unchecked |
| `DAYS`, no year and no date | `eval::dates::tests::p3_days_of_a_text_with_no_year_and_no_today_is_refused` | `date_text_not_read` in its place |
| the same through `recalculate` | `recalc::tests::p3_days_of_a_text_with_no_year_and_no_date_given_is_reported` | the same change |

The false comment is corrected. The case file's test is
`cases::tests::the_file_of_specs_0074_reads_and_covers_the_31_and_each_tag`.

## The reference run

377 lines written and read, none stale, both controls back at 6. The planted
wrong value (networkdays-intl-1) is one difference more. The image computes
all 31: no copy value is `#NAME?`.

| | Cases |
|---|---|
| agree | 265, of which 55 are tagged choices |
| differ, a tagged choice | 47 |
| differ, a tagged LibreOffice cause | 49 |
| differ, no tag | 3 |
| refused, each tagged | 11 |
| all | 375 |

No case tagged with a LibreOffice cause agrees.

The three with no tag:

| Case | Formula | emend-calc | LibreOffice | My reading |
|---|---|---|---|---|
| numbervalue-11 | `NUMBERVALUE("",".",",")` | 0 | `#VALUE!` | Microsoft's page: an empty text is 0. LibreOffice departs |
| numbervalue-19 | the same of an empty cell | 0 | `#VALUE!` | an empty cell read as the empty text; the page does not name a cell |
| isformula-6 | `ISFORMULA(IF(TRUE,5))` | `#VALUE!` | FALSE | the cause of isformula-3, `LO-isformula-value`; Microsoft's page: `#VALUE!` where the argument is no reference |

By function (read, agree, differ, refused):

| | | |
|---|---|---|
| `NETWORKDAYS.INTL` 25, 15, 10, 0 | `WORKDAY.INTL` 25, 14, 11, 0 | `CEILING.MATH` 22, 22, 0, 0 |
| `CONCAT` 10, 6, 4, 0 | `COVARIANCE.P` 11, 7, 4, 0 | `COVARIANCE.S` 8, 3, 5, 0 |
| `DAYS` 17, 10, 4, 3 | `FLOOR.MATH` 20, 20, 0, 0 | `IFNA` 8, 7, 1, 0 |
| `IFS` 8, 7, 1, 0 | `ISFORMULA` 8, 4, 4, 0 | `ISOWEEKNUM` 12, 9, 3, 0 |
| `MAXIFS` 8, 8, 0, 0 | `MINIFS` 6, 5, 1, 0 | `MODE.SNGL` 7, 3, 4, 0 |
| `NUMBERVALUE` 26, 16, 10, 0 | `PERCENTILE.INC` 8, 5, 3, 0 | `QUARTILE.INC` 7, 4, 3, 0 |
| `RANK.AVG` 8, 7, 1, 0 | `RANK.EQ` 8, 7, 1, 0 | `STDEV.P` 5, 5, 0, 0 |
| `STDEV.S` 7, 5, 2, 0 | `SWITCH` 12, 6, 6, 0 | `TEXTJOIN` 14, 10, 4, 0 |
| `UNICHAR` 12, 6, 5, 1 | `UNICODE` 6, 5, 1, 0 | `VAR.P` 5, 5, 0, 0 |
| `VAR.S` 5, 5, 0, 0 | `XLOOKUP` 37, 24, 7, 6 | `XMATCH` 12, 9, 2, 1 |
| `XOR` 8, 6, 2, 0 |  |  |

## The older case files (ruling P 5)

`calc-survey` at dd3c9f7 and at 27d51b7 give the same bytes: 0068 432 lines,
0069 301 with 14 refused, 0070 145 with 9 refused. One value changed in a copy
makes the comparison fail. Not compared: a refusal's class, and `dsum-11`. No
case there calls `NETWORKDAYS`, `RANK` or `SLOPE`.

## The size (ruling P 6)

| `recalculate` | Recorded | dd3c9f7 in this run | 27d51b7 | Change in this run |
|---|---|---|---|---|
| not linked | 332940 | 332956 | 353152 | +20196 |
| linked | 463316 | 463284 | 488320 | +25036 |

The start is 16 and 32 bytes from the recorded figures, within the 48 allowed.
The change covers P1 to P3 and the graph's fix.

## Where the work departs from the note

- 375 cases, not the 364 planned: `NUMBERVALUE` 26 for 24, `XLOOKUP` 37 for 34,
  `COVARIANCE.P` 11 for 10, `DAYS` 17 for 16, `NETWORKDAYS.INTL` 25 for 24,
  `WORKDAY.INTL` 25 for 22.
- Five `NUMBERVALUE` cases do not name both separators, not two:
  numbervalue-4, -7, -8, -9 and -10.
- 15 LibreOffice causes, not the note's eight. Each stands on a probe line
  (appendix 2).
- The test of the counts treats a panic in a function as a wrong count. With a
  fewest lowered, a function called with no argument panics, and the test would
  have stopped at the first name.

Before the dry run I did three things that are in no log: broke each rule in a
copy to see its test fail; read emend-calc's own values for the new cases
against the notes; and rehearsed the driver with the gate, the tests and
LibreOffice stubbed, the size lane building dd3c9f7 twice. No LibreOffice run
of `0074.txt` was made before the dry run.

## ASKs

1. The three tags. I propose `LO-numbervalue-empty` for numbervalue-11 and
   numbervalue-19 and `LO-isformula-value` for isformula-6, in one commit that
   changes those three lines, the header's tag list and the test's list of
   causes. Accepted?
2. After that commit, is a second dry run wanted, or the logged run at once?
   The driver would gain the commits, the map of tags and the totals (agree
   265, differ 99, refused 11, none untagged). I propose the logged run at
   once: no code changes, and a wrong total fails the run.

## Appendix 1: the tagged choices that differ or are refused

| Tag | What differs | Cases: emend-calc, LibreOffice |
|---|---|---|
| `D11-now-no-date` | no date given, so refused | days-17: `refused.today_not_given`, `#VALUE!` |
| `H-empty-result` | a result written empty is 0 here; LO gives #N/A | ifs-5: `0.0`, `#N/A`; ifna-5: `0.0`, `#N/A`; switch-10: `0.0`, `#N/A` |
| `H-isformula-error` | an error is itself; LO gives FALSE | isformula-7: `#DIV/0!`, `FALSE`; isformula-8: `#DIV/0!`, `FALSE` |
| `H-join-delimiter` | an error in a delimiter not reached is not seen; LO sees it | textjoin-13: `"a,b"`, `#N/A` |
| `H-join-limit` | the length limit met before the error; LO has no such limit | concat-8: `#VALUE!`, `#N/A` |
| `H-lookup-empty` | an empty cell finds the first empty cell; LO finds none | xlookup-22: `3.0`, `#N/A` |
| `H-lookup-kind` | one kind compared; LO takes "3" as 3, and a boolean as a number | xlookup-24: `#N/A`, `30.0`; xlookup-25: `2.0`, `5.0` |
| `H-lookup-mode` | match mode 3 is #VALUE!; LO computes | xlookup-32: `#VALUE!`, `30.0` |
| `H-lookup-optional` | modes written empty are not given; LO gives #VALUE! | xlookup-34: `30.0`, `#VALUE!` |
| `H-numbervalue-form` | "%" and a group separator in an exponent are no numbers; LO reads both | numbervalue-22: `#VALUE!`, `0.0`; numbervalue-23: `#VALUE!`, `10000000000.0` |
| `H-numbervalue-separator` | an empty group separator is #VALUE!; LO takes it as none | numbervalue-5: `#VALUE!`, `5.0` |
| `H-numbervalue-value` | a number is written, then read, and a boolean is no text; LO returns both as they are | numbervalue-3: `25.0`, `2.5`; numbervalue-20: `#VALUE!`, `TRUE` |
| `H-switch-equal` | SWITCH compares with `=`; LO matches 1 with "1" and TRUE, and not an empty cell with 0 | switch-2: `6.0`, `5.0`; switch-3: `5.0`, `6.0`; switch-4: `6.0`, `5.0` |
| `H-switch-error` | an error value before the match is the result; LO goes on | switch-7: `#N/A`, `7.0` |
| `H-switch-near` | doubles compared exactly; LO takes 0.1+0.2 as 0.3 | switch-11: `6.0`, `5.0` |
| `H-unichar-control` | computed, and no file can hold it | unichar-2: `unwritable`, `"_x0001_"` |
| `H-unichar-invalid` | 65534 and 65535 are #N/A; LO writes them | unichar-8: `#N/A`, `"_xfffe_"`; unichar-9: `#N/A`, `"_xffff_"` |
| `H1-shape` | shapes not computed | xlookup-27: `refused.lookup_not_computed`, `#VALUE!`; xlookup-28: `refused.lookup_not_computed`, `#VALUE!`; xlookup-29: `refused.lookup_not_computed`, `20.0`; xmatch-3: `refused.lookup_not_computed`, `#VALUE!` |
| `H3-binary-equal` | the last of equal values; LO the first | xlookup-20: `4.0`, `2.0`; xlookup-21: `4.0`, `2.0` |
| `H3-unsorted` | a binary search over an unsorted line | xlookup-16: `refused.lookup_not_computed`, `3.0`; xlookup-18: `refused.lookup_not_computed`, `#N/A` |
| `H6-not-found` | a refused call in if_not_found refuses the formula | xlookup-37: `refused.date_text_not_read`, `30.0` |
| `L-pair-left-out` | a pair with a boolean is left out; LO counts the boolean | covariance-p-6: `0.0`, `-3.0`; covariance-s-4: `#DIV/0!`, `-6.0` |
| `L-pair-shape` | another shape pairs by place; LO #VALUE! | covariance-p-9: `-1.3333333333333337`, `#VALUE!`; covariance-s-6: `-2.0000000000000004`, `#VALUE!` |
| `L-weekend-default` | an empty cell is 0, so #NUM!; LO #VALUE! | networkdays-intl-15: `#NUM!`, `#VALUE!`; workday-intl-12: `#NUM!`, `#VALUE!` |
| `L-weekend-fraction` | 1.9 is 1; LO #VALUE! | networkdays-intl-12: `22.0`, `#VALUE!`; workday-intl-24: `38729.0`, `#VALUE!` |
| `L2-days-fraction` | whole days; LO subtracts the fractions | days-3: `7.0`, `6.2` |
| `L3-days-text` | DATEVALUE's reading; LO reads "5" as a number, and times | days-4: `refused.date_text_not_read`, `42.75`; days-7: `#VALUE!`, `2.0`; days-15: `refused.date_text_not_read`, `0.5` |
| `L4-boolean` | a boolean is #VALUE!; LO reads it as a number | isoweeknum-9: `#VALUE!`, `52.0`; networkdays-intl-17: `#VALUE!`, `22.0`; networkdays-intl-22: `#VALUE!`, `6.0`; workday-intl-14: `#VALUE!`, `40914.0`; workday-intl-21: `#VALUE!`, `40910.0` |
| `L5-weekend-number` | #NUM! for a number not listed; LO #VALUE! | networkdays-intl-9: `#NUM!`, `#VALUE!`; networkdays-intl-10: `#NUM!`, `#VALUE!`; networkdays-intl-11: `#NUM!`, `#VALUE!`; networkdays-intl-13: `#NUM!`, `#VALUE!`; workday-intl-13: `#NUM!`, `#VALUE!` |
| `M2-days-toward-0` | toward 0; LO rounds down | workday-intl-16: `40903.0`, `40900.0` |

## Appendix 2: the LibreOffice causes, each with its probe line (ruling P 1)

The probe is `m14p1-<p2 or p3>/note-probe`; its case, formula and LibreOffice value there.

| Tag | Cause | Case: emend-calc, LibreOffice; the probe line |
|---|---|---|
| `LO-boolean-cell` | LO counts a boolean cell as a number | minifs-2: `7.0`, `1.0`; p2 c178 `MINIFS(K1:K5,D1:D5,">0")`, `'1'`; stdev-s-5: `#DIV/0!`, `4.24264068711929`; p3 c5 `STDEV.S(K1:K5)`, `'4.24264068711929'` |
| `LO-boolean-text` | LO writes TRUE as 1 in a text | concat-1: `"t7TRUE"`, `"t71"`; p2 c55 `CONCAT(K1:K5)`, `'t71'`; concat-4: `"0.333333333333333TRUEz"`, `"0.3333333333333331z"`; p2 c58 `CONCAT(1/3,TRUE,,"z")`, `'0.3333333333333331z'`; textjoin-1: `"t,7,TRUE"`, `"t,7,1"`; p2 c64 `TEXTJOIN(",",TRUE,K1:K5)`, `'t,7,1'`; textjoin-2: `"t,7,,TRUE,"`, `"t,7,,1,"`; p2 c65 `TEXTJOIN(",",FALSE,K1:K5)`, `'t,7,,1,'`; unicode-5: `84.0`, `49.0`; p2 c170 `UNICODE(TRUE)`, `'49'` |
| `LO-date-range` | LO computes past the system's days | isoweeknum-6: `#NUM!`, `52.0`; p3 c148 `ISOWEEKNUM(-1)`, `'52'`; isoweeknum-8: `#NUM!`, `52.0`; p3 c150 `ISOWEEKNUM(2958466)`, `'52'`; days-5: `#NUM!`, `-4.0`; p3 c163 `DAYS(-1,3)`, `'-4'`; days-6: `#NUM!`, `2958463.0`; p3 c165 `DAYS(2958466,3)`, `'2958463'`; networkdays-intl-21: `#NUM!`, `2113190.0`; p3 c200 `NETWORKDAYS.INTL(1,2958466)`, `'2113190'`; workday-intl-18: `#NUM!`, `4294967285.0`; p3 c228 `WORKDAY.INTL(3,-10)`, `'4294967285'`; workday-intl-20: `#NUM!`, `2958470.0`; p3 c230 `WORKDAY.INTL(2958465,3)`, `'2958470'`; workday-intl-22: `#NUM!`, `40910.0`; p3 c233 `WORKDAY.INTL(DATE(2012,1,1),1,1,-5)`, `'40910'` |
| `LO-direct-argument` | LO refuses a numeric or logical text written as an argument | xor-3: `TRUE`, `#VALUE!`; p2 c46 `XOR("TRUE")`, `'#VALUE!'`; stdev-s-3: `2.0`, `#VALUE!`; p3 c3 `STDEV.S(TRUE,"3",5)`, `'#VALUE!'`; mode-sngl-6: `2.0`, `#VALUE!`; p3 c22 `MODE.SNGL("2",2)`, `'#VALUE!'` |
| `LO-empty-argument` | LO passes over an argument written empty | mode-sngl-4: `#VALUE!`, `1.0`; p3 c20 `MODE.SNGL(1,1,)`, `'1'` |
| `LO-empty-text-cell` | LO reads a cell holding the empty text as empty | xmatch-8: `3.0`, `#N/A`; p2 c266 `XMATCH("",Q1:Q5,2)`, `'#N/A'` |
| `LO-error-kind` | LO gives #VALUE! for the documented error | mode-sngl-2: `#N/A`, `#VALUE!`; p3 c18 `MODE.SNGL(D1:D5)`, `'#VALUE!'`; mode-sngl-5: `#N/A`, `#VALUE!`; p3 c21 `MODE.SNGL(J1:J5)`, `'#VALUE!'`; percentile-inc-2: `#NUM!`, `#VALUE!`; p3 c25 `PERCENTILE.INC(D1:D5,1.1)`, `'#VALUE!'`; percentile-inc-4: `#NUM!`, `#VALUE!`; p3 c27 `PERCENTILE.INC(J1:J5,0.5)`, `'#VALUE!'`; quartile-inc-5: `#NUM!`, `#VALUE!`; p3 c35 `QUARTILE.INC(D1:D5,5)`, `'#VALUE!'`; quartile-inc-6: `#NUM!`, `#VALUE!`; p3 c36 `QUARTILE.INC(J1:J5,1)`, `'#VALUE!'`; covariance-p-2: `#N/A`, `#VALUE!`; p3 c55 `COVARIANCE.P(D1:D5,O1:O4)`, `'#VALUE!'`; covariance-p-5: `#DIV/0!`, `#VALUE!`; p3 c58 `COVARIANCE.P(J1:J5,D1:D5)`, `'#VALUE!'`; covariance-s-2: `#DIV/0!`, `#VALUE!`; p3 c65 `COVARIANCE.S(3,4)`, `'#VALUE!'`; covariance-s-3: `#DIV/0!`, `#VALUE!`; p3 c66 `COVARIANCE.S(J1:J5,D1:D5)`, `'#VALUE!'`; covariance-s-5: `#N/A`, `#VALUE!`; p3 c68 `COVARIANCE.S(D1:D5,O1:O4)`, `'#VALUE!'`; networkdays-intl-20: `#NUM!`, `#VALUE!`; p3 c199 `NETWORKDAYS.INTL(-1,5)`, `'#VALUE!'`; workday-intl-1: `#NUM!`, `#VALUE!`; p3 c208 `WORKDAY.INTL(DATE(2012,1,1),30,0)`, `'#VALUE!'`; workday-intl-19: `#NUM!`, `#VALUE!`; p3 c229 `WORKDAY.INTL(-1,3)`, `'#VALUE!'` |
| `LO-error-order` | LO judges the other argument's error first | xor-8: `#VALUE!`, `#DIV/0!`; p2 c54 `XOR("a",1/0)`, `'#DIV/0!'`; percentile-inc-6: `#DIV/0!`, `#VALUE!`; p3 c29 `PERCENTILE.INC(L1:L3,2)`, `'#VALUE!'` |
| `LO-isformula-value` | LO gives FALSE for a value that is no reference | isformula-3: `#VALUE!`, `FALSE`; p2 c276 `ISFORMULA(5)`, `'0'` |
| `LO-long-text` | LO has no limit of 32767 | concat-7: `#VALUE!`, `32768.0`; p2 c61 `LEN(CONCAT(REPT("a",32767),"b"))`, `'32768'`; textjoin-11: `#VALUE!`, `32769.0`; p2 c85 `LEN(TEXTJOIN(",",TRUE,REPT("a",32767),"b"))`, `'32769'` |
| `LO-quart-negative` | LO refuses a quart between -1 and 0; it truncates to 0 here | quartile-inc-3: `1.0`, `#VALUE!`; p3 c33 `QUARTILE.INC(D1:D5,-0.5)`, `'#VALUE!'` |
| `LO-rank-value` | LO takes a written value as the list | rank-eq-6: `#VALUE!`, `1.0`; p3 c42 `RANK.EQ(5,5)`, `'1'`; rank-avg-8: `#VALUE!`, `1.0`; p3 c53 `RANK.AVG(5,5)`, `'1'` |
| `LO-separators` | LO fails with one argument, and with separators longer than one character | numbervalue-2: `1234.5`, `#VALUE!`; p2 c129 `NUMBERVALUE("1a234x5","xy","ab")`, `'#VALUE!'`; numbervalue-9: `0.035`, `#VALUE!`; p2 c95 `NUMBERVALUE("3.5%")`, `'#VALUE!'`; numbervalue-10: `1234.5`, `#VALUE!`; p2 c91 `NUMBERVALUE("1,234.5")`, `'#VALUE!'` |
| `LO-unichar` | LO writes 0 and surrogates | unichar-1: `#VALUE!`, `"_x0000_"`; p2 c141 `UNICHAR(0)`, `'_x0000_'`; unichar-6: `#N/A`, `""`; p2 c152 `UNICHAR(55296)`, `None`; unichar-7: `#N/A`, `"?"`; p2 c153 `UNICHAR(57343)`, `'?'` |
| `LO-xmatch-value` | LO refuses a written value as the lookup line | xmatch-4: `1.0`, `#VALUE!`; p2 c262 `XMATCH(3,3)`, `'#VALUE!'` |
