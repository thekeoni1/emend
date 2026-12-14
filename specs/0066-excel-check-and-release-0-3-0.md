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
| P1 | doc commit (this spec, `specs/0065`, `ROADMAP.md`); the list; a stop; the list's record | DONE 2026-12-14 (doc 17163a1, record 52d303d, local; 28 functions, 87 rules, 15 owed texts, 30 limits; rulings A and B) |
| P2 | the generator, the opener's change, the comparison, the checklist, the stage and its zip | briefed 2026-12-14 (a design note and a stop first) |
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

## Planning ruling A: P1's list (2026-12-14)

Read: the doc commit 17163a1 (the three files hashed by
planning from the commit, each as briefed) and the draft list,
sha256 10f108b2, 1068 lines, in full. It holds 28 functions
(F), 85 rules (R, one of them with six cases), 15 owed texts
(T), 30 limits (L) and three groups found unmarked (X).

1. The list is accepted as the basis of the set, with the
   changes below. An F item's case is its head case. P2's
   sheet for a function also takes the cases of its unit tests
   (this spec, P2 group 1).
2. X1 and X2 join the set as rules R86 and R87, with a case for
   each choice they name. For two numbers compared, the cases
   include `=(0.1+0.2)=0.3`. `specs/0062` ruling H 4 sent that
   rule to its P3 and the corpus did not speak on it, so Excel
   does. X3 needs no item: its rules join the function sheets.
3. Files Excel itself would not write (R9, R38's third case,
   R68) go one case to a file, in a group of their own. What
   Excel does on open is recorded by eye. A repair prompt on
   one of these is recorded and gates nothing, since the file
   is the generator's and not emend's output.
4. Each cycle case that Excel warns on (R79 c, d and f) and
   R82 and R83 goes in a file of its own, so a prompt stops no
   other case. P2 proposes how the opener passes Excel's cycle
   warning. If it cannot, those cases are read by eye from the
   checklist.
5. R73: the case of 29 February is left out. The other three
   stay.
6. R50, and every case of a date text: the machine section of
   the record states Excel's version, build and the region
   Windows is set to. The opener reads and writes through the
   properties that do not follow the region.
7. R10, and every case that rests on implicit intersection
   (R8, R27, R41, R66, R72): the generator writes the formula
   as a plain cell formula with no array mark. The opener
   enters a formula through the property that keeps the older
   reading, and writes back the formula text Excel then holds,
   so a formula Excel took as an array formula is seen. Such a
   cell is classed apart and is no agreement. This is
   planning's reading of Excel, and the first round proves or
   corrects it.
8. A case where `emend-calc` refuses by a ruling (R9, R40, R50,
   R53, R55, R60, R62, R63, R65, R73, R75, R78 to R80 where a
   cell is stale) is no gate item. Excel's value is recorded
   beside the refusal, the cell keeps its cached value, and
   the document states the limit. Decision 3 speaks of two
   values that differ. This reading is planning's, and the
   maintainer may overrule it.
9. The marks that disagree:
   - R11: the module document of the evaluator still gives the
     old form. It is corrected in P2's first code commit, a
     comment alone.
   - R14 and R23: the README of `records/logs/m11p3-p3` is
     wider than `specs/0063` ruling K 1. The record commit of
     this phase adds a dated correction at that README's end
     and changes no line above it.
   - X2: closed by item 2.
10. R59 and R60 take their values from the generator's run. A
    value marked [rule] in the list is replaced by the
    generator's value in the set, and a difference between the
    two is reported in P2's stop report.
11. T14 joins P4: `emend-calc` states the floor 1.89, and the
    msrv check and its workflow build it, before the close-out.
    A construct the floor refuses is changed in `emend-calc`.
12. T15 joins P4: before the manifests change, the implementing
    session lists every public item of `emend-calc` and of the
    features `numfmt` and `cache`, and planning rules on the
    names. They are public from 0.3.0.
13. L12 and L29 are limits and `docs/calculation.md` states
    them. L25 stays in the records alone. L10 goes to
    `docs/autofit.md`. Every other L item is stated in
    `docs/calculation.md` or `docs/measurements.md`.
14. The record: the list as ruled (items 2 to 5 applied, the
    counts stated again), a README, and the independent check,
    run on the list as ruled before the commit. The commit also
    carries item 9's correction. Then P1 stops.

## Planning verification of P1 (2026-12-14)

