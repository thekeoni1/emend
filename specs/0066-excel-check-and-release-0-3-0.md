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
| P2 | the generator, the opener's change, the comparison, the checklist, the stage and its zip | DONE 2026-12-14 (docs 9e035ae, d362aaa, 3afd4fa; code c177528 to e2aaa36; record ab76df2, local; 28 workbooks, 1003 cases, 18 edits; rulings C to E) |
| P3 | after the maintainer's check: the record, the comparison, the gate items | DONE 2026-12-15 for round 1 (doc 01d0893, record 1e85fa0, local; 614 of 1003 cases unread, gate 653; ruling F); the one record follows round 2 |
| P3a | the fixes that follow Excel, the set generated again, the second round | DONE 2026-12-15 as far as round 2 (doc 02f701f, record 7dd00e1, local; rulings G and H); round 2 back 2026-12-16, every case read, gate 85 (ruling I) |
| P3b | the late fixes that follow round 2, proven against round 2's values | DONE 2026-12-16 (docs 290264e and 0959c41, code 1ccd475 to b0a48f4, record a3e037f local; excel11 gate 85 to 0, read11 gate 0; one input of 175 departs by 15 cached values; the writer's cost 272 with the feature on, the budget 456360; rulings I to M) |
| P4 | the manifests, the README, the pages, the CHANGELOG, the crate documents, the packaging dry run | DONE 2026-12-16, ruling S 1 in d4af471 (docs d41d579 to 9ea833d, code and texts 6221dac to 0c8cc0d, record 9f1970e local; budget 456344, 2408 under; `numfmt` 52544, `autofit` 103976 and 53872, `cache` 11420; Excel-written 1633 of 1640 agree; heading dated 2026-12-17 by the maintainer's decision; rulings O to S) |
| Close | the close-out push with the tag `v0.3.0`, carrying da7796a | DONE and PUSHED 2026-12-17 (docs 107fcf1 and abe0c19; pushed 38bc04a..abe0c19, 65 commits, the lightweight tag `v0.3.0` on abe0c19; runs `ci` 49946442076 and `msrv` 49946442083 success; whole history 1277 commits, 5988 blobs, 0 findings; record 7a3e3d7 local; rulings S to U) |
| P5 | the two publications verified | DONE 2026-12-17 (doc 2812868, record ac29eb7, local; `emend` 0.3.0 cksum aaf19c17..., 93 files; `emend-calc` 0.3.0 cksum 555da6e1..., 40 files; each file equal to the tag's; rulings V and W) |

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

## Planning ruling E: P2's second dry run and the word (2026-12-14)

Drafted outside the tree, which stays clean for the logged run,
and written here after it.

Read: the doc commit 3afd4fa (this spec 34094f1b, hashed by
planning); e2aaa36's change to the opener in full; the dry log
1cd47c51 (3437 lines, 202 as expected, 0 not, 0 FINDING, exit
0, no home path); the driver 80d6eb87, which pushes nothing and
runs no PowerShell; the dry stage's tables and checklist (no
quote character; groups cycle 3 files, prompt 2; the case R12e
with the value 1; the scripts in the stage are the tree's).

1. Rulings D 2 to D 4 and D 8 are done as ruled.
2. The maintainer allowed, by answer to planning on 2026-12-14,
   one parse-only check of the opener by the Windows host's own
   PowerShell parser, which runs nothing and writes nothing on
   the host. It is made once, before the logged run and outside
   the driver, as `specs/0058` ruling D 3. Its output, with the
   opener's sha256 940fad0b, goes into the record with no path
   in it. An error it reports is a stop, a fix, a new commit
   and a new dry run. The allowance covers that one check and
   nothing else on the host.
3. With no parse error, the word: ONE logged run at e2aaa36
   with the driver 80d6eb87, the stage under the corpus's work
   directory. Expected end as the second dry run: 0 checks not
   as expected, 0 FINDING, exit 0. Any other end is a stop
   report, and nothing is run again.
4. Then the independent check and the record commit, local.
   The record holds the run log, the driver and its helpers,
   both dry logs with their drivers, the design note, the
   parse check's output, the stage's tables and checklist, and
   the zip's byte count and sha256. The set's workbooks and the
   zip stay out. Its README carries D 7, D 9's counts and D 10's
   list.
5. The count of D 9 is accepted as an upper bound: 119 texts of
   the unit tests not taken (6 repeated, 9 built by a format,
   34 in a loop, 70 of another form). Every function keeps its
   head case and 371 cases were carried.
6. R56b: emend writes a negative zero into the cell as `-0`.
   It stands for P3, where Excel's answer for the case and what
   Excel shows for that cell are read.

## Planning verification of P2 (2026-12-14)

- The maintainer's answer in the implementing session, read by
  planning in that session's transcript: asked at 20:23:52Z,
  answered at 20:58:55Z, and the host call follows at 20:59:18Z.
  `parse-check.txt` (48dec754) holds the parser's count, 0
  errors, the opener's sha256 940fad0b and no path. Its control,
  a broken script of three lines, gives 3 errors.
- The logged run, `run.log` (ef603f49): 3437 lines, 202 as
  expected, 0 not, 0 FINDING, exit 0. The driver is 80d6eb87,
  the second dry run's.
- The record ab76df2, local, parent e2aaa36: 18 files under
  `records/logs/m11p6-p2`, each hashed by planning and equal to
  the README's table. The message is ASCII and ends with the
  Co-Authored-By line. No file holds a home path beyond the
  pattern the drivers search for, quoted twice in each.
- The stage under the corpus's work directory: its six tables
  are byte for byte the record's copies, the opener in it is
  940fad0b, and it holds 28 inputs and 28 outputs. The zip is
  624844 bytes, sha256 8fb54230, hashed by planning.
- The README and the check were read in full. The check found
  nothing wrong. What it could not see, the maintainer's answer
  and the time of the parse check, planning read as above.

P2 is DONE. The set: 28 workbooks, 1003 cases, 18 edits.

## P3: the maintainer's steps (planning, 2026-12-14)

1. Copy the zip beside the stage to the Excel machine and
   unpack it. Close Excel.
2. In the unpacked folder run the opener in the first mode,
   then in the second, as its header shows (`-Mode read11`,
   then `-Mode excel11`). Answer any prompt, and note it on the
   checklist with the file's name and the mode.
3. Fill each line of the checklist.
4. Bring back, into the stage's folder: the two results files,
   the two cycles files, the two machine files and the filled
   checklist. Nothing else leaves the Excel machine, and
   nothing is saved there.
5. A step the script fails is done by hand as the template
   says, and is recorded.

Planning then briefs the implementing session: the comparison,
the record, and the gate items.

## Planning ruling F: round 1 as it came back (2026-12-15)

The maintainer ran both modes on 2026-12-15 and brought back
seven files. Planning copied them into the stage and hashed
them there (the checklist as `checklist-filled.txt`, the empty
one kept):

| File | sha256 |
| --- | --- |
| `results-read11.txt` | 65c88c90bfe62461c27ec6cb652cdbe1da29b6cda461df0df69a74220dd98926 |
| `results-excel11.txt` | b8bd1abc5b44bfeeb47e519ec7d44860439260fea029a9bd03b9d120311558f3 |
| `cycles-read11.txt` | 34e03d285176fe4f93982c8163fc8c7da0a38d4c91389cd2dc5905dfa0425e29 |
| `cycles-excel11.txt` | 05256956ab564a52a5a89930e5a8b991aa5c807135ceb827deab8880e58a4dac |
| `machine-read11.txt` | 459f9811c5cbdb61dd39e917c753e90ff5753c3b8beda59f1317e1a0ee33d47c |
| `machine-excel11.txt` | b0c4b97e600191d65849a32ade94d079c44c7d719347e53ef746a252b6d8b3bc |
| `checklist-filled.txt` | a9015184934600e2b53f658474660be53343f1ec9ccf85b95cdd02117059ff7f |

Planning ran the stage's comparison in mode `set11` on them,
writing outside the tree. It printed, for `excel11`: rows 1341;
same_double 511, digits_15 125, same 9, differ_value 3,
differ_kind 4, missing 2, error 614, not_calculated 5,
control_differ 0, recalc_differ 0, pre_differ 25, array 0,
refused 10, after_pre_differ 28, eye 5; gate 653. For `read11`:
rows 1003; same_double 360, same 13, error 614, refused 11,
eye 5, every other class 0; gate 0.

1. Round 1 does not pass and is not a full reading. Excel could
   not open the two large workbooks under automation: every
   case of `functions` (448) and of `rules` (166) is an
   open-error, 614 of 1003. The checklist gives Excel's own
   words when the maintainer opened them by hand: formula
   records removed from four sheets of the first (F06 t-ev,
   F12 t-aggregate, F14 t-criteria, F18 t-lookup) and six of
   the second (R14, R16, R17, R28, R37, R86). The sheet names
   are planning's reading of each workbook's part list against
   the part names Excel gave.
2. The cause is the set's design, which is planning's: formulas
   Excel will not load sat in one workbook with the rest, so
   one refusal hid every case beside it. No control differs, so
   the instrument is not in doubt for the 389 cases Excel read.
3. Which formulas Excel refuses is not read yet. Planning's
   guess, to be proven by round 2 and not relied on: a value
   where Excel's loader wants a reference (RANK, COUNTIF,
   SUMIF, SUBTOTAL and OFFSET with a number or a call in that
   place), a number literal above Excel's largest, and an error
   literal before a reference.
4. Round 2's set (P3a). Each case of the ten sheets of item 1
   moves to a workbook of its own, group `probe`, one formula
   and the inputs it reads. The two large workbooks keep the
   other sheets. A probe Excel will not open is recorded with
   its formula as "Excel does not load this formula" and gates
   nothing by itself. Planning then asks the maintainer what
   `emend-calc` does with such a formula (item 10).
5. The opener (P3a). When a workbook will not open, it tries
   once more asking Excel to repair the file, reads the cells,
   and marks every row of that file `repaired`. A case cell
   with no formula after the repair is the formula Excel
   removed. The first failure stays recorded. The comparison
   puts `repaired` rows apart, gating nothing by themselves,
   and counts them.
6. The comparison has two faults, both planning's design, fixed
   in P3a. A cell the edit creates has no formula before the
   edit, and its `pre` row was classed `missing` (R82a, R83a):
   no `pre` row is expected for such a cell. In the group
   `cycle`, a cell `emend-calc` refused as a cycle or left
   stale, where Excel keeps the sentinel, was classed
   `not_calculated` (5 rows): that is agreement that neither
   computes it, and it is classed `refused`. Excel named the
   cycle cells in `cycles-excel11.txt`.
7. Differences Excel proved in the cases it read. By decision 3
   each is fixed in `emend-calc` in P3a with a test that holds
   Excel's value, unless item 10 applies:
   - R41 (2 cases): an area that is exactly a merged range,
     where one value is needed. `emend-calc` gave the top-left
     cell. Excel gave `#VALUE!`.
   - R66, R67 (1 case each): this row of a table from outside
     its rows or from another sheet. `emend-calc` gave
     `#VALUE!`. Excel replaced the formula by `#REF!` on load.
   - R71 (2 cases): a name read through another name.
     `emend-calc` gave a number. Excel gave `#NAME?`.
   - R72 (1 case): a name over an area outside an array place.
     `emend-calc` gave 4. Excel gave 2.
   - R85 (13 cases): a sum or difference near 0. `emend-calc`
     gave the IEEE result. Excel gave 0. LibreOffice was on
     Excel's side here (0065 V 8).
   - R84 (12 `pre` cases, and the 28 `post` rows that follow
     them): the amortisation sheet differs from Excel in the
     15th digit and beyond. Planning's guess is the same cause
     as R85 carried down the chain. The design note proves or
     refutes it.
8. The five `eye` files: Excel would not open any under
   automation, and by hand removed the formula (four) or the
   table (R68). Recorded, gating nothing (A 3). They join the
   list of item 4.
9. The checklist. The circular warning showed for the three
   cycle files although alerts were off: recorded. The two
   prompt files gave no prompt. The last line (did an output
   calculate on open in `read11`) was left empty. Planning
   answers it from the data: no `read11` row differs from
   emend's output, so none is seen to have calculated.
10. Questions kept for the maintainer, asked when round 2 has
    read every case: what `emend-calc` does with a formula
    Excel does not load (refuse it, or compute it and state it
    in the limits); and any item of 7 whose fix proves not to
    be exact. Excel's rule for results near 0 is not published
    in full, and R85 may be such an item.
11. P3 is the record of round 1: the seven files, the
    comparison's output and its log under
    `records/logs/m11p6-p3`. The one record
    `records/excel-check-m11-<utc-date>.md` is assembled after
    round 2 and covers both rounds, as Milestone 10's did. With
    P3's stop report the implementing session may send P3a's
    design note (no code): the cause of each item of 7, read
    from the code and the set, and the plan for items 4 to 6.

## Planning verification of P3 (2026-12-15)

Read from primaries. Doc commit 01d0893 holds this spec and
`ROADMAP.md` with the hashes briefed. Record 1e85fa0 (local,
13 files under `records/logs/m11p6-p3`): the seven files equal
the stage's byte for byte and carry ruling F's hashes; the rows
file (9b7b0c4e) equals planning's own run byte for byte; the
log (e29641e1) ends with 0 not as expected, 0 FINDING, exit 0,
and holds the comparison's two lines with ruling F's figures,
the 8 controls and the privacy pass. The driver (a199c2de)
pushes nothing and builds nothing. The independent check
(b4e7cfce) was read in full; its points (a), (b) and (d) were
mended before the commit. On its point (e): an interpreter
line naming `env` is not a path of this machine and stays.
The design note for P3a (ace919c3, 316 lines, outside the
tree) was read in full.

## Planning ruling G: P3a (2026-12-15)

The maintainer decided four things on 2026-12-15, each as
planning recommended: one parse-only check of the changed
opener on the Windows host is allowed, once; R41 follows round
1; R72 is refused and reported; a fix made after round 2 is
proven by tests that hold round 2's values.

1. Ruling F 7 is corrected by the design note. Of R84's 12
   `pre` cases, 10 come from PMT, whose value is one unit in
   the last place above Excel's, and 2 (the last cell of each
   sheet) from R85's cause. Of the 28 `after_pre_differ` rows,
   15 are R84's and 13 R85's.
