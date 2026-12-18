# specs/0070 P1 logs: the eight financial functions

These logs cover `specs/0070-calc-functions-fifth-set.md`, "Financial
(P1)", under planning's rulings A, B and C (in the spec at 5964442,
787af7a and 0313512) and ruling D. Ruling D reached this session as a
file outside the tree, sha256 be83d802...; it goes into the spec after
this record, and it was handed to the independent check as that file.

- `<phase>` is `<home>/.cache/emend-build/m12p3-p1`.
- `<build>` is `<home>/.cache/emend-build`.
- `<corpus>` is `<home>/emend-testing/corpus`.

## The commits

Oldest first; the first one's parent is e17b4d4, main as pushed at
`specs/0069`'s close-out. The run log checks the chain back to e17b4d4
(run.log 600-607) and origin's main (line 610).

- 4aafe8d: planning's documents: the doc commit of ruling N,
  `specs/0070` and ROADMAP (run.log 606, 614).
- 80a6af9: the carry of `specs/0069` ruling M 1, a doc rewrap of
  tools/calc-survey/src/cases.rs, comment lines alone.
- 5964442: planning's ruling A.
- 8a23e23: PV, FV, NPV, IRR, RATE, NPER, IPMT and PPMT, and the class
  iteration_not_settled.
- 787af7a: planning's ruling B.
- 2e580f1: ruling B 3, a step to -1 or below goes half way to -1.
- 0313512: planning's ruling C.
- 3dad53b: ruling C 3, a settled run gives a rate only at a root.

Ruling D item 5 gave the word for the logged run: 3dad53b, the driver
of dry run 3 as it was (sha256 493d240f...), and a new run directory.
The log prints the driver's sha256 (run.log 13). Its invocation line
(run.log 11) names the driver m12p3-p1-run.sh, a name the driver
prints itself; the file run was m12p3-p1-run-dry3.sh, whose sha256 line
13 gives.

## Files

| File | sha256 |
|---|---|
| run.log, the logged run at 3dad53b | a6ce63796ca4a5bb49fc1ccad0fc26d57d661fde591d424c1b7daa11215971a9 |
| dry1-run.log, dry run 1 at 8a23e23 | 211823bd9e1c31c698701ce72197c9e37d1919c4db559a89c0e78d142e9138fd |
| dry2-run.log, dry run 2 at 2e580f1 | f7cb9df8c4207e9e7c296575349b3cc6b24bacad12676a0b10075934d86bbfd1 |
| dry3-run.log, dry run 3 at 3dad53b | 8c6138bf5b05e36994e49fd730062e6840998a481808290bbe7325106e6e86c4 |
| m12p3-p1-run-dry1.sh, the driver of dry run 1 | 5f4fb27baebd3d27860699ecf79d69a8192c0fefdf962417f145d5d8a263e8a0 |
| m12p3-p1-run-dry2.sh, the driver of dry run 2 | ec3f887679c93434c42b3936cd38febae688aa201e7ab5ff85d2a5945a519857 |
| m12p3-p1-run-dry3.sh, the driver of dry run 3 and the logged run | 493d240f4539db9c1407ac500e35ae119c93ed8e811b2c88749942649c4edae7 |
| design-note.md, the P1 design note planning read for ruling A | dac064eb47b31c5d56643f8644147cae42f752aff4ab7385fa996f70b4a21696 |
| gate.log, the gate before each of the three code commits | ef497ab9ae0379e4f27759d7b6579c18ac2b8b9748d17771d902d96440fae2c7 |
| bits-before.txt, results before ruling C 3 | 2fa83d1eb21d3d1324e69df918bf16ffaf141154734dc8a3bca97b9595a75265 |
| bits-after.txt, results after ruling C 3 | 6a22980db9d9f3862bcf8ef1c31d12b95f7f94465282f4f3b91d043f78aea879 |
| independent-check-1.md, the independent check | (in the commit) |

The driver's header (its lines 2-4) says it was made from `specs/0069`
P3's (records/logs/m12p2-p3/m12p2-p3-run.sh), as ruling A 9 asks.

