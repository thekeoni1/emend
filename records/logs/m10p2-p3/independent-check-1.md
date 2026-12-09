## 1. Does the diff do what the spec says, and nothing else?

**PARTLY.** Every ruling is carried out, and no library change goes beyond the rulings. One tool deviation is disclosed but goes further than ruling I 2's text allows, and one of the keys it adds does not test what its name and the README say.

- **G 1.** `package.rs` diff lines 132-145 drop the `dropping.is_none()` guard. `count_unshared` is the only place that counts, at `package.rs:23534`, so nothing is counted twice.
- **G 2.** The tests are at diff lines 197-309:
  - chart parts and pivot caches, counting (1,1) and then (0,0);
  - a group the shift unshares, repair on;
  - a group whose master row is deleted;
  - a member that carries its own text, both kept shared and unshared.

  The fifth item (a sheet passed through byte-identical) is covered by an existing test, as dcbec14's message says.
- **G 3, G 4, G 5.** These are documented in the `package.rs` doc (diff lines 78-117). The `&#13;` claim matches `repaired_text` at `package/repair.rs:109-113`.
- **H 1.**
  - The rule is at diff lines 324-336 (`refs/repair.rs`): `new[lo]==1 && new[hi]==limit` returns `Unchanged`.
  - Four earlier expectations change from cut to unchanged (diff lines 341-376).
  - A new test runs on both axes, with an insertion and a deletion, with and without `$`, and checks one-short-of-whole controls (diff lines 383-436).
- **H 2 to H 4, H 6.** These are in `lo.rs` and `run.sh`. `run.sh` writes the output of `podman rm` to `$log.rm` (diff lines 754-757). The protection lift is in `Repair.xba` (diff lines 683-686).
- **I 1 and I 2.** These are in commit D, which changes `lo.rs` alone (gate.log line 1002).
- **Not in I 2 as written:** two extra keys, `cause_lo_rule_emend_rule_no_formula` and `cause_lo_cell_emend_boolean`. The README (draft lines 250-256) says they were "added under ruling I 2's allowance". I 2 (spec lines 584-597) contains no such allowance. Ruling J 2 accepts the causes behind them, as relayed, so they are accepted after the fact rather than allowed in advance.
- **Defect in the rule key.** `cause_lo_rule_emend_rule_no_formula` does not test "no formula in it":
  - `Shape.rules` records every `conditionalFormatting` and `dataValidation` element, whether it holds a formula or not (`tools/ref-survey/src/lo.rs:973-979`).
  - So the branch at `lo.rs:740-746` fires whenever emend has an element with the same sheet, kind and `sqref` and lacks that slot. That includes a slot greater than 0 that holds a reference while emend's slot 0 exists.
  - It also makes `cause_lo_rule_neither` unreachable (`lo.rs:747-753`). Any emend `Rule` place with the same sheet, kind and `sqref` implies that `Shape.rules` holds the triple, which the branch before has already caught.
  - The key's name, its code comment and the README's description therefore overstate what the 462/468 show: "same rule element present on emend's side", not "with no formula".
- **Other changes are in scope.** `round_trip.rs` only gains `pub(crate)` (diff lines 2134-2178). `main.rs` gains the dispatch. The README's first paragraph now reads "The core does not ...", in line with the amended definition. ROADMAP changes only in the doc commit. No manifest or `Cargo.lock` changes (gate.log line 1004).
- **Beyond "checked only for".** The comparison section also checks that emend and LibreOffice each wrote every edit, and that the corpus member set is right (gate.log lines 10546-10551, 10718). These are checks on the sample's integrity, not on its differences. They go beyond the letter of P3's "checked only for", but they do not test findings.

## 2. Does gate.log contain every line the spec requires for P3?

**YES**, with one mislabelled line.

- **Doc commits by rule GN:** lines 837-853, with controls at lines 854-855.
- **Each code commit's file list:** lines 867 (A), 887 (B), 964 (C) and 1002 (D). Doc-comment-only checks at lines 942 and 979; whole-axis-only check at line 996.
- **Gate:** 9 PASS (line 1079).
- **Tests on both targets:**
  - 710 tests with `refs,rowcol` and 1310 with every feature (lines 1811, 3894, 3141, 5224);
  - the 28 named repair tests (lines 1812, 3142, 3895, 5225);
  - H 1's test (lines 1813, 3896);
  - the survey's 12 tests (lines 3165, 5248).

  "Ran exactly 710" counts the one ignored test: line 1800 reads "709 passed; 0 failed; 1 ignored".
- **Clippy and doc in four feature sets:** lines 5257-5291, plus clippy on the probes and the survey (lines 5292-5308).
- **msrv:** "PASS msrv 1.89" at line 9123. The check at line 9124 prints "545, 1305, 545, 1305", but the value it compares is `WANT_MSRV` with 1310 (line 101), and the msrv lines print 1310 (lines 7216, 9120). The label is stale. The README discloses this (draft lines 163-166).
- **Size:**
  - format probe 989480 (lines 9265, 9270);
  - budget 456264 (lines 9266, 9271);
  - the repair's cost printed as 37576 (line 9269).
- **Round trip on both axes with P2's checks:** lines 9819-9825 and 10362-10368. These cover whole, totals, none refused by the second write, refused alike, and harness confinement (lines 9834-9835, 10377-10378).
- **G 6's three items:**
  - an entry line in each per-file harness output (lines 9833, 10376), with controls at lines 10383-10386;
  - refused-alike with digits and a control (lines 9824, 10367), with controls at lines 10387-10390;
  - the kept outputs named in the header (line 12).
