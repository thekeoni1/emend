# M12 part 4 P1: the independent check (CLAUDE.md, "Independent check before reporting")

A fresh subagent, given only the files of the check directory, answered the
three questions below. Its inputs, by sha256:

    9e082d8fbcbc9ebba124fff4ca7be932671d71098503b5ac764c8aeb593fc072  README-draft.md
    c8339796942cc04e839f8e21973ac48865c0ebb02a19348df7827857ee4ddbc8  code.diff
    138b7cf56e49f23fdedeba17dc4a3bda58b555a70e8bf38ec20ad889fb4c1831  driver-dry1-to-dry2.diff
    9274a8762760a2a754e47d6c212f77e0949fadb1f4c6bd54012798dedf994e51  dry1-run.log
    ee25ff576cd3da2f0929759b9d14c5aaefc775b59cbfd2b9b32614fdfefc6255  dry2-run.log
    ef497ab9ae0379e4f27759d7b6579c18ac2b8b9748d17771d902d96440fae2c7  gate-code1.log
    a0aa29be636f23c733c7195b22887047d4bf5e5bcc198b67a0535be4b6e87e70  ruling-C-word.md
    74ccd57f79fd2023c5f2c6cab072bef0e12f8713509a265ca0282307d420cade  run.log
    d8ae92e14eacf10d0e73fc25e4833210cd0773f438ff5f7c4b82092fb27379f3  spec-0071.md

ruling-C-word.md is planning's word (ruling C) as its message gave it;
code.diff is `git diff 39e8464 41b23f4` (7c9b5fd..58b7fcf less the doc
commits); README-draft.md is this record's README before the fixes its
question 3 named. The answer follows verbatim.

The answer's one absolute path, in its first line, is written here with
`<build>` in place of the home directory's build path; nothing else is
changed. The answer as returned has sha256 169dd6b810df53c79cd0663f264f201cdb09c0cfdcd7a5e10407ef2f9262a547.

## Answer

I read only the eleven files in `<build>/m12p4-p1/check/`. Line numbers below refer to those files. When I ran `cat -n` over the spec and the word together, the word's lines came out as 313-321; here I cite the word by its own item numbers.

### 1. Does the diff do what the spec says, and nothing else? **YES, with three small extras and one claim the diff alone can't prove**

**The five carried points (specs/0068 ruling J 2). Each is in the code and each has a test.**

| Point | Code | Test (code.diff) |
|---|---|---|
| A stale cell is counted apart | `Theirs::Stale` branch, 773-778 | `a_stale_copy_cell_is_counted_apart_and_not_compared`, 980-999 |
| The sides are matched by case id | `copy_by_id` and `ours_by_id`, 329-405; `results_by_id` checks the row and the id read at A, 499-510 | `the_sides_are_matched_by_case_id`, 1001-1074 (swapped rows, a row holding another id, an id at two rows) |
| A value not reported is counted apart from a refusal | `None => not_reported`, 851-854 | `a_case_emend_calc_does_not_report_is_counted_apart_from_a_refusal`, 1076-1110 |
| The function check reads the name whole | `calls()`, 950-966, replacing `contains` at 901, 910 and 929 | `the_function_check_reads_the_name_whole`, 968-979 |
| A marker inside a text literal is left alone | `expand_in`, 301-322 | `a_marker_inside_a_text_literal_is_left_alone`, 981-987, including the doubled `""` case |

"Whole" requires stale, not read, mismatched, not reported and missing all to be 0, as ruling A 1 says (lines 878-885).

**The three tool modes (ruling A 2): YES.** `--cases-manifest`, `--cases-excel` and `--cases-results` are at main.rs lines 1423-1478, with the usage line at 1414-1420.
- The Excel route uses `harness::agreement`; the LibreOffice route keeps `agreement_lo` (826-829).
- A difference the two-step rule would pass is listed as `two_step` and gates nothing (839-845).
- `implicit` and `array` are listed and gate nothing (686-713).
- Tests: `excel_is_compared_without_the_two_step_rounding_and_lists_it` (1241-1262) and the implicit and array asserts at 1225-1234.
- One part I could not check from the diff: that `harness::agreement` is exactly "the rule of 15 digits that the Excel check of 0.3.0 used". The diff only says so in a doc comment (626, 1071-1072). The test does show that it differs from `agreement_lo` on the two-step case.

