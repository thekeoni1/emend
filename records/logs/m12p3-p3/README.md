# specs/0070 P3 logs: the reference cases of part 3

These logs cover `specs/0070-calc-functions-fifth-set.md`, P3, "the
reference run, the size". They were made under planning's rulings H and
I (in the spec at ac9a1e6), ruling J (in the spec at 1479a59) and
ruling K. Ruling K reached this session as a message. Its draft is
outside the tree (planning's file 0070-ruling-K-draft.md, sha256
170b521d...) and goes into the spec after this record. Its text was
handed to the independent check as a file.

- `<phase>` is `<home>/.cache/emend-build/m12p3-p3`.
- `<build>` is `<home>/.cache/emend-build`.
- `<corpus>` is `<home>/emend-testing/corpus`.

## The commits

Oldest first. The first one's parent is 6c760de, P2's record. The run
log checks the following:

- the chain back to 14ab172, by parent (run.log 770-776);
- main as pushed, e17b4d4, is an ancestor 20 commits behind the code
  commit, with no merge (line 777);
- origin's main (line 780).

The commits:

- 8cc4e9a: planning's documents, rulings G and H: `specs/0070` and
  ROADMAP (run.log 786-788).
- ac9a1e6: planning's ruling I (lines 789-790).
- bf48dee: ruling H 2, emend-calc, two files (line 791). A criteria
  row with no condition takes every record wherever it stands. A
  refusal met in a row is raised only when no row is without a
  condition. One test is added: 343 in all.
- 38cb7ce: the commit of the cases, calc-survey, three files (line
  792). It holds:
  - the case file `tools/calc-survey/cases/0070.txt`, 134 cases and
    the two controls;
  - the block form of ruling I 3 in the cases module;
  - three tests: 133 in all, 15 in the cases module.
- 1479a59: planning's ruling J (lines 793-794).
- 17b35c5: the tags commit (line 795), the code commit of the run. It
  holds the case file and its test.
  - Ruling J 4's five cause tags are put on 14 cases. Each of the 14
    case lines changes in its tag alone, from `-` (line 848).
  - dcount-2's field changes from `#9.1`, an empty cell of its block,
    to `#3.1`, the header cell it meant (line 848).
  - The header's tag line gains the five tags and nothing else (line
    850).
  - The header comment now says what an LO- tag names. It is
    rewrapped. With the tag line, 10 comment lines are removed and 11
    added, 21 in all. The stop report after dry run 2 said "13 comment
    lines change", which was wrong; ruling K 1's "21" is right.
  - The file's test forbade an LO- tag. It now takes the form
    specs/0069's test has after its ruling K: an LO- tag must be one of
    the five named in a const RULING_J_CAUSES. The spec's J 8 names the
    case file alone. The second file rests on a sentence of
    planning's message giving ruling J that J 8 lacks, accepted in
    ruling K 2.

The other checks of the commits (run.log 892-913):

- the core, the manifests and the lock file are untouched from e17b4d4;
  of the tools, 38cb7ce's three files alone differ (line 892);
- no tool file changes from P2's record to bf48dee (line 894);
- no crate file changes after bf48dee (line 896);
- unsafe is mentioned once, in lib.rs's `#![forbid(unsafe_code)]`
  (line 899);
- the six commits' files are ASCII with no U+2014 (line 900);
- 141 functions and 21 classes (line 905);
- the case file is not ignored (line 907);
- 14 cases carry an LO- tag (line 910);
- lib.rs's "52" is kept (line 913).

## The driver

