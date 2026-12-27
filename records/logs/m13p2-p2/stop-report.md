# specs/0073 P2: stop report after the dry run

2026-12-26, the implementing session. Dry run at d3bdff9, 23:07:31Z to
23:31:46Z: 125 checks and controls as expected, 0 not, 0 FINDING lines, exit
0. Nothing is pushed; origin main is a887013, local is 17 ahead, tree clean.
One fault in the record's draft needs a fix before the logged run (below).

## Commits

- 0aba9f5: ruling C's two documents, planning's hashes.
- d3bdff9: the attribution script's sentence on rows below 0 corrected
  (`specs/0072` ruling D 1), one case added to its test (49). Its printed
  title now says "Milestone 13" and not "Milestone 13 part 1", since part 2
  runs it too; ruling D did not ask for that.

## What the run shows

- The budget: 456360 at the start, 420120 at HEAD, 38632 under the ceiling.
  The 32 probes' section bytes are Phase 1's, start and end.
- 33 builds at each of five trees: 27 shrank, 4 kept their section bytes, 2
  grew. Three are identical files; `probe-emend-copy` keeps its size and
  differs in its code.
- Ruling C 4, the two that grew: `probe-emend-edit` +40 and
  `probe-emend-edit-xml` +108, both at 1a and at no other trim. Neither links
  a function a trim changed. What moved is the probe's `main`, one slice
  function of the standard library, constants, and a few bytes in functions
  no trim edits. Another inlining choice by the compiler fits; not tested.
- Ruling C 4, the documents' figures: `richtext` 13640 against 13672 now,
  `copy` 13508 against 13956, `autofit` over `read` 53856 against 53904. The
  largest falls: `rowcol` 76776 to 60452, and `emend-calc` with
  `recalculate` 481428 to 463284.
- Ruling C 3: the sample's first file is one file, sha256 ed286608..., from
  both binaries on both targets, and the second too, 45963b48....
- Ruling C 2: the driver stops with exit 3 and a FINDING line on a corpus
  difference; a control on a made-up corpus shows it. It counts the 39 and
  the 4 and sees a file in no manifest. The corpus equals its manifests before
  and after. No tool was given a corpus file.
- The attribution at HEAD: the core's own 212485 (233054), the standard
  library 108611 (123325), zip 41694 (41835), quick-xml 14014 (14573). The
  start's list of pieces equals part 1's committed one.
- The gate: nine PASS. The range's privacy scan: 17 commits, 0 findings.

## The fault, and the fix I ask for

The record's draft lists five costs the documents give lower than the code.
Two of them, `numfmt` and `emend-calc` without `recalculate`, each by 16
bytes, are not the trims' doing. The nine consumers lie outside the
workspace, and their sizes move with the directory they are built in, by up
to 48 bytes in a cost, although the path in their texts is made one name. The
run built the two trees in two directories.

In a trial after the run (`consumers-trial.txt`) both trees were built in
turn at one path: `numfmt` and `emend-calc` without `recalculate` did not
move, `cache` went from 11420 to 9640 and `emend-calc` with `recalculate`
from 481428 to 463284. The start, built twice so, gave the same nine sizes.

The fix, in the phase's scripts and not in the repository:

1. The driver builds the consumers of both trees in turn at one path.
2. The record says that a consumer's cost is good to some 48 bytes across
   directories, and lists as lower the three costs the trims moved. It names
   `numfmt` and `emend-calc` apart, as 16 bytes the trims did not cause.

ASK 1: may the logged run be made with these two changes and the doc commit
in the driver's lists, without another dry run? I would first try the changed
parts outside the tree.

## Said plainly

- Before the dry run I rehearsed the driver with stand-in figures and no gate.
- No one but me has read the scripts or the record's draft.
