# The independent check of specs/0074 P3, verbatim

A fresh subagent was given the spec with rulings A to N, the code diff,
planning's two words as files, the three runs' logs, the drivers, the note,
the stop report and the draft of README.md. Its answer follows. README.md says
what was changed after it.

**1. PARTLY. The diff does what the spec, rulings K to N and the note say, and I found no wrong value. One accepted rule has an effect the note does not spell out, and one test comment is false.**

I read the whole non-test diff.
- **Table:** 155 to 172 names, with limits as in the note. Eight entries name the older `Function` value.
- **Removals:** `NEWER` and `not_yet_computed` are gone, leaving 23 classes. `NotYetComputed` is not in tag v0.4.0. `recalc.rs`, `recalc/book.rs` and `graph.rs` do not change.
- **Older callers:** `RANK`, `NETWORKDAYS` and `WORKDAY` keep their behaviour by reading. With Saturday and Sunday off, a week is again 5 working days.

Values I ran in a copy and agree with by hand:

| Call | Result |
|---|---|
| `FLOOR.MATH(-2.5,2)` | -4 |
| `CEILING.MATH(-6.3,0.7,1)` | -6.3 |
| `ISOWEEKNUM(DATE(2016,1,1))` | 53 |
| `WORKDAY.INTL(43836,-3,"0101010",43834)` | 43831 |
| `NETWORKDAYS.INTL(43842,43836,"1111110")` | -1 |
| `WORKDAY.INTL(-1,1,"1111111")` | `#VALUE!`, the weekend before the range, as the note orders |

Points:
- `DAYS("15-MAR",3)` is refused as `today_not_given`. This follows from "as `DATEVALUE`", but the note, the stop report and the README name only `date_text_not_read` for `DAYS`, and no test holds it.
- In `numeric/tests.rs` the comment "Past the doubles" stands over `COVARIANCE.P(1E300,1E300)`. That is one pair, whose differences are 0, so nothing overflows there.
- The comment on `add_working` says "less than two weeks"; the note says at most seven days. This is harmless.
- Readers: my grep of the crate and tools found no reader of a changed function that the stop report leaves out. `function_name` is listed at its definition (`graph.rs` 490); its call is at 664.

**2. PARTLY. The logs hold every line the spec and rulings require, but the tests do not hold every rule.**

The second run has 294 as expected, 0 not, 0 FINDING, exit 0. It shows both targets, the budget, the dependency, `unsafe`, the gate with step 9, 21 removals, the corpus checks before and after, and ruling N 2's directory and disk checks with controls.

My own changes, one at a time in a copy of d9a3a62 (429 tests pass unchanged). **No test failed** after each of these:
- the most arguments of `STDEV.S`, `STDEV.P`, `VAR.S`, `VAR.P` and `MODE.SNGL` raised from 254 to 255;
- `RANK.AVG`'s limits changed from 2 to 3 into 1 to 4;
- both `COVARIANCE`s' limits changed from 2 into 1 to 3;
- `FLOOR.MATH`'s most raised from 3 to 4;
- an overflow in `COVARIANCE` returned as a raw double, not an error;
- `DAYS`'s `today_not_given` changed to `date_text_not_read`;
- `WORKDAY.INTL`'s seven days off judged after a start out of range, against the note's order.

The code is right in each case; the tests do not hold it. The general test of stored names takes the most arguments from the table itself, so it cannot see a wrong limit.

A test did fail after each of these:
- `PERCENTILE.INC`'s most raised;
- `CEILING.MATH`'s fewest raised;
- `COVARIANCE.P`'s check of no pair removed;
- holidays filtered by Saturday and Sunday;
- `DAYS`'s range error given early.

Where the driver's checks are weaker than their words:
- "no count over the 39 changed" says little about the changed code. In that run's output file the corpus reads `RANK` 24 times, `NETWORKDAYS` 2, `SLOPE` 2, and `WORKDAY`, `WEEKNUM`, `CEILING`, `FLOOR` and `MROUND` 0 times. `add_working`, which was rewritten, is held by tests alone.
- "`NEWER` and `not_yet_computed` are gone" searches the crate, not the tools. Ruling M records planning's grep of both.
- The removals run on the host target alone, as the README says.
- "no memory disk" tests for the type `tmpfs` only.

**3. PARTLY. Every hash, count, time and log line reference I checked is right; one statement is false, and others are wider than their evidence.**

Checked and equal:
- the seven file hashes and the two word hashes;
- the start and end times and tallies of the three runs;
- the README's line references into `run.log` and `failed-run.log`, and the stop report's into the dry run's log and the source;
- 953336 - 533216 = 420120; 408 + 23 - 2 = 429; 25 commits; 18 files; 23 ahead at d9a3a62;
- 176 and 57 against LibreOffice, recounted from the saved files; 40903 and 40900.

Wrong:
- README, "The removals": the argument limits are among what "has an assertion in the tests". This is **false** for the most of the five 254s and of `FLOOR.MATH`, and for both limits of `RANK.AVG` and the two `COVARIANCE`s. The stop report makes the same claim ("Each has an assertion in the tests named above"), and ruling M 1 accepted it from there.

Wider than its evidence:
- README, "The counts show that nothing older moved", and the stop report's "prove that nothing older changed". This holds only for what the corpus reads; see the 0 reads above.
- README, "for each argument place of each function". For the five that take up to 254 arguments, only the first and the last written place are tried, across two tests.
- README, "6.8 GB of 7.8 GB used". I found no primary for this figure, and the README does not say so beside it.
- README, "Each driver was tried with its lanes stubbed before its run". I found trial directories for the two logged runs. For the dry run there is only the stop report's word.
- The scan's 1507 commits, 6768 blobs and 0 findings are in ruling N and in a file outside the record. The README rightly says "in no log".

The cause of the failed run is rightly called inferred. `scripts/privacy.sh` does print a line at each `exit 2` I found, so the inference is reasonable but not proven.

**Ran:** the crate's library tests on the host at d9a3a62, fourteen changes of code (seven are listed as failing no test and five as failing one; the other two, a floor for the weekend's truncation and an array place for `RANK.AVG`'s `ref`, also failed none, and I draw nothing from them), 21 probe formulas, the hashes, the tallies and the LibreOffice recount; the copy is deleted. **Only read:** the i686 tests, the gate, the budget, the driver's 21 removals, the corpus lane and the privacy scan, all from the logs and output files. **Not verified:** anything in Excel, the Microsoft pages beyond a few lines of the saved copies, and the state of the temporary disk during the failed run.