The driver was made from specs/0069 P4's
(records/logs/m12p2-p4/m12p2-p4-run.sh), as ruling I 7 says, by a
script outside the tree. It changes P4's constants, its commit chain
(modelled on P2's driver) and its last sections. It adds three things:

- the earlier files' workbooks, written again (ruling I 3 b);
- the twins section (ruling I 4), with two planted controls of its
  readers;
- the nine refusals expected, each tagged.

For dry run 2, the driver of dry run 1 was changed for ruling J 8:

- the chain gains 1479a59 and the tags commit (AHEAD from 18 to 20);
- the tags commit's checks take 0069 P4's form;
- the LO- tag count is 14;
- the totals expected are ruling J 8's;
- a case with a cause tag that agrees is a FINDING again.

The chain went beyond J 8's words, which name the file's hash and
counts alone. The stop report named it.

Ruling K 3 gave the word for the logged run with dry run 2's driver,
"a byte copy under the logged run's name". The file run,
m12p3-p3-run.sh, is a byte copy of m12p3-p3-run-dry2.sh, recorded here.
Both have sha256 a434234b..., the sha256 that dry2-run.log and run.log
print at line 13. The invocation line of all three logs (line 11) names
m12p3-p3-run.sh, a name the driver prints itself, as P2's did.

## Files

| File | sha256 |
|---|---|
| run.log, the logged run at 17b35c5 | f50a6c3e3944ef26d2751369207dbe6bbb8eb89907ccbcc110aa3ca077be31c4 |
| dry2-run.log, dry run 2 at 17b35c5 | 7682a08877c765788e45f5d56cf094c79d212065b54efd7fd43cdedeef6a0c4f |
| dry1-run.log, dry run 1 at 38cb7ce | 02b92c287824313a36e166646a918365c85c16f481f545123180f6bec64fbbe4 |
| m12p3-p3-run-dry2.sh, the driver of dry run 2 and the logged run | a434234be73a78fd677aac3d5c226f8eecdc9d983abefa732b5fb9b914ee18a8 |
| m12p3-p3-run-dry1.sh, the driver of dry run 1 | 7c3c2458183e34e889a3ddff5f58bd120c6e58133e57f4a7eb2be1ef12bfea35 |
| design-note.md, the P3 design note planning read for ruling I | 84bc517f9f9e3d3214603052dce0d6204b2cb850a5f837995cc63690e13b0486 |
| gate.log, the gate before bf48dee | ef497ab9ae0379e4f27759d7b6579c18ac2b8b9748d17771d902d96440fae2c7 |
| gate-fail.log, the first gate before 38cb7ce, which failed (one path substituted) | 385f2b60c386239671ca7f330259174391038dd21cc71b104cf1f9ae14e17b44 |
| independent-check-1.md, the independent check | (in the commit) |

Every passing gate printed the same bytes, so gate.log stands for each
of them; the three logs are outside the record, each with the sha256
below. These are the gate before bf48dee, the second gate before
38cb7ce and the gate before 17b35c5. Each printed PASS for its nine
steps and "exit 0", with sha256 ef497ab9..., the sha256
records/logs/m12p3-p2/README.md gives P2's gate.log.

gate-fail.log is the gate's output with one substitution: line 6 held
the repository's absolute path, written here as `<home>/emend` (the
independent check found it). Its sha256 as the gate wrote it is
9ec01721...; the table gives the record's copy.

gate-fail.log is a finding of P3, fixed before 38cb7ce. The doc step
failed (its line 5): `expand` had become `#[cfg(test)]`, so a doc link
to it was unresolved. The doc comment was written without the link and
the gate run again.

One case was changed before 38cb7ce, after a run of the generated
workbook against itself showed emend-calc's values. rate-14 was meant
for A5-not-settled, but RATE(3,-100,1000) has a root. It is now
RATE(3,100,100), the case with no root of P1's test
`crates/emend-calc/src/eval/financial/tests.rs`. That run of the
workbook against itself was not logged.

Two departures from the design note, read by ruling J: the file has
134 cases where the note planned 131 (NPV 11, IRR 17, RATE 17 where it
planned 10, 16, 16), for the tags and the twins; and E5-irr-text is
planted as `IRR("x")` alone, not also as `IRR(TRUE)`.

## The dry runs

| Run | At | Driver | Started, ended | As expected, not, FINDING, exit |
|---|---|---|---|---|
| dry run 1 | 38cb7ce | dry1 | 2026-12-18T23:47:09Z, 2026-12-19T00:02:41Z (dry1-run.log 2, 2697) | 142, 0, 15, 0 (2694-2696, 2700) |
| dry run 2 | 17b35c5 | dry2 | 00:20:28Z, 00:34:50Z (dry2-run.log 2, 2831) | 151, 0, 0, 0 (2828-2830, 2834) |

Dry run 1's 15 FINDING lines (dry1-run.log 2304-2318) were the
untagged differences that ruling I 5 expected. Ruling J read them:

- 14 got a cause tag (J 3, J 4);
- one, dcount-2, was a planting error, fixed (J 4).

Its totals (line 2257) were agree 78, differ 47 (32 tagged) and refused
9 (all tagged). Ruling K read dry run 2 and gave the word.

## The logged run

It ran from 2026-12-19T00:35:49Z to 00:50:10Z (run.log 2 and 2831) and
exited 0 (line 2834). Summary (lines 2828-2830): 151 checks and
controls as expected, 0 not, 0 FINDING lines. No line holds a home
path (line 2835).

