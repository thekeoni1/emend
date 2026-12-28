# 0075: Milestone 14 part 2, math and statistics

Status: written 2026-12-28 under the milestone's decisions (the
maintainer, in the planning session, 2026-12-27: the scope, the
proof and release, and the lists of 102 by name).
Follows `specs/0074-calc-newer-functions.md`.

Part 2 gives `emend-calc` 47 functions of the standard's list:
24 of math and 23 of statistics.

## Goal

1. Implement the 47 functions.
2. Prove each against a second implementation: a generated,
   fictional workbook of cases, calculated by the pinned
   LibreOffice image, compared with `emend-calc`'s values.
3. Measure the size.

Part 2 writes no document sentence and releases nothing. The
Excel check of these functions is part 4's.

## Facts at drafting

- Part 1 is pushed: origin `main` at 39461a2, `ci` 52229267074
  and `msrv` 52229267063 success, the tag `v0.4.0` unchanged at
  c819ec8 (read by planning 2026-12-28).
- `emend-calc` computes 172 function names, eight of them second
  names of an older function (`specs/0074`, P3).
- Its size at 87c826f: 353152 section bytes with `recalculate`
  not linked, 488320 with it linked
  (`records/logs/m14p1-p4/README.md`). The core's budget is
  420120.
- Whether the corpus calls any of the 47 is not read here. P1's
  design note gives, from the survey's counts by name over the
  39, the calls of each of the 47. Every corpus count that moves
  is then explained by those calls and by nothing else.
- Each of the 47 is in the list the tools hold
  (`tools/ref-survey/src/functions.rs`) and is stored with no
  prefix.

## The 47

- Math (24): `SIN`, `COS`, `TAN`, `ASIN`, `ACOS`, `ATAN`,
  `ATAN2`, `SINH`, `COSH`, `TANH`, `ASINH`, `ACOSH`, `ATANH`,
  `DEGREES`, `RADIANS`, `EVEN`, `ODD`, `FACT`, `COMBIN`,
  `PERMUT`, `QUOTIENT`, `GCD`, `LCM`, `SQRTPI`.
- Statistics (23): `AVEDEV`, `DEVSQ`, `GEOMEAN`, `HARMEAN`,
  `TRIMMEAN`, `STDEVA`, `STDEVPA`, `VARA`, `VARPA`, `COVAR`,
  `PEARSON`, `RSQ`, `STEYX`, `FORECAST`, `SKEW`, `KURT`,
  `PERCENTRANK`, `STANDARDIZE`, `FISHER`, `FISHERINV`,
  `SUMX2MY2`, `SUMX2PY2`, `SUMXMY2`.

## What carries from part 1

These hold in every phase, and each design note says how it
meets them:

- A function follows the rules the 172 follow: the coercion of
  `specs/0062`, the array-argument rule of `specs/0063` ruling
  I, an error argument returned, a refusal under a counted class
  where a rule is not implemented.
- A rule Microsoft's page states is marked as stated, with the
  page's title. A rule it does not state is a choice: it gets a
  tagged case in P3 and goes to part 4's Excel check.
- Every reader of a function the phase changes is named in the
  note and in the stop report, with what it does after the
  change (`specs/0074` ruling D 6).
- A sentence that a rule has a test names the test. For each new
  argument place, each new check and each argument limit the
  driver changes the rule in a copy and shows the named test
  fail (`specs/0074` rulings K 3 and O 3).
- A behaviour of `recalculate` is proved by a test of
  `recalculate` (`specs/0074` ruling F 4): each of the 47
  computed and written, and fed by an edit in an argument.
- A claim that older behaviour is unchanged names the test or
  the corpus count that shows it (`specs/0074` ruling O 2). The
  driver compares the four older case files, `0068` to `0074`,
  at 39461a2 and at the code commit.
- Every corpus run follows `specs/0073` ruling A 1: the tools
  read copies outside the tree, and the driver checks the corpus
  against its manifest before and after and stops on a
  difference.
- The driver keeps its temporary files under the run's own
  directory (`specs/0074` ruling N 2).

P1's first code commit also makes a panic a failure in the test
of the 31's argument counts (`specs/0074` ruling R 4).

## Math (P1)

The 24 functions.

- The trigonometric and hyperbolic functions and their inverses
  give `#NUM!` outside their domain: `ASIN` and `ACOS` outside
  -1 to 1, `ACOSH` below 1, `ATANH` at or past -1 and 1.
  `ATAN2(0,0)` is `#DIV/0!`. The note states the size of
  argument past which Excel gives `#NUM!` for `SIN`, `COS` and
  `TAN`, with its source, or marks it a choice.
- The same double on both targets. The host and i686 musl may
  link different math routines. The note says which routines
  each function uses, whether the two targets can differ in the
  last digits, and how a test shows they do not. It says the
  same of `EXP`, `LN`, `LOG`, `LOG10` and `POWER`, computed
  since 0.4.0.
