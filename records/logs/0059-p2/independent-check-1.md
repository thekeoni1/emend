# specs/0059 P2: independent check 1

A fresh subagent was given only the spec, planning's ruling C and the
brief's sha256s (as a text file), the diff a7c8ab8..9dac41c, planning's
drafts, the driver and its change since d2, the logged run.log, the two
dry run logs and the draft of this directory's README. It worked
read-only and was briefed with no home path. Its answer follows
verbatim, extracted from its transcript. The answer's sha256 is
9241f957753edafcba3dd688e02d367e0604773dabb9050ac7d6ce0d6f6dac49.
It holds no home path and no byte outside ASCII, so nothing in it is
changed.

Its question 2 note: "The documents (P2)" asks for "a list of the cited
record paths and of the figures, before and after"; the log prints
their counts and any missing item, not the lists. Point 4 of "P2: the
brief's points", which the driver follows, asks for the check. This is
left for planning.

After the answer, the README was changed only at the statements its
question 3 named:
- planning's message is quoted as "verified from primaries"; "made
  once" now rests on the driver's refusal of an existing run directory;
- the hygiene step's reading of "with Rust 1.89" is attributed to
  ruling B 3, the log showing "PASS hygiene" alone;
- the control sentence names the checks that have none (the sha256
  checks, the `cargo metadata` reading, the privacy scan);
- d1: the wrong expected name, specs/0058-milestone-10-close.md, and
  the driver's sha256 from d1's log line 6 are given. d2's driver with
  that line put back has that sha256. That comparison is the
  implementing session's, not in a log;
- "Before the driver" states each point as the implementing session's
  finding, and the hygiene point says what the first draft said.

---

**Independent check: 0059 P2**

**1. Does the diff do what the spec (with rulings B and C) says and nothing else? Yes.**

- **The texts went in verbatim.**
  - In code.diff, the new blob ids of README.md (e893412, line 65), docs/autofit.md (9025b89, line 877), docs/measurements.md (2877ec2, line 989) and docs/reference-repair.md (cba9b90, line 1285) equal `git hash-object` of the matching files in drafts/ (e893412..., 9025b89..., 2877ec2..., cba9b90...).
  - Rebuilding each file from its hunks gives 0 mismatched lines against drafts/. The three pages are shown whole. For README.md, 319 of 327 lines are shown and the blob id covers the rest.
  - The sha256s of drafts/ equal ruling-C.txt's brief hashes. README is 457e1519... in full. The others match their given prefixes.
- **CONTRIBUTING.md** (code.diff lines 35-63): the old three-line "Building and testing" body is replaced by drafts/CONTRIBUTING-building-section.md lines 3-21, byte for byte. The heading and the "Pull requests" section are untouched.
- **CHANGELOG.md** (code.diff lines 5-30): drafts/CHANGELOG-unreleased.md lines 1-19 are inserted between "# Changelog" and "## 0.2.0 (2026-12-12)", with one blank line on each side.
- **The examples hold the README's Rust blocks.**
  - Block 2 (drafts/README.md line 118) equals the `insert` function of repair_rows.rs (code.diff lines 843-863).
  - Block 3 (line 161) equals the `fit` function of autofit_columns.rs (code.diff lines 746-766).
  - Block 1 (line 73) equals edit_cell.rs's new `edit` function (code.diff lines 782-828, with unchanged context between the hunks).
  - Each example has a `main` that takes an input and an output path. edit_cell keeps its usage line and its header doc, as ruling B 1 requires.
- **The manifest** (code.diff lines 709-730) adds 2 include lines, 2 `[[example]]` entries and 3 comment lines, with blank lines. Nothing is removed. The required-features are `["rowcol", "refs"]` and `["autofit"]`, which match drafts/README.md lines 107 and 151. Ruling C 3 accepts the comment lines.
- **No source or lock file changes.** No file under crates/emend/src and not Cargo.lock appears in code.diff. The log confirms it at logged-run.log lines 44-46, with a control at 47-52.
- **The other files in the diff** are ROADMAP.md, specs/0058 and specs/0059. They come from the two planning doc commits (683834e, da7562b), not the code commit. logged-run.log lines 26-43 show the code commit holds exactly the ten files of the brief.

**2. Do the logs contain every line spec point 4 requires? Partly.** Every check point 4 asks for is in logged-run.log, but the earlier spec wording "by a list ... before and after" is met by counts only.