- The gate exits 0 with PASS on its nine steps (lines 925-926).
  emend-calc depends on emend alone (line 931).
- Tests:
  - on the host: emend-calc 343, calc-survey 133, ref-survey 31 (lines
    1286, 1430, 1472);
  - on i686-unknown-linux-musl, the same (lines 1847, 1991, 2033);
  - eval::database 20 on each target (lines 1478, 2039).
- The core's budget: 989560 - 533216 = 456344, unchanged (lines
  2125-2126).
- The counts over the 39:
  - written by Excel: 1640 1633 3 2 2 0;
  - all: 263528 263043 175 277 3 30;
  - both as read, agree, differ, kept, refused and stale (lines
    2167-2168), and both equal the record's (lines 2174-2175).
  - --whole's output has 2036 lines, sha256 02ff07cf... (line 2147).
    It is P2's logged output byte for byte (line 2181).
- The earlier case files' workbooks, written again (ruling I 3 b):
  - 0069's is 73b15d3b..., the sha256 specs/0069 P4's logged run
    printed (line 2188).
  - P4's log holds no sha256 of 0068's (line 2193). 0068's is
    6da751d4..., the sha256 specs/0068 P3's logged run printed
    (line 2194).
- The cases:
  - LibreOffice exits 0 (line 2208);
  - 136 cases are read, equal to the 136 written (line 2319);
  - none is still stale (line 2320);
  - both controls came back 6 (line 2321);
  - the planted copy of npv-9 has exactly one difference more (line
    2351).

### The table by function (run.log 2353-2366)

| Function | Read | Agree | Differ | Refused |
|---|---|---|---|---|
| DAVERAGE | 8 | 6 | 2 | 0 |
| DCOUNT | 14 | 4 | 8 | 2 |
| DMAX | 7 | 6 | 1 | 0 |
| DMIN | 7 | 5 | 2 | 0 |
| DSUM | 12 | 11 | 1 | 0 |
| FV | 8 | 6 | 2 | 0 |
| IPMT | 8 | 5 | 3 | 0 |
| IRR | 17 | 6 | 8 | 3 |
| NPER | 9 | 8 | 1 | 0 |
| NPV | 11 | 6 | 5 | 0 |
| PPMT | 8 | 7 | 1 | 0 |
| PV | 8 | 4 | 4 | 0 |
| RATE | 17 | 5 | 8 | 4 |

The totals (line 2391):

- agree 79 (27 tagged, 52 untagged);
- differ 46 (all tagged);
- refused 9 (all tagged).

These are ruling J 8's figures (line 2394). No case with a cause tag
agrees (line 2395).

### The 46 differences and 9 refusals by tag (run.log 2397-2451)

Each line gives emend-calc's value, then LibreOffice's.

- LO-precision (8 differ): pv-1, pv-4, fv-1, npv-1, npv-2, ipmt-2,
  irr-1, rate-1. Each value parts from the other between the 12th digit
  and the 15th. Ruling J 3 worked each at 50 digits; emend-calc's is
  the nearer.
- LO-error-order (1): pv-6, #DIV/0! / #N/A.
- LO-error-kind (2): ipmt-3, ppmt-4, #NUM! / #VALUE!.
- LO-boolean-cell (2):
  - npv-3: 256.19834710743805 / 241.998497370398;
  - dmin-3: 1.5 / 1.0.
- LO-direct-argument (1): npv-8, 166.19834710743802 / #VALUE!.
- A2-rate-below-1 (3): pv-7, fv-6 and ipmt-8. emend-calc gives #NUM!;
  LibreOffice gives -100.0, 100.0 and 8000.0.
- A2-nper-div0 (1): nper-4, #DIV/0! / #NUM!.
- A3-npv-rate-1 (1): npv-6, #DIV/0! / #NUM!.
- A5-not-settled (2 refused): irr-15 and rate-14. emend-calc gives
  iteration_not_settled; LibreOffice gives #N/A.
- A6-guess-below-1 (1): irr-16, #NUM! / 0.130662386291807.
- A6-guess-empty (1): rate-15, 0.007701472488202043 /
  0.00770147248820161.
- A6-rate-nper (1): rate-16, #NUM! / #VALUE!.
- A7-other-root (5):
  - irr-3: 0.1000000000000013 / 0.0999999999999915;
  - irr-5: 0.19999999999999934 / 0.20000000000005;
  - irr-6: 0.20000000000000007 / 0.200000000000058;
  - rate-5: 0.1000000000000067 / 0.0999999999999877;
  - rate-7: 0.20000000000000018 / 0.199999999999977.
