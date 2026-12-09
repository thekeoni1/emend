# Milestone 10 part 1 P2: the reference survey and the agreement run

Spec: `specs/0054-reference-lexer.md`, "The survey", "Acceptance" and
"Phases", with planning's rulings A and B (in the spec) and planning's
ruling C (given 2026-12-08 by message; written into the spec after this record
commit, so the tree stayed clean for the run): C 1, the `refs` probe is
996220 and the agreement's `sheets_not_read` is checked to be 0; C 2,
the agreement test inside the crate is accepted, `translated_formula`
stays `pub(crate)`; C 3, the function list written from memory of the
standard is accepted for this survey, Milestone 11 checks it; C 4, the
corpus and its manifest are read only through a reader printing ids,
extensions, sizes, counts and booleans; C 5, no shellcheck.

| Role | Commit | Subject |
|---|---|---|
| base | 6f9da5e | M10 part 1 P1 record: the reference lexer, gate log and size record |
| doc | 962ea65 | M10 part 1 P2: commit planning docs (0054 rulings A and B, ROADMAP) |
| code | e4f2ed9 | M10 part 1 P2: ruling B 1 and 2, the probe's comment and three edges |
| code | e64878b | M10 part 1 P2: the reference survey and the agreement test |

## Files

| File | What it holds | sha256 |
|---|---|---|
| gate.log | the environment line, the commits and their files, the gate, the tests under `refs` on both targets, the survey's tests, clippy and doc in four feature sets, `scripts/msrv.sh`, the size figures, the survey's controls and its corpus run (the identity), the agreement run, the text scans, the privacy range scan | 1a42d07b099ade19dd50c36aff2981624d3ea44951f29535ebda2d081e7c9b13 |
| survey.txt | the survey's whole output over the corpus: 889 lines by workbook id, 115 `total` lines and 5 `summary` lines, each an id or `total` or `summary`, a key, and a count or yes or no | 276d8cc5eb3d4c7810a3d1d626ed7a8565e099c1bf22bda3f4859be427975e84 |
| agreement.txt | the agreement test's 10 lines: one per workbook with shared members (8), its total and whether it is whole | bb9b1720babb238f42a344f15d3a192a9381589af303dcdc47c72ae89f6f42f2 |
| independent-check-1.md | the independent check's answer, verbatim | (in the commit message) |

The size record this phase adds is
`records/size-m10p1-2026-12-09-e64878b.md`.

gate.log was written by one logged run on
e64878b5299f3f2556f25915b8661eb41ceef75f from 2026-12-09T13:12:00Z to
13:24:28Z (lines 2 and 6456), "script exit status: 0" (line 6458). It
prints the driver as run, with its sha256
d885118cec70ff8e8ca2e2eb3fe3968384ae592541b5f751e0dd8dd2c9b0c2aa (line
11), the driver planning read and diffed against the d2 copy. The run
was started detached by `<phase>/logged.sh` (sha256
fb50e86a8efb4c007504521459782aef90928c3deb177f51a3febd1feba5a8a5, made
from P1's launcher with the corpus directory as its one argument); its
exit file reads 0. The launcher is not part of this record.

survey.txt is the file the logged run wrote at `<run>/survey.tsv`,
copied unchanged in its bytes. The two record files take `.txt`, not
`.tsv`: `.gitignore` ignores `*.tsv` and the gate's hygiene step refuses
a tracked `.tsv` path as an office or spreadsheet extension
(`scripts/check.sh`, `OFFICE_RE`). The independent check read them under
their `.tsv` names, as its answer says; the bytes it read are the bytes
committed (the sha256s in the table). gate.log does not print its id lines or its hash; its
120 `total` and `summary` lines are printed in gate.log under the
command at line 6235 (lines 6236 to 6355), and the run checked every
line of the file has the form above (line 6356). Before this commit the
120 lines were compared with gate.log's and are equal, and the file was
found to hold 39 distinct ids; neither comparison is in a log.

agreement.txt is the driver's own `<run>/gate/agree.lines` (cargo's
output with its `test <name> ... ` prefix taken off) kept to the lines
that begin `agreement` and a tab. gate.log prints the same ten lines
under the command at line 6407; the first of them follows cargo's
`test ... ` prefix on line 6412, which is why the driver strips it.

