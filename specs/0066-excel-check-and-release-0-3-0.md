# 0066: the Excel check, the documents and the release of 0.3.0

Status: APPROVED 2026-12-14 (the maintainer, in the planning
session: decisions 1 to 3, each A). Milestone 11, part 6.
Follows `specs/0065-calc-recalculation.md`. Working spec;
rulings are appended below.

## Goal

Release 0.3.0: `emend` with the features `numfmt` and `cache`,
and the new crate `emend-calc`, which evaluates the 52 listed
functions the corpus uses and recalculates what an edit feeds.
Desktop Excel checks the release before the publish (Milestone
11, decision 4). The check covers every function the corpus
does not prove and every rule parts 2 to 5 marked for Excel.
The documents say what is calculated, what keeps its cached
value, and what was measured.

## Facts at drafting (HEAD da7796a)

- origin `main` is 38bc04a. da7796a (part 5's close-out record)
  is local and goes with this part's push. Tags v0.1.0, v0.1.1,
  v0.1.2, v0.2.0.
- The manifest of `emend` reads 0.2.0. The manifest of
  `emend-calc` reads 0.0.0 with `publish = false`, and the
  crate has no README of its own.
- The core's budget is 456360 under the ceiling 458752. The
  feature `cache` costs 11320 (`records/logs/m11p5-p4b`).
- Of the 52 functions, cells of workbooks Excel wrote prove 24.
  The other 28 are implemented and marked unproven
  (`specs/0063` decision 2).
- The rules marked [C] are spread over the rulings of
  `specs/0062` to `specs/0065` and the READMEs of their
  records. No one list holds them yet.
- No Excel on the development machine. The opener
  `scripts/excel-check-open.ps1`, the generator
  `tools/excel-set`, the comparison
  `scripts/excel-check-compare.py` and the template
  `records/excel-check-template.md` stand from Milestone 10.
- `CHANGELOG.md` holds an "Unreleased" section. `README.md`
  and `docs/` say nothing of calculation yet.

## Decisions (maintainer, 2026-12-14)

1. A. The Excel check runs as for 0.2.0: a generated, fictional
   set with scripts. Excel opens emend's outputs, calculates
   the same inputs itself, and a tool compares the two. No
   corpus workbook goes to the Excel machine.
2. A. The set covers everything marked: one case for each of
   the 28 unproven functions and one for each rule marked [C].
3. A. A value Excel gives that `emend-calc` does not is fixed
   in `emend-calc` to follow Excel, and the set is checked
   again. The maintainer is asked only when planning would
   document a difference as a limit, or when a fix reaches
   outside `emend-calc`.

## The list (P1)

P1 writes no code. The implementing session reads the rulings
of `specs/0062` to `specs/0065` and the READMEs of every record
under `records/logs/m11p*`, and writes one list. Each item has:

- a number;
- its kind: an unproven function, or a marked rule;
- where it was marked (the spec and ruling, or the record);
- the rule as `emend-calc` implements it, in one sentence;
- a fictional case that shows it: the cells, the formula, and
  the value `emend-calc` gives;
- whether Excel can show it through a script, or only by eye.

The list also names, apart, the items the release texts owe
(`specs/0064` ruling P 2, `specs/0065` ruling Z 3) and each limit
a document must state.

Then a stop. Planning reads the list against the specs, rules
on what joins the set, what is merged and what cannot be
checked in Excel at all, and the list is committed as a record.
A marked item that P1 misses and a later phase finds is a
finding.

## The set, the scripts and the stage (P2)

`tools/excel-set` generates the set from the list. Every value
in it is fictional. Three groups:

1. Functions. For each of the 28, a sheet of calls that covers
   its argument forms, its errors and its edges, as its unit
   tests do. Each of the 24 proven functions gets one plain
   call, as a control of the instrument.
2. Rules. One case per marked rule of the list.
3. Recalculation. Inputs with a chain of formulas, a defined
   name, a table reference, a shared formula and a cycle. For
   each, the edit, and emend's output after `recalculate`. One
   case where a fed formula cannot be evaluated, so the flag is
   set; one with a formula that has no cached value; one whose
   chain was dropped.

For each case the stage holds the input, emend's output where
there is an edit, and a results file of the values `emend-calc`
gives, written by the generator from the same run.

The opener gains what it needs by a numbered change. Nothing is
saved on the Excel machine in any mode.

- Read mode. Opens each of emend's outputs and writes whether a
  repair prompt appeared, and the value Excel shows for each
  listed cell.
- Excel-does-it mode. Opens each input, asks Excel for a full
  calculation, makes the same edit where the case has one, and
  writes each listed cell's value and its formula text.
- A number is written so that it reads back as the same double.
  An error is written by its name, a text in full, a boolean as
  such, an empty cell as empty.

A function that reads today's date is given the date through
the case, as `specs/0064` decision 2 has it, and its case is
written so the answer does not depend on the day of the check.
Where that cannot be done, the item is checked by eye and the
checklist says how.

The checklist file lists what only the eye can see, each with
one line to fill.

The stage is `<corpus>/work/excel-check-m11-<utc-date>/` with
its zip beside it. The zip's byte count and sha256 are printed.
The scripts cannot be run here. The by-hand fallback of the
template stands for a step a script fails, and such a failure
is recorded and is no finding against emend.

## The maintainer's check and the record (P3)

As `specs/0058` "The maintainer's check and the record (P3)".
The zip is carried, Excel closed, the opener run in its modes,
the checklist filled, and the results files and the machine
section brought back under the stage. Planning assembles
`records/excel-check-m11-<utc-date>.md`. The implementing
session writes it byte for byte and commits it with the logs.

The comparison tool reads, per listed cell, the value
`emend-calc` gave and the value Excel gave, by the rule of
`specs/0062` decision 1: the same double, or equal to 15
significant digits. The kind of value must be the same.

Gate:

- a repair prompt or a refusal on any output;
- a cell where the two values differ, in kind or by the rule;
- a control cell of a proven function that differs (the
  instrument is then in doubt, and the round stops there);
- a recalculation case where Excel's values after its own edit
  differ from emend's output.

By decision 3 each gate item of the second and fourth kind is
fixed in `emend-calc`, with a test that holds Excel's value,
in a phase P3a. The set is generated again and the maintainer
checks the cases that changed in a second round. Planning asks
the maintainer before any item is documented as a limit in
place of a fix, and before any fix outside `emend-calc`.

Recorded, gating nothing: a difference in a formula's text
alone; what Excel shows for emend's output before it
calculates. Each is counted by cause.

A function whose case agrees is proven by the Excel record. The
documents then give two counts: proven by the corpus, and
proven by the Excel check.

## The release texts and the manifests (P4)

- `emend` reads 0.3.0. `emend-calc` reads 0.3.0, loses
  `publish = false`, depends on `emend` 0.3.0, and carries the
  package fields `emend` carries, a README and the two licence
  files. The lock agrees.
- `README.md`: a section on calculation with one example; the
  feature rows `numfmt` and `cache`, each with its cost; the
  limits. A sentence about agreement cites the figure for the
  workbooks Excel wrote (`specs/0062` ruling N) and names its
  record.
- A page `docs/calculation.md`: the 52 functions, each marked
  by what proves it; the public call `recalculate`, what it
  writes, what it keeps and when it sets the flag; what keeps
  its cached value and is reported (array formulas, references
  into other workbooks, names outside the standard's list); the
  limits of `specs/0065` P 4, Q 1, Q 5, V 7 and V 8; the Excel
  record's results.
- `docs/measurements.md`: the figures of P3's and P4b's records
  of part 5, the LibreOffice proof, and the sizes, each beside
  its record.
- `CHANGELOG.md`: "## 0.3.0 (<date>)" takes the "Unreleased"
  entries and adds `emend-calc`, the two features, and the
  fixes of this part.
- The crate documents of both crates agree with the README. The
  docs build with every feature and with none.
- The packaging dry run of both crates. `emend-calc` cannot be
  verified against a registry copy of `emend` 0.3.0 that does
  not exist yet. The implementing session reports how its dry
  run reads the dependency, and planning rules at the stop.
- Whether the name `emend-calc` is free on the registry is read
  on the maintainer's word in the implementing session. No
  session sends a registry request before that word.

## Close-out push

As `specs/0058` "Close-out push" with `v0.3.0`: the range from
38bc04a as an exact list; the lightweight tag on the tip, made
after the pre checks pass; one `git push origin main v0.3.0`
after planning's word and the maintainer's typed authorisation
naming the branch and the tag; the whole-history private
content scan at the tag; the runs of the pushed commit; the
post mode; the record under `records/logs/m11p6-close`. The
driver corrects the phase note of `specs/0065` ruling AB 2.

## The publication and its verification (P5)

The maintainer publishes from a clean clone of `v0.3.0` with
their own token, which no session sees: `emend` first, then
`emend-calc`. The read-back, for each crate, compares the crate
file with the index and every packaged file with the tag's
tree. File modes are as the maintainer accepted for 0.2.0. The
versions 0.1.0 to 0.2.0 of `emend` are still listed and not
yanked.

## Acceptance

- The list is committed, and every item of it is in the set, or
  ruled out by planning with its reason.
- The Excel record is committed. Each gate item is fixed and
  checked again, or decided by the maintainer.
- The core is under its ceiling at the release commit, and both
  crates build and test on the host and on
  `i686-unknown-linux-musl`.
- The documents cite only records that exist.
- `v0.3.0` is pushed, the runs are green, the history scan has
  0 findings, and both publications read back equal.

## Phases

Each phase as `specs/0001` "Rules for every phase". Target root
`<home>/.cache/emend-build/m11p6-pN/target`.

| Phase | Content | Status |
| --- | --- | --- |
| P1 | doc commit (this spec, `specs/0065`, `ROADMAP.md`); the list; a stop; the list's record | briefed 2026-12-14 |
| P2 | the generator, the opener's change, the comparison, the checklist, the stage and its zip | not started |
| P3 | after the maintainer's check: the record, the comparison, the gate items | not started |
| P3a | the fixes that follow Excel, the set generated again, the second round | not started |
| P4 | the manifests, the README, the pages, the CHANGELOG, the crate documents, the packaging dry run | not started |
| Close | the close-out push with the tag `v0.3.0`, carrying da7796a | not started |
| P5 | the two publications verified | not started |

## Out of scope

Array formulas, references into other workbooks and names
outside the standard's list (each keeps its cached value and is
reported); a whole-workbook call in the public interface
(`specs/0065` decision 2); functions beyond the 52; rendering;
any corpus workbook on the Excel machine.
