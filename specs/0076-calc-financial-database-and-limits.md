# 0076: Milestone 14 part 3, financial, database and the limits

Status: written 2026-12-29 under the milestone's decisions (the
maintainer, in the planning session: 2026-12-27 the scope, the
proof and release, and the lists of 102 by name; 2026-12-28
decision 5, the crate's own routines).
Follows `specs/0075-calc-math-and-statistics.md`.

Part 3 gives `emend-calc` the last 24 functions of the
milestone's lists, moves the functions that still call the
platform's math routines to the crate's own, and fixes the
limits of 0.4.0 the milestone names.

## Goal

1. Move `EXP`, `LN`, `LOG`, `LOG10`, `POWER`, the operator `^`
   and the nine financial functions of 0.4.0 to routines of the
   crate, so that both targets give the same bits (decision 5).
2. Implement the 24 functions.
3. Fix the limits: a text that is a time, and three forms of
   `INDIRECT`.
4. Prove each against a second implementation: a generated,
   fictional workbook of cases, calculated by the pinned
   LibreOffice image, compared with `emend-calc`'s values.
5. Measure the size.

Part 3 releases nothing. The Excel check of these functions is
part 4's. Planning writes the changelog's sentences when a phase
that changes published behaviour is verified, as it did for
`specs/0075` P2.

## Facts at drafting

- Part 2 is pushed: origin `main` at e7eda0b, `ci` 52551364870
  and `msrv` 52551364892 success, the tag `v0.4.0` unchanged at
  c819ec8 (read by planning 2026-12-29). The doc commit 3440d0c
  is local.
- `emend-calc` computes 219 function names. Its code last
  changed at dcd7f33. Tests: 516 on both targets
  (`records/logs/m14p2-p2/README.md`).
- Its size grew by 32232 and 29288 section bytes over 39461a2
  (`records/logs/m14p2-p3/README.md`). The core's budget is
  420120.
- The platform's routines still called outside the tests, read
  by planning at 3440d0c: `exp`, `ln`, `log10`, `log2`, `powf`,
  `ln_1p` and `exp_m1`, in `eval.rs` (the operator `^`),
  `eval/math.rs` and `eval/financial.rs`. `sqrt` is also
  called; it is not part of decision 5 and its claim is part
  4's (`specs/0075`, the SSE2 question).
- `eval/precise.rs` holds an exponential and a logarithm in
  pairs of doubles, written for the hyperbolic functions
  (`specs/0075` P1).
- The Excel answers held for the functions goal 1 moves are in
  `records/excel-check-m11-2026-12-16.md` and
  `records/excel-check-m12-2026-12-24.md` with their check
  files.
- The host's drive had 45692 MiB free at the last reading. The
  drivers refuse below 42000 MiB (`specs/0075` ruling Q 5).

## The 24

- Financial (11): `SLN`, `SYD`, `DB`, `DDB`, `EFFECT`,
  `NOMINAL`, `CUMIPMT`, `CUMPRINC`, `ISPMT`, `MIRR`, `XNPV`.
- Database (7): `DCOUNTA`, `DGET`, `DPRODUCT`, `DSTDEV`,
  `DSTDEVP`, `DVAR`, `DVARP`.
- Information and reference (4): `TYPE`, `ERROR.TYPE`, `ISREF`,
  `AREAS`.
- Text (2): `FIXED`, `DOLLAR`.

With them `emend-calc` computes 243 names.

## What carries from parts 1 and 2

These hold in every phase, and each design note says how it
meets them:

- A function follows the rules the 219 follow: the coercion of
  `specs/0062`, the array-argument rule of `specs/0063` ruling
  I, an error argument returned, a refusal under a counted class
  where a rule is not implemented. A function that departs from
  one of these by its nature (`TYPE` and `ERROR.TYPE` read an
  error, `ISREF` and `AREAS` read a reference) is named in the
  note with the departure.
- A rule Microsoft's page states is marked as stated, with the
  page's title and the sentence. An example on the page is not a
  rule. A rule the page does not state is a choice: it gets a
  tagged case in P5 and goes to part 4's Excel check.
- The aim is the value Excel gives (`specs/0075` ruling L 1).
  Where an Excel answer is held in the records, the note cites
  it and the code follows it.
- Every reader and caller of a function the phase changes is
  named in the note and in the stop report, with what it does
  after the change.
- A sentence that a rule has a test names the test. For each new
  argument place, each new check and each argument limit the
  driver changes the rule in a copy and shows the named test
  fail. A stop report names the test that fails without each
  rule.
- A behaviour of `recalculate` is proved by a test of
  `recalculate`: each of the 24 computed and written, and fed by
  an edit in an argument.
- A claim that older behaviour is unchanged names the test or
  the corpus count that shows it. The driver compares the five
  older case files, `0068` to `0075`, at e7eda0b and at the code
  commit. In P1 a value that moves is listed with both values.
- Code is not removed on the strength of a sample (`specs/0075`
  ruling H). A note that keeps or drops a step for a
  mathematical reason works the reason for the alternative too.
- The inputs a numeric routine is checked on include whole
  numbers, numbers of two decimals, results that are exactly 0
  and both ends of the doubles, beside random draws.
- A count that goes into a note or a report comes from a command
  that leaves out comment and header lines.
- Every corpus run follows `specs/0073` ruling A 1: the tools
  read copies outside the tree, and the driver checks the corpus
  against its manifest before and after and stops on a
  difference.
- The driver keeps its temporary files under the run's own
  directory. A log writes `<drive>` for the mount point of the
  host's drive (`specs/0075` ruling T 3).
- Before the word for a logged run the session lists every
  branch the phase adds, with the test that holds it.

## The crate's own routines (P1)

A code commit of its own, before any of the 24.

- `EXP`, `LN`, `LOG`, `LOG10`, `POWER` and `^` are computed by
  routines of the crate. So are `PV`, `FV`, `PMT`, `NPER`,
  `IPMT`, `PPMT`, `NPV`, `IRR` and `RATE`. After the commit no
  code outside the tests calls `exp`, `ln`, `log10`, `log2`,
  `powf`, `powi`, `ln_1p`, `exp_m1` or `cbrt` of the platform.
  The driver greps for them and stops on a hit.
- The routines use no `unsafe`, no 128-bit integer and no
  dependency, as `eval/precise.rs` does.
- The same bits on both targets. A test holds the bits of each
  function for a list of inputs, and the same test passes on the
  host and on i686 musl.
- How close. The note gives, for each function, the count of
  inputs whose result is the double nearest the exact value, by
  a second computation outside the tree, and the largest error
  of the rest in units of the last place. It states the bound
  it claims and works it.
- Results a double holds exactly are exact: a whole number to a
  whole power (`2^10`, `10^15`, `(-3)^3`), a whole power of 10
  under `LOG10`, a whole power of 2 under `LOG(x,2)`, `EXP(0)`,
  `LN(1)`, `x^1`, `x^0.5` where the root is exact, `x^-1` as the
  division gives it. The note lists these and adds any it finds.
- Every rule of 0.4.0 for these functions stays: the errors of
  `LN`, `LOG` and `LOG10` at and below 0, `LOG`'s base rules,
  `0^0`, a negative number to a power that is not whole, a
  result that is not finite, `^` on the right before the left.
  The note lists each rule with its test, and no test of 0.4.0
  is removed or loosened but for a last digit, each listed.
- The financial functions: the note says what each computes
  after the move. `IRR` and `RATE` keep their steps, their
  refusals and the class `iteration_not_settled`; a case that
  settled in 0.4.0 and does not now, or the other way, is a
  finding listed in the stop report.
- Excel's held answers are read again. For every case of these
  functions in the two Excel records, the note and the logged
  run give the count that is Excel's double before and after,
  and the largest relative difference of the rest before and
  after. Doubles are compared, and 15 digits beside them. A case
  that was Excel's double and is not after the move is listed by
  name; planning rules on the list before the logged run.
- Readers: every caller of the moved code is named, the 219's
  among them (`GEOMEAN`, `FISHER`, `SQRTPI`, the hyperbolic
  functions, `TEXT`, anything that raises or takes a
  logarithm), with whether its values move.
- Size: the cost of the move alone, both consumer costs.

Planning writes the changelog's "Changed" sentence for the last
digits from the logged run's record.

## Financial (P2)

The 11, on P1's routines.

- `SLN(cost, salvage, life)`; a life of 0 is `#DIV/0!`.
- `SYD(cost, salvage, life, per)`.
- `DB(cost, salvage, life, period, month)`, the month 12 when
  not given, the rate rounded to three decimals as the page
  states, the first and the last period by the page's formulas.
- `DDB(cost, salvage, life, period, factor)`, the factor 2 when
  not given, the depreciation never taking the value below the
  salvage.
- `EFFECT(nominal, npery)` and `NOMINAL(effect, npery)`, the
  count truncated.
- `CUMIPMT` and `CUMPRINC(rate, nper, pv, start, end, type)`.
  The note says whether each sums `IPMT`'s and `PPMT`'s values
  or uses a closed form, and why its last digits are the better
  of the two.
- `ISPMT(rate, per, nper, pv)`.
- `MIRR(values, finance_rate, reinvest_rate)`, the values read
  as `IRR` reads them.
- `XNPV(rate, values, dates)`, the dates truncated, the days
  counted from the first date.
