# Independent check 1 of specs/0070 P3

A fresh subagent was given only the files of a check directory. It was
given no part of the conversation, and it was told to read nothing else
and name no absolute path. It answered the three questions of
CLAUDE.md, "Independent check before reporting". Its answer follows
verbatim below the line. It held no HTML entity, so nothing was
substituted. The answer's sha256 is
3bf8b346c38e93b7c44d67702a6a5d31e220668cfd8fc9d7a48a9423a47e5971.

Its input files, with their sha256:

| File | sha256 |
|---|---|
| spec-0070.md (specs/0070 at 1479a59) | 47db08081e76c7b027c5dfec798a75cdab9d6fbfa6f9b53697d6ad3960b11290 |
| ruling-K-message.md (planning's word, as a file) | e34068e2b6debe80a704364ab94d206425cfed927e1a9eb2f866cebf15a8af60 |
| diff.patch (ac9a1e6..17b35c5, specs excluded) | 96129bf810478c53512599dd41e5e84dc8a28658078ed6ab422270224c49872b |
| diff-tags.patch (38cb7ce..17b35c5, which holds 1479a59 too) | 86166937058583a08709b9ed830114badd696b7d97e0f21076dc75aab3ef49d1 |
| README-draft.md | ba1baa0c8c54ee9fb91767e1417e854781abc49ebe77daa1e3815011ef98217a |
| run.log | f50a6c3e3944ef26d2751369207dbe6bbb8eb89907ccbcc110aa3ca077be31c4 |
| dry1-run.log | 02b92c287824313a36e166646a918365c85c16f481f545123180f6bec64fbbe4 |
| dry2-run.log | 7682a08877c765788e45f5d56cf094c79d212065b54efd7fd43cdedeef6a0c4f |
| gate.log | ef497ab9ae0379e4f27759d7b6579c18ac2b8b9748d17771d902d96440fae2c7 |
| gate-fail.log (as the gate wrote it) | 9ec01721569b49b18578605e771c32cc78df6d1047661e1ebf5666e50cbb543a |
| m12p3-p3-run-dry1.sh | 7c3c2458183e34e889a3ddff5f58bd120c6e58133e57f4a7eb2be1ef12bfea35 |
| m12p3-p3-run-dry2.sh | a434234be73a78fd677aac3d5c226f8eecdc9d983abefa732b5fb9b914ee18a8 |
| design-note.md | 84bc517f9f9e3d3214603052dce0d6204b2cb850a5f837995cc63690e13b0486 |

The README was changed after the check, at the points its question 3
names:

- the gate's line citation became 925-926;
- G 4 (b) is placed in specs/0070;
- the comment-line counts now say they include the tag line;
- J 7's note names its cases, dcount-11 to 13 and dcount-5 and 6;
- the unlogged sources are named as such;
- P2's gate sha256 is cited to records/logs/m12p3-p2/README.md;
- the design note's two departures are stated.

Its 2 (c) found an absolute path at line 6 of gate-fail.log. The
record's copy holds `<home>` in its place, and the README says so. Its
1 (b) is right: diff-tags.patch also held 1479a59's spec text, as the
table above now says.

---

# Independent check: specs/0070 P3 (17b35c5)

I read only the files in the check directory. Line numbers are those files' own. I computed each sha256 with sha256sum over the file in the directory.

## 1. Does the diff do what the spec says (H 2, I, J 4, J 8, with K 2) and nothing else?

**YES**, with the notes below.

**Ruling H 2 (diff.patch 1-111):**
- `conditions` now reads every criteria row and keeps the first refusal: by row, because `get_or_insert` keeps the first, and by column, because of the `break` (diff.patch 340-352).
- On an empty row it returns `Conditions::All` from wherever that row stands (diff.patch 353-355).
- The kept refusal is raised only after the loop, when no row was without a condition (diff.patch 358-361).
- The area past its rows in use is left as it was. The doc paragraph is marked `[C]` (diff.patch 8-14).
- One test, `a_row_with_no_condition_takes_every_record_in_either_order` (diff.patch 81-108), covers what H 2 asks for: both orders give 6, the case with no empty row stays refused computed_criterion, and the area past its rows in use gives 6. It also adds a date-text pair, which H 2 names among the refusals. That is within scope.

**Ruling I:**
- I 3, the block form: it is in the cases module alone, cases.rs and cases/tests.rs (diff.patch 271-748).
- I 3 a: the test computes the greatest row any case's row, second row or block writes, and asserts that dcount-10 and dcount-13 name rows past it (diff.patch 718-746).
- I 3 b: `the_file_of_specs_0069_reads_as_before` is added (diff.patch 477-493). 0068's file is covered by a test the diff does not add, `the_file_of_specs_0068_reads_as_before`, which passes in run.log 1399. The workbook sha256 comparison is in the driver (run.log 2184-2194).
- I 4: the test asserts ten untagged `ROUND(...,12)` twins, five IRR and five RATE (diff.patch 703-713). No case is rounded in place of being compared.
- I 6: the work is in two commits (run.log 791-792).

**Ruling J 4 and J 8 (diff-tags.patch 80-198, run.log 813-850):** I compared the 15 removed and 15 added case lines field by field.
- Exactly 14 lines change in field 5 alone, each from `-` to the tag of J 4's table: pv-1, pv-4, fv-1, npv-1, npv-2, ipmt-2, irr-1 and rate-1 get LO-precision; pv-6 gets LO-error-order; ipmt-3 and ppmt-4 get LO-error-kind; npv-3 and dmin-3 get LO-boolean-cell; npv-8 gets LO-direct-argument.
- dcount-2 changes in field 3 alone, from `#9.1` to `#3.1`. Row 1 of its block has column 9 empty and column 3 "Qty".
- The tag line gains exactly the five LO- tags.
- 10 comment lines are removed and 11 added. These counts include the old and new tag lines.

**K 2:** J 8 says "one commit to the cases file alone", and the tags commit also changes cases/tests.rs. K 2 accepts this. The test change is the `RULING_J_CAUSES` const and the relaxed assert (diff-tags.patch 200-235), nothing more.

**Notes:**
- (a) The header comment prose was rewritten and rewrapped (diff-tags.patch 85-115). J 8 does not ask for that. It follows from the old sentence becoming false, and K 1's "21 comment lines" accepts it.
- (b) diff-tags.patch is described as "the tags commit alone (38cb7ce..17b35c5)", but that range spans two commits. Its lines 1-79 are planning's doc commit 1479a59, the ruling J text of spec-0070.md 581-650. It is not code, but the file is not what its description says.
- (c) The case file has 134 cases. Design note section 2 planned 131 (NPV 10, IRR 16, RATE 16); the file has 11, 17 and 17. Ruling J read 134 without comment.
- (d) Design note section 3 planned `E5-irr-text` as both `IRR("x")` and `IRR(TRUE)`. Only `IRR("x")` is planted (irr-17).

## 2. Do the logs contain every line the spec and ruling K require?

**YES.** All in run.log:

| Item | run.log lines | What the lines show |
|---|---|---|
| Table by function | 2353-2366 | 13 rows; I summed them to 134 read, 79 agree, 46 differ, 9 refused |
| Agree, differ, refused, split tagged and untagged | 2391, 2394 | agree 79 (27 tagged, 52 untagged), differ 46 (46, 0), refused 9 (9, 0); 2394 checks them against J 8 |
| The twins | 2455-2478 | Ten pairs, each twin agrees and its direct case differs; 2476 is the check, 2477-2478 the two controls |
| The two sizes | 2824-2825 | 329936 beside 312200 (change 17736) and 478428 beside 460964 (change 17464); I checked the arithmetic |
| The budget | 2125-2126 | 989560 - 533216 = 456344, unchanged |
| Tests on the host | 1286, 1430, 1472 | 343, 133, 31 |
| Tests on i686-unknown-linux-musl | 1847, 1991, 2033 | 343, 133, 31 |
| Counts over the 39 | 2147, 2167-2168, 2174-2175, 2181 | Equal to the record's rows, and equal to P2's logged output byte for byte |
| Earlier files' workbooks (I 3 b) | 2186-2194 | 0069's 73b15d3b...; P4's log holds none of 0068's, which is said; 0068's 6da751d4... compared with specs/0068 P3's log |
| 0 FINDING | 2830 | |
| Exit 0 | 2834 | |
| 0 home paths | 2835 | |

dry2-run.log differs from run.log only in timestamps, free space and test order (diff of the two files).

Notes:
- (a) The P3 section of the spec asks that "no workbook calls one of the 13, by the record". No command checks this directly. Line 2181 asserts it only in a parenthetical, and only for the five database functions. The byte-equal `--whole` output and the equal counts imply it.
- (b) Line 2395 ("a case tagged with a cause in LibreOffice that agrees: 0") prints a note, not a check. The driver does raise a FINDING if the count is not 0 (m12p3-p3-run-dry2.sh 534).
- (c) **Privacy: gate-fail.log line 6 holds an absolute home-directory path.** It is in the cargo "Documenting calc-survey" line. Every other file in the directory has 0 such lines (grep). The README lists gate-fail.log as a record file, so it would fail the privacy scan unless that path is replaced before the commit.

## 3. Does every number and quoted string in README-draft.md appear in a primary?

**PARTLY.** Every sha256 in the Files table (README-draft.md 107-114) equals sha256sum of the file in the directory. The table by function, the totals, all 55 tagged lines grouped by tag (README 217-270, against run.log 2397-2451), the twins, the sizes and changes, the budget, the test counts, the dates and times, and the dry-run figures all match. I could not find the following, or found them wrong.

**Not found in any primary:**
- README 50-52: the quote "13 comment lines change" from the stop report after dry run 2. No file in the directory holds the stop report.
- README 120-121: "the sha256 of P2's gate.log too". README 117-119: that every passing gate (before bf48dee, the second before 38cb7ce, before 17b35c5) printed the same bytes. Only one gate.log is present. Its sha256 ef497ab9... is confirmed; the claims about the other gates and P2's file are not.
- README 128-131: that a run of the generated workbook against itself showed rate-14's value, and that RATE(3,100,100) is "P1's case with no root". The change from RATE(3,-100,1000) (design-note.md 114) to RATE(3,100,100) (diff.patch 205) is confirmed.
- README 312-314: "its last assertion, `Base,1,Crit` over names of sheet H". The test `the_array_places` exists and passes (run.log 1004, 1595), but its body is in no file here.
- README 53-54: that the test takes the form "specs/0069's test has after its ruling K". K 1 says "in 0069's form", but 0069's test is not here.

**Wrong or imprecise:**
- README 310: "(`specs/0069` G 4 (b), ...)" is wrong. G 4 (b) is specs/0070's own planning ruling G item 4 note (b), "a defined name in an array place names its sheet" (spec-0070.md 472-475). design-note.md 167 says "as specs/0069's three were: G 4 (b)", which compares with 0069 but does not place G 4 in it.
- README 156: "The gate exits 0 with PASS on its nine steps (line 926)". Line 926 is the nine-PASS check; "the gate exits 0" is line 925. The citation should be 925-926.
- README 49-52: "rewrapped: 10 comment lines removed and 11 added, 21 in all" is right in total. But the 10 and 11 include the old and new tag lines, which README 47-48 lists as a separate change, so the reader may count the tag line twice.
- README 328-329: "the criteria header that is no field (H2-row-order and F3-computed: 6 or refused beside #VALUE!)". Two cases under those tags are not "6 or refused beside #VALUE!":
  - dcount-7 (F3-computed) is 3.0 / #VALUE! (run.log 2441).
  - dcount-14 (H2-row-order) is 6.0 / 0.0, and its header "Date" is a field (run.log 2448, diff.patch 238).

  J 7's own words (spec-0070.md 641-643) name no tags. Naming the tags makes the claim wider than the values support.

**Correct line citations** (the rest, each confirmed):
- run.log: 2, 11, 13, 770-776, 777, 780, 786-795, 848, 850, 892-913, 931, 1286, 1430, 1472, 1478, 1847, 1991, 2033, 2039, 2125-2126, 2147, 2167-2168, 2174-2175, 2181, 2188, 2193, 2194, 2208, 2319-2321, 2351, 2353-2366, 2391, 2394, 2395, 2397-2451, 2455-2476, 2824-2825, 2828-2831, 2834, 2835.
- dry1-run.log: 2, 2257, 2304-2318, 2694-2697, 2700.
- dry2-run.log: 2, 11, 13, 2828-2831, 2834.
- gate-fail.log: 5.
- design-note.md: 167.

**Disclosed deviation:** README 93-94 says the dry-run-2 driver "went beyond J 8's words". The driver diff confirms it: the chain gains two commits, the tags-commit checks are added, and a cause-tagged case that agrees becomes a FINDING again (m12p3-p3-run-dry1.sh against m12p3-p3-run-dry2.sh). J 8 allowed changes "only where the file's hash and counts need it". K 3 then gave the word for this driver.