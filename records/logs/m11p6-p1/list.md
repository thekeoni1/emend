# Milestone 11 part 6 P1: the list for the Excel check

The list as planning ruled it (specs/0066, "The list (P1)" and
planning's ruling A). Drafted at HEAD 17163a1 (the part's doc commit;
draft sha256 10f108b2), then changed by ruling A items 2 to 5: R86
and R87 added (A 2), the group "files Excel would not write" (A 3),
the cases in a file of their own (A 4), R73's 29 February case left
out (A 5). No code was run for it.

Counts as ruled: F 28; R 87 (R79 holds six cases); T 15; L 30.
Ruling A's other items (1, 6 to 13) bind P2 and P4 and do not change
the list's text; specs/0066 holds them.

Sources read: the rulings of specs/0062 to specs/0065; the READMEs of
records/logs/m11p1-* to m11p5-* (23 records); for the values, the
module documents and unit tests of crates/emend-calc/src/eval.

Every case is fictional. Cells are named on a sheet Sheet1 unless
another sheet is named. "Value" is what emend-calc gives, with its
basis in brackets:

- [test: file] a unit test asserts this value (file under
  crates/emend-calc/src/eval/);
- [doc: where] a module document or a record README states it;
- [rule] P1 worked it from the rule as written and did not run it.
  The P2 generator's own run gives the value that goes in the set.

"Excel" says whether the opener can show it by a script (a value read
from a cell) or only by eye (a prompt, a warning, a refusal to open).
A case where emend-calc refuses (no value) is marked "refused <class>";
there the check can only record what Excel gives.

Kinds: F = an unproven function; R = a marked rule; T = an item the
release texts owe; L = a limit a document must state.

## Part A: the 28 unproven functions

Source for all 28: specs/0063 decision 2 and ruling (P1 verification,
the 18 of the first set and 10 of part 4); specs/0064 "The second
set"; final list specs/0065 ruling K 3 and records/logs/m11p5-p3
README item 11 (run.log lines 2747 to 2800). Each is "Kind: unproven
function". Excel: script, for all 28.

F1. NOT
  Rule: the logical inverse of one value read as a logical (a number
  is FALSE when 0; a text only when it is TRUE or FALSE).
  Case: =NOT(0); =NOT(-0.5); =NOT("true").
  Value: TRUE; FALSE; FALSE [test: functions/tests.rs].

F2. TRUE
  Rule: TRUE() is the logical TRUE; in arithmetic it is 1.
  Case: =TRUE()+1.
  Value: 2 [test: functions/tests.rs].

F3. FALSE
  Rule: FALSE() is the logical FALSE.
  Case: =FALSE().
  Value: FALSE [test: functions/tests.rs].

F4. ABS
  Rule: the magnitude of one number; a text is read as a number first,
  then as a date.
  Case: =ABS(-2.5); =ABS("Jan 15, 2020").
  Value: 2.5 [rule]; 43845 [test: tests.rs].

F5. MOD
  Rule: the remainder with the divisor's sign.
  Case: =MOD(-7,3); =MOD(7,-3).
  Value: 2; -2 [test: functions/tests.rs].

F6. ROUND
  Rule: rounds half away from 0 at the digits given, after rounding to
  15 significant digits.
  Case: =ROUND(2.5,0); =ROUND(-2.5,0).
  Value: 3; -3 [test: functions/tests.rs].

F7. AVERAGE
  Rule: the mean of the numbers read; an area skips texts, booleans
  and empty cells.
  Case: C1:C4 = 1, 3, 5, 5. =AVERAGE(C1:C4).
  Value: 3.5 [rule; the test gives 3.5 over its own C1:C4].

F8. MIN
  Rule: the least number; a boolean written as an argument is read.
  Case: =MIN(TRUE,2).
  Value: 1 [test: aggregate/tests.rs].

F9. MAX
  Rule: the greatest number.
  Case: =MAX(-1,-3).
  Value: -1 [test: aggregate/tests.rs].

F10. COUNTA
  Rule: counts the values that are not empty.
  Case: A1 = 1, A2 = "x", A3 empty. =COUNTA(A1:A3).
  Value: 2 [rule].

F11. LARGE
  Rule: the k-th largest number; k below 1 is #NUM!.
  Case: C1:C4 = 1, 3, 5, 5. =LARGE(C1:C4,3); =LARGE(C1:C4,0).
  Value: 3; #NUM! [rule; the tests give the same over their C1:C4].

F12. RANK
  Rule: the rank of a number in a list, descending unless the order is
  not 0.
  Case: C1:C4 = 1, 3, 5, 5. =RANK(3,C1:C4); =RANK(1,C1:C4,1).
  Value: 3; 1 [rule; the tests give the same].

F13. SUMPRODUCT
  Rule: the sum of the products, place by place.
  Case: D1:D2 = 2, 3; E1:E2 = 4, 5. =SUMPRODUCT(D1:D2,E1:E2).
  Value: 23 [rule].

F14. COUNTIF
  Rule: counts the cells a criterion matches.
  Case: A1:A4 = 2, 5, "a", empty. =COUNTIF(A1:A4,">2").
  Value: 1 [rule].

F15. COUNTIFS
  Rule: counts the places every criterion matches.
  Case: A1:A3 = 1, 2, 2; B1:B3 = 10, 20, 40.
  =COUNTIFS(A1:A3,2,B1:B3,"<30").
  Value: 1 [rule].

F16. AVERAGEIF
  Rule: the mean of the average area where the criterion matches; none
  is #DIV/0!.
  Case: as F15. =AVERAGEIF(A1:A3,2,B1:B3); =AVERAGEIF(A1:A3,"zz",B1:B3).
  Value: 30; #DIV/0! [rule].

F17. ROWS
  Rule: the count of rows of an area.
  Case: =ROWS(B2:C3).
  Value: 2 [test: tests.rs].

F18. OFFSET
  Rule: a reference moved and resized; leaving the sheet is #REF!.
  Case: A1 = 10. =OFFSET(A1,0,0).
  Value: 10 [test: lookup/tests.rs].

F19. EDATE
  Rule: the serial the given months away, the day kept or the month's
  last.
  Case: =EDATE(43845,1); =EDATE("2020-01-31",1).
  Value: 43876; 43890 [test: dates/tests.rs].

F20. EOMONTH
  Rule: the serial of the last day of the month the given months away.
  Case: =EOMONTH(43845,1).
  Value: 43890 [test: dates/tests.rs].

F21. NETWORKDAYS
  Rule: the weekdays from start to end, both counted, less holidays.
  Case: =NETWORKDAYS("2020-01-01","2020-01-31","2020-01-01").
  Value: 22 [test: dates/tests.rs].

F22. DATEVALUE
  Rule: the serial of a date text in a form read everywhere alike.
  Case: =DATEVALUE("1 May 2020").
  Value: 43952 [test: dates/tests.rs asserts it equals DATE(2020,5,1)].