- For each function the note gives every `#NUM!`, `#DIV/0!` and
  `#VALUE!` case with the page's sentence, or marks it a choice.
  It states which arguments are truncated and which are not, and
  what a period that is not whole gives in `SYD`, `DB`, `DDB`
  and `ISPMT`.
- No function iterates. A result that is not finite is `#NUM!`.
- Tests on both targets: each function, each argument rule, each
  error it returns, and the page's own examples to the digits
  the page prints.

## Database, information and text (P3)

The 13.

- `DCOUNTA`, `DGET`, `DPRODUCT`, `DSTDEV`, `DSTDEVP`, `DVAR` and
  `DVARP` read the database, the field and the criteria as the
  five of 0.4.0 do (`eval/database.rs`), with the same refusals.
  `DGET` gives `#VALUE!` for no record and `#NUM!` for more than
  one. The four of variance use the sums `VAR` uses since ec8b926.
  The note states, for each of the seven, the field left out or
  empty, a record whose field is a text, a logical, empty or an
  error, and too few numbers.
- `TYPE` gives 1 for a number, 2 for a text, 4 for a logical, 16
  for an error and 64 for an array. The note states what an
  empty cell, a reference to an area and a refused argument
  give.
- `ERROR.TYPE` gives 1 to 7 for `#NULL!`, `#DIV/0!`, `#VALUE!`,
  `#REF!`, `#NAME?`, `#NUM!` and `#N/A`, and `#N/A` for a value
  that is no error. The note states how its name is stored and
  read.
- `ISREF` and `AREAS` read their argument as a reference. The
  note states what each gives for a name, a table reference, an
  `INDIRECT` or `OFFSET` call, a reference to a sheet the
  workbook does not have, and references joined by a comma,
  which the evaluator refuses today as `union_operator`.
- The graph: the note says which cells each of the four of
  information and reference depends on, and a test of
  `recalculate` shows an edit that changes the result reaches
  it. `specs/0074` ruling I's fault is the precedent.
- `FIXED(number, decimals, no_commas)` and `DOLLAR(number,
  decimals)` round as `ROUND` does, the decimals 2 when not
  given, negative decimals to the left of the point. The note
  states the largest count of decimals, the form of a negative
  number, and the currency symbol `DOLLAR` writes, which in
  Excel is the machine's: the choice is stated as a limit.
- Tests on both targets, as P2.

## The limits (P4)

Each is a refusal of 0.4.0 where Excel gave a value or an error
(`docs/calculation.md`, "Limits the 0.4.0 Excel check leaves").

- A text that is a time. `HOUR` of a text that is a time gives
  the hour, as Excel gave 10 for `10:30`. `TIMEVALUE` reads
  `24:00` and `10:60` as Excel did, 0 and the time 11:00. The
  note states the forms read after the change, the largest
  hour, minute and second each form takes, and what stays
  refused under `date_text_not_read`. `MINUTE` and `SECOND`
  share `HOUR`'s reader: the note says what they give, and they
  follow `HOUR` unless the note shows a reason.
- Other readers of a text as a number (arithmetic, `VALUE`, the
  comparison of `specs/0062`) are named with what each does
  after the change. A reader whose value moves beyond the four
  functions above stops the phase for planning's ruling.
- `INDIRECT` to a sheet the workbook does not have, to another
  workbook, and to two references joined by a comma gives
  `#REF!`, as Excel gave. A reference written in a formula to
  such a sheet stays refused.
- `INDIRECT` in the R1C1 style: a second argument that is
  `FALSE` reads the text as `R1C1`, absolute and relative to the
  formula's cell, with a sheet name before it. Excel gave 0 for
  the cases held in the record; the note quotes them and says
  why each is 0. The note states an empty cell as the second
  argument, the forms read (`R`, `C`, `R[1]C[-1]`, `R2`, `C3`, a
  range of two), a row or column outside the sheet, and what
  stays refused. The class `reference_style_not_read` goes when
  nothing is refused under it, and the count of classes is then
  21; the documents' sentence is part 4's.
- The graph: `INDIRECT` in the R1C1 style is fed as `INDIRECT`
  is today, shown by a test of `recalculate`.
- Tests on both targets: each form, each error, each case that
  stays refused.

## The reference run and the size (P5)

As `specs/0075` P3, over the 24, the moved functions and the
limits:

- One case file, `tools/calc-survey/cases/0076.txt`, of
  fictional cases: at least five a function, covering each
  argument rule and each error of P2 to P4, with a tagged case
  for each choice; cases of P1's functions at whole numbers,
  two decimals, exact results and both ends of the doubles.
- The pinned LibreOffice image recalculates it; `emend-calc`
  recalculates the same cells; the run counts agree, differ and
  refused by function. For numbers a second reference of exact
  values, made outside the tree, counts the results that are
  the nearest double (`specs/0075` ruling U 1).
- A difference has its cause found. It ends as a fix, or as a
  tagged case for part 4's Excel check. A tag that names a
  LibreOffice cause is used only where Microsoft's page states
  the rule LibreOffice departs from, or a record holds Excel's
  answer for that case; anything else is a choice. No case is
  dropped to make the count agree.
- Controls: a case with a wrong expected value must be counted
  as a difference; the count of cases read equals the count
  written.
- Size: the two consumer costs at e7eda0b and at the last code
  commit, in one run at one path.
- The whole-workbook recalculation over the 39 runs here, once,
  at the last code commit.

## Acceptance

- P1 to P4: the tests pass on both targets; the gate passes;
  `emend-calc` depends on emend alone and holds no `unsafe`; the
  core budget is unchanged at 420120.
- P1: no call of the platform's routines named above outside the
  tests; the bits equal on both targets; the held Excel answers
  counted before and after.
- P5: every difference fixed or tagged for part 4; the table by
  function in the record; the size with its commit.
- The whole-workbook recalculation over the 39 gives the counts
  of the last record that ran it, but for the lines the calls of
  the 24, the moved functions and the fixed limits move, each
  named with its count.

## How each phase runs

As `specs/0075`: a doc commit (rule GN), a design note outside
the tree, planning's word to code, the code, ONE dry run, a stop
report, planning's reading, planning's word, one logged run, the
independent check, the record commit local, STOP. A failed run
needs a named fix before another. A fault in a commit is fixed
by a new commit. A word given by message is handed to the
independent check as a file. The independent check is briefed
with the directories it may read and the corpus directory is
closed to it. The close-out pushes main with no tag.

## Phases

