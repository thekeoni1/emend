# The reference run of specs/0074 P4: the table and every difference

Made from the logged run's comparison (`run.log`, the lines `function`,
`differ` and `refused`), the case file's formulas and the driver's map of tags
and probe lines (outside the repository). The causes are the implementing session's words. "LO" is the pinned LibreOffice image, 25.2.3. `#1:1.5`
in a formula is a column of the case's own block; `tools/calc-survey/cases/0074.txt`
holds its values. A probe is a case of `m14p1-p2` or `m14p1-p3`'s
`note-probe/cases.tsv`, outside the repository; "p4 dry1" is P4's own dry run
(ruling Q 2).

## By function

| Function | Read | Agree | Differ | Refused |
|---|---|---|---|---|
| `NETWORKDAYS.INTL` | 25 | 15 | 10 | 0 |
| `WORKDAY.INTL` | 25 | 14 | 11 | 0 |
| `_xlfn.CEILING.MATH` | 22 | 22 | 0 | 0 |
| `_xlfn.CONCAT` | 10 | 6 | 4 | 0 |
| `_xlfn.COVARIANCE.P` | 11 | 7 | 4 | 0 |
| `_xlfn.COVARIANCE.S` | 8 | 3 | 5 | 0 |
| `_xlfn.DAYS` | 17 | 10 | 4 | 3 |
| `_xlfn.FLOOR.MATH` | 20 | 20 | 0 | 0 |
| `_xlfn.IFNA` | 8 | 7 | 1 | 0 |
| `_xlfn.IFS` | 8 | 7 | 1 | 0 |
| `_xlfn.ISFORMULA` | 8 | 4 | 4 | 0 |
| `_xlfn.ISOWEEKNUM` | 12 | 9 | 3 | 0 |
| `_xlfn.MAXIFS` | 8 | 8 | 0 | 0 |
| `_xlfn.MINIFS` | 6 | 5 | 1 | 0 |
| `_xlfn.MODE.SNGL` | 7 | 3 | 4 | 0 |
| `_xlfn.NUMBERVALUE` | 26 | 16 | 10 | 0 |
| `_xlfn.PERCENTILE.INC` | 8 | 5 | 3 | 0 |
| `_xlfn.QUARTILE.INC` | 7 | 4 | 3 | 0 |
| `_xlfn.RANK.AVG` | 8 | 7 | 1 | 0 |
| `_xlfn.RANK.EQ` | 8 | 7 | 1 | 0 |
| `_xlfn.STDEV.P` | 5 | 5 | 0 | 0 |
| `_xlfn.STDEV.S` | 7 | 5 | 2 | 0 |
| `_xlfn.SWITCH` | 12 | 6 | 6 | 0 |
| `_xlfn.TEXTJOIN` | 14 | 10 | 4 | 0 |
| `_xlfn.UNICHAR` | 12 | 6 | 5 | 1 |
| `_xlfn.UNICODE` | 6 | 5 | 1 | 0 |
| `_xlfn.VAR.P` | 5 | 5 | 0 | 0 |
| `_xlfn.VAR.S` | 5 | 5 | 0 | 0 |
| `_xlfn.XLOOKUP` | 37 | 24 | 7 | 6 |
| `_xlfn.XMATCH` | 12 | 9 | 2 | 1 |
| `_xlfn.XOR` | 8 | 6 | 2 | 0 |
| all | 375 | 265 | 99 | 11 |

## Choices: for part 4's Excel check

