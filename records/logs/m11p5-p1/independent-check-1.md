# Independent check: M11 part 5 P1

I read these primaries: specs/0065 ("The survey for part 5 (P1)" and planning ruling A), ruling B (the scratch file), the range diff 4776b9b..7a83b11 and the commits 119eca9, 1096ec7 and 7a83b11 through git, and the draft README. In records/logs/m11p5-p1 I also read run.log, dry1-run.log, graph.txt and m11p5-p1-run.sh, plus the cited records under records/logs. I ran no cargo, changed no file and opened nothing under the corpus.

## 1. Does the diff do what the spec says, and nothing else? **Yes**, with small defects listed below.

Evidence:
- **Commits and files.** The range has three commits and 9 files.
  - 119eca9 changes only specs/0065, specs/0064 and ROADMAP.md. Its message names each with a sha256, and `git show 119eca9:<file> | sha256sum` gives the same three values (171920c4..., 2d635c64..., bb490d95...).
  - 1096ec7 changes only `tools/calc-survey/src/compare.rs` and `compare/tests.rs`.
  - 7a83b11 changes only files under `tools/calc-survey`: Cargo.toml, compare.rs, graph.rs (new), graph/tests.rs (new) and main.rs.
- **No change in crates/, the workspace manifest or the lock.** `git diff --stat` shows none, and run.log line 970 checks the same.
- **Ruling O 3.** In `choose_today`, the only code change is `outcome(&local).starts_with("agree.")` becoming `outcome(&local) != "differ"`. Every other changed line is a comment.
  - `outcome()` (compare.rs 924-939) returns exactly `"differ"` in the differ case. So the new test asks what the ruling says: a refused, unparsed or out-of-grid cell neither passes nor fails a candidate.
  - The new test `a_refused_today_cell_does_not_stop_a_candidate` (compare/tests.rs) plants an evaluated cell that agrees under the day before, next to a refused TODAY cell. It asserts `second.today.day_before` = 1, then a refused cell alone gives `saved_day`.
  - I traced the old rule by hand: the refused cell would have failed every candidate, so `saved_day` would have been chosen and the first assertion fails. The test therefore discriminates.
- **Keys are fixed lower-case words.** Every key that `graph.rs` emits is a literal, or a `format!` over a `&'static str` drawn from a fixed list: `NAME_KINDS`, `TABLE_FORMS`, `REASONS`, the node-error words, `compare::SETS`, and `compare::outcome`'s values (`agree`, `differ`, `unparsed`, `member_out_of_grid`, `refused.<class>`).
  - No name, table, column, sheet or formula text goes into a key or a value. `graph.rs` has no print call; `print_graph` in main.rs prints only `id`, key and count.
  - A name text outside the listed kinds goes to `name.kind.other`, and a bracket form outside the list goes to `table.form.other` or `not_read`.
  - The test `the_graph_output_prints_no_text_of_the_workbook` checks that no planted name appears in the output.
  - graph.txt: every line has 3 tab-separated fields, every id is 12 hex digits or `total` or `summary`, and every key matches `^[a-z0-9_.]+$` (my own awk/grep).
- **By workbook id and in total, with add-up lines.** `print_graph` prints one line per non-zero count by id, then `total` for every fixed key (0 included), then the summary. The summary has seven add-up lines: names by kind, names by scope, spans by form, spans by place, cells read plus not read, cells with plus without a formula precedent, and volatile cells by outcome. It also has `whole`.
- **Unfollowed names and tables are marked and counted.** In `precedents()`, a name or table the tool cannot follow adds a reason. In `book()`, any reason counts the cell once under `graph.cells.unfollowed` and once under each `graph.unfollowed.<reason>`. No rectangle is guessed for that span.
- **The driver's head comment** (lines 1-41) names the true chain, the code commit and each compared record, and cites rulings by spec, as rulings O 2 and R 1 require.

Defects and disagreements (all small; none changes a count in this run):
1. **`graph.cells.kept` only counts read cells.** `tools/calc-survey/src/graph.rs:1159` increments it only after the node's text is read. A node whose plan is `plan.kept.unlexed` or `plan.kept.member_without_master` (both in `KEPT`) hits the `continue` first and is never counted as kept. Yet such a node still counts as a target for `graph.cells.reading_kept`. That contradicts the module doc at line 71. It is moot in this run: `graph.cells.unlexed` and `graph.cells.member_without_master` are 0, and 277 equals the survey's plan.kept array 5 + other_function 271 + other_workbook 1.
2. **Stale doc comment.** `graph.rs:264` says "`None` when there is none", but the field is a `Result<String, &'static str>`.
3. **Unused parameter.** `graph.rs:642` has `let _ = span;`: the `span` parameter of `table_of` is not used.
4. **Count and graph disagree on a bad sheet qualifier.** At `graph.rs:782`, when a name's sheet qualifier does not resolve, `count_text` falls back to a workbook-scope lookup and may count the span as `name.spans.defined`. `precedents()` instead records the qualifier's reason and does not follow it. Not observable in this run (`unknown_sheet` 0).
5. **Some parts have no add-up line** (observation, not a breach of ruling A 3). There is none for `name.texts_using.*`, which the driver checks against the survey instead (run.log 2170). There is none for `graph.unfollowed.*` against `graph.cells.unfollowed`, which cannot sum by design because a cell may have several reasons. The driver's line "marks at most the cells read" covers the latter.