| Phase | Scope | Status |
|---|---|---|
| P1 | the crate's own routines for `EXP`, `LN`, `LOG`, `LOG10`, `POWER`, `^` and the nine financial functions | DONE 2026-12-29 (code d6db3fe to ffe764a; record 633c617, local; tests 533 on both targets; the move takes off 6036 and 6100 section bytes; a fault of `RATE` in 0.4.0 fixed, one left for P4; five logged runs and four checks; `records/logs/m14p3-p1/`; rulings A to I) |
| P2 | financial (11) | DONE 2026-12-30 (code 3addf69 to 9e78794; record 81b9230, local; 230 names; tests 569 on both targets; P2 adds 16476 and 15636 section bytes; a failed dry run, two logged runs and two checks; `MIRR` below a rate of -1 left to P3's first commit; `records/logs/m14p3-p2/`; rulings J to M) |
| P3 | database (7), information and reference (4), text (2) | DONE 2026-12-30 (code 0e35dc6 to 113c8c7; record 9dacff2, local; 243 names; tests 589 on both targets; P3 adds 7880 and 9004 section bytes; `MIRR` below a rate of -1 and `INDIRECT`'s `#REF!` for a sheet not there with it; one logged run and one check; `records/logs/m14p3-p3/`; rulings N to P) |
| P4 | the limits: time texts, `INDIRECT` | DONE 2026-12-30 (code 79be336 to 2f15325; record 97e011c, local; time texts, `INDIRECT` in the R1C1 style, `RATE` near -1, no 0 with a sign; 22 classes; tests 608 on both targets; P4 adds 7024 and 6696 section bytes; one logged run and one check; `records/logs/m14p3-p4/`; rulings Q to S) |
| P5 | the reference run, the size | DONE 2026-12-30 (code da919d9, the fix of `PV`, `FV` and `PMT`; record c3dfea9, local; 650 cases of 48 functions: 404 agree with LibreOffice, 209 differ, 37 refused, none untagged; tests 615 on both targets; the part adds 25012 and 25448 section bytes; a dry run, two logged runs and four checks; faults of 0.4.0 at long terms stated and not fixed; `records/logs/m14p3-p5/`; rulings T to Z) |
| Close | the close-out push, no tag | |

## Out of scope

The Excel check, the documents, the comparison with `ironcalc`
and the release (part 4). `sqrt` and the SSE2 question (part 4).
The limits the maintainer decided on 2026-12-23 stay: the `IRR`
and `RATE` refusals. Array arithmetic, the probability
distributions, `XIRR` and the other names the milestone leaves
out.

## Planning rulings on P1's design note

The note is `<home>/.cache/emend-build/m14p3-p1/design-note.md`,
sha256 ec080d52...c3e611, read in full by planning on
2026-12-29 with the doc commit 4d7661c. Planning read Excel's
answers for log-7, log-9, log-10 and power-10 in
`records/logs/m12p4-excel/round1-results-cases12.txt`; they are
as the note gives them. The note's other figures are a trial's
and are measured again by the driver.

Ruling A:

1. The design is accepted: the routines of section 1, the claim
   of section 2 (the nearest double unless the exact value lies
   within 2^-36 of a unit of the last place from the middle of
   two doubles), the exact results of section 4, the rules and
   tests of section 5. The financial functions carry no bound,
   as the note says; their claim is the same bits on both
   targets.
2. ASK 1, the financial formulas. P1 keeps the formulas of 0.4.0
   on the crate's routines (the note's A). The forms that give
   Excel's double for the 27 held numbers of `PV`, `FV`, `NPV`
   and `NPER` are not taken now, for this reason: Excel was
   never asked these four at a small rate, and there the forms
   give `FV(1E-9,12,-100)` wrong from its eighth digit, where
   Excel kept `PMT`'s digits when asked. A form that fits what
   was asked and is unread where it costs most is not yet
   Excel's value. Part 4's first Excel round asks the four at
   small rates, long terms and terms that are not whole. With
   those answers the question goes to the maintainer, whose
   decision of 2026-12-23 stands until then. The note's section
   6 and its trial stay outside the tree for that.
3. ASK 2. `LOG` with a base written is the quotient of the two
   logarithms as doubles, for a base of 10 too, so `LOG(1000,10)`
   is 2.9999999999999996 as Excel gave. `LOG` with no base is
   `LOG10`. The test's line changes and is listed. A base of 2
   stays exact, as the spec has it and as 0.4.0 gives; it is a
   choice with a tagged case, and part 4 asks `LOG(2^29,2)`.
4. ASK 3. `(-8)^(1/3)` keeps its formula in doubles and Excel's
   double. Accepted.
5. ASK 4. irr-5 is accepted under its tag. The limits of `IRR`
   and `RATE` stand.
6. ASK 5. One logarithm and one exponential serve the old
   callers and the new. The stop report gives, for each old
   caller, the bound worked with the new routines beside the old
   bound, and the count of its results that move over the
   note's 440000 on each target. A result that moves is listed
   with both values and the exact one. The old callers' tests
   stay as they are.
7. ASK 6. A result below 2^-1022 is kept. A tagged case in P5,
   and part 4 asks.
8. Additions to the code and its tests:
   - the exact powers include bases that are other powers of 2
     (4, 8, 1024, 0.5, 0.25) to whole powers past 34, over the
     whole range of the doubles, and whole powers of a base
     below 0 past 34 with the sign of each;
   - the test of the held Excel doubles holds 75 with log-10, or
     the count the driver finds, each by its case name;
   - the stop report gives the time of each routine on i686 and
     the size of the move.
9. The changes to the tests of 0.4.0 are the three the note
   names (`NPV(1E308,100,200)`, the two tests that took their
   expected values from the platform) and ASK 2's line. Any
   other stops the phase.
10. For part 4's list: `LOG(2^29,2)`; a result below 2^-1022;
    the four financial functions at small rates, long terms and
    terms not whole; whether the core's `numfmt`, which calls
    `powi` for whole powers of 10 and 100, gives the same bits
    on both targets.

The word: code P1 as the note and this ruling have it, in a code
commit of its own, then ONE dry run and the stop report.

## Planning rulings on P1's dry run

Read by planning on 2026-12-29: the stop report
(`<home>/.cache/emend-build/m14p3-p1/stop-report.md`, sha256
e18915f9...071a172), the dry run's log (sha256
26203363...3850690; 249 as expected, 0 not, 0 findings, exit 0,
ended 2026-12-29T19:08:25Z), and the diff of d6db3fe over
022015d outside the tests, whole. The tree was clean. The lines
taken out of the tests of 0.4.0 are the ones ruling A 9 allows
and no other.

Ruling B:

1. The dry run is accepted, and the code as read, but for item
   3.
2. The five departures from the note. The branch for rates
   below 2^-60 and the scaling of periods above 2^900, the one
   cut of the exponential at 1000, `e^(2^-53)` inside the
   claim's exception and named in the module, and the guard
   with no row are accepted. `x^-1` with no branch of its own
   is accepted on this: the logged run's report names the test
   that holds the 1078 reciprocals nearest a middle, and says
   how near a middle a reciprocal had to lie to be among them,
   beside the 13 units of 2^-106 a division can be off by.
3. A fault found by planning's reading. `IRR`'s function builds
   its discounts for every rate `settle` hands it, and the
   discounts are made for a rate above -1 alone. `settle` can
   hand it -1: from a guess of the double next above -1 a step
   that would pass -1 is halved, and the half rounds to -1
   itself. In 0.4.0 the logarithm there was infinite, the value
   was not finite and the run was refused. Now the logarithm of
   0 is taken with no check and its result is no number that
   means anything, so the run can end either way. The fix, in a
   commit of its own: at a rate of -1 or below `IRR`'s function
   gives a value that is not finite, as 0.4.0 did, and a test
   shows `IRR` from that guess refused, failing without the
   fix. The session reads `settle` for any other way to such a
   rate and says what it finds. The routines that take a number
   above 0, or a rate above -1, state it, and each caller is
   named with the check that keeps it so.
4. `NPER` is the nearest double in 7 fewer of 1742 calls. No
   bound is claimed for it and none is lost; accepted.
5. The time: about 1 to 2 microseconds a call where the
   platform took under 0.1. Accepted; planning states it in the
   changelog.
6. The changelog's sentences are written by planning after the
   logged run.

The word: the fix of item 3 in a commit of its own, then the ONE
logged run by the same driver with that fix's row among the
rules changed in a copy, the independent check, and the record
commit, local. The check also answers: does any routine of
`precise.rs` get a number outside what it states it takes, from
any caller.

## Planning rulings on the faults of `RATE`

Read by planning on 2026-12-29: the session's finding
(`<home>/.cache/emend-build/m14p3-p1/finding-rate.md`, sha256
06bfc539...7ae91945) and the fix 8af3f80, whose change to
`IRR`'s function is the guard ruling B 3 asks, with its test.
The logged run was rightly not made.

Ruling C:

1. `RATE` gives -1 from a guess next above -1, in 0.4.0 as
   published and now: the same halving, and a value that is
   infinite passes `settle`'s last test, since an infinite
   value is not above 1e-8 of an infinite size. It is a fault
   of 0.4.0 and is fixed in P1, in one commit with items 2 and
   4: the guard in `RATE`'s function as in `IRR`'s, with a test
   that fails without it and a row.
2. The cause is in `settle` too. Its last test also requires
   the value and the size to be finite, with a test that fails
   without it. The session runs its calls of `IRR` and `RATE`
   (the 12000, the 2304, the 6600 and the 126) before and after
   this line: a call that changes, beyond those item 1 and
   ruling B 3 already change, stops the commit for planning's
   ruling.
3. `RATE` gives a rate that is no root for a guess close to -1
   where the payment is the future value with its sign turned.
   It is a fault of 0.4.0. It is not fixed in P1: it needs a
   rule of its own for when a settled rate is a root. P4 fixes
   it, from a design note that works the rule and the
   alternative. Until then it is a stated limit, and planning
   states both faults of `RATE` in the changelog after the
   logged run.
4. The calls that settle in one version alone, 16 of 2304 and 3
   of 6600, are a finding under the spec's words. They are
   accepted on the session's reading that no rate gained is a
   root and each lies in item 3's region. The record lists
   each with both results.
5. A committed test holds all 1078 reciprocals.
6. The table of callers in the finding goes into the record.

The word: one commit for items 1, 2 and 5, then the ONE logged
run by the same driver with their rows, the independent check
with ruling B's question, and the record commit, local.

## Planning ruling on `settle`'s last test

Read by planning on 2026-12-29: the session's finding
(`<home>/.cache/emend-build/m14p3-p1/finding-size.md`, sha256
3da4c2be...feb5f3dd) and the patch beside it
(`c/ruling-c-cap.diff`, sha256 f0dbea58...8965b2c), its change
outside the tests whole.

Ruling D:

1. Ruling C 2's words were planning's slip. A sum of sizes past
   the doubles beside a finite value is a correct state: `IRR`
   over -1E308 and 1E308 is 0, and a test of 0.4.0 holds it.
   Planning did not ask what a legitimate call gives the test
   before adding a condition to it.
2. In place of C 2's words: the value is at most `ROOT` times
   the size, the size counted as the largest double where it is
   past the doubles. An infinite value never passes, and the
   four correct rates the session tried stay.
3. The two functions `settle` iterates are taken out of their
   closures, their lines the same, so that each guard at -1 has
   a test that fails without it. Accepted.
4. The patch is committed as it is. Ruling C's other items and
   its word stand: the ONE logged run with the rows, the
   independent check with ruling B's question, the record
   commit, local.

## Planning rulings on the first logged run and its check

Read by planning on 2026-12-29: the logged run's log at 0cff57b
(sha256 c7655a40...f512d27f; 298 as expected, 0 not, 0
findings, exit 0, ended 2026-12-29T19:50:29Z), the independent
check whole (sha256 2e198822...b6c4e968), the session's finding
(`finding-tie.md`, sha256 a43afc3e...4057c536) and the patch
(`f/tie.diff`, sha256 6d49fc7e...7291374), its change outside
the tests whole. The tree was clean at 0cff57b.

Ruling E:

1. The check's error E1 stands: `2^-1075` and its like gave the
   least double where the exact value is the middle of it and 0,
   and 0.4.0 gives 0. The fix is accepted as the patch has it: a
   power of 2 whose result is a power of 2 is worked exactly.
   No record commit is made of the first run alone; its log
   goes into the record beside the second's.
2. The same commit corrects the words the check names, with no
   other code: the six ranges G1 to G6, each stated as the code
   takes it; `product`'s lower limit, below which it is not
   exact; `Growth::less_one`'s results below about 3.2E-307,
   which can be 1.4 last bits off and are not near a middle, so
   that the module's claim leaves them out; the two comments
   that cite ruling C 2 for ruling D 2.
3. A class planning found by working the exception. A power
   that is not whole can land exactly on the middle of two
   subnormal doubles: the square 9 times 2^-430 to the power
   2.5 is 243 times 2^-1075. The logarithm's way can give
   either neighbour there. It stays inside the claim's
   exception and gets no branch. The module's document names
   it with this example, a test holds what the code gives for
   it on both targets, and the record gives 0.4.0's value
   beside it. It joins part 4's list.
4. Then a second logged run by the same driver with the rows of
   this fix, a second independent check, and the record commit,
   local. The second check is given the first check's answer and
   asked what of it still holds.
5. The README's sentences the check faults are corrected: the
   claim of the nearest double leaves out a base below 0 to a
   power that is not whole, which keeps Excel's double by ruling
   A 4; the count of 38 is given as 33 and 5 with their sources;
   the counts of tests cite files in the record. The finding
   that the capped line changes no call is in the record as its
   file, since the run does not show it (the check's R3).

## Planning rulings on the second logged run and its check

Read by planning on 2026-12-29: the second logged run's log at
d93e9da (sha256 75e7be1f...8d7115b489; 309 as expected, 0 not,
0 findings, exit 0, ended 2026-12-29T20:28:20Z), the session's
finding (`finding-middles.md`, sha256 5ff608dc...a4cc10a9f9),
the second check's answer to its first question (sha256
94d12bfc...e09956bbaa) and the patch (`g/root.diff`, sha256
3f3183c9...be11d7b4e), its change outside the tests whole. The
tree was clean at d93e9da.

Ruling F:

1. Ruling E 3 was planning's slip. Planning found one middle
   below 2^-1022 and ruled on "two subnormal doubles" without
   asking where else such middles lie. They lie among ordinary
   numbers: a square to 1.5, 2.5 or 3.5 whose exact result is
   an odd whole number of 54 bits. `POWER(2424249,2.5)` is
   9150462864199557 exactly; d93e9da gives the odd neighbour
   and 0.4.0 the even one on both targets.
2. The branch replaces E 3's "no branch". A power that is not
   whole can be a double or a middle only where the base is a
   square, since the power is an odd number over a power of 2.
   The root is taken where it is exact and the power doubled,
   until the power is whole; a whole power up to 34 is exact,
   and past 34 only a power of 2 is so short, which ruling E 1
   holds. So every exact middle of a power goes to the even
   double, and the claim's exception is left with values near a
   middle and not on one. The patch is accepted as it is, with
   its name for this ruling.
3. The patch takes out the limit of 1100 on a power of 2's
   exponent. Accepted for a reason and not on the tests: the
   conversion to a whole number stops at the ends of its range,
   and `rounded` gives infinite or 0 there, which is the value.
   The third run's report says so with the lines.
4. The corrected words of `Growth::less_one` and `Discounts` are
   accepted as the second check found them.
5. Then a third logged run by the same driver with the rows of
   this patch, a third independent check, given the two before
   it, and the record commit, local. The record holds the three
   runs' logs and the three checks.
6. Part 4's list keeps a square to a power that is not whole,
   on a middle: Excel was not asked.

## Planning ruling on the third logged run

Read by planning on 2026-12-29: the third logged run's log at
30c8cc2 (sha256 88ccd26d...f411cf56e; 327 as expected, 1 not,
0 findings, exit 1, ended 2026-12-29T21:04:35Z), its line 2418,
and the patch (`h/zero.diff`, sha256 bddb4e3b...ea717cdd37),
which changes one test and no code. The tree was clean at
30c8cc2.

Ruling G:

1. The run failed on one control: with `power`'s branch for a
   base of 0 taken out in a copy, no test failed, since the way
   by the root now gives the powers of 0 the test held. The
   branch is still needed for a 0 with a sign. It is a missing
   test and no wrong result. The run stands in the record as a
   failed run with this cause named.
2. The fix is the patch as it is: four lines that hold a 0 with
   a sign to four powers. Before the next run the session tries
   every row in a trial, as it says.
3. Then a fourth logged run by the same driver, the third
   independent check on that run, given the two before it, and
   the record commit, local, with the four runs' logs.

## Planning rulings on the fourth logged run and its check

Read by planning on 2026-12-29: the fourth logged run's log at
f2dc6c8 (sha256 2e9f72ce...237f539; 335 as expected, 0 not, 0
findings, exit 0, ended 2026-12-29T21:29:38Z), the session's
finding (`finding-discount.md`, sha256 734f6ccf...8a185f19) and
the patch (`k/discount.diff`, sha256 5b6b2e41...27625194), its
change outside the tests whole. The tree was clean at f2dc6c8.

Ruling H:

1. The third check's finding stands: a discount of `NPV` and
   `IRR` that is exactly 2^-1075 gave the least double where
   0.4.0 gives 0. The patch is accepted as it is: past 2^-900,
   where 1 + rate is a double, the discount is `power`'s. The
   session's reading of where else a middle can lie (no other
   discount; `Growth::at` upward, which nothing calls;
   `Growth::less_one`, within the exception and under no claim)
   goes into the record, and the module says that `Growth`
   takes no such care.
2. The condition of ruling F's branch that the power is not
   whole keeps its place with no row, for a reason: it names
   the powers that can lie on a middle and keeps twice the
   power in the doubles. The report says that no result is
   known to change without it.
3. Then a fifth logged run by the same driver with 63 rows, a
   fourth independent check of the last commit, the fifth log
   and the report, given the three before it, and the record
   commit, local, with the five runs' logs and the four checks.
   The fourth check is also asked: is any value left, in any
   routine a function calls, that lies exactly on a middle and
   is not given as the even double or named in the module.

## Planning verification: P1, and ruling I

Read by planning on 2026-12-29 from the record commit 633c617,
18 commits over e7eda0b, the tree clean:

- 53 files, all under `records/logs/m14p3-p1`, each one's
  sha256 in the commit's message; the message ASCII with the
  one trailer.
- `run-5.log` (sha256 f5b2ef61...2e25e386): 346 as expected, 0
  not, 0 findings, exit 0, ended 2026-12-29T22:09:55Z, at
  ffe764a. Planning counted the 346 lines.
- `independent-check-4.md` (sha256 7d95fc75...32426b559): yes
  to ruling H, to the logs and to the numbers; loose words,
  which the session corrected after it; one value on a middle
  in a routine older than P1.
- Since ffe764a nothing changed under `crates` or `tools`.
- The only path in the record is the mount point of the host's
  drive, in the five driver scripts, which ruling T 3 of
  `specs/0075` leaves.
- The host's drive: 45692 MiB free.

P1 is DONE.

Ruling I:

1. The record commit was amended once before the report, to
   add files `.gitignore` had dropped. It was local and
   unreported, and the hashes hold; it stands. The rule stays
   that a fault in a commit is fixed by a new commit.
2. The plain mean under `TRIMMEAN` can give the odd double
   where the exact mean lies on a middle, in 0.4.0's successor
   at e7eda0b and now alike. No code changes. Its document says
   so, and lines 41 to 43 of `precise.rs` are made exact, in a
   commit of comments alone at the head of P2. It joins part
   4's list.
3. The two conditions with no row of their own (`m.0 == 1.0`,
   `square.0 == m`) get rows in P2's driver.
4. Planning has written the changelog's and
   `docs/calculation.md`'s sentences for P1: the fault of `RATE`
   fixed, the one that stands, the last digits, `LOG` with a
   base written, and the time.
5. For part 4's list, beside rulings A 10 and F 6: a mean on a
   middle; `RATE` and `IRR` from a guess next above -1, where
   Excel's answer is unread.

P2's brief follows: the design note for the 11 financial
functions.


## Planning rulings on P2's design note

The note is `<home>/.cache/emend-build/m14p3-p2/design-note.md`,
sha256 af463df3...77deea6d, read in full by planning on
2026-12-29 with the commits 436b58f (ruling I's four files, the
changelog's and the document's sentences as corrected after the
session's reading) and 473ecde (comments of `precise.rs`
alone). The tree was clean.

Ruling J:

1. The design is accepted: one formula a function on P1's
   routines, none iterating, the 11 in a file of their own, no
   new refusal class.
2. ASK 1, the standard. ECMA-376 Part 1, section 18.17.7, may
   stand as a source where Microsoft's page is silent, under a
   mark of its own. Where the two differ the page is followed,
   as the note does. A rule that rests on the standard alone is
   not "stated by the page": it gets a tagged case in P5 and an
   Excel case in part 4, and a difference from LibreOffice
   under it is tagged as a choice with the standard named, not
   as a LibreOffice cause. The standard's text stays outside
   the repository; a record cites the section and quotes no
   more than a sentence at a place.
