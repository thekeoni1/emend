# M13 part 2 P2: the size record's run (specs/0073)

The logs behind `records/size-m13p2-2026-12-26-531c777.md`, under planning's
rulings C and D of `specs/0073-core-trims.md`. That record is the output of
`record.py` in the logged run, unchanged, with its last section added by hand
after the independent check.

## Commits (local; origin main a887013, 18 behind 531c777)

- 0aba9f5 ruling C and the roadmap; 531c777 ruling D.
- d3bdff9 the attribution script's sentence on rows below 0 and its title
  (`specs/0072` ruling D 1; `specs/0073` ruling D 1), one test case.

## Files

| file | what | sha256 |
|---|---|---|
| run.log | the logged run, at 531c777 | b6ca0eb4bd3c9a1c5987ebd91250d106ff6a7f2d76b6b3870f2b212477c4f0d4 |
| dry1-run.log | the dry run, at d3bdff9; its record draft has the fault ruling D names | 599d14b0d5bcd52b9b73cc2bfdedb25ef9a9ec07e8d2b311c4e9599996aeb673 |
| attribution.md | the attribution script's output at 531c777 | f76b0dff060eaebf140d88ae7bd3252d4e82df691fd29cf2323b20a8a587da36 |
| units.txt | every piece of the core probe at 531c777: section, bytes, unwind bytes, owner, name | c4442948ba635f710fdd5df68957a89a8bd3aece3858227f28215d19e592e080 |
| consumers-trial.txt | the consumers' costs by where they are built (ruling D 3); its first line is wrong for the rows "dry run" and "first trial" | ebab24d755297e9486f8c5ef5c0b104893ff4d84d7f233d6ae62168b254c8fbc |
| m13p2-p2-run.sh | the driver of the logged run | c421fd447bc24081b49b8b0055d6e355d21a8229eecad981459114930fb2a0ad |
| m13p2-p2-run-dry1.sh | the driver of the dry run | 2435919b70c95dc672f825c72263856897a16b39ec3452989db5beaeb12c3044 |
| record.py | writes the size record from the run's figures | 32191ebf40c83dab3aeb7440bda917acfdbee57437b0cac25d4f081c07fd567f |
| record-dry1.py | the same, as the dry run had it | e435a37d2d5df0823f458024d042a7f7e90159e9f16ce12cff00387051f2c2a9 |
| consumers.sh | builds the numfmt, cache and emend-calc consumers of a tree | 12e9d38937ba9212db3d9e875c5d15bac272afe6a456517348dd480a05d3cecd |
| elfdiff.py | how two probes differ | 722681e44bcca2a36435ce75a6305fe98b101434ea9e91787cd180734c670502 |
| units-diff.py | what moved between two lists of pieces | 549b5eaf2231bc82a016dab1a1c34a235ef702d8730cb42c1aa761983d0cac70 |
| probes.txt | the 33 builds: probe and features | 0527deb688e8cc3b4726450eb634e81266908302a752677e52da6bddc1a41dfc |
| stop-report.md | the stop report after the dry run | b7146a378c9f6a1e1ad58d127c2756267cd22aeb2e026293dc7d3a93166e3f69 |
| independent-check-1.md | the independent check | (in the commit message) |

## The logged run (run.log)

It ran from 23:43:47Z on 2026-12-26 to 00:05:28Z on 2026-12-27 in mode
`logged`: 131 checks and controls as expected, 0 not, 0 FINDING lines, exit
status 0. No dry run was made with the two changes ruling D accepts; the
changed parts were tried outside the tree first. The driver also gained two
checks (the consumers are built from the tree named; the record lists the
three costs) and a stricter control on `record.py`.

- The budget: 456360 at the start, 420120 at HEAD, 38632 under the ceiling
  (line 763). The 32 probes' section bytes, start and end, are Phase 1's (761).
- The corpus equals its manifests before (449) and after (1912). A difference
  stops the run with a FINDING line, shown on a made-up corpus (1896; ruling
  C 2). No command was given a corpus file to work on.
- The new-workbook sample's first file is one file from the start's binary
  and HEAD's, on both targets (588; ruling C 3).
- The two probes that grew link none of the five function names searched for
  (1455, 1456); that they link no other changed function is the independent
  check's reading.
- The start's pieces are those Milestone 13 part 1 recorded (1454).
- The record lists three costs as lower in the documents (1847; ruling D 2).
- The gate: nine PASS (1851, 1854, 1860, 1866, 1869, 1872, 1875, 1878, 1888).
  The range's privacy scan: 18 commits, 0 findings (1884).

The linker's maps hold home paths and are not here; `attribution.md` gives
their sha256.

## Between the runs

The dry run and the logged run agree on every probe's figures and on the core
probe's pieces. The consumers' sizes differ by up to 32 bytes in a cost: the
two runs built them in different directories. `emend-calc` with `recalculate`
at HEAD was 463284 in the dry run and in every row of the trial, and is 463316
in the logged run; that is within the limit the record states.

## The independent check

Its answer is here verbatim: every table figure right, no required log line
missing, twelve points. Points 1, 3, 5, 6, 7, 10 and 12 are answered in the
record's last section, 4 and 9 in this file, 8 in both in part. No check read
these additions. The rest stand:

- 2: the check "what moved in <probe> sums to its move" cannot fail, since
  `units-diff.py` computes one row as the remainder. For the core probe the
  checker compared that row with the attributions' own and found it equal.
- 8: the stop report's words on the rehearsal and on who had read the scripts
  have no log.
- 11: the record's "every figure is this run's own" does not cover the
  documents' costs and the trial's table; both are labelled where they stand.
