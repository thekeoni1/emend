# Milestone 10 part 2 P1: the repair rule on one reference and one formula

Spec: `specs/0055-reference-repair-rows-columns.md`, "The rule on one
reference", "Which references name the shifted sheet", "The lexer's
public names", "Acceptance" (first bullet and the size bullet) and
"Phases", with planning's ruling A on P1 (given 2026-12-09 in the
planning session; written into the spec after this record commit): the
driver fix below, the signature accepted as proposed, the undecided cases
accepted as built, the case-only round-trip difference counted apart in
P2, ASCII-only case folding kept, the conditional format or data
validation whose first cell is deleted left open for planning.

| Role | Commit | Subject |
|---|---|---|
| base | 2af43ff | M10 part 1 close-out record: the push, CI, the post scan |
| doc | a8318b1 | M10 part 2 P1: commit planning docs (0054 ruling E, F and verification, 0055 spec, ROADMAP) |
| code | 7d017f3 | M10 part 2 P1: the repair rule on one reference and one formula |

## Files

| File | What it holds | sha256 |
|---|---|---|
| gate.log | the environment line, the commits and their files, the repair module's visibility and imports, the gate, the refs tests and the survey's tests on both targets, clippy and doc in four feature sets, `scripts/msrv.sh`, the size figures, the text scans, the privacy range scan | e5d6bd34299a6e2809964c294e8d7938318cfc115bb3917ba717566fd20e3aaf |
| independent-check-1.md | the independent check's answer, verbatim | cfdc4d9e3cf39bf2c863c33fff410ba5812d83deafbfcb6744ad7b82e48589c5 |

The size record this phase adds is `records/size-m10p2-2026-12-09-7d017f3.md`.

gate.log was written by one logged run on
7d017f35eb824fe331c29708caf895801080d91d from 2026-12-09T16:08:50Z to
16:20:20Z (lines 2 and 5939), "script exit status: 0" (line 5941). It
prints the driver as run, with its sha256
c52fe527cfddb17e3842e489cdf67580501a015f2bcef5ab4b8f6ae9c8f5dd14 (line
10).

## The dry runs before it

Two dry runs on the same commit preceded it; their logs are not part of
this record.

- d1, with the driver at sha256
  5ea7f2fe05becf1987fad74db4ed51636bdd302c6e746631fddad45ea78fd15a,
  ended "no" with exit 1: 106 checks as expected, 0 FINDING, and one
  "no", "the fixture ctl-size0 was written as meant (not empty, bytes
  equal the format's)". The cause was the driver: the size reader's
  empty-input control wrote its fixture empty on purpose through the
  fixture helper, which since `specs/0054` ruling E refuses an empty
  fixture. Every check of the code read as expected.
- Planning's ruling A 1 fixed it: the control now writes the file with
  `: >` and checks it is exactly 0 bytes (gate.log line 5909). Nothing
  else in the driver changed; the diff from d1's driver is 5 lines.
- d2, with the fixed driver, ended "yes": 107 checks as expected, 0
  FINDING, exit 0. The logged run followed on planning's word without
  another stop.

Log form (`specs/0050` ruling H): a line beginning `$ ` is followed by
that command's own output; every line the driver prints begins `# `. The
roots `<target-root>`, `<run>`, `<phase>`, `<repo>` and `<home>` are
declared in the log's first lines. The driver checks its 30 tools with
`command -v` before it makes its directory and refuses an empty tool list
(`specs/0051` ruling L); it reads JSON with `python3 -I -B`.

## gate.log

"gate log checks all as expected: yes" (line 5940), "FINDING lines: 0"
(line 5937), "checks and controls not as expected: 0" (line 5938).

- The environment line: "the root's mount propagation is shared:
  as-expected" (line 492); "exactly one keepalive process is running:
  as-expected" (line 496). "the work tree is clean (no status line):
  as-expected" (line 523).
- The doc commit names ROADMAP.md, specs/0054 and specs/0055 alone, each
  in its message with its blob's sha256 (rule GN); "the three blobs'
  sha256 are the brief's: as-expected" (line 544).
