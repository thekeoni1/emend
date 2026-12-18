# Independent check 1: specs/0069 P4

A fresh subagent, given only the files below (in <phase>/check) and not the conversation, answered the three questions of CLAUDE.md's independent check. Its answer follows verbatim, after the line of dashes. The completion notice showed two characters of the answer as HTML entities (`&lt;` and `&gt;`, in `RUN_DIR=<run>` and in `<`/`>` lines); they are given here as the characters `<` and `>`, and the sha256 is of this text. The answer text's sha256 is 54a4c553e9d25805a7f017f9b9e2c944f53135d367ecf07eb0b6f25dce4d589d.

Files it got:
- README-draft.md, sha256 ca3bf91c9268f8e658b8bd70924e558e7baf256dd9c996d6924cf6ff31e6883c
- commit-messages.txt, sha256 077f6e9e14e8aa572f9260b6a4d25932df670990cd869a6923767c2dc595e689
- compare.txt, sha256 00290b4fe51213c12a1bdb43143a81e6c392ae23210d0a114a9880d774f21b63
- diff-f889914..95f27a9.patch, sha256 f80de96858738fa04901982f789f89f2e9c586851251719696184f5981ac896b
- dry1-run.log, sha256 3a41c4507f4293eee18d270eea14d7d5a16a15a95596e05b9fe0834cca971f09
- dry2-run.log, sha256 965cf7b6bb67bf51ccaebb2b2eac0e4113469caa942517a1f48c9c5ffd2632b3
- gate-before-25afd09.log, sha256 ef497ab9ae0379e4f27759d7b6579c18ac2b8b9748d17771d902d96440fae2c7
- gate-before-95f27a9.log, sha256 ef497ab9ae0379e4f27759d7b6579c18ac2b8b9748d17771d902d96440fae2c7
- ruling-K.md, sha256 b4d1b890f3a5a576e9be412bbd8365e0af81d40d918f0565dc17c1db7a103c57
- ruling-L.md, sha256 f5a721a685f44d37971dad4ff951a666dc4ecad2ef8b4f3de75da6b37cb06111
- run.log, sha256 257ca7c1e1f9afb83d6a19ce39981cdb6150c72c95ac68fdb785e616eee1f3eb
- spec-0069.md, sha256 90d5d01a93bb1e4c514f59c0971f5d91358b92e015b058bce03edea33565ac79

---

1. **PARTLY.** The code and case-file changes do what rulings J and K 6 ask, and I found nothing extra in the product. Several points cannot be checked from the patch alone.
   - **Three tool changes (J 3), cases module only.** The patch touches only `tools/calc-survey/src/cases.rs` and `cases/tests.rs`, plus the case file and the spec (patch 1, 114, 414, 835). run.log 806 confirms nothing under crates or tools changed from 557cf92 except the carry's four files and 25afd09's three.
     - Fixed date: the `NOW` constant (patch ~503-515), the second no-date recalculation for `D11-now-no-date` (`computed`, ~716-737), and the `summary date` line (~781-788).
     - Escape: `unescape` (~529-556). It also accepts `\\` and refuses any other backslash. Ruling J 3 names only the escape, but the commit message (commit-messages.txt) states the `\\` addition.
     - Second row: `;`, `@1` to `@9`, `SECOND_ROW = 10000` (~496, 618-646, 657-668, 690-704).
     - Additions beyond J 3: a refusal at 10000 or more cases (~633-635), needed for the second-row offset, and a changed "more than nine inputs in a row" message.
   - **J 5 (a tagged case that agrees).** The patch adds the `tagged_agree` lines, `summary tagged_agree` and `cause_tagged_agree` (~758-760, 793-801, 811-813). The FINDING on a cause-tagged agreement is raised by the driver, not by the tool (run.log script 505-506).
   - **Case file (J 2, I 6 and 7).** 281 cases on 294 lines, each of the 31 functions with at least 6 cases, the `MODE` case and two controls. The test asserts this (patch ~950-990). I saw no real-looking data; URLs use `example.invalid`.
   - **Test changes.** The 0068 file reads as before: 387 cases and two FNV digests (patch ~847-871). There are tests for the escape, the second row, the date and the tagged agreements (~994-1091).
   - **K 6 tags commit.** The patch is cumulative over four commits, so 95f27a9 cannot be isolated from it. The per-commit evidence is in run.log:
     - 712: the commit holds only the case file and its test.
     - 713-756: only the header line and 19 tag fields change, each old tag was `-`, and the tags match ruling K 3.
     - 757-~790: the test change, which admits only the nine `LO-` tags. It was needed, because the old assertion `!t.starts_with(CAUSE_PREFIX)` would fail on the new header.
     - `K4-time-truncate` does not start with `LO-`, so it is counted as a choice (K 4). That is consistent.
   - **Ruling I 5.** Its commit is f889914, the base of this diff, so it is not in the patch. Only run.log 704-706 covers it. Ruling I 6 (the design note) cannot be checked because the note was not provided.
   - **Nit.** 25afd09 adds a doc line in cases.rs of about 95 characters ("`cases/0068.txt` and `cases/0069.txt`, ASCII, every value fictional. One case a line, five", patch ~427). That is the kind of over-width doc line ruling I 4 had just rewrapped. The gate's fmt step does not catch comments.

