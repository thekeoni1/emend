# specs/0067 P1: independent check 1

A fresh subagent was given only the spec (specs/0067 at f7d5939, with
rulings A and B), planning's ruling C as its three messages (a text
file), the design note, the code diff 09b0f5d..f7d5939 without specs and
ROADMAP, the two drivers, the logs of d1, d2 and the logged run, the
record and the draft README. It worked read-only and was briefed with no
home path. Its answer follows verbatim, extracted from its transcript.
The answer's sha256 is
da817313e25e7310230dbd74d57f8337c579a651de4e77932eb8d99ab39b5421.
It holds no home or tmp path, so nothing in it is changed; it holds two
U+2026 characters, as written.

The answer checked the draft README. After it, the README was changed
only at the statements its question 3 named, and to record its two minor
notes:
- the choice of d1's four ids (three xlsx, one xlsm) is stated as the
  implementing session's, not logged;
- the subjects of 09b0f5d and 998fd15 are stated as read with git log
  when this record was written, not from the run log;
- the cc and iana-time-zone-haiku sentence is stated as the design
  note's reading (section G), carried by the driver as fixed text; the
  log shows "cc 1.14.0 (host no)" alone;
- its notes 1 (a), the record command the log displays omits
  --emend-values while the command run passes it, and 1 (b), the
  record's unread sentence omits crash (count 0), are recorded as
  findings, not fixed.

---

Disclosure: my context also held a project CLAUDE.md, a memory index and a git status snapshot, all injected by the harness. I used none of them as evidence. Everything below comes from the files in `<ic>`. All file hashes match the ones draft-README.md gives, and the drivers match the hashes rulings B and C name (4db230ae… for d2 and the logged run, 95140f38… for d1).

## 1. Does the diff do what the spec and rulings say, and nothing else? Yes, with two minor notes

- **Package of its own:** code.diff 2323-2339 gives `tools/ironcalc-compare/Cargo.toml` its own `[workspace]`, `ironcalc = "=0.9.1"` and `publish = false`. A new lock is at diff 1467 (94 `name =` entries, including ironcalc 0.9.1, ironcalc_base 0.9.1 and the program). The root `exclude` gains `tools/ironcalc-compare` (diff 10-13). The log confirms it at run.log 56, 58-59 and 163-167.
- **No crates/ file and no root Cargo.lock change:** the diff touches only Cargo.toml, scripts/compare-ironcalc-record.py (new), scripts/passthrough-run.sh (the label only, 451-477), and calc-survey's compare.rs, compare/values.rs (new), compare/whole.rs and main.rs, plus tools/ironcalc-compare. The log agrees at run.log 16-19 and 446.
- **The --whole cell set and rule:** values.rs calls the same `load` and walks `loaded.all` (diff ~880, ~935). It classes through `compare` and `outcome` by calling them, not copying them (`decide`, diff ~855). The per-workbook read-equality check is at run.log 697.
- **CALC_SURVEY_VALUES sink:** whole.rs 664-681 writes only cells whose outcome is agree.* or differ, and only when the variable is set (values.rs `begin` and `write`).
- **Controls (ruling A 1):** control 1 is at driver 489-509 and run.log 620-661. Control 2 plants x + max(1, |x|) in a copy of one file (run.log 662-671). The planted file is an emend-calc sink file, not an ironcalc one (run.log 664). The spec says only "one values file", so this is within its words. Control 3 expects 1/0/1/0 and the number 6 (run.log 672-682).
- **Ruling B 2:**
  - Type pairs over number/text/boolean/error/other: `TYPES` and `kind_of_cached`, with an unreadable cache counted as other.
  - near/far: `NEAR = 1e-9`, tested as |a-b| <= 1e-9 * max(|a|,|b|).
  - root/dependent: `roots()` uses `graph.precedents`, and a cell is dependent when a precedent's outcome is differ or unread.
  - Function counts: per listed name, plus `unlisted`, `none` and `unparsed`. The last was accepted in ruling C 1.
  - A cell calling two functions counts under both (the loop over `listed`), and the record says so (record 95).
  - Both tools' splits are given over Excel-written workbooks and over all (`split_rows`; driver line 660 passes `--emend-values`).
