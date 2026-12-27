# M14 part 1 P1: the design note (specs/0074, "The stored names (P1)")

Written at c667a48 (the doc commit of specs/0074 67b0aad2... and ROADMAP
442ba831...). No code yet, no corpus run. Everything below is a proposal
for planning's reading. The probe files named here are beside this note,
in `note-probe/`.

In short: all 31 names exist and take the form below. 28 are stored with
`_xlfn.` and sourced; 2 are stored without a prefix (`NETWORKDAYS.INTL`,
`WORKDAY.INTL`); 1, `XMATCH`, has no Microsoft documentation of its stored
form (ASK 1). The lexer and the parser read all 31 today. The `refs`
feature needs no change. LibreOffice computes all 31.

## 1. The names, their versions and their sources

Read 2026-12-27, each page by its title:

- The stored form: "[MS-XLSX]: Functions" (section 2.2.3, Microsoft
  Learn), a list of the future functions as a file writes them. It was
  also compared with the rule `future-function-list` of "[MS-XLSX]:
  Formulas" (section 2.2.2).
- The version: "Excel functions (alphabetical)" (Microsoft Support):
  "Version markers indicate the version of Excel a function was
  introduced." Also compared with "Excel functions (by category)".

| # | Function | Stored as | In 2.2.3 | In 2.2.2's rule | Version (alphabetical) | Version (by category) | LibreOffice |
|---|---|---|---|---|---|---|---|
| 1 | `IFS` | `_xlfn.IFS` | yes | no | 2019 | 2019 | computed |
| 2 | `IFNA` | `_xlfn.IFNA` | yes | yes | 2013 | 2013 | computed |
| 3 | `XOR` | `_xlfn.XOR` | yes | yes | 2013 | 2013 | computed |
| 4 | `SWITCH` | `_xlfn.SWITCH` | yes | no | 2019 | 2016 | computed |
| 5 | `CONCAT` | `_xlfn.CONCAT` | yes | no | 2019 | 2019 | computed |
| 6 | `TEXTJOIN` | `_xlfn.TEXTJOIN` | yes | no | 2019 | 2019 | computed |
| 7 | `NUMBERVALUE` | `_xlfn.NUMBERVALUE` | yes | yes | 2013 | 2013 | computed |
| 8 | `UNICHAR` | `_xlfn.UNICHAR` | yes | yes | 2013 | 2013 | computed |
| 9 | `UNICODE` | `_xlfn.UNICODE` | yes | yes | 2013 | 2013 | computed |
| 10 | `MAXIFS` | `_xlfn.MAXIFS` | yes | no | 2019 | 2019 | computed |
| 11 | `MINIFS` | `_xlfn.MINIFS` | yes | no | 2019 | 2019 | computed |
| 12 | `XLOOKUP` | `_xlfn.XLOOKUP` | yes | yes | 2021 | 2021 | computed |
| 13 | `XMATCH` | `_xlfn.XMATCH` | NO | no | 2021 | 2021 | computed |
| 14 | `ISFORMULA` | `_xlfn.ISFORMULA` | yes | yes | 2013 | 2013 | computed |
| 15 | `STDEV.S` | `_xlfn.STDEV.S` | yes | yes | 2010 | 2010 | computed |
| 16 | `STDEV.P` | `_xlfn.STDEV.P` | yes | yes | 2010 | 2010 | computed |
| 17 | `VAR.S` | `_xlfn.VAR.S` | yes | yes | 2010 | 2010 | computed |
| 18 | `VAR.P` | `_xlfn.VAR.P` | yes | yes | 2010 | 2010 | computed |
| 19 | `MODE.SNGL` | `_xlfn.MODE.SNGL` | yes | yes | 2010 | 2010 | computed |
| 20 | `PERCENTILE.INC` | `_xlfn.PERCENTILE.INC` | yes | yes | 2010 | 2010 | computed |
| 21 | `QUARTILE.INC` | `_xlfn.QUARTILE.INC` | yes | yes | 2010 | 2010 | computed |
| 22 | `RANK.EQ` | `_xlfn.RANK.EQ` | yes | yes | 2010 | 2010 | computed |
| 23 | `RANK.AVG` | `_xlfn.RANK.AVG` | yes | yes | 2010 | 2010 | computed |
| 24 | `COVARIANCE.P` | `_xlfn.COVARIANCE.P` | yes | yes | 2010 | 2010 | computed |
| 25 | `COVARIANCE.S` | `_xlfn.COVARIANCE.S` | yes | yes | 2010 | 2010 | computed |
| 26 | `CEILING.MATH` | `_xlfn.CEILING.MATH` | yes | yes | 2013 | 2013 | computed |
| 27 | `FLOOR.MATH` | `_xlfn.FLOOR.MATH` | yes | yes | 2013 | 2013 | computed |
| 28 | `ISOWEEKNUM` | `_xlfn.ISOWEEKNUM` | yes | yes | 2013 | 2013 | computed |
| 29 | `DAYS` | `_xlfn.DAYS` | yes | yes | 2013 | 2013 | computed |
| 30 | `NETWORKDAYS.INTL` | `NETWORKDAYS.INTL` | yes | yes | 2010 | 2010 | computed |
| 31 | `WORKDAY.INTL` | `WORKDAY.INTL` | yes | yes | 2010 | 2010 | computed |

