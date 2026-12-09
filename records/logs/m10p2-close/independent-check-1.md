# Independent check: M10 part 2 close-out

Inputs read: `<phase>/ic/` (spec-0055.md, closeout-diff-836cf91-eb6d4c2.patch, close.sh, close.sh.dry1, pre.log, post.log, push-output.txt, README.md), and the repository at eb6d4c2, read-only. sha256 of close.sh, close.sh.dry1, pre.log, post.log and push-output.txt match the README's table and its dry1 hash. Line 11 of pre.log and of post.log prints close.sh's sha256 (368e9c62...).

## 1. Does the diff do what ruling K and the brief say, and nothing else?

**PARTLY.** K 2 and K 3 are met exactly. K 1 is met except for one narrowing: the corrected key fires on a stricter condition than the ruling's wording.

- **The corrected key counts "no formula at all", not "no formula in the same slot".** Patch, lo.rs hunk at about line 744: `element.is_some_and(|slots| slots.is_empty())`. Ruling K 1 (spec line 670-673) says the key counts when "that element holds no formula in the same slot". Take an emend element that holds a formula in slot 0 but none in slot 1, while LibreOffice writes slot 1 with a reference. The code puts that under `cause_lo_rule_neither`, not under the corrected key. The test `the_rule_cause_neither` (`rule_cause(&[(0, "A1")], Some(&[0]), 1, "B2")`) pins this behaviour. The code comment "so none in this slot" gives the reason. It is narrower than the ruling's literal text but stays sound: it never counts an element that holds a formula. It changes nothing in this run: pre.log 4370-4387 read has_formula 0 and neither 0, and the sums are 462 and 468. Planning should state which reading it meant.
- **The new key counts a formula in the same slot.** `element.is_some_and(|slots| slots.contains(slot))` gives `cause_lo_rule_emend_rule_has_formula`. The shape's map now records each formula's slot (lo.rs hunk at about line 997: `.entry(...).or_default().insert(*slot)`). The element is recorded with an empty set on its open tag (about line 983).
- **"neither" is reachable.** An element that holds formulas, none of them in this slot, and is not the second-no-ref case falls through to `neither`. The test `the_rule_cause_neither` exercises this path.
- **One test per key.** There are five new tests, one for each of `second_no_ref`, `emend_rule_no_formula`, `emend_rule_has_formula`, `sqref_absent` and `neither`. Each uses `only()`, which also checks that the rule keys sum to 1. The existing all-keys test gained the new key, with 12 values for 12 keys.
- **K 2: README.md, three places.** All three are present: "wholly inside ... `#REF!` and an area partly inside is cut", "data validations and sparklines" among what is left as written, and the report counting "the `extLst` rules of the shifted sheet, and the references qualified with a sheet range". The same sentence also adds "that name the shifted sheet" to chart parts and pivot caches. That goes beyond the three named places, but it is accurate: crates/emend/src/package/repair.rs 63-70 and tests/repair.rs 496-513.
- **K 3.** independent-check-1.md changes at line 80 only, from `<home>/emend/` to `<repo>/`, and the P3 README says so. The stated sha256 3fc839f6... matches the file at HEAD. History is not rewritten.
- **Doc commit 23d21b2.** It touches ROADMAP.md (the P3 row) and specs/0055 (the P3 phase row, ruling J, the P3 verification and ruling K). That is the expected planning-docs content.

## 2. Do the logs hold every required line, does close.sh do what its lines claim, and is dry1 to close.sh exactly the two fixes?

**PARTLY.** The logs and the script are complete and correct. The one disagreement is in README's account of when post mode started: see the last bullet here and question 3.

**pre.log has every line the brief requires:**

| Required | pre.log line |
|---|---|
| HEAD's subject | 812 |
| tree clean at start / end | 814 / 4653 |
| count printed and checked | 819, 820 |
| exact list of 22 | 844 |
| straight line and parents | after 844 |
| doc commit by rule GN | 855-857 |
| K-a names lo.rs alone | 866 |
| K-b names its three files alone | 872 |
| K-b numstat 1/1 | 877 |
| per-commit non-ASCII, trailers, U+2014 in message and tree | through about 1255 |
| identity against 5eb9c80's | 1277 |
| privacy, 22 commits, 0 findings | 1289 |
| gate, nine PASS (PASS_RE covers host and i686, close.sh 132) | 1306 |
| cargo doc with no feature / with refs | 1314 / 1319 |
| format probe 989480, budget 456264 | 1458-1459, checked after |
| repair's cost 37576, printed | 1462 |
| image present, 39 corpus files | lines following "## the LibreOffice comparison" |
| 82 pairs | 1590 |
| emend wrote all, LibreOffice wrote 82 | 1758 |
| opened 82 ok 82 | 1762 |
| texts compared > 0 | present |
| corpus insertion differing 0 / deletion 2 / kind_rule 2 | 4361-4363 |
| cause counts printed for every group and edit | present |
| K 4 sums 462 and 468, printed and checked | 4493-4494 |
| remote main 5eb9c80 | 4639 |
| remote tags v0.1.0, v0.1.1, v0.1.2 | 4647 |
| null-byte scan | 4663 |

- **L 2 holds.** Corpus insertion has no_formula 462, has_formula 0, neither 0. Corpus deletion has 468, 0, 0.
- **pre.log summary.** FINDING 0, not-as-expected 0, "all as expected: yes", exit 0. By my own count it has 221 lines ending ": as-expected", 39 of them controls, and no line ending ": no".