**irr-18 (ruling A 6): YES.** `irr-18 IRR IRR(TRUE) - E5-irr-text` is added after irr-17 (240-246). The case-count test changes from 136 to 137 (918-919).

**The opener's change 3 (ruling A 3): YES as far as the text shows.**
- `cases12` is added to the ValidateSet (40).
- The shared block now runs under `if ($Mode -in "read11","excel11","cases12")` (69-71, 78).
- The m11 setup lines are re-added unchanged after it (80-108).
- The new mode is at 112-233.
- The driver shows the five lifted functions' bodies are byte-equal to 7c9b5fd (run.log 3785-3789). Reversing change 3 gives the 7c9b5fd file byte for byte (run.log 3791-3793).
- Not proven: that the five modes behave the same. The byte-for-byte check proves the text only. The moved chunk now runs before the m11 mode's `$here`, `$manifest` and `$edits` lines instead of after them. The diff never shows the chunk's middle (original lines ~184-230, which hold `$errors`). If anything in it reads those variables, the m11 modes would change behaviour. Nobody can confirm this without the file at 7c9b5fd. It's a residual risk, not a demonstrated fault.

**The checklist values (ruling A 5): YES.** Three tests fix the three checklist lines: H2 (1316-1331), H3 = `10.0` with the table named `Tbl` (1333-1360), and I2 = `4.0` (1362-1390). All three are in 6a11143, so they came before the stage.
- Minor inconsistency: the spec names the fourth choice "`specs/0070` ruling I 2" (spec 35-36). The I2 test comment cites "specs/0070 ruling G 4 (b)" (1364), and the staged checklist cites "specs/0070 ruling G 4" (run.log 659-660).

**What the diff does beyond the letter of the spec:**
- `compare_excel` also treats a results line naming no case of the file (`unknown_lines`) as not whole (712-713). That's stricter than ruling A 1's list. It is reasonable, but ruling A doesn't name it.
- An Excel value of `empty` is counted as *missing*, so the comparison is not whole (764-767, applied to `("empty", _)` at 527). It is not compared as a value. The spec's "an empty cell as empty" only governs how it is written. This carries over the old LibreOffice behaviour and is unlikely to matter, but it is a semantic choice the spec doesn't state.
- `Theirs::Unknown` (an Excel error the tool doesn't know) is counted as differ. This is tested at 1214-1218 and is consistent with the spec.
- In the dry run, `--cases-results` writes a refused case as the number 0 with a message (561-591). That is for the dry run only, as documented.

Nothing else is out of scope. The run log confirms no crate, manifest or lock file changes (run.log 814-820).

### 2. Do the logs contain every line the spec and rulings require? **YES**

- **The five points each tested:** 27 cases-module tests pass on host and on i686 (run.log 1406, 1979). The 12 new tests are in the diff.
- **The three workbooks' sha256:** run.log 2135, 2309 and 2466, and again among the staged files at 3803-3805.
- **The dry run's controls pass:** the npv-9 plant (2595-2620), the sumsq-1 plant (3546, 3555), the dropped line (3777-3780), the controls coming back as 6 (2296, 2453, 2586, 3552, 3672, 3770), and the planted-message, planted-U+2014 and planted-size controls (796-797, 824, 848, 2069). In dry2-run.log the summary is 187/0/0 with exit 0.
- **The gate on both targets:** run.log 836-847 (`PASS host`, `PASS i686`, nine PASS lines, exit 0). The tests on both targets are at 1207, 1363, 1405, 1780, 1936 and 1978.
- **The core's budget unchanged:** 989560 - 533216 = 456344 (2070-2071).
- **Ruling A 8 and C 4:** the dry runs' figures (dry1 3807-3811, dry2 summary), the staged files' sha256 (3800-3806), and the zip at 50010 bytes with sha256 892627b2... (3825). The dry runs' zips are at dry1 3805 and dry2 3825.
- **Ruling B 4:** the parser is stated as not run, with the reason (3796).
- **Ruling C 4:** the logged run uses dry run 2's driver (run.log 15 shows sha256 5392049e..., equal to the word's `5392049e...`), in mode `run` (13), with the stage under `<work>` (3797).

A diff of dry2-run.log against run.log shows only the expected changes: the times, the mode, the free space, the test order, now-6's time-dependent value, and the zip's times and sha256.

**One process observation (not a missing line):** dry run 2 ended at 03:45:39Z (dry2-run.log tail). The logged run started at 03:46:36Z (run.log 2). Ruling C cites dry run 2's final sha256 (ee25ff57...), so it was written after that run ended. That leaves 57 seconds for planning to read a 3834-line log, rule, and hand over the word, and for the run to start. The word file's mtime is 03:46:34Z. Planning should confirm that its word came before the run started.

### 3. Does every number and quoted string in README-draft.md appear in a primary? **PARTLY: nearly all match, with the exceptions below**

Every sha256 matches. I recomputed run.log, both dry-run logs and gate-code1.log myself; the commit-file hashes are at run.log 131, 134 and 143; the drivers at run.log 15 and dry1 15; the staged files and zips are as cited. Every count matches: 343, 145, 27, 31, 387/317/68/0, 281/224/44/11, 137/79/47/9, 805, 384/1/0, 268/0/11, 126/0/9, 50010, 182/3, 187/0/0, and the times 03:46:36Z and 04:00:09Z.

What doesn't fully check out:
1. **Line 36, the design-note sha256 `797ac343edcc...ed57`:** the primaries only have the prefix `797ac343...` (spec line 224). The full hash isn't verifiable here.
2. **Lines 93-95, the stage path:** "In the log, `<work>` is `<corpus>/work`" is false under the log's own roots. The log has `<corpus>` = `<home>/emend-testing/corpus` and `<work>` = `<home>/emend-testing/work` (run.log 9-10), so `<work>` is a sibling of the log's `<corpus>`, not inside it. The sentence only holds if `<corpus>` means emend-testing, as the spec uses it. Suggested wording: "`<work>` is `<home>/emend-testing/work` (run.log 10), the spec's `<corpus>/work`."
3. **Line 135, `CHAR(200)`:** this formula appears in no primary. The log only shows `char-5 CHAR` with the value "È" (2409). "as in specs/0069 P4's record" (line 136) is also unverifiable here.
4. **Line 19, "12 tests":** correct. The diff adds 12 `#[test]` items.
5. **Line 37, "the gate at 6a11143 alone":** gate-code1.log has only nine PASS lines and the exit status, with no commit id. It shows nothing about which commit it ran at.
6. **Line 133, "as no zip program is installed":** supported by the driver comment at run.log 63 ("There is no zip program here").

Line-number citations: all fall within the right section. A few point at the check line rather than the value line:
- **Line 81:** the sumsq-1 values 25.0 and 26.0 are at **3546**; 3555 is the check line.
- **Line 70:** irr-18's values are at **2591**, and at 2549 in the full listing; 2590 is the heading.
- **Line 71:** npv-9's difference line is at **2619**; 2620 is the control.
- **Line 92:** the stage section starts at **3797**, not 3807.
- **Line 57:** "P2's" is ambiguous in a 0071 record, where P2 is the maintainer's check. It should say "specs/0070 P2's (m12p3-p2)", as run.log 2121-2124 does.

Everything else cited is correct: 782-785, 846-847, the test lines, 2070-2071, 2119-2126, the table's lines, 2136/2310, 3433, 3443-3444, 3780, 3785-3789, 3793, 3796, 3800-3806, 3825, 3827-3834, dry1 1386/1959/2572-2573, and 2409.