The table is generated from the saved pages (`note-probe/pages/`) and the
probe's output. "computed" is section 4's.

What the sources do not settle:

- `XMATCH`: its version is sourced, its stored form is not. It is in
  neither section of [MS-XLSX], where `XLOOKUP`, of the same version, is
  in both. Two things point to `_xlfn.XMATCH`, neither of them Microsoft
  documentation: a user's post in the Microsoft Tech Community lists the
  name among those Excel made in a workbook, and LibreOffice reads
  `_xlfn.XMATCH`, writes it back so, and gives `#NAME?` for the bare name.
- `IFS`, `SWITCH`, `CONCAT`, `TEXTJOIN`, `MAXIFS` and `MINIFS` are in the
  list of 2.2.3 and not in the rule of 2.2.2. The rule leaves them out;
  it gives them no other form. The note takes 2.2.3.
- `SWITCH`: 2019 on the alphabetical page, 2016 on the page by category.
  Its own page, "SWITCH function", names Excel 2019 as the oldest version
  it applies to, so the note takes 2019. No code depends on it.

## 2. What the lexer and the parser do today

Shown by a program outside the tree (`note-probe/probe-main.rs`, built
against c667a48) that ran `emend::refs::spans`, `parser::parse` and
`parser::print_back` over 65 formulas (`note-probe/cases.tsv`): the 31 in
their stored form, the 31 in the other form (without the prefix, or with
it for the two that have none), and `SUM`, `_xlfn.SUM` and `_xlfn.NOPE`.

- 65 of 65: the first span is a function name.
- 65 of 65: the tree is one unqualified call whose name is the whole
  written name, prefix and dots included.
- 65 of 65: printed back byte for byte.

So no change to the lexer, the parser or emend's `refs` feature. The core
is not touched and its budget stays 420120. P1 adds this as a test in
`parser/tests.rs`.

## 3. The rule: a function is computed in its stored form alone

Confirmed as the rule. It is not what the code does today:

- `eval::call` finds a name whole, so `_xlfn.SUM` is not `SUM` to it.
- `recalc::calls` takes the prefixes off before `classify` looks the name
  up, so `_xlfn.SUM` counts as listed there.

The probe recalculated its workbook. `_xlfn.SUM(D1:D5)` came back
`Refused(Function)`, not kept as `other_function`. The 27 other fed
formulas with a name outside the 141 came back `Kept("other_function")`.
And once `IFS` were in the table bare, a bare `IFS(...)` would be listed
by `classify` whether or not the evaluator computes it.

The change, in `emend-calc` alone:

1. `FUNCTIONS` holds a newer function under its stored name in upper case
   (`_XLFN.IFS`; `NETWORKDAYS.INTL` bare). `functions::find` compares the
   whole name already and does not change.
