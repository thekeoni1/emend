# specs/0069 P1: independent check 1

A fresh subagent was given only these files, in a directory outside the
repository, and none of the conversation:
- the spec at 616fbb5 (spec.md);
- planning's ruling B, the file planning gave (ruling-b.md);
- the diff 4fbb582..27da055 (diff.patch);
- the design note;
- the logged run's and dry run 1's logs, and the driver;
- the draft of this record's README.

It was asked the three questions of CLAUDE.md's independent check. Its
answer follows verbatim. The sha256 of the answer text, from the line
after the rule below to the end, is 4ec7c951356b0a05cb5f92de7ff30a6beb571c57ae8b3c64d64929f1c4e41b63.

---
**Answers of the independent check (specs/0069 P1, diff 4fbb582..27da055)**

Primaries read, all in the check directory, with sha256 recomputed: spec.md (64685da2..., the hash the driver checks for 616fbb5), ruling-b.md (e41e950b...), design-note.md (48bb4998...), diff.patch, run.log (3e584350...), dry1-run.log (7e252a8e...) and m12p2-p1-run.sh (ae52ceed...). Nothing was changed.

---

**1. Does the diff do what the spec, ruling A and the note (as ruling A changed it) say, and nothing else?**

PARTLY. Every rule and every ruling A item is implemented as written. I found no panic, no usize underflow, no allocation driven by a count and no wrong length unit. The one reservation is A 3's cost: the per-start re-run that made SEARCH quadratic is gone, but a cost of (text length) x (pattern length) remains, and with a long pattern that is quadratic. The details follow.

**Files touched.** The diff touches eight files under crates/emend-calc/src and the spec. The spec hunk starts at diff.patch 1066 and belongs to doc commit 616fbb5.
- Nothing under crates/emend changes, and no manifest or lock file changes. run.log 495-496 confirms this from 11d5812.
- eval.rs gets two changes, both needed:
  - the new Class variant (diff 5-41);
  - `cut_to_cell` made `pub(crate)` so CONCATENATE can share `&`'s cut (diff 43-50).
- criteria.rs gets `Fold`, `fold_one`, `pattern_by` and `wildcard_prefix` (diff 56-148).
- dates/tests.rs, functions/tests.rs and eval/tests.rs change only the length asserts and comments for the 18th class and the 111 functions (diff 150-315). They had to change.
- There is no `unsafe`. run.log 497-499 shows one mention, the forbid.

**The 14 functions (text.rs, diff 415-541 and 554-708):**
- **CONCATENATE** (diff 434-436): joins `to_text` of each argument, then `cut_to_cell`, the cut `&` uses. Matches A 5. The 255-argument limit is at diff 191.
  - The whole join is built before the cut, so at most 255 x 32767 units. That is bounded by the argument limit, not by a count.
- **RIGHT** (437-446): a count below 0 gives `#VALUE!`. `take(count, len)` caps the count at the length, so `len - take` cannot underflow, and 1E308 costs nothing.
- **MID** (447-457): a start below 1 or a count below 0 gives `#VALUE!`, so 0.5 truncates to 0 and gives `#VALUE!`. `from = take(start-1, len)` and `to = from + take(count, len-from)` stay in range. A start past the length gives the empty text.
- **FIND and SEARCH** (458-465 and `position` at 590-639). Positions count characters (A 1). For SEARCH, `within` and the pattern are both folded by `fold_one`, so each character keeps one position.
  - A 4: with an empty `find`, the result is `start` when 1 <= start <= n+1, else `#VALUE!` (diff 597-598). Two empty texts give 1, start 4 in "abc" gives 4, start 5 gives `#VALUE!`.
  - A non-empty `find` with start > n gives `#VALUE!`, as the documentation says.
  - FIND uses `str::find` on a `String` needle (diff 605-608), which is a linear search.
- **SUBSTITUTE** (466-474 and 642-679):
  - An instance below 1 gives `#VALUE!`, checked first, so -1E308 gives `#VALUE!`. An empty `old` gives the text.
  - An instance above `text.len()` (bytes) becomes `nth(usize::MAX)`: a walk over the matches with no allocation. Otherwise `i as usize - 1`, which cannot underflow because i >= 1.
  - The length uses UTF-16 units. `found.len() * old_units` is at most the text's units because matches do not overlap, so there is no underflow. The check comes before the text is built (A 5).
- **REPLACE** (475-497): the same guards as MID. The total is computed in UTF-16 units before the text is built. A start past the length appends `new`.
- **REPT** (498-511):
  - A count below 0 gives `#VALUE!`. `count * each > MAX_TEXT` is computed in f64 before `repeat`, so 1E308 gives `#VALUE!` with no allocation.
  - An empty text gives the empty text at any count that is not negative. `count as usize` is at most 32767 when it is reached.
