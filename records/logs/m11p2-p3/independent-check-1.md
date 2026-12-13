1. Does the diff do what the spec and rulings say, and nothing else? YES, with small notes.

- Doc commit 64a76ff (code.diff lines 1-213) changes ROADMAP.md and specs/0062 only. spec-0062.md hashes to cceb13f2..., which is the brief's hash. run.log lines 755-760 check both blobs and the message.
- Ruling J (code.diff 14-78):
  - value.rs now says "full mapping".
  - eval.rs states the chain exception, the #NAME? rule and the 1E999 #NUM! rule.
  - One test, a_chains_range_union_or_intersection_is_refused_before_its_operands, pins J 2. It is in the code commit (eval tests 23 to 24, run.log 1364).
  - Every changed line of eval.rs and value.rs is a //! line (run.log 768-783).
- Ruling K, P3 tool: calc-survey --compare (main.rs, code.diff 1396-1570; compare.rs 342-1064).
  - plan.part2 cells are chosen through the shared book::step and book::plan_key (book.rs 214-341; check at run.log 791-799).
  - The survey output is byte-identical before and after the refactor (run.log 1448, 1451).
  - The caller refuses another workbook. The keys are fixed. Output is ids, keys and counts.
- Ruling L, P3a (af2a4af): opgap.* bands, opgap.no_magnitude and differ.number.formula_precedent, with two tests. It touches compare.rs and compare/tests.rs only (run.log 724-727).
- Ruling M, P3b (36c091b): digits.cached.<outcome>.<band>, digits.precedent_fewest/most and precedent_none, and producer.excel/other/absent, with three tests. Same two files only (run.log 728-731). crates/emend is unchanged (run.log 764-765).
- No evaluator logic change after P3. The only emend-calc changes are ruling J's doc lines and one test.

Notes on the code:
- (a) stored_digits gives 0 for a zero and digit_band puts 0 in "1_to_12" (compare.rs, code.diff about 443-482). Ruling M's band starts at 1. This is documented but is a small departure.
- (b) application() (code.diff about 505-519) only matches the literal text "Application>":
  - An Application element with attributes is classed as absent.
  - An element whose name merely ends in "Application" (for example a prefix-less xApplication) would be taken as Application.
  - A read failure of the entry is also counted as absent.
  - The text is trimmed and not entity-decoded.
  - None of these is known to affect this run.
- (c) Duplicate lower-cased sheet names keep the first (`entry().or_insert`, code.diff about 1052).
- (d) The driver header and run.log line 1 still say "rulings J and K" only, though the driver checks L and M (run.log 722-731).

2. Do the logs contain every line the spec and rulings require? YES.

- Ruling N's word: run.log line 13 gives script sha256 ad96320b05db48ef..., equal to sha256sum of m11p2-p3-run.sh. Line 11 invokes it at 36c091b.
- run.log and dry3-run.log differ only in the timestamp, free space, test order and one build time.
- Ruling K 6: formulas read 260730, equal to plan.part2 (run.log 1417, 1594-1596). STOP 0.
- K 5 and K 7: every total and summary line is printed (1500-1597), including refused by class, each agreement, each difference, gap, opgap, digits.* and producer.*.
- compare.txt holds the per-workbook lines and has 0 lines outside the form (1501; I rechecked it, along with dry1/dry2-compare.txt and proof.txt: all 0).
- K 8: delta 478682 - 393748 = 84934 (1874). Core budget 456360 (1669-1670).
- Also present:
  - nine gate PASS lines (805-815);
  - tests on both targets: emend-calc 51 (17/24/10), calc-survey 48 with compare 15, refs 58, repair 31;
  - the proof cmp-equal to P2's (1491).
- End of log: 127/0, FINDING 0, STOP 0, exit 0, 0 home paths (1882-1903).
- Each dry run's driver hash matches its file:
  - dry1 cfd1f7aa, 116/0;
  - dry2 367ec7f7, 121/0;
  - dry3 ad96320b, 127/0.
- Driver changes across the runs are limited to the new commit's constants, checks and test names, as rulings L 4 and M ask.

3. Does every number and quoted string in the draft report appear in a primary? PARTLY.

What checks out:
- Both tables match tables.awk's output row for row (45 rows, no difference).
- Every hash in the Files table equals sha256sum of the file here.
- run.log lines 815, 1217, 1277, 1383, 1417, 1487, 1491, 1497-1598, 1669-1670 and 1871-1874 say what the draft cites them for.
- 260000/730, 18 workbooks with formulas and 19 without, and 64744 = 2 x 32372 are all correct.
- Limit 1's counts by id: 7 + 7, formula_precedent 7 each; gap 6+1 per workbook, so 12 and 2; opgap 6+1 per workbook, so 12 and 2.
- Limit 2's counts: 3 + 1, no formula_precedent, precedent_none 1 in 15205770ae5c, all four in the 1e-12 to 1e-9 band for both gap and opgap, all digit bands 1_to_12.
- The 3 refused.area are in f3a462783621.

Discrepancies:
- (a) Draft line 132-134: "Every cached value and every numeric precedent in these two is stored with 13 to 15 significant digits" goes further than the counts. digits.cached covers only the cached values of the 107 compared formula cells. digits.precedent_* covers only the fewest and most precedent of the 7 differing formulas. Other cells were not measured.
- (b) Draft lines 126-128: "store every cached number with 12 or fewer" has the same problem. It holds only for the compared formula cells' cached numbers.
- (c) Draft line 40 cites run.log line 1448 for "survey.txt is the same bytes at the doc commit". Line 1448 is the hash line. The cmp check is line 1451.
- (d) Draft line 11: the subject of 0228977 ("M11 part 1 close-out: ...") appears in no primary here. The P2 record subject appears only in dry1-run.log line 702 and dry2-run.log line 711, not in commits.txt or run.log.
- (e) Draft line 3 quotes the section as "Comparison (P3)". The spec heading is "The comparison (P3)".
- (f) Draft line 155: "an area as a value needs functions, part 3 (ruling L 1)". Ruling L 1 says "taken up with areas in part 3"; "needs functions" is not in the ruling.
- (g) Draft line 159: "dry1 ... Same totals as the logged run" is true only for the keys dry1 had. dry1-compare.txt lacks the 32 opgap, digits, producer and formula_precedent total lines.
- (h) Draft line 5: the 2026-12-12 date for J and K comes from spec ruling K's heading. rulings.md dates only the maintainer's decisions (2026-12-13). This is acceptable.
- (i) Not checkable from here: the README's own hash, and independent-check-1.md.

Privacy: no concern found.
- compare.txt, survey.txt (apart from its fixed rule lines) and proof.txt hold ids, keys and counts only.
- The logs show source code, fictional test fixtures (Home, Data, "ab") and `<root>` placeholders only.
- 0 non-ASCII bytes in every file, and 0 home paths in each log.
- The draft gives ids and counts only.
- One unexplained figure: run.log reports `<run>/base` at 455151616 bytes against `<base-root>` at 33050624. It is harmless to privacy, but the logs do not account for it.