## 2. Do the logs contain every required line? **Yes.**

All line numbers are in run.log:
- **Gate:** PASS host, i686, fmt, clippy, doc, native, licences, hygiene, privacy at lines 995-1003. "the gate printed PASS for each of its nine steps: as-expected" is the next check line after them.
- **Tests on both targets:**

  | set | host line | i686 line | count |
  |---|---|---|---|
  | lexer | 1044 | 1081 | 27 |
  | repair | 1121 | 1161 | 31 |
  | autofit | 1211 | 1261 | 40 |
  | emend-calc | 1432 | 1603 | 160 |
  | calc-survey | 1695 | 1787 | 80 |
  | ref-survey | 1829 | 1871 | 31 |

  Each line shows exit 0. The O 3 test passed on both targets (line 1976), and so did the seven graph tests (lines 1977-1983).
- **Comparison unchanged against its record:** line 2050. compare.txt's sha256 7fc932cf... (line 2047) equals `records/logs/m11p4-p3/compare.txt`, which I re-hashed. proof, criteria, survey and functions are equal to their records at lines 2039, 2055, 2060 and 2065, and all five record hashes match my own sha256sum.
- **The graph output's checks:**
  - every line is an allowed line (2101);
  - 39 workbooks, whole, producers 17/17/5 (2119);
  - the seven add-up lines say yes (2120);
  - the five totals against the survey (2168-2172), which I confirmed in `m11p1-p1/survey.txt`: formula.cells 263528, name.defined 443, holds.defined_name 336, span.table 3657, plan.kept.volatile 70;
  - graph.txt's sha256 at line 2099 equals the file's sha256.
- **Summary:** 233 / 0 / FINDING 0 / STOP 0 (lines 2632-2635); `script exit status: 0` (2646); home paths 0 (2647, the last line).
- **No home path:** `grep -c /home/` gives 0 in run.log, dry1-run.log, graph.txt, README.md and the driver.
- **dry1 against the logged run:** a diff after removing timestamps differs only in free-space bytes, build times and the order of compile and test lines. The output hashes are identical.

## 3. Does every number and quoted string in the README appear in a primary? **Yes**, with the exceptions below.

These checked out:
- the commit subjects, and the sha256s of run.log (6afd35de...), graph.txt (83114a68...), the driver (aeb21a7c...) and dry1 (51fb3e66...);
- the driver is 861 lines by `wc -l`, and run.log lines 14-874 are 861 lines; the driver's sha256 is at line 12 of both logs;
- run.log has 2647 lines, started 19:28:45Z (line 2) and ended 19:40:39Z (line 2636);
- the cited check lines 926, 942, 949, 970, 976, 979, 990, 991, 2039-2065, 2101, 2119, 2120, 2168-2172, 2243 (456360) and 2631-2647;
- the test counts and lines as tabled in question 2;
- the section bytes 24052, 186846, 210898 and 52528, each with difference 0;
- graph.txt has 542 lines (439 + 88 + 15), and its totals are lines 440-527.

Every totals figure matches graph.txt:

| part | figures |
|---|---|
| names | 168; scopes 130 / 38; kinds 41, 23, 25, 2, 16, 27, 34, with other_workbook and refused 0; used 39; texts using 237 / 95 / 4 |
| tables | 51; spans 3657; forms 1303, 1296, 572, 293, 193, with the rest 0; own 2062, other 1595 |
| graph | 263528 cells; 31448 edges; 1723 / 261805; 234 in a cycle, 4 cycles, 216 read themselves; chain 109; kept 277; reading kept 201; unfollowed 82 (name_relative 81, other_workbook 1) |
| volatile | 69 agree in the second set, 1 refused as today_not_given |

The findings match graph.txt line for line:
- f3a462783621: in_cycle 234 (line 368), reads_itself 216 (371), cycles 4 (373), producer.excel (382);
- 3084c0591814: name_relative 33 (83), producer.excel (97);
- f9efcac9808f: name_relative 48 (418), producer.excel (432);
- 15205770ae5c: reading_kept 85 (31), producer.absent (35);
- 6e0be3d0f2b1: reading_kept 116 (168), producer.absent (172).

33 + 48 = 81 and 85 + 116 = 201. The counting rules (a) to (f) agree with the code: `#REF!` is a constant (no reference, so it falls to `constant`); `commas_between` needs one comma per gap; an empty `Structured` gives the data rows.

Mismatches:
1. **README.md line 30:** "the lock file is unchanged (line 956)". run.log line 956 says calc-survey depends on emend with refs, metadata and tables. It says nothing about the lock. The lock-unchanged check is line 970, and the one-line manifest change is checked at line 960.
2. **README.md lines 106-107:** "Each is 0 from part 4 P3's record (lines 2485, ...)". Line 2485 compares the parser's 24052 with "part 2 P2's record", not part 4 P3's. Lines 2486, 2488 and 2624 do cite part 4 P3.
3. **README.md lines 26-27:** "failed under the old rule and passes under the new". No log line records a run of the test under the old rule; run.log and dry1 show only the pass under the new rule (line 1976). My own trace of the test against the old line agrees that it would fail, but the claim has no recorded primary.
4. **Unverifiable before the commit** (not a defect): the README's statement that the record commit's message names `independent-check-1.md` and its sha256 (ruling B 5).