- The last digits against Excel are not known before part 4. A
  difference there is ruled then, as the financial functions'
  was in `specs/0071`.
- `DEGREES` and `RADIANS` convert by pi as `PI` gives it.
- `EVEN` and `ODD` round away from 0 to the next even or odd
  whole number.
- `FACT` truncates its number; below 0 is `#NUM!`, and so is a
  result past the doubles. `COMBIN` and `PERMUT` truncate both
  numbers and give `#NUM!` for a number below 0 or a chosen
  count above the number. The note states how each is computed
  so that a result that is a whole number is exact where a
  double can hold it.
- `QUOTIENT` truncates the quotient toward 0; a divisor of 0 is
  `#DIV/0!`.
- `GCD` and `LCM` truncate their numbers, take areas, and give
  `#NUM!` for a number below 0. The note states the largest
  number each takes and the result past it.
- `SQRTPI` gives `#NUM!` below 0.
- A result that is not finite is `#NUM!`.
- Tests on both targets: each function, each argument rule, each
  error it returns.

## Statistics (P2)

The 23 functions.

- `AVEDEV`, `DEVSQ`, `GEOMEAN`, `HARMEAN`, `SKEW` and `KURT`
  take the cells `AVERAGE` takes. `GEOMEAN` and `HARMEAN` give
  `#NUM!` for a number at or below 0. `SKEW` needs three numbers
  and `KURT` four, and a standard deviation that is not 0; else
  `#DIV/0!`.
- `TRIMMEAN` takes a percent from 0 to below 1, else `#NUM!`,
  and drops the count the page states, rounded down to an even
  number.
- `STDEVA`, `STDEVPA`, `VARA` and `VARPA` take the cells
  `AVERAGEA` takes.
- `COVAR` is a second name of `COVARIANCE.P`'s value, as
  `specs/0074` P3 foresaw. `PEARSON` is `CORREL`'s rule; the
  note says whether it is a second name.
- `RSQ`, `STEYX` and `FORECAST` pair their two areas as `SLOPE`
  does. The note states each one's errors for too few pairs and
  for no variance.
- `PERCENTRANK` takes a significance, 3 when not given, and
  truncates its result to it. The note states the result for a
  value between two of the array's, and outside them.
- `STANDARDIZE` gives `#NUM!` for a deviation at or below 0.
  `FISHER` gives `#NUM!` at or past -1 and 1.
- `SUMX2MY2`, `SUMX2PY2` and `SUMXMY2` pair their two areas and
  give `#N/A` for unequal counts.
- Tests on both targets, as P1.

## The reference run and the size (P3)

As `specs/0074` P4, over the 47:

- One case file, `tools/calc-survey/cases/0075.txt`, of
  fictional cases: at least five a function, covering each
  argument rule and each error of P1 and P2, with a tagged case
  for each choice.
- The pinned LibreOffice image recalculates it; `emend-calc`
  recalculates the same cells; the run counts agree, differ and
  refused by function.
- A difference has its cause found. It ends as a fix, or as a
  tagged case for part 4's Excel check. A tag that names a
  LibreOffice cause is used only where Microsoft's page states
  the rule LibreOffice departs from; anything else is a choice.
  No case is dropped to make the count agree.
- Controls: a case with a wrong expected value must be counted
  as a difference; the count of cases read equals the count
  written.
- Size: the two consumer costs at 39461a2 and at the code
  commit, in one run at one path.

## Acceptance

- P1 and P2: the tests pass on both targets; the gate passes;
  `emend-calc` depends on emend alone and holds no `unsafe`; the
  core budget is unchanged at 420120.
- P3: every difference fixed or tagged for part 4; the table by
  function in the record; the size with its commit.
- The whole-workbook recalculation over the 39 gives the counts
  of `records/logs/m14p1-p3/README.md` but for the lines the
  calls of the 47 move, each named with its count.

## How each phase runs

As `specs/0074`: a doc commit (rule GN), a design note outside
the tree, planning's word to code, the code, ONE dry run, a stop
report, planning's reading, planning's word, one logged run, the
independent check, the record commit local, STOP. A failed run
needs a named fix before another. A fault in a commit is fixed
by a new commit. A word given by message is handed to the
independent check as a file. The close-out pushes main with no
tag.

## Phases

| Phase | Scope | Status |
|---|---|---|
| P1 | math (24) | design note awaited |
| P2 | statistics (23) | |
| P3 | the reference run, the size | |
| Close | the close-out push, no tag | |

## Out of scope

The other 24 of the standard's list and the limits to fix (part
3). The documents, the Excel check and the release (part 4). The
probability distributions and the functions that return an
array. Any change to the core's budget.
