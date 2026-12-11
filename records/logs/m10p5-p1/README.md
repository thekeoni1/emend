# Milestone 10 part 5 P1: the two core fixes

Spec: `specs/0058-excel-check-and-release-0-2-0.md`, "The two core fixes
(P1)" and planning's ruling A at P1's stop (committed in fdc38f7).
Planning's word for this one logged run, with the driver's sha256, came
as ruling B by message; planning writes it into specs/0058 after this
record commit.

| Role | Commit | Subject |
|---|---|---|
| base | 4b0a364 | M10 part 4 close-out record: pre and post logs, driver, push output, check |
| doc, specs/0058 and ruling K | f4e5c74 | M10 part 5 P1: commit planning docs (0058; 0057 ruling K, close-out verification; ROADMAP) |
| tool, finding 1's measurement | 1fbcbd9 | M10 part 5 P1: ref-survey --sheet-name-rules, the measurement of finding 1 |
| doc, ruling A | fdc38f7 | M10 part 5 P1: commit planning docs (0058 ruling A) |
| fix, ruling A 2 to 4 | b6bbf20 | M10 part 5 P1: the stream refuses an element open at the end of the input (ruling A 2 to 4) |
| test, ruling A 5 | ee37a68 | M10 part 5 P1: the planted-part check as a test (ruling A 5) |

## Files

| File | What it holds | sha256 |
|---|---|---|
| gate.log | the environment; the five commits on 4b0a364, their subjects, files and messages, the two doc commits by rule GN; the fix's diff; the gate; the core's tests with no feature and with every feature on both targets, the fix's tests by name; ref-survey's tests; the six corpus runs, each output compared byte for byte with its committed record; the sheet name counts; the core probe and the budget; the README's limits; the privacy scan over e4b213b..HEAD; the text scans; the tree at the start and the end; the NUL scan | 8328da85d7ca5259f0b46c4aa719c68bcc4837d09711457fec249d9e51f3289d |
| m10p5-p1-verify.sh | the driver as run | 4328a98340f98224204928e5aa9e49d2d6362db4d0a36cf0e15a76499d35f213 |
| names.txt | `ref-survey --sheet-name-rules` over the corpus, as the run wrote it: workbook ids, rule keys and counts | 9f04502c36bd124fb4591d05466eab3c344374acebfad0f8d544e720f69c61fd |
| independent-check-1.md | the independent check's answer, verbatim, under a short header | named in the commit message |

The size record this phase adds is
`records/size-m10p5-2026-12-11-ee37a68.md`, its figures read from this
log.

gate.log was written by one logged run on ee37a68 from
2026-12-11T00:17:26Z to 00:29:16Z (lines 2 and 4717), "script exit
status: 0" (line 4719). It prints the driver as run with its sha256
(line 10), equal to `m10p5-p1-verify.sh` here. Kept under the phase
directory and never committed: the six corpus outputs (each equal to a
file already committed, the comparison in the log), the removal run's
outputs and refusals file, the rename run's refusals file, the build
target.

Log form (`specs/0050` ruling H): a line beginning `$ ` is followed by
that command's own output; every line the driver prints begins `# `. The
roots are declared in the log's first lines.

## The summary

"gate log checks all as expected: yes" (line 4718), "FINDING lines: 0"
(line 4715), "checks and controls not as expected: 0" (line 4716). 97
lines print as-expected, 3 of them controls; none prints "no".

One dry run came before it, d1, with this driver (sha256 4328a983...) on
ee37a68: 97 as-expected, 0 "no", 0 FINDING, exit 0, as reported to
planning; its log is not part of this record.

The driver's header comment and its `commits` section speak of "the six
commits on 4b0a364". There are five on 4b0a364 (the range check, line
378), and six on e4b213b, which the privacy scan covers (line 4703).
Planning's ruling B 5 has this said here and the driver left as run.

## The commits