- **EXACT** (512): compares the two texts as `&` writes them.
- **PROPER** (685-707): Unicode's Alphabetic property is the letter test. Upper case uses `upper_one`, lower case uses `to_lowercase`.
- **CHAR** (514-524): outside 1 to 255 gives `#VALUE!`, 128 to 255 is refused as `CodePageNotRead`, and 1 to 127 casts through `u8`. 65.9 truncates to 65.
- **CODE** (525-529): the empty text gives `#VALUE!`, a first character above U+007F is refused.
  - Minor: a first character U+0000 gives 0. The module doc (diff 371-372) and the note (line 236) say the range is U+0001 to U+007F. CHAR cannot produce U+0000, so the case is near unreachable, but the doc and the code disagree.
- **CLEAN** (530-535): removes the characters below 32.
- **T** (536-539): a text as it is, any other value the empty text. An error argument is caught by `apply`'s existing scan; tests T(A5) and T(1/0) (diff 1014-1015).

**Ruling A items:**
- **A 1 (counting): YES.** Characters are counted throughout. The stale `left` comment is corrected (diff 543-552).
- **A 2 (new class last, no key moved): YES.**
  - `ALL` grows to 18 with `CodePageNotRead` after `NameArea` (diff 27-33). Ruling B 1 reads "after `cycle`" as the end of the list.
  - The 17 existing keys are unchanged in the test (diff 301-310). The class is refused at the call's position (diff 1028-1030).
  - Unverified from the diff: the enum declares the variant right after `Cycle` (diff 9-12), while `NameArea` is declared elsewhere in the enum, outside the hunk. This only matters if any code indexes counts by discriminant rather than by `ALL`. run.log 1630-1640 shows the counts still byte-equal and the new key at 0, so nothing visible broke.
- **A 3 (SEARCH): PARTLY.**
  - `pattern` keeps its signature and calls `pattern_by(text, Fold::Full)`, whose per-character output is the old code's (diff 72-74 and 101-112). The test at diff 878 checks they are equal. `wildcard`, MATCH's code and their tests are not touched.
  - **Is "the first fixed-head match decides" correct? Yes.** Split the pattern as P = H R, where H holds the pieces before the first `*` and R, when not empty, begins with `*`.
    - H has a fixed length h. R's leading `*` absorbs any run, so "R matches a prefix from s+h" means "the rest of R after its `*` matches somewhere at or after s+h".
    - For a later start s' > s, s'+h > s+h, so that set of positions is a subset of the first one. If R fails at s, it fails at every s'.
    - Every start before s fails on H. So s+1 is the right answer when R succeeds at s, and `#VALUE!` is right when it fails.
    - The code does exactly this (diff 611-638), and the leading-`*` case (H empty, s = from) gives `SEARCH("*c","abc")` = 1, as the note chose.
  - **Is `wildcard_prefix` correct? Yes.** It is the usual back-to-the-last-`*` algorithm without the end anchor (diff 117-148). The segments between stars have fixed lengths, and with no end anchor the earliest place for each segment is always the best one, so returning only to the last `*` is complete.
    - No overrun: `chars[t]` is guarded by `t < chars.len()`, and `chars[s + fixed.len()..]` is in range because s <= n - h.
    - The `?` scan's range `from..n.saturating_sub(fixed.len() - 1)` keeps `s + i <= n - 1`, and `fixed.len() >= 1` on that branch.
  - **Is any search still quadratic? Yes, in the pattern's length.** The per-start re-running is gone, but two paths still cost (text length) x (pattern length), and both lengths can reach 32767:
    1. When the head holds a `?`, the head is tried at every start with up to h comparisons each (diff 619-626). Example: `SEARCH("?"&REPT("a",16383)&"b",REPT("a",32767))` costs about 16384 x 16384, roughly 2.7E8 comparisons.
    2. In `wildcard_prefix`, a long fixed segment after a `*` is retried at every position. Example: `SEARCH("*"&REPT("a",16383)&"b",REPT("a",32767))` has the same order of cost.
    - The code's comments say this honestly ("at most the text's length times the fixed pieces", diff 621-622 and 114-116), and the note stated the same bound (note line 161).
    - Ruling A 3's literal words, "must not cost the text's length squared", are met only for short patterns. The required test (several `*` against 32767 characters, diff 868-872) passes, but its patterns are 4 to 7 pieces long, so it does not exercise the long-pattern case.
    - This is bounded, there is no panic, and MATCH's existing `wildcard` has the same bound. Planning should decide whether it is acceptable.
- **A 4 (empty find): YES** (diff 597-598). Tests at diff 836-843 and 861-862.
- **A 5 (lengths, checked before building): YES** for REPT (502), SUBSTITUTE (664-669) and REPLACE (484-489). CONCATENATE is cut (434-436).
  - Minor: the SUBSTITUTE edge tests land at 32766 (allowed) and 32768 (`#VALUE!`), not at exactly 32767 (diff 920-926). REPT (962-966) and REPLACE (944-945) test both sides of 32767 exactly.
