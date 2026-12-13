# Milestone 11 part 4 P2: text, PMT and SLOPE

Spec: `specs/0064-calc-functions-second-set.md`, "Text and the rest
(P2)", read with planning's rulings E and F (in the spec at the doc
commit) and rulings G, H and I. Rulings G to I were given 2026-12-13 by
message and drafted outside the tree, so the tree stayed clean for the
runs.

| Role | Commit | Subject |
|---|---|---|
| base (main, pushed) | 30b779d | M11 part 3 close-out: commit planning docs (0063 rulings M to T, P4 verification; ROADMAP) |
| part 4 P1's record (local) | 9813bee | M11 part 4 P1 record: run log, outputs, two dry runs and drivers, check |
| doc (ruling F 1) | cef8410 | M11 part 4 P2: commit planning docs (0064 rulings B to F, P1 verification; ROADMAP) |
| rulings E 1 and D 3 (F 2) | 4a1a758 | M11 part 4 P2: what rulings E 1 and D 3 owe (boolean tests, comment, rename) |
| numfmt (F 3) | 7868301 | M11 part 4 P2: emend feature numfmt, the autofit renderer as one call |
| ruling F 7 | 371623c | M11 part 4 P2: a date text read as a number (ruling F 7) |
| the nine functions (F 4 to F 8) | 58cbe2b | M11 part 4 P2: LEFT, LEN, LOWER, UPPER, TRIM, VALUE, TEXT, PMT, SLOPE |
| ruling G 1 | d476e49 | M11 part 4 P2: a scaled number to 15 digits before its places (ruling G 1) |
| ruling G 2 to 4 | 3bfccd6 | M11 part 4 P2: TEXT's date guard as the renderer reads a code (ruling G 2 to 4) |
| ruling H | 2ef3b92 | M11 part 4 P2: TEXT's lines by the serial as well, a comma after the point (ruling H) |

The subjects are copied from `git log -1 --format=%s`.

- The doc commit holds specs/0064 and ROADMAP.md alone. Their sha256s
  equal the brief's (run.log line 980).
- The commit of rulings E 1 and D 3 changes the dates tests alone: three
  tests of a boolean read as a number by `EDATE`, `EOMONTH` and
  `NETWORKDAYS`, the stale comment above the union case, and the refusal
  test renamed `datevalue_refuses_a_text_excel_may_read_as_a_date`.
- The numfmt commit changes `crates/emend` alone. The renderer's file
  moves from `src/autofit/format.rs` to `src/numfmt/format.rs` as the same
  blob (run.log line 998). autofit.rs changes in one line (line 1003). The
  feature `numfmt` turns on `dates`, and `autofit` turns on `numfmt` (line
  1008). `numfmt.rs` makes one item public, `render(code, value, epoch)`
  (line 1012).
- The ruling F 7 commit changes `crates/emend-calc` alone.
- The nine functions' commit changes `crates/emend-calc` and one test in
  `tools/calc-survey/src/compare/tests.rs`. `LEFT(1)` was that test's
  example of a function of the 52 not yet implemented; with all 52
  implemented it is now `LEFT(1,2,3)`, refused by its count. Planning
  accepted this (ruling G 6).
- The ruling G 1 commit changes the renderer's file alone; the G 2 to 4
  and H commits change `text.rs` and its tests alone.
- The H commit's message has a body line that begins `it: `. It is not in
  the last paragraph, so git reads no trailer from it; planning left it
  as recorded (ruling I 2).
- run.log's commits section (lines 949 to 1135) checks every point above.

## Files

| File | What it holds | sha256 |
|---|---|---|
| run.log | the logged run at 2ef3b92 | 9b2262b99145c09df9db3a17e73d01fd6da0f79308fe64ff1089741d1c06ebc6 |
| compare.txt | calc-survey --compare's output | fb4c74ad6cdb8de33e202d70105e9844f368458522e68e5b936bd99925e237be |
| proof.txt | calc-survey --proof's output | fba4668d1c76bb6b60a929dda0954b5f7b98531579243f9110f51dc2704194ca |
| m11p4-p2-run.sh | the driver of dry3 and of the logged run | 2781a18574e03d15c6d991851404ede6f097eb90479e46b8184cf18644c48008 |
| m11p4-p2-run-dry1.sh | the driver of dry1 | 2741060817200e6b7b3915557530d93c7ced0e2ed8845e884be941e33de8de57 |
| m11p4-p2-run-dry2.sh | the driver of dry2 | 55d8bc381ee623bbc36c669ec06dad7f8311626364782a24b4fa49d889f3e024 |
| dry1-run.log | dry1 at 58cbe2b | 010553cbe1cc807311d3ef1ccf822cb5ef13b3ffe72cf761c060c49cb3d831fe |
| dry2-run.log | dry2 at 3bfccd6 | 693d3bae665c35020ad0bbe08f5999d22ac8c26675ced0fd678a1348da131813 |
| dry3-run.log | dry3 at 2ef3b92 | f1efc83f15a402d2d9d759683fab7e731f844424d1afe6e1f7573be4f56340d3 |
| independent-check-1.md | the independent check's answer, verbatim | (named in the commit message) |

