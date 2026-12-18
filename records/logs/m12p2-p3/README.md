# specs/0069 P3 logs: the six lookup functions

These logs cover `specs/0069-calc-functions-fourth-set.md`, "Lookup
(P3)", under planning's ruling G (in the spec at 65fd4dc) and ruling H.
Ruling H reached this session as a file outside the tree, sha256
2960be83...; it goes into the spec after this record, and it was handed
to the independent check as that file.

- `<phase>` is `<home>/.cache/emend-build/m12p2-p3`.
- `<build>` is `<home>/.cache/emend-build`.
- `<corpus>` is `<home>/emend-testing/corpus`.

## The commits

Oldest first; their parent is cb24375, P2's record. The run log prints
the last six (run.log 578-584), checks the chain back to 11d5812, main as
pushed at `specs/0068`'s close-out (lines 588-602), and origin's main
(line 605).

- 6ed1845: planning's documents (ruling E, P2's verification, ruling F;
  ROADMAP).
- 9f8e11a: the carry of ruling F 1 to 3, tests alone.
- 65fd4dc: planning's ruling G.
- 1b5fa95: HLOOKUP, LOOKUP, COLUMNS, ADDRESS and HYPERLINK.
- 5e4c0a0: INDIRECT and the class reference_style_not_read.

Ruling H item 5 gave the word for the logged run: 5e4c0a0, the driver
unchanged (sha256 c4d2f094...), and a new run directory. The log prints
the invocation and the driver's sha256 (run.log 11 and 13). The run
directory shows only as `<run>`, and the driver refuses one that exists.

## Files

| File | sha256 |
|---|---|
| run.log, the logged run at 5e4c0a0 | c8b5f1e47abaa5022454d3a860682e3198100f0bd0931673c882fc22ca746e69 |
| dry1-run.log, dry run 1 at 5e4c0a0 | 86868e19a2be50b6c600e20f68ff887b35905e75b635a90b80c4654ccbde22fc |
| m12p2-p3-run.sh, the driver of both runs | c4d2f094924329f4960b3cd86c95d15432294b8fa08ae37b38f714aa1ab13edb |
| design-note.md, the P3 design note planning read for ruling G; the full sha256 is the recorded file's own, and the spec, line 486, gives its prefix 7f1e4413... | 7f1e4413681a0053b65ea314261edf4ae4683d4949734f6b2b5af1a3668eeb0d |
| independent-check-1.md, the independent check | (in the commit) |

The driver's header (its lines 2-4) says it was made from P2's
(records/logs/m12p2-p2/m12p2-p2-run.sh), as ruling G 8 asks.

## Dry run 1

- Ran at 5e4c0a0 from 2026-12-18T14:51:56Z to 15:04:58Z (dry1-run.log
  2 and 1886).
- 115 checks and controls as expected, 0 not, 0 FINDING lines, exit 0,
  no home path (dry1-run.log 1883-1890).
- Ruling H read it and gave the word.

## The logged run

It ran from 2026-12-18T15:05:47Z to 15:18:48Z (run.log 2 and 1886) and
exited 0 (line 1889). Summary: 115 checks and controls as expected, 0
not, 0 FINDING lines, "run log checks all as expected: yes" (lines
1883-1887). No line holds a home path (line 1890).

- The commits (lines 577-637):
  - the code commit is HEAD and the tree is clean (585, 587);
  - the chain (588-602) and origin's main (605);
  - the messages from 953ca91 to 5e4c0a0 (606): fifteen commits,
    derived from the chain's fifteen parent checks at 588-602;
  - each P3 doc commit's files and planning's sha256 (609-611,
    616-617);
  - the carry's one file, test lines added alone (612, 615);
  - the commit of the five's six files and the code commit's eleven
    (618-619);
  - the core, the manifests and the lock file untouched since 11d5812,
    and of the tools tools/calc-survey/src/compare/whole.rs alone
    changed, by one line in the code commit (622, 625);
  - one mention of unsafe (628);
  - ASCII with no U+2014 (629);
  - 128 functions and 19 classes, each declared once (634);
  - lib.rs's "52" kept (637).
- The gate exits 0 with PASS on its nine steps (lines 649-650), and
  emend-calc depends on emend alone (line 655).