2. PMT (R84). The fix of the design note is made: numerator
   and denominator divided by the growth. Tests hold Excel's
   two values of round 1 bit for bit, on the host and on the
   32-bit target. It is not claimed exact beyond the cases
   Excel has read. Round 2 reads the 28 PMT cases round 1 did
   not. A case that still differs is named for the maintainer.
3. R41. The merged-range rule of `specs/0063` ruling O 2 is
   removed, by the maintainer's decision. Ordinary implicit
   intersection applies. Tests: R41a and R41b give `#VALUE!`,
   R41c is unchanged. The three corpus cells that then differ
   are stated in the limits. Round 2 probes the corpus's shape
   in fiction, in both modes. If Excel gives the top-left cell
   there, planning returns to the maintainer.
4. R71. A name inside a name's text is looked up in the scope
   of the name that holds it: for a workbook name, the
   workbook's names alone. Tests hold round 1's `#NAME?` and a
   workbook name inside a workbook name. The sheet-name half
   is a guess until round 2's probe: it is built as the note
   proposes, and corrected under item 9 if the probe differs.
5. R72. By the maintainer's decision: inside a name's text, an
   area of more than one cell that an operator or a function's
   one-value place would reduce to one value is refused under
   a new counted class. The cell keeps its cached value and is
   reported. A name whose whole text is a reference keeps its
   present reading; round 2 probes it from inside and outside
   the area's rows. The limit is stated in the documents.
6. R85, and R66 with R67: no fix before round 2. Round 2
   carries the probes of the design note. For R85 the inputs
   are written as exact doubles, and the generator's test
   proves each stored input reads back as the double meant.
   For R66 and R67 the probes separate the two readings: the
   short form refused on load, or a rule of position.
7. The set of round 2: the 1003 cases; the 137 cases of the
   ten sheets each in a probe workbook of its own; the five
   `eye` files; the new probes of items 3 to 6. The generator
   prints each count. Its test proves no probe reads a cell
   that holds another case's formula.
8. The opener and the comparison change as the design note's
   sections c and d say: the repair retry; the `--edits`
   argument and the class `created`; the cycle rule; the
   classes `repaired` and `not_loaded`. Each comparison change
   has its planted controls. The parse-only check is made once,
   on the opener's final text, before the logged run, in the
   form of ruling E 2. The implementing session asks the
   maintainer in its own session before the call: planning's
   message is not that word.
9. Fixes after round 2 (R85, R66, R67, and any correction to
   items 2 to 5). By the maintainer's decision each is proven
   by tests holding the values Excel gave in round 2 for the
   same formula and inputs. There is no third round unless a
   fix cannot be tied to a case round 2 read. Planning asks
   the maintainer before a limit is stated in place of such a
   fix, and about a formula Excel does not load (F 10).