The gate ran three times, before 8a23e23, 2e580f1 and 3dad53b; its three
logs had the same sha256, ef497ab9..., so gate.log, the one before
3dad53b, stands for all three; the other two are not recorded. Each
prints PASS for its nine steps and "exit 0".

## The dry runs

| Run | At | Driver | Started, ended | As expected, not, FINDING, exit |
|---|---|---|---|---|
| dry run 1 | 8a23e23 | dry1 | 18:24:03Z, 18:37:05Z (dry1-run.log 2, 1923) | 110, 0, 0, 0 (1920-1922, 1926) |
| dry run 2 | 2e580f1 | dry2 | 18:50:21Z, 19:03:29Z (dry2-run.log 2, 1943) | 115, 0, 0, 0 (1940-1942, 1946) |
| dry run 3 | 3dad53b | dry3 | 19:16:36Z, 19:29:51Z (dry3-run.log 2, 1962) | 120, 0, 0, 0 (1959-1961, 1965) |

All on 2026-12-18. Ruling B followed dry run 1 and ordered the half-way
step; ruling C followed dry run 2 and ordered the check at the rate
reached; ruling D read dry run 3 and gave the word. Each driver changes
from the one before only for the new commits, the test count, the
comments that describe them and, in dry2, one note line that read "the
6's" for "the 8's" (dry1-run.log 1907).

## The logged run

It ran from 2026-12-18T19:31:21Z to 19:45:26Z (run.log 2 and 1962) and
exited 0 (line 1965). Summary: 120 checks and controls as expected, 0
not, 0 FINDING lines, "run log checks all as expected: yes" (lines
1959-1963). No line holds a home path (line 1966).

- The commits (lines 597-653):
  - the code commit is HEAD and the tree is clean (597, 599);
  - the chain (600-607) and origin's main (610);
  - the messages from 4aafe8d to 3dad53b (611);
  - each doc commit's files and planning's sha256 (614-617, 626-627,
    629-630, 632-633);
  - the carry's one file, comment lines alone, the same comment words
    in the same order before and after (618, 620, 624);
  - the three code commits' files: nine, two and two (628, 631, 634);
  - the core, the manifests and the lock file untouched since e17b4d4,
    and of the tools tools/calc-survey/src/cases.rs alone changed, by
    the carry (637); no tool file after the carry (639);
  - PMT's tests unchanged (641);
  - one mention of unsafe (644);
  - ASCII with no U+2014 (645);
  - 136 functions and 20 classes, each declared once (650);
  - lib.rs's "52" kept (653).
- The gate exits 0 with PASS on its nine steps (lines 665-666), and
  emend-calc depends on emend alone (line 671).
- Tests:
  - on the host: emend-calc 322, calc-survey 130, ref-survey 31 (lines
    1005, 1146, 1188);
  - on i686-unknown-linux-musl, the same (lines 1540, 1681, 1723);
  - emend-calc's tests by module on each target: eval::financial 15
    (lines 1194, 1729) and eval::numeric 9, PMT's module, unchanged
    (lines 1200, 1735).
- The core's budget: 989560 - 533216 = 456344, unchanged (lines
  1813-1814).
- The counts over the 39:
  - --whole read 39 workbooks (line 1854);
  - written by Excel 1640 1633 3 2 2 0, and all 263528 263043 175 277 3
    30, as read, agree, differ, kept, refused and stale (lines
    1855-1856); both rows equal the record's (lines 1860, 1862);
  - against `specs/0069` P3's logged output (sha256 91a758d6..., line
    1866), the fresh output gains 64 total and function lines for the
    8: 8 x 7 total lines and 8 function lines (line 1868), each 0 or
    unproven (line 1936), and no workbook line (line 1935);
  - the new class's 6 lines, each a total of 0 (line 1944);
  - no workbook calls one of the eight (line 1945);
  - with the 8's lines and the new class's taken out, no line changed
    (lines 1946-1948), and the rest is the base byte for byte (line
    1950).