- The code commit: "the code commit names the five files alone:
  as-expected" (line 563); "package.rs and the package directory
  (translate.rs, the write paths) are unchanged (no diff output):
  as-expected" (line 571); "Cargo.lock and every Cargo.toml are
  unchanged (no diff output): as-expected" (line 573); "refs.rs: the
  three renamed lines and the module line alone: as-expected" (line
  598); "no Sheets::None is left under crates or tools (git grep finds
  none, exit 1): as-expected" (line 609); "emend depends on quick-xml
  and zip alone; refs is [] and there is no default feature:
  as-expected" (line 650); "no gate file changed (no output):
  as-expected" (line 678).
- The repair module: "every pub item of repair.rs is pub(crate) (each
  printed line starts pub(crate)): as-expected" (line 624); "repair.rs
  names no I/O module and no package type (grep finds none, exit 1):
  as-expected" (line 627).
- The previous phases' build targets are listed, not removed (lines 680
  to 688). `m10p1-close-dev` appears twice, by its `target` directory
  (line 680) and whole (line 688), with the same byte count: the
  driver's two globs overlap there; no check reads the listing.
- The gate: "the gate printed PASS for each of its nine steps:
  as-expected" (line 701).
- The refs tests (the lexer's 21 and the repair rule's 13): "host:
  exactly 34 tests ran: as-expected" (line 749) and "i686: exactly 34
  tests ran: as-expected" (line 1409), each test by name printing ok;
  the crate's tests with `refs`: "ran exactly 579" on the host (line
  1348) and on i686 (line 2008); the survey's tests "ran exactly 5" on
  both (lines 1364 and 2024). The insertion-then-deletion round trip is
  the test `insertion_then_deletion_gives_the_formula_back`.
- clippy and doc with `-D warnings`, with no feature, `refs` alone,
  `refs` and `rowcol`, and every feature, each exit 0 (lines 2035 to
  2066); clippy over the refs probe exit 0 (line 2070).
- `scripts/msrv.sh`: "eight commands, each exit 0, test counts 545,
  1281, 545, 1281: as-expected" (line 5828).
- The size: "the format probe's sections: 989480" (line 5911); "the
  budget: 989480 - 533216 = 456264, 2488 under the ceiling 458752" (line
  5912); "the refs probe's sections: 996220" (line 5913); "the cost of
  refs: 996220 - 989480 = 6740" (line 5914). Recorded in
  `records/size-m10p2-2026-12-09-7d017f3.md`.
- The text scans: "no non-ASCII byte in any scanned file: as-expected"
  (line 5921) and "no U+2014 in any scanned file: as-expected" (line
  5922), over the two commits' messages and the range's eight files.
- The privacy range scan: "privacy: 2 commit(s), 3185 blob(s) scanned,
  0 finding(s)" (line 5928).
- The "1 ignored" in the crate's test results is the existing
  `archive::tests::zip64_replace_in_an_archive_over_4_gib`, ignored by
  design; no warning is printed.

## Outside the run's checks

The signature, accepted by ruling A 2: `pub(crate) struct Shift { axis,
at, count, insert }`, `pub(crate) enum Repaired { Unchanged, Changed {
text, changed, removed } }` and `pub(crate) fn repair(formula, shift,
sheet, in_sheet) -> Result<Repaired, Unreadable>`; `changed` and
`removed` count disjoint sets. Until P2's write calls it the module
allows dead code outside tests.

The record files (this README, independent-check-1.md and the size
record) are not read by gate.log's scans, which ran before they existed;
they are read by the privacy scan and the ASCII and U+2014 greps run
before the record commit.

## Independent check

The answer of a fresh subagent given only the spec, the diffs, this
README in draft, gate.log and the size record is committed verbatim as
`independent-check-1.md`.

The check read this README and the size record in draft. Its answers:
question 1 YES, question 2 YES, question 3 PARTLY. After its answer only
the answer's sha256 in the files table and this paragraph were added;
nothing else changed. Its notes and disagreements stand in its answer
and are not acted on in this record: the shift's preconditions (`at`
from 1, `count` at least 1) are documented, not asserted, so P2's caller
must hold them; the tree-clean check runs once, at the start of the run;
the statements about the dry runs, `specs/0050` ruling H, the earlier
size record's file name, "stripped" and that the probe does not link the
repair rule have no primary among the files it was given.