10. The corpus. P3a's logged run repeats the agreement measure
    of part 5 at the new code and prints, by count alone, what
    items 2 to 5 changed: cells that agreed and now differ,
    cells that differed and now agree, cells newly refused.
    Planning expects the three cells of item 3 among the first.
    Any other cell that now differs is a finding at the stop.
11. P3a's order: the doc commit; the code; one dry run; a stop;
    planning's word; the parse check; the logged run with the
    stage and its zip; the independent check; the record,
    local. Then the maintainer's second round.


## Planning ruling H: P3a's dry run and the word (2026-12-15)

Drafted outside the tree while it stays clean for the runs, and
written here afterwards. Read from primaries: the ten commits
on 1e85fa0 (doc 02f701f with the hashes briefed, code 61f707d
to dd9cb97); the opener's and the comparison's diffs in full;
the dry log (b38ced74, 2489 lines: 209 as expected, 1 not, 0
FINDING, exit 1); the one-line difference between the dry
driver (d0bddfa1) and the working driver (5c23c033).

1. The one check that failed is a fault of the driver: it read
   a time line in the hash file as a hash. The two hashes in
   the file are planning's. The fix is named: the check reads
   64-character hexadecimal first fields alone.
2. A failed dry run is followed by a second dry run with the
   fix. If the second ends with 0 not as expected, 0 FINDING
   and exit 0, the implementing session goes on without
   another stop: the parse check of G 8 on the maintainer's
   word in its session, the logged run, the independent check,
   the record, local. Any other end is a stop.
3. The readings of the stop report are accepted. A probe
   carries its sheet's error input cells as inputs. A probe's
   formula counts as removed when Excel's formula text does not
   begin with the equals sign. Probe rows gate by class as any
   row. `name_area` is the 17th class key. The cell sink of the
   survey tool writes one file named by the environment and
   nothing is recorded from it but counts.
4. Ruling G 4 grows the public traits of `emend-calc` by two
   methods with defaults. A caller that does not implement the
   second gets a name refusal for a name inside a name's text.
   Accepted. It joins the review of public names (T15) and the
   CHANGELOG.
5. Ruling G 2 changed the survey tool's third recalculation
   fixture, regenerated with its README. LibreOffice's value
   for its payment cell is now one unit in the last place above
   emend's. The figures of part 5's records stand as measured
   at their commits. `docs/measurements.md` says so in P4.
6. The corpus (G 10): 263156 cells in one mode and 263528 in
   the other. Three cells that agreed now differ, in one
   workbook, each exactly a merged range: ruling G 3's three.
   Two cells that agreed are now refused as `name_area`.
   Accepted: a refusal keeps the cached value. The limits state
   both counts. No other cell changed class.
7. A row of a file outside the group `probe` that opened only
   with repair is classed `repaired` and not compared by value.
   If a large workbook comes back so in round 2, planning reads
   its rows itself and rules.
8. Round 2: the set is 175 workbooks, 1045 cases (1003 and 42
   new), 18 edits. The maintainer's steps are those of "P3: the
   maintainer's steps", with the new zip.

## Planning verification of P3a (2026-12-15)

Read from primaries after the record commit 7dd00e1 on dd9cb97;
the tree clean, nothing pushed, no session link in any message.

- The record holds 18 files under `records/logs/m11p6-p3a`, each
  mode 100644, each with the sha256 the report gives. run.log is
  b352c2f7 and ends with 210 as expected, 0 not, 0 FINDING, exit
  0; the second dry log (ba16ed27) ends the same. The gate's
  nine steps print PASS; the comparison's test prints PASS with
  56 ok; the privacy scan prints PASS.
- The two drivers differ in the one line of H 1. The working
  driver has no push, no forced removal, no stash, no elevation
  and no PowerShell call but a lookup of its name.
- The parse check (parse-check.txt, 989f073e): the opener at
  dd9cb97 (f41a9a84), 0 parse errors, the control 3. The opener
  and the comparison in the stage equal the repository's.
- The stage: its six tables equal the record's six files byte
  for byte. The zip is 1352822 bytes, 358 files, each equal to
  the stage's file; 350 are under `files`. Its sha256:
  6617b70b7dcb5c4429975f2fda6b811792fd72c5bc456a608f6393b3dcf3a505
- The corpus measure in run.log is that of H 6: three cells per
  mode from agree to differ, each exactly a merged range; two
  per mode from agree to refused as `name_area`; none from
  differ to agree; no cell present on one side alone.
- The independent check (independent-check-1.md, d5752d0e) was
  read. It answers yes three times. Its three points:

1. The limits of G 3 and H 6 (three merged cells of the corpus,
   two `name_area` cells) are stated in P4's documents, with
   the other limits. Not sooner.
2. The `name_area` limit is stated in `docs/` in P4, beside its
   rustdoc. Not sooner.
3. The 28 payment cases are proven or refuted by round 2, which
   reads them in Excel. No change now.

P3a is DONE as far as the second round. The maintainer's steps
are those of "P3: the maintainer's steps" with the zip above.

## Planning ruling I: round 2 as it came back (2026-12-16)

The maintainer ran both modes on 2026-12-16 and brought back
seven files. Planning copied them into the stage's folder
`returned` and hashed them there:

| File | sha256 |
| --- | --- |
| `results-read11.txt` | 162d7b1756c12823ad6037c6ff4c65ffb66c8a5cfc49f8462da8339b92911d47 |
| `results-excel11.txt` | b8872dd04a4ff5f8356f2358c9ddfdca2bb6a02fcd2b7426c73ad52ce4f7cf22 |
| `cycles-read11.txt` | 34e03d285176fe4f93982c8163fc8c7da0a38d4c91389cd2dc5905dfa0425e29 |
| `cycles-excel11.txt` | 05256956ab564a52a5a89930e5a8b991aa5c807135ceb827deab8880e58a4dac |
| `machine-read11.txt` | 459f9811c5cbdb61dd39e917c753e90ff5753c3b8beda59f1317e1a0ee33d47c |
| `machine-excel11.txt` | b0c4b97e600191d65849a32ade94d079c44c7d719347e53ef746a252b6d8b3bc |
| `checklist.txt` | 31b7c598cf432c642638ef4f196cba93fb529f460ff5314a6709096db2727a94 |

The stage's comparison passed its 18 controls. In mode `set11`
with the three tables it printed, for `excel11`: rows 1383;
same_double 993, digits_15 11, same 223, differ_value 38,
differ_kind 32, missing 0, error 0, not_calculated 0,
control_differ 0, recalc_differ 0, pre_differ 15, array 0,
refused 40, after_pre_differ 13, eye 5, created 2, repaired 0,
not_loaded 11; gate 85. For `read11`: rows 1045; same_double
751, same 240, differ_value 2, refused 36, eye 5, not_loaded
11, every other class 0; gate 0. The rows file is
`returned/comparison.tsv`, sha256
9f04245241c979dd20496d7c28d193da005b87ee451beb9b3f3f7e60a995dd01.

1. Round 2 is a full reading: all 1045 cases have a row, none
   missing, none an open error outside the files of items 2
   and 3. No control differs. It does not pass: 85 gate rows,
   sorted by cause in items 5 to 8.
2. Formulas Excel does not load. Of the 137 probe workbooks,
   Excel opened 126 as they are. The other 11 opened only by
   repair, which removed the formula: `=ROUND(` the largest
   double `,-308)`, `=RANK(3,7)`, `=RANK(3,5)`,
   `=COUNTIF("a","a")`, `=OFFSET(5,1,1)`, `=OFFSET(5,0,0)`,
   `=OFFSET(#N/A,1,1)`, `=SUBTOTAL(9,IFERROR(A4,0))`,
   `=SUBTOTAL(9,5)`, `=SUMIF(5,">0")`, `=#REF!A1`. This proves
   ruling F 3's guess for these shapes and no further.
3. The five `eye` files did not open under automation, repair
   included. By hand Excel removed the formula from four
   (`=ABS(1,2)`, the R38c case, `=#FOO!`, `=1E999`) and the
   table from the fifth (R68). Recorded, gating nothing.
4. By the maintainer's decision of 2026-12-16 `emend-calc`
   keeps computing the formulas of items 2 and 3 as it does
   now. The documents list these shapes as ones Excel does not
   load. No code changes for them.
