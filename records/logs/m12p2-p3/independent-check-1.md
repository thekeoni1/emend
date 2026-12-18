# Independent check 1: specs/0069 P3

A fresh subagent, given only the files below (in <phase>/check) and not the conversation, answered the three questions of CLAUDE.md's independent check. Its answer follows verbatim, after the line of dashes. The completion notice showed two characters of the answer as HTML entities (`&lt;` and `&gt;`, in its line on `whole.fn.<F>.read > 0`); they are given here as the characters `<` and `>`, and the sha256 is of this text. The answer text's sha256 is 5bcef584fd7f66d0fcd17beacf5e67cc0ffd1961e257f8caba953b0e564fac80.

Files it got:
- ruling-H.md, sha256 2960be8382833cf5a4ff2c481239547b251285d5c395f8563e1ea6a8ab777e01
- spec-0069.md, sha256 4d4bdaebbf1ba6809f1af736fa0b0acb224ce36c4a629c1728d9a98c4406152f
- diff-9f8e11a..5e4c0a0.patch, sha256 8c3800bb2a1a7c26283aa54cc63bbb663c4deb91ee485b14b3509893c7f71e19
- commit-messages.txt, sha256 a7f8cad7917274d600d60e63f12f319e873bd38883b4b67afe998862d4d6e490
- README-draft.md, sha256 8e59dd6f06b63d67ac20e4060ab6ae8673b0e8d86c3769e90f0553ac6d673220
- run.log, sha256 c8b5f1e47abaa5022454d3a860682e3198100f0bd0931673c882fc22ca746e69
- dry1-run.log, sha256 86868e19a2be50b6c600e20f68ff887b35905e75b635a90b80c4654ccbde22fc
- gate-before-commit.log, sha256 ef497ab9ae0379e4f27759d7b6579c18ac2b8b9748d17771d902d96440fae2c7

---

**Independent check: M12 part 2 P3 (`specs/0069` "Lookup (P3)", rulings G and H)**

**1. PARTLY.** The diff carries out ruling G. I found no change that was not asked for. Some assertions are weaker than the rulings' wording.

What is there:
- **The five functions are present.** They are at patch 286-297, 460-475 and 529-808. `HLOOKUP` shares `VLOOKUP`'s code through `table_lookup(across)` (448-527). No existing line of `lookup/tests.rs` changes: the hunk at 815 only appends, so "VLOOKUP's tests do not change" holds.
- **The array places match the note.** They are at patch 207-218, with test `the_array_places_of_the_p3_functions` (951-964).
- **`ADDRESS` quoting is rewritten over `emend::refs::spans`, and the core is untouched.** The code is at patch 726-788; run.log 622 confirms the core is untouched. Test 1025-1062 covers 16 quoting cases plus the R1C1 and non-text forms. Whether these are "each quoting case the note lists" cannot be checked: the design note is not among my files.
- **`INDIRECT` follows rulings G 2 to G 4.**
  - The parser plus `evaluate_item` split is at patch 53-87; `evaluate` behaves as before.
  - A name that calls `INDIRECT` is refused as `name` (`Names::calls`, 1233-1273; tested at 1183).
  - A structured reference is read as written: `T[N]` is given and `U[x]` is refused as `table` (1112, 1185).
  - Another workbook takes the written path (1197-1212).
  - A table's bare name is stated in the doc (patch 683-685) and in a test (1111, 1113-1114).
  - The new class is appended last at index 18 (patch 17-43, 1180-1181, 1296-1310).
  - A sheet the caller does not hold is refused as `cell_refused` (1208-1211).
- **Recalculation follows G 5.** `INDIRECT` moves from `READS_OUTSIDE` to `RECALCULATED` (1383-1402). The module doc is at 1370-1381. The stale line on `feed_all` is corrected (1404-1426). The three named tests are at 1485-1557. `docs/calculation.md` is untouched, as G 7 says.
- **Commit message claims are backed by tests.**
  - 5e4c0a0's list of `a1` cases is all tested: FALSE, 0, empty, a text, 1E308, -1E308 and an error (1146-1177).
  - 1b5fa95's BAHTTEXT claim is at 349-350.
  - The test counts fit: 8 new tests in 1b5fa95 (301) and 3 + 3 in 5e4c0a0 (307).