- Tests:
  - on the host: emend-calc 307, calc-survey 124, ref-survey 31 (lines
    974, 1109, 1151);
  - on i686-unknown-linux-musl, the same (lines 1487, 1622, 1664);
  - emend-calc's tests by module, checked on each target (lines
    1152-1169 and 1665-1682): eval::lookup 22 and recalc 28, from P2's
    11 and 25 (records/logs/m12p2-p2/run.log 1103 and 1112). Each
    commit's own diff gives the 14 new tests (`git show 1b5fa95` and
    `git show 5e4c0a0`): eight in lookup/tests.rs at 1b5fa95, and three
    in lookup/tests.rs and three in recalc/tests.rs at 5e4c0a0. The
    other modules are as the driver's CALC_MODS states them.
- The core's budget: 989560 - 533216 = 456344, unchanged (lines
  1753-1754).
- The counts over the 39:
  - --whole read 39 workbooks (line 1794);
  - written by Excel 1640 1633 3 2 2 0, and all 263528 263043 175 277 3
    30, as read, agree, differ, kept, refused and stale (lines
    1795-1796); both rows equal the record's (line 1802);
  - against P2's logged output (sha256 75990b36..., line 1806), the
    fresh output gains 48 total and function lines for the 6: 6 x 7
    total lines and 6 function lines (lines 1808-1809), each 0 or
    unproven (lines 1811-1858).
- Ruling G 6:
  - no workbook line of the 6 (line 1859), and each line of ADDRESS and
    INDIRECT is 0 or unproven (line 1860);
  - the new class's 6 lines, each a total of 0 (lines 1862-1868);
  - no workbook calls one of the six (line 1869);
  - with the 6's lines and the new class's taken out, no line changed
    (lines 1870-1872): the rest is P2's logged output byte for byte
    (line 1874);
  - the driver's controls for the comparison hold (lines 1875-1881).

The function count is fixed twice: by line 634, which reads the
declaration of FUNCTIONS at 128, and by emend-calc's test
`the_functions_are_found_in_any_case_with_their_limits`
(`FUNCTIONS.len()`), which passed on both targets (run.log 750 and
1257).

Apart from the start and end times, the free space, test timings, and
the order of the test and Compiling lines that cargo prints in
parallel, the logged log's lines match dry run 1's.

## The independent check

independent-check-1.md holds the answer verbatim: PARTLY, YES, PARTLY,
and "No figure is wrong". After it, this README was changed only at the
points its question 3 named:
- the design note's full sha256 is said to be the recorded file's, with
  the spec's prefix cited;
- the fifteen messages are derived from the chain's parent checks;
- the 14 new tests are cited to each commit's own diff;
- the module counts before this phase are cited to P2's record.

Its points go to planning, unchanged in this record:
- the test of a formula fed through INDIRECT accepts either outcome for
  K5 (computed 13, or refused), so J5 alone pins the behaviour;
- the tests of a read refused for the order assert `cell_refused`,
  which does not tell `order` from another refusal of that class;
- `INDIRECT("NOPE")` gives `#REF!` as a name the caller does not give:
  that is Excel's for every workbook only if a name not given is always
  one the workbook does not define (ruling G 3);
- a few doc lines are longer than the usual width;
- the driver's header says "P3's four commits" (run.log 19) and lists
  five;
- "calls one of the six" is read by the survey's counter
  `whole.fn.<F>.read`, not from the formula text.

## Ruling H 2 and 3

A cycle of two cells through INDIRECT is not found as a cycle. The cell
that calls INDIRECT is refused for the order, and the other is stale.
Neither cell is given a value, and the test
`a_cycle_through_indirect_is_left` and recalc.rs's module doc state it.
Item 3 accepts four further choices, and the code and its tests stay as
they are:
- a union or an intersection in the text is refused as a written one
  is;
- a table's bare name gives its data, tagged in P4;
- the second argument follows the evaluator's logical rule;
- the changed test of the formulas fed by every edit.

## Not done in P3

The reference run of the six against LibreOffice and their tagged cases
are part 2's P4, and the Excel check is part 4's. docs/calculation.md is
left until part 4 (ruling G 7).