The range 4b0a364..HEAD holds exactly 5 commits in a straight line
(lines 378 and 379), each with its subject, its exact files, a message
of ASCII alone ending with the one Co-Authored-By line (lines 380 to
478). The two doc commits name each file with its blob's sha256, the
blobs planning named (lines 479 to 486).

The fix (b6bbf20): `Stream::next` counts the elements open and, at the
end of the input with one open, returns `Error::Xml` (line 545). In
package.rs it changes comment lines alone, and the old line that said
the parser refuses an unclosed root is gone (lines 559 and 560).

## The tests

The gate printed PASS for each of its nine steps (line 573). The core's
library tests: 546 with no feature and 1382 with every feature, on the
host and on i686-unknown-linux-musl (lines 1140, 2544, 3115 and 4519),
each set exiting 0. The fix's tests pass by name in each set that
compiles them: three with no feature, five with every feature, among
them `package::tests::each_of_eight_planted_parts_left_open_is_refused_by_its_reader`
(lines 2549 and 4524), the planted-part check that ruling A 5 asks of
the driver, made a test because `properties` needs the feature
`metadata`. ref-survey's 31 tests pass (line 4567).

## The corpus runs

The corpus holds 39 workbooks (line 4587). Six runs read and rewrite
through the stream: part 3's rename round trip and removal, part 2's
round trip on rows and on columns, part 4's fit and survey. Each output
is byte-identical to its committed record (lines 4603 to 4623), so the
fix refuses nothing those records do not already hold. A control shows
the comparison refuses a record differing in one byte (line 4624). Both
sheet runs report their whole check as yes (lines 4625 and 4626).

## Finding 1: the sheet name counts

`ref-survey --sheet-name-rules`: 112 sheets, 111 accepted, 1 refused,
under the rule key history; 0 other, 0 unreadable (line 4645). Ruling A
1 keeps the rule. The control of P1's measurement, a fictional workbook
planted with names for each rule, did not exercise `not_xml`: the name it
planted for that rule was read as literal text and accepted. That is no
failure (ruling A 1).

## The size

The core probe, `probe-emend-format-write-xml`, is 989576 section bytes,
96 more than part 4's 989480; the budget is 989576 - 533216 = 456360,
2392 under the ceiling 458752 (lines 4692 to 4694).

## The README and the scans

The README holds no sentence that a reader takes an unclosed part, so
its limits stay as they are (line 4697). The privacy scan over
e4b213b..HEAD: 6 commits, 3287 blobs, 0 findings (lines 4700 to 4703).
No U+2014 in the tree (line 4705); the driver holds no address (line
4707); the tree clean at the start and the end (lines 371 and 4710);
HEAD did not move (line 4711); no NUL warning in any output (line 4713).

## Independent check

`independent-check-1.md` holds the answer of a fresh subagent given only
the spec, the diff 4b0a364..ee37a68, the size record, this README as a
draft and gate.log, verbatim under a short header. It answered YES
with three gaps, PARTLY and PARTLY. Nothing in this record changed after
it but this paragraph. Its points stand for planning:

- The budget was measured at HEAD, ee37a68, and ruling A 5 says at the
  fixing commit, b6bbf20. ee37a68 names crates/emend/src/package/tests.rs
  alone (line 464), so the core's code is b6bbf20's; that is reasoning,
  not a measurement at b6bbf20.
- The rewrite test cannot tell the stream's refusal from rewrite_part's
  older belt check, since both are `Error::Xml`. The head-only reader was
  tried on a table part; the rewriter on a worksheet.
- After the refusal a further `next` is `Ok(None)`, which the test
  asserts; no ruling speaks of it.
- The tool's name-rule test checks only the tool's own message table; a
  core message that changed would be counted as `other` unnoticed.
- One line of the module's documentation is left long.
- Resting on no primary here: the base commit's subject, the sha256 of
  gate.log and of names.txt (the files themselves are in this record),
  d1's figures, that the control's `not_xml` name was read as literal
  text (P1's measurement, reported to planning), ruling B's terms, the
  name of part 4's size record, and the size profile's place in the
  workspace manifest.