5. Results near 0 (27 gate rows: the 13 `pre` rows of R85a to
   R85n, R84p145, R84q144, R85p01 to 03, 09 to 11 and 17 to
   19, R85p27, R87k, R87l; and 13 `after_pre_differ` rows that
   gate nothing). What Excel showed: where the outermost
   operation of a cell's formula is `+` or `-`, and the result
   is within 4 units in the last place of the operand larger in
   magnitude, the value is 0. At 8 units and above the result
   is kept. 5 to 7 units were not read. The same holds for
   `=SUM(A1,-B1)` and, as equality, for `=0.1+0.2=0.3` with
   and without parentheses on the left. Inside parentheses,
   under a unary minus, under `*1`, under `+0` and inside ABS
   the IEEE result is kept. By the maintainer's decision
   `emend-calc` follows this as read, with tests holding round
   2's values, and the documents say the 5 to 7 unit boundary
   is unread. PMT's fix of ruling G 2 is proven: no PMT case of
   R84 differs any more.
6. Rules read at one point only (4 gate rows). By the
   maintainer's decision each is fixed to the case read, and
   the documents say where the boundary is unread:
   - F05t012, F05t013: `=MOD(1000000000000000,7)` is `#NUM!`
     in Excel. `emend-calc` gave a number.
   - R86c: `=(-8)^(1/3)` is -1.9999999999999998 in Excel.
     `emend-calc` gave `#NUM!`.
   - R87b: `="x"&1E15` is the x and 16 digits in Excel.
     `emend-calc` gave `x1E+15`.
7. Differences with one plain cause each (54 gate rows). By
   decision 3 and ruling G 9 each is fixed in `emend-calc`
   with a test that holds round 2's value. The first value is
   emend's, the second Excel's:
   - UPPER of the sharp s (F25a, F25t002): `STRASSE`; Excel
     leaves the letter as it is.
   - MOD of a tiny negative (F05t014, R2a): 1; 0.
   - IFERROR over an empty cell (F07t005, F10t002, R3e, R14c):
     an empty value; Excel passes the number 0 on.
   - LARGE (F11t010, F11t013): a fraction as k gave 5, Excel
     `#NUM!`; a text as k gave `#N/A`, Excel `#VALUE!`.
   - COUNTIF with a text criterion that reads as a date or a
     number (F14t045, F14t046, F14t050): 1; 2.
   - COUNTIF with `<>` (F14t013, F14t042): one fewer than
     Excel in each.
   - A boolean or the cell A6 of that sheet as a date or a
     month count in EDATE, EOMONTH and NETWORKDAYS (16 rows:
     F19t017 to 020, F20t011 to 015, F21t004 to 007, F21t030,
     R47a, R47b): a number; `#VALUE!`.
   - The first two months of 1900 (F19t021, F20t009, R45a: 60;
     59. F20t010, `=EOMONTH(0,0)`: 0; 31).
   - LEFT over a character outside the basic plane (F23t012,
     F23t013, R51a): Excel counts the character as one.
   - PMT with a rate of -1 or below (F27t015, F27t017, R56b):
     a number; `#NUM!`.
   - R35a `=SUM(INDEX(A1:B2,2))`: 7; `#REF!`.
   - R43a `=DATE(2020,-0.5,1)`: 43800; 43770.
   - R58b `=SLOPE(A1:A3,)`: `#N/A`; `#VALUE!`.
   - R28b `=SUMIF(A1:A2,">0",B1048576)`: `#VALUE!`; 0.
   - R87g `="(1)"+0` and R87h `="$1"+0`: `#VALUE!`; -1 and 1.
   - R87m, a long text joined to one more character:
     `#VALUE!`; Excel gave the text.
   - R71c, R71d, the sheet-name half of ruling G 4: 10;
     `#NAME?`. Corrected under G 9.
   - R66a, R67a, R66e: Excel replaced the formula by `#REF!`
     on load, where emend gave `#VALUE!`, `#VALUE!` and 7.
     R67b: `#VALUE!`; 7.
8. Proven by round 2 and closed: R41 (five cases agree, the
   corpus's shape among them, so ruling G 3 stands and planning
   does not return to the maintainer); R72b and R72c agree,
   R72a is refused as decided; the 28 payment cases of ruling
   G 2.
9. Outside `emend-calc`. A formula's cached text that begins
   with a tab is written into the cell's value element as it
   is, and Excel reads it back without the tab (`read11`,
   F26b and F26t005, gating nothing; in `excel11` both agree,
   so the computed value is right). By the maintainer's
   decision the writer is fixed for cached text with white
   space at either end. The design note names the primary that
   shows how Excel itself stores such a text. If no primary in
   reach shows it, planning returns to the maintainer before
   any code. The core's size is measured against its ceiling
   before the fix is accepted.
10. The checklist. The circular warning showed again for the
    three cycle files with alerts off; Excel named the cells
    in `excel11` and none in `read11`. The two prompt files
    opened with no prompt. The maintainer did not open the
    other files by hand and saw no output calculate on open.
    Planning adds from the data: no `read11` row differs from
    emend's output except the two of item 9.
11. P3b, the late fixes. Order: the doc commit of this spec
    and `ROADMAP.md` by rule GN; a design note, no code, giving
    for each cause of items 5 to 7 and 9 its place in the code,
    the rule proposed, the cases whose values the tests hold,
    and what stays unread; planning's ruling on the note; the
    code; one dry run; a stop; planning's word; one logged
    run; the independent check; the record, local.
12. P3b's proof. The set's inputs, cases, edits and manifest
    stay as round 2 read them, byte for byte. The logged run
    regenerates emend's results for the same set and runs the
    comparison against round 2's `results-excel11.txt`. Every
    gate row left is named in the stop report with its cause.
    Planning expects none outside items 2 to 4. The run repeats
    the corpus measure of ruling G 10 and prints, by count
    alone, what changed since 7dd00e1. There is no third round
    unless the design note shows a fix that cannot be tied to
    a case round 2 read.
13. The one record `records/excel-check-m11-<utc-date>.md`
    covers both rounds and P3b's comparison. Planning assembles
    it after P3b's logged run.

## Planning ruling J: P3b's design note (2026-12-16)

Read from primaries: doc commit 290264e holds this spec and
`ROADMAP.md` with the hashes briefed, the trailer alone, the
tree clean. The design note (a46674f2, 489 lines, outside the
tree) was read in full. Planning recomputed its measure of
section A for six cases and read the rows it leans on (R7a,
R7b, R85i, F11t009, F14t047) in the comparison's rows file.
Item numbers of the note are written "note A 1" and so on.

1. Ruling I 5 is corrected, and the slip is planning's. The
   boundary is not in units in the last place: R85g and the
   two R84 cells lie at 6 and 5 such units and Excel gave 0.
   Measured as the result's magnitude over 2^-52 times the
   operand larger in magnitude, every case read fits one
   rule: 0 up to 4, kept from 8, between them unread. The
   rule of note A 2 is taken with that measure, and the
   documents use that wording.
2. SUM as the outermost operation takes the rule only with
   exactly two arguments that are each one number. Any other
   SUM is unchanged and stated unread.
3. Comparison. The near pair is equal for `=`, and `<>` is
   its negation, so the two never both hold. The four order
   operators are unchanged. The documents say `=` was read,
   `<>` follows from it, and the order operators are unread.
   The rule applies where the comparison is the formula's
   outermost operation, as read.
4. MOD (note B 1): `#NUM!` from the read point, a quotient of
   magnitude 1E15 / 7 or more. No rounder number is chosen.
5. The power and the number as text (note B 2, B 3): as
   proposed.
6. Ruling I 7's line on IFERROR is corrected by note C 3.
   IFERROR is unchanged. An empty value given as an argument,
   and not as a cell of an area, is the number 0 to the
   number reader of the aggregates, to COUNTA and to AND.
   MIN, MAX and SUM share that reader and change with it,
   stated unread.
7. Note C 1, C 2, C 4, C 6 to C 14: as proposed, each with the
   tests named.
8. COUNTIF with `=` (note C 5): as proposed. A cell of the
   corpus that agreed and is now refused under the date
   reader's class is a finding at the stop, by count.
9. Text read as a number (note C 15): a reader for arithmetic
   apart from the criteria's, as proposed. The documents say
   the two forms were read in an English (United States)
   Excel and that criteria were not read with them.
10. The long text (note C 16): cut to the first 32767 UTF-16
    units. Where the cut would fall inside a pair, the whole
    character is dropped. That case is unread.
11. Names (note C 17): `name_is_the_sheets` and the refusal
    it fed are removed, with their callers. The trait is not
    yet published, so nothing public is withdrawn.
    `workbook_name` stays. P4's review of public names (T15)
    then covers one new method, not two.
12. Tables (note C 18): as proposed. The wording of
    `specs/0065` ruling D 4 is not edited. This item records
    that this row is taken by the calling cell's row on any
    sheet, and the module's own text says so.