**post.log has every required line:**

| Required | post.log line |
|---|---|
| pushed head is HEAD | 799 |
| origin main eb6d4c2 | 804 |
| tags | 812 |
| count 22 printed and checked | 820-821 |
| exact list | follows 821 |
| privacy | 851 |
| ci run 48422279447: completed, success, jobs | 867-875 |
| msrv run 48422279458: likewise | 886-894 |
| null scan | 908 |

- **post.log summary.** All yes, exit 0. By my own count it has 61 lines ending ": as-expected", 11 of them controls.

**close.sh does what its lines claim:**

- **Identity hashing (close.sh 244-251).** `git ... | sha256sum | cut` runs inside the substitution, so only the hex passes through it. `exit "${PIPESTATUS[0]}"` keeps git's failure. The format is `%an%x00%ae%x00%cn%x00%ce` (line 407).
- **The identity control (lines 420-423).** It compares against `printf` with `\0` piped into sha256sum, so no NUL passes through a substitution. It also checks that the hash differs from the fields run together without NULs.
- **The null-byte scan (lines 663-672).** It runs `grep -r -F "$NULWARN" "$RUN"`, and `$RUN` holds `$MODE.log`. The log is written through `sed -u` (line 780), so the scan covers the log so far. The warning text is split in two (lines 129-130), so the script's printed copy cannot match it. A planted control follows the scan.
- **The K 4 check (lines 547-553 and 630-637).** `k4` sums the two corpus totals and prints nothing if either is missing. Its controls cover 461 being refused and a missing line being refused.
- **The post-mode count check.** It uses the same `range_check` with `WANT_COUNT=22` (lines 113 and 346), called from `post()`.
- **msrv.** The script runs no msrv check, so there is no msrv description, and the header says so (lines 48-49). That is acceptable under the brief's "if the driver has one".

**The dry1 to close.sh diff is exactly the two accepted fixes, five lines:**

- Lines 420-421 and 423: `\n` is added to both of the control's planted strings, and the control's description gains "and git's closing newline".
- Lines 592 and 605: `$RUN/lo-open` becomes `$RUN/lo-open.out`.

There is no other change.

**Disagreement on timing (L 5, "post mode once both workflow runs completed").** post.log line 2 shows post started at 22:39:27Z. The run views show the jobs completing after that:

- msrv job `completedAt` 22:39:33Z (line 883);
- ci job `completedAt` 22:39:53Z (line 864).

So by the GitHub clock, post mode began before either job completed. Each run read "status completed" when the script viewed it (lines 867 and 886), so the checks themselves are valid when read. But the ordering L 5 asks for is not shown, unless the local clock and GitHub's differ by about 26 seconds or more.

## 3. Does every number and quoted string in README.md appear in a primary?

**PARTLY.** Every number cited from pre.log, post.log, push-output.txt, close.sh, close.sh.dry1 and the diff matches, including every line-number citation I checked:

- pre.log: 2, 812, 814, 820, 844, 855, 866, 872, 877, 1277, 1289, 1306, 1314, 1319, 1458-1462, 1590, 1758, 1762, 4361-4363, 4493-4494, 4639, 4647, 4653, 4663, 4669;
- post.log: 2, 799, 804, 812, 820, 821, 851, 869, 871, 888, 890, 908, 914.

The hashes, "five lines changed", 2488 and 458752, the run ids and the push text (verbatim) also match.

**Not in any primary:**

- **dry1.** The times 20:57:13Z to 21:11:06Z and its four summary lines ("checks and controls not as expected: 2" and so on) have no source, because no dry1 log is among the inputs. The same goes for dry1's "identity: 22 commits compared, 0 differ". The two quoted "no" lines do match the check texts in close.sh.dry1 lines 420 and 605, with WANT_PAIRS 82.
- **"mkdir: Already exists".** This is not in a primary, and it is not GNU mkdir's wording, which is "cannot create directory '...': File exists". It looks misquoted.
- **"P3's driver wrote that output under `<run>/gate/`".** This is not in a listed primary. It is consistent with the repository's records/logs/m10p2-p3/gate.log line 636 (`run "$W/lo-open"`).
- **dry2.** The times 21:12:28Z to 21:30:05Z and all its figures (221, 39, "opened 82 ok 82 fail 0 error 0", the summary lines) have no source: there is no dry2 log. They are equal to pre.log's figures.
- **"Nothing in the repository changed between dry1 and the logged run".** No primary.
- **The push paragraph.** The maintainer's typed "push", the rechecks of HEAD, the tree and the absence of push-output.txt, `<phase>/push.out`, "exited 0", and "byte-identical" all rest on the session alone. The README discloses this for the maintainer's word only.
- **The post-mode wait loop.** "after a wait loop in the session (gh run list for the head, every 30 seconds) had read both runs as completed with success" has no primary. It also **disagrees** with post.log: lines 864 and 883 give job completions at 22:39:53Z and 22:39:33Z, after post's start at 22:39:27Z (line 2). See question 2.
- **"built from Milestone 10 part 1's close script".** This is not in a listed primary. The file exists in the repository at records/logs/m10p1-close/close.sh, but I did not compare the two scripts.

**Wording, not a disagreement.** The README says the new key and `cause_lo_rule_neither` read 0 "in every group". That is true in pre.log for corpus and generated, on both insert and delete.
