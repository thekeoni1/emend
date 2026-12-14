# Independent check 1: Milestone 11 part 6 P1 (the list)

Given: the spec `specs/0066-excel-check-and-release-0-3-0.md` (with
ruling A), `list.md`, `README.md`, `correction.diff`. Read as
primaries: `specs/0062` to `specs/0065`, `specs/0061` (one line),
`specs/0001` "Rules for every phase", the READMEs of the 23 records
`records/logs/m11p1-*` to `m11p5-*`, and the module documents and unit
tests under `crates/emend-calc/src/eval*`. Nothing was edited or run in
the repository beyond git, grep and reads.

Identity of the inputs: the ic copies of `list.md` and `README.md` are
byte-equal to `records/logs/m11p6-p1/`; the ic spec is byte-equal to the
working tree's `specs/0066` (which is modified, uncommitted, by
planning's ruling A); `correction.diff` equals `git diff` of
`records/logs/m11p3-p3/README.md`. HEAD is 17163a1.

## 1. Does the change do what the spec and ruling A say, and nothing else?

PARTLY. The structure, the ruling A changes, and the coverage of the
marks are right. One value is wrong and several fields are thin.

Ruling A items 2 to 5, against the draft (`diff list-draft.md list.md`,
the draft's sha256 10f108b2... and 1068 lines confirmed):

- A 2: R86 (from X1) and R87 (from X2) added. R86 has a case for each
  of the nine choices of the `eval.rs` document (lines 50 to 68). R87
  has cases for each choice of the `value.rs` document (lines 19 to
  45), with `=(0.1+0.2)=0.3` as the ruling requires. X3 has no item;
  Part E says so. Done.
- A 3: R9, R38's third case (`=ROW(5)`) and R68 each say "files Excel
  would not write, one case to a file; a repair prompt ... gates
  nothing". Done.
- A 4: R79 c, d, f, R82 and R83 each "in a file of its own", R79 with
  the opener's warning question left to P2. Done.
- A 5: R73's 29 February case left out, the other three cases kept.
  Done.
- Beyond the ruling, disclosed: R86's `=#FOO!` and `=1E999` were put in
  A 3's group by P1 (README "How it was made", last point; list line
  1086). Planning should confirm this; it is not in ruling A.
- The draft-to-ruled diff holds nothing else: the header, the counts
  line, and the X section rewritten as Part E.

Coverage of the marks (grep of "[C]", "part 6", "Excel check", "Excel
list", "unproven", "must confirm" over `specs/0062` to `0065` and all 23
m11p READMEs):

- m11p3-p2 rules 1 to 12 -> R1 to R12. m11p3-p3 rules 1 to 18 -> R13
  to R30. m11p3-p4 nine [C] items, planning's two, the tool's -> R31 to
  R42. m11p4-p1 choices 1 to 8 -> R43 to R50. m11p4-p2 text.rs 1 to 5,
  numeric.rs 1 to 3, the G 6 additions, 0064 J 3 -> R51 to R61. 0064
  L 3 -> R62. m11p5-p2 rules 3, 6, 8, 9, 10, 11, 15, 16, 19, 20, F 3/F
  a, F 5, F b, the table forms -> R63 to R76. m11p5-p3 [C] 3, 6, 13
  (six graph cases) -> R77 to R79. m11p5-p4a [C] 1, 3, 6, 13 -> R80 to
  R83. m11p5-p4b [C] 4 and limit 5 -> R84, R85. 0062 H 4 -> R86, R87
  (and the near-zero rule of H 4 is R85's matter; R85's "Marked" could
  also cite 0062 H 4).
- The other hits are the unproven functions (F1 to F28), the release
  texts (0064 P 2 -> T1 to T5; 0065 Z 3 -> T6 to T11; 0062 N 3 -> T12;
  0063 decision 2 -> T13; m11p1-p2 README line 80 -> T14; 0062 G 3, H 3
  -> T15) and limits (L1 to L30). The m11p*-close READMEs and the other
  record READMEs hold no such mark.