13. The writer (note D). By the maintainer's decision of
    2026-12-16 the writer puts `xml:space="preserve"` on the
    value element of a cached text with white space at either
    end, as Excel-written files of the corpus do for a space.
    The documents say this form is Excel's own for a space
    and that a tab was not read back. This is the one fix of
    P3b not tied to a case round 2 read, accepted by that
    decision, and it calls for no third round. The reader
    must give the same text with and without the attribute;
    a test holds it. The core's size is measured in the
    logged run with the feature off and on.
14. Fidelity. A cell the writer does not touch keeps its
    bytes. The harness gate of the logged run shows it as
    before.
15. Now: the doc commit of this spec by rule GN; the code, one
    commit a cause or a small group of causes; one dry run
    with the proof of ruling I 12; a stop and the report.

## Planning ruling K: P3b's dry run and the word (2026-12-16)

Planning read the dry run from primaries: driver sha256
8c7591ef18a8b1f6964fff98c6adafba22b39ec29e5bba27358846234a4a6c9f,
log sha256
f6a137d1bbad6323f2d505ac5e527b66d53439e05478c8ea70be47ce9ce28988
(3881 lines), HEAD b0a48f4, thirteen commits on 7dd00e1, each
message ASCII with one Co-Authored-By line, last. Planning's own
run of the stage's comparison on the new results (sha256
afa6d61c4b39081c69807f81b30231a9b41f8a6b8af23a61074f2f2a99249b41)
against round 2's returned files gave 18 controls yes, excel11
gate 0 and read11 gate 0, and a rows file equal to the run's
byte for byte (sha256
4f13005c8a976d4f3722c791143e914e8ae872828569416d6c2683bcc89a15d3).

1. The word is given for ONE logged run at b0a48f4 with the
   driver changed only as items 3 and 4 say.
2. The finding is accepted as stated. One input of 175 differs
   from round 2's: the third recalculation file, in 15 cached
   values that are now 0 (one cell on each of two sheets, 13 on
   the third). No formula element changed and no byte outside
   those cells changed. Excel's values for those cells come from a
   full recalculation of formulas that are the same in both
   files, so I 12's proof stands. The generator is not changed.
   The record states the departure with these counts. The logged
   run keeps the FINDING line and the driver expects exactly this
   one finding: the same file, 15 cells, 0 formula changes, 0
   entries differing outside the cells. Anything else fails.
3. The trailer check's pattern becomes a name, a colon and a
   space (`^[A-Za-z-]+: `). No commit message is rewritten.
4. The two size checks stay as written. The driver builds the
   old and the new tree from paths of equal length (the new tree
   exported beside the old one), so the consumers' embedded
   paths cancel. If a core consumer still differs between the
   trees, that is a finding: stop and report. The record takes
   the writer's cost from the logged run's figures only.
5. read11's class changes are information and gate nothing. No
   third round is asked for.
6. After the logged run: the independent check, the record
   commit (local), stop. Nothing is pushed.

## Planning ruling L: P3b's logged run and its one failing check (2026-12-16)

The logged run at b0a48f4 stopped under K 4. Its log has 3900 lines,
196 lines with "as-expected", one check "no", one FINDING (the
departure K 2 expects) and exit status 1. Planning read the log and
the driver from primaries. The driver differs from the dry run's only
by K 2, K 3 and K 4.

1. The logged run stands as P3b's one logged run. No second run is
   made and the driver is not changed.
2. The failing check is "the core consumer with the feature on, its
   calls not linked, is the same size at 7dd00e1 and at HEAD":
   874100 and 874372, a difference of 272. The expectation was
   planning's, in K 4, and it was wrong. J 13 changes
   `Cached::element`, and the sheet writer reaches that code whenever
   the feature `cache` is on, whether or not the consumer calls the
   feature. The 272 bytes are the writer's cost and are accepted.
3. The record states the check as "no" with both figures and this
   cause, as a finding recorded and not fixed. It also states the
   cost with the feature's calls linked: 875036 - 874780 = 256, and
   the feature's own cost over the core, 11164 before and 11420
   after.
4. The core without the feature is 863616 at both trees. The format
   probe is 989576 at both, the budget stays 456360, 2392 under the
   ceiling 458752. The record states these.
5. The cause in item 2 is read from the code. The record says so and
   does not call it measured.
6. Next: the independent check, the record commit kept local, then
   stop. Nothing is pushed.

## Planning verification of P3b (2026-12-16)

Read from primaries at a3e037f (parent b0a48f4), the tree clean and
main on the remote at 38bc04a.

- The record commit holds eleven files under
  `records/logs/m11p6-p3b`. Each file's sha256 equals the one the
  implementing session reported. The run log, the two drivers and
  the rows file are byte for byte the files of the phase directory.
- The commit message is ASCII, ends with the Co-Authored-By line
  alone and holds no session line. No file of the record holds an
  absolute home path or U+2014.
- The logged run's driver differs from the dry run's by K 2, K 3
  and K 4 alone (33 changed lines, read one by one).
- The log: 3900 lines, one check "no" (ruling L), one FINDING (the
  departure of K 2), exit status 1.
- Planning's own run of the comparison on the regenerated results
  gave 18 controls yes, excel11 gate 0 and read11 gate 0, and a
  rows file equal to the record's (sha256 beginning 4f13005c).
- The corpus measure: 263156 cells compared and 263528 in the
  whole-workbook mode, every transition count 0.
- The size figures are those of ruling L.
- Independent check 1 (`independent-check-1.md`, sha256 beginning
  ed937dae) answers PARTLY, YES, YES. Ruling M disposes its points.

P3b is DONE. Nothing is pushed.

## Planning ruling M: the independent check's points (2026-12-16)

1. J 2 and J 3. The module text of `eval.rs` says the order
   operators, any other `SUM` and every operation not outermost
   "keep the IEEE result". It gains the word the rulings ask for:
   Excel's result for these was not read. No behaviour changes.
2. J 5. `general` writes every number of decimal exponent 15 in
   fixed notation. Round 2 read 1E15 alone. The behaviour stays,
   one rule by exponent. The module text and the documents state
   that the rest of exponent 15 is unread.
3. J 9. The arithmetic reader also serves a function's number
   argument given as text. Round 2 read the forms under `+0`
   alone. The behaviour stays, one reader for both. The module
   text and the documents state that the forms in parentheses or
   after `$` as a function's argument are unread.
4. Items 1 to 3 change comments and documents only. They are the
   first code commit of P4, and P4's gate and logged run cover
   them. P3b's run is not repeated.
5. The log prints no sha256 for round 2's returned results or its
   rows file. The stage's 366 files hashed unchanged and the
   control that gives round 2's rows byte for byte tie them.
   Accepted.
6. The changes no ruling names (the regenerated third control
   fixture, the harness counts, the survey's long form, AVERAGEIF
   cut like SUMIF) follow from J 1, J 7 and J 12. Accepted.
   AVERAGEIF's cut stays stated unread.
7. The comments cite four cases outside ruling I's lists (F24t005,
   F19t022, F19t023, F27t016) as agreeing. Planning read them in
   the record's rows file: each is `same_double` or `same` in both
   sources. Accepted.
8. P4's limits list gains items 2 and 3 beside those of rulings I
   and J.
9. Next: the doc commit of this spec and ROADMAP by rule GN; then
   planning assembles the one record of ruling I 12 and briefs P4.

## Planning ruling N: the one record of the Excel check (2026-12-16)

Doc commit 873e176 was read from primaries: two files with the
hashes briefed, the trailer alone, the tree clean.

1. Planning assembled the record of ruling I 13 outside the
   tree. Its name is `records/excel-check-m11-2026-12-16.md`.
   The implementing session writes it byte for byte, checks
   the sha256 briefed, and changes no word of it.
2. Round 2's returned files are committed with it under
   `records/logs/m11p6-round2`: the seven files of ruling I
   under their names there, and planning's rows file as
   `rows-set11.txt`. Each must carry the sha256 of ruling I.
   A short `README.md` beside them names each file, its hash
   and its source, and nothing else.
3. Order: the doc commit of this spec by rule GN; then one
   record commit with the record and the nine files of item
   2, its message naming the record and the README by sha256.
   The privacy scan runs on the commit. No build, no run.
4. The independent check reads the record against the four
   log directories it names and the spec, and answers the
   three questions. A wrong number or a statement without a
   primary is reported to planning and not mended by the
   implementing session: the text is planning's.
5. Then stop. Nothing is pushed. P4's brief follows.
6. The check of item 4 answered PARTLY, YES, YES on the first
   text (answer sha256 beginning 9303642b) with six points and
   no wrong number. Planning took all six and revised the
   record: the result names the five `eye` files beside the
   probes; the reading "passed" is marked planning's own; the
   `name_area` limit gives its two corpus cells; the size
   passage gives the check that printed "no", both figures
   and that the cause is read from the code; the list of what
   gates nothing follows the spec; the sources name rulings F
   to N. The check is run once more on the revised text. Both
   answers are committed verbatim with the record.