3. ASK 2. `CUMIPMT` and `CUMPRINC` take the closed form in
   pairs. The stop report states what it claims for the two and
   works the bound, or claims the same bits on both targets
   alone. Its table of the nearest double is made over whole
   numbers, two decimals, results of exactly 0 and both ends of
   the doubles beside random draws, and without the trial's cut
   of small powers. Part 4 asks Excel a long loan and a dear
   one.
4. ASK 3. A logical is `#VALUE!` in `EFFECT`, `NOMINAL`,
   `CUMIPMT`, `CUMPRINC` and `XNPV`'s rate, and arithmetic's 1
   or 0 in the other six. It is a choice resting on an
   inference from the seven functions Excel was asked, and is
   written so in the module; tagged cases, and part 4 asks one
   of each five.
5. ASKs 4, 5 and 6, as the note proposes, each a choice with a
   tagged case: a period that is not whole is used as given in
   `SYD`, `DDB` and `ISPMT` and truncated in `DB`, `CUMIPMT`
   and `CUMPRINC`; a period out of range is `#NUM!` in `SYD`
   and computed in `ISPMT`; a salvage above the cost is
   computed in `DB` and 0 in `DDB`.
6. ASK 7. `XNPV` at a rate of 0 or below is `#NUM!`, by the
   standard. Planning holds this the least sure of the note's
   rules: the page is silent, LibreOffice computes above -1,
   and the sum has a value there. It is first among P2's cases
   for part 4, at a rate of 0, of -0.5 and of -1.
7. ASK 8. An empty cell in either area of `XNPV` is `#VALUE!`,
   with texts and logicals. A choice, tagged.
8. ASK 9. `XNPV` with values of one sign, or with one pair, is
   computed.
9. ASK 10. `MIRR` at a rate of -1 or below follows `NPV`: the
   division's error at -1, the formula below it.
10. The two shared readings (`IRR`'s values, read by `MIRR`
    too; the walk by place, read by `XNPV` too) change no value
    of an older function. The stop report names the test that
    shows it for each older reader.

The word: code P2 as the note and this ruling have it, the rows
of ruling I 3 in its driver, ONE dry run and the stop report.

## Planning rulings on P2's dry run

Read by planning on 2026-12-29: the stop report
(`<home>/.cache/emend-build/m14p3-p2/stop-report.md`, sha256
9bdcb2df...426c311c5f), the dry run's log (sha256
5417a348...f29db11f; 516 as expected, 9 not, 0 findings, exit
1, ended 2026-12-29T23:47:39Z) with its nine lines, the trial
of the mended lanes (sha256 0c7b62d4...f845ede3; 349, 0, 0),
and the diff of 3addf69 over e4e5f58 outside the tests, whole.
The tree was clean.

Ruling K:

1. The dry run failed, and its cause is the driver's: nine rows
   whose new text is empty lost their test's name when read.
   The mended driver and its trial are the named fix, and the
   next run is the logged run. The dry run's log goes into the
   record as a failed run with this cause.
2. The departures. The cumulative two by `paid` and `shares`,
   `DB`'s rate rounded to 15 places and then to 3, `MIRR`'s
   reinvestment rate taken out of the root, `XNPV`'s order of
   tests, and each rule taken out on the host alone are
   accepted.
3. The two `debug_assert`s are not accepted as they are. No code
   of `emend-calc` outside its tests can panic today, and a
   consumer's debug build is a build. The two conditions are
   held under the tests' configuration alone, or taken out, in
   a commit of its own; the session says which and why. The
   stop for it is short: no second dry run.
4. The claim of `CUMIPMT` and `CUMPRINC` is accepted in the
   words of the report: the nearest double unless the exact
   value lies within 2^-35 of a last bit of the middle of two
   doubles, the bound worked over a grid and not proved between
   its points, within the limits the module names. The
   changelog will not say more than that.
5. The independent check is asked, beside its three questions,
   to try `paid` and the 11 with inputs of its own against
   exact values, as P1's checks did the powers, and to say
   whether any call can reach `Growth::new` at -1 or below or
   `with_root` at 0 or below.
6. The host's drive reads 45692 MiB free, 3692 above the
   drivers' floor. The run's driver stops below the floor as it
   does now; if it stops, the session reports and does not
   lower the floor.

The word: the commit of item 3, all rows tried in a trial, then
the ONE logged run by the mended driver, the independent check,
and the record commit, local.

## Planning rulings on P2's first logged run and its check

Read by planning on 2026-12-30: the logged run's log at 808dae6
(sha256 e1162200...2b61985f2; 540 as expected, 0 not, 0
findings, exit 0, ended 2026-12-30T00:23:26Z), the session's
finding (`finding-mirr.md`, sha256 78bcb9c0...33dc61ed0), the
commit 808dae6 (the two conditions under the tests'
configuration) and the patch (`mirr.diff`, sha256
87f6f928...98c712519), its change outside the tests whole. The
tree was clean at 808dae6.

Ruling L:

1. The check's finding stands: over a long flow whose income is
   late `MIRR` gave a wrong number and no error, the income's
   discount to the first place falling under the doubles. The
   patch is accepted as it is: each sum is brought to a place
   of its own where one discount is 1, and the growth from
   there is kept as a logarithm.
2. The session's score judged the kinds of the nine other
   functions' results and not their values. The logged line
   that every rule holds in 65678 calls therefore shows less
   than it reads, and the first run proves the values of the
   cumulative two alone. The mended score, with its control (a
   run with the nine's numbers changed must fail), goes into
   the driver. The record says this of the first run in plain
   words.
3. With the patch, 59 more of 1000 calls at amounts near 1E308
   are `#NUM!`, a few of which gave a right number before. They
   lie inside the module's stated limit and are accepted; the
   record lists those that were right before.
4. The claim of `CUMIPMT` and `CUMPRINC` reads "below 2^190
   periods", which corrects ruling K 4's "up to".
5. The false sentence in 808dae6's message stays in history and
   is corrected in the record.
6. Then all rows and lanes tried in a trial, a second logged
   run, a second independent check given the first, and the
   record commit, local, with both runs' logs and the failed
   dry run's.

## Planning verification: P2, and ruling M

Read by planning on 2026-12-30 from the record commit 81b9230,
27 commits over e7eda0b, the tree clean:

- 24 files, all under `records/logs/m14p3-p2`, each one's
  sha256 in the commit's message; the message ASCII with the
  one trailer.
- `run-2.log` (sha256 61fcddc4...9626fa207): 559 as expected, 0
  not, 0 findings, exit 0, ended 2026-12-30T01:36:07Z, at
  9e78794. Planning counted the 559 lines.
- The README says what the first logged run did not prove, and
  lists the 37 calls of `MIRR` that were right and are `#NUM!`.
- `independent-check-2.md` (sha256 6ed27b39...5b14516f4c941c):
  with both rates above -1 no wrong number of `MIRR` in 13450
  calls of its own; below a rate of -1 the first fault stands.
- Since 9e78794 nothing changed under `crates` or `tools`.
- The only path in the record is the mount point, in the three
  driver scripts.

P2 is DONE, with one fault open, which item 1 gives to P3.

Ruling M:

1. `MIRR` at a rate below -1 can give a wrong number with no
   error for amounts of ordinary size: `MIRR(A1:A325,0.1,-1.1)`
   over -100, zeros and 110 gives -1, where the value is
   -0.8985. A sentence that names it does not make it right,
   and ruling J 9's choice to work the formula there was
   planning's. A function gives its value or an error. P3's
   design note works two ways and proposes one: the size kept
   as a logarithm with the sign apart, so that the value is
   right; or `#NUM!` wherever a step of that formula falls
   under the normal doubles or past them. The fix is P3's first
   code commit, of its own, with its rows, and P3's runs and
   check cover it. The false sentence of the module goes with
   it.
2. The score of a run that compares with a second
   implementation compares values, and has the control of
   ruling L 2, in every phase from here.
3. For part 4's list: `MIRR` at a rate below -1; the cumulative
   two over a long loan and a dear one; a logical in each of
   the five; `XNPV` at a rate of 0, -0.5 and -1; the rules that
   rest on the standard alone.

P3's brief follows: the design note for the 13, and item 1.


## Planning rulings on P3's design note

The note is `<home>/.cache/emend-build/m14p3-p3/design-note.md`,
sha256 6ebc6c0e...908ccfcc, read in full by planning on
2026-12-30 with the doc commit 78d3e42. The tree was clean.

Ruling N:

1. The design is accepted: the seven on the code of the five,
   the four in `information.rs`, one writer for `FIXED` and
   `DOLLAR`, one method more of `Cells` with a default, no new
   refusal class.
2. Ruling M 1: the logarithm with the sign apart (the note's
   A), in the first code commit. Where the terms of one sum
   cancel past 2^-20 of their sizes the result is `#NUM!`, a
   choice with a row and a tagged case.
3. ASK 1. `INDIRECT` to a sheet the workbook does not have, and
   to another workbook, gives `#REF!` from P3, in a commit of
   its own, as Excel gave. The comma and the R1C1 style stay in
   P4. A reference written in a formula to such a sheet stays
   refused.
4. ASK 2. `DGET` of one record whose field is empty is
   `#VALUE!`. A choice, tagged.
5. ASK 3. `TYPE` of an area of more than one cell is 64, not
   the intersection. Planning believes Excel gives 64 for a
   range of several cells and holds no source for it: it is a
   choice, written so in the module, with a tagged case, and
   part 4 asks it first of P3's. An area of one cell gives that
   cell's type.
6. ASK 4. `#GETTING_DATA` is 8, by both texts; the spec's "1 to
   7" is corrected by this item. For an error newer than the
   page's list (`#SPILL!`, `#CALC!` and their like), where the
   evaluator can hold one, the formula is refused under the
   class that fits best, which the stop report names. Planning
   believes Excel gives numbers above 8 for them and holds no
   source; a refusal is never a wrong number. Part 4 asks.
7. ASK 5. `ISREF(IFERROR(A1,0))` is `FALSE`. A choice, tagged.
8. ASK 6. `AREAS` over references joined by a space stays
   refused, a stated limit with the page's example named.
9. The comma. References joined by a comma reach `ISREF` and
   `AREAS` only inside parentheses of their own.
   `ISREF(A1,B2)` and `AREAS(A1,B2)` stay what they are today,
   and a test holds each.
10. `holds_sheet` is a change of a public trait. It has a
    default, so no implementor breaks; part 4's changelog names
    it.
11. The score of the second implementation compares values with
    its control (ruling M 2), `MIRR` below -1 among them.

The word: code P3 in the note's order of commits (`MIRR`; the
method and `INDIRECT`'s two; the 13), all rows tried in a trial,
ONE dry run and the stop report.

## Planning rulings on P3's dry run

Read by planning on 2026-12-30: the stop report
(`<home>/.cache/emend-build/m14p3-p3/stop-report.md`, sha256
cc4b65b8...b1735b8acf), the dry run's log (sha256
70b43793...6e7479d4c; 582 as expected, 0 not, 0 findings, exit
0, ended 2026-12-30T03:08:24Z; planning counted the 582), and
the diff of 113c8c7 over ee419ae outside the tests, whole, but
for `tools/calc-survey`. The tree was clean. Excel's answers
for indirect-9 and indirect-10 were read again in
`records/logs/m12p4-excel`: `#REF!` for `Nosheet!C1` and for
`[1]Sheet1!C1`.

