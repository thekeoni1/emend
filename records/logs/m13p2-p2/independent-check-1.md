# Independent check 1: specs/0073 P2, the size record

Checked against the frozen inputs (35 of 35 lines of `inputs.sha256` OK) and the
repository at 531c777, read-only. "Record" is `size-m13p2-2026-12-26-531c777.md`;
"driver" is `m13p2-p2-run.sh`; "M8" is `records/size-m8p2-2026-11-10-8065795.md`.

In short: every table figure of the record is right. There are 12 disagreements:
2 wrong (both small), 7 loose, 3 cosmetic. None touches the budget or a probe's figure.

## 1. Does the work do what the spec says, and nothing else?

Yes for the three commits. For the record's form, not wholly (disagreement 1).

- `commits.patch` equals `git show` of 531c777, 0aba9f5 and d3bdff9. The sha256 of
  each committed document equals the one in its commit message.
- 0aba9f5 changes `ROADMAP.md` and the spec. 531c777 changes the spec alone.
- d3bdff9 changes the printed sentence (0072 ruling D 1), the title (accepted by 0073
  ruling D 1) and adds one test case. I exported it: 49 `ok`, 0 `FAIL`, exit 0. With
  the script of d3bdff9's parent the new case alone fails, exit 1. The logs do not
  show that second fact; it is my run.
- Ruling C 2: `corpus_or_stop` (driver 123-130) prints a FINDING and exits 3, before
  any build and at the end.