| Case | Formula | emend-calc | LO | Tag | Cause |
|---|---|---|---|---|---|
| ifs-5 | `_xlfn.IFS(TRUE,)` | `0.0` | `#N/A` | `H-empty-result` | a result written empty is 0 here; LO gives #N/A |
| ifna-5 | `_xlfn.IFNA(,5)` | `0.0` | `#N/A` | `H-empty-result` | a result written empty is 0 here; LO gives #N/A |
| switch-2 | `_xlfn.SWITCH(1,"1",5,6)` | `6.0` | `5.0` | `H-switch-equal` | SWITCH compares with `=`; LO matches 1 with "1" and TRUE, and not an empty cell with 0 |
| switch-3 | `_xlfn.SWITCH(#1.1,0,5,6)` | `5.0` | `6.0` | `H-switch-equal` | SWITCH compares with `=`; LO matches 1 with "1" and TRUE, and not an empty cell with 0 |
| switch-4 | `_xlfn.SWITCH(TRUE,1,5,6)` | `6.0` | `5.0` | `H-switch-equal` | SWITCH compares with `=`; LO matches 1 with "1" and TRUE, and not an empty cell with 0 |
| switch-7 | `_xlfn.SWITCH(1,NA(),5,1,7)` | `#N/A` | `7.0` | `H-switch-error` | an error value before the match is the result; LO goes on |
| switch-10 | `_xlfn.SWITCH(1,1,)` | `0.0` | `#N/A` | `H-empty-result` | a result written empty is 0 here; LO gives #N/A |
| switch-11 | `_xlfn.SWITCH(0.3,0.1+0.2,5,6)` | `6.0` | `5.0` | `H-switch-near` | doubles compared exactly; LO takes 0.1+0.2 as 0.3 |
| concat-8 | `LEN(_xlfn.CONCAT(REPT("a",32767),"b",NA()))` | `#VALUE!` | `#N/A` | `H-join-limit` | the length limit met before the error; LO has no such limit |
| textjoin-13 | `_xlfn.TEXTJOIN($1:$2,TRUE,"a","b")` | `"a,b"` | `#N/A` | `H-join-delimiter` | an error in a delimiter not reached is not seen; LO sees it |
| numbervalue-3 | `_xlfn.NUMBERVALUE(2.5,",",".")` | `25.0` | `2.5` | `H-numbervalue-value` | a number is written, then read, and a boolean is no text; LO returns both as they are |
| numbervalue-5 | `_xlfn.NUMBERVALUE("5",".","")` | `#VALUE!` | `5.0` | `H-numbervalue-separator` | an empty group separator is #VALUE!; LO takes it as none |
| numbervalue-19 | `_xlfn.NUMBERVALUE($1,".",",")` | `0.0` | `#VALUE!` | `Q-numbervalue-empty-cell` | an empty cell read as the empty text, so 0; LO gives #VALUE! |
| numbervalue-20 | `_xlfn.NUMBERVALUE(TRUE,".",",")` | `#VALUE!` | `TRUE` | `H-numbervalue-value` | a number is written, then read, and a boolean is no text; LO returns both as they are |
| numbervalue-22 | `_xlfn.NUMBERVALUE("%",".",",")` | `#VALUE!` | `0.0` | `H-numbervalue-form` | "%" and a group separator in an exponent are no numbers; LO reads both |
| numbervalue-23 | `_xlfn.NUMBERVALUE("1e1,0",".",",")` | `#VALUE!` | `10000000000.0` | `H-numbervalue-form` | "%" and a group separator in an exponent are no numbers; LO reads both |
| unichar-2 | `_xlfn.UNICHAR(1)` | `unwritable` | `"_x0001_"` | `H-unichar-control` | computed, and no file can hold it |
| unichar-8 | `_xlfn.UNICHAR(65534)` | `#N/A` | `"_xfffe_"` | `H-unichar-invalid` | 65534 and 65535 are #N/A; LO writes them |
| unichar-9 | `_xlfn.UNICHAR(65535)` | `#N/A` | `"_xffff_"` | `H-unichar-invalid` | 65534 and 65535 are #N/A; LO writes them |
| xlookup-16 | `_xlfn.XLOOKUP(10,#2:2.5,#1:1.5,,0,2)` | `refused.lookup_not_computed` | `3.0` | `H3-unsorted` | a binary search over an unsorted line |
| xlookup-18 | `_xlfn.XLOOKUP(3,#1:1.5,#2:2.5,,0,-2)` | `refused.lookup_not_computed` | `#N/A` | `H3-unsorted` | a binary search over an unsorted line |
| xlookup-20 | `_xlfn.XLOOKUP(2,#2:2.5,#1:1.5,,0,2)` | `4.0` | `2.0` | `H3-binary-equal` | the last of equal values; LO the first |
| xlookup-21 | `_xlfn.XLOOKUP(2,#2:2.5,#1:1.5,,-1,2)` | `4.0` | `2.0` | `H3-binary-equal` | the last of equal values; LO the first |
| xlookup-22 | `_xlfn.XLOOKUP(#2.1,#3:3.5,#1:1.5)` | `3.0` | `#N/A` | `H-lookup-empty` | an empty cell finds the first empty cell; LO finds none |
| xlookup-24 | `_xlfn.XLOOKUP("3",#1:1.5,#2:2.5)` | `#N/A` | `30.0` | `H-lookup-kind` | one kind compared; LO takes "3" as 3, and a boolean as a number |
| xlookup-25 | `_xlfn.XLOOKUP(9,#2:2.5,#1:1.5,,-1)` | `2.0` | `5.0` | `H-lookup-kind` | one kind compared; LO takes "3" as 3, and a boolean as a number |
| xlookup-27 | `_xlfn.XLOOKUP(3,#1:1.5,#2:2.4)` | `refused.lookup_not_computed` | `#VALUE!` | `H1-shape` | shapes not computed |
| xlookup-28 | `_xlfn.XLOOKUP(3,#1:1.5,#2:6.1)` | `refused.lookup_not_computed` | `#VALUE!` | `H1-shape` | shapes not computed |
| xlookup-29 | `SUM(_xlfn.XLOOKUP(2,#1:1.5,#2:3.5))` | `refused.lookup_not_computed` | `20.0` | `H1-shape` | shapes not computed |
| xlookup-32 | `_xlfn.XLOOKUP(3,#1:1.5,#2:2.5,,3)` | `#VALUE!` | `30.0` | `H-lookup-mode` | match mode 3 is #VALUE!; LO computes |
| xlookup-34 | `_xlfn.XLOOKUP(3,#1:1.5,#2:2.5,,,)` | `30.0` | `#VALUE!` | `H-lookup-optional` | modes written empty are not given; LO gives #VALUE! |
| xlookup-37 | `_xlfn.XLOOKUP(3,#1:1.3,#2:2.3,DATEVALUE("2021-03-15 18:00"))` | `refused.date_text_not_read` | `30.0` | `H6-not-found` | a refused call in if_not_found refuses the formula |
| xmatch-3 | `_xlfn.XMATCH(3,#1:3.5)` | `refused.lookup_not_computed` | `#VALUE!` | `H1-shape` | shapes not computed |
| isformula-7 | `_xlfn.ISFORMULA(1/0)` | `#DIV/0!` | `FALSE` | `H-isformula-error` | an error is itself; LO gives FALSE |
| isformula-8 | `_xlfn.ISFORMULA(IF(TRUE,1/0))` | `#DIV/0!` | `FALSE` | `H-isformula-error` | an error is itself; LO gives FALSE |
| covariance-p-6 | `_xlfn.COVARIANCE.P(#1:1.5,#2:2.5)` | `0.0` | `-3.0` | `L-pair-left-out` | a pair with a boolean is left out; LO counts the boolean |
| covariance-p-9 | `_xlfn.COVARIANCE.P(#1:1.5,#1:5.1)` | `-1.3333333333333337` | `#VALUE!` | `L-pair-shape` | another shape pairs by place; LO #VALUE! |
| covariance-s-4 | `_xlfn.COVARIANCE.S(#1:1.5,#2:2.5)` | `#DIV/0!` | `-6.0` | `L-pair-left-out` | a pair with a boolean is left out; LO counts the boolean |
| covariance-s-6 | `_xlfn.COVARIANCE.S(#1:1.5,#1:5.1)` | `-2.0000000000000004` | `#VALUE!` | `L-pair-shape` | another shape pairs by place; LO #VALUE! |
| isoweeknum-9 | `_xlfn.ISOWEEKNUM(TRUE)` | `#VALUE!` | `52.0` | `L4-boolean` | a boolean is #VALUE!; LO reads it as a number |
| days-3 | `_xlfn.DAYS(10.1,3.9)` | `7.0` | `6.2` | `L2-days-fraction` | whole days; LO subtracts the fractions |
| days-4 | `_xlfn.DAYS("2021-03-15 18:00","2021-02-01")` | `refused.date_text_not_read` | `42.75` | `L3-days-text` | DATEVALUE's reading; LO reads "5" as a number, and times |
| days-7 | `_xlfn.DAYS("5",3)` | `#VALUE!` | `2.0` | `L3-days-text` | DATEVALUE's reading; LO reads "5" as a number, and times |
| days-15 | `_xlfn.DAYS("12:00",0)` | `refused.date_text_not_read` | `0.5` | `L3-days-text` | DATEVALUE's reading; LO reads "5" as a number, and times |
| days-17 | `_xlfn.DAYS("15-MAR",3)` | `refused.today_not_given` | `#VALUE!` | `D11-now-no-date` | no date given, so refused |
| networkdays-intl-9 | `NETWORKDAYS.INTL(DATE(2006,1,1),DATE(2006,1,31),0)` | `#NUM!` | `#VALUE!` | `L5-weekend-number` | #NUM! for a number not listed; LO #VALUE! |
| networkdays-intl-10 | `NETWORKDAYS.INTL(DATE(2006,1,1),DATE(2006,1,31),8)` | `#NUM!` | `#VALUE!` | `L5-weekend-number` | #NUM! for a number not listed; LO #VALUE! |
| networkdays-intl-11 | `NETWORKDAYS.INTL(DATE(2006,1,1),DATE(2006,1,31),18)` | `#NUM!` | `#VALUE!` | `L5-weekend-number` | #NUM! for a number not listed; LO #VALUE! |
| networkdays-intl-12 | `NETWORKDAYS.INTL(DATE(2006,1,1),DATE(2006,1,31),1.9)` | `22.0` | `#VALUE!` | `L-weekend-fraction` | 1.9 is 1; LO #VALUE! |
| networkdays-intl-13 | `NETWORKDAYS.INTL(DATE(2006,1,1),DATE(2006,1,31),-1)` | `#NUM!` | `#VALUE!` | `L5-weekend-number` | #NUM! for a number not listed; LO #VALUE! |
| networkdays-intl-15 | `NETWORKDAYS.INTL(DATE(2006,1,1),DATE(2006,1,31),#1.1)` | `#NUM!` | `#VALUE!` | `L-weekend-default` | an empty cell is 0, so #NUM!; LO #VALUE! |
| networkdays-intl-17 | `NETWORKDAYS.INTL(DATE(2006,1,1),DATE(2006,1,31),TRUE)` | `#VALUE!` | `22.0` | `L4-boolean` | a boolean is #VALUE!; LO reads it as a number |
| networkdays-intl-22 | `NETWORKDAYS.INTL(TRUE,7,11)` | `#VALUE!` | `6.0` | `L4-boolean` | a boolean is #VALUE!; LO reads it as a number |
| workday-intl-12 | `WORKDAY.INTL(DATE(2012,1,1),5,#1.1)` | `#NUM!` | `#VALUE!` | `L-weekend-default` | an empty cell is 0, so #NUM!; LO #VALUE! |
| workday-intl-13 | `WORKDAY.INTL(DATE(2012,1,1),5,8)` | `#NUM!` | `#VALUE!` | `L5-weekend-number` | #NUM! for a number not listed; LO #VALUE! |
| workday-intl-14 | `WORKDAY.INTL(DATE(2012,1,1),5,TRUE)` | `#VALUE!` | `40914.0` | `L4-boolean` | a boolean is #VALUE!; LO reads it as a number |
| workday-intl-16 | `WORKDAY.INTL(DATE(2012,1,1),-5.9,1)` | `40903.0` | `40900.0` | `M2-days-toward-0` | toward 0; LO rounds down |
| workday-intl-21 | `WORKDAY.INTL(DATE(2012,1,1),TRUE)` | `#VALUE!` | `40910.0` | `L4-boolean` | a boolean is #VALUE!; LO reads it as a number |
| workday-intl-24 | `WORKDAY.INTL(DATE(2006,1,1),9,1.9)` | `38729.0` | `#VALUE!` | `L-weekend-fraction` | 1.9 is 1; LO #VALUE! |

59 cases.

## Causes in LibreOffice, as tagged

Four of these are open questions for Excel too, by the independent check:
quartile-inc-3 (the page truncates a quart and makes one below 0 `#NUM!`, and
does not say which comes first), xmatch-4, xmatch-8 and xor-8 (the page does
not name the case). Their tags are as the run had them.

| Case | Formula | emend-calc | LO | Tag | Cause | Shown by |
|---|---|---|---|---|---|---|
| xor-3 | `_xlfn.XOR("TRUE")` | `TRUE` | `#VALUE!` | `LO-direct-argument` | LO refuses a numeric or logical text written as an argument | p2 c46 |
| xor-8 | `_xlfn.XOR("a",1/0)` | `#VALUE!` | `#DIV/0!` | `LO-error-order` | LO judges the other argument's error first | p2 c54 |
| concat-1 | `_xlfn.CONCAT(#1:1.5)` | `"t7TRUE"` | `"t71"` | `LO-boolean-text` | LO writes TRUE as 1 in a text | p2 c55 |
| concat-4 | `_xlfn.CONCAT(1/3,TRUE,,"z")` | `"0.333333333333333TRUEz"` | `"0.3333333333333331z"` | `LO-boolean-text` | LO writes TRUE as 1 in a text | p2 c58 |
| concat-7 | `LEN(_xlfn.CONCAT(REPT("a",32767),"b"))` | `#VALUE!` | `32768.0` | `LO-long-text` | LO has no limit of 32767 | p2 c61 |
| textjoin-1 | `_xlfn.TEXTJOIN(",",TRUE,#1:1.5)` | `"t,7,TRUE"` | `"t,7,1"` | `LO-boolean-text` | LO writes TRUE as 1 in a text | p2 c64 |
| textjoin-2 | `_xlfn.TEXTJOIN(",",FALSE,#1:1.5)` | `"t,7,,TRUE,"` | `"t,7,,1,"` | `LO-boolean-text` | LO writes TRUE as 1 in a text | p2 c65 |
| textjoin-11 | `LEN(_xlfn.TEXTJOIN(",",TRUE,REPT("a",32767),"b"))` | `#VALUE!` | `32769.0` | `LO-long-text` | LO has no limit of 32767 | p2 c85 |
| numbervalue-2 | `_xlfn.NUMBERVALUE("1a234x5","xy","ab")` | `1234.5` | `#VALUE!` | `LO-separators` | LO fails with one argument on a text that holds `.` or `,`, and with separators longer than one character | p2 c129 |
| numbervalue-9 | `_xlfn.NUMBERVALUE("3.5%")` | `0.035` | `#VALUE!` | `LO-separators` | LO fails with one argument on a text that holds `.` or `,`, and with separators longer than one character | p2 c95 |
| numbervalue-10 | `_xlfn.NUMBERVALUE("1,234.5")` | `1234.5` | `#VALUE!` | `LO-separators` | LO fails with one argument on a text that holds `.` or `,`, and with separators longer than one character | p2 c91 |
| numbervalue-11 | `_xlfn.NUMBERVALUE("",".",",")` | `0.0` | `#VALUE!` | `LO-numbervalue-empty` | LO gives #VALUE! for the empty text; Microsoft's page gives 0 | p4 dry1 |
| unichar-1 | `_xlfn.UNICHAR(0)` | `#VALUE!` | `"_x0000_"` | `LO-unichar` | LO writes 0 and surrogates | p2 c141 |
| unichar-6 | `_xlfn.UNICHAR(55296)` | `#N/A` | `""` | `LO-unichar` | LO writes 0 and surrogates | p2 c152 |
| unichar-7 | `_xlfn.UNICHAR(57343)` | `#N/A` | `"?"` | `LO-unichar` | LO writes 0 and surrogates | p2 c153 |
| unicode-5 | `_xlfn.UNICODE(TRUE)` | `84.0` | `49.0` | `LO-boolean-text` | LO writes TRUE as 1 in a text | p2 c170 |
| minifs-2 | `_xlfn.MINIFS(#2:2.5,#1:1.5,">0")` | `7.0` | `1.0` | `LO-boolean-cell` | LO counts a boolean cell as a number | p2 c178 |
| xmatch-4 | `_xlfn.XMATCH(3,3)` | `1.0` | `#VALUE!` | `LO-xmatch-value` | LO refuses a written value as the lookup line | p2 c262 |
| xmatch-8 | `_xlfn.XMATCH("",#1:1.5,2)` | `3.0` | `#N/A` | `LO-empty-text-cell` | LO reads a cell holding the empty text as empty | p2 c266 |
| isformula-3 | `_xlfn.ISFORMULA(5)` | `#VALUE!` | `FALSE` | `LO-isformula-value` | LO gives FALSE for a value that is no reference | p2 c276 |
| isformula-6 | `_xlfn.ISFORMULA(IF(TRUE,5))` | `#VALUE!` | `FALSE` | `LO-isformula-value` | LO gives FALSE for a value that is no reference | p4 dry1 |
| stdev-s-3 | `_xlfn.STDEV.S(TRUE,"3",5)` | `2.0` | `#VALUE!` | `LO-direct-argument` | LO refuses a numeric or logical text written as an argument | p3 c3 |
| stdev-s-5 | `_xlfn.STDEV.S(#1:1.5)` | `#DIV/0!` | `4.24264068711929` | `LO-boolean-cell` | LO counts a boolean cell as a number | p3 c5 |
| mode-sngl-2 | `_xlfn.MODE.SNGL(#1:1.5)` | `#N/A` | `#VALUE!` | `LO-error-kind` | LO gives #VALUE! for the documented error | p3 c18 |
| mode-sngl-4 | `_xlfn.MODE.SNGL(1,1,)` | `#VALUE!` | `1.0` | `LO-empty-argument` | LO passes over an argument written empty | p3 c20 |
| mode-sngl-5 | `_xlfn.MODE.SNGL(#1:1.5)` | `#N/A` | `#VALUE!` | `LO-error-kind` | LO gives #VALUE! for the documented error | p3 c21 |
| mode-sngl-6 | `_xlfn.MODE.SNGL("2",2)` | `2.0` | `#VALUE!` | `LO-direct-argument` | LO refuses a numeric or logical text written as an argument | p3 c22 |
| percentile-inc-2 | `_xlfn.PERCENTILE.INC(#1:1.5,1.1)` | `#NUM!` | `#VALUE!` | `LO-error-kind` | LO gives #VALUE! for the documented error | p3 c25 |
| percentile-inc-4 | `_xlfn.PERCENTILE.INC(#1:1.5,0.5)` | `#NUM!` | `#VALUE!` | `LO-error-kind` | LO gives #VALUE! for the documented error | p3 c27 |
| percentile-inc-6 | `_xlfn.PERCENTILE.INC(#1:1.3,2)` | `#DIV/0!` | `#VALUE!` | `LO-error-order` | LO judges the other argument's error first | p3 c29 |
| quartile-inc-3 | `_xlfn.QUARTILE.INC(#1:1.5,-0.5)` | `1.0` | `#VALUE!` | `LO-quart-negative` | LO refuses a quart between -1 and 0; it truncates to 0 here | p3 c33 |
| quartile-inc-5 | `_xlfn.QUARTILE.INC(#1:1.5,5)` | `#NUM!` | `#VALUE!` | `LO-error-kind` | LO gives #VALUE! for the documented error | p3 c35 |
| quartile-inc-6 | `_xlfn.QUARTILE.INC(#1:1.5,1)` | `#NUM!` | `#VALUE!` | `LO-error-kind` | LO gives #VALUE! for the documented error | p3 c36 |
| rank-eq-6 | `_xlfn.RANK.EQ(5,5)` | `#VALUE!` | `1.0` | `LO-rank-value` | LO takes a written value as the list | p3 c42 |
| rank-avg-8 | `_xlfn.RANK.AVG(5,5)` | `#VALUE!` | `1.0` | `LO-rank-value` | LO takes a written value as the list | p3 c53 |
| covariance-p-2 | `_xlfn.COVARIANCE.P(#1:1.5,#2:2.4)` | `#N/A` | `#VALUE!` | `LO-error-kind` | LO gives #VALUE! for the documented error | p3 c55 |
| covariance-p-5 | `_xlfn.COVARIANCE.P(#2:2.5,#1:1.5)` | `#DIV/0!` | `#VALUE!` | `LO-error-kind` | LO gives #VALUE! for the documented error | p3 c58 |
| covariance-s-2 | `_xlfn.COVARIANCE.S(3,4)` | `#DIV/0!` | `#VALUE!` | `LO-error-kind` | LO gives #VALUE! for the documented error | p3 c65 |
| covariance-s-3 | `_xlfn.COVARIANCE.S(#2:2.5,#1:1.5)` | `#DIV/0!` | `#VALUE!` | `LO-error-kind` | LO gives #VALUE! for the documented error | p3 c66 |
| covariance-s-5 | `_xlfn.COVARIANCE.S(#1:1.5,#2:2.4)` | `#N/A` | `#VALUE!` | `LO-error-kind` | LO gives #VALUE! for the documented error | p3 c68 |
| isoweeknum-6 | `_xlfn.ISOWEEKNUM(-1)` | `#NUM!` | `52.0` | `LO-date-range` | LO computes past the system's days | p3 c148 |
| isoweeknum-8 | `_xlfn.ISOWEEKNUM(2958466)` | `#NUM!` | `52.0` | `LO-date-range` | LO computes past the system's days | p3 c150 |
| days-5 | `_xlfn.DAYS(-1,3)` | `#NUM!` | `-4.0` | `LO-date-range` | LO computes past the system's days | p3 c163 |
| days-6 | `_xlfn.DAYS(2958466,3)` | `#NUM!` | `2958463.0` | `LO-date-range` | LO computes past the system's days | p3 c165 |
| networkdays-intl-20 | `NETWORKDAYS.INTL(-1,5)` | `#NUM!` | `#VALUE!` | `LO-error-kind` | LO gives #VALUE! for the documented error | p3 c199 |
| networkdays-intl-21 | `NETWORKDAYS.INTL(1,2958466)` | `#NUM!` | `2113190.0` | `LO-date-range` | LO computes past the system's days | p3 c200 |
| workday-intl-1 | `WORKDAY.INTL(DATE(2012,1,1),30,0)` | `#NUM!` | `#VALUE!` | `LO-error-kind` | LO gives #VALUE! for the documented error | p3 c208 |
| workday-intl-18 | `WORKDAY.INTL(3,-10)` | `#NUM!` | `4294967285.0` | `LO-date-range` | LO computes past the system's days | p3 c228 |
| workday-intl-19 | `WORKDAY.INTL(-1,3)` | `#NUM!` | `#VALUE!` | `LO-error-kind` | LO gives #VALUE! for the documented error | p3 c229 |
| workday-intl-20 | `WORKDAY.INTL(2958465,3)` | `#NUM!` | `2958470.0` | `LO-date-range` | LO computes past the system's days | p3 c230 |
| workday-intl-22 | `WORKDAY.INTL(DATE(2012,1,1),1,1,-5)` | `#NUM!` | `40910.0` | `LO-date-range` | LO computes past the system's days | p3 c233 |

51 cases.