Ruling O:

1. The dry run and the code as read are accepted, the four
   commits for the three among them: a rule a row showed to be
   held by no test got its test in a commit of its own.
2. The scorer. Its first score did not hold in 793 calls; one
   cause was the code and is fixed. The changes to the scorer
   are accepted for what they are: the record lists each with
   its count, and says that for `DPRODUCT`, `DSTDEV` and
   `DSTDEVP` where a step leaves the doubles the scorer repeats
   the crate's steps and proves nothing of them.
3. `DPRODUCT`, `DSTDEV` and `DSTDEVP` where a step on the way
   leaves the doubles do as `PRODUCT` and `STDEV` do. A stated
   limit of all five, written in the module; no code now. It
   joins part 4's list of limits to document.
4. Finding 2. `INDIRECT` to a text that names a workbook by its
   file name with no quotes gives `#REF!` today, though it may
   be the formula's own workbook. P4 refuses it, as the quoted
   form is refused. The form Excel was asked, a workbook by its
   number, stays `#REF!`.
5. Finding 3. `PRODUCT(-1,0)` gives a 0 with a sign, older than
   this phase. P4's note says where else a result can be a 0
   with a sign, what `recalculate` writes for one, and proposes
   the fix.
6. `MIRR` with a whole below 0 and three values or more is
   `#NUM!`, though the root of an odd count is real. It is the
   older formula's answer and a choice; a tagged case.
7. The independent check is asked, beside its three questions,
   to try `MIRR` below -1, the seven and the two writers of
   text with inputs of its own against exact values, and the
   four of information against forms of its own.

The word: the ONE logged run by the driver as it stands, with
the doc commit of this ruling in its chain, the independent
check, and the record commit, local.

## Planning verification: P3, and ruling P

Read by planning on 2026-12-30 from the record commit 9dacff2,
35 commits over e7eda0b, the tree clean:

- 18 files, all under `records/logs/m14p3-p3`, each one's
  sha256 in the commit's message; the message ASCII with the
  one trailer.
- `run.log` (sha256 05377382...2a42a4e4): 586 as expected, 0
  not, 0 findings, exit 0, ended 2026-12-30T03:30:45Z. Planning
  counted the 586 lines.
- `independent-check.md` (sha256 bd6a5f5c...aa2d6c5b58): no
  wrong value in 29500 calls of its own with exact answers,
  nor in the forms of the four; two findings of rows and words.
- Since 113c8c7 nothing changed under `crates` or `tools`.
- The only path in the record is the mount point, in the
  driver scripts.

P3 is DONE. `emend-calc` computes 243 names, the milestone's
102 with the 141 of 0.4.0.

Ruling P:

1. P4's first commit, before its own code, carries what P3
   left: the limit of `DPRODUCT`, `DSTDEV` and `DSTDEVP` in the
   module (ruling O 3); rows for the fewest arguments of `TYPE`,
   `ERROR.TYPE`, `ISREF` and `AREAS`, with a test for
   `ERROR.TYPE`'s; rows for `calc-survey`'s new rules and a
   test of its answer for a sheet that is no worksheet; the
   comment in `worth` and the branch for an empty `ISREF` or
   `AREAS`, each kept with its reason or taken out with the
   reason worked, not on a sample.
2. P4's scope, with what parts 1 to 3 gave it:
   - a text that is a time, for `HOUR`, `MINUTE`, `SECOND` and
     `TIMEVALUE` (the spec's first item);
   - `INDIRECT`: two references joined by a comma `#REF!`; the
     R1C1 style; a workbook by its file name with no quotes
     refused (ruling O 4);
   - `RATE`'s rate that is no root near -1 (ruling C 3): a rule
     for when a settled rate is a root, the alternative worked;
   - a result that is a 0 with a sign (ruling O 5).
3. P4's design note takes these four in four sections, each
   with its readers, its tests and its commit.

P4's brief follows.


## Planning rulings on P4's design note

The note is `<home>/.cache/emend-build/m14p3-p4/design-note.md`,
sha256 0e9418cf...c49264e0d6, read in full by planning on
2026-12-30 with the doc commit d1bd53e. The tree was clean.
Planning counted the classes of refusal in `eval.rs`: 23.

Ruling Q:

1. The design is accepted: five commits in the note's order,
   P3's leftovers first, with the comment and the branch taken
   out for the reasons the note works.
2. ASK 1. `TIMEVALUE` reads hours to 99 and minutes to 99, at
   most one part past its range, by the one rule that gives
   both held answers. 24 and 60 are Excel's; the others are a
   choice with tagged cases. Seconds of 60 and up stay refused.
3. ASK 2. `HOUR`, `MINUTE` and `SECOND` of a time with a part
   past its range stay refused until Excel answers. `MINUTE`
   and `SECOND` read a time text as `HOUR` does.
4. Arithmetic on a time text, and `VALUE` of one, stay refused.
   Part 4 asks Excel.
5. ASK 3. The classes left are 22, not 21: planning's count
   forgot `lookup_not_computed` of `specs/0074`.
6. ASK 4. A range of two R1C1 forms of different kinds is the
   area that holds both, as the A1 reader does. A choice,
   tagged.
7. ASK 5. A text that names a workbook by its file name with no
   brackets, before the `!`, is refused as the form of ruling
   O 4 is.
8. Spaces round the text of an R1C1 reference are dropped as the
   A1 reader drops them. A choice, tagged.
9. ASK 6. Rule 5 is the base, and it is not enough alone. By
   the note's own scores it keeps 6 rates of P1's set "near"
   that P1's measure calls no root, as
   `RATE(3,100,-1E20,-100,0,g)` giving -0.9999999999999999.
   Planning worked that call: its root is at about -1 + 1E-9,
   and -1 itself solves the function's limit, so a change of
   sign lies within 1E-7 and the rate given is wrong from the
   ninth figure. Before the code, the trial scores one rule
   more, 7: rule 5 and, with it, the rest at most 1E-8 of the
   sizes after the terms are joined. Rule 7 is taken if on all
   five sets it keeps no rate that is no root by P1's measure,
   refuses no root of "calls", "near", "sweep" and "fin", and
   leaves the held answers of Excel as they are. Else rule 5 is
   taken and the rates it keeps are a stated limit, each named.
   The stop report gives the scores of 5, 6 and 7 by both
   measures, and says where the kept and the refused lie. No
   rule alters a rate.
10. A refusal by this rule is `iteration_not_settled`, as the
    note says. The changelog's and the documents' sentences of
    the second fault of `RATE` are planning's, after the record.
11. A result that is a 0 with a sign: the one place at the end
    of `eval::evaluate`, accepted. The test over all 243 names
    stays, and the fix does not rest on the list of 14.

The word: code P4 in the note's order, rule 7 scored before
`RATE`'s commit, all rows tried in a trial, ONE dry run and the
stop report.

## Planning rulings on P4's dry run

Read by planning on 2026-12-30: the stop report
(`<home>/.cache/emend-build/m14p3-p4/stop-report.md`, sha256
d16e3540...abe4de30f), the dry run's log (sha256
d44696cc...fa6bb6db0; 642 as expected, 0 not, 0 findings, exit
0, ended 2026-12-30T05:39:58Z; planning counted the 642), the
scores of the six rules in the note's files, and the diff of
6ed2c36 over 5501819 in `eval.rs`, `dates.rs`, `financial.rs`
and `lookup.rs` outside the tests. The tree was clean.