F23. LEFT
  Rule: the first characters of a text, counted in UTF-16 code units.
  Case: =LEFT("abc",2).
  Value: "ab" [test: text/tests.rs].

F24. LEN
  Rule: the length of a text in UTF-16 code units.
  Case: =LEN("abc"); LEN of a text of U+1F600 then "x".
  Value: 3; 3 [test: text/tests.rs].

F25. UPPER
  Rule: Unicode upper case (full mapping).
  Case: UPPER of "stra", U+00DF, "e".
  Value: "STRASSE" [test: text/tests.rs].

F26. TRIM
  Rule: removes U+0020 at the ends and joins runs of it; no other
  character is trimmed.
  Case: =TRIM("  a   b  "); TRIM of a tab, "a", a space.
  Value: "a b"; a tab then "a" [test: text/tests.rs].

F27. PMT
  Rule: the payment per period of a loan.
  Case: =PMT(0.1,3,100).
  Value: -40.2114803625378 to 15 digits [test: numeric/tests.rs].

F28. SLOPE
  Rule: the slope of the least-squares line of ys over xs.
  Case: A1:A3 = 1, 2, 3; B1:B3 = 2, 4, 6. =SLOPE(A1:A3,B1:B3).
  Value: 0.5 [rule; the test gives 0.5 over its own cells].

## Part B: the marked rules

### From specs/0063 P2 (records/logs/m11p3-p2 README, "For part 6's
### Excel check", ruling E 3: the twelve points)

R1. ROUND's choices
  Marked: 0063 E 3; m11p3-p2 README rule 1; corrected by 0063 G 1.
  Rule: digits truncated; the number rounded to 15 significant digits
  first, then half away from 0; negative digits round to tens; at 15
  significant digits or more the 15-digit decimal (G 1); fewer digits
  than the first gives 0; past the largest double #NUM!.
  Case: =ROUND(2.675,2); =ROUND(1250,-2); =ROUND(0.1+0.2,15);
  =ROUND(5,-2).
  Value: 2.68 [doc: m11p3-p2]; 1300 [doc: m11p3-p2]; 0.3 [doc: 0063
  G 1, test]; 0 [rule].
  Excel: script.

R2. MOD's choices
  Marked: 0063 E 3; m11p3-p2 rule 2.
  Rule: the exact remainder plus the divisor when the signs differ; no
  limit on the quotient; a divisor of 0 is #DIV/0!.
  Case: =MOD(-1E-20,1); =MOD(5,0).
  Value: 1 [doc: m11p3-p2]; #DIV/0! [rule].
  Excel: script.

R3. AND's choices
  Marked: 0063 E 3; m11p3-p2 rule 3.
  Rule: an area skips texts and empty cells; a written text is read as
  a logical or is #VALUE!; a missing argument is FALSE; the first error
  is the result even after a FALSE; no logical read is #VALUE!.
  Case: A1 = "x", A2 = TRUE. =AND(A1:A2); =AND(TRUE,); =AND(A1);
  =AND(FALSE,NA()).
  Value: TRUE; FALSE; #VALUE!; #N/A [rule].
  Excel: script.

R4. A text read as a logical
  Marked: 0063 E 3; m11p3-p2 rule 4.
  Rule: only TRUE or FALSE, in any case; "1" and "yes" are #VALUE!.
  Case: =NOT("true"); =NOT("1").
  Value: FALSE [test: functions/tests.rs]; #VALUE! [rule].
  Excel: script.

R5. IF's choices
  Marked: 0063 E 3; m11p3-p2 rule 5.
  Rule: 2 or 3 arguments; with 2 and a false condition FALSE; a branch
  written empty is 0; a missing condition is FALSE; the branch taken
  is the result as it is.
  Case: =IF(FALSE,1); =IF(TRUE,).
  Value: FALSE; 0 [rule].
  Excel: script.

R6. CHOOSE's choices
  Marked: 0063 E 3; m11p3-p2 rule 6.
  Rule: the index read as arithmetic reads it, truncated; outside 1 to
  the count #VALUE!; a value written empty is 0.
  Case: =CHOOSE("2","a","b"); =CHOOSE(2.9,"a","b"); =CHOOSE(3,"a","b");
  =CHOOSE(1,,"b").
  Value: "b"; "b"; #VALUE!; 0 [rule].
  Excel: script.