- The record 52d303d, local, parent 17163a1: four files, each
  hashed by planning from the commit and equal to the message.
  `list.md` cbd9c84e (1116 lines), its README 0bd95848, the
  check `independent-check-1.md` 831130ed, and the README of
  `records/logs/m11p3-p3` 5374dcf2.
- No file holds a home path or a byte outside ASCII. The
  message is ASCII and ends with the Co-Authored-By line.
- The list against the draft, by diff: ruling A 2 to A 5
  applied, the corrections the README names, and nothing else.
- The correction to the older README is 17 lines added at its
  end, with no line above changed.
- The check and the README were read in full. The check found
  one wrong value (R19) and ten citations of the wrong test
  file. Each was corrected before the commit and the README
  says so.

P1 is DONE.

## Planning ruling B: the check's points on the list (2026-12-14)

1. R19 as corrected stands, and R19 joins the refusals of
   ruling A 8.
2. R86's two cases of a file Excel would not write belong to
   A 3's group.
3. Ruling A 10 covers every value the list leaves open or marks
   as P1's own reading (R32, R35, R42, R63, R77, R86).
4. An item that carries its rule in its heading stands. The
   set's case table gives every case its rule in one sentence,
   R59, R60 and R85 included.
5. The clauses with no case of their own join the set as cases
   of their items: R3's empty value, R10's array in memory,
   R12's prefixed name and its order of evaluation.
6. `specs/0001`'s gate and scan logs are for a phase that
   builds or runs. P1 did neither and owes none.

## P2: the brief's points (planning, 2026-12-14)

P2 opens with a design note and a stop, before any code.

1. The doc commit: this spec and ROADMAP, each named with its
   sha256.
2. The design note, drafted outside the tree, says:
   - how the generator holds the cases (a table in the tool,
     each case with its list item), and how it gets the value
     `emend-calc` gives for a cell that no edit feeds;
   - what each input holds as cached values, and why that
     cannot make Excel's answer look like emend's;
   - the files: which cases share a workbook and which stand
     alone (rulings A 3, A 4, B 2);
   - the opener's change, mode by mode, with the properties it
     reads and writes (rulings A 6, A 7) and its proposal for
     the cycle warning (A 4);
   - the comparison's change and its controls: a planted
     difference in value, in kind, a missing cell, and a cell
     Excel took as an array formula, each caught;
   - what of the scripts can be checked on this machine and
     what only the maintainer's run shows.
3. After planning's ruling on the note: the first code commit
   corrects the evaluator's module document (ruling A 9). Then
   the generator, the opener, the comparison and the checklist.
4. One dry run of the phase's driver, a stop report, planning's
   word, one logged run, the independent check, the record
   commit, local. The driver builds and tests on both targets,
   generates the set twice and compares the two byte for byte,
   opens every generated file in LibreOffice by the pinned
   image with no network, and prints the zip's byte count and
   sha256. A file of A 3's group that LibreOffice refuses is
   recorded and is no finding.
5. The stop report lists each [rule] value of the list that the
   generator's run does not give (ruling A 10).
6. The core's budget is measured again only if a library crate
   changes. `tools/excel-set` and the scripts are outside it.

## Planning ruling C: P2's design note (2026-12-14)

Read: the doc commit 9e035ae (this spec 989f7b75 and ROADMAP
70523279, hashed by planning from the commit) and the design
note, sha256 020c974c, 262 lines, in full.

1. The public call is the instrument. Each case formula is fed
   by an edit that sets it to its own text, and the results
   file is written from that run's report. A case whose cell an
   edit cannot set becomes a recalculation case.
2. The sentinel is accepted. A case formula's input holds the
   sentinel text as its cached value, and the generator fails
   if any result equals it. A recalculation input takes its
   values from a first pass of the call.
3. One change to the note's classes. In a recalculation input,
   a cell whose value Excel computes before the edit differs
   from the input's value is a difference between Excel and
   `emend-calc` like any other. It is classed `pre_differ` and
   is a gate item. A difference after the edit in a cell that
   reads such a cell is counted apart, once, under its cause.
4. The file table is accepted, with a sheet to an item. Should
   a workbook of many sheets raise a prompt in the first round,
   the second round splits it. Each part substitution is named
   in the manifest, as `specs/0058` ruling C 1 allowed.