The function count is fixed twice: by line 650, which reads the
declaration of FUNCTIONS at 136, and by emend-calc's test
`the_functions_are_found_in_any_case_with_their_limits`
(`FUNCTIONS.len()`), which passed on both targets (run.log 781 and
1310).

Apart from the start and end times, the free space, test timings, and
the order of the test and Compiling lines that cargo prints in
parallel, the logged log's lines match dry run 3's.

## The overflow table (ruling A 8)

The test `overflow_in_each_number_argument_is_num_or_a_finite_value`
(run.log 804 and 1366) reads the const OVERFLOW, 76 rows at lines
405-480 of crates/emend-calc/src/eval/financial/tests.rs at 3dad53b.
Each number argument of the eight is given 1E308 and -1E308. The base
calls are PV, FV (0.1,3,-100,50,1), NPER(0.1,-100,500,50,1), IPMT and
PPMT (0.1,2,3,1000,50,1), RATE(3,-100,250,0,0,0.1) and NPV(0.1,100,200);
IRR's guess is given with C1:C3 (-100, 60, 60), and its values are
H1:H2 (-1E308, 1E308). NS is "refused iteration_not_settled"; ~0 is a
value within 1e-12 of 0. The lines are those at 3dad53b; the stop
report sent to planning at 8a23e23 gave them as they were there, before
the tests added since moved them.

| Function | Argument | 1E308 (line) | -1E308 (line) |
|---|---|---|---|
| PV | rate | #NUM! (405) | #NUM! (406) |
| PV | nper | 1100 (407) | #NUM! (408) |
| PV | pmt | #NUM! (409) | #NUM! (410) |
| PV | fv | -7.51314800901578E+307 (411) | 7.51314800901578E+307 (412) |
| PV | type | 235.987978963186 (413) | 235.987978963186 (414) |
| FV | rate | #NUM! (415) | #NUM! (416) |
| FV | nper | #NUM! (417) | -1100 (418) |
| FV | pmt | #NUM! (419) | #NUM! (420) |
| FV | pv | -1.331E+308 (421) | 1.331E+308 (422) |
| FV | type | 297.55 (423) | 297.55 (424) |
| NPER | rate | #NUM! (425) | #NUM! (426) |
| NPER | pmt | #NUM! (427) | #NUM! (428) |
| NPER | pv | #NUM! (429) | -7366.98527756788 (430) |
| NPER | fv | 7373.81128049303 (431) | #NUM! (432) |
| NPER | type | 6.82600292515268 (433) | 6.82600292515268 (434) |
| IPMT | rate | #NUM! (435) | #NUM! (436) |
| IPMT | per | #NUM! (437) | #NUM! (438) |
| IPMT | nper | -90.9090909090909 (439) | #NUM! (440) |
| IPMT | pv | -6.34441087613293E+306 (441) | 6.34441087613293E+306 (442) |
| IPMT | fv | 2.74649821477616E+306 (443) | -2.74649821477616E+306 (444) |
| IPMT | type | -62.0708596539412 (445) | -62.0708596539412 (446) |
| PPMT | rate | #NUM! (447) | #NUM! (448) |
| PPMT | per | #NUM! (449) | #NUM! (450) |
| PPMT | nper | ~0 (451) | #NUM! (452) |
| PPMT | pv | -3.02114803625378E+307 (453) | 3.02114803625378E+307 (454) |
| PPMT | fv | -3.02114803625378E+307 (455) | 3.02114803625378E+307 (456) |
| PPMT | type | -317.220543806647 (457) | -317.220543806647 (458) |
| RATE | nper | 0.4 (459) | #NUM! (460) |
| RATE | pmt | NS (461) | NS (462) |
| RATE | pv | NS (463) | NS (464) |
| RATE | fv | NS (465) | NS (466) |
| RATE | type | 0.21525043702153 (467) | 0.21525043702153 (468) |
| RATE | guess | NS (469) | #NUM! (470) |
| NPV | rate | 9.99999999999987E-307 (471) | -1E-306 (472) |
| NPV | value1 | 9.09090909090909E+307 (473) | -9.09090909090909E+307 (474) |
| NPV | value2 | 8.26446280991736E+307 (475) | -8.26446280991736E+307 (476) |
| IRR | guess | NS (477) | #NUM! (478) |
| IRR | values (H1:H2 holds both) | ~0 (479) | ~0 (479) |