## Planning ruling O: the Excel record verified, and P4 (2026-12-16)

Read from primaries: doc commits 0b94c94 and 40c7fa9 hold this
spec with the hashes briefed. Record commit 30f2861 holds twelve
files: the record (sha256 beginning 62fd7be2, planning's text
byte for byte), the two answers of the independent check
(beginning c72eb96f and 95015cfc) and round 2's nine files. The
messages are ASCII with the trailer alone. The tree is clean and
nothing is pushed.

1. The second answer found no wrong number and no false
   statement. Its five points are disposed here. The record
   stands as committed, and P4's documents follow this item
   where it adds to the record:
   - A criterion with `<>` and a date over a text that reads
     as the same date was not read. The documents say so.
   - The spec's list of what gates nothing also holds a
     difference in a formula's text alone. The record's list
     leaves it out.
   - Round 2 had 147 probe workbooks: the 137 of the ten
     sheets, of which 126 opened as they are and 11 by
     repair, and 10 new ones that opened as they are.
   - The late fixes rest on tests by the maintainer's
     decision (G 9). The comparison against round 2's files
     is planning's (I 12).
   - The feature's own cost, 11164 before and 11420 after,
     and the format probe's 989576 are in P3b's record.
2. P4 is the spec's section "The release texts and the
   manifests (P4)" with T14 and T15 of ruling A, the items of
   rulings G 3, G 5, H 4 to H 6, I 4 to I 6, J 1 to J 13 and
   M 1 to M 3 that name the documents, the record's section
   "What 0.3.0 documents from this check" and item 1.
3. P4's first step is a design note, no code and no text in
   the tree. It gives:
   - T15's list: every public item of `emend-calc` and of the
     features `numfmt` and `cache`;
   - T14's plan: the floor, the msrv check and its workflow;
   - the table of the 52 functions, each with what proves it
     (the corpus, the Excel check with its case ids, or
     neither) and the two counts;
   - every limit the documents will state, one line each with
     its source, and where it goes;
   - every figure the README, the pages and the CHANGELOG
     will carry, each beside the record and the line it is
     read from;
   - the outline of each text by heading;
   - the packaging dry run's commands, and for each whether
     it reaches the network and what it asks. No command that
     names `emend-calc` to the registry is run.
4. The feature `cache` costs 11420 at b0a48f4
   (`records/logs/m11p6-p3b`). That figure replaces 11320 of
   "Facts at drafting" in the documents.
5. The release date in the CHANGELOG is the UTC date of the
   tag. P4 writes the date planning gives at P4's stop.
6. Then a stop. Planning rules on the note. After that: the
   code and text commits, the first being M 1 to M 3; one dry
   run; a stop; planning's word; one logged run; the
   independent check; the record, local.
7. Disk. The host's drive is short of space. P4 builds into
   the repository's own target directory or one phase target,
   not one per run, and the stop report gives the size of
   what it wrote.

## Planning ruling P: P4's design note (2026-12-16)

Read from primaries: doc commit d41d579 holds this spec and
`ROADMAP.md` with the hashes briefed, the trailer alone, the
tree clean. The design note (sha256 beginning 5a5765cf, 551
lines, outside the tree) was read in full. Planning counted
its section C against the two files it names: 24 functions
proven by the corpus, 28 items in the Excel rows, no row of
them in a gate class. Sections of the note are written "note
A" and so on.

1. T15, the names (note A). The public items are accepted as
   listed and are public from 0.3.0, with three points:
   - The five public modules that hold no public item become
     private. Their module text stays where it is. The docs
     build with warnings denied proves no link broke.
   - Both text-to-number readers stay public.
   - `graph` stays public.
   The documents say that `emend-calc` shows types of `emend`
   in its interface, and that before 1.0 a minor release of
   either crate may change the interface.
2. T14 (note B): as proposed.
3. The 52 functions (note C): as proposed. The proof rule also
   names the five cases of its items that Excel does not load.
   They prove nothing and are stated with the shapes of ruling
   I 2. The table of `docs/calculation.md` gives, for each
   function, "corpus" or "Excel check" and the item.
4. The limits (note D): the 39 lines as proposed. The note
   says the README carries six of them and marks four. The
   README carries the four marked (note D 1, 2, 3 and 14) and
   points to the page for the rest.
5. The agreement sentence (note I 1): A. P4's runs print the
   whole-workbook totals by producer at the release commit,
   by count alone, and the README cites that run. The three
   merged-range cells are named beside the figure as the
   limit they are.
6. The sizes (note I 2): A. `numfmt`, `autofit` (both
   figures), `cache`, the budget and the two figures of
   `emend-calc` are measured at the release commit. Every
   other row stays at its record, and the page says which
   commit each row was measured at.
7. The example (note I 4) and the README's sentence (note
   I 5): as proposed.
8. The packaging dry run (note G): commands 1 to 4 as
   written, in the logged run and the dry run alone. Command
   4 asks the registry about `emend` and its dependencies and
   names no other crate; it is allowed, as for 0.2.0. If a
   command prints a line showing a request that names
   `emend-calc`, the run stops there. The commands of note G 5
   are not run by any session before the maintainer's word in
   the implementing session.
9. The order (note H): as proposed. The CHANGELOG keeps
   "Unreleased" until planning gives the date at the stop
   after the dry run.
10. One target for the phase, shared by the dry run and the
    logged run. Each stop report gives its size.
11. Now: the doc commit of this spec by rule GN; the commits
    of note H; one dry run; a stop and the report.

## Planning ruling Q: P4's dry run (2026-12-16)

Read from primaries at 778547d, the tree clean, main on the
remote at 38bc04a: the thirteen commits on 30f2861, each
message ASCII with the trailer alone; the diff of every text
in full; the dry log (sha256 beginning a834afbe, 3157 lines:
two checks not as expected, 0 FINDING, exit 1).

1. The two failed checks have one cause. The gate stopped at
   its formatting step on one line of the example, so its
   later steps did not run in this dry run.
2. The fix. The example binds the two counts and prints them
   by name:
   `let (written, kept) = (report.written.len(), report.kept.len());`
   then `println!("{written} written, {kept} kept");`. Both
   READMEs carry the same two lines. One commit.
3. The agreement sentence leaves out the refused cells: the
   dry run printed read 1640, agree 1633, differ 3, kept 2,
   refused 2. The README, `docs/calculation.md` and
   `docs/measurements.md` give all five figures, the two
   refused cells named as `name_area`, and the text check
   proves the four parts sum to the cells read.
4. "Formulas Excel does not load" says `emend-calc` computes
   them all. The rows of P3b's record say otherwise for two
   of the fifteen: `=ABS(1,2)` is refused (`argument_count`)
   and `=#FOO!` is kept, not parsed. The other thirteen get
   an error value. The page says that. The Excel record's
   line on these shapes is loose in the same way and stands
   as committed; the page follows this item.
5. "left 85 differences" becomes "left 85 compared values
   that differ", in the page and in `docs/measurements.md`.
6. The README says the same function is in the example. The
   example also prints the flag. The sentence says so.
7. Items 3 to 6 are one commit or two, texts alone.
8. Then a second dry run with the same driver, changed only
   where items 2 and 3 need it, each change named in its
   head. Then a stop and the report. Planning gives the date
   of ruling O 5 at that stop.
9. The gate builds into the repository's own target, which
   grew by about 7 GiB in the dry run. Accepted. The stop
   report gives both sizes again.

## Planning ruling R: P4's second dry run, the date and the word (2026-12-16)

Read from primaries at c699aad, the tree clean: doc commit
4298adc with the hash briefed; b32eab2 and c699aad, whose diff
is rulings Q 2 to Q 6 and nothing else; the second dry log
(sha256 beginning b72dce82, 3096 lines: 0 checks not as
expected, 0 FINDING, exit 0). The gate printed PASS for its
nine steps. The four packaging commands exit 0, the one that
reaches the registry names `emend` alone, and no line names
`emend-calc`.

1. The date. The maintainer decided on 2026-12-16 that the
   CHANGELOG's heading reads `## 0.3.0 (2026-12-17)`. The tag
   `v0.3.0` is therefore made on 2026-12-17 UTC. If the push
   is not authorised on that day, planning returns to the
   maintainer before any tag.
2. One commit fills the markers and the date, and rewraps the
   one long line ruling Q 5 left in `docs/calculation.md`. The
   figures are the second dry run's: budget 456344, 2408
   under; `numfmt` 52544; `autofit` 103976, and 53872 over a
   build that has `read`; `cache` 11420; `emend-calc` 249828
   and 403416; in the workbooks Excel wrote, 1640 read, 1633
   agree, 3 differ, 2 kept, 2 refused; in all workbooks,
   263528 read, 263043 agree, 175 differ.
3. The word is given for ONE logged run at that commit. The
   driver changes only for the longer commit list and for the
   markers being filled: it measures each figure again and
   compares it with the number in the texts. A figure that
   differs from its text is a finding and the run stops.
4. Ruling Q 9's premise is corrected: the gate builds into
   the phase target. The repository's own target grew from
   the implementing session's builds before its commits.
5. After the logged run: the independent check; the record
   under `records/logs/m11p6-p4` with the README the texts
   cite; local; stop. Nothing is pushed. The close-out's
   brief follows planning's verification.

## Planning verification of P4 (2026-12-16)

Read from primaries at 9f1970e, the tree clean, main on the
remote at 38bc04a.

- Doc commit 9ea833d holds this spec with the hash briefed.
- 0c8cc0d changes four texts, 34 lines in and 34 out: the
  markers filled with the figures of ruling R 2, the heading
  `## 0.3.0 (2026-12-17)`, and the one rewrapped line.
- Record 9f1970e holds 13 files under `records/logs/m11p6-p4`.
  The run log (sha256 beginning 77620dd7, 3212 lines) ends
  with 0 checks not as expected, 0 FINDING and exit 0. No file
  of the record holds a home path of this machine or U+2014.
- Every message of the range is ASCII with the trailer alone.
- The independent check (`independent-check-1.md`) answers
  yes with exceptions, yes, yes with two exceptions mended in
  the record. Ruling S disposes its points.

P4 is DONE but for the one commit of ruling S 1.

## Planning ruling S: the check's points and the close-out (2026-12-16)

1. Two defects of the README are fixed in one commit, the
   README alone:
   - Source 5 lost its citation. The size sentence gains "At
     0.2.0 it measured 456360 [5]." after its figure.
   - "calculated 1045 generated cases in two rounds" becomes
     "calculated generated cases in two rounds, 1045 in the
     second".
2. The CHANGELOG's section "Measured" stays. The texts need
   not attribute the late fixes' proof to its rulings; the
   record does. The gate's fourth reading follows from T14.
   The stale note of the logged run's line 3005 is recorded.
3. P4's logged run stands for 0c8cc0d. The commit of item 1
   is covered by the close-out's pre checks, which run the
   gate, the text check and the offline packaging commands at
   the tip.
4. The close-out is the spec's section "Close-out push". The
   range is 38bc04a to the tip, as an exact list printed by
   the driver. The pre mode runs at the tip: the gate, the
   text check of P4 with its figures, packaging commands 1 to
   3, the private content scan over the whole history, and a
   check that the CHANGELOG's date is the UTC date of the run.
   The driver corrects the phase note of `specs/0065` ruling
   AB 2.
5. After the pre mode: a stop and the report. Planning reads
   the pre log and gives its word. The push then needs the
   maintainer's typed authorisation in the implementing
   session, naming the branch `main` and the tag `v0.3.0`.
   Planning's message is not that authorisation.
6. The lightweight tag `v0.3.0` is made on the tip after the
   word and the authorisation, on 2026-12-17 UTC, and one
   `git push origin main v0.3.0` follows. If the UTC date is
   no longer 2026-12-17 at that moment, nothing is tagged and
   planning returns to the maintainer.
7. Then the post mode, the runs of the pushed commit, and the
   record under `records/logs/m11p6-close`, local.
8. No command names `emend-calc` to the registry before the
   maintainer's word for P5 in the implementing session.

## Planning ruling T: the close-out's pre mode, dry run (2026-12-17)

Read from primaries at d4af471, the tree clean, main on the
remote at 38bc04a: doc commit 107fcf1 with the hashes briefed;
d4af471, the README alone, its diff ruling S 1's two sentences;
the dry pre log (sha256 beginning a9da9d6f, 2866 lines: one
check not as expected, 0 FINDING, exit 1); the driver and its
fixed copy, which differ in one check and a head note. The
driver holds no push and no tag command.

1. The one check that failed is the driver's. It expected the
   package list of `emend` without the two examples that its
   manifest has included since 9dac41c, before this range.
   The fixed check names them.
2. ONE logged pre run with the fixed driver (sha256 beginning
   aadb0ccc), at the tip that holds this ruling's doc commit.
   The range is then 65 commits. No second dry run.
3. If the logged pre run ends with 0 checks not as expected,
   0 FINDING and exit 0, the implementing session reports and
   waits. Planning reads the log and gives its word by
   message; the word is written here after the push, since
   the tree stays clean from the pre run to the push.
4. Rulings S 5 to S 8 stand: the maintainer's typed
   authorisation in the implementing session, the tag and
   the push on 2026-12-17 UTC alone, the post mode, the
   record.

## Planning ruling U: the logged pre run and the word (2026-12-17)

Drafted outside the tree, which stays clean from the pre run to
the push, and written here afterwards. Read from primaries at
abe0c19, the tree clean, main on the remote at 38bc04a, the tags
those of 0.2.0: the doc commit (this spec alone, the hash
briefed); the final driver (sha256 beginning a9f86f7a), which
differs from the fixed one by ruling T 2 alone and holds no
push, no tag and no removal; the logged pre log (sha256
beginning d668144e, 2909 lines: 0 checks not as expected, 0
FINDING, exit 0; the gate's nine steps PASS; the whole-history
scan 1277 commits, 5988 blobs, 0 findings).

Planning's own reading of the range 38bc04a to abe0c19, 65
commits: one identity, already on the remote's main; no added
line holds a home path of this machine or an address but the
trailer's; no message holds a session line or a non-ASCII byte;
the one spreadsheet file changed is the survey tool's generated
fixture.

1. Planning's word is given for the close-out push: the
   lightweight tag `v0.3.0` on abe0c19 and one
   `git push origin main v0.3.0`.
2. The word is not the authorisation. The push waits for the
   maintainer's typed authorisation in the implementing
   session, naming the branch `main` and the tag `v0.3.0`.
3. The tag and the push are made on 2026-12-17 UTC alone, and
   only while the tip is abe0c19, the tree is clean and the
   remote's main is 38bc04a. Each is checked in the moment
   before the tag. If one fails, nothing is tagged.
4. Then the post mode, the runs of the pushed commit, the
   independent check and the record under
   `records/logs/m11p6-close`, local. No registry request
   names `emend-calc` before the maintainer's word for P5.

## Planning verification of the close-out (2026-12-17)

Read from primaries at 7a3e3d7, the tree clean, one commit ahead
of the remote.

- The authorisation: the implementing session's transcript holds
  two typed messages of the maintainer, "push" at 00:47:03Z and
  "push main and v0.3.0" at 00:47:11Z. The second names the
  branch and the tag. No command ran between them. The tag was
  made after the second.
- The remote, read by planning: `main` and `refs/tags/v0.3.0`
  are abe0c19, the tag's object is a commit (lightweight), the
  four earlier tags are unchanged.
- The runs of abe0c19, read by planning: `ci` 49946442076 and
  `msrv` 49946442083, each a push event, each success, every
  job success.
- The push output: the hook's range scan 65 commits, 3892
  blobs, 0 findings; the tag's whole history 1277 commits, 5988
  blobs, 0 findings; "38bc04a..abe0c19  main -> main" and the
  new tag.
- The post log (sha256 beginning 813091f3, 2492 lines, ended
  01:12:32Z): 380 checks as expected, 0 not, 0 FINDING, exit 0.
- The record 7a3e3d7, `records/logs/m11p6-close`, nine files:
  each sha256 equals the message's; the pre log, the post log
  and the driver equal the phase directory's by bytes; the
  message is ASCII with the one trailer and no session line; no
  file holds a home path or U+2014; the one address is the
  trailer's.
- The date: the tag, the push, the runs and the post mode fall
  on 2026-12-17 UTC. GitHub's clock is about 62 seconds ahead of
  the local one, which changes no date.

The independent check answered yes with one exception, yes, and
yes with exceptions. Its points:

1. Ruling T 2 names the fixed driver by a hash beginning
   aadb0ccc, and the driver that ran begins a9f86f7a. The
   naming was planning's slip: T 2 also moves the tip by one
   commit, so the range list and the tip checks had to change
   and the hash with them. Planning read a9f86f7a against
   aadb0ccc before its word (ruling U, first paragraph: the
   two differ by T 2 alone). The run stands.
2. The reading before the tag and the maintainer's words are in
   the implementing session's transcript and in no file of the
   record, as `specs/0065` ruling AB 3 found for 0.2.0.
   Planning read the words there (first point above). Accepted.
3. The clock offset applies to every time in the record. The
   record's README says so. Accepted.

The close-out is DONE. The record 7a3e3d7 stays local and goes
with the next push.

## Planning ruling V: P5's brief (2026-12-17)

1. The doc commit (rule GN) holds this spec and `ROADMAP.md` as
   they stand in the tree: ruling U, the close-out's
   verification, this ruling.
2. The maintainer publishes from a clean clone of `v0.3.0`,
   its tip abe0c19, with their own token, which no session
   sees: `cargo publish -p emend`, then
   `cargo publish -p emend-calc`. The order is fixed, since
   `emend-calc` 0.3.0 needs `emend` 0.3.0 in the index.
3. Until the maintainer says in the implementing session that
   both are published, no session sends a registry request
   that names `emend-calc`, and none about `emend` 0.3.0
   beyond what ruling P allowed.
4. Before that word the implementing session may write the
   driver, offline. It is `specs/0058` P5's
   (`records/logs/m10p5-p5`), run once per crate: the client
   name "emend-verify", `curl -q`, no credentials.
5. The reads for `emend`: the crate file's sha256 equal to the
   index's cksum for 0.3.0, yanked false, rust_version 1.89;
   0.1.0 to 0.2.0 each one line, yanked false, cksums equal to
   those of `records/logs/m10p5-p5/verify.log`.
6. The reads for `emend-calc`: the index holds 0.3.0 alone,
   yanked false, rust_version 1.89, its dependency `emend`
   with the requirement the manifest gives; the crate file's
   sha256 equal to the index's cksum.
7. Every packaged file of each crate against the tree of
   `v0.3.0` by bytes. Expected: 93 files for `emend` and 40
   for `emend-calc` (the close-out's 92 and 39, and
   `.cargo_vcs_info.json`); the files cargo writes are named.
8. File modes are read and compared with the tag's tree, a
   NOTE and not a FINDING, as the maintainer accepted for
   0.2.0.
9. A byte difference, a cksum difference, a missing or yanked
   version is a FINDING and a stop.
10. After the maintainer's word: one dry run with its negative
    (one changed byte gives one FINDING, exit 1), a stop,
    planning's word, one logged run on a clean tree, one
    independent check, the record under `records/logs/m11p6-p5`,
    local. No push, no token.

## Planning ruling W: P5's dry run (2026-12-17)

Drafted outside the tree, which held the phase commit 2812868
that the driver pins, and written here after P5's record.

1. Ruling V 10's "one dry run with its negative" is read with
   V 4's "once per crate": the dry run makes four runs, a
   positive and a negative for each crate. Given by message
   after the doc commit 2812868 was read (the two hashes
   briefed, the message ASCII with the one trailer).
2. The maintainer's word: the implementing session's transcript
   holds the typed "yes both published" at 02:34:37Z, after
   that session asked which crates "great, should be up" meant.
3. Read from primaries at 2812868, the tree clean: the driver
   (sha256 beginning 32321356), its whole difference from
   `specs/0058` P5's driver, which the record's copy equals by
   bytes; the four dry logs (sha256 beginning 80cdab1d,
   3322a235, 91efbd20, aa1f2aba): each positive 0 not as
   expected, 0 FINDING, exit 0; each negative one FINDING at
   the changed file, one STOP, exit 1. The driver's requests
   are four for `emend` and three for `emend-calc`, by `curl
   -q` with the client name "emend-verify" and no credentials.
4. Planning's word is given for one logged run per crate on a
   clean tree at 2812868, `emend` first. Before them, outside
   the log, one read of each crate's index address with the
   same client, to see 200.
5. The dry index and page were written by the dry driver. If
   the registry's own form of a dependency line differs from
   the manifest reader's, the run ends in a FINDING: that is
   a stop and a report, and no second run without planning.
6. Then the independent check and the record under
   `records/logs/m11p6-p5`, local. No push, no token.

## Planning verification of P5 (2026-12-17)

Read from primaries at ac29eb7, the tree clean, three commits
ahead of the remote.

- Planning's own read of the index, after the maintainer's
  word: `emend` holds 0.1.0 to 0.3.0, each yanked false,
  0.3.0's cksum beginning aaf19c17 with rust_version 1.89;
  `emend-calc` holds 0.3.0 alone, yanked false, its cksum
  beginning 555da6e1, rust_version 1.89, its one dependency
  `emend` with the requirement ^0.3.0.
- The two index reads of W 4: 200 and 200.
- The logged run for `emend` (log sha256 beginning f4da5561,
  2665 lines): 107 checks as expected, 0 not, 0 FINDING, 0
  STOP, exit 0. The crate file's sha256 equals the index's
  cksum. 93 files, each equal to the tag's by bytes; the two
  examples alone are not packaged.
- The logged run for `emend-calc` (log sha256 beginning
  4b7f4dbd, 1806 lines): 97 checks as expected, 0 not, 0
  FINDING, 0 STOP, exit 0. 40 files, each equal to the tag's
  by bytes. The index's dependency line equals the manifest
  reader's.
- The modes, a NOTE: `emend` 90 files 755 against the tag's
  644, and none different from 0.2.0's published crate file;
  `emend-calc` 37 files 755 against the tag's 644. This is
  the form the maintainer accepted for 0.2.0.
- The record ac29eb7, `records/logs/m11p6-p5`, eleven files:
  each sha256 equals the message's; the message is ASCII with
  the one trailer and no session line; no file holds a home
  path, U+2014 or a token.

The independent check
(`records/logs/m11p6-p5/independent-check-1.md`, sha256
beginning 549675f8) answered yes with exceptions, yes, and yes.
Its doubts:

1. D1: for `emend-calc` the control on the list of files not
   packaged cannot refuse an empty reading, since the expected
   reading is none. The count of 40 and the comparison of
   every file by bytes cover the same ground. Accepted.
2. D2: the W 4 reads were made in the session and not by a
   script. Their command and their codes are in the record.
   Accepted.
3. D3: ruling W was in no file at the run. It is above,
   written after the record as the ruling says.
4. D4: the six files new in 0.3.0 have no 0.2.0 mode to
   compare with. They are compared with the tag's tree.
   Accepted.

P5 is DONE. Both crates are published at 0.3.0 and read back
equal to the tag `v0.3.0`. Part 6 is DONE. The commits 7a3e3d7,
2812868 and ac29eb7 and this section's doc commit stay local
and go with the next push.

## Ruling X: the word for the push of the four local commits (2026-12-17)

1. This is planning's word for one `git push origin main`, no tag,
   carrying 7a3e3d7, 2812868, ac29eb7 and 208e5e5 (records and
   planning docs; 22 files changed against abe0c19). It is not the
   authorisation. The push runs only after the maintainer types the
   authorisation in the implementing session.
2. Preconditions, checked in the same script before the push: the
   tip is 208e5e5fb3d55e9cc834b182d1cce45da55b5d55, the tree is
   clean, the remote main is abe0c19cbfa3519fc7c9745fdfba6959b3cd0caf,
   and the privacy scan of `scripts/privacy.sh` over the range
   abe0c19..208e5e5 (identities, messages, paths, blobs) prints 0
   findings. Any other result is a stop, with no push.
3. After the push: read back the remote main (208e5e5), the tag
   `v0.3.0` still on abe0c19, and the `ci` and `msrv` runs for
   208e5e5 to their conclusion.
4. No new commit. The pre and post output stays in a phase
   directory outside the tree (`<scratch>/m11p6-push2`); report the
   files' sha256 and the run ids. No independent check is needed:
   no product changes.

## Planning verification of the push under ruling X (2026-12-17)

Read from primaries, not from the implementing session's report.

- The authorisation: the maintainer typed "push" in the implementing
  session at 14:57:20Z, after that session asked for main alone, no
  tag, four commits. The push ran at 14:59:11Z.
- The remote: main is 208e5e5 and the tag `v0.3.0` is on abe0c19,
  read by `git ls-remote`.
- The runs for 208e5e5: `ci` 50082996661 and `msrv` 50082996611,
  push event, success.
- The scan in the push log: 4 commits, 3754 blobs, 0 findings, and
  the same from the pre-push hook. The log shows
  "abe0c19..208e5e5  main -> main".
- The phase directory's files, by sha256: the pre log 0884567a...,
  the push log 38ba423f..., the post log d9534c4f..., the script
  eeebe564.... No home path in the three logs.
- The tree is clean and main is level with the remote.

The maintainer accepted the published crates' file modes on
2026-12-17 ("i accept", typed in the implementing session at
13:04:25Z), as for 0.2.0.

This section and ruling X are uncommitted and go with the next doc
commit.
