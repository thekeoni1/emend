# specs/0070 P2 logs: the five database functions

These logs cover `specs/0070-calc-functions-fifth-set.md`, "Database
(P2)", under planning's rulings E and F (in the spec at ff7238e and
955d3b0) and ruling G. Ruling G reached this session as a message; its
draft is outside the tree (planning's file 0070-ruling-G-draft.md,
sha256 d05fd89f...) and goes into the spec after this record. Its text
was handed to the independent check as a file.

- `<phase>` is `<home>/.cache/emend-build/m12p3-p2`.
- `<build>` is `<home>/.cache/emend-build`.
- `<corpus>` is `<home>/emend-testing/corpus`.

## The commits

Oldest first. The first one's parent is 78d127b, P1's record. The run
log checks the chain back to 3dad53b by parent (run.log 574-578), main
as pushed, e17b4d4, as an ancestor 13 commits behind the code commit
with no merge (line 579), and origin's main (line 582).

- ff7238e: planning's documents, ruling E: `specs/0070` and ROADMAP
  (run.log 588-590).
- 5bf3a5e: the carry of ruling E 1, 2 and 5, in eval.rs, financial.rs
  and financial/tests.rs (line 591).
- 955d3b0: planning's ruling F (lines 592-593).
- 14ab172: DAVERAGE, DSUM, DCOUNT, DMAX and DMIN, and the class
  computed_criterion, ten files (line 594).

Ruling G item 2 gave the word for the logged run, at 14ab172 (item 1),
with the dry run's driver "changed only in its name and what a logged
run must change". Nothing else had to change: the run directory is
given by RUN_DIR. The file run, m12p3-p2-run.sh, is a byte copy of
m12p3-p2-run-dry1.sh, recorded here: both have sha256 50d95ec0..., the
sha256 both logs print (run.log 13, dry1-run.log 13). The invocation
line of both logs (line 11) names m12p3-p2-run.sh, a name the driver
prints itself, as P1's did (records/logs/m12p3-p1/README.md); the file
of the dry run was m12p3-p2-run-dry1.sh.

## Files

| File | sha256 |
|---|---|
| run.log, the logged run at 14ab172 | 6a475671f44b37d606f0af3ea97a539a12464d25ce2c192f336f401063d1b8c4 |
| dry1-run.log, the dry run at 14ab172 | f9f3a94bfd82b7f2b89b57ee71fae92c5aa6314e61ad086c73abbf806ac220a7 |
| m12p3-p2-run-dry1.sh, the driver of the dry run and the logged run | 50d95ec03b713e0cfcfbdfe09534dec2d5f2474774bc86198831b83139bc47b8 |
| design-note.md, the P2 design note planning read for ruling F | bf773ad1a1755b89883d3dab7a971e53bacb04699f22b534dba79fc357d1775c |
| gate.log, the gate before 14ab172 | ef497ab9ae0379e4f27759d7b6579c18ac2b8b9748d17771d902d96440fae2c7 |
| rule-table.md, each rule, its mark and its test | a23ceeda935c40d4b228001e9b8a33e522f73a6b3d570fb30b41ffa2bc196f04 |
| independent-check-1.md, the independent check | (in the commit) |

The driver's header (its lines 2-4) says it was made from P1's
(records/logs/m12p3-p1/m12p3-p1-run-dry3.sh) with ruling E 3's label
corrected: the check that ended "for the 6" in P1's log
(records/logs/m12p3-p1/run.log 1869; ruling E 3 quotes it as "the 6")
ends "for the five" (run.log 1871). The other changes from P1's driver
(records/logs/m12p3-p1/m12p3-p1-run-dry3.sh) are the chain, the
constants (the five, the new class, 342 tests, eval::database 19, graph
18, 141 and 21, the base whole.txt), two added checks (P1's record holds
files under records/logs/m12p3-p1 alone, run.log 587; SUMIF's criteria
tests do not change, line 601) and the planted controls, which name the
five and the lookalikes DCOUNTA and DSUMX.

gate.log prints PASS for each of its nine steps and "exit 0". Its
sha256 is that of P1's gate.log (records/logs/m12p3-p1/README.md): the
gate's output names no figure that changed.

rule-table.md is the table sent to planning in the stop report,
written before the code commit's message: each rule of the five, its
mark ([D], [S], [C] or [R]) and the test and line at 14ab172 that
states it, with the field's 1E308 and -1E308 for each of the five.

## The dry run

| Run | At | Driver | Started, ended | As expected, not, FINDING, exit |
|---|---|---|---|---|
| dry run 1 | 14ab172 | dry1 | 22:16:45Z, 22:32:59Z (dry1-run.log 2, 1940) | 111, 0, 0, 0 (1937-1939, 1943) |

On 2026-12-18. Ruling G read it and gave the word.

## The logged run