38 arguments, each with both values. IRR's values are one area, H1:H2,
that holds both -1E308 and 1E308, so its row gives the one line 479
under both; line 480 gives the same area with a guess of 0.2. The rows
did not change at 2e580f1 or 3dad53b: the test passed unchanged in each
dry run and the logged run.

## Ruling C 4: the values before and after

bits-before.txt and bits-after.txt hold the result of 57 formulas, one
a line: `BITS`, the formula, then the f64's bits and its value, or the
result that is not a number. The first 48 are the formulas `IRR(...)`
and `RATE(...)` the tests file named at 2e580f1, the overflow rows
included, but for two: `IRR(C1:C3,"1/2/2020")` and
`RATE(3,-100,250,0,0,"1/2/2020")`, whose inner quotes the collecting
pattern did not take. Both are refused as a date text before any step,
so ruling C 3 cannot touch them. The 48 are 24 numbers, 12 errors and
12 refusals. The last 9 are guesses a hair above -1.

They were printed by a temporary test appended to the tests file, run
once with ruling C 3's change to financial.rs in the work tree (after)
and once without it (before). The change was set aside for the second
run with `git stash push` of financial.rs alone and brought back with
`git stash pop`; `git stash list` was empty after. The temporary test
was then taken out by copying back the tests file as it was before it
was added. Ruling D 4 notes that git stash is not used in this
repository; a later comparison of this kind copies the file aside
instead.

The 48 lines are the same in both files: no value moved. Of the last 9,
7 differ: before, each gave a rate between -0.99999985 and
-0.9999999987 where there is no root (bits-before.txt 49-52, 54, 55,
57); after, each is refused. RATE(48,-200,8000,0,0,-0.9999999) and
RATE(48,-200,8000,0,0,-0.999999999) are refused in both.

## Ruling D 3: a limit carried

-100 followed by 240 of 1, from the default guess, does not settle in
20 steps and is refused, though its root is near 0.0077. The refusal
keeps the cached value. Ruling D 3 accepts it for P1 as a stated limit
and carries it: P3's first commit states it in the module's doc, P3's
cases include IRR and RATE over 120 and 240 periods with the default
guess and a near one, tagged, and part 4's Excel values decide whether
the method widens. P1 changes no code for it.

## The independent check

independent-check-1.md holds the answer verbatim, but for the two
substitutions its header names (a character shown as an HTML entity,
and a temporary path the privacy scan refuses): PARTLY, YES, PARTLY.
After it, this README was changed only at the points its question 3
named:
- 4aafe8d is described as the run log describes it;
- the gate's two other logs are said to be not recorded;
- the line range of the stop report is taken out, as no primary here
  holds it;
- the overflow table's IRR values row gives line 479 under both values,
  with line 480 named in the text;
- the two date-text formulas left out of the 48 are named;
- the before values of the 7 are given as a range with their lines.

Its points go to planning, unchanged in this record:
- the doc comment of `Class::IterationNotSettled` in eval.rs still
  names a step to -1 or below as a cause of refusal (ruling B 3 made it
  a half-way step) and does not name ruling C 3's refusal;
- a test comment says both RATE cases from a guess a hair above -1
  settled near -0.99999987; RATE(48,-200,8000,0,0,-0.9999999) was
  refused before ruling C 3 too (bits-before.txt 53);
- one check label of the driver reads "for the 6" (run.log 1869);
- IRR's values in the overflow table hold both extremes in one area;
- a written value in IRR's array place that is text or a logical is
  skipped, and the call then gives #NUM!, where NPV gives #VALUE! for
  a written text; it may deserve a tagged case in P3;
- the README's own fixes above.

## Not done in P1

The five database functions are P2's; the reference run of the 13 and
their tagged cases are P3's; the Excel check is part 4's.
docs/calculation.md is left until part 4.