2. **YES, with two caveats.**
   - **Required lines present in run.log:**
     - 137 / 0 / 0 at 2667-2669; exit 0 at 2673; home paths 0 at 2674.
     - agree 224 (tagged 50, untagged 174), differ 44 (44/0), refused 11 (11/0) at 2254; the K 6 totals check at 2257.
     - cause-tagged agreements 0 at 2258, also `summary cause_tagged_agree 0` at 2036, and it is wired to a FINDING (script 506).
     - Tests 307 / 130 / 31 on the host (1156, 1297, 1339) and on i686 (1676, 1817, 1859).
     - The gate's nine PASS lines (822-832).
     - Budget 989560 - 533216 = 456344 (1949-1950).
     - `--whole` equal to P3's by cmp (2003-2005); counts over the 39 equal the record's (1991-1999).
     - Sizes 312200 (2663) and 460964 (2664).
     - The table by function (2190-2222) and the tagged list with both values (2259-2314).
   - dry2-run.log carries the same figures: 2667-2669 and 2674 for the summary and home paths, with the same totals. dry1-run.log carries ruling K 1's figures, 128 / 0 / 19 at 2541-2543. compare.txt is identical to run.log 2023-2154.
   - **Caveat 1:** gate-before-25afd09.log and gate-before-95f27a9.log are byte-identical (same sha256) and name no commit or time. Nothing in the files ties either one to its commit.
   - **Caveat 2:** the logged run's own title still says "second dry run" (run.log 1, script header line 24). Ruling L 4 allowed changing the name and title; the run left them as they were.

3. **PARTLY.** I traced nearly every number and line citation to a primary and found them exact:
   - Times: 15:58:42Z, 16:12:43Z, 16:25:48Z, 16:39:48Z, 16:40:43Z, 16:54:50Z.
   - Counts and figures: 128, 19, 137, 12 tests, 387, 281, 10000, 2027-03-09T14:25:36, 18 cause-tagged cases, 989560, 533216, 273880 (+38320), 427424 (+33540).
   - The now-6 values 46374.6936277058 and 46374.7040783576, and all six file sha256 values except design-note.md (see below).
   - All run.log line references (689-697, 701-712, 754-756, 806-819, 831-837, 1156 to 1860, 1949-2005, 2010-2316, 2663-2674) and dry1 2, 2544 and 2541-2548.
   - The claim that the logs differ only in time, free space, the copy's hash and now-6 (I diffed run.log against dry2-run.log), and that the two comparison outputs differ only in the now-6 line (line 95).

   Items not in a primary, or differing from one:
   - **README 59:** design-note.md's full sha256 `0b45eaec8df5...`. Only the prefix `0b45eaec...` appears (ruling J); the full value is unverified.
   - **README 132-134 against ruling L 3:** the README says both non-ASCII lines are char-5's value, and the logs agree (run.log 2114 and 2274; code-5's value is `233.0`, ASCII). Ruling L 3 says "the two code-page cases". The README is right but silently departs from the ruling's wording; it should say so.
   - **README 84:** "in a new run directory (line 11)". Line 11 shows only the placeholder `RUN_DIR=<run>`, the same as in dry2-run.log 11. Nothing in the logs shows the directory was new.
   - **README 83-84:** "the second driver unchanged" is true (hash b3a521ea, line 13). But the README does not mention that the log's title therefore calls the logged run a "second dry run" (see question 2).
   - **README 149-153:** the reasons each choice has no case ("XML 1.0 cannot hold U+0000", "a case's row holds values alone", "the generated workbook holds no table") are not in any primary I was given. They presumably come from the design note, which was not provided. The choices themselves match ruling J 2 and spec rulings C 2 and H 2-3 (spec 306, H 2 and H 3).
   - **README 64-66:** "52 changed lines" appears only in ruling L 2. My rough diff of the two script listings gives 52 `<`/`>` lines, which fits, but this is not exact.
   - **README 60:** independent-check-1.md "(in the commit)" is a placeholder with no hash yet.
