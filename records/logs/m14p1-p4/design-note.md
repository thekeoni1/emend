# M14 part 1 P4: the design note (specs/0074, ruling O 4)

Written at 0ff86cd. No code yet, no corpus run. P4 is the reference run over
the 31, the size, and the four tests carried from P3.

In short: one new case file, `tools/calc-survey/cases/0074.txt`, of about 366
lines; the case tool reads it as it is; no code of a crate changes unless a
difference shows a fault. Four ASKs are at the end.

Two probes were run for this note, outside the tree, under `note-probe/`:

- 30 fictional cases of the forms most likely to trouble the tool, written by
  `--cases-write`, recalculated by the pinned image and read back by
  `--cases-compare` (`p.txt`). All 30 were read, both controls came back 6.
  The stored names, a surrogate from `UNICHAR` and a whole column of a block
  do not break the route.
- The three older case files by the code of dd3c9f7 (0.4.0's code and
  Milestone 13's trims) and by today's (`older/`): see section 4.

"LO" is the pinned LibreOffice image, 25.2.3. What it gives is evidence about
LibreOffice, not about Excel.

## 1. The first commit: the four tests of ruling O 1

Named `p3_...`, in the files of the functions they test. Tests alone change.

| Test | What it holds | The driver's change that must make it fail |
|---|---|---|
| limits of the 31 | a table in the test: stored name, fewest, most, step (2 for `IFS`, `MAXIFS`, `MINIFS`). For each count from 0 to fewest + 1 and from most - 1 to most + 2, the call is refused as `argument_count` exactly when the table says so. All failures are gathered, so one run names every function that is wrong | four copies of `FUNCTIONS`: every fewest raised, lowered, every most raised, lowered, by the step. In each, the message must name all 31 |
| `WORKDAY.INTL` | `(-1,5,"1111111")` is `#VALUE!`, not `#NUM!` | the seven-days-off check moved after the start's range |
| `COVARIANCE` | two pairs of 1E200 and -1E200 are `#NUM!` to both names. The false comment becomes "One pair of large numbers: 0" | the result given without the check for a number past the doubles |
| `DAYS` | "15-MAR" in either place, with no date given, is refused as `today_not_given`; also through `recalculate` | that branch gives `date_text_not_read` |

## 2. The case file

`0074.txt` has `0070.txt`'s form: ASCII, five fields, the two controls first,
every value fictional. The function field and the formula hold the stored
name (`_xlfn.IFS`), because the file's test reads a name whole and `.` before
`IFS` would hide it. A fourth test of the cases module reads the file: the
31 names and no other, at least five cases each, every listed tag used, no
marker inside a text. The tool's own code does not change.

The counts I plan:

| Function | Cases | Function | Cases | Function | Cases |
|---|---|---|---|---|---|
| `IFS` | 8 | `XLOOKUP` | 34 | `RANK.AVG` | 8 |
| `IFNA` | 8 | `XMATCH` | 12 | `COVARIANCE.P` | 10 |
| `XOR` | 8 | `ISFORMULA` | 8 | `COVARIANCE.S` | 8 |
| `SWITCH` | 12 | `STDEV.S` | 7 | `CEILING.MATH` | 22 |
| `CONCAT` | 10 | `STDEV.P` | 5 | `FLOOR.MATH` | 20 |
| `TEXTJOIN` | 14 | `VAR.S` | 5 | `ISOWEEKNUM` | 12 |
| `NUMBERVALUE` | 24 | `VAR.P` | 5 | `DAYS` | 16 |
| `UNICHAR` | 12 | `MODE.SNGL` | 7 | `NETWORKDAYS.INTL` | 24 |
| `UNICODE` | 6 | `PERCENTILE.INC` | 8 | `WORKDAY.INTL` | 22 |
| `MAXIFS` | 8 | `QUARTILE.INC` | 7 | | |
| `MINIFS` | 6 | `RANK.EQ` | 8 | | |

170 for P2's 14 and 194 for P3's 17: 364, and 366 with the controls. The
commit's own count is the one that stands.

Beside the tagged cases each function has: a plain value; each argument as a
number, a numeric text, another text, a boolean, an empty cell and an error
where its rule differs; two errors, for their order; each error of P2 and P3.
`NUMBERVALUE` names both separators in all cases but two, since LO reads one
argument by its own locale. `NETWORKDAYS.INTL` and `WORKDAY.INTL` each have a
case that subtracts the older function and must give 0.

Not plantable in one generated sheet, so held by their unit tests: a cell on
another sheet, a cell an array formula fills, a formula edited to a value, a
defined name, the 1904 date system.

## 3. A tag for each recorded choice

One tag a case, at least one case a tag. The letter is the ruling that
accepted the choice. Values are emend-calc's; "ref." is a refusal.

| Tag | Choice | Cases, among others |
|---|---|---|
| `H-empty-result` | a result written empty is 0 | `IFS(TRUE,)`, `SWITCH(1,1,)`, `IFNA(,5)` |
| `H-switch-equal` | `=` decides: no wildcard, 1 is not "1", an empty cell equals 0 | `SWITCH(1,"1",5,6)` 6; an empty cell against 0: 5 |
| `H-switch-near` | doubles, with no rule near 0 | `SWITCH(0.3,0.1+0.2,5,6)` 6 |
| `H-switch-error` | an error value reached before a match is the result | `SWITCH(1,NA(),5,1,7)` `#N/A` |
| `H-join-limit` | past 32767 `#VALUE!`, an error after it unseen | `CONCAT(REPT("a",32767),"b",NA())` |
| `H-join-delimiter` | spent only on an item joined; an error in one not reached unseen | delimiters `,` and `;` over "a","","b","c": `a,b;c` |
| `H-join-ignore-empty` | written empty it is FALSE | `TEXTJOIN(",",,"a","","b")` `a,,b` |
| `H5-join-expression` | `SUM`'s rule over an expression on an area | `CONCAT(area&"x")`, an area that meets the row and one that does not; `TEXTJOIN` the same |
| `H-numbervalue-form` | what is no number | "$5", "(5)", "5%5", "%", a date, "1e1,0" |
| `H-numbervalue-separator` | empty, or two alike: `#VALUE!`; `,` alone leaves no group | `("5","")`, `("1,5",",",",")`, `("1.5",",")` |
| `H-numbervalue-value` | a number is written, then read; a boolean is `#VALUE!` | `(2.5,",",".")` 25; `(TRUE)` |
| `H-unichar-invalid` | 65534 and 65535 are `#N/A` | both |
| `H-unichar-control` | computed, not writable | `UNICHAR(1)`, ref. `unwritable` |
| `H-unicode-empty` | `#VALUE!` | `UNICODE("")` |
| `H-lookup-kind` | the lookup value's kind alone is compared | `XLOOKUP("3",` numbers`)`; mode -1 over mixed kinds |
| `H-lookup-tie` | of equally near, the first in the search's direction | modes -1 and 1, both directions |
| `H-lookup-empty` | an empty cell finds the first empty cell | `XLOOKUP`, `XMATCH`; a whole column |
| `H-lookup-mode` | another mode, or 2 with a binary search, is `#VALUE!` | match 3, search 0, 2 with 2 |
| `H-lookup-optional` | an optional argument written empty is not given | `XLOOKUP(..,,,)` |
| `H1-shape` | other shapes refused | unequal lengths, a column against a row, a return area two wide: ref. `lookup_not_computed` |
| `H3-unsorted` | a binary search over an unsorted line refused | 2 and -2: the same ref. |
| `H3-binary-equal` | the last of equal values | 2 and -2 |
| `H6-not-found` | `if_not_found` evaluated though not needed | an error there with a match: the match; `DATEVALUE` of a text with a time there: ref. `date_text_not_read` |
| `H-isformula-error` | an error is itself | `ISFORMULA(1/0)` |
| `L-pair-left-out` | a pair with a text, a boolean or an empty cell is left out whole | both `COVARIANCE`s |
| `L-pair-shape` | as many cells in another shape pair by place | both |
| `L-pair-empty` | an argument written empty is `#VALUE!` | `COVARIANCE.P` |
| `L7-error-cell` | an error cell is the result, against one sentence of the page | the four of `STDEV.S` |
| `L-math-sign` | the significance's sign is not used | both `.MATH`, n of each sign |
| `L7-math-zero` | a significance of 0, or an empty cell, gives 0 | both, n of each sign |
| `L-math-default` | significance or mode written empty is 1 or 0; a mode of 0.5 is "not 0" | both |
| `L6-floor-mode` | not 0 changes the direction, against the page's remark | `FLOOR.MATH(-6.3,1,0)` -7, with 1 and -1: -6 |
| `L2-days-fraction` | the whole day of each | `DAYS(10.1,3.9)` 7 |
| `L3-days-text` | `DATEVALUE`'s reading | `DAYS("5",3)` `#VALUE!`; a text with a time: ref. |
| `L-days-order` | both arguments' errors before a day out of range | `DAYS(-1,1/0)` `#DIV/0!` |
| `L-days-empty` | an empty cell or argument is 0 | `DAYS(,3)` -3 |
| `L4-boolean` | `#VALUE!` in the `.INTL` pair and `ISOWEEKNUM`; 1 or 0 in `DAYS` | one a function, the weekend included |
| `L5-weekend-number` | a number not listed is `#NUM!` | 0, 8, 10, 18, -1 |
| `L-weekend-default` | written empty it is 1; an empty cell is 0, so `#NUM!` | both functions |
| `L-weekend-fraction` | truncated | 1.9 |
| `L-weekend-all-off` | `#VALUE!` to `WORKDAY.INTL`, for 0 days too | days 5 and 0 |
| `L-intl-order` | the weekend's form before a date out of range | `NETWORKDAYS.INTL(-1,5,"x")`, `WORKDAY.INTL(-1,5,"1111111")` |
| `M2-days-toward-0` | a count of days truncates toward 0 | `WORKDAY.INTL(..,-5.9,1)` |
| `D11-now-no-date` | the tool's tag for a run given no date | `DAYS("15-MAR",3)`: ref. `today_not_given` |

A date text with no year is planted in that one case alone: with a date
given, LO and Excel would take the year of the day they run.

## 4. The run

The route of `specs/0070` P3, on this file:

1. `--cases-write`; one run of the pinned image, no network, the cases mounted
   read only; `--cases-compare`.
2. Controls: cases read equal cases written; none still `stale`; both controls
   back at 6; the counts add up; one planted wrong value gives exactly one
   difference more, by its id.
3. The table by function (read, agree, differ, refused), the 31 each present.
   A function the image does not compute is listed apart. P1's probe found
   none.
4. Every difference and refusal is printed with both values. One with no tag
   is a FINDING. A tagged case that agrees is listed. A case tagged with an
   LO cause that agrees is a FINDING.
5. The older case files, as the evidence ruling O 2 asks for. The driver
   builds `calc-survey` at dd3c9f7 and at the code commit, and
   `--cases-results` prints each one's own values over `0068` to `0070`. In
   the probe the two outputs were equal byte for byte:

   | File | Lines | Refused in both |
   |---|---|---|
   | `0068.txt` | 432 | 0 |
   | `0069.txt` | 301 | 14 |
   | `0070.txt` | 145 | 9 |

   They hold 13 cases of `WORKDAY`, 17 of `WEEKNUM`, 15 each of `CEILING` and
   `FLOOR` and 34 of `MROUND`, which the corpus never reads. Limits: a
   refusal's class is not in that output, `dsum-11` is left out as not sent to
   Excel, and the files have no case of `NETWORKDAYS`, `RANK` or `SLOPE`.
   Those three are held by their tests and by the corpus counts.

The other lanes are P3's: the gate and the privacy scan with the temporary
directory on the main disk, the tests on both targets, the removals of
section 1, the budget (420120).

## 5. The size

The four consumers of `records/logs/m13p2-p2/consumers.sh` (`c-lexer`,
`c-eval`, `c-edit`, `c-recalc`), profile `size`, i686 musl:

| Cost | Subtraction | Last recorded, at 531c777 |
|---|---|---|
| `recalculate` not linked | `c-eval` - `c-lexer` | 332940 |
| `recalculate` linked | `c-recalc` - `c-edit` | 463316 |

The run builds them for dd3c9f7 and for the code commit in turn at one path,
since the directory alone can move a cost by up to 48 bytes (`specs/0073`
ruling D 3). `crates/`, `Cargo.toml` and `Cargo.lock` at dd3c9f7 are those of
the last trim, so its figures must be the recorded ones within 48 bytes; if
not, the run stops. The change is the difference inside the run. It covers P1
to P3 and the graph's fix together.

## 6. For part 4: what Excel is asked

The case file whole, by the opener's mode `cases12`. In particular:

- Every choice of section 3.
- Rules Excel gave for the older function, unread for the newer name: the
  eight second names, `COVARIANCE` as `SLOPE`, `IFNA`'s empty cell as
  `IFERROR`'s.
- `XMATCH`'s stored text (ruling A 1). The opener already writes the formula
  Excel holds. If Excel shows `_xlfn.` in it, it did not take the name.
- `CONCAT` and `TEXTJOIN` over an expression, stored as a plain formula
  (ruling H 5). The tool lists an `@` Excel adds.

Questions that are not cases of the 31 (ruling G 4; ASK 3):

- a prefixed name of the standard's list, `_xlfn.SUM(1,2)`;
- a bare newer name, `IFS(TRUE,1)`;
- an outer `SUBTOTAL` over a cell that calls a prefixed `SUBTOTAL`.

For part 4's documents, no question to Excel:

- a call in `OFFSET`'s first argument that reads a cell computed later is
  refused as `cell_refused` (ruling J 2);
- a call inside `ROW`, `COLUMN`, `ROWS` or `COLUMNS` gives its edges, so a
  formula can be stale that was computed before (ruling K 1);
- a prefixed name of the standard's list: kept in a formula's own text, as in
  0.4.0 inside a defined name (rulings A 5 and G 1);
- `ISFORMULA` of a stale cell is stale (H 4); `if_not_found` is always
  evaluated (H 6); `XLOOKUP`'s shapes and unsorted lines (H 1, H 3);
- `NUMBERVALUE` with no separator given reads as en-US.

## 7. ASKs

1. LO causes. Until now a cause was tagged only after a dry run and a ruling,
   which cost a second dry run. The probes of P2 and P3 already ran many of
   these forms in the same image. I propose to tag an LO cause in the first
   commit where a saved probe shows that same form's difference, and to leave
   every other case untagged. The causes seen: `LO-error-kind` (`#VALUE!` for
   another error), `LO-boolean-cell`, `LO-boolean-text` (1 for TRUE in a
   text), `LO-direct-argument`, `LO-date-range` (computes past the last day),
   `LO-long-text`, `LO-unichar` (0 and surrogates give a text) and
   `LO-separators` (one argument to `NUMBERVALUE`). The stop report lists each
   with its probe line. Accepted?
2. No corpus run in P4, as long as no code outside tests changes. The driver
   checks that from d9a3a62 on; P3's logged counts over the 39 are then of the
   same code. If a difference leads to a fix, the run is made under
   `specs/0073` ruling A 1. Accepted?
3. The three questions under "not cases of the 31" go into part 4's own lines.
   The third needs an input cell that holds a formula, which the case file
   cannot write. Accepted?
4. Excel may refuse to load a formula with a written value where it wants a
   reference, as it did for `dsum-11`. I expect it, untested, of
   `ISFORMULA(5)`, `ISFORMULA(1/0)`, `RANK.EQ(5,5)` and `RANK.AVG(5,5)`. I
   propose to list them under `# not-sent:` from the start and to ask Excel
   `ISFORMULA(IF(TRUE,5))` and `ISFORMULA(IF(TRUE,1/0))` instead. Accepted?