### The dry runs

Four dry runs preceded the logged run. None is part of this record, and
no committed log prints what this section says: each figure here was
read from that run's own gate.log under `<phase>/dry/dN` (its line 2 for
the start, line 9 for the commit argument, line 11 for the driver's
sha256, its last lines for the outcome) when this README was written.
Each was given `HEAD` (d1 to d3) or e64878b (d4) and printed e64878b as
the code commit.

- d1 (started 2026-12-09T03:13:28Z, driver sha256 01114075...) and d2
  (started 03:26:18Z, driver sha256 d45f4bd7...) were made by the
  previous implementing session, each ending "script exit status: 1".
  d2 ended 124 as expected, 0 not, and 1 FINDING: the `refs` probe at
  996220 where ruling B 1 expected 996300. Ruling C 1 corrected the
  expectation; the driver planning then read, d885118c..., checks
  996220.
- d3 ran driver d885118c... and was interrupted at its start when that
  session closed. Its line 2 reads "run started 2026-12-09T03:40:27Z";
  planning's message gives 2026-12-08 19:40:28 local time (UTC-8), one
  second later. Its gate.log is 833 lines and stops at the first
  `scripts/check.sh` command (sha256
  8ccda0175d3788761ba4ccd10d6a48e868e3da300163c1a19342ed199d4222ee).
  It is an interrupted run, not a failed one, and is left as it is.
- d4 replaces d3: started 2026-12-09T12:58:56Z with driver d885118c...,
  the same file d3 ran and the logged run ran (gate.log line 11); it
  ended "gate log checks all as expected: yes", 126 lines as expected,
  0 FINDING, "script exit status: 0" (6458 lines, sha256
  1219e46ca2de2d1ec408bb4ba7b81528c57c49b14504c64fe16ff53273d3f91e).
  On that outcome the logged run was started once, without a further
  stop, as planning's handoff said.

Log form (`specs/0050` ruling H): a line beginning `$ ` is followed by
that command's own output; every line the driver prints begins `# `.
The roots `<target-root>`, `<run>`, `<phase>`, `<corpus>`, `<repo>` and
`<home>` are declared in the log's first lines. The driver checks its
30 tools with `command -v` before it makes its directory (line 10).

## gate.log

"gate log checks all as expected: yes" (line 6457), "FINDING lines: 0"
(line 6454), "checks and controls not as expected: 0" (line 6455).

- The environment: "the root's mount propagation is shared:
  as-expected" (line 606); "exactly one keepalive process is running:
  as-expected" (line 610).
- The commits (lines 627 to 630): the code commit is HEAD (line 636)
  and the tree is clean (line 638). The doc commit names ROADMAP.md and
  specs/0054 alone, each with its blob's sha256 (lines 643, 652 and 653).
  Ruling B's commit names `refs.rs`, its tests and the
  `refs` probe alone (line 668), and the probe's changed lines are doc
  comment lines alone (line 688). The survey's commit names its seven
  files alone (line 707); "translate.rs and package.rs are unchanged
  (no diff output): as-expected" (line 715); Cargo.lock gains the
  tool's own entry alone (line 748); "emend: quick-xml and zip alone,
  refs [], no default; the tool: emend with refs, quick-xml, zip, not
  published: as-expected" (line 776); "no gate file changed (no
  output): as-expected" (line 822).
- The previous phases' build targets are listed, not removed (lines
  824 to 831).
- The gate: "the gate printed PASS for each of its nine steps:
  as-expected" (line 844).
- The tests: the lexer's tests, "host: exactly 21 tests ran" (line 879)
  and "i686: exactly 21 tests ran" (line 1513), each by name printing
  ok; the crate's tests with `refs`, exactly 566 on the host (line 1465)
  and on i686 (line 2099); the survey's tests, exactly 5 on each (lines
  1481 and 2115).
- clippy with `-D warnings` and doc with `-D warnings`, with no
  feature, `refs`, `refs,rowcol` and every feature, each exit 0 (lines
  2126 to 2157); clippy over the `refs` probe and over the survey, exit
  0 (lines 2161 and 2165).