R7. IFERROR's choices
  Marked: 0063 E 3; m11p3-p2 rule 7 (and 0063 G 5).
  Rule: the first argument is one value; an empty cell gives an empty
  value (0 as the formula's value, the empty text in &); a missing
  argument is 0.
  Case: A1 empty. =IFERROR(A1,1); ="x"&IFERROR(A1,1).
  Value: 0; "x" [rule].
  Excel: script.

R8. ISNUMBER of an area
  Marked: 0063 E 3; m11p3-p2 rule 8.
  Rule: implicit intersection; #VALUE! there is FALSE.
  Case: A1:A3 = "a", 5, "b". In B2 and in B5: =ISNUMBER(A1:A3).
  Value: B2 TRUE; B5 FALSE [rule].
  Excel: script.

R9. An argument count outside the limits
  Marked: 0063 E 3; m11p3-p2 rule 9.
  Rule: refused (argument_count), not an error value.
  Case: a file whose cell holds =ABS(1,2).
  Value: refused argument_count [test: tests.rs].
  Excel: eye. Excel does not let such a formula be entered; what it
  does with a file that holds one (open, repair, #NAME?) is seen only
  on open. Group: files Excel would not write, one case to a file; a
  repair prompt is recorded and gates nothing (ruling A 3).

R10. Implicit intersection
  Marked: 0063 E 3; m11p3-p2 rule 10.
  Rule: one column takes the own row, one row the own column, else
  #VALUE!; an area of rows and columns is #VALUE!; the own row and
  column are taken whatever sheet the area is on.
  Case: A1:A3 = 1, 7, 3. In B2: =A1:A3. In B5: =A1:A3. In D1: =A1:B2.
  Value: 7; #VALUE!; #VALUE! [rule].
  Excel: script. Note: Excel 365 reads a formula written without @ as
  a dynamic array; the generator must write the cell so that Excel
  applies implicit intersection (as a file from an older Excel holds
  it). Planning to rule how.

R11. The range operator
  Marked: 0063 E 3; m11p3-p2 rule 11; changed by 0065 H 1 (see the
  stop report: the two marks disagree).
  Rule (as the code is at HEAD): two areas on the same sheet give the
  smallest area holding both; an operand not a reference is #VALUE!;
  an error operand is the result, the left first; two named sheets
  that differ give #VALUE!; the own sheet unnamed against a named
  sheet is refused as range_operator (0065 H 1).
  Case: =SUM(A1:B2:C3) with A1:C3 all 1; =SUM(A1:Sheet2!B2) on Sheet1;
  =SUM(Sheet1!A1:Sheet2!B2).
  Value: 9 [rule]; refused range_operator [doc: eval.rs, the doc
  comment at lines 607 to 611 of fn range]; #VALUE! [rule].
  Excel: script.

R12. Calls
  Marked: 0063 E 3; m11p3-p2 rule 12.
  Rule: a qualified name call is refused (function); names compared in
  ASCII upper case, an _xlfn. name is outside the set; a refused cell
  is found when its value is used; a branch not taken is never
  reached.
  Case: =IF(TRUE,1,NOSUCHFN(1)).
  Value: 1 [doc: eval.rs "What an untaken branch ... holds is never
  reached"].
  Excel: script.

### From specs/0063 P3 (records/logs/m11p3-p3 README, rules 1 to 18;
### rulings I 2, I 4, I 5, J 3)

R13. The first error in reading order
  Marked: m11p3-p3 rule 1.
  Rule: arguments left to right, each area row by row; reading stops
  at the first error.
  Case: A1 =1/0, B1 =NA(). =SUM(A1:B1).
  Value: #DIV/0! [rule].
  Excel: script.

R14. Missing arguments and empty values
  Marked: m11p3-p3 rule 2 (narrowed by 0063 K 1, see the stop report).
  Rule: a missing argument is 0 to SUM, AVERAGE, MIN and MAX; COUNTA
  counts it; an empty value given by a function is skipped by SUM,
  AVERAGE, MIN, MAX and COUNTA (and is #VALUE! to SUBTOTAL, K 1).
  Case: A4 empty. =AVERAGE(1,); =COUNTA(1,); =AVERAGE(IFERROR(A4,0),4).
  Value: 0.5 [test: aggregate/tests.rs]; 2 [rule]; 4 [test].
  Excel: script.

R15. LARGE's choices
  Marked: m11p3-p3 rule 3.
  Rule: k rounded up; a value written as the array is a list of one;
  an error in the array before an error in k.
  Case: C1:C4 = 1, 3, 5, 5. =LARGE(C1:C4,2.1); =LARGE(7,1);
  =LARGE(NA(),1/0).
  Value: 3; 7; #N/A [rule; the test takes 2.1 as the 3rd].
  Excel: script.

R16. RANK's choices
  Marked: m11p3-p3 rule 4.
  Rule: the number coerced as arithmetic; a ref not an area #VALUE!;
  an error in ref is the result; numbers compared exactly.
  Case: C1:C4 = 1, 3, 5, 5; G1 = 0.3. =RANK("3",C1:C4); =RANK(3,5);
  =RANK(0.1+0.2,G1).
  Value: 3; #VALUE!; #N/A [rule].
  Excel: script.

R17. SUBTOTAL's choices
  Marked: m11p3-p3 rule 5.
  Rule: the function number coerced and truncated; outside 1 to 11 and
  101 to 111 #VALUE!; a non-area argument #VALUE!; PRODUCT of no
  number 0; STDEV and VAR of under 2 numbers #DIV/0!; the variance by
  one pass (Welford).
  Case: C1:C4 = 1, 3, 5, 5; E1:E2 empty. =SUBTOTAL(12,C1:C4);
  =SUBTOTAL(2.9,C1:C4); =SUBTOTAL(6,E1:E2); =SUBTOTAL(7,C1);
  =SUBTOTAL(9,5); H1:H3 = 100000001, 100000002, 100000003,
  =SUBTOTAL(10,H1:H3).
  Value: #VALUE!; 4; 0; #DIV/0!; #VALUE!; 1 [rule].
  Excel: script.

R18. SUMPRODUCT's choices
  Marked: m11p3-p3 rule 6.
  Rule: a written value is an array of one; written texts and booleans
  are 0; a missing argument #VALUE!; the first error by position.
  Case: D1:D2 = 2, 3. =SUMPRODUCT(3); =SUMPRODUCT("a");
  =SUMPRODUCT(D1:D2,).
  Value: 3; 0; #VALUE! [rule].
  Excel: script.

R19. A criterion's text after the operator
  Marked: m11p3-p3 rule 7.
  Rule: read as a number (no dates, no thousands separators), then
  TRUE or FALSE, then an error value, else a text; a text that reads
  as no number is first asked of the date reader (0064 L 3, R62), so
  a text Excel may read as a date is refused.
  Case: A1 = TRUE, A2 = 1000. =COUNTIF(A1:A2,"TRUE");
  =COUNTIF(A1:A2,"1,000").
  Value: 1 [rule]; refused date_text_not_read (two runs of digits,
  dates.rs may_be_a_date) [rule; corrected after the independent
  check].
  Excel: script.

R20. <> and empty cells
  Marked: m11p3-p3 rule 8.
  Rule: <> matches every cell its = does not, empty cells included.
  Case: A1 = 5, A2:A4 empty. =COUNTIF(A1:A4,"<>5").
  Value: 3 [rule].
  Excel: script.

R21. Ordering criteria of a text or boolean
  Marked: m11p3-p3 rule 9.
  Rule: <, <=, >, >= with a text or boolean match only cells of that
  kind; texts case ignored, no wildcards; FALSE before TRUE.
  Case: A1:A3 = "c", 5, "a". =COUNTIF(A1:A3,">B").
  Value: 1 [rule].
  Excel: script.

R22. A text that reads as a number, against a text criterion
  Marked: m11p3-p3 rule 10.
  Rule: it stays a text.
  Case: A1 = the text "5", A2 = the number 5. =COUNTIF(A1:A2,"5*").
  Value: 1 [rule].
  Excel: script.

R23. Error criteria and error cells
  Marked: m11p3-p3 rule 11 (with 0063 K 1: <> excepted).
  Rule: an error criterion matches that error; an error cell is
  matched by no other criterion but a <> one.
  Case: A1 =NA(), A2 = 1. =COUNTIF(A1:A2,"#N/A"); =COUNTIF(A1:A2,"<>1").
  Value: 1; 1 [rule].
  Excel: script.

R24. The empty criterion
  Marked: m11p3-p3 rule 12.
  Rule: "" matches an empty cell and a cell holding the empty text.
  Case: A1 empty, A2 ="", A3 = 1. =COUNTIF(A1:A3,"").
  Value: 2 [rule].
  Excel: script.

R25. = and <> alone
  Marked: m11p3-p3 rule 13.
  Rule: = alone matches empty cells only; <> alone counts the empty
  text as not empty.
  Case: as R24. =COUNTIF(A1:A3,"="); =COUNTIF(A1:A3,"<>").
  Value: 1; 2 [rule].
  Excel: script.

R26. The criterion *
  Marked: m11p3-p3 rule 14.
  Rule: * matches every text, the empty text included.
  Case: as R24. =COUNTIF(A1:A3,"*").
  Value: 1 [rule].
  Excel: script.

R27. A criterion that is an area, a missing criterion
  Marked: m11p3-p3 rule 15.
  Rule: implicit intersection; a missing criterion is 0.
  Case: A1:A3 = 1, 2, 0; B1:B3 = 9, 2, 9. In C2: =COUNTIF(A1:A3,B1:B3);
  =COUNTIF(A1:A3,).
  Value: 1; 1 [rule].
  Excel: script.

R28. Non-area arguments and the sum area
  Marked: m11p3-p3 rule 16.
  Rule: a criteria or sum argument not an area is #VALUE!; a SUMIF sum
  area that would leave the sheet #VALUE!; the first error in a summed
  cell is the result.
  Case: =SUMIF(5,">0"); A1:A2 = 1, 2: =SUMIF(A1:A2,">0",B1048576).
  Value: #VALUE!; #VALUE! [rule].
  Excel: script.

R29. Cells past those in use
  Marked: m11p3-p3 rule 17 (in a code comment, not the module
  document; m11p3-p3 README says so).
  Rule: they are empty and counted when every criterion matches empty.
  Case: a sheet whose cells in use are A1:A3, each holding 1.
  =COUNTIF(A:A,"=") in C1.
  Value: 1048573 [rule].
  Excel: script.

R30. A number criterion against a text cell (planning's)
  Marked: 0063 I 2; m11p3-p3 rule 18.
  Rule: = and <> count a text that reads as the number; <, <=, >, >=
  count number cells only.
  Case: A1 = the text "5", A2 = 5. =COUNTIF(A1:A2,">0");
  =COUNTIF(A1:A2,"=5").
  Value: 1; 2 [rule].
  Excel: script.

### From specs/0063 P4 (records/logs/m11p3-p4 README, "The rules of
### this phase, for part 6's Excel check", ruling R 2)

R31. Picking numbers truncated
  Marked: m11p3-p4 [C].
  Rule: numbers that pick a row, column, area, height or width are
  truncated toward 0; a missing one is 0.
  Case: A1:A3 = 10, 20, 30. =INDEX(A1:A3,2.9); =OFFSET(A1,1.9,0).
  Value: 20; 20 [rule].
  Excel: script.

R32. The approximate search
  Marked: m11p3-p4 [C].
  Rule: a binary search over the positions in use, stepping down past
  values of another kind.
  Case: A1:A4 = 1, 2, "x", 4. =MATCH(3,A1:A4).
  Value: 2 [rule].
  Excel: script.

R33. Exact match by kind
  Marked: m11p3-p4 [C].
  Rule: between values of the same kind alone; error and empty cells
  match nothing.
  Case: A1 = 1, A2 = the text "1". =MATCH("1",A1:A2,0); =MATCH(1,A1:A2,0).
  Value: 2; 1 [rule].
  Excel: script.

R34. MATCH's type and edges
  Marked: m11p3-p4 [C].
  Rule: the type is not truncated (0.5 is 1); an empty value sought is
  #N/A; an array of more than one row and column is #N/A.
  Case: A1:A3 = 10, 20, 30; A9 empty. =MATCH(25,A1:A3,0.5);
  =MATCH(A9,A1:A3,0); =MATCH(1,A1:B3,0).
  Value: 2; #N/A; #N/A [rule].
  Excel: script.

R35. INDEX's choices
  Marked: m11p3-p4 [C].
  Rule: a 2-D reference with no column gives a whole row; a negative
  row or column #VALUE!; area 1 alone; a value is an array of one.
  Case: A1:B2 = 1, 2 / 3, 4. =SUM(INDEX(A1:B2,2)); =INDEX(A1:B2,-1,1);
  =INDEX(A1:B2,1,1,2); =INDEX(7,1).
  Value: 7; #VALUE!; #REF! [rule; the area number other than 1 is
  P1's reading]; 7 [rule].
  Excel: script.

R36. VLOOKUP's choices
  Marked: m11p3-p4 [C].
  Rule: an empty cell found gives 0; a missing fourth argument is
  FALSE.
  Case: A1 = "k", B1 empty, A2 = "m", B2 = 2. =VLOOKUP("k",A1:B2,2,FALSE);
  =VLOOKUP("m",A1:B2,2,).
  Value: 0; 2 [rule].
  Excel: script.

R37. OFFSET's choices
  Marked: m11p3-p4 [C].
  Rule: a height or width of 0 is #REF!; a negative one counts up or
  left; an array of values is #VALUE!.
  Case: A1:A3 = 10, 20, 30. =OFFSET(A1,0,0,0); =SUM(OFFSET(A3,0,0,-2));
  =OFFSET(5,0,0).
  Value: #REF! [rule]; 50 [rule]; #VALUE! [rule].
  Excel: script.

R38. ROW and COLUMN of an area or a value
  Marked: m11p3-p4 [C].
  Rule: an area gives its top row or left column; a value #VALUE!; no
  argument and no own cell is refused (area).
  Case: =ROW(B2:C5); =COLUMN(B2:C5); =ROW(5) (written to the file).
  Value: 2; 2; #VALUE! [rule].
  Excel: script for the first two. =ROW(5) is in the group of files
  Excel would not write, a file of its own, read by eye; a repair
  prompt is recorded and gates nothing (ruling A 3).

R39. ROWS of a value
  Marked: m11p3-p4 [C].
  Rule: ROWS of a value is 1.
  Case: =ROWS(5).
  Value: 1 [rule].
  Excel: script.

R40. Arguments Excel reads as arrays (planning's)
  Marked: 0063 I 1, K 2; m11p3-p4; amended by 0065 E 1, E 3, H 2.
  Rule: in SUMPRODUCT's arguments, the first of LARGE, INDEX and ROWS,
  the second of MATCH and VLOOKUP, both of SLOPE, an argument that
  would need array arithmetic is refused as array_argument; a
  reference, a name whose text is admitted, a call of INDEX or OFFSET
  whose first argument is a reference, and a text with no reference
  pass.
  Case: A1:A3 = 1, -2, 3; B1:B3 = 4, 5, 6.
  =SUMPRODUCT((A1:A3>0)*B1:B3); =SUMPRODUCT(-1,2*3).
  Value: refused array_argument; -6 [rule].
  Excel: script (Excel's value of the first is recorded; emend-calc
  gives none).

R41. A merged range gives its top-left cell (planning's)
  Marked: 0063 O 2; m11p3-p4.
  Rule: an area that is exactly a merged range gives its top-left cell
  where one value is needed, the own cell inside, outside or unknown;
  one row or column more or less is not the range.
  Case: Sheet2!A1:B2 merged, A1 = "m". On Sheet1, in D5 (outside) and
  in C2 (own row inside): =Sheet2!A1:B2. In D6: =Sheet2!A1:B3.
  Value: "m"; "m"; #VALUE! [rule].
  Excel: script. The implementing session's suggestion (m11p3-p4): ask
  it with the own cell inside.

R42. The tool's readings ([C] and planning's)
  Marked: m11p3-p4 last item; 0063 O 1; 0065 choice 6 and P4a rule 8.
  Rule: a shared member takes its master's text moved by its offset; a
  sheet's cells in use are the last row and column its part writes; a
  member holds a SUBTOTAL when its master does; a hidden row is "by a
  filter" only when the first autoFilter holds a filterColumn and the
  row is inside its rows below the first.
  Case: B1 =A1*2 shared over B1:B3; A1:A3 = 1, 5, 7; edit A2 to 6 and
  recalculate. SUBTOTAL(9,C1:C4) and SUBTOTAL(109,C1:C4) with C3
  hidden by a filter that holds a criterion, and again with C3 hidden
  by hand.
  Value: B2 written 12 [rule]; the SUBTOTAL values follow the rule
  [rule, values from the generator].
  Excel: script.

### From specs/0064 P1 (records/logs/m11p4-p1 README, choices 1 to 8;
### ruling C 5, D 4)

R43. Date arguments truncated
  Marked: 0064 C 5; m11p4-p1 choice 1.
  Case: =DATE(2020,-0.5,1).
  Value: 43800 (2019-12-01) [doc: m11p4-p1 gives the date; the serial
  is P1's].
  Excel: script.

R44. The 1904 system
  Marked: m11p4-p1 choice 2.
  Rule: a year 0 to 1899 is added to 1900; a date before 1904-01-01 is
  #NUM!.
  Case: a workbook in the 1904 system. =DATE(120,1,1); =DATE(1903,12,31).
  Value: 42369; #NUM! [rule].
  Excel: script.

R45. February 1900 in EDATE and EOMONTH
  Marked: m11p4-p1 choice 3.
  Case: =EOMONTH(DATE(1900,1,15),1).
  Value: 60 [doc: m11p4-p1].
  Excel: script.

R46. Serial 0 in EDATE and EOMONTH
  Marked: m11p4-p1 choice 4.
  Case: =EDATE(0,1).
  Value: 31 [doc: m11p4-p1].
  Excel: script.

R47. A boolean as a number in EDATE, EOMONTH, NETWORKDAYS
  Marked: m11p4-p1 choice 5.
  Case: =EDATE(43845,TRUE); =NETWORKDAYS(TRUE,7).
  Value: 43876 [rule]; 5 [test: dates/tests.rs].
  Excel: script.

R48. NETWORKDAYS's holidays
  Marked: m11p4-p1 choice 6.
  Rule: a text or boolean in an area #VALUE!; an empty cell skipped; a
  holiday below 0 or past the last serial #NUM!; one value read as
  arithmetic.
  Case: H1 = "x". =NETWORKDAYS(43831,43861,H1:H2);
  =NETWORKDAYS(43831,43861,-1);
  =NETWORKDAYS("2020-01-01","2020-01-31","2020-01-01").
  Value: #VALUE!; #NUM! [rule]; 22 [test: dates/tests.rs].
  Excel: script.

R49. DATEVALUE of 29 February 1900
  Marked: m11p4-p1 choice 7.
  Case: =DATEVALUE("1900-02-29").
  Value: 60 [doc: m11p4-p1].
  Excel: script.

R50. The text reader
  Marked: 0064 C 1, C 5 (choice 8 stays [C]); m11p4-p1 choice 8.
  Rule: a text outside the forms read is refused (date_text_not_read)
  when it holds a digit and a month name, a colon, am/pm/a/p, or two
  runs of digits; else #VALUE!; a read form that names no day is
  #VALUE!.
  Case: =DATEVALUE("5PM"); =DATEVALUE("2020-02-30"); =VALUE("1/2/2020").
  Value: refused date_text_not_read; #VALUE!; refused
  date_text_not_read [rule; DAY("1/2/2020") refused is a test].
  Excel: script (Excel's values are recorded; two are refusals).
  Excel reads the first and third by the machine's regional settings:
  the checklist must say which region the Excel machine is set to.

### From specs/0064 P2 (records/logs/m11p4-p2 README; rulings I 4, G 6,
### J 3)

R51. LEFT inside a surrogate pair
  Marked: m11p4-p2 text.rs choice 1.
  Case: LEFT of a text of U+1F600 then "x", count 1.
  Value: "" [test: text/tests.rs].
  Excel: script.

R52. VALUE of a boolean and of an empty value
  Marked: m11p4-p2 text.rs choice 2.
  Case: A7 empty. =VALUE(TRUE); =VALUE(A7).
  Value: #VALUE!; 0 [test: text/tests.rs].
  Excel: script.

R53. TEXT of texts, booleans and empty values
  Marked: m11p4-p2 text.rs choice 3.
  Case: A7 empty. =TEXT("5","0.0"); =TEXT("abc","0"); =TEXT("abc","@");
  =TEXT(TRUE,"0"); =TEXT(A7,"0").
  Value: "5.0"; "abc"; refused format_code_not_read; "TRUE"; "0" [rule].
  Excel: script.

R54. TEXT's 15 digits and General at 11 characters
  Marked: m11p4-p2 text.rs choice 4; 0064 G 1; G 6 (General at 11).
  Case: =TEXT(0.285,"0%"); =TEXT(1/3,"General").
  Value: "29%" [doc: 0064 G 1, m11p4-p2 F 4 item 7]; "0.333333333"
  [test: text/tests.rs].
  Excel: script.

R55. TEXT's date field
  Marked: m11p4-p2 text.rs choice 5 (F 4 item 5).
  Case: =TEXT(59,"yyyy-mm-dd"); =TEXT(61,"mm hh");
  =TEXT(0.5,"hh:mm:ss").
  Value: refused format_code_not_read [rule]; "03 00"; "12:00:00"
  [test: text/tests.rs].
  Excel: script.

R56. PMT with 0 periods; a result not finite
  Marked: m11p4-p2 numeric.rs choice 1.
  Case: =PMT(0.1,0,100); =PMT(-1,3,100).
  Value: #NUM! [test: numeric/tests.rs]; #NUM! [rule].
  Excel: script.

R57. PMT's type
  Marked: m11p4-p2 numeric.rs choice 2.
  Case: =PMT(0.1,3,100,,2); =PMT(0.1,3,100,0,0.5).
  Value: -36.5558912386707 to 15 digits [test]; the same [rule].
  Excel: script.

R58. SLOPE over shapes that differ; an argument left out
  Marked: m11p4-p2 numeric.rs choice 3.
  Case: A1:A3 = 1, 2, 3; D1:F1 = 2, 4, 6. =SLOPE(A1:A3,D1:F1);
  =SLOPE(A1:A3,).
  Value: 0.5 [rule; the test form is the same]; #N/A [rule].
  Excel: script.

R59. TEXT with an empty code
  Marked: 0064 G 6; m11p4-p2 "Added to part 6's Excel list".
  Case: =TEXT(5,"").
  Value: not pinned by a test; P1 found no statement of it. The
  generator's run gives it.
  Excel: script.

R60. A date code within half a second of midnight
  Marked: 0064 G 6; m11p4-p2.
  Case: =TEXT(43845.9999999,"yyyy-mm-dd"); =TEXT(2958465.9999999,"yyyy").
  Value: the first is not pinned by a test (by the rule the serial to
  the second is 43846); refused format_code_not_read [test:
  text/tests.rs].
  Excel: script.

R61. PMT's last digit
  Marked: 0064 J 3; specs/0065 V 2 to V 4 (the fix).
  Case: =PMT(0.0045,36,-25001).
  Value: 753.800609616158 to 15 digits; planning's check of the fixed
  form in doubles 753.8006096161578 [doc: 0065 V 3; test V 4].
  Excel: script; the full double must be written (0066 P2).

### From specs/0064 P3 (records/logs/m11p4-p3 README, ruling L 3)

R62. A criterion's date text
  Marked: 0064 L 3; m11p4-p3 "The [C] rule of ruling L 3".
  Rule: a criterion text that reads as no number is asked of the date
  reader: a serial is a number criterion, a text not read that Excel
  may read as a date is refused, any other stays a text.
  Case: A1 = 43845, A2 = 43846. =COUNTIF(A1:A2,"<=2020-01-15");
  =COUNTIF(A1:A2,"15 Jan*").
  Value: 1 [rule]; refused date_text_not_read [doc: m11p4-p3].
  Excel: script.

### From specs/0065 P2 (records/logs/m11p5-p2 README, "For part 6's
### Excel check"; rulings D 3, D 4, E 8, F 3, F 5, G 3, G 4)

R63. Names' depth, cycles, laziness
  Marked: m11p5-p2 rule 3.
  Rule: 16 deep is read, 17 refused; a name on a cycle refused; a
  refused name is found only when reached.
  Case: names N1 to N17, each =the next, N17 =1; =N2 (16 deep), =N1
  (17 deep). Name Loop =Loop; =IF(TRUE,1,Loop).
  Value: 1; refused name; 1 [rule; the depth by m11p5-p2].
  Excel: script.

R64. A qualified name not given
  Marked: m11p5-p2 rule 6, second half.
  Rule: #NAME?, even when it is a table's name.
  Case: a table Sales on Sheet1. =SUM(Sheet1!Sales).
  Value: #NAME? [rule].
  Excel: script.

R65. Table forms refused
  Marked: m11p5-p2 rule 8.
  Case: =ROWS(Sales[[#Headers],[#Data]]).
  Value: refused table [rule].
  Excel: script.

R66. This row from outside the table's columns
  Marked: m11p5-p2 rule 9.
  Case: Sales at A1:B4 (header, 3 data rows). In D3: =Sales[@].
  Value: #VALUE! [rule].
  Excel: script.

R67. This row of a table on another sheet
  Marked: 0065 E 8; m11p5-p2 rule 10.
  Case: on Sheet2, row 3: =Sheet1!Sales[@Qty] (or =Sales[@Qty]).
  Value: #VALUE! [doc: m11p5-p2].
  Excel: script.

R68. A table with no data rows
  Marked: 0065 E 8; m11p5-p2 rule 11.
  Case: a table Empty whose part states a header and no data row.
  =ROWS(Empty).
  Value: #REF! [doc: m11p5-p2].
  Excel: eye. Excel keeps one data row in a table. Group: files Excel
  would not write, a file of its own; a repair prompt is recorded and
  gates nothing (ruling A 3).

R69. Case in names, tables and columns
  Marked: m11p5-p2 rule 15.
  Case: a name Rate = 2; Sales with a column Qty. =rate*2;
  =SUM(sales[QTY]).
  Value: 4; the column's sum [rule].
  Excel: script.

R70. A relative name read from A1
  Marked: 0065 D 3; m11p5-p2 rule 16.
  Rule: used at row r and column c it moves by r-1 rows and c-1
  columns, wrapping at the grid's edge.
  Case: a name PrevCol whose text is Sheet1!XFD1, relative. A2 = 7.
  In B2: =PrevCol.
  Value: 7 [rule]. The 81 corpus cells are its first proof (D 3).
  Excel: script.

R71. A name inside a name's text (planning's)
  Marked: 0065 E 8 rule 19; m11p5-p2.
  Rule: asked for the calling cell's sheet, not the sheet of the name
  that holds it.
  Case: X scoped to Sheet1 = 1 and to Sheet2 = 2; a workbook name
  Y =X*10. Sheet1!A1 =Y; Sheet2!A1 =Y.
  Value: 10; 20 [rule].
  Excel: script.

R72. A name over an area, outside an array place (planning's)
  Marked: 0065 E 8 rule 20; m11p5-p2.
  Case: a name Dbl =Sheet1!$A$1:$A$3*2; A1:A3 = 1, 2, 3. In B2: =Dbl.
  Value: 4 [rule].
  Excel: script.

R73. Day-month texts: days that are not of the month
  Marked: 0065 F 3, G 3 (F a); m11p5-p2.
  Case: =DATEVALUE("30 Feb"); =DATEVALUE("Feb 32"); =DATEVALUE("Jan 2020").
  Value: refused date_text_not_read, each [rule]. The case of 29
  February depends on the year of the check and is left out (ruling
  A 5).
  Excel: script.

R74. Day-month texts take today's year
  Marked: 0065 F 5; m11p5-p2.
  Case: today given. =DATEVALUE("1Jan")=DATE(YEAR(TODAY()),1,1);
  =DATEVALUE("Jan-1")=DATE(YEAR(TODAY()),1,1).
  Value: TRUE; TRUE [rule]. Written so as not to depend on the day.
  Excel: script.

R75. Spaces beside the dash
  Marked: 0065 G 3 (F b); m11p5-p2.
  Case: =DATEVALUE("1 - Jan"); =DATEVALUE("Jan- 1"); =DATEVALUE("1--Jan").
  Value: refused date_text_not_read, each [doc: m11p5-p2].
  Excel: script.

R76. The table forms the corpus does not hold
  Marked: 0065 D 4, G 4; m11p5-p2 "The unproven table forms".
  Case: Sales at A1:B4 (a header row, 3 data rows, columns Qty and
  Price). =ROWS(Sales[#All]); =ROWS(Sales[#Data]);
  =SUM(Sales[[#Data],[Qty]]); =SUM(Sales[[#All],[Qty]]);
  =SUM(Sales[[Qty]:[Price]]).
  Value: 4 [test: table/tests.rs gives ROWS(Sales[#All]) 4 over its
  table]; 3; the sums [rule].
  Excel: script. Note: m11p5-p2 says the log does not tell whether
  #Headers or #Totals with columns is in the corpus.

### From specs/0065 P3 (records/logs/m11p5-p3 README, rules 3, 6, 13;
### rulings J 7, K 7, K 8)

R77. Edges: OFFSET and spans
  Marked: m11p5-p3 rule 3.
  Rule: a cell OFFSET reaches and the cells a range operator spans are
  not edges; a read of a formula cell of another component not yet
  computed is refused as order (in the public call, 0065 O 5: a read
  of a formula cell not fed takes its cached value).
  Case: A1 = 1; B1 =A1*2; C1 =OFFSET(B1,0,0)+1. Edit A1 to 5.
  Value: B1 written 10; C1 written 11 or refused order, by the order
  (value from the generator).
  Excel: script.

R78. Stale by edges (and its limit, L17)
  Marked: m11p5-p3 rule 6.
  Rule: a cell with a precedent of an earlier component that is
  refused, stale or left on a cycle is stale.
  Case: no date given. B1 =TODAY(); A1 =IF(TRUE,1,B1). Edit any input
  A1 reads (or recalculate a chain to A1).
  Value: A1 stale, not written; flag set [rule].
  Excel: script (Excel's value 1 is recorded).

R79. Excel finds a cycle by what the evaluation reads
  Marked: 0065 J 2, J 3, J 7; K 7 rule e; m11p5-p3 rule 13. One case
  per graph test of J 3 (the seventh, the cap, needs none).
  a. B3 = 7; B1 =INDEX(B1:B3,3). Value: 7 [rule].
  b. A1 = 1; A2:A5 each =INDEX(A$1:A$5,ROW()-1)+1. Value: A5 5 [rule].
  c. C1:C4 = 1; C5 =SUM(C1:C5). Value: refused cycle [rule].
  d. A1 =B1; B1 =A1. Value: both refused cycle [rule].
  e. A1 =IF(TRUE,1,A1). Value: 1 [rule].
  f. A1 =INDEX(A1:A2,2); A2 =3*1; A3 =A3+1; C1 =A3*2. Value: A1 3, A2
     3; A3 refused cycle; C1 stale [rule].
  Excel: script for values; c, d and f raise Excel's circular
  reference warning. Each of c, d and f is in a file of its own; P2
  proposes how the opener passes the warning, else they are read by
  eye from the checklist (ruling A 4).

### From specs/0065 P4a (records/logs/m11p5-p4a README, rules 1, 3, 6,
### 13; rulings M 5, N 2, O 6)

R80. What an edit feeds; the every-edit list
  Marked: 0065 M 5; m11p5-p4a rule 1.
  Rule: the readers by edges, the edited formula, and by every edit: a
  formula calling OFFSET or TODAY or a range operator between operands
  not both written references; a kept formula that does not parse or
  calls INDIRECT, NOW, RAND, RANDBETWEEN, RANDARRAY, CELL or INFO; the
  same through the text of every name read.
  Case: A1 = 5; B1 =INDIRECT("A1")*2; C1 =OFFSET(A1,0,0)*2; a name N
  =OFFSET(Sheet1!$A$1,0,0); D1 =N+1. Edit A1 to 6.
  Value: C1 written 12; D1 written 7; B1 stale, not written; flag set
  [rule].
  Excel: script (Excel gives B1 12).

R81. An empty result written as 0
  Marked: 0065 O 6; m11p5-p4a rule 3.
  Case: A1 empty; C1 = 0; B1 =IF(C1>0,A1,1). Edit C1 to 1.
  Value: B1 written 0 [rule].
  Excel: script.

R82. A new formula with no value
  Marked: 0065 O 6; m11p5-p4a rule 6.
  Case: edit B1 to the new formula =INDIRECT("A1"), A1 = 5.
  Value: B1 written with no value; flag set [rule].
  Excel: script for the value after load; eye for a prompt. A file of
  its own (ruling A 4).

R83. Chain dropped, flag not set, a new formula with its value
  Marked: 0065 N 2; m11p5-p4a rule 13.
  Case: a workbook with a calculation chain; A1 = 5; edit B1 to the
  new formula =A1*2.
  Value: B1 written 10; the chain dropped; the flag not set [rule].
  Excel: eye for the repair prompt (the opener stops on one); script
  for the value shown on open. A file of its own (ruling A 4).

### From specs/0065 P4b (records/logs/m11p5-p4b README; rulings T 10,
### V 8)

R84. Whose side Excel falls on
  Marked: 0065 T 10; m11p5-p4b rule 4.
  Rule: agreement is the same double or 15 significant digits (and
  two-step for a LibreOffice copy).
  Case: control 3 of P4b (fictional; records/logs/m11p5-p4b/
  control-3-values.txt): PMT(0.0045,36,-25001) and the 36 rows, edit
  the principal by 1, in the PMT form and the number form.
  Value: as control-3-values.txt [doc].
  Excel: script; full doubles.

R85. Sums and differences near 0
  Marked: 0065 V 8; m11p5-p4b limit 5.
  Case: =0.1+0.2-0.3; =(0.1+0.2)-0.3 (control 3's third sheet holds
  14 such cells).
  Value: 5.551115123125783E-17, each [rule: IEEE]; LibreOffice gives 0
  for 13 of the 14.
  Excel: script; full doubles.

### From specs/0062 P2 (the evaluator's and the values' module
### documents; ruling H 4), joined by planning's ruling A 2

R86. The evaluator's choices where Excel was not certain
  Marked: 0062 H 4 (accepted as P3's rules); ruling A 2 (draft X1).
  Source: crates/emend-calc/src/eval.rs module document, "Choices
  where Excel's behaviour was not certain".
  Rule: 0^0 is #NUM!; 0 to a negative power #DIV/0!; a negative number
  to a fractional power #NUM!; the prefix + returns its operand
  unchanged, a text included; an operand's coercion error counts as
  its own; a formula whose value is an empty cell's gives 0; a deleted
  sheet's reference #REF!A1 is #REF!; an error literal outside the
  fifteen is #NAME?; a number literal too large for a double is #NUM!.
  Case: =0^0; =0^-1; =(-8)^(1/3); =+"a"; ="a"+NA(); A1 empty, =A1;
  =#REF!A1; a file whose cell holds =#FOO!; a file whose cell holds
  =1E999.
  Value: #NUM!; #DIV/0!; #NUM!; "a"; #VALUE!; 0; #REF! [doc: eval.rs];
  the last two from the generator (the doc says the parser reads only
  the fifteen error texts, so =#FOO! is not expected to reach the
  evaluator; =1E999 is #NUM! by the doc).
  Excel: script for the first seven. =#FOO! and =1E999 are files Excel
  would not write: one case to a file, read by eye, a repair prompt
  gates nothing (ruling A 3, applied here by P1).

R87. The values' choices where Excel was not certain
  Marked: 0062 H 4 (planning's "Excel compares two numbers to 15
  digits", which the corpus did not speak on); ruling A 2 (draft X2).
  Source: crates/emend-calc/src/value.rs module document, "Choices
  where Excel's behaviour was not certain".
  Rule: a number is written as a text in General form, rounded to 15
  significant digits, fixed from exponent -9 to 14, else scientific
  with a signed exponent of two digits or more, negative zero as 0;
  the number reader takes spaces round the text, a sign, digits, a
  point, an exponent and a trailing %, and no thousands separator,
  currency sign or parentheses; texts compare by Unicode full lower
  case; two numbers compare exactly as doubles; a text over 32767
  UTF-16 units made by & is #VALUE!.
  Case: ="x"&1/3; ="x"&1E15; ="x"&(0*-1); =" 1.5 "+0; ="1e2"+0;
  ="50%"+0; ="(1)"+0; ="$1"+0; ="a"="A"; ="b">"A"; =(0.1+0.2)=0.3;
  =0.1+0.2=0.3; A1 a text of 32767 "a" (written by the generator),
  =A1&"x".
  Value: "x0.333333333333333"; "x1E+15"; "x0"; 1.5; 100; 0.5; #VALUE!;
  #VALUE!; TRUE; TRUE; FALSE; FALSE; #VALUE! [rule; the forms of
  General are the doc's].
  Excel: script.

## Part C: what the release texts owe

T1. A `numfmt` row with its cost. 0064 P 2. (m11p4-p2/p3 records:
  `numfmt` over `dates` 52528.)
T2. The sentences that say what `autofit` turns on (it turns on
  `numfmt`). 0064 P 2; decision 1 A.
T3. A CHANGELOG bullet for `numfmt`. 0064 P 2.
T4. A CHANGELOG bullet for 0064 G 1's rounding (a scaled magnitude
  rounded to 15 digits before the code's places). 0064 P 2.
T5. The `autofit` cost measured again. 0064 P 2.
T6. The feature `cache` with its cost (11320, records/logs/m11p5-p4b).
  0065 Z 3.
T7. The public call and what it writes, keeps and flags. 0065 Z 3.
T8. The limits of 0065 P 4, Q 1, Q 5, V 7 and V 8 (L18 to L27 below).
  0065 Z 3.
T9. A CHANGELOG bullet for PMT's fix (0065 V 3). 0065 Z 3.
T10. The limit on PMT's last digits dropped (0065 E 7's limit, closed
  by V 3). 0065 Z 3.
T11. The figures of P4b's record: 39 workbooks, 32 runs, 1157 written
  cells compared with LibreOffice, 1 new difference; 5 workbooks where
  every edit sets the flag; the whole-workbook run's differ 172 and
  carried 32; the third class 1181 agree, 0 differ. 0065 "Planning
  verification: P4b".
T12. A published sentence about agreement cites the Excel-written
  figure. 0062 N 3; 0065 decisions (carried). Already in 0066 P4.
T13. Each of the 52 marked by what proves it. 0063 decision 2; 0064
  L 2. Already in 0066 P4.
T14. `emend-calc` gets rust-version 1.89 and is added to the msrv job
  before publishing. 0061 ruling C 6 as recorded in
  records/logs/m11p1-p2 README line 80. NOT in 0066 P4 (see the stop
  report). At HEAD: emend-calc takes the workspace's rust-version and
  scripts/msrv.sh builds `-p emend` alone.
T15. The public names, accepted "not frozen before part 6" (0062 G 3,
  H 3; m11p1-p2 C 2), are frozen at the publish. Not named in 0066
  P4 (see the stop report).

## Part D: limits a document must state

L1. 14 number differences in two workbooks of another application that
  store values rounded to 13 to 15 digits. 0062 N 1; m11p2-p3.
L2. Cached values written with fewer digits (91 first-set cells and 4
  of part 2's, no producer stated). 0063 N 1 (which gives 0062 N 2's
  four their cause); m11p3-p4.
L3. Booleans written as numbers by another application (40 cells and
  the COUNTIF over them). 0063 N 2.
L4. Last digits of four SUM cells of another application. 0063 N 3.
L5. A SUBTOTAL cell of another application whose cached value leaves
  out a hidden row its part does not mark as filtered. 0063 P 3.
L6. A text with a currency sign or with parentheses round a number is
  #VALUE! in arithmetic; thousands separators are not read (a two-group
  text is refused). 0064 G 5, K 6; value.rs.
L7. The two date-text outcomes: refused date_text_not_read, or #VALUE!
  for a text that names no day. 0064 decision 3 A, C, F 7, K 6.
L8. TEXT refuses each code and value of the F 4 list as
  format_code_not_read. 0064 F 4, G 1 to G 4, H 1, H 2, K 6.
L9. The criteria rule as it stands (0064 L 3 and the criteria
  module's choices). 0064 K 6.
L10. Autofit: the renderer writes a comma after the decimal point
  where Excel scales by it. 0064 H 2, K 6 (a note for autofit).
L11. TODAY takes the caller's date; without one it is refused
  (today_not_given), and so is a day-month text (0065 F 2). 0064
  decision 2 A, L 1; 0065 choice 4, F 2.
L12. A range between an area of the own sheet unnamed and one that
  names a sheet is refused (range_operator). 0065 H 1. Not called a
  limit by the ruling; P1 lists it for planning.
L13. Iterative calculation is out: a cell left on a cycle is refused
  (cycle) and its readers are stale. 0065 choice 2, J 2; m11p5-p3
  rule 12.
L14. The 2 differ cells in no set, cause 0063 N 1. 0065 K 5, O 8.
L15. The 222 changed cells, carried through. 0065 J 5, K 6.
L16. The 30 stale cells that read a TODAY refused. 0065 K 6; 0064 L 1.
L17. A cell with an edge to a refused or stale cell of an earlier
  component is stale even when an evaluation would not read it. 0065
  K 7 rule b; m11p5-p3.
L18. emend refuses at the write any edit to a sheet holding an array
  formula or data table whose range it cannot read. 0065 P 4.
L19. With such a formula on one sheet, a formula on another sheet that
  reads a cell it fills, with no formula between, is not made stale.
  0065 P 4.
L20. A set inside an array's range, not its anchor, is refused by emend
  at the write, after the call returned. 0065 O 6 rule 7, P 4.
L21. A workbook holding a kept formula of the every-edit list has the
  flag set by every edit. 0065 O 7, P 4.
L22. K 5's two cells (as L14). 0065 P 4.
L23. A data table or array formula with no formula text is kept by its
  kind and fed by every edit; a workbook with a data table has the flag
  set by every edit. 0065 Q 1.
L24. A computed value the format cannot carry is not written; the flag
  is set and its readers are stale. 0065 Q 5.
L25. The split's `own` count is not reliable for a formula that
  subtracts. 0065 U 2. A limit of the tool's count; record only, not a
  user document (planning to rule).
L26. A cell the edit does not feed is read as its cached value. 0065
  V 7.
L27. Near 0, LibreOffice gives 0 where emend-calc gives the IEEE
  result. 0065 V 8 (and R85).
L28. Array formulas, references into other workbooks, names outside
  the standard's list and functions beyond the 52 keep their cached
  value and are reported. 0066 "Out of scope"; 0065 decisions
  (carried); m11p5-p4a rule 10.
L29. The bounds: the parser's depth 64 (0061 C 3); names 16 deep and
  4096 texts entered (0065 E 2); MAX_EDGES 1 << 22 (m11p5-p3 rule 2);
  the cap of tries per cycle component (0065 J 2); MAX_FILLED 1048576
  (0065 P 2, P 3). Past each the formula is refused or the call
  returns an error. Not called limits by a ruling; P1 lists them for
  planning.
L30. The 28 functions unproven until the Excel check proves them.
  0063 decision 2.

## Part E: what became of the draft's X groups

X1 joined as R86 and X2 as R87 (ruling A 2). X3 needs no item: its
rules join the function sheets (ruling A 2).