Ruling R:

1. The dry run and the code as read are accepted, the seven
   commits for the five among them. Commit 7 mends a wrong
   number and is what ruling O 4 asked.
2. The two changes of the scorers are accepted; the record
   names each with its count. A text of the R1C1 style with a
   bracket after no form is refused as a table not given: a
   refusal, stated in the module.
3. `RATE`. Rule 7 failed ruling Q 9's conditions, so rule 5
   stands, with one thing more. Of the 513 rates of "wide" and
   the 6 of "near" that rule 5 gives and P1's measure calls no
   root, 493 and the 6 have 1 + rate under 1E-7. There the code
   cannot test 1E-7 to each side: it narrows its lower end, so
   any root between -1 and the rate passes, and -1 itself
   solves the limit of the function where the payment is minus
   the future value. So: a settled rate with 1 + rate at most
   2E-7, where the lower end is narrowed today, is refused as
   `iteration_not_settled`, and the narrowing branch goes. This
   refuses true roots that close to -1; a refusal is no wrong
   number, and it is a stated limit.
4. Before that commit the change is scored from the values
   held: per set and by both measures, the rates kept that are
   no root and the roots refused. It stops for planning only if
   a held answer of Excel changes or a root of "calls", "sweep"
   or "fin" is refused. The tests have a rate on each side of
   2E-7; the tests of P1 that hold a root nearer -1 are named
   in the commit and changed there.
5. What stays wrong after it is a stated limit, in the module
   and the record: rule 5 gives a rate that is no root where
   one amount, or what two leave, is about 1E-9 of the others
   or less; and it refuses a double root, where the function
   touches 0 and does not cross. Both go to part 4's list.
6. `IRR` is not changed: its sets gave no rate that is no root.
7. The independent check is asked, beside its three questions,
   to try with inputs of its own: time texts against their
   parts, R1C1 texts against the A1 reference they mean, `RATE`
   at and below -0.5 against exact arithmetic, and that no
   result is a 0 with a sign.

The word: the commit of items 3 and 4 with its rows tried, then
the ONE logged run with the doc commit of this ruling in its
chain, the independent check, and the record commit, local.

## Planning verification: P4, and ruling S

Read by planning on 2026-12-30 from the record commit 97e011c,
47 commits over e7eda0b, the tree clean:

- 30 files, all under `records/logs/m14p3-p4`, each one's
  sha256 in the commit's message; the message ASCII with the
  one trailer.
- `run.log` (sha256 9f54cb6d...48c941ca): 649 as expected, 0
  not, 0 findings, exit 0, ended 2026-12-30T06:16:54Z. Planning
  counted the 649 lines.
- 2f15325 read: the narrowing branch is gone and a rate with
  1 + rate at most 2E-7 does not pass, as ruling R 3 says.
- `independent-check.md` (sha256 15b39434...9934dc151): no
  wrong value against the rules as ruled; six findings of
  words, tests and limits.
- Since 2f15325 nothing changed under `crates` or `tools`.
- The only path in the record is the mount point, in the
  driver scripts.

P4 is DONE.

Ruling S:

1. P5's first commit carries what P4 left: the module's
   sentences for the check's K2-2 to K2-4 (the two kinds more
   of true root that `RATE` refuses at -0.5 or below; the size
   of a lost amount, by the figure the check found), and the
   four tests of K2-6.
2. K2-3. `RATE` above -0.5 can give a rate that is no root
   where one amount is lost beside the others, as before P4 and
   in 0.4.0: the check's call gives 0.1424384564714602 where
   the root is 0.4925328527812386. It is a fault and not fixed
   in this part: the test that takes a rate as settled measures
   the rest against sizes that cancel. The module says so, a
   tagged case holds the call, part 4 asks Excel, and the
   changelog and the documents name it.
3. K2-5. An R1C1 text in parentheses, with spaces round its
   colon, of three forms, or with a sheet on each side is
   `#REF!` where the A1 reader reads its like. A choice, marked
   so in the module, with tagged cases.
4. The driver's change after the dry run, found by a trial, is
   accepted.

P5's brief follows.


## Planning rulings on P5's design note

The note is `<home>/.cache/emend-build/m14p3-p5/design-note.md`,
sha256 a0aceeb1...7868148796, read in full by planning on
2026-12-30 with the doc commit 45d45a1. The tree was clean. Its
figures are a probe's, outside the tree; the run's own stand.

Ruling T:

1. The design is accepted: the first commit of comments and
   tests, the case file with its test, the second reference of
   exact values, the eight controls, the size within 48 bytes
   of the phases' figures, the corpus lane of P4.
2. ASK 1. `LO-blank-condition` is no cause: the page speaks of
   a blank line alone below the labels, not of one after
   another line. The four cases carry a choice's tag. The
   `LOG(0)` cases keep their cause: Excel's held answer is for
   `LOG` of an empty cell, which is the same value, and the
   case file says so beside them.
3. ASK 2. Yes: the module says that above -0.5 a double root
   is given to about eight figures, with the note's call. It
   is a stated limit and joins part 4's list.
4. ASK 3. The size and the corpus are measured at P5's first
   commit, with the driver's check that outside comments and
   tests `crates` is 2f15325's.
5. ASK 4. The corpus runs once, in the logged run, its lane
   proved first in the trial on fictional copies.
6. ASK 5 and 6. The count of cases is the commit's own, about
   the probe's 648; no limit. `J2-standard` stays one tag.
7. ASK 7. No gap gets a case by a change of the tool. The six
   gaps are listed in the record; part 4 asks the first in a
   workbook of its own.
8. ASK 8. A case that holds a stated fault or limit is a miss
   of the second reference with its cause named in the file
   made before the run. A miss with no cause there is a
   finding.
9. The four names with fewer than five cases (`PRODUCT`,
   `STDEV`, `TRIMMEAN`, `VALUE`) are outside the 24 and the
   moved; they carry a ruling's case and are accepted so.
10. Ruling D's words that `IRR` over -1E308 and 1E308 "is 0"
    were loose: it gives 3.8277556198403516E-17 by the note,
    and the test accepts a value near 0. Nothing changes.
11. For part 4: a formula that gives an area where one value
    is wanted may be opened by Excel under an `@`. The opener's
    answer for `TYPE` over an area settles ruling N 5 only if
    it is read without one; the record of P5 says which cases
    this touches.

The word: the first commit; the case file and its test; all
rows and lanes tried in a trial; ONE dry run and the stop
report.

## Planning ruling on P5's dry run

Read by planning on 2026-12-30: the stop report
(`<home>/.cache/emend-build/m14p3-p5/stop-report.md`, sha256
fb840fcc...26f436ef), the dry run's log (sha256
556f0715...6141cce6; 614 as expected, 0 not, 0 findings, exit
0, ended 2026-12-30T07:24:46Z; planning counted the 614), and
the commits 1d80e66 and a48244d: outside comments and tests no
line under `crates` differs from 2f15325's; the case file has
650 lines of cases, no `LO-blank` tag, and is ASCII. The tree
was clean.

Ruling U:

1. The dry run is accepted. The causes of the second
   reference's misses were written after the probe showed them:
   the record says so, as the report does, and the check reads
   each cause against its case.
2. The independent check is asked, beside its three questions,
   to work the expected values of cases of its own choosing by
   its own means, some of each of the 24 and of each limit; to
   read each `LO-` case against the page's sentence or Excel's
   held answer it names; and to say whether any tag hides a
   difference that is a fault.
3. The size figures of this run stand for the part; where they
   differ from a phase's by a few bytes the record gives both.

The word: the ONE logged run with the doc commit of this ruling
in its chain, the corpus lane in it once, the independent
check, and the record commit, local.

## Planning rulings on P5's logged run and its check

Read by planning on 2026-12-30: the finding
(`<home>/.cache/emend-build/m14p3-p5/finding-growth.md`, sha256
425079df...3e05733), the trial patch beside it, and the last
line of the logged run's log (sha256 f154b03a...3e49e2dc; 635
as expected, 0 not, 0 findings, exit 0). No record was
committed. The tree was clean at c7f0aab.

Ruling V:

1. The logged run passed and two of its count lines are false:
   the second reference dropped the cells of a block for `NPV`
   and counted npv-10 the same. The run is kept beside the
   record as the first, and is not the record's run.
2. `PV`, `FV` and `PMT` lose a small growth: (1 + rate)^-nper
   is taken from the growth less 1 by adding 1, so
   `PV(0.1,200,0,-1000000)` is wrong from the ninth figure and
   `PV(0.1,400,0,-1E20)` is 0. A fault of 0.4.0, and fixed now,
   by the trial patch's way: the growth itself from `Growth`.
   This is no change of formula, so ruling A 2 stands. `IPMT`
   and `PPMT` read the same functions and move with them.
3. The fix is one commit with: a test of each call of the
   finding's table on both targets; a row for each changed
   line; every reader named; the checksum of the financial
   functions made again and the test named; the values that
   move in the six case files listed, with the count of Excel's
   held doubles before and after.
4. `RATE` works the same step. It is measured before the fix's
   commit, against exact roots over P1's sets. If it gives a
   rate that is wrong by more than the last figures there, the
   work stops for planning with the calls; it is not changed
   without a word.
5. `NPV` where a discount falls under the normal doubles, with
   amounts of about 1E290 or more, is a stated limit in the
   module, and npv-8's cause is corrected to it.
