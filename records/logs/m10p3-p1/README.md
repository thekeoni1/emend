# Milestone 10 part 3 P1: the rename and removal rules on one formula

Spec: `specs/0056-reference-repair-sheets.md`, "The rule on a rename",
"The rule on a removal", "Acceptance" (first bullet and the size bullet)
and "Phases", with planning's rulings A and B on P1, written at the end of
the spec (committed in eef5f96 and a75cfe1), and planning's ruling C, the
word for this logged run, which goes into the spec after this record
commit.

| Role | Commit | Subject |
|---|---|---|
| base | 797163c | M10 part 2 close-out record: pre and post logs, push output, check |
| doc | 025f396 | M10 part 3 P1: commit planning docs (0055 rulings L and M, close-out verification; 0056; ROADMAP) |
| code | 2004cec | M10 part 3 P1: the rename and removal rules on one formula |
| doc, ruling A | eef5f96 | M10 part 3 P1: commit planning docs (0056 ruling A) |
| fix, ruling A | 0597d12 | M10 part 3 P1: ruling A 1 and A 2, the narrowed quoting rule |
| doc, ruling B | a75cfe1 | M10 part 3 P1: commit planning docs (0056 ruling B) |
| fix, ruling B | 127f321 | M10 part 3 P1: ruling B, an A1 form needs at least one digit |

## Files

| File | What it holds | sha256 |
|---|---|---|
| gate.log | the environment line, the six commits and their files, the repair module's visibility and imports, the gate, the refs tests and the survey's tests on both targets, clippy and doc in four feature sets, `scripts/msrv.sh`, the size figures, the text scans, the privacy range scan, the tree clean at the end, the null-byte scan | f481d477fc5b20b461f23433d6596a720a30064034d9ec836dcb7cd929ea7744 |
| m10p3-p1-verify.sh | the driver as run | 09bd6fd6465d0de1bae1a78a2924d222927b8e95a6d5e49e186b2a1bc2bd99d9 |
| independent-check-1.md | the independent check's answer, verbatim | 2f90bc59d96d3d2160a02153c8325cdfa3baec02d87d1f9b0ed365c3ead8f756 |

The size record this phase adds is
`records/size-m10p3-2026-12-10-127f321.md`.

gate.log was written by one logged run on
127f321f8d8fda220088304387e567f0901effb7 from 2026-12-10T00:08:38Z to
00:21:06Z (lines 2 and 6704), "script exit status: 0" (line 6706). It
prints the driver as run, with its sha256 (line 10), the same as the
file `m10p3-p1-verify.sh` here.

## What P1 built

Two functions in `crate::refs::repair`, beside part 2's `repair`, with no
I/O and no package type, both `pub(crate)`:

- `rename_qualifiers(formula, old, new) -> Result<Requalified, Unreadable>`
- `remove_qualifiers(formula, removed) -> Result<Requalified, Unreadable>`
- `enum Requalified { Unchanged, Changed { text, qualifiers } }`

Both read the formula with the lexer and rewrite every qualifier that
names the one sheet (no other workbook; ASCII case; doubled quotes
undone), on every span kind: reference, name, function, structured
reference and error literal. Everything else is copied byte for byte.
The rename writes the new name bare or quoted by the quoting rule; the
removal writes `#REF`, so `Data!A1` becomes `#REF!A1`. A qualifier whose
bytes the rule would not change is not rewritten and not counted. Until
P2's write paths call them, the items allow dead code outside tests.

The quoting rule as built, after rulings A 1 and B: a new name is written
bare only when the lexer reads `<name>!A1` as one reference whose
unquoted qualifier is the whole name; every character is `_` or
alphanumeric and the first is not numeric; it is not one to three ASCII
letters followed by one or more ASCII digits; it is not an R1C1 form
(`R`, `C`, `RC`, `R` or `C` and digits, `R` digits `C` digits or
nothing, `RC` and digits), without regard to ASCII case; and it is not
`TRUE` or `FALSE`, without regard to ASCII case. Otherwise it is quoted,
each apostrophe doubled.

Fourteen tests in `refs::repair::tests` cover it, among them the table
`the_quoting_rule_name_by_name` (each condition with its nearest bare
neighbour), the rename round trip, the read-back of a removed qualifier
as the deleted-sheet kind, and `every_text_either_rule_changes_is_read_by_the_lexer`
(ruling A 2: 70 texts, the qualified name and the qualified error literal
on a removal included; the lexer read every one).

## The dry runs before it, and why three

Three dry runs preceded it; their logs are not part of this record. Each
ended "yes" with 0 "no", 0 FINDING and exit 0, 30 of the checks
controls.

- d1, on 2004cec with the driver at sha256
  f019097eba8457efff93581d1a8467e085d6a54210b47ed647e8355422fa6752: 118
  as expected. At that stop the implementer reported seven cases the spec
  left open or where Excel may differ, the first being that the spec's
  quoting rule wrote names such as `A1`, `R1C1` and `TRUE` bare.
- Planning's ruling A narrowed the quoting rule (A 1), asked for the
  read-back test (A 2) and settled the other cases (A 3 to A 6), so the
  code changed: doc eef5f96, fix 0597d12. d2, on 0597d12 with the driver
  at sha256 9c44621ecda35a28899254fb4ffcd02828b1bf77b0a0b1268f3703a5899db8bb:
  125 as expected. The implementer had read A 1's third condition as
  counting a name of letters alone, the reading that quotes more, and
  asked.
- Planning's ruling B: at least one digit. Doc a75cfe1, fix 127f321. d3,
  on 127f321 with the driver at sha256
  09bd6fd6465d0de1bae1a78a2924d222927b8e95a6d5e49e186b2a1bc2bd99d9: 132
  as expected. Planning gave the word (ruling C) on the driver's diff
  against d2's; the logged run used the same driver unchanged.