Weaknesses:
- **(a) One test accepts either outcome.** In `a_formula_calling_indirect_is_fed_by_every_edit` (patch 1513-1517), K5 passes whether it is computed (13) or refused. It does not pin behaviour. J5 alone carries "fed through INDIRECT".
- **(b) The tests do not tell `order` apart from other refusals.** The "refused as order" tests (1537, 1556) assert `Refused::CellRefused`. Any `cell_refused` would pass them.
- **(c) A borderline case under G 3.** `INDIRECT("NOPE")` gives `#REF!` (1135; doc at 680-682) because it is "a name the caller does not give". G 3 allows `#REF!` only where Excel gives it for every workbook. That holds only if "not given" always means "not defined by the workbook". Planning should confirm this. G 3's last bullet mentions this case without settling it.
- **(d) Cosmetic.** Doc lines are reflowed past the usual width at patch 670-671, 722-723 and 1420.
- **(e) The driver's header miscounts.** It says "P3's four commits" (run.log 19) but lists five. run.log 629 says five. The driver is not in the diff.

**2. YES.** The logs have every line the spec and rulings ask for:
- 128 functions and 19 classes: run.log 634; the declarations at 90-93 of the filtered output.
- Tests on the host: emend-calc 307, calc-survey 124, ref-survey 31 at run.log 974, 1109 and 1151.
- The same on i686-unknown-linux-musl at 1487, 1622 and 1664. By module at 1152-1169 and 1665-1682.
- The core's budget: 456344, unchanged, at 1753-1754.
- Ruling G 6:
  - 48 lines for the six (1808-1858), each 0 or unproven;
  - no workbook line of the six (1859);
  - the new class's 6 lines, each 0 (1862-1868);
  - workbooks that call one of the six: 0 (1869);
  - changed lines: 0 (1870);
  - the rest equals P2's output byte for byte (1874);
  - controls at 1875-1881.
- Totals: 115, 0 and 0 at 1883-1885, with exit 0 at 1889, as ruling H 5 requires.
- The driver's sha256 is c4d2f094... in both logs (line 13).
- dry1-run.log's sha256 is 86868e19..., as ruling H states.
- The run is at 5e4c0a0 (run.log 11).

One caveat: "a workbook that calls one of the six" is measured by `whole.fn.<F>.read > 0` (1869), which stands in for "calls". Zero changed lines are consistent with it.

**3. PARTLY.** Every line number I checked in README-draft.md matches run.log or dry1-run.log, and every sha256 I could compute matches: run.log c8b5f1e4..., dry1-run.log 86868e19..., ruling-H.md 2960be8382... The one dry-run vs logged difference I found besides those the README names is test durations on the `test result` lines, which falls under the README's "test timings". The figures 1640/1633/3/2/2/0 and 263528/263043/175/277/3/30, "6 x 7", 989560, 533216, both time spans and the driver's lines 2-4 all appear in a primary.

Items I could not find in a primary, or found only as derived:
- **README 39:** the design note's full sha256 `7f1e4413681a0053...eb0d`. Only the prefix `7f1e4413...` is in a primary (spec line 486). The full hash is unverified.
- **README 63-64:** "the fifteen commits" is not stated anywhere; I derived it. It is correct: run.log 588-602 is 15 parent checks covering 953ca91 to 5e4c0a0.
- **README 85-86:** "14 new tests: eight ... at 1b5fa95, ... three ... at 5e4c0a0". The patch is combined, so the split by commit is inferred. It is consistent with the messages' 301 and 307, and the total of 14 matches the diff.
- **README 84:** "eval::lookup 22 and recalc 28". The figures are in the log (1159, 1168). That these modules hold the new tests is inferred: their counts before this phase are not in my files.

No figure is wrong.