run.log, compare.txt and proof.txt are the files the logged run wrote,
copied unchanged. Each driver's sha256 is at line 12 of its log, and the
driver's text follows from line 14.

The drivers:

- **dry1:** part 4 P1's driver f5feb414 changed as ruling F 11 says. It
  has its constants, the five-commit chain to 9813bee (base 30b779d), the
  head comment corrected (ruling E 2), the checks of the numfmt move, the
  autofit and numfmt test set, the three-key comparison check of F 9 with
  a FINDING on any difference in the rest, more i686 consumer runs, and
  numfmt's size over a build with `dates` alone (F 10).
- **dry2:** dry1's driver with two size labels corrected (they named part
  3 P4's record for part 4 P1's figures). The chain takes the two G
  commits, and the counts follow G 1's test (autofit and numfmt 40,
  numfmt 13). A copy with only the two labels corrected was sent to
  planning for a logged run that ruling G withheld; it never ran and is
  not recorded (its sha256 is in that message, not in a file here).
- **dry3 and the logged run:** dry2's driver with the numfmt check's
  stale label corrected. The chain takes the H commit, and the counts
  follow H's test (emend-calc 159, text 13).

## The logged run

run.log has 2677 lines and ran from 16:15:15Z to 16:26:48Z (lines 2 and
2666). It reports 233 checks and controls as expected, 0 not, 0 FINDING,
STOP 0 and script exit status 0 (lines 2662 to 2676), and 0 home paths
(line 2677).

- **Gate:** PASS for each of its nine steps (lines 1138 to 1146).
- **Tests:** each set passes on the host and on i686-unknown-linux-musl.

  | set | count | lines |
  |---|---|---|
  | lexer | 27 | 1187, 1224 |
  | repair | 31 | 1264, 1304 |
  | autofit and numfmt | 40 | 1354, 1404 |
  | emend-calc | 159 | 1574, 1744 |
  | calc-survey | 66 | 1822, 1900 |
  | ref-survey | 31 | 1942, 1984 |

  The lexer's set skips `refs::repair::`, so the repair tests run once
  (line 2081).
- **emend-calc by module** (lines 1985 to 1995): parser 17, eval 35,
  aggregate 14, area 7, criteria 8, dates 27, functions 15, lookup 9,
  numeric 4, text 13, value 10.
- **emend by module** (lines 1996 and 1997): autofit 27; numfmt 13, the
  renderer's twelve and G 1's.
- **Dependencies:** emend-calc depends on emend with `refs`, `dates` and
  `numfmt` alone (line 1070). The files of `crates/emend` changed in the
  range are the numfmt commit's alone (line 1078); G 1 changes one of them.
- **Classes and functions:** `Class::ALL` holds 15 classes, the last
  `format_code_not_read` (lines 1127 and 1131); the function table holds
  52 (line 1132).
- **Proof:** proof.txt is the same bytes as
  `records/logs/m11p1-p2/proof.txt` (line 2136).
- **Comparison:** compare.txt has 1120 lines, sha256 fb4c74ad (line 2143).
  - The 24 lines of the three new classes' keys each hold 0 (lines 2171
    to 2194; the count 24:0 is line 2195 and the check line 2196).
  - With those lines removed, the rest is the same bytes as
    `records/logs/m11p3-p4/compare.txt` (line 2199; ruling F 9). The date
    text rule of F 7 changed no part 2 or first-set cell.
- **Core budget:** 456360, unchanged (lines 2272 and 2273).
- **i686 consumers** (lines 2474 to 2514 and 2653):
  - `TEXT(45000,"yyyy-mm-dd")&LEN("abc")` gives 2023-03-153;
  - `VALUE("2020-01-15")+PMT(0,4,100)` gives 43820;
  - `TEXT(1,"[Red]0")` is refused as `format_code_not_read`;
  - `"1/2/2020"*1` is refused as `date_text_not_read` at byte 10, the
    operator;
  - the numfmt consumer writes 45000 under `dddd, mmmm d, yyyy` as
    Wednesday, March 15, 2023.

dry3's compare.txt and dry1's and dry2's are the same bytes as the
logged run's.

## Size

At 2ef3b92, i686 section bytes for information (run.log lines 2515 to
2518 and 2654):