- `scripts/msrv.sh`: "its last line is PASS msrv 1.89" (line 5896);
  "eight commands, each exit 0, test counts 545, 1268, 545, 1268"
  (line 5897).
- The size: "the format probe's sections: 989480" (line 5980); "the
  budget: 989480 - 533216 = 456264, 2488 under the ceiling 458752"
  (line 5981); "the refs probe's sections: 996220" (line 5982); "the
  cost of refs: 996220 - 989480 = 6740" (line 5983); "the refs probe's
  sections are 996220 (ruling C 1): as-expected" (line 5987). Recorded
  in `records/size-m10p1-2026-12-09-e64878b.md`.
- The survey's controls over fictional workbooks, then its corpus run:
  "it read 39 workbooks and no other file: as-expected" (line 6357);
  "the identity: 264910 texts read, 264910 texts equal" (line 6359);
  "the identity is whole: as-expected" (line 6361); "lexer errors over
  the corpus: 0" (line 6362); "ruling A 3: quoted qualifiers whose path
  holds ':' and no bracket: 0" (line 6363). The headline counts follow
  (lines 6364 to 6391), among them 262919 plain formulas, 541 shared
  members, 523545 reference spans, 4434 structured references, 6568
  function names (207 counted as "other", 0 with a prefix), and calls of
  `INDIRECT` 0, `OFFSET` 1, `ADDRESS` 0, `ROW` 273, `COLUMN` 13.
- The agreement: with `EMEND_AGREEMENT_CORPUS` unset the test prints
  its skip line alone (control, line 6405); over the corpus it exits 0
  (line 6427); its total reads 39 workbooks, 0 unreadable (line 6431),
  0 sheets not read (line 6432), and its members equal the survey's
  shared members (line 6433); "agreement: 541 members, 541 agree, 0
  differ, 0 both refuse, 0 with their own text, 0 without a master"
  (line 6434); "the agreement is whole: as-expected" (line 6435).
- The text scans: "no non-ASCII byte in any scanned file: as-expected"
  (line 6438) and "no U+2014 in any scanned file: as-expected" (line
  6439), over the three commits' messages and the range's files.
- The privacy range scan: "privacy: 3 commit(s), 3174 blob(s) scanned,
  0 finding(s)" (line 6445).

## Outside the run's checks

The survey's list of built-in function names was written from memory
of ECMA-376 Part 1 (18.17.7), with no copy of the standard here to
check it against (ruling C 3: accepted for this survey; Milestone 11
checks it). A built-in function missing from the list is counted under
`function.other` (207 uses), not lost. The independent check found that
`tools/ref-survey/src/functions.rs` line 3 says the list is "Written
from the standard's list for this tool", and e64878b's message says it
was "written from ECMA-376 Part 1, 18.17.7"; both overstate the source,
since no copy of the standard was read. Recorded here for planning; no
code or message is changed in this record commit.

The record files (this README, survey.txt, agreement.txt,
independent-check-1.md and the size record) are not read by gate.log's
scans, which ran before they were copied here. Before the record commit
they were grepped for non-ASCII bytes and U+2014; the privacy range scan
over the record commit runs after it.

## Independent check

The answer of a fresh subagent given only the spec, ruling C's text,
the diffs and messages, this README in draft, gate.log, survey.txt
and agreement.txt (under their `.tsv` names) and the size record is committed verbatim as
`independent-check-1.md`.

The check read this README and the size record in draft. After its
answer, and nothing else changed: the dry-run section was rewritten to
say that no committed log prints its figures, to name each dry run's
driver sha256 and commit, and to give d3's start in both time forms
(the check's mismatch); the opening paragraph no longer describes the
handoff; the paragraph on the functions list gained the check's finding
on the source comment; the two record files were renamed from
`.tsv` to `.txt` (the paragraph after the files table); one long line in the gate.log section was
wrapped; the size record now names where its carried statements come
from (the commit of P1's size record, P1's size record itself, and the
`size-probe` manifest at e64878b). The check's disagreements stand in
its answer.