- **Carried-over paths and figures** (lines 95-104): 64 paths and 102 figures, 0 missing, with a planted control. The driver's patterns (driver.sh lines 123-124) cover `records/` and `specs/` paths and figures of three digits or more. The checked set is the new README, the three pages and CONTRIBUTING.md, as point 4 says.
  - Gap: the section "The documents (P2)" asks for "a list of the cited record paths and of the figures, before and after". The log prints counts and any missing items, not the lists themselves.
- **Cited paths exist** (lines 107-114): 90 cited, 0 absent, with a control.
- **Page links** (lines 115-129): 3 links, all in the tree, 0 undefined labels, with a moved-link control.
- **Non-ASCII** (lines 131-147): 0 bytes in the ten files, with a control that reads a planted character as 2.
- **The gate** (lines 209-221): nine PASS lines and exit 0. The control at line 221 is a single result line; the planted output itself is not shown.
- **The package list** (lines 223-408): 87 files at the P1 record, 89 at HEAD, the two examples added, nothing under docs/ or tools/, with a control at line 408.
- **The privacy scan** (lines 410-414): a7c8ab8..9dac41c, 3 commits, 3355 blobs, 0 findings. There is no control.
- **README blocks in their examples** (lines 149-166): found yes for all three, with two controls (swapped examples, one byte removed).
- dry-d2-run.log differs from logged-run.log only in the mode and run lines (2-3), the driver hash (5), the free space (15-16), line 68's corrected wording, the order of the Compiling lines and the end time (426). This is consistent with driver-d2-to-logged.diff.

**3. Does every number and quoted string in the draft report appear in a primary? Partly.**

These all check out:
- The commit hashes match logged-run.log lines 20-22. The `<phase>` and `<drafts>` roots match line 3.
- run.log's sha256 4f0cdaf7... equals the sha256 of logged-run.log. The driver's 059cfd36... equals driver.sh's sha256 and log line 5.
- The d2 driver hash 1d7f3c90... is dry-d2-run.log line 5. The d1 log hash d7da36ce... and the d2 log hash 36180c21... equal those files' sha256s.
- "driver line 282" matches driver.sh and the driver diff. "run.log line 68" matches.
- These cited line numbers all match the log: the times on lines 2 and 426, the summary on 418-428 (0, 0, 59, "yes"), 209 GiB, Cargo.lock dd7b5058... on line 46, 13 added manifest lines (54-66), and the sections at 69-92, 93-104 (64 and 102), 105-129 (90 paths, 3 labels), 130-147, 148-154 and 167-172.
- So do 2135 bytes, "0 formulas changed", "2 columns set", the gate at 208-221, the package list at 222-408 (87 and 89), the privacy scan at 409-414 (3 commits, 3355 blobs, 0 findings), the end state at 415-417 and the 3.5G target at 422-425.
- For d1: exit 1, a STOP in step 2, 6 as expected and 1 not, and no build (dry-d1-run.log lines 43-53). For d2: 59 as expected, 0 not, STOP 0, exit 0.
- The control list (draft lines 93-98) matches log lines 90-92, 99-104, 111-114, 123-129, 144-147, 155-166, 205-207, 221 and 408.

These statements I could not support from a primary:
- **Draft lines 11-13**, "planning read the commits, the driver and dry run d2". ruling-C.txt says only "dry run verified from primaries". I found nothing naming the commits or the driver.
- **Draft lines 14-15**, "The logged run was made once". No primary can show this. Only the clean tree at 9dac41c is in the log (lines 12 and 24).
- **Draft lines 81-82**, "The hygiene step reads the README's one 'with Rust 1.89'". The log shows only "PASS hygiene" (line 217). The claim rests on ruling B 3 and drafts/README.md line 55, not on a log.
- **Draft line 93**, "Each check that counts has a control". The privacy scan, the `cargo metadata` example check and the sha256 checks have no control in the log. The spec only asks for controls "where it counts", but the sentence overstates.
- **Draft lines 105-107**, d1's cause given as "a specs/0058 file under a wrong name". ruling-C.txt point 5 supports "wrong expected file name". Nothing shows the wrong name was the specs/0058 one: dry-d1-run.log line 43 shows only that the doc-commit check failed.
- **Draft lines 107-108**, "The fix corrected the expected name and nothing else". There is no d1-to-d2 driver diff among the primaries, only the two hashes efe13bc4... (d1 line 6) and 1d7f3c90....
- **Draft lines 121-123**, rustfmt "so the gate's fmt step failed". Ruling B 2 says only that the blocks take rustfmt's chain form. No primary shows a failed fmt step.
- **Draft line 125**, "the draft had none". This is implied by ruling B 3 but not stated. The draft concedes at line 128 that these points are "not in a log".

No number the report cites contradicts a primary, and every log line number it cites is correct.
