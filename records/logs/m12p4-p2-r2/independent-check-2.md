# M12 part 4 round 2: the independent check of the logged run

A fresh subagent, given the files below and none of the conversation,
answered CLAUDE.md's three questions. The first check, of the dry run at
efebb7f, is in stop-report.md. The inputs, by sha256 (README.md is the
draft, before the fixes its question 3 named):

    e4c0c6d3d7902428a14f5c29fcb5beb6d68c8f63376428183f5a6b633b155160  code.diff
    1454b6a921054673f64d0d62214efcd7aadb2dfdbb26cfdca3bea0d644bd0bd0  commit-messages.txt
    8157840ddf857e18f5c9aaec10eae1ff304e3b2beb115f8b03819b2b76408f18  driver-dry1-to-logged.diff
    169278fb7d825a9a22215e4411b54e928c319719e03c992c0ef27aaac4c101a3  item1.diff
    194b0ba9620b192724b586711b9f919ff6dd89f46045dca11cc2e7ba449db43c  ruling-I.md
    4489a68c7069208311458055c9a0b04bb90d92a184d830eb3d1bc520e1f6c314  spec-0071.md
    fbc902fe67084c60dc9cf8fe7c9814ffc36577bf2d1beb47bbc7bb9f677e5676  record/README.md
    f55a8966f2fc1f96668080759cf6e694b6de63f428da2c9fc9fc00dc73a6391a  record/design-note.md
    3e288b1c79bd3ea6d45fcbfa0b6276ccc7910e42ffe344890be1ec6236187d0f  record/dry1-run.log
    6fbb99ebd1737e07665298079e2e604cfbdf522ca61547a50864dae0d348bb6a  record/m12p4-r2-run-dry1.sh
    43767334f0794569b00eb08264e08eb1126ea84185f19b260c4a17e38ac70616  record/m12p4-r2-run.sh
    3a133d78c20a35f33f62c390b65dbef3ad4d56794e2356ee105ae149a7aaa57a  record/run.log
    55e7f00a85356551bcb2c08193f00f4f30f0a700103f75f3ae4c5c734d5467e6  record/stage-README.txt
    93847445e618c3aa4c58997b34c095627bbf59cec6db3b1e852d26dcdd50a221  record/stage-checklist.txt
    53d6c74b30d9aa73eb6ee74bb8519924c1ef7009d77e75da98443c4e10c990b6  record/stage-manifest.txt
    911203b708eedc848325689d80adedd499840309ccfa58b1d02b54f6af19980d  record/stop-report.md

spec-0071.md is the spec at de65abb and ruling-I.md its last section;
code.diff is `git diff 11b343b 6c477ab` without specs/. The answer follows
verbatim; as returned, with one newline at its end, it has sha256
9d41ec3c087356e0c7002bf455047edcc1a8584a8332979fad33c599d97bdf32.

## Answer

**Independent check 2, M12 part 4 round 2 (at 6c477ab)**

I read files and git and did arithmetic. I ran no build, test or driver. code.diff, item1.diff and the driver diff each equal what git or the two drivers give.

**1. Does the diff do what the spec says and nothing else? Yes, with small doubts about wording.**

Item 1:
- 6c477ab changes comment lines in information.rs (36-42) and adds one test, nothing else.
- The new comment is true of the code. `Task::Leave` (eval.rs 570-575) resets the mark when a name's text is left, so information.rs 75 reads cell (1,1). An area still inside the text goes to `scalar`, which refuses it as NameArea (eval.rs 917-920).
- Exception, by reading, not run: an area that `INDIRECT` gives inside a name's text carries no mark (`indirect`, eval.rs 711-745, reads with no name context). `N(INDIRECT(...))` there would give the first cell, not name_area. The comment does not say so. `scalar` tests the same mark, so this is not special to `N`.
- The test covers both forms at three own-cell positions. On row 3 intersection would give 3, on row 9 #VALUE!, and with no own cell a refusal, so the expected 1 tells the rules apart. A name used inside another name's text is not tested.
- The message says what 8816ac6 got wrong. Its "never as name_area" is slightly too strong: `N(Whole)` inside another name's text was, and is, name_area. With no own cell the earlier result was a refusal as Area.

Item 3: done. `lo_values` reads LibreOffice's own workbook, with two checks for each of 0068 and 0069.

Item 4: the count goes 345 to 346 and the information module's 8 to 9. The other driver changes serve the two new commits, item 3 or labels. The driver's header comment still describes only the doc commits of F, G and H and the nine commits.

F, G and H hold in code.diff: F 3, F 4, G 1 to G 7, G 9, G 10, H 1 to H 5. The tag `H5-missing` and README step 4 are accepted by I 2.

**2. Does the logged run's log hold every required line? Yes for the spec and rulings, judged from outputs.**

- Commits and hashes: from 899. Item 1's comment-only check: 934-948.
- Gate: 1073-1086. Tests on both targets: 1447-2225. The new test ran on both: 1226, 1807.
- Budget: 2319. Sizes: 2666-2667. The 39: 2709-2723.
- LibreOffice: 2905, 3111, 3254. All 35 new lines with its own value: 2922-2952, 3119-3122. 0070's workbook equals P1's: 3134. Planted control: 3286.
- Round 1 reread: 3316, 3342, 3368.
- Excel route, stage and zip: 3370-3715. Summary: 3717-3724.

Two things are shown only by a check line: the text of the not_read messages (3342, 3368), and the staged README and checklist, which are hashed but not printed as output.

**3. Is every item in the README in a primary? Almost all.**

I computed every sha256 in both tables, and the zip's. All match, as does the zip's 39504 bytes. Each file inside the zip begins with the same hash digits as its staged file. A script compared all 35 LibreOffice rows with their cited log lines: no mismatch. I checked the other run.log citations and found none wrong. 217 - 210 = 7 = three checks plus four, as the Notes on the driver say.

Wrong, missing or loose:
- **Missing file.** The design note, section 9, says of the run's cases file for 0068r2: "The record holds that file." H 6 accepted the note. The record does not hold it, and the README does not say so. The log has only its sha256, 6cba97bc... (3370). Add the file or state the departure.
- **"no case untagged" is wrong as written.** Many cases have no tag. The log says "no case differs or is refused untagged" (2907).
- "as P1" is true of the counts, not the cases: in 0068 four came to agree and four to differ (2908-2918). The README does not say this.
- 3400 supports the total 462 alone. The split 41, 285, 136 is at 3374 and the matching lines for the other two workbooks.
- 2717 is the row for all 39. The Excel-written row is 2716.
- "those trials are not in the record": the trials are in no primary I was given.
- "The zips differ because a zip stores each file's modification time" is an inference. The listings show different times and equal sizes; I did not have the dry zip.
- independent-check-2.md is listed but not yet in the draft record, as expected.

**Could not check:** Excel's behaviour; the tests' results beyond the log; the dry zip; whether any other run was made; anything on the Excel machine.