Each driver change followed the new commits and counts and nothing else.

## Cases that go to part 5

Part 5's Excel comparison takes these, from ruling A:

- Where Excel's quoting differs from the rule above (A 1): quoting more
  or less, never a change of meaning.
- What Excel writes for a qualified defined name, and a qualified error
  literal, when the sheet is removed (A 2); the rule writes `#REF!` in
  the qualifier's place on every span kind.

Settled without code at P1: ASCII case alone in matching, joining the
limits the README states at P3 (A 3); a workbook index of 0 is another
workbook and left as written (A 4); the count is of qualifiers whose
bytes changed (A 5); P2 adds a sibling that also counts sheet-range
references naming the sheet, as part 2's counting function does (A 6).

## gate.log

"gate log checks all as expected: yes" (line 6705), "FINDING lines: 0"
(line 6702), "checks and controls not as expected: 0" (line 6703): 132
checks as expected, 30 of them controls.

- The environment: "ANTHROPIC_API_KEY is unset: as-expected" (line 569);
  "the root's mount propagation is shared: as-expected" (line 572);
  "exactly one keepalive process is running: as-expected" (line 576).
- The commits: "each of the six has one parent: as-expected" (line 608);
  "ruling B's fix commit is HEAD: as-expected" (line 609); "the work tree
  is clean at the start (no status line): as-expected" (line 611).
- The P1 doc commit: numstat (line 622) and "the three blobs' sha256 are
  the brief's: as-expected" (line 637).
- The first code commit names `refs/repair.rs` and `refs/repair/tests.rs`
  alone (line 650); package.rs and the package directory unchanged (line
  652); Cargo.lock and every Cargo.toml unchanged (line 654); the one
  removed line of repair.rs is the use list's, back with `Span` (line
  797); tests.rs lines added only (line 1087).
- Ruling A's doc commit: numstat 41 0 (line 1094), the blob's sha256 the
  brief's (line 1096); its fix names the same two files alone (line
  1105). Ruling B's doc commit: numstat 18 0 (line 1112), the blob's
  sha256 the brief's (line 1114); its fix names the same two files alone
  (line 1123).
- The repair module: every pub item `pub(crate)` (line 1138); the two
  rules and their result type `pub(crate)` (line 1139); no I/O module
  and no package type (line 1141). "emend depends on quick-xml and zip
  alone; refs is [] and there is no default feature: as-expected" (line
  1164); "no gate file changed (no output): as-expected" (line 1192).
- The gate: "the gate printed PASS for each of its nine steps:
  as-expected" (line 1221).
- The refs tests: "exactly 49 tests ran", each named test ok, P1's 14
  among them, on the host (lines 1284 to 1286) and on i686 (lines 1990
  to 1992); the crate's tests with `refs` "ran exactly 596" (lines 1901
  and 2607); the survey's "ran exactly 17" (lines 1930 and 2636).
- clippy and doc with `-D warnings` in four feature sets, each exit 0
  (lines 2648 to 2679); clippy over the refs probe exit 0 (line 2683).
- `scripts/msrv.sh`: "its last line is PASS msrv 1.89" (line 6526);
  "eight commands, each exit 0, test counts 545, 1324, 545, 1324:
  as-expected" (line 6527).
- The size: lines 6668 to 6674, recorded in
  `records/size-m10p3-2026-12-10-127f321.md`; the format probe 989480
  and the budget 456264 checked, the other figures the same as at part 2
  P3.
- The text scans, over the six messages and the range's 5 files (line
  6676): no non-ASCII byte (line 6677), no U+2014 (line 6678).
- The privacy range scan: "privacy: 6 commit(s), 3219 blob(s) scanned,
  0 finding(s)" (line 6684).
- "the work tree is clean at the end (no status line): as-expected"
  (line 6690); "HEAD is still the code commit: as-expected" (line 6691);
  the null-byte scan finds no output file holding the warning (line
  6698).
- The "1 ignored" in the crate's test results is the existing
  `archive::tests::zip64_replace_in_an_archive_over_4_gib`, ignored by
  design; no compiler warning is printed.

Log form (`specs/0050` ruling H): a line beginning `$ ` is followed by
that command's own output; every line the driver prints begins `# `. The
roots `<target-root>`, `<run>`, `<phase>`, `<repo>` and `<home>` are
declared in the log's first lines. The driver checks its 30 tools with
`command -v` (line 9).

## Outside the run's checks

The record files (this README, the size record and
independent-check-1.md) are not read by gate.log's scans, which ran
before they existed; they are read by the hygiene step, the privacy
scan's email pattern and the ASCII and U+2014 greps before the record
commit, and by the privacy range scan after it.

## Independent check

The answer of a fresh subagent given only the spec, the diff
797163c..127f321, this README in draft, gate.log and the size record is
committed verbatim as `independent-check-1.md`.

The check read this README and the size record in draft. Its answers:
question 1 YES, question 2 YES, question 3 PARTLY. After its answer only
the answer's sha256 in the files table and this paragraph were added;
nothing else changed. Its notes and disagreements stand in its answer and
are not acted on in this record: no table row in which the lexer's test
alone decides; no test of a workbook index of 0 (ruling A 4), nor of a
qualifier on a function or structured-reference span; `x2024` itself
not in the table; a test comment above the wrong row; the doc commit
025f396 carrying part 2's close-out documents; the size record's "every
figure the same as at part 2 P3" wider than its primaries (only the refs
probe's and the repair cost's earlier figures are in the log), and its
"compiled only with refs", the m8p2 record and the profile's place with
no primary here; the dry runs' facts and the earlier drivers' hashes
with no primary among the files it was given.