- B3-half-way (1): rate-3, 0.007701472488202039 / 0.00770147248821011.
- C3-false-root (1 refused): rate-17. emend-calc gives
  iteration_not_settled; LibreOffice gives #N/A.
- D3-long-flow (4 differ, 4 refused):
  - irr-9: 0.008770092393828947 / 0.00877009239382884;
  - irr-12: 0.0031141819460006595 / 0.00311418194600055;
  - rate-9: 0.00877009239382895 / 0.00877009239385061;
  - rate-12: 0.0031141819460006586 / 0.00311418194602639;
  - irr-8 and irr-11 are refused, iteration_not_settled; LibreOffice
    gives #N/A;
  - rate-8 and rate-11 are refused, iteration_not_settled; LibreOffice
    gives 0.00877009239387739 and 0.00311418194602199.
- E5-irr-text (1): irr-17, #NUM! / #VALUE!.
- F3-computed (1 differ, 2 refused):
  - dcount-7: 3.0 / #VALUE!;
  - dcount-5 and dcount-6 are refused, computed_criterion; LibreOffice
    gives #VALUE!.
- F4-bare-prefix (1): daverage-5, 15.0 / #DIV/0!.
- F5-header-alone (1): daverage-8, #VALUE! / 35.0.
- F6-dcount-error (1): dcount-3, 2.0 / #DIV/0!.
- F7-header-kinds (1): dmax-4, 20.0 / #VALUE!.
- F7-logical-field (1): dsum-9, #VALUE! / 0.0.
- F7-past-extent (1): dcount-10, 996.0 / 3.0.
- G5-headers (1): dmin-5, 50.0 / #VALUE!.
- G5-whole-column (1): dcount-9, 1048572.0 / 3.0.
- H2-row-order (4):
  - dcount-11, dcount-12 and dcount-13: 6.0 / #VALUE!;
  - dcount-14: 6.0 / 0.0.

In all: 14 differences under the five cause tags, and 32 differences
and the 9 refusals under the choice tags, 46 and 9.

### The ten twins (run.log 2455-2476)

Each ROUND(...,12) twin agrees:

- irr-2, irr-4, irr-7, irr-10 and irr-13;
- rate-2, rate-4, rate-6, rate-10 and rate-13.

Each direct case it rounds differs in its last digits:

- irr-1, irr-3, irr-6, irr-9 and irr-12;
- rate-1, rate-3, rate-5, rate-9 and rate-12.

So the run listed each direct case for a cause tag (ruling I 4).
- irr-1 and rate-1 carry LO-precision (J 4).
- The other eight keep their choice tags, A7-other-root, D3-long-flow
  and B3-half-way. Ruling J 5 lists them as differences of the last
  digits.

No twin differs, so no line is a FINDING. The run found the ten (line
2476).

### The size, at 17b35c5 (run.log 2824-2825)

The figures are for i686-unknown-linux-musl, profile size, in section
bytes.

- emend-calc without `recalculate`: eval consumer 723684 - lexer
  consumer 393748 = 329936. specs/0069 P4 had 312200, so the change is
  +17736.
- With `recalculate`: recalc consumer 1342076 - edit consumer 863648 =
  478428. specs/0069 P4 had 460964, so the change is +17464.

## The limit with no case

A defined name in an array place of a database function names its
sheet (`specs/0070` ruling G 4 (b), the design note's line 167). The
cases tool writes no defined name, so no case covers it. It stays
with its unit test, `the_array_places` in
crates/emend-calc/src/eval/database/tests.rs at 17b35c5 (its last
assertion, `Base,1,Crit` over names of sheet H). Ruling I 2 names it
here as a limit.

## Carried to part 4

- Ruling J 6. At the roots 0.1 and 0.2 of the two-root flows,
  emend-calc's value is off in the 15th or 14th digit: irr-3
  0.1000000000000013, rate-5 0.1000000000000067. Excel's values there
  decide whether the last steps of the method change.
- Ruling J 7. The tagged differences of the database cases stand as
  named choices for part 4. Of note:
  - DCOUNT with no field over whole columns (dcount-9, 1048572 beside
    LibreOffice's 3);
  - DCOUNT past the rows in use (dcount-10, 996 beside 3);
  - the criteria header that is no field, 6 or refused beside
    #VALUE!: dcount-11, dcount-12 and dcount-13 (6), dcount-5 and
    dcount-6 (refused).