2. `classify` looks up the whole written name. The names with the prefix
   taken off are still used for `RECALCULATED` and `READS_OUTSIDE`:
   `RANDARRAY` is in the second and is stored `_xlfn.RANDARRAY`.
3. The effect: `_xlfn.SUM` moves from `Refused(Function)` to
   `Kept("other_function")`. The bare form of the 29 and the prefixed form
   of the two stay kept as `other_function`, as today.

Case is ignored in a prefix as in a name, as today. A name Excel stores as
`_xlfn._xlws.` is none of the 31 and stays `other_function`.

LibreOffice agrees with the rule: it gave `#NAME?` for `_xlfn.SUM` and
for 30 of the 31 other forms. The 31st, bare `IFNA(NA(),7)`, gave `#N/A`:
its argument's error came first. What Excel does is part 4's question.

`tools/calc-survey` compares whole names in `compare/whole.rs`, so it
follows the table. Its survey (`analyse.rs`) uses the standard's list and
counts any of the 31 as `other_function`; P1 does not change that.

## 4. The pinned LibreOffice image

The image (3f9baefc6e23, 25.2.3) computes all 31. Each stored form was
written with the cached text `stale`, converted once by the route of
`specs/0068` P3, and gave the value expected for its one case
(`note-probe/lo-read.txt`; 31 of 31, and the control `SUM`). It wrote each
stored name back unchanged. This shows that the image has each function,
not that its rules are Excel's. No function goes to part 4 unread.

## 5. P1's code

- The names not yet computed: a second table, `NEWER`, of the stored
  names. A name in it is recognised (not `other_function`) and refused
  before its arguments are counted or read. P2 and P3 move each name to
  `FUNCTIONS`, with its argument limits. `FUNCTIONS` stays at 141 in P1,
  so the crate's texts and the tools' per-function keys do not move.
- The class proposed: `Class::NotYetComputed`, key `not_yet_computed`,
  added to `Class::ALL` (22 to 23), with the function's stored name in the
  refusal. When P3 empties `NEWER`, the table and the class are removed,
  so 0.5.0 does not carry them.
- The effect on a workbook: a fed cell calling one of the 31 goes from
  `Kept("other_function")` to `Refused(not_yet_computed)`. Its cached
  value is kept and the workbook asks for a recalculation, both as today.
- Tests, on both targets: the 31 stored forms lexed, parsed and printed
  back; each recognised and refused under the class, in lower and mixed
  case too; the 31 other forms and `_xlfn.SUM` kept as `other_function`;
  a formula with `_xlfn.RANDARRAY` still fed by every edit; `NEWER` and
  `FUNCTIONS` share no name.

## 6. ASKs

1. `XMATCH` has no Microsoft source for its stored form. Proposed: take
   `_xlfn.XMATCH`, and have part 4's Excel check confirm it. The
   alternative is that the maintainer saves one workbook with an `XMATCH`
   in desktop Excel now, and the stored text is read from it.
2. `NETWORKDAYS.INTL` and `WORKDAY.INTL` are stored without a prefix.
   Does this count under decision 3 as "a form the list did not expect",
   which returns to the maintainer? The spec allows for it ("with the
   prefix or without"), so proposed: no, recorded as found.
3. The spec says the corpus counts must not move because
   `function.prefixed` is 0. That does not cover those two names: a
   corpus formula calling one would be counted in `function.other` (207)
   and would move in P1. `specs/0068` reads the 207 as a user's own or an
   add-in's functions, and the record does not print their names. Proposed:
   P1's dry run counts the calls of these two names, as counts only, under
   `specs/0073` ruling A 1. If it is not 0, planning rules on the expected
   counts before the logged run.
4. The class `not_yet_computed` and its removal in P3: accepted?
5. `_xlfn.SUM` moving from refused to kept changes 0.4.0's behaviour. It
   is what the spec's rule asks for. Does it need a changelog line in
   part 4?