- **LibreOffice comparison:**
  - every member compared (line 13233);
  - every output opened, "opened 82 ok 82 fail 0 error 0" (lines 10722-10723);
  - texts compared above 0 (line 13234);
  - differences printed as counts, with line 13357 saying they "neither fail nor pass".
- **Privacy:** lines 13502 and 13505.
- **Tree clean:** at the start (line 834) and at the end (line 13513).

## 3. Does every number and quoted string in the two drafts appear in a primary?

**PARTLY.** Every gate.log line the README cites says what the README says it does. The 194 as-expected lines (47 of them controls) and 0 "no" lines check out by count. The comparison and round-trip tables match gate.log lines 13235-13346 and 9825/10368. The three output files are byte-equal to the gate.log spans at lines 9295, 9838 and 10726. Each sha256 in the files table matches the file. These do not appear in a primary, or disagree with one:

- **The amended commit (draft lines 20-25).** J 4 only says baacd4f was "accepted as disclosed". The details are in no primary: the "rustdoc link to a function compiled only under `cfg(test)`" cause, the grep-pipe explanation, and the rerun's "9 PASS".
- **Dry runs (draft lines 81-111):** not in any primary. This covers:
  - driver sha256 `4aa4b483...` and `674161aa...`;
  - "178 checks", "188 checks", and "47 controls" at d1 and d2;
  - "116 lines, 75 ... changed" and "101 lines, 60 ... changed";
  - "4 and 3 generated texts still counted as area shape";
  - the d1 examples `1:1048576`, `$A$1:$XFD$1048576` and `B:B`/`B1:B1048576` as observed output;
  - d3's "194 checks and 47 controls ... exit 0".

  Only "Dry d1/d2 ended all as expected" and d1's 559/558 are in the spec (spec lines 541-545, 578-582).
- **The shape reading (draft lines 263-266):** "2 ... and 7" is labelled as outside the log, as J 2 requires. But 2+7=9 matches neither 12 nor 6, and the draft does not say which edit it read or whether it counted validations or texts.
- **"under ruling I 2's allowance" (draft line 250):** not in the spec. See question 1.
- **"with no formula in it" (draft line 253):** disagrees with the code (`lo.rs:973-979`, `740-746`). See question 1.
- **The image's Basic library (draft line 64):** "holds only `Corpus.Convert`" is not in a primary. `run.sh` only shows a `Corpus` library element (diff line 744).
- **"byte for byte the P2 record's (the same sha256)" (draft lines 41-43):** true. Checked against `/home/dev/emend/records/logs/m10p2-p2/round-trip-*.txt`, which is in the repo but not in the listed primaries.
- **Size record:** 1103720, 1066272, and the files `size-m10p1-2026-12-09-e64878b.md` and `size-m10p2-2026-12-09-fdf4bea.md` are only in the repo's P2 and P1 size records, not in a listed primary. 37448 is in the spec (line 467). Every other figure matches gate.log:
  - lines 810, 832, 1004, 1029;
  - the build commands at lines 9128, 9167, 9195, 9223 and the size commands at lines 9144, 9172, 9200, 9228;
  - the `Total` lines at 9163, 9191, 9219, 9247 and the `.text` lines at 9149, 9177, 9205, 9233;
  - lines 9265-9272.

  32 and 96 follow from these figures. "Stripped" agrees with `strip = true` in the workspace `Cargo.toml` (repo, not a listed primary).
- **File table (draft line 31):** "commit B's and C's `package.rs` and `lib.rs` changes doc comment lines alone" is loose. C does not touch `lib.rs` (gate.log line 964, and febf7e5's stat).

## 4. Do the repository README and the crate docs describe the repair as the code and the rulings do?

**PARTLY.** All eight points are covered, and the README quotes each message exactly as the code has it (`package/repair.rs:25-44`). There are three gaps of precision.

- **What it repairs.** Cell formulas, rule formulas and defined names, plus a data table's `r1`/`r2` as references. This is in the README (diff lines 18-34), `lib.rs` (diff lines 65-69) and `package.rs` (diff lines 78-117). It matches.
  - **Gap 1:** the README says "A reference inside deleted rows or columns becomes `#REF!`" and leaves out "wholly", and that an area partly inside is cut (decision 2). `package.rs` states both correctly.
- **What it leaves as written.** The README and `package.rs` list charts, pivot caches, `extLst` rules, sheet-range and external-workbook qualifiers, and macro sheets. `package.rs` adds E 4's escaping, the B 1 off-grid refusal, the row-order refusal and G 3's `Override`-only lookup.
  - **Gap 2:** "`write_to_reporting` counts the first four" reads as including external-workbook references. `RepairReport` counts sheet-range references only (`package/repair.rs:74-76`), and counts `extLst` rules in the shifted sheet only (`count_x14`, `package/repair.rs:213-219`).
  - **Gap 3:** the Design section's `extLst` sparklines (spec line 115) are not named.
- **One-edit rule.** Quoted correctly in the README and `package.rs`, which also gives G 4.
- **Three refusal messages.** Quoted correctly in the README and `package.rs`.
- **ASCII case folding.** "without regard to ASCII case only" in both. This matches `eq_ignore_ascii_case` after `''` is undone (`refs/repair.rs:155-157`, `package/repair.rs:754`).
- **H 1.** Both say "rows 1 to 1048576, or columns A to XFD ... left as written". This matches `refs/repair.rs`, where the check applies to the area, whole-row and whole-column forms on the shifted axis.
- **H 5.** Both state that emend moves the formula to the new first cell, LibreOffice writes `#REF!`, and part 5's Excel check decides.
- **Excel not yet checked.** Both say so: the README's last sentence, and `package.rs` "Excel has not yet checked a workbook written with the repair on (Milestone 10, part 5)". `lib.rs` defers to the method's documentation, which is adequate.
