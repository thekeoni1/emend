# 0061: Milestone 11 part 1, the calculation survey and the parser

Status: APPROVED 2026-12-12 (the maintainer, in the planning
session: "agree", decisions 1 to 3 A). Follows `specs/0060`.
DONE and PUSHED 2026-12-12 (main at 0228977, no tag).

Milestone 11 builds `emend-calc`, a crate that evaluates formulas
and recalculates a workbook after an edit (`ROADMAP.md`,
Milestone 11, decisions of 2026-12-12). Part 1 measures what the
corpus formulas need and builds the parser every later part
stands on. It evaluates nothing.

## Goal

1. A survey over the corpus says, per workbook and in total, what
   each formula needs to be evaluated and whether Excel stored a
   value to compare with.
2. `emend-calc` exists in the workspace with an expression parser
   on emend's reference lexer. Every corpus formula parses, or is
   refused under a counted class.
3. emend itself changes only if the parser needs something the
   lexer does not give, and then by a ruling.

## Decisions (the maintainer, 2026-12-12: 1 A, 2 A, 3 A)

1. Where the parser lives. A (recommended): in `emend-calc`, on
   `emend::refs::spans` with emend's `refs` feature. emend gains
   no code and the core's budget does not move. B: in emend
   behind a new feature, so a consumer can parse without the
   calculation crate.
2. The parser's proof over the corpus. A (recommended): the tree
   printed back equals the formula's text byte for byte, for
   every corpus formula the lexer reads, as the lexer's own
   identity round trip did. B: the formula parses, and nothing is
   said of printing.
3. What a formula outside the grammar does. A (recommended): the
   parser returns a refusal with a class; the survey counts each
   class; no formula panics. A class with more than a handful of
   corpus formulas is brought back to the maintainer before part
   2.

## The survey (P1)

A tool in the workspace, `tools/calc-survey`, reads each corpus
workbook through emend and prints ids, keys, counts, booleans and
listed function names only (`specs/0054`, the survey's printing
rule). No formula text, sheet name, defined name or cell value is
printed.

Per workbook and in total it counts formulas by:

- what they hold: operators alone; listed functions; a name
  outside the standard's function list; a defined name; a table
  reference; a reference to another sheet; a reference to
  another workbook; an array formula; a shared formula's member;
- the cached value beside them: a number, a text, a boolean, an
  error, or none;
- a volatile function among the 53 (`TODAY`, `OFFSET` and any
  other the list holds);
- the operators and literal kinds used, each by count;
- nesting depth and argument count, as a largest value and a
  distribution in fixed bands;
- the cells a formula reads: a count of references, and the
  largest area by cell count.

The record states, from those counts, how many formulas part 2
(no function), parts 3 and 4 (listed functions) and part 5
(names, tables, shared members) can first be compared with their
cached values.

## The parser (P2)

- `crates/emend-calc`: a workspace member, `publish = false`
  until part 6, edition and MSRV as emend's, depending on emend
  (feature `refs`) and on nothing else. No `unsafe`.
- The grammar: numbers, texts, booleans, error values, array
  constants; the arithmetic, comparison, concatenation and
  percent operators with Excel's precedence and associativity;
  unary plus and minus; the range, union and intersection
  operators; function calls with empty arguments kept; cell,
  area, row, column, sheet-qualified and table references as the
  lexer gives them; names.
- The tree keeps each token's place in the text, so it can be
  printed back (decision 2) and so an error names a position.
- Depth is bounded: a formula nested deeper than a stated limit
  is refused under its own class. The static 32-bit target has a
  small stack.
- Tests on both targets: precedence and associativity cases, one
  per operator pair that differs; each refusal class; the
  print-back identity over a generated set.
- The corpus proof: every formula text the lexer reads is parsed;
  the log prints formulas read, parsed, printed back equal, and
  refused by class. Unequal is a FINDING and a stop.
- Size: `emend-calc`'s cost is measured by a probe of its own in
  part 2, when it first evaluates. Part 1 prints the parser's
  section bytes for information and sets no ceiling.

## Acceptance

- The survey record committed; its totals agree with Milestone
  10 part 1's survey where the two count the same thing (cell
  formulas 262987). The cells' function calls are at most that
  survey's 6568, which counts every formula place (ruling A 3).
- The parser's corpus proof: 0 unequal; every refusal counted
  under a class.
- The gate passes on both targets with the new member; the core's
  budget figure unchanged; the root lock file gains
  `emend-calc` and no other package.

## How each phase runs