6. The second reference is mended, with a cause for npv-10 and
   a control that holds a case with a block. The record says
   that no control had one.
7. xnpv-9 keeps its tag; which of its two errors comes first is
   a choice on part 4's list. The record names the cases the
   check found missing.
8. Since code changes, a second logged run follows, whole: the
   rows, the reference run, the older files, the size and the
   corpus lane again, at the last code commit. A second fresh
   check reads it, with ruling U 2's task and, of its own,
   `PV`, `FV`, `PMT`, `IPMT` and `PPMT` at long terms and at
   rates below 0 against exact values.

The word: items 4 to 6 and the fix's commit, all rows tried in
a trial, the second logged run, the second check, and the
record commit, local, holding both runs and both checks.

## Planning ruling on `RATE` at long terms

Read by planning on 2026-12-30: the finding
(`<home>/.cache/emend-build/m14p3-p5/finding-rate.md`, sha256
c16d1e72...8fd5f6656b). The tree was clean at d369ae4, with no
code committed since 1d80e66.

Ruling W:

1. `RATE` is not changed in this part. Over the sets of P1 and
   P4 the step costs last figures alone. Over long terms with a
   future value of 1E6 times the present value or more it gives
   a rate that is wrong with no error, or refuses a call that
   has a root: by the finding 364 and 1380 of 3045 such calls,
   and none of the 2955 below that. A fault of 0.4.0. It is a
   stated limit in the module with the finding's two calls, and
   a tagged case holds each.
2. The reason it waits: the same patch moves rate-14, rate-17
   and rate-18, on which rulings R, S and T rest, and mends
   neither the double root nor the lost amount. `RATE`'s faults
   are one piece of work: this one, ruling S 2's and ruling
   T 3's, with P4's scores made again. Planning puts to the
   maintainer whether that work is done before 0.5.0.
3. The record holds the finding's table and its scores, and the
   changelog and the documents name the fault.
4. Ruling V goes on as it stands for `PV`, `FV` and `PMT`, the
   `NPV` limit and the second reference. The two tagged cases
   of item 1 join the case file in a commit of their own before
   the second logged run, with the expected files made again.

## Planning rulings on P5's second logged run and its check

Read by planning on 2026-12-30: the finding
(`<home>/.cache/emend-build/m14p3-p5/finding-periods.md`,
sha256 bdb2f834...2ef07e42e1), the last line of the second
logged run's log (sha256 eaa71400...451db33a4; 669 as expected,
0 not, 0 findings, exit 0, ended 2026-12-30T08:34:29Z; planning
counted the 669), and the diff of e744c9d over 1d80e66 in
`financial.rs` outside comments: the trial patch's three lines
and its one function. The tree was clean, 57 commits over
e7eda0b.

Ruling X:

1. The fix of ruling V is accepted as committed (da919d9).
2. `IPMT` and `PPMT` at long terms give a wrong number with no
   error: the balance is the difference of two terms of the
   size of the present value times the growth to the period.
   By the finding none of 8582 calls with that growth below
   1E4 is off by more than 2.2E-12 of the payment, and 1498 of
   1534 with it at 1E14 or above are off by more than a
   hundredth. `PMT`, `IPMT` and `PPMT` give `#NUM!` for an
   ordinary number where a step passes the doubles. Faults of
   0.4.0, not fixed in this part: the fix for the principal is
   a change of formula, which ruling A 2 keeps for part 4's
   answers of Excel. They are stated limits in the module with
   the finding's calls.
3. They join `RATE`'s three in the one piece of work of ruling
   W 2, which planning puts to the maintainer. The changelog
   and the documents name `IPMT` and `PPMT` beside `RATE`.
4. `PV`, `FV` and `PMT` where a growth falls under the normal
   doubles: the sentence of `NPV`'s limit, for the three.
5. The four cases whose tag is not why LibreOffice differs, and
   the missing case of the fault ruling V fixed, are named in
   the record; part 4's own cases take them. The case file is
   not changed now.
6. Items 2 and 4 are comments alone. The second logged run
   stands as the record's run, on these conditions: the
   comments are one commit; a logged check outside a run shows
   that with comments taken out `crates` is e744c9d's; the
   gate's steps and the tests on both targets pass at that
   commit, logged; the record names the commit and says that
   the run was made one commit before it. If any of the three
   fails, a third run is due.
7. The size of the second run was held to figures set from its
   own trial, so it shows that the size repeats and no more:
   the record says so, and gives the part's cost against
   e7eda0b from that run.
8. The finding for ruling W named one root of
   `RATE(400,-0.029063,...)` and the call has two. Ruling W's
   count of wrong rates rests on the finding's measure; the
   record gives the counts made again with every root, and if
   they differ from ruling W 1's they are the ones that stand.

The word: the comments' commit with item 6's checks, a third
fresh check of the whole (the draft, both runs, the three
findings), and the record commit, local.

## Planning rulings on P5's third check

Read by planning on 2026-12-30: the finding
(`<home>/.cache/emend-build/m14p3-p5/finding-balance.md`,
sha256 7082bde1...94035cf23b), the check of the comments'
commit (`after1/after.log`, sha256 5364beac...a302a314deb; 20
as expected, 0 not, 0 findings, exit 0), and that b1222a3
changes no line under `crates` outside comments. The tree was
clean, 59 commits over e7eda0b.

Ruling Y:

1. Ruling X 6's conditions hold at b1222a3.
2. `FV` and `PV` have both faults of ruling X 2: a wrong number
   with no error where the two terms cancel at a long term, as
   `FV(0.1,360,-100,1000)` giving -1152 for -1044.233050490026,
   and `#NUM!` for an ordinary number where the growth passes
   the doubles. The balance of ruling X 2 is `FV`, so this is
   that fault at its root. Faults of 0.4.0, stated limits now.
   `IPMT` and `PPMT` join ruling X 4's limit. The module says
   over which calls its counts were made.
3. One more commit of comments carries item 2. The second
   logged run stands with the two commits of comments, the
   check of ruling X 6 run again at the last of them and
   logged.
4. `FV` and `PV` join the one piece of work of rulings W 2 and
   X 3. The sentence of `docs/calculation.md` that says `PV`,
   `FV`, `IPMT` and `PPMT` differ from Excel in the last
   figures is false for these calls; planning corrects it with
   the changelog after the record.
5. The independent check is the repository's rule and planning
   does not waive it. A fourth fresh check reads the final
   draft with a narrow task: that every number and quoted
   string of the draft is in a primary, and that the sentences
   changed since the third check say what their primaries say.
   What it finds of words is mended and listed in the record
   with no further check. A wrong value of the crate that no
   ruling names stops the work for planning.
6. The record holds the three findings, the four checks'
   answers verbatim, both runs and both logs of the comments'
   check.

The word: the commit of item 3 with its check, the draft
mended, the fourth check, and the record commit, local.

## Planning verification: P5, and ruling Z

Read by planning on 2026-12-30 from the record commit c3dfea9,
62 commits over e7eda0b, the tree clean:

- 55 files, all under `records/logs/m14p3-p5`, each one's
  sha256 in the commit's message; the message ASCII with the
  one trailer.
- `run-2.log` (sha256 eaa71400...451db33a4): 669 as expected,
  0 not, 0 findings, exit 0. `after-2.log` (sha256
  6f0d717e...e8400874): 20 as expected, 0 not, 0 findings.
- From e744c9d to 455cb46 no line under `crates` or `tools`
  changes outside comments, by planning's own diff.
- The README, read whole to its table by function.
- The only path in the record is the mount point, in the
  driver scripts.

P5 is DONE, and with it the part's five phases.

Ruling Z:

1. Ruling Y 4 called a sentence of `docs/calculation.md` false.
   It is not: it speaks of nine cases Excel was given, and none
   of the calls at long terms is among them. The fourth check
   and the session said so, and they are right. The page now
   says beside it that those nine are not such calls.
2. The changelog and `docs/calculation.md` name the fixes and
   the faults not fixed (rulings W 3, X 3, Y 4), in planning's
   words, each figure from a record.
3. The comment of a test that is untrue of two of its ten calls
   (the third check's K3-3) is mended in part 4's first commit.
4. The financial faults not fixed are one piece of work:
   `RATE` at long terms, where an amount is lost and at a
   double root; `FV`, `PV`, `IPMT` and `PPMT` where terms
   cancel; `#NUM!` where a step passes the doubles. Planning
   puts to the maintainer, with part 4's scope, whether it is
   done before 0.5.0.

5. The session read planning's sentences against the records
   and against runs of v0.4.0, of e7eda0b and of main, and held
   the commit for three that were wrong or said too much: that
   no fault is reported (a refusal is); that a 0 with a sign
   was written "on main" (0.4.0 wrote it too); that nothing is
   left of `RATE`'s fault near -1 (a lost amount is). Planning
   corrected them and three more. Those runs go into a record,
   `records/logs/m14p3-close/`, since the changelog and the page
   rest on them: the calls, the three commits, what each gave.

The close-out: the record of item 5, first, since the doc
commit cites it; a doc commit of this section with the
changelog, the page and the ROADMAP; the gate and the privacy
scan of the whole range at the last commit; planning's word
naming the tip; the maintainer's authorisation typed in the
implementing session, naming main; one push of main, no tag;
the remote, ci and msrv read back.