| figure | bytes | part 4 P1's record | change |
|---|---|---|---|
| the parser | 24052 | 24052 | 0 |
| the evaluator | 186334 | 137858 | +48476 |
| emend-calc over emend with refs alone (eval consumer less lexer consumer) | 210386 | 161910 | +48476 |
| numfmt over a build with dates alone | 52528 | | |

## The new refusal class

`format_code_not_read`: a call of `TEXT` whose code, or whose value
under the code, is one where the renderer's text is not the text Excel's
`TEXT` gives (decision 1, ruling F 4). It is the last of the one list,
`Class::ALL`.

## F 4: where the renderer is not Excel's TEXT, as the code now stands

The renderer (`crates/emend/src/numfmt/format.rs`) was read whole. Each
place, and what `TEXT` does:

1. `_x` is written as the character `x`; Excel writes a space its width.
   A `_` outside quotes is refused.
2. `*x` (a fill) is dropped. A `*` outside quotes is refused.
3. A colour is dropped, a locale is dropped (names stay English), and a
   currency bracket writes its symbol; a condition and an elapsed time are
   not followed. Any bracket outside quotes is refused.
4. The classes the renderer does not render (scientific, fraction, text,
   General with more, any other) give none, which is refused.
5. A date or time code with a serial the renderer writes as General, or
   whose calendar date is not Excel's, is refused. The serial is tested
   both as it is and rounded to the second (rulings G 3 and H 1). It is
   refused when:
   - it is below 0;
   - it is from the day after the last (2958465 in the 1900 system,
     2957003 in the 1904 system);
   - in the 1900 system the code has a date field and the serial is below
     61 (serial 60, day 0, and the day of the week before 1900-03-01).
   A field of a date is a run of `y` or `d`, or a run of `m` that is not
   minutes by the renderer's rule: an hour field before it or a seconds
   field after it, literals aside (ruling G 2).
6. A date or time code of more than one section is refused (ruling G 4).
7. A number is rounded to 15 significant digits before a number code
   writes it. The renderer also rounds every magnitude, after any scaling
   by `%` or a scaling comma, to 15 digits before the code's places, so
   0.285 under `0%` is 29% (ruling G 1). A written output with more than
   15 significant digits is refused; every ASCII digit after the leading
   zeros counts, so digits in a literal count too.
8. A number code with a comma after the decimal point outside quotes is
   refused: Excel scales by it and the renderer writes it (ruling H 2).
9. A text that reads as no number or date is written as itself, except
   under a code with `@` or four sections, which is refused. A text the
   date reader does not read is refused as `date_text_not_read`, not
   written (`TEXT("1/2/2020","0")`).

## F 7: where a text is read as a number

One reader, `eval::number`, reads a number first and then a date by
`dates::text_to_date` in the caller's date system. A serial is the
number, a text not read is refused as `date_text_not_read`, and anything
else is `#VALUE!`. An aggregate over an area still skips texts.

- **eval.rs:** the prefix minus, `%`, the arithmetic operators and
  `CHOOSE`'s index. Each refusal is at the operator or the name. The
  comparisons and `&` read nothing as a number.
- **functions.rs:** `ABS`, `MOD`, `ROUND`.
- **aggregate.rs:** a text written as an argument of `SUM`, `AVERAGE`,
  `MIN`, `MAX` and `SUBTOTAL`'s forms; `LARGE`'s k and a value in its
  place; `RANK`'s number and order; `SUBTOTAL`'s function number.
- **lookup.rs:** `INDEX`'s row, column and area numbers, `VLOOKUP`'s
  column, `OFFSET`'s four numbers, and `MATCH`'s type.
- **dates.rs:** every date function's number arguments, `NETWORKDAYS`'s
  start and end, and a holiday given as one value.
- **New:** `VALUE`, `PMT`'s arguments, `LEFT`'s count and `TEXT`'s value.

A text of two groups of digits such as `1,000` in arithmetic was
`#VALUE!` in part 2 and is now refused (ruling C 1); planning accepted
this (ruling G 6).

## Rules marked [C] for part 6's Excel check

Each is a rule chosen where Excel's behaviour was not certain, written
in the module documents under "Choices".

`crates/emend-calc/src/eval/text.rs`:

1. `LEFT` whose count ends inside a surrogate pair gives the text before
   the pair.
2. `VALUE` of a boolean is `#VALUE!`, and of an empty value 0.
3. `TEXT` of a text that reads as a number or a date writes that number.
   - A text that reads as neither is written as itself, but under a code
     with `@` or four sections it is refused.
   - A boolean gives its name.
   - An empty value is 0, written by the code.
4. `TEXT` rounds a number to 15 significant digits before a number code.
   General writes at most 11 characters.
5. `TEXT`'s date field, as F 4 item 5 above.

`crates/emend-calc/src/eval/numeric.rs`:

1. `PMT` with 0 periods is `#NUM!` at any rate, and a result that is not
   a finite number is `#NUM!`.
2. `PMT`'s type is 0 when it reads as 0, and 1 otherwise.
3. `SLOPE` over two arguments of different shapes with as many cells
   pairs them by place, row by row. An argument left out is an empty
   array of one.

Rules not marked [C]:

- **SLOPE:** a pair with a text, a boolean or an empty cell is skipped.
  Different numbers of cells give `#N/A`. No pair, or x values that are
  all equal, give `#DIV/0!`. The first error by place is the result, ys
  before xs. Both arguments fall under the array-argument rule.
- **TRIM** takes the space character U+0020 alone.
- **LOWER and UPPER** use Rust's Unicode case mapping.
- **LEFT and LEN** count UTF-16 code units.

Added to part 6's Excel list by ruling G 6:

- `TEXT` with General at 11 characters;
- `TEXT` with an empty code;
- a date code within half a second of midnight;
- the `PMT` and `SLOPE` choices above.

## Notes P3 carries

- **Criteria date texts:** a criterion text that is a date
  (`COUNTIF(A:A,"1/1/2020")`) still compares as text. P3 counts the
  corpus's criteria operands by the reader's outcome (number, serial, not
  read, no date), by producer, counts only, and the rule is decided from
  those counts (ruling G 5).
- **Currency and parentheses:** a text with a currency sign or with
  parentheses around a number stays `#VALUE!` in arithmetic (part 2's
  documented rule). It joins P3's list of limits for the close (ruling
  G 5).
- **Autofit:** the renderer writes a comma after the decimal point
  instead of scaling by it. This is a note for autofit; the renderer is
  not changed in part 4 (ruling H 2).
- **For P3's first code commit:** one doc comment line in `text.rs` (the
  G 3 and H 1 sentence) runs past the file's width and is to be wrapped
  (ruling I 5).

## The dry runs

Three dry runs ran. Each after the first followed a named fix to a defect
that planning's reading found (rulings G and H), as in P1; planning
accepted this (ruling I 3).

- **dry1:** at 58cbe2b with driver 27410608. 2616 lines; 224 as expected,
  0 not, 0 FINDING, exit 0 (dry1-run.log lines 2601 to 2615). Planning
  then found three defects (ruling G):
  - the renderer's percent and thousands scaling, fixed by d476e49;
  - TEXT's date-field test, fixed by 3bfccd6;
  - the last half second, fixed by 3bfccd6.
  Ruling G also refused a date code of more than one section (3bfccd6).
  Writing G 1's test, the implementing session found the renderer's comma
  after the point and reported it to planning by message; ruling H 2
  answers it.
- **dry2:** at 3bfccd6 with driver 55d8bc38. 2654 lines; 230 as expected,
  0 not, 0 FINDING, exit 0 (dry2-run.log lines 2639 to 2653). Planning
  then found that its own G 3 missed a seconds fraction finer than the
  second, and took option (a) for the comma (ruling H). Both are fixed by
  2ef3b92.
- **dry3:** at 2ef3b92 with driver 2781a185. 2677 lines; 233 as expected,
  0 not, 0 FINDING, exit 0 (dry3-run.log lines 2662 to 2676). Planning
  gave its word in ruling I.

run.log differs from dry3-run.log only in these:

- the timestamps;
- the free space;
- the build and test times;
- the order of test and compile lines;
- the size of the run's target directory.

## The independent check

A fresh agent was given only these:

- specs/0064 as committed;
- rulings G, H and I as their messages give them;
- the eight commits' diffs and stats (cef8410 to 2ef3b92);
- part 3 P4's compare.txt;
- run.log and the three dry logs;
- compare.txt, proof.txt and the three drivers;
- this README as a draft.

It answered the three questions of CLAUDE.md. Its answer is
independent-check-1.md, verbatim. Its README points (the count of
commits it was given, proof.txt, the unrun driver's hash, the comma
finding's source, and the wording of F 4 items 7 and 9) were fixed in
this README before the commit. G 1's commit message says the scaled
magnitude; the code rounds every magnitude, as item 7 now says. Its
points on the code and the driver are open for planning:

- a second doc line past the width, in eval.rs (the `ArrayArgument`
  doc, 82 columns), beside the text.rs line of ruling I 5;
- a short wrapped line ("the nine of") in functions.rs's module doc;
- the driver's head comment still counts five commits (lines 4 to 9) and
  line 48 runs past the comment width;
- the driver's non-ASCII scan still exempts the renderer's file as moved
  unchanged, so G 1's added lines were not scanned by the run (the check
  found all eight diffs ASCII);
- an observation for part 6: `PMT(0.1,3,100)`'s test pins
  -40.2114803625377, where the exact value's 15th digit is 8.
