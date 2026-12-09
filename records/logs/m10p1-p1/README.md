# Milestone 10 part 1 P1: the reference lexer under the feature refs

Spec: `specs/0054-reference-lexer.md`, "The feature", "The lexer",
"Acceptance" and "Phases", with planning's ruling A on P1 (given
2026-12-08 in the planning session; written into the spec after this
record commit): the public shape accepted as proposed, `Unreadable` its
own type, the lexer's cases (a) to (i) accepted as coded, the environment
line as written, the gate not compiling `refs` in P1 accepted, a size
record file, the previous phases' targets listed only.

| Role | Commit | Subject |
|---|---|---|
| base | bab1e82 | M9 close: commit planning docs (file modes accepted, milestone done) |
| doc | d049619 | M10 part 1: commit planning docs (0054, ROADMAP, CLAUDE.md definition) |
| code | 26f1e66 | M10 part 1 P1: the reference lexer under the feature refs |

## Files

| File | What it holds | sha256 |
|---|---|---|
| gate.log | the environment line, the commits, the gate, the refs tests on both targets, clippy and doc in three feature sets, `scripts/msrv.sh`, the size figures, the text scans, the privacy range scan | f3026c70783a6da941923d3d6566f7f6ad838d8949840668a7f9dfd4bc4282da |
| independent-check-1.md | the independent check's answer, verbatim | b500fac88c29c36316cb6cd4a96641ae94ee7275d65e0a9b173aaa2f902dbb45 |

The size record this phase adds is `records/size-m10p1-2026-12-09-26f1e66.md`.

gate.log was written by one logged run on
26f1e66e94927298c6116e04c428eb3ad5dc3a9e from 2026-12-09T02:32:55Z to
02:44:18Z (lines 2 and 5740), "script exit status: 0" (line 5742). It
prints the driver as run, with its sha256
d7d62c6e69f285a1b99ad42d4235e77ef682738d1d2bc57a02844f0627f69e86 (line
10). One dry run, d1, preceded it on the same commit with the same driver;
it ended "no" on the two environment checks alone (propagation private,
no `sleep 2147483647` keepalive), which the maintainer and planning put
right before the logged run (ruling A 4). The dry run's log is not part
of this record.

Log form (`specs/0050` ruling H): a line beginning `$ ` is followed by
that command's own output; every line the driver prints begins `# `. The
roots `<target-root>`, `<run>`, `<phase>`, `<repo>` and `<home>` are
declared in the log's first lines. The driver checks its 30 tools with
`command -v` before it makes its directory and refuses an empty tool list
(`specs/0051` ruling L); it reads JSON with `python3 -I -B`.

## gate.log

"gate log checks all as expected: yes" (line 5741), "FINDING lines: 0",
"checks and controls not as expected: 0".

- The environment line: "the root's mount propagation is shared:
  as-expected" (line 452); "exactly one keepalive process is running:
  as-expected" (line 456).
- The commits and the files: the doc commit names CLAUDE.md, ROADMAP.md
  and specs/0054 alone, each in its message with its blob's sha256 (rule
  GN); the code commit names its six files alone; under the crate's src
  and template only lib.rs and the two refs files changed;
  "translate.rs is unchanged (no diff output): as-expected" (line 528);
  Cargo.lock unchanged; "emend depends on quick-xml and zip alone; refs
  is [] and there is no default feature: as-expected" (line 589); "no
  gate file changed (no output): as-expected" (line 617).
- The previous phases' build targets are listed, not removed (lines 619
  to 624; ruling A 7).
- The gate: "the gate printed PASS for each of its nine steps:
  as-expected" (line 637). `scripts/check.sh` does not compile `refs`
  in this phase (no workspace member enables it; ruling A 5); the steps
  below cover it.
- The lexer's tests: "host: exactly 19 tests ran: as-expected" (line
  670) and "i686: exactly 19 tests ran: as-expected" (line 1284), each
  test by name printing ok; the crate's tests with `refs`: "host: the
  crate's tests with refs ran exactly 564: as-expected" (line 1254) and
  "i686: the crate's tests with refs ran exactly 564: as-expected"
  (line 1868). The identity of the joined spans is asserted over the
  fictional set by the test `joined_spans_are_the_input_for_every_formula_here`;
  the corpus runs are P2's.
- clippy and doc with `-D warnings`, with no feature, with `refs` alone
  and with every feature, each exit 0; clippy over the refs probe exit 0.
- `scripts/msrv.sh`: "eight commands, each exit 0, test counts 545,
  1264, 545, 1264: as-expected" (line 5630).
- The size: "the format probe's sections: 989480" (line 5713); "the
  budget: 989480 - 533216 = 456264, 2488 under the ceiling 458752"
  (line 5714); "the refs probe's sections: 996300" (line 5715); "the
  cost of refs: 996300 - 989480 = 6820" (line 5716). Recorded in
  `records/size-m10p1-2026-12-09-26f1e66.md`.
- The text scans: "no non-ASCII byte in any scanned file: as-expected"
  (line 5722) and "no U+2014 in any scanned file: as-expected" (line
  5723), over the two commits' messages and the range's nine files.
- The privacy range scan: "privacy: 2 commit(s), 3163 blob(s) scanned,
  0 finding(s)" (line 5729).

## Outside the run's checks

The lexer's public shape (planning's ruling A 1): `emend::refs::spans`
returning `Span`s with `Kind`, `Reference`, `Form`, `Component`, `Axis`,
`Qualifier` and `Sheets`, each `#[non_exhaustive]`, and the error
`Unreadable`. Part 2 renames `Sheets::None`. A quoted qualifier whose
path holds `:` and no bracket reads as a sheet range; P2's survey counts
it (ruling A 3).

The probe's source header (`tools/size-probe/src/bin/probe-emend-refs-write-xml.rs`,
committed in 26f1e66) says the format probe's work runs "then"
`refs::spans`; the code lexes first and exits 2 on an unreadable text
before the format probe's work. A wording slip in a doc comment, found
by the independent check; recorded here, not fixed in this record
commit (a code change is planning's to rule).

The record files (this README, independent-check-1.md and the size
record) are not read by gate.log's scans, which ran before they
existed; they are read by the privacy scan and the ASCII and U+2014
greps run before the record commit (independent check, question 2).

## Independent check

The answer of a fresh subagent given only the spec, the diffs, this
README in draft, gate.log and the size record is committed verbatim as
`independent-check-1.md`.

The check read this README and the size record in draft. After its
answer, and nothing else changed: the size record's citations of the
`size -A` figures now name the `Total` and `.text` lines (5669, 5697,
5655, 5683) where the draft named the command lines; its probe row now
gives the order the code runs (the lexer first); it cites line 4388 of
`records/logs/m9p3-p1/gate.log` for 989480; this README gained the two
paragraphs above this section, the answer's sha256 in the files table
and this paragraph. The check's disagreements stand in its answer:
question 2 PARTLY (the record files outside gate.log's scans; the
manifest comment's style has no log line) and question 3 PARTLY (the
size record's command-line citations, now fixed; statements about the
dry run, `specs/0050` ruling H and other records that are not among the
primaries it was given).