- **Ruling B 3:** the driver's sed keeps only `call Variant` (driver diff vs d1, +449-457). The log shows "75387404b8af import Zip" with no message (run.log 587), and a control checks the extraction (589).
- **Ruling B 4:** the root/dependent sentence and the "not proof of the cause" sentence are in the script (diff ~395, ~412) and in record 75 and 95.
- **Ruling B 6:** the script states no percentage, and the driver checks for a `%` sign (run.log 1069). The non-Excel producers sentence is at record 71.
- **Ruling C 6:** it is a single sentence, at record 75: "A reference made while the formula is evaluated (OFFSET, INDIRECT) is not an edge, so a cell that reads another only that way counts as root." Diffing d2's draft against the record shows it is the only prose change.
- **umya record script:** it is not in the diff. compare-ironcalc-record.py is a new file whose docstring says it is a renamed copy.

Minor notes:
- (a) The command line the log shows for the record generator (driver line 659, run.log 760) leaves out `--emend-values <run>/control-1.txt`. The command actually run (driver line 660) passes it. The log's displayed command is therefore incomplete.
- (b) Record 45 lists the unread causes as "refused, panicked or timed out" and omits `crash`, which ruling B 1 accepted. That is wording only, since every crash count is 0.

## 2. Do the logs contain every line the spec and rulings require? Yes

| Requirement | Where in run.log |
|---|---|
| Control 1, total and per workbook | 635-643 |
| Control 1 splits | 645-660 |
| Control 2 | 669-671 (agree 168 to 167, differ 2 to 3, nothing else moves) |
| Control 3 | 677-682 |
| Ruling A 3's counts | 613-616 (1640 1633 3 2 2 0; 263528 263043 175) |
| Licence list with no path | 240-335, check at 334; refused 0 at 239 |
| Refused workbook's variant | 587 |
| Record checks | 1065-1074 |
| Values-file lines | only control 3's two (677-678; count at 1079) |
| Round trips over 39 | 457, 498, 540 |
| Values over 39 | 544-584 |

The d1 and d2 logs also hold only control 3's two lines (d1 591-592, d2 591-592). Some figures live only in the record: emend-calc's split row over Excel-written workbooks (root 3, text/error 3, none 3), its kept/refused/stale over all (277, 3, 30), and the producer counts 17/17/5. No independent log line prints them. They are consistent with the log: 277+3+30 = 310 = control 1's absent (run.log 634).

The spec's acceptance items "gate passes on both targets" and "core budget 456344" appear in none of these logs. They may belong outside this run.

## 3. Does every number and quoted string in the draft and the record's prose appear in a primary? Partly

Every cited line number in draft-README.md checks out: 2, 1084, 1086, 1075-1079, 1085, 17-19, 446, 449, 56, 59, 155-168, 239, 344, 346, 423, 455, 456-541, 542-591, 584, 587, 592-618, 615-616, 618, 619-682, 635-643, 660, 670-671, 679, 682, 683-755, 697, 753, 754, 756-1074, 1066-1069, 1071-1074, 1082-1083 and 1079.

The other claims also check out:
- 74 as-expected lines and 0 "no" in the logged run; d1 72 and d2 72.
- All of the draft's tables match the record and the log.
- "Every values figure equals d2's" is confirmed: d2 lines 612-613 match, and the d2 draft differs from the record only in facts, round-trip tables, the runs and per-workbook tables, and C 6's sentence.

Not found in any primary:
- Draft line 37: "three xlsx, one xlsm, chosen by the implementing session". d1's log shows 4 ids (454) but nothing about their extensions or who chose them.
- Draft lines 12-13: the commit subjects of 09b0f5d and 998fd15. The log's `git log` covers 998fd15..HEAD only (run.log 25-28), so it shows neither subject. The spec names 09b0f5d only as "the doc commit" (spec 197).
- Record 26, "C in the build": the attribution of cc to iana-time-zone-haiku and the Haiku target is a fixed string in the driver (line 655). It comes from the design note (228), not from a reading in the log. The log shows only "cc 1.14.0 (host no)" (346).

## Percentages, conclusions about correctness, corpus content

- The record states no percentage (checked at run.log 1069; I found none). It draws no conclusion about ironcalc's correctness. Its statements of favour ("favour `emend-calc`", record 5) are the cautions decision 2 and ruling A 2 require.
- There is no corpus content in any log or the record beyond control 3's fictional file. I found no non-ASCII bytes, no home or tmp paths, no sheet names, no formula text and no values-file lines. The record names listed standard functions with counts (record 99-113), which the spec allows.