- I found no marked rule that has no item.
- Sub-clauses with no case of their own (no item is missing, but a
  clause is not shown by its case): m11p3-p2 rule 3 "an empty value
  given as a value is skipped" (R3); rule 10 "an array in memory gives
  its top left" (R10); rule 12's `_xlfn.` name and the `A1+Rate` order
  (R12 has only the untaken branch). Decision 2 asks one case per rule,
  which each item has; planning may want these clauses in the set.

The 28 unproven functions: F1 to F28 are exactly the 28 of `specs/0063`
ruling at line 248 to 254 and of `records/logs/m11p5-p3/README.md`
lines 233 to 236: NOT, TRUE, FALSE, ABS, MOD, ROUND, AVERAGE, MIN, MAX,
COUNTA, LARGE, RANK, SUMPRODUCT, COUNTIF, COUNTIFS, AVERAGEIF, ROWS,
OFFSET, EDATE, EOMONTH, NETWORKDAYS, DATEVALUE, LEFT, LEN, TRIM, UPPER,
PMT, SLOPE. Yes.

The fields the spec names (number; kind; where marked; the rule in one
sentence; a fictional case with cells, formula and value; script or
eye):

- Number, kind (by part heading), where marked, case and Excel line:
  present for every R item. For F items "kind", "where marked" and
  "Excel: script" are given once for all 28 (list lines 36 to 40), not
  per item; acceptable but not per item.
- The rule: 31 R items have no "Rule:" line and carry the rule in the
  heading alone (R43, R45 to R47, R49, R51 to R61, R65 to R69, R72 to
  R76, R79, R81 to R83, R85). For most the heading is a fair rule
  ("Date arguments truncated"); for R59 ("TEXT with an empty code"),
  R60 and R85 ("Sums and differences near 0") the heading names a topic,
  not the rule `emend-calc` implements.
- The value: not given for R59 (both P1 and ruling A 10 leave it to the
  generator), the first case of R60 (likewise), R42's SUBTOTAL cases,
  R77's C1 ("11 or refused order"), and R86's last two. Ruling A 10
  names only R59 and R60; R42, R77 and R86's two are deferred to the
  generator by P1 without a ruling. Planning should say whether A 10
  covers them.
- Placement: R86 and R87 sit after Part D under a "###" heading (list
  line 1063), so by the headings they read as part of Part D. A reader
  counting Part B's items by heading gets 85.

Fiction: every case uses invented cells, names (Sales, Rate, PrevCol,
Dbl, N1 to N17, Loop, Empty), and numbers. The only corpus references
are counts ("the 81 corpus cells", R70) and the fictional control 3 of
P4b (R84). No real-workbook content seen. Yes.

The correction (`correction.diff`): appended after the last line (187)
of `records/logs/m11p3-p3/README.md`, no line above changed. Its two
replacement sentences match the module documents: `eval/aggregate.rs`
lines 74 to 78 and `eval/criteria.rs` lines 56 to 58. It names ruling A
9 and the record. ASCII. Yes.

The README: says what ruling A 14 asks (the list as ruled, the counts
again, the correction, the check). Yes.

## 2. Do the logs contain every line the spec requires?

Not applicable: no logs exist for this phase, and the spec requires none
for P1. "The list (P1)" asks for a list and a stop; ruling A 14 names
the record as the list, a README and the independent check. P1 runs no
code.

One point for planning: `specs/0001` "Rules for every phase" says a
phase that changes no gate file "lists in `gate.log` the gate files it
checked against the diff", and that each phase's scan.log counts
control bytes. P1 has neither. Whether those rules bind a phase with no
run is planning's to say; ruling A 14 does not ask for them.

## 3. Does every number and quoted string appear in a primary?

PARTLY. Counts, hashes and most values check out. One [rule] value is
wrong; several [test:] citations name the wrong file; one line
reference is off.

Counts (grep of item heads `^F[0-9]+\. ` etc. in list.md): F 28, R 87
(R1 to R87, none missing or doubled), T 15, L 30, X 0. They match the
README's table and list line 10. R79 holds six cases (a to f). Yes.

Hashes and line counts:

- Draft sha256 10f108b238a84c7a47fe572049cef3980b775ceb2f1ff7e27a621afeffa1b9fa,
  1068 lines: equal to the draft file in the build directory. Yes.
- The doc commit 17163a1 names three sha256 in its message; each
  equals `git show 17163a1:<file> | sha256sum` (0066 7cfd1a4e...,
  0065 154115f2..., ROADMAP d4c23da9...). Yes.
- 23 records m11p1-* to m11p5-*, each with a README. Yes.

Line references:

- README: `eval.rs` lines 29 to 32 give the old range-operator form.
  Yes (line 29 to 32 read "two sheets, is `#VALUE!`. The formula's own
  sheet unnamed and the same sheet named are taken as two").
- List R11 (line 301): "eval.rs fn at line 608". The doc comment of
  `range` starts at line 607 and `fn range` is at line 612; line 608
  is inside the comment that states the refusal. Off by a few lines;
  say "lines 607 to 612".
- T14: `records/logs/m11p1-p2/README.md` line 80. Yes.
- F part: `records/logs/m11p5-p3/README.md` item 11, run.log lines
  2747 to 2800. Yes (README line 226). "specs/0065 ruling K 3" holds
  only "proven 24 of 52", not the list.
- R12's quote is in `eval.rs` lines 80 to 81. Yes.
- R54's "m11p4-p2 F 4 item 7": the 29% is at that README's line 187.
  Yes.

[test:] and [doc:] values sampled (51 checked; all values are right,
the file is wrong where noted):

1. F1 NOT(0) TRUE, NOT(-0.5) FALSE, NOT("true") FALSE:
   `eval/functions/tests.rs` 59, 60, 62. Cited as `tests.rs` (the
   list's legend makes that `eval/tests.rs`, which does not hold them).
2. F2 TRUE()+1 is 2: functions/tests.rs 54. Same misfile.
3. F3 FALSE(): functions/tests.rs 52. Same misfile.
4. F4 ABS("Jan 15, 2020") 43845: `eval/tests.rs` 484. Right file.
5. F5 MOD(-7,3) 2, MOD(7,-3) -2: functions/tests.rs 218, 219. Misfile.
6. F6 ROUND(2.5,0) 3, ROUND(-2.5,0) -3: functions/tests.rs 237, 238.
   Misfile.
7. F8 MIN(TRUE,2) 1: `eval/aggregate/tests.rs` 66. Cited `tests.rs`.
8. F9 MAX(-1,-3) -1: aggregate/tests.rs 65. Cited `tests.rs`.
9. F17 ROWS(B2:C3) 2: `eval/tests.rs` 992. Cited `lookup/tests.rs`,
   which does not hold it.
10. F18 OFFSET(A1,0,0) 10: lookup/tests.rs 237. Yes.
11. F19 EDATE(43845,1) 43876: dates/tests.rs 187. Yes.
12. F19 EDATE("2020-01-31",1) 43890: dates/tests.rs 127. Yes.
13. F20 EOMONTH(43845,1) 43890: dates/tests.rs 215. Yes.
14. F21 NETWORKDAYS(...) 22: dates/tests.rs 128 to 130. Yes.
15. F22 DATEVALUE("1 May 2020") equals DATE(2020,5,1): dates/tests.rs
    391; 43952 is right (43831 + 121).
16. F23 LEFT("abc",2) "ab": text/tests.rs 38. Yes.
17. F24 LEN("abc") 3, LEN(U+1F600 x) 3: text/tests.rs 56, 58. Yes.
18. F25 UPPER STRASSE: text/tests.rs 69. Yes.
19. F26 TRIM "a b" and tab "a": text/tests.rs 76, 79. Yes.
20. F27 PMT(0.1,3,100) -40.2114803625378: numeric/tests.rs 43. Yes.
21. R1 ROUND(2.675,2) 2.68, ROUND(1250,-2) 1300: m11p3-p2 README rule
    1 (line 84); also functions/tests.rs 242, 246. Yes.
22. R1 ROUND(0.1+0.2,15) 0.3: 0063 ruling G 1; functions/tests.rs 273.
    Yes.
23. R2 MOD(-1E-20,1) 1: m11p3-p2 rule 2; functions/tests.rs 232. Yes.
24. R4 NOT("true") FALSE: functions/tests.rs 62 (cited `tests.rs`).
25. R9 ABS(1,2) refused argument_count: eval/tests.rs 657. Yes.
26. R11 refused range_operator: eval.rs 607 to 616. Yes (line above).
27. R12 untaken branch never reached: eval.rs 80 to 81. Yes.
28. R14 AVERAGE(1,) 0.5: aggregate/tests.rs 73. Yes.
29. R14 AVERAGE(IFERROR(A4,0),4) 4: aggregate/tests.rs 76. Yes.
30. R43 DATE(2020,-0.5,1) 2019-12-01: m11p4-p1 README choice 1; the
    serial 43800 is also in dates/tests.rs 82. Yes.
31. R45 EOMONTH(DATE(1900,1,15),1) 60: m11p4-p1 line 163. Yes.
32. R46 EDATE(0,1) 31: m11p4-p1 line 165. Yes.
33. R47 NETWORKDAYS(TRUE,7) 5: dates/tests.rs 254 (and EDATE(43845,
    TRUE) 43876, marked [rule], is dates/tests.rs 208). Yes.
34. R48 the 22: dates/tests.rs 128 to 130. Yes.
35. R49 DATEVALUE("1900-02-29") 60: m11p4-p1 line 172. Yes.
36. R51 LEFT of U+1F600 x, 1, "": text/tests.rs 48. Yes.
37. R52 VALUE(TRUE) #VALUE!, VALUE(A7) 0: text/tests.rs 98, 99. Yes.
38. R54 TEXT(0.285,"0%") "29%": m11p4-p2 line 187; 0064 line 403 to
    407. Yes.
39. R54 TEXT(1/3,"General") "0.333333333": text/tests.rs 131. Yes.
40. R55 TEXT(61,"mm hh") "03 00": text/tests.rs 253. Yes.
41. R55 TEXT(0.5,"hh:mm:ss") "12:00:00": text/tests.rs 141. Yes.
42. R56 PMT(0.1,0,100) #NUM!: numeric/tests.rs 53. Yes.
43. R57 PMT(0.1,3,100,,2) -36.5558912386707: numeric/tests.rs 46. Yes.
44. R60 TEXT(2958465.9999999,"yyyy") refused: text/tests.rs 256. Yes.
45. R61 753.800609616158: numeric/tests.rs 64; 753.8006096161578:
    `specs/0065` line 1526. Yes.
46. R62 "15 Jan*" refused: m11p4-p3 README line 267; criteria/tests.rs
    243. Yes.
47. R67 #VALUE!: m11p5-p2 rule 10. Yes.
48. R68 #REF!: m11p5-p2 rule 11. Yes.
49. R75 refused date_text_not_read: m11p5-p2 "F b". Yes.
50. R76 ROWS(Sales[#All]) 4: `eval/table/tests.rs` 244. Cited
    `lookup/tests.rs` (list line 853), which does not hold it.
51. R86 the seven doc values: eval.rs lines 54 to 68. Yes.

Summary of the citation faults: F1, F2, F3, F5, F6 and R4 cite
`tests.rs` for `functions/tests.rs`; F8 and F9 cite `tests.rs` for
`aggregate/tests.rs`; F17 cites `lookup/tests.rs` for `tests.rs`; R76
cites `lookup/tests.rs` for `table/tests.rs`. The values are right.

[rule] values spot-checked (about 60; one wrong):

- WRONG: R19, second case (list line 382). `=COUNTIF(A1:A2,"1,000")` is
  given as 0. By `specs/0064` ruling L 3 and the criteria module
  document (`eval/criteria.rs` lines 34 to 43), a criterion text that
  reads as no number goes to the date reader, and `may_be_a_date`
  (`eval/dates.rs` lines 405 to 428) holds "two or more runs of
  digits", so "1,000" is refused as `date_text_not_read` at COUNTIF.
  `value.rs` lines 37 to 39 names `1,000` as such a text, and
  criteria/tests.rs 237 to 238 refuse "1/2/2020" by the same test.
  R19's "Rule:" line (list lines 377 to 380) also omits the date step;
  it repeats m11p3-p3 rule 7 as it stood before L 3. R19 should give
  "refused date_text_not_read" for that case, and its rule should name
  the date reader; R40's and A 8's list of refusals may then want R19.
- Checked and right: R1 ROUND(5,-2) 0; R3 TRUE, FALSE, #VALUE!, #N/A;
  R5; R6 "b", "b", #VALUE!, 0; R7 0, "x"; R8; R10 7, #VALUE!, #VALUE!;
  R13 #DIV/0!; R15 3, 7, #N/A (test takes 2.1 as the 3rd); R16 3,
  #VALUE!, #N/A; R17 #VALUE!, 4, 0, #DIV/0!, #VALUE!, 1 (the variance
  of 100000001 to 100000003 is 1); R18 3, 0, #VALUE!; R20 3; R21 1;
  R22 1; R23 1, 1; R24 2; R25 1, 2; R26 1; R27 1, 1; R29 1048573
  (1048576 less 3, as criteria.rs line 73 states it); R30 1, 2; R31
  20, 20; R33 2, 1; R34 2, #N/A, #N/A; R35 7, #VALUE!, 7; R36 0, 2;
  R37 #REF!, 50, #VALUE!; R38 2, 2; R39 1; R40 -6; R41 "m", "m",
  #VALUE!; R42 B2 12; R43 43800; R44 42369 (43831 less 1462), #NUM!;
  R50 refused, #VALUE!, refused ("1/2/2020" by two runs); R53 "abc"
  (as test line 156), refused (test 160); R55 TEXT(59,...) refused
  (text.rs lines 243 to 245: a date field before 1 March 1900); R58
  #N/A; R62 1; R70 7; R71 10, 20; R72 4; R73 each refused (30 Feb is
  past February's longest, 29; "Jan 2020" is a month name with a
  year); R79 a to f; R80 C1 12, D1 7, B1 stale; R81 0; R83 10; R85
  5.551115123125783E-17; R87 the thirteen values; F7 3.5; F10 2; F11
  3, #NUM!; F12 3, 1; F13 23; F14 1; F15 1; F16 30, #DIV/0!; F28 0.5.
- Readings P1 marks as its own and I cannot confirm from a primary:
  R32's 2 (depends on where the binary search's midpoints fall); R35's
  #REF! for area 2 (marked "P1's reading"); R63's depth count for N2
  and N1 (marked "the depth by m11p5-p2"); R77's C1. Each is left to
  the generator by ruling A 10.

Other numbers in Parts C and D checked: T1 52528 (`m11p4-p2` README
line 149); T6 11320 (`m11p5-p4b` README line 274); T11 39, 32, 1157, 1,
5, 172, 32, 1181, 0 (`specs/0065` lines 1669 to 1673); L14 2, L15 222,
L16 30 (`specs/0065` lines 714, 753, 771); L29 depth 64 (`specs/0061`
ruling C 3, line 265), 16 and 4096 (`specs/0065` line 393), 1 << 22
(m11p5-p3 rule 2), MAX_FILLED 1048576 (`specs/0065` line 1105, ruling
P 2); L2 91 and 4, L3 40 (`specs/0063` ruling N). All found.

## Points for planning, in short

1. R19's second value is wrong ("1,000" is refused as
   `date_text_not_read`, not 0) and its rule omits the date step of
   0064 L 3.
2. Ten [test:] citations name the wrong file (F1, F2, F3, F5, F6, F8,
   F9, F17, R4, R76; values right).
3. R11's "line 608" should read lines 607 to 612.
4. R86's two files put in A 3's group by P1, and the values of R42,
   R77 and R86's two left to the generator, are outside ruling A's
   text; R59 and R60 alone are named in A 10.
5. 31 R items carry their rule in the heading alone; for R59, R60 and
   R85 the heading is a topic, not a rule.
6. R86 and R87 sit under Part D by the headings.
7. Whether `specs/0001`'s gate.log and scan.log rules apply to a phase
   that runs nothing.
