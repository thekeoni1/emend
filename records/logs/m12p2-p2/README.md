# specs/0069 P2 logs: the eleven date and time functions

These logs cover `specs/0069-calc-functions-fourth-set.md`, "Date and
time (P2)", under planning's ruling D (in the spec at ccf74ae) and ruling
E. Ruling E reached this session as a file outside the tree, sha256
9b7d8001...; it goes into the spec after this record, and it was handed
to the independent check as that file.

- `<phase>` is `<home>/.cache/emend-build/m12p2-p2`.
- `<build>` is `<home>/.cache/emend-build`.
- `<corpus>` is `<home>/emend-testing/corpus`.

## The commits

Oldest first; their parent is 6b5edef, P1's record. The run log prints
the last six (run.log 546-552), checks the chain back to 11d5812, main as
pushed at `specs/0068`'s close-out (lines 556-564), and origin's main
(line 567).

- f7ff44d: planning's documents (ruling B, P1's verification, ruling C;
  ROADMAP).
- c6c4eb1: the carry of ruling C 2 and 3, a doc line of text.rs and
  tests alone.
- ccf74ae: planning's ruling D.
- 059f744: the eleven date and time functions.

Ruling E item 3 gave the word for the logged run: the tip 059f744, the
driver unchanged (sha256 987611ee...), and a new run directory. The log
prints the invocation and the driver's sha256 (run.log 11 and 13). The
run directory shows only as `<run>`, and the driver refuses one that
exists.

## Files

| File | sha256 |
|---|---|
| run.log, the logged run at 059f744 | bf21cd0142b007c1df3b9af7d36691d98b0a6f581ce6f87184991bb9d7c4c948 |
| dry1-run.log, dry run 1 at 059f744 | 057eaf3b6a8497571f696b726912e0cb49517518a8fc7089c0a28457b2473a1b |
| m12p2-p2-run.sh, the driver of both runs | 987611eee2cb951db234ac2800c8f35170dffd86fa5d9cffee4620a96f4c3997 |
| design-note.md, the P2 design note planning read for ruling D (ruling D, spec line 343, gives its prefix 233cf9b6...) | 233cf9b6635b737a52c9f6730ae82a1a59407c8e5fe0de37abd691594c87423a |
| independent-check-1.md, the independent check | (in the commit) |

The driver's header (its lines 2-4) says it was made from P1's
(records/logs/m12p2-p1/m12p2-p1-run.sh), as ruling D 7 asks.

## Dry run 1

- Ran at 059f744 from 2026-12-18T13:48:26Z to 14:01:25Z (dry1-run.log
  2 and 1767).
- 105 checks and controls as expected, 0 not, 0 FINDING lines, exit 0,
  no home path (dry1-run.log 1764-1771).
- Ruling E read it and gave the word.

## The logged run

It ran from 2026-12-18T14:02:16Z to 14:15:14Z (run.log 2 and 1767) and
exited 0 (line 1770). Summary: 105 checks and controls as expected, 0
not, 0 FINDING lines, "run log checks all as expected: yes" (lines
1764-1768). No line holds a home path (line 1771).

- The commits (lines 545-595):
  - the code commit is HEAD and the tree is clean (553, 555);
  - the chain (556-564) and origin's main (567);
  - the messages from 953ca91 to 059f744 (568), nine commits as the
    chain at 547-564 lists them;
  - each P2 doc commit's files and planning's sha256 (571-573,
    579-580);
  - the carry's two files: one line of text.rs changed, test lines
    added alone (574, 578);
  - the code commit's eleven files (581);
  - the core, the manifests and the lock file untouched since 11d5812,
    and of the tools tools/calc-survey/src/compare/whole.rs alone
    changed, by added lines alone (584, 587);
  - one mention of unsafe (590);
  - ASCII with no U+2014 (591);
  - lib.rs's "52" kept (595).
- The gate exits 0 with PASS on its nine steps (lines 607-608), and
  emend-calc depends on emend alone (line 613).
- Tests:
  - on the host: emend-calc 293, calc-survey 124, ref-survey 31 (lines
    918, 1053, 1095);
  - on i686-unknown-linux-musl, the same (lines 1417, 1552, 1594);
  - emend-calc's tests by module, checked on each target (lines
    1096-1113 and 1595-1612): eval::dates 38 and recalc 25, with the
    code commit's nine new tests in dates/tests.rs and one in
    recalc/tests.rs (the diff); the other modules as the driver's CALC_MODS
    states them.
- The core's budget: 989560 - 533216 = 456344, unchanged (lines
  1683-1684).
- The counts over the 39:
  - --whole read 39 workbooks (line 1724);
  - written by Excel 1640 1633 3 2 2 0, and all 263528 263043 175 277 3
    30, as read, agree, differ, kept, refused and stale (lines
    1725-1726); both rows equal the record's (line 1732);
  - against P1's logged output (sha256 3f8d777a..., line 1736), the
    fresh output gains 88 total and function lines for the 11: 11 x 7
    total lines and 11 function lines (lines 1738-1739). NOW's are 0 and
    unproven (lines 1740-1748), and each line of the other ten is 0 or
    unproven (line 1750).
- Ruling D 5: no workbook line of the 11 (line 1749), no workbook calls
  NOW (line 1751), and with the 11's lines taken out no line changed
  (lines 1752-1754): the rest is P1's logged output byte for byte (line
  1756). The driver's controls for the comparison hold (lines
  1757-1762).

The function count, 122, is fixed by emend-calc's test
`the_functions_are_found_in_any_case_with_their_limits`
(`FUNCTIONS.len()`), which passed on both targets (run.log 711 and
1198). The log never prints the figure 122 itself; the 88 lines of
lines 1738-1739 include a function line for each of the 11.

Apart from the start and end times, the free space, test timings, and
the order of the test and Compiling lines that cargo prints in
parallel, the logged log's lines match dry run 1's.

## The independent check

independent-check-1.md holds the answer verbatim: PARTLY, YES (with a
caveat), PARTLY. After it, this README was changed only at the four
statements its question 3 named:
- the design note's full sha256 is said to be the file's, with ruling
  D's prefix cited;
- the nine messages are derived from the chain's lines;
- the ten new tests are cited to the diff;
- the function count's line names the log's lines 711 and 1198 and says
  the log never prints 122, and cites lines 1738-1739.

Its points go to planning, unchanged in this record:
- ruling D 4's 1E308 and -1E308 is not in each number argument: HOUR
  has neither, MINUTE lacks -1E308, SECOND lacks 1E308, DAYS360's and
  YEARFRAC's start lack 1E308 and their end -1E308. The code commit's
  message says "1E308 and -1E308 in each number argument of the 11",
  which overstates the tests;
- NOW has no test in the 1904 system;
- WEEKNUM with an empty second argument gives #NUM! (read as 0), a case
  neither the spec nor a test decides;
- recalc's TODAY is now the floor of the serial rounded to the
  millisecond, so it differs from before within half a millisecond of
  midnight; no test or sentence says so;
- the driver shows "calls NOW" by the survey's own counter, not by an
  independent reading of formula text, and its check label at run.log
  587 holds only together with line 584.

## Ruling E 5

For P4, no change now: `WEEKNUM` of type 21 for the first days of
January 1900 gives `#NUM!`, since the week belongs to a year before the
system. It gets a tagged case under named choice 8.

## Not done in P2

The reference run of the 11 against LibreOffice and their tagged cases
are part 2's P4, and the Excel check is part 4's. P2 writes no document
sentence.