As `specs/0060`'s phases ran: a doc commit (rule GN), the code,
one dry run, planning's word, one logged run, an independent
check, the record commit, local. The corpus is private: a log
names workbooks by id and prints counts, booleans and listed
function names only.

## Phases

| Phase | Scope | Status |
|---|---|---|
| P1 | the survey tool and its record | DONE 2026-12-12 (doc 9d39a10, code 674f51a, record ae1ba27 local; ruling A) |
| P2 | the crate, the parser, its tests and corpus proof | DONE 2026-12-12 (doc 09ad946, code 8a3020c, record 53cafde local; rulings B, C) |
| Close | the close-out push | DONE and PUSHED 2026-12-12 (main at 0228977, no tag; record 73c9552 local; rulings D, E) |

## Out of scope

Evaluation of anything. The dependency graph. A published
release. Any change to emend's public API without a ruling.

## Planning ruling A: P1's dry runs and the word (2026-12-12)

Read from primaries: doc commit 9d39a10 (parent 6af5463; three
blobs equal to the brief's hashes), code commit 674f51a (the
tool's four files, the root manifest's one member line, the lock
file's one new package), the tool's `main.rs` and every print and
panic path of the other two sources, the driver 4dc7f5d4... (395
lines, read in full), dry2 run.log ad0006f0... (980 lines, 49 as
expected, 0 not, 1 FINDING, STOP 0, exit status 0, nine gate PASS
lines, 30 tests on each target, 0 home paths) and the survey's
output d6b96f2c... (1254 lines, the same bytes in both dry runs;
planning's own check found no line outside the allowed forms).

1. The word is given for the one logged run with this driver
   unchanged.
2. Two dry runs were made where the brief named one. The first
   had three faults, all in the driver and each named in the stop
   report; the survey's output is byte for byte the same in both.
   Accepted. The record's README states both dry runs and the
   three faults.
3. The function-call figure. The spec's acceptance named 6568 as
   a figure the two surveys count alike. That was planning's
   error: 6568 is Milestone 10 part 1's count over every formula
   place, and this survey counts worksheet cells alone. The two
   do not count the same thing. The acceptance is amended: cell
   formulas 262987 agree; the cells' function calls, 5665, are at
   most 6568. The FINDING line stays in the log as written, with
   no stop. The survey is not extended to other places: the
   calculation crate evaluates cell formulas, and a defined
   name's formula is read when a cell formula follows it (part
   5).
4. The counting rules 1 to 12 printed by the tool are accepted as
   written. `plan.kept.volatile` means a formula whose stored
   value cannot be compared, and says nothing of whether the
   function is evaluated.
5. `zip` as a dev-dependency of the tool, pinned as the core pins
   it and already in the lock file, is accepted. The lock file
   gains one package.
6. The record commit holds the record, the survey's output, the
   log, the driver and the independent check.
7. A statement for the later parts: the cells' formulas call 41
   of the standard's listed functions. Milestone 10 part 1
   counted 53 over every formula place.

## Planning verification: P1 (2026-12-12)

Read from primaries, not from the report.

- Record commit ae1ba27, parent 674f51a, six files. Each blob's
  sha256 equals the report's: the record
  `records/calc-survey-2026-12-12-674f51a.md` f0ffa1d2...; under
  `records/logs/m11p1-p1/` the log 32cbbd9d..., the survey's
  output d6b96f2c... (the dry runs' bytes), the driver
  4dc7f5d4... (the one the word named), the README 111172a3...
  and the independent check b3cba66c....
- The committed log is byte for byte the file the logged run
  wrote (`cmp`): 980 lines, 49 as expected, 0 not, 1 FINDING (the
  function-call line of ruling A 3), STOP 0, exit status 0, the
  target removed.
- The six files hold no home path and no non-ASCII byte.
- Planning's own `scripts/privacy.sh --range 3f3f6b6..HEAD`: 4
  commits, 3389 blobs, 0 findings.
- The independent check answered yes to its three questions. Its
  remark stands as a statement: the "at most 6568" acceptance has
  no as-expected line of its own in the log, and shows through
  the FINDING line and STOP 0.

The survey's totals, for the later parts:

| Count | Formula cells |
|---|---|
| formula cells (262987 texts and 541 shared members) | 263528 |
| a stored number, text or error beside the formula | 263528 |
| part 2 can compare (no function) | 260730 |
| parts 3 and 4 can compare (listed functions) | 838 |
| part 5 can compare (names, tables, shared members) | 1613 |
| kept: a function outside the standard's list | 271 |
| kept: a volatile function | 70 |
| kept: an array formula | 5 |
| kept: a reference to another workbook | 1 |

The lexer read every formula text. The deepest nesting is 4 and
the most arguments in one call 24.

P1 is DONE.

## Planning ruling B: P2's brief (2026-12-12)

1. The survey found no formula the lexer could not read and a
   deepest nesting of 4. The parser's depth limit is the
   implementing session's to choose and state; it is at least 64
   and is tested at the limit and one past it on both targets.
2. The public API of `emend-calc` in this part is the parser
   alone: a parse function over a formula's text, the tree, the
   refusal with its class and position, and a function that
   prints a tree back. Nothing evaluates. The names are the
   implementing session's to propose in its stop report, for
   planning's ruling before part 2 builds on them.
3. The corpus proof is run by a tool in the workspace, not by the
   crate's tests, and prints ids, counts, booleans and refusal
   class keys only. It reads the formula texts as the survey
   does, cells alone, so its "formulas read" is 262987.
4. A formula text is printed back from the tree, not from a kept
   copy of the input: the tree holds no string of the whole
   formula. Whitespace and the case of names are kept by the
   tokens that carry them.
5. `emend-calc` is `publish = false`, depends on emend with
   `refs` and on nothing else, has no `unsafe`, and builds and
   tests on both targets. The root lock file gains `emend-calc`
   and the proof tool and no other package. `crates/emend` is
   unchanged; if the parser needs something the lexer does not
   give, stop and report.

## Planning ruling C: P2's dry run and the word (2026-12-12)

Planning read from primaries: 09ad946 (parent ae1ba27; the two blobs
equal 40b84395... and 3280f5d4...), 8a3020c (nine files; the lock gains
emend-calc alone; crates/emend unchanged since 3f3f6b6; the one
"unsafe" is the forbid line), the driver 18617e32... in full (512
lines), parser.rs and proof.rs in full, and the dry log 428a00a7...
(1120 lines; 63 as-expected, 0 no, 0 FINDING, STOP 0, exit 0, nine
PASS, 17 and 33 tests on each target, 0 home paths, ASCII alone).
proof.txt fba4668d...: read 262987 = P1's formula.texts, parsed
262987, equal 262987, unequal 0, refused 0. Budget 456360; parser
24164 for information (417488 - 393324).

1. The word: ONE logged run with the driver unchanged, the independent
   check, the record commit local, then STOP.
2. The API names are accepted as proposed: `parse`, `print_back`,
   `MAX_DEPTH`, `Formula`, `Token`, `Expr` and its variants, `Step`,
   `Binary`, `Prefix`, `Argument`, `Array`, `Row`, `Element`,
   `Refusal`, `Class` with `key()` and `ALL`. They are not frozen: the
   crate is unpublished until part 6 and part 2 may change them with a
   ruling.
3. Depth limit 64 accepted, with the non-recursive parser, print-back
   and drop. The 64 KiB stack test stays as a permanent test.
4. The nine refusal classes are accepted. No class holds a corpus
   formula, so decision 3 brings nothing to the maintainer.
5. The proof as a mode of calc-survey, not a new package, is accepted:
   it reads the survey's own formula texts through the same reader.
6. rust-version: the workspace pin stands while the crate is
   unpublished. Part 6 sets emend's floor (1.89) on emend-calc and puts
   it under the msrv job before it is published.
7. The hand trial build of the two consumers before the dry run is
   noted. It was not a run of the driver and counts as none. The record
   README says it happened.
8. The parser accepts an intersection between any two operands (two
   numbers, two texts). That is a matter for evaluation: part 2 decides
   what such a tree evaluates to. No change now.
9. The lexer's error-literal rule (a `/`, letters and digits after `#`
   are taken, so a division written directly after `#N/A` joins the
   literal and a reference or function there is not seen) is a FINDING
   against crates/emend's `refs`. It is recorded in the P2 record's
   README as found, with the two test lines that show it. No change in
   part 1. Planning scopes the fix (the lexer matches Excel's error
   names exactly) as the first phase of part 2 and tells the
   maintainer. The corpus holds 0 error literals.
10. The check's remark on ruling B 5: the lock gains `emend-calc`
    alone because the proof is a mode of calc-survey (C 5). B 5's
    wording is superseded by C 5.

## Planning verification: P2 (2026-12-12)

Record commit 53cafde (parent 8a3020c), local. Planning read:

- the six blobs, each with the sha256 the report gave: the record
  0e6f1356..., README fe029270..., check 98464fc2..., driver
  18617e32... (the one read in full for ruling C), proof.txt
  fba4668d... (the dry run's, byte for byte), run.log 301070b7...;
- the committed log against the logged run's file with `cmp`: equal;
- the log: 1120 lines, 63 as-expected, 0 no, 0 FINDING, STOP 0,
  script exit status 0, nine PASS, 0 home paths;
- the six files: ASCII alone; the one home-path line is the check
  quoting its own grep pattern;
- planning's own privacy scan over 3f3f6b6..HEAD: 7 commits, 3406
  blobs, 0 findings; `ANTHROPIC_API_KEY` absent.

| Figure | Value |
| --- | --- |
| formula texts read (P1's `formula.texts`) | 262987 |
| parsed | 262987 |
| printed back equal | 262987 |
| printed back unequal | 0 |
| refused (nine classes, each 0) | 0 |
| the core's budget | 456360 |
| the parser's section bytes, for information | 24164 |

The independent check answered yes to its three questions with four
observations and no disagreement. P2 is DONE. The lexer finding of
C 9 goes to part 2.

## Planning ruling D: the close-out's brief (2026-12-12)

1. The doc commit holds this spec and ROADMAP as planning supplies
   them (rule GN), and nothing else. No README, CHANGELOG or
   docs sentence changes: `emend-calc` is unpublished and no
   published text speaks of it yet.
2. The push carries eight commits to main and no tag: 6af5463,
   9d39a10, 674f51a, ae1ba27, 09ad946, 8a3020c, 53cafde and the
   close-out doc commit.
3. The driver is specs/0060's close-out driver with its constants
   and range texts changed, the clock-offset step kept (0059 ruling
   E). It is read by planning as a diff against that driver.
4. Order: ONE pre dry run, stop report, planning's word, the logged
   pre, the maintainer's typed authorisation in the implementing
   session, the push, the post, the independent check, the record
   commit local, STOP.

## Planning ruling E: the close-out's pre dry run and the word (2026-12-12)

Planning read: 0228977 (parent 53cafde; its two blobs equal
0e421ff8... and c9e353f8...); the range 3f3f6b6..HEAD, eight commits
in the order of ruling D 2; origin by its own `ls-remote` (main
3f3f6b6, tags v0.1.0 to v0.2.0); the driver 39c8108c... as a diff
against records/logs/0060-close/close.sh (constants, range texts,
header and ruling citations alone; the clock-offset step unchanged);
the dry log 4fc83a92... (1012 lines; 117 as-expected, 0 no, 0
FINDING, exit 0, nine gate PASS, privacy 8 commits, 3408 blobs, 0
findings, identity 8 compared 0 differ, 0 home paths, ASCII alone).

1. The word: the logged pre with the driver unchanged. Planning's
   word for the push of main (eight commits, no tag) is given on a
   logged pre that ends as the dry run did.
2. The push itself needs the maintainer's typed authorisation in the
   implementing session. This ruling is not that authorisation.

## Planning verification: the close-out (2026-12-12)

The implementing session reported that the maintainer typed the
authorisation there after the logged pre. Planning read the
primaries.

- Origin by planning's own `ls-remote`: main at 0228977a2b70, the
  four tags v0.1.0 to v0.2.0 unchanged, no new tag.
- The record commit 73c9552 (parent 0228977) adds six files under
  records/logs/m11p1-close/ and nothing else. Each blob's sha256
  equals the reported one. The committed driver equals the one
  planning read (39c8108c...).
- pre.log ff9c4e30...: 1012 lines, 117 as-expected, 0 not, 0
  FINDING, exit 0, privacy 8 commits, 3408 blobs, 0 findings.
- push-output.txt 265013de...: the pre-push privacy scan passes
  and one line moves main from 3f3f6b6 to 0228977.
- post.log 40c6e618...: 991 lines, 124 as-expected, 0 not, 0
  FINDING, exit 0. Three clock samples (GitHub 49.0, 49.5 and 49.0
  s ahead) come before the workflow runs are read. ci run
  49025610255 and msrv run 49025610155 ended in success. Planning's
  own `gh run list` for the pushed head shows the same two runs.
- The six files hold no home path and no non-ASCII byte. The commit
  message is ASCII and ends with the Co-Authored-By line alone.
  Planning's privacy scan of 0228977..HEAD: 1 commit, 3402 blobs,
  0 findings.

The independent check answered yes to its three questions with two
remarks on the README's wording, which the implementing session
answered by rewording it before the commit. The check read README
78ded0ba...; the committed one is ea5466fb..., and the commit
message says so. Two slips in the check's text change no figure:
it counts six reworded citations where the driver holds five, and
its line numbers for post.log are 12 lower than the committed
file's.

Part 1 is DONE and PUSHED. Next is part 2, the evaluator, with the
lexer finding of C 9 as its first phase.
