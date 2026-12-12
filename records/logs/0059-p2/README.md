# specs/0059 P2 logs: the README restructure, the pages and the examples

specs/0059-umya-comparison-and-docs.md, "The documents (P2)", "P2: the
brief's points" and planning ruling B. The doc commits are
683834ee5050a8818fac2b520c9daa7d3ceb7993 (the brief's three files) and
da7562be5677371a58bfc24e047047436f744b17 (specs/0059 with ruling B). The
code commit, the run's HEAD, is 9dac41c7b787ed2887fe39b8adaae0b30720ba6a.
`<phase>` is `<home>/.cache/emend-build/0059-p2` and `<drafts>` is
`<home>/.cache/emend-planning/docs-draft`, where planning's texts are.

Planning gave its word by message, ruling C. That message says the dry
run was verified from primaries and that planning will write the ruling
into specs/0059 after this record's commit. The message is not in the
repository. The driver refuses a run directory that exists, so
`<phase>/logged` holds one run; it was made with the working tree clean
at 9dac41c (run.log lines 12 and 24).

## Files

| File | sha256 |
|---|---|
| run.log | 4f0cdaf7309a1c46b0b274275a45bfe97a7d224b3eece04e18ea4745cca20c95 |
| 0059-p2-run.sh, the driver (`<phase>/scripts/0059-p2-run.sh`) | 059cfd36b64bfd8a9dc8221df6269cbf2d40436cff5b192ddf9ed386df245cef |

The driver is the one dry run d2 ran
(1d7f3c9059e14939893e13373f10095ce951b75d4d5467d65a25e2daaa896714) with
one change, which ruling C 2 allowed with no new dry run: the
description of the manifest check said "1 blank line" where the check
counts 2, and now says "2 blank lines" (driver line 282; run.log line
68). No other byte changed.

The run went from 2026-12-12T15:05:32Z to 2026-12-12T15:15:29Z (run.log
lines 2 and 426). It ended with exit 0. The summary (lines 418-428):

- checks and controls not as expected 0;
- STOP lines 0;
- checks and controls as expected 59;
- "run log checks all as expected: yes".

## What the log shows

- The environment (lines 8-17): ANTHROPIC_API_KEY unset, the tree
  clean, 209 GiB free.
- The commits (lines 18-68):
  - HEAD is 9dac41c, its parent da7562b, then 683834e, then the P1 record
    a7c8ab8;
  - the code commit's files are the ten of the brief;
  - no file under crates/emend/src and not the root Cargo.lock changed
    since a7c8ab8. The root Cargo.lock's sha256 is
    dd7b50583ed73f25b03734871c18538345317fc9182440e29a98af1a4cdab2b9
    (line 46);
  - the manifest removes no line and adds 13: 2 include lines, 2
    `[[example]]` entries with `name` and `required-features`, 3
    comment lines and 2 blank lines. Ruling C 3 accepts the comment
    lines under ruling B 4.
- The texts (lines 69-92): README.md and the three pages have the
  brief's sha256s, and so do the six drafts. CONTRIBUTING.md is the
  P1 record's with the "Building and testing" section replaced and
  nothing else. CHANGELOG.md is the P1 record's with the entry between
  "# Changelog" and "## 0.2.0".
- Carried over (lines 93-104): the README at a7c8ab8 equals the README
  at ca5bb10. Its 64 records/ and specs/ paths and its 102 figures of
  three digits or more are all in the new README, the three pages or
  CONTRIBUTING.md; 0 missing.
- Cited paths (lines 105-129): the changed texts cite 90 paths, all in
  the tree of HEAD. The README's three page links name
  docs/reference-repair.md, docs/autofit.md and docs/measurements.md,
  which the code commit adds; the 3 link labels it uses are defined.
- No byte outside ASCII in the ten files (lines 130-147).
- The README's three Rust blocks are found whole in edit_cell.rs,
  repair_rows.rs and autofit_columns.rs (lines 148-154).
  `cargo metadata` reads required-features `autofit` for
  autofit_columns and `rowcol,refs` for repair_rows (lines 167-172).
- The examples (lines 173-207) build with the features rowcol, refs
  and autofit. new_workbook writes a generated workbook of 2135 bytes.
  edit_cell, repair_rows and autofit_columns each read it, exit 0 and
  write an output that differs from it. repair_rows prints "0 formulas
  changed" and autofit_columns "2 columns set". The generated workbook
  holds no formula, so the run shows the examples build, run and write.
  The repair itself is measured by the specs/0055 records (ruling C 4).
- The gate, scripts/check.sh (lines 208-221): exit 0 and the nine PASS
  lines, host and i686 among them. That the hygiene step passes on the
  README's one "with Rust 1.89" follows from ruling B 3; the log shows
  "PASS hygiene" alone (line 217).
- The package list (lines 222-408): 87 files over an archive of
  a7c8ab8 and 89 over an archive of HEAD. The two added are
  examples/autofit_columns.rs and examples/repair_rows.rs. None is
  removed, and none is under docs/ or tools/.
- The privacy scan of a7c8ab8..9dac41c (lines 409-414): 3 commits, 3355
  blobs, 0 findings. The tree is clean at the end and HEAD did not move
  (lines 415-417).
- Everything was built into `<run>/target`, 3.5G, removed last (lines
  422-425).

These checks have a control over a planted input, logged beside it: a one-byte change to CONTRIBUTING.md, an old text with one
path and one figure not carried, a missing cited path, a moved page
link, a two-byte character, the examples in another order and one with a
byte removed, edit_cell with no argument, a gate output that stopped at
clippy, and a package list with a docs/ file. The sha256 checks, the
`cargo metadata` reading of required-features and the privacy scan
have none.

## The dry runs

The dry runs are under `<phase>/dN`.

- d1: exit 1, a STOP at step 2. This was a fault of the driver, not of
  the tree (ruling C 5). d1's driver (sha256
  efe13bc487e987455dbd8faa86eda45f4439f56abb3585544510c308f7166657, its
  run.log line 6) expected the brief's doc commit to hold
  specs/0058-milestone-10-close.md. The commit holds
  specs/0058-excel-check-and-release-0-2-0.md, which d1's log lists
  (lines 38-43). The fix changed that one expected name, at driver line
  270, and nothing else: d2's driver with that line put back has the
  sha256 of d1's driver. That comparison was made by the implementing
  session and is not in a log. 6 checks as expected and 1 not; no
  build ran. run.log sha256
  d7da36ce8817e6145abcae574c5cfdc4ebbf4a61ebf53dfdb683f6dc4a28644e.
- d2: exit 0, 59 checks and controls as expected, 0 not, STOP 0. run.log
  sha256 36180c21f25146f4c759ad70125e80b2c2107b21a954192ac497f05677134c17.

## Before the driver

The implementing session first stopped before writing the driver, on
three stop conditions and one conflict in the spec, which ruling B
decided. Each is the implementing session's finding as reported to
planning:

- the README's first block was not in edit_cell.rs;
- `cargo fmt --check` rewrote the blocks' one-line read of the first
  sheet's part, so examples that held the blocks as written would fail
  the gate's fmt step;
- the gate's hygiene step reads one "with Rust <version>" in the
  README, and the first draft said "needs Rust 1.89" instead;
- "Goal" 3 and "Acceptance" said the crate's manifest does not change.

These are in specs/0059, ruling B, and not in a log.