- **A 6 (other choices): YES.** They match the note's lines 165-290 and the limits at diff 191-207.
- **A 7 (added tests): YES.**
  - 1E308 and -1E308 for RIGHT (diff 754-755), MID start and count (769-772), FIND (790-791), SEARCH (864-865), SUBSTITUTE (910-911), REPLACE start and count (940-943), REPT (957-958) and CHAR (1022-1023).
  - CHAR(65.9) at 1013. MID with start 0.5 at 767, REPLACE with start 0.5 at 937.
  - Not tested: an empty find with -1E308. The code's `start >= 1.0` guard covers it.

Test count: text/tests.rs adds 13 test functions (diff 713-1064). With the carry's 2 that gives 268 + 15 = 283, which agrees with run.log 530 and 815.

---

**2. Do the logs contain every line the spec's acceptance and rulings A and B require?**

YES for everything listed. One item is shown only indirectly.

- **Commits:**
  - the chain, run.log 464-469 and 473-476; origin's main, 478-479;
  - the messages, 480; each doc commit's files and sha256s, 483-486 and 492-493;
  - the carry adds lines alone, 487-491; the code commit's eight files, 494;
  - the core untouched, 495-496; unsafe, 497-499; ASCII with no U+2014, 500; lib.rs's "52", 502-504.
- **Gate:** nine PASS lines at 507-515, exit 0 at 516, the count at 517, depends on emend alone at 522.
- **Tests:**
  - host: 283 (815, 817), 124 (950, 952), 31 (992, 994);
  - i686: 283 (1304, 1306), 124 (1439, 1441), 31 (1481, 1483);
  - module counts at 995-1012 and 1484-1501, which sum to 283.
- **Budget:** run.log 1572-1573: 989560 - 533216 = 456344, unchanged.
- **Counts over the 39:**
  - 39 workbooks at 1613; the figures at 1614-1615;
  - the record's rows at 1617-1618 and 1619; equality at 1621-1622;
  - the base's sha at 1625; the line diff, exit 0, at 1639-1640.
- **The 118 new lines:** 1628-1629. The new class's six lines are printed at 1631-1636 (all 0) and checked at 1637. "0 or unproven" at 1638.
- **Summary:** 99, 0 and 0 at 1645-1647; exit 0 at 1651; no home path at 1652. Dry run 1645-1652 is the same.
- **The function count, 111 (ruling A 8):** no log line prints the number. It is shown only through the test `the_functions_are_found_in_any_case_with_their_limits` passing (run.log 608 and 1093), and that test asserts `FUNCTIONS.len() == 111` (diff 278). This is indirect, but it rests on a primary.
- **Note:** the 112 function lines of the 14 are counted and checked (1628-1638) but not printed. Neither ruling asks for them to be printed. All being 0 or unproven means the corpus never calls any of the 14, so the corpus run proves no regression and says nothing about whether the 14 are correct.

---

**3. Does every number and quoted string in README.md appear in a primary?**

PARTLY. All hashes, figures and line references check out, except the three items below.

Checked and correct:
- README 5: e41e950b matches ruling-b.md's sha256.
- README 34-37: all four sha256s are exact.
- README 16-17: 463-469 (the command at 463 and six commits at 464-469), 473-476 and 479.
- README 27: lines 11 and 13.
- README 45-48: dry1-run.log 2, 1648 and 1645-1652, with times 12:49:59Z and 13:02:54Z.
- README 53-56: run.log 2, 1648, 1651, 1645-1649 and 1652, with times 13:03:49Z and 13:16:43Z.
- README 58-69: 463-504, 470, 472, 473-476, 479, 480, 483-486, 492-493, 487, 491, 494, 496, 499, 500 and 504.
- README 70-71: 516-517 and 522.
- README 73-75: 817, 952, 994, 1306, 1441 and 1483.
- README 79-80: the figures at 1572-1573.
- README 82-89: 1613, 1614-1615, 1621-1622, 1628-1629, 1638 and 1640.
- README 90-92: 1630-1637, with the six keys as printed.
- README 94-96: the test name exists at run.log 608 and 1093, and the assert is at diff 278.

Wrong or unsupported:
1. **README 98-99** says the logged log's lines match dry run 1's apart from times, free space and timings. That is true only as a multiset. A plain `diff dry1-run.log run.log` shows many more differences, because the order of the test result lines differs (parallel test output, for example around run.log 531-555), and so do two `Compiling` lines. Suggested wording: "apart from times, free space and timings, and the order of the test and Compiling lines".
2. **README 76-78** says "and the rest unchanged". No primary given to the check shows the module counts before this phase, so "unchanged" cannot be verified here. The diff does show no test functions added outside text/tests.rs, which agrees with it.
3. **README 41** says the driver was made from records/logs/m12p1-p1/m12p1-p1-run.sh. The only primary for this is the driver's own header (script lines 2-4). That file was not given to the check, so the claim cannot be verified here.