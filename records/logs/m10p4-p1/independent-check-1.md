# Independent check 1, M10 part 4 P1

- Checked commit: 1b0a6c0 (HEAD at the check), on 2355d04, ffa815a and 65fe9fd.
- Inputs given to the checker: specs/0057-autofit.md; `git diff 65fe9fd 1b0a6c0` and the three messages; the draft records/logs/m10p4-p1/README.md; gate.log, m10p4-p1-verify.sh, gen-table.sh and survey.txt of this record.
- Input sha256 at the check: gate.log 0242f8246c76fa30b4982b03a14634ebc0dbb765edc9d4d743916da1a5bf4de5, m10p4-p1-verify.sh 47629197f7f02962011da75982e48288ee91c46acc127d134ced5281053587da, gen-table.sh efefaed166c2279e7a93bbd4e73e1a3cbe1b4549dfc708e543daf87731a2eb25, survey.txt 3dacfaa10cbb94a8537543f52991a34bfeeb7d42aa7e11d86cbce854cd8d73e3, README.md (draft) not recorded: the draft was edited after the check without its hash taken first
- The answer below is the checker's final message, verbatim, taken from its transcript. Its line numbers of README.md are of the draft it read. After the check the README was changed on these points of the answer: the fetch and unpack are said to be outside the logged run (gap 1); the licence attribution names ruling A 3 for the note's place and ruling D for DejaVu's acceptance (gap 2); the dry runs' figures are said to be as reported, their logs not in this record (gap 3); the Arev statement says the copyright file was read whole at the step and only its stanza is in the log, and the 1229 citation is line 1214 (gap 6); the .tsv sentence cites .gitignore line 32 and OFFICE_RE. Gaps 4 and 5 are for planning.

---

The harness put CLAUDE.md, the auto-memory index (MEMORY.md) and a git status snapshot into my context. I did not use any of them as evidence. I used only specs/0057-autofit.md, `git diff 65fe9fd 1b0a6c0` with `git log -4`, records/logs/m10p4-p1/README.md, gate.log, m10p4-p1-verify.sh, gen-table.sh and survey.txt. I ran no cargo and no build, and changed no files in the repository.

## 1. Does the diff do what the spec says for P1 and nothing else?

**YES, with two notes below.**

- **Ten faces (ruling C).** crates/emend/src/autofit.rs declares ten private `Face` constants: Carlito, Liberation Sans, Liberation Serif, Liberation Mono and DejaVu Sans, each regular and bold. crates/emend/src/autofit/table.rs holds 10 faces of 191 advances. The head comment of table.rs names the three packages with version, licence and package sha256, and each face by path and sha256, as "The width table" asks.
- **The U+00AD glyph.** The comment "U+00AD: no glyph in this face; the advance of U+002D (--same-as)" appears above Carlito's two faces only, as ruling A 1 asks.
- **No measuring.** The module has `#![allow(dead_code)]` and the comment "Nothing reads the table until P2's measuring". It contains no fit, rendering or calls.
- **The feature.** crates/emend/Cargo.toml gains `autofit = ["dates"]` and no dependency. gate.log line 776 (`112:autofit = ["dates"]`) is followed by "the feature autofit turns on dates and nothing else: as-expected".
- **Nothing in the core changes with the feature off.** The only core source change is crates/emend/src/lib.rs, which adds `#[cfg(feature = "autofit")] mod autofit;`. The diff stat for crates/emend/src shows only autofit.rs, autofit/table.rs and the two lines in lib.rs.
- **emend links no font reader.**
  - crates/emend/Cargo.toml adds no dependency.
  - gate.log lines 759 to 773: `cargo tree -p emend --all-features` shows only quick-xml, zip and zip's own dependencies (no ttf-parser). Line 773 reads "emend's tree with every feature holds no ttf-parser: as-expected".
  - Lines 755 to 757: the inverse tree places ttf-parser under width-table alone.
  - Cargo.lock adds only autofit-survey, ttf-parser 0.25.1 (checksum d2df906b...) and width-table (line 732).
- **The tools.**
  - tools/width-table depends on ttf-parser =0.25.1 (ruling A 2).
  - tools/autofit-survey depends only on zip and quick-xml.
  - The survey's `FONT_NAMES: [&str; 26]` is ruling A 5's longer fixed list.
  - The survey counts fonts, number formats, bestFit columns, and wrapped, rotated, indented and merged cells (the header of tools/autofit-survey/src/main.rs).

Notes:

- **(a) width-table depends on emend without using it.** tools/width-table/Cargo.toml has `emend = { path = "../../crates/emend", features = ["autofit"] }`, and its main.rs uses nothing from emend. The comment gives the reason: "so the gate compiles the table's module". Because of Cargo's workspace feature unification, any build that selects width-table together with other members (for example `--workspace`) compiles emend with `autofit` and `dates` on.
  - The crate's code with the feature off is unchanged.
  - I could not check from the primaries whether scripts/check.sh or P2's size probe builds workspace-wide.
- **(b) The doc commit ffa815a also carries non-P1 planning text.** It contains specs/0056 ruling J with the part 3 close-out verification, and a ROADMAP edit. Its message names both. These are planning documents, not P1 code.

## 2. Do the logs contain every line the spec and its rulings require for P1?

**PARTLY.**

Present:

- **Package names and versions:** `dpkg-deb -f` output for all three (gate.log lines 808 to 823).
- **Package-file sha256, checked against recorded values:** lines 806 to 818.
- **Each face's sha256, checked:** lines 827 to 944.
- **The licence each face carries:** name table entry 13 for each face (lines 834 to 951).
- **Each package's `Files: *` licence stanza, printed whole:** from line 959, with `License: OFL-1.1` at 963, `License: SIL-OFL-1.1` at 1066 and `License: bitstream-vera` at 1171.
- **The tool's commit:** the invocation runs `gate 1b0a6c0` (line 9), and the log checks "the code commit is HEAD".
- **Missing glyphs (ruling C):** line 957 reads "U+00AD|U+00AD|-|-|..." and line 958 checks it. A control refuses Carlito without `--same-as`, naming U+00AD (lines 797 to 799).
- **Table compared with the tool's output:**
  - Lines 788 to 791: both are 51476 bytes with sha256 cf3b2c12..., and the comparison is byte for byte.
  - Lines 792 to 794 check the face count, the advance count and the U+00AD comment.
  - Lines 795 and 796 are controls with a planted table.
- **Ruling A 8 control on the survey rules:** lines 5218 to 5224 are planted outputs that print a name outside the list or a format code, or count a cell outside the bestFit columns. Each one fails.
- **The gate:** nine PASS lines (lines 1217 to 1225; check at 1228).
- **Tests:** the three autofit tests on host and i686 (lines 1231 to 1258), width-table's 6 tests and autofit-survey's 7.
- **clippy and doc:** run in three feature sets.
- **msrv:** eight commands, each exit 0, with 545 and 1345 tests on both targets (lines 1316 to 5165, check at 5169).
- **Privacy:** "privacy: 3 commit(s), 3250 blob(s) scanned, 0 finding(s)" (line 5410).
- **What the survey prints:** lines 5244 to 5247 check the key grammar, the id/total/summary first field, and no non-ASCII byte.
  - I checked survey.txt independently. All 1496 lines have three fields. The first fields are 1255 twelve-hex ids, `total` or `summary`. Every capitalised key segment is one of the 26 listed names or `cells.type.inlineStr`. Every value is a number or `yes`. No line holds a non-ASCII byte.

Missing:

- **The fetch and unpack are not in the log.** Neither `apt-get download` nor `dpkg-deb -x` appears in gate.log as a command; apt-get appears only inside the generator's `--note` text (line 575). The run checks the hashes of package files and unpacked faces that already existed. Nothing in the log shows that the unpacked faces came out of the hashed packages; there is no extraction listing or re-extract compare.
- **Ruling C names outside the survey's list.** Ruling C's later names "Times", "Courier" and "Bitstream Vera Sans" are not in the survey's FONT_NAMES, so the survey counts them as `other`. The list predates ruling C, which does not ask for a re-survey. The consequence is that the survey's `other` figures cannot show whether any of those names occur.

## 3. Does every number and quoted string in the README appear in a primary?

**PARTLY.** Most are confirmed:

- **Commits and subjects:** README lines 10 to 15 match `git log`.
- **File hashes:** each sha256 in the file table matches `sha256sum` of the files: gate.log 0242f824..., the driver 47629197... (also gate.log line 11), gen-table.sh efefaed1... (gate.log line 556) and survey.txt 3dacfaa1... (gate.log line 5238, 1496 lines).
- **Run times and status:** lines 2, 5424 and 5426.
- **Summary quotes:** lines 5422, 5423 and 5425.
- **Check counts:** 102 lines end "as-expected", and 22 of them are `# control` lines.
- **Package and face hashes and versions:** gate.log lines 806 to 944, and the table head in the diff.
- **Licence quotes:** lines 963, 1066 and 1171. "DejaVu changes are in public domain" is at line 1170. The DejaVu name-entry quote, including the font's own spelling "Tavmjung", is at lines 938 and 951; those entries go on with both "Bitstream Vera Fonts Copyright" and "Arev Fonts Copyright".
- **ttf-parser:** "MIT OR Apache-2.0" (line 777) and checksum d2df906b... (lines 734 to 736).
- **Cited check lines:** 732, 773, 778, 789, 791, 957, 1228, 5169, 5225, 5243, 5244, 5411, 628 and 5414.
- **Table size:** 51476 bytes is in the log. The 3860 bytes is computed from the diff as 10 × (191 + 2) × 2.
- **Tool details:** `--same-as U+00AD=U+002D` is in gen-table.sh line 18. The 26 names, the 6 and 7 tests, and 545 and 1345 tests are all in the primaries.
- **Survey figures:** every figure in README lines 142 to 174 matches gate.log's totals (lines 5250 to 5381). This covers 39 workbooks, 112 sheets, 2,091,550 value cells and the per-type, per-font, per-format, per-class and column counts.
  - The bracketed figures match my awk recomputation over survey.txt with the two workbooks whose cells.value is 1040008 left out: 37, 110, 11,534, 6,574, 4,655, 3,528, 69,259, 15, 16, 4,431, 751, 123, 46, 33, 16, 3,194, 727, 957 and 496.
  - Figures without brackets are the same both ways.
  - 155 is the sum of the five bestFit font counts.
  - "East Asian wide 0" is `chars.wide 0`.

Not found, or not matching:

- **README line 127:** "advance 1229 (line 1215)". The value 1229 is on gate.log line 1214 ("382 1229,|"). Line 1215 is the check line. The citation is off by one.
- **README lines 51 to 59:** the dry-run figures. These are the d1 driver `m10p4-p1-verify-a516eed5.sh` and its sha256 a516eed5..., "99 as-expected and 2 'no'", d2's "102 as-expected, 0 'no', 0 FINDING lines", and "the same in bytes in d1, d2 and this run". None of these is in any primary. The dry-run logs are not among them.
- **README lines 64 to 65:** "fetched by `apt-get download`", "unpacked by `dpkg-deb -x`" and "nothing was installed" are not shown by any logged command (see Q2).
- **README lines 101 to 102:** "The package's copyright file does not mention the Arev fonts" is supported only for the printed `Files: *` stanza; the whole file is not in the log.
- **README lines 102 to 103:** "Planning ruled the three licences permissive (rulings A 3 and D)". Ruling A 3 in the spec does not rule any licence permissive. It says the table holds widths and no font software, and where the licence note goes. It also predates DejaVu's inclusion. Ruling D is not in the spec at 2355d04.
  - README lines 6 to 8 do say where ruling D is: "given in planning's message of 2026-12-10 and goes into the spec after this record commit".
- **README lines 33 to 35:** "`.gitignore` ignores `*.tsv` and the gate's hygiene step refuses a tracked `.tsv` path" is not in a primary. gate.log shows only "PASS hygiene".
- **README line 39:** "`specs/0050` ruling H" is outside the primaries, so I did not check it.
- **README line 67:** "lines 806 to 819" leaves out the Liberation version lines (820 to 823). This is minor.

## Disagreements and gaps, most important first

1. **The fetch and unpack are not logged.** The log never runs `apt-get download` or `dpkg-deb -x`. Nothing shows that the hashed faces came from the hashed packages, so the README's description of the fetch (lines 64 to 65) has no primary.
2. **Permissiveness is credited to the wrong ruling.** README lines 102 to 103 attribute the ruling that the three licences are permissive to "rulings A 3 and D". A 3 says no such thing, and D lives only in planning's message. The README says where D is, but the A 3 attribution is wrong.
3. **Dry-run figures have no primary** (README lines 51 to 59).
4. **width-table enables emend's `autofit` without using it.** Workspace-wide builds will therefore compile emend with `autofit` and `dates` on. Planning should confirm that the gate and P2's size probe build the core with the feature really off.
5. **The survey's name list lacks ruling C's later names** "Times", "Courier" and "Bitstream Vera Sans", so they are counted as `other`.
6. **Small citation and support issues:** the off-by-one line citation for 1229 (line 1214, not 1215); the Arev claim covering the whole copyright file when only the stanza is printed; the `.gitignore` and hygiene claim with no primary.