It ran from 2026-12-18T22:35:20Z to 22:53:58Z (run.log 2 and 1940) and
exited 0 (line 1943). Summary: 111 checks and controls as expected, 0
not, 0 FINDING lines, "run log checks all as expected: yes" (lines
1937-1941). No line holds a home path (line 1944).

- The commits (lines 571-613):
  - the code commit is HEAD and the tree is clean (571, 573);
  - the chain (574-579) and origin's main (582);
  - the messages from e17b4d4 to 14ab172 (583);
  - P1's record's files (587);
  - each doc commit's files and planning's sha256 (588-590, 592-593);
  - the carry's three files (591) and the code commit's ten (594);
  - the core, the manifests and the lock file untouched since e17b4d4,
    and of the tools tools/calc-survey/src/cases.rs alone changed, by
    P1's carry (597); no tool file after it (599);
  - PMT's tests and SUMIF's criteria tests unchanged (601);
  - one mention of unsafe (604);
  - ASCII with no U+2014 (605);
  - 141 functions and 21 classes, each declared once (610);
  - lib.rs's "52" kept (613).
- The gate exits 0 with PASS on its nine steps (lines 625-626), and
  emend-calc depends on emend alone (line 631).
- Tests:
  - on the host: emend-calc 342, calc-survey 130, ref-survey 31 (lines
    985, 1126, 1168);
  - on i686-unknown-linux-musl, the same (lines 1541, 1682, 1724);
  - by module on each target: eval::database 19 (lines 1173, 1729),
    graph 18 (lines 1185, 1741) and eval::criteria 11, unchanged
    (lines 1172, 1728).
- The core's budget: 989560 - 533216 = 456344, unchanged (lines
  1815-1816).
- The counts over the 39:
  - --whole read 39 workbooks (line 1856); its output has 2036 lines,
    sha256 02ff07cf... (line 1837);
  - written by Excel 1640 1633 3 2 2 0, and all 263528 263043 175 277 3
    30, as read, agree, differ, kept, refused and stale (lines
    1857-1858); both rows equal the record's (lines 1862, 1864);
  - against P1's logged output (sha256 d3f3eaa5..., line 1868), the
    fresh output gains 40 total and function lines for the five: 5 x 7
    total lines and 5 function lines (lines 1870-1871), each 0 or unproven
    (line 1914), and no workbook line (line 1913);
  - the new class's 6 lines, each a total of 0 (lines 1916-1922);
  - no workbook calls one of the five (line 1923);
  - with the five's lines and the new class's taken out, no line
    changed (lines 1924, 1926), and the rest is the base byte for byte
    (line 1928): 1990 + 40 + 6 = 2036.

The function count is fixed twice: by line 610, which reads the
declaration of FUNCTIONS at 141, and by emend-calc's test
`the_functions_are_found_in_any_case_with_their_limits`
(`FUNCTIONS.len()`), which passed on both targets (run.log 762 and
1316).

Apart from the start and end times, the free space, test timings, and
the order of the test and Compiling lines that cargo prints in
parallel, the logged log's lines match the dry run's: the two logs,
those parts masked and their lines sorted, are equal.

## Carried to P3 (ruling G)

- Item 3: the criteria rows are read in order, so a row with no
  condition, or an area past its rows in use, takes every record before
  a later row is read, while a computed criterion or an unread date
  text in an earlier row is refused. P3's code commit states this in
  the module doc, marked [C], with one test of both orders. The
  independent check (question 1, note (c)) finds the clause on an area
  past its rows in use not true of the code: that case is decided
  before any row is read (database.rs 287-290), so an earlier row's
  computed criterion or date text is not refused there. This goes to
  planning with this record; the record changes no code.
- Item 5: P3's tagged cases gain the empty text as a condition, the
  logical and number headers, DCOUNT with no field over a whole column,
  and item 3's two orders.
- Item 4: notes (a), (b) and (c) of the stop report are accepted as
  written: a database of one cell, C1, is read as an area; a defined
  name in an array place names its sheet; a criteria area past its
  sheet's rows in use takes every record.

## The independent check

independent-check-1.md holds the answer verbatim, but for the
substitution its header names. Its answers: YES (with three notes),
YES, PARTLY. After it, this README was changed only at the
points its question 3 named:
- the account of the drivers' names, and ruling G's items 1 and 2
  quoted (its points 1 and 3);
- the line range 1870-1871 (point 2);
- the label as P1's log and ruling E 3 give it, and P1's driver and
  README named as the primaries for the driver's changes and the
  gate's sha256 (points 4, 5 and 7);
- ruling G 3's clause on an area past its rows in use, with the
  check's finding (point 10).
Points 6, 8, 9, 11 and 12 rest on files this record holds
(design-note.md, rule-table.md), on the stop report sent to planning,
or on P1's README, and are unchanged. Its notes (a) and (b), and
point 10, go to planning.

## Not done in P2

The reference run of the 13 and their tagged cases are P3's; the Excel
check is part 4's. docs/calculation.md is left until part 4.