5. The opener gets two new modes beside the old ones, which
   keep their behaviour. The properties, the number form, the
   error codes, the kinds, the escapes and the machine section
   are as the note gives them. If Excel's iteration setting is
   on, the opener stops before the first file.
6. The cycle files are opened with alerts off and the address
   Excel reports for the cycle is recorded. A warning that
   still shows is answered and recorded by eye.
7. What the first mode reads from emend's outputs, with
   calculation set to manual, is recorded and gates nothing.
   Whether manual calculation holds Excel at open is unproven
   until the first round.
8. The comparison's classes are as the note gives them, with
   item 3's class. Its controls are the note's seven and an
   eighth for item 3, each in the tool's tests and in the
   driver.
9. LibreOffice's values for the set are information alone,
   counted by class in the stop report. They gate nothing and
   no document cites them.
10. The unit tests' cases are copied into the table by hand,
    each naming its test. The stop report counts, per function,
    the cases carried and the cases not carried with the
    reason. Every function keeps at least its head case.
11. The opener's syntax cannot be read on the development
    machine. A parse-only check by the Windows host's own
    parser, as `specs/0058` ruling D 3, needs the maintainer's
    word again. Planning asks for it before the logged run. No
    session reaches the host before that word.

## Planning ruling D: P2's first dry run (2026-12-14)

Read: the doc commit d362aaa (this spec b4d3234e, hashed by
planning); the commits c177528 to 27f2939; the opener and the
comparison's change, each in full; the generator's module
`m11.rs` in full, and its case tables through the stage's
`cases.tsv` (every F and R item of the list has a case; 24
controls); the driver's change for the second dry run; the dry
log 01498172 (3190 lines, 172 as expected, 3 not, 0 FINDING,
exit 1); the dry stage's manifest, edits, checklist and
results. The word is withheld. A second dry run follows the
fixes below, each named.

1. The three checks not as expected have two causes: a link in
   the generator's module document that the document build
   refuses, fixed in 27f2939, and the driver's count of the
   lines before an edit, which counted two cells an edit
   creates. Both fixes are accepted.
2. FIX. The opener turns alerts off for every file of the
   group `alone`. Ruling C 6 gave that to the cycle files
   alone. The two files whose case is a prompt (R82, R83) open
   with alerts on. The manifest tells the two kinds apart.
3. FIX. The machine file is written once per mode, under a
   name that holds the mode, so the second mode does not
   replace the first's. Each of its lines is read so that a
   failure writes the failure's text and the script goes on.
   In the two new modes Excel is quit on any error that ends
   the script.
4. FIX. The edits file holds a quote character, in a formula.
   The reader of the tables on the Excel machine gives quotes
   a meaning. A quote in a value is written by its escape, as
   the tab is. The driver checks that the manifest and the
   edits file hold no quote character, and that no sheet name
   in the manifest holds a backslash.
5. The comparison counts every difference after an edit, in a
   file that holds a difference before it, under that cause.
   This is accepted: the file has a gate item already, and the
   second round shows what is left once that item is fixed.
6. The comparison reads a cell as an array formula from the
   two properties alone. Accepted.
7. What the first mode reads from an output that carries the
   recalculation flag is Excel's own calculation. It is
   recorded as such (C 7) and the record says so.
8. The values the generator's run gives against the list's
   (ruling A 10):
   - R12a and R80a: the public call keeps a formula that calls
     a function outside the set before it evaluates it. That
     stands. R12 gains a case the call does evaluate: a branch
     not taken that holds a text the date reader refuses. Its
     value is the taken branch's.
   - R15c: refused as an array argument, as R40's rule has it.
     The list's value was P1's misreading.
   - R56b: the call writes a negative zero. Excel's value for
     the case decides in P3, and what emend writes into the
     cell for a negative zero is reported in the stop report.
9. The unit tests' cases were taken by a script and then read,
   and a second script found each carried value equal to its
   test's. Accepted in place of copying by hand. The stop
   report also counts, per function, the assertions the script
   did not take (built in a loop or by a format), since C 10
   asks for the cases not carried.
10. LibreOffice's values differ from `emend-calc`'s in 174 of
    the set's cells. They gate nothing (C 9). The record's
    README counts them by item, as a view of where Excel may
    differ.
11. The parse-only check of the opener on the Windows host
    (C 11) waits for the maintainer's word, which planning
    asks for now. Without it the logged run goes on and the
    first round on the Excel machine is the opener's first
    parse.