- Ruling C 3, C 4, D 2, D 3: done; see question 2 for the log lines.
- The start's code is that of 0.4.0: `git diff --stat c819ec8 3f9997c -- crates tools
  Cargo.toml Cargo.lock` prints nothing.

Checks that can pass when the thing they name is false:

- "what moved in <probe> sums to its move" cannot fail (disagreement 2).
- "links no function a trim changed" searches too few names (disagreement 3).
- "with no warning" (driver 225) is `! grep` and also passes if the build logs are
  missing. The check of nine builds before it covers that. Not counted.
- The section comparison by content is printed for the core and zip-xml probes only,
  but the script exits 1 on a difference and the driver checks the exit status of all
  six attributions (lines 819, 820, 952, 953, 977, 978). No gap.

The form, against M8:

| M8's section or item | In the record |
| --- | --- |
| The probes | yes, with a features column added |
| Probes against the earlier record, with a verdict | yes, against the start |
| The core movement, the budget | yes |
| Cause of each probe that moved | yes, by commit |
| Feature costs, pair costs | yes, section bytes only |
| History | in part, section "Since Milestone 8's record" |
| Reading these figures | yes, shorter |
| The bands | missing, not said |
| Judged costs, attribution by file | missing, not said |
| File and .text deltas beside each figure | missing, not said |
| The release binaries | missing, not said |
| `zip` and `quick-xml` versions and features; cargo version | missing, not said |
| Feature sets read off `cargo tree -e features` | missing, not said |

The bands were set by M8's own spec, and 0073 sets none, so that absence is reasonable.
It is still not stated.

## 2. Do the logs contain every line the spec requires?

Yes. `run.log` holds 131 lines ending ": as-expected", none ending ": no", 0 FINDING
lines, exit status 0. The driver embedded in it equals `m13p2-p2-run.sh` byte for byte.

| Ruling | Evidence in run.log |
| --- | --- |
| C 1 the whole ladder | 511, 531; rows of 33 builds at five trees; 761 |
| C 1, 0072 D 1 the attribution, sentence corrected | 817, 1001-1449, 1453 |
| C 2 corpus before and after, stop | 449, 1912; controls 1895-1897 |
| C 3 first file, both binaries, both targets | 568, 574, 580, 586, 588 |
| C 4 documents unchanged | 498 |
| C 4 the two probes that grew | 976, 999, 1455, 1456 |
| D 1 title | 1001 |
| D 2 one path for both trees | 536, 537, 549, 550 |
| D 2 three costs listed | 1847 |
| D 2 doc commit in the lists | 489-491 |
| D 3 the limit and the trial's figures | in the record, 1460-1845 |
| D 4 at the ruling's doc commit | 5, 451 |
| Acceptance: the gate, both targets | nine PASS, 1851-1888; 1893 |
| Nothing pushed | 494 |

The two drivers differ in: the header comment; the doc commit in `SUBJECTS` and
`FILES`; the consumers' lane, now one lane and one path; the trial file, hashed, copied
and scanned; a check of the three listed costs; a check that the consumers were built
from the tree; and a stricter control on `record.py`. The first four are what D 2 and
D 3 allow or need. The rest are additions (disagreement 4).

The two `record.py` versions differ in the limit, its classification, its section with
the trial table, the starred rows and the text on rulings. All of that is D 2 or D 3.

The six more lines (125 to 131) are accounted for: 3 for the commit, 2 for "built from
this tree", 1 for the three costs, 1 for the scan of the trial file, less 1 for two
lanes made one.

## 3. Does every number and quoted string follow from a primary?

Every table figure does. Recomputed by my own script from `run-files`:

- The probes table (33 rows), against `rows`; 29 descriptions equal M8's.
- Against the start (33), against `rows` and `verdicts`; 27 shrank, 4 kept, 2 grew.
- By commit (29 rows); since M8 (29 rows, against M8's own table).
- The 20 costs and the 3 pairs. 3 lower, 14 higher, 2 equal, 1 within the limit.
- The documents' 20 figures are in `docs/measurements.md`; 18 are in `README.md`
  (disagreement 10).
- 456360 - 420120 = 36240; 458752 - 420120 = 38632; 442752 - 420120 = 22632.
- The three "what moved" lists come out of `units-diff.py` byte for byte. The owner
  totals equal `attribution.md`'s, and at the start part 1's record's. The core probe's
  "in no piece" rows, 11109 and 11127, equal the two attributions' rows.
- `record.py` run again on the frozen files gives the record byte for byte. The record
  equals `run.log` 1460-1845, and `attribution.md` equals 1001-1449.
- `units.txt` equals the end's list; the start's list equals
  `records/logs/m13p1-p1/units.txt`.
- All file differences between start and end are whole multiples of 4096.
- The logs' README: its 14 hashes are right, and all 20 line numbers it cites hold what
  it says. Its times, 131, 18 commits and "up to 32 bytes" are right. `rows` and the
  attributions' tables are equal in both runs.
- The stop report: 125, the times, 17 commits, the costs, 212485, 108611, 41694 and
  14014 are right against `dry1-run.log`; 233054, 123325, 41835 and 14573 against part
  1's record.
- The trial file: the "dry run" rows follow from `dry1-run.log`, the documents' row from
  `docs/measurements.md`. The four other rows have no primary (disagreement 8).

"Neither links a function a trim changed" is true: the four lists of the two probes hold
no piece named `emend::package` or `emend::styles`, and their sources use neither. The
inlining cause is marked in the record as an untested inference.

## Disagreements

1. **Loose, the most important for a reader.** The record says it takes M8's form
   (lines 7-8) but leaves out the items marked "missing" in the table above and does
   not say so. The dependency versions and the .text deltas are the ones a later record
   would compare with.
2. **Loose.** The check "what moved in <probe> sums to its move" (`run.log` 951, 976,
   999) cannot fail. `units-diff.py` line 28 sets the row "in no piece" to whatever is
   left, so line 33's assertion always holds. Given a false end total of 999999 the
   script printed that row as 368900 and exited 0. The record's figures are right all
   the same.
3. **Loose.** The record ("the run searches both lists of pieces for them") and the
   README (line 47) say more than the check does. The driver (307) searches five name
   patterns. `Parts::write_to`, which 1a and 2b changed, is not among them. The control
   (309) accepts any one of three names, so it never shows that `shift_worksheet` or
   `derived_xf` can be found; the first is in no list in these inputs. The conclusion
   is true, as shown above.
4. **Loose.** The README (line 37) speaks of "the two changes ruling D accepts". The
   driver also gained two checks and a stricter control. They only add strictness, but
   neither the README nor the record names them.
5. **Wrong, small.** The record: both trees are built at one path, "so what moved
   between them is the trims'". The move itself depends on the path. `emend-calc` with
   `recalculate` moved -18112 in this run (481428 to 463316) and -18144 at the trial's
   one path (481428 to 463284). Up to 32 bytes of that move are not shown to be the
   trims'. The README (60-62) gives both figures; the record does not.
6. **Loose.** The record: "A difference of that size between two records is not a change
   of the code." It may be one. Ruling D 3 says only that such a difference should not
   be taken for one.
7. **Loose.** "Up to 48" is the largest spread seen, for one cost (`cache` at the start,
   11404 to 11452) over a few directories. It is not a shown bound. The record states it
   as one, as ruling D 3 does.
8. **Loose.** No primary in the inputs for: the trial's rows "first trial", "one place"
   and "one place 2"; the trial file's last line; the record's statement that the first
   trial was made before the dry run; the README's "tried outside the tree first" and
   "maps hold home paths"; the stop report's rehearsal and "no one but me has read".
9. **Wrong, admitted.** `consumers-trial.txt` line 1 puts all its figures "after the dry
   run, outside it". Its "dry run" rows are the dry run's own, and the record says the
   first trial came before it. The record corrects the line; the file and the README's
   entry for it do not.
10. **Cosmetic.** The record says the documents' column is from `README.md` and
    `docs/measurements.md`. `README.md` does not give the two `emend-calc` figures.
11. **Cosmetic.** The record says every figure is this run's own except where a table
    names an earlier record. The documents' costs and the trial's table are not this
    run's and are not from an earlier record. Both are labelled where they stand.
12. **Cosmetic.** The record says the starred rows come from nine consumers; they use
    eight. The ninth, `cache` on with its calls not linked, moved from 10724 to 8976 over
    the core's consumer (`run.log` 541, 542, 554, 555), and the record does not give it.
    Also "1 are within the limit", and `run.log` line 1 names ruling C alone.

## Not checked

- I built no probe or consumer: the sizes are taken from `rows` and the consumers' files.
- The corpus and its manifests, by instruction. For them I have only the log's lines.
- The gate and the privacy scan were not run again; I read their PASS lines.
- The state of origin; I made no network call.
- That there was only one logged run and one dry run, and that the trial was made as
  described. The inputs cannot show it, and I did not look outside them.
- `verdicts` from the binaries, which are not in the inputs. I read `elfdiff.py` as code.
- The attributions of the two edit probes, whose Markdown is not in the inputs, beyond
  their lists of pieces. So their "in no piece" rows (10910, 10905, 10921, 10919) are
  remainders I could not compare with anything.
- Of `attribution.md`, only the owners' table, the budget and the parts the record uses.
- The four trims' proofs, which belong to P1. I read the source diffs for what changed.
