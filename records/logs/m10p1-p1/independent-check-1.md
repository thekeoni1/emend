# Independent check, M10 part 1 P1

Files read: spec-0054.md, ruling-A.txt, doc-commit.diff, code-commit.diff, phase.diff, messages.txt, gate.log, README.md, size-m10p1-2026-12-09-26f1e66.md. Nothing else.

## 1. Does the diff do what the spec and ruling say for P1 and nothing else?

Verdict: YES, with the notes below (none is a defect against the spec as ruled).

Which diffs I read:
- phase.diff: I split it into per-file blocks and compared it with doc-commit.diff plus code-commit.diff. The two sets of file blocks are the same and byte-identical (only the order differs), so phase.diff is exactly the two commits and nothing else.
- doc-commit.diff: three files, CLAUDE.md (lines 1-24, the "What emend is" amendment the spec's Context names), ROADMAP.md (lines 25-86, Milestone 10 and 11 sections), specs/0054-reference-lexer.md (new, lines 87-272). The spec file's added text is byte-identical to spec-0054.md. Nothing else in this commit; I confirm "nothing else" for doc-commit.diff.
- code-commit.diff: six files and nothing else, confirmed:
  - crates/emend/Cargo.toml (lines 1-13): four comment lines in the style of the comments above it, then `refs = []`. No dependency, no default. Matches "The feature" and the brief.
  - crates/emend/src/lib.rs (lines 14-34): one feature-list doc line and `#[cfg(feature = "refs")] pub mod refs;`. Nothing else.
  - crates/emend/src/refs.rs (new, lines 35-702) and crates/emend/src/refs/tests.rs (new, lines 703-1189): the lexer in its own module under refs, and its tests.
  - tools/size-probe/Cargo.toml (lines 1190-1213): feature `refs = ["emend", "xml", "emend/refs"]` and one [[bin]].
  - tools/size-probe/src/bin/probe-emend-refs-write-xml.rs (new, lines 1214-1962): the refs probe for the size record (ruling A 6, Acceptance 4).
  - No change to translate.rs, to any other src file, to Cargo.lock or to any gate file in either diff.

The lexer against "The lexer" (code-commit.diff):
- One function returns spans in order: `pub fn spans(formula: &str) -> Result<Vec<Span>, Unreadable>` (line 226). Every branch of `run` (lines 243-268) either pushes a span starting at the current index or extends the previous text span, so the spans tile the input; the identity test checks this (lines 804-823).
- Span kinds: Reference with Form Cell/Area/Columns/Rows (lines 110-151), Component with u32 index, `absolute` for `$`, and its byte range (lines 156-165); Qualifier with range (quotes included), `quoted`, `workbook: Option<u32>`, and Sheets One/Range/None/Deleted (lines 181-206); Structured with the table name's range when written (lines 114-117, 402-409); Name; Function (identifier followed by `(`, line 401); Text. Matches the spec.
- Reads, never rewrites: all positions are byte ranges into the input; no text is produced.
- Grid rule: `column_at` refuses more than 3 letters and an index over 16384 (lines 605-612); `row_at` refuses more than 7 digits, a leading zero, and an index over 1048576 (lines 633-640); such a token falls through to a name (lines 359-360). Matches.
- Indices u32, offsets usize (lines 89-91, 100, 160, 164). Matches.
- One named error, "a formula could not be read", no spans (lines 208-218; `spans` returns Err before any Vec is handed out). Unclosed string (`quote_close`, lines 472-485), unclosed quote (line 490), unclosed bracket (`bracket_end`, lines 559-577). Matches.
- R1C1 not read: nothing in the lexer handles R1C1 (`R2C3` would lex as a name).
- Behaviour beyond the spec's wording, which I take as ruling A 3's "cases (a) to (i) accepted as coded" (I cannot see the list of cases, so I cannot match them one by one): TRUE/FALSE reported as Text, not Name (lines 411-416; the spec's Text list does not name booleans); `#REF!` as a fourth qualifier kind, Sheets::Deleted (lines 314-327); Sheets::None for `[1]!Rate` (line 542); a qualified error literal as a qualified Text span (lines 374-377); `LOG10(` as a function (ends_reference, line 663); a leading-zero row and a 4-letter column read as names; two more unreadable inputs than the spec lists (a quoted qualifier not followed by `!`, line 491; a qualifier followed by nothing it can qualify, lines 371-373 and 387). Ruling A 3's stated limit (a quoted qualifier whose path holds `:` and no bracket reads as a sheet range) is visible at lines 497-505.
- Minor observations, not defects against the spec: a quoted workbook-only qualifier such as `'[1]'!Name` would read as Sheets::One, not None (lines 497-505); `[1]X` not followed by `!` falls back to a structured reference `[1]` (lines 296-309). Neither is tested. The probe's header says the format probe's work runs and "then" `refs::spans` (line 1224), but the code lexes first and exits 2 before the format work on an unreadable text (lines 1360-1366); the size record repeats "then". I cannot check the probe's claim "probe-emend-format-write-xml's work, unchanged" without the format probe's source.

The tests against Acceptance (tests.rs in code-commit.diff):
- Each span kind: Cell, Area, Columns, Rows, Structured, Name, Function, Text all asserted present over the fixtures (lines 826-861) and individually (lines 864-931, 1051-1115). YES.
- Each qualifier kind: sheet (unquoted 934-946, quoted 949-958, escaped quote 961-969), sheet range unquoted and quoted (972-987), external index unquoted, quoted and without a sheet (990-1014), plus Deleted (1017-1036) and a qualified name (1039-1048). YES.
- Grid rule at both edges: inside at XFD1048576, XFD:XFD, 1048576:1048576 (1118-1135); one past at XFE1 and A1048577 (names), 1048577:1048577 (1139-1147). YES. Note: the test named "..._gives_a_name" asserts Kind::Text for `1048577:1048577` (line 1147), since a digit-led token is not an identifier; the spec says "a row past 1048576 is a name". This is a wording difference, not a gap: the out-of-grid row text is not read as a reference. Whole columns one past (`XFE:XFE`) is not tested.
- Each unreadable input: unclosed string (two forms), unclosed quote, quote not followed by `!`, unclosed bracket (three forms), qualifier with nothing after it (two forms), and the message text (lines 1174-1189). YES.
- Identity over the fictional set: lines 804-823, 35 formulas (lines 718-754, I count 35).
- Both targets: see question 2.

## 2. Do the logs contain every line the spec and ruling require for P1?

Verdict: PARTLY. Every brief requirement has a log line, except that the privacy and text scans do not cover the record files (README, size record), which the spec's "The privacy gate passes on every record" asks for.

gate.log lines found:
- Identity in tests: the test `joined_spans_are_the_input_for_every_formula_here` prints ok on host (line 659) and on i686 (in lines 1262-1281); "each of the 19 named tests printed ok" at lines 671 and 1285.
- Tests on host and i686: `cargo test ... --features refs --lib refs::tests` (line 641), "host: exactly 19 tests ran" (line 670); i686 the same (lines 1255, 1284); the full crate with refs, 564 on each (lines 1254, 1868). MSRV 1.89 runs, with every feature including refs, also run the 19 tests (lines 3655-3675, 5630).
- Core size 456264: lines 5713, 5714, 5717, 5718; source figure 533216 at line 5704.
- Cost of refs measured: lines 5715, 5716, 5719; the size -A outputs at 5678-5697.
- No new dependency: line 589 (with the reader's output at lines 585-587) and Cargo.lock unchanged at line 530.
- Feature off by default: line 589 ("refs is [] and there is no default feature").
- translate.rs unchanged: line 528. Every shipped call unchanged: line 526 (only lib.rs and the two refs files under src and template), line 541 (lib.rs three lines added, none removed).
- No cargo fmt over untouched files: line 521 (six files alone) and the gate's PASS fmt (line 629).
- Gate: line 637; privacy range scan: lines 5728-5732; text scans: lines 5721-5723.
- Environment line: lines 449, 452, 456.

Requirements with no log line:
- The privacy gate and the ASCII/U+2014 scans over the record files: the range scan covers the two commits (line 5729, "2 commit(s)"; line 5721, "the two messages and the 9 files of the range"). README.md and the size record are not committed yet and no log line scans them. (I checked them myself: both are pure ASCII. That is my check, not a log line.)
- "comment in the manifest's style" has no log line; it is visible only in code-commit.diff lines 9-12 (line 553 checks only that the one non-comment line is `refs = []`).

## 3. Does every number and quoted string in README.md and the size record appear in a primary?

Verdict: PARTLY. Every number and quoted log string I could check is in a primary at the cited line. A few statements cite sources that are not among the primaries, and one citation points at command lines rather than the figures.

README.md, checked:
- Commits and subjects bab1e82, d049619, 26f1e66: gate.log 473-475; messages.txt. Match.
- gate.log sha256 f3026c70...4282da: I computed sha256 of gate.log and it matches (not printed in any primary; it is a property of the file).
- Run start 2026-12-09T02:32:55Z line 2; end 02:44:18Z line 5740; "script exit status: 0" line 5742; driver sha256 d7d62c6e...9e86 line 10; 30 tools line 9; `python3 -I -B` line 584; roots lines 3-7; `sleep 2147483647` line 455. Match.
- "gate log checks all as expected: yes" 5741; "FINDING lines: 0" 5738; "checks and controls not as expected: 0" 5739 (no line cited; found). Match.
- Lines 452, 456, 528, 589, 617, 619-624, 637, 670, 1284, 1254, 1868, 5630, 5713-5716, 5722, 5723, 5729: each quoted string is at the cited line. Match.
- "six files" line 521; "rule GN" line 483; Cargo.lock line 530; "nine steps" line 637 with nine PASS lines 627-635; "nine files" line 5721 ("9 files"); clippy/doc exit 0 lines 1879-1906; test name tests.rs line 804 and gate.log 659. Match.
- Public shape (Span, Kind, Reference, Form, Component, Axis, Qualifier, Sheets each #[non_exhaustive]; Unreadable): code-commit.diff lines 96-210. Match.
- Not found in any primary: the dry run d1 and its "no" ending on the two environment checks (README lines 31-34; the README itself says that log is not part of the record); "`specs/0050` ruling H" (line 37); "written into the spec after this record commit" (line 5). These are statements about process and other documents, not checkable here.
- The ruling summary in README lines 5-9 matches ruling-A.txt items 1-7.

Size record, checked:
- 533216 at gate.log line 5704: match (also line 5705).
- Commit at line 473; run times at lines 2 and 5740; rustc 1.98.1 (48a229cea 2026-09-01) at line 468; no cargo version printed (I found none): match.
- zip 8.6.0 and quick-xml 0.42.0: in gate.log at lines 5642 and 5645 (not cited; the record attributes them to the M8p2 record, which I cannot see). No dependency added, line 589: match.
- Feature sets `emend,xml` (line 5634) and `refs` (line 5673); `["emend", "xml", "emend/refs"]` code-commit.diff line 1201: match.
- 989480 and 771699 (lines 5669, 5655); 996300 and 777139 (lines 5697, 5683): match.
- Citation imprecision: "the `Total` lines of `size -A` (gate.log lines 5650 and 5678 and the output under each)": 5650 and 5678 are the `$ size -A` command lines; the Total lines are 5669 and 5697 and the .text lines 5655 and 5683. Covered by "and the output under each", but the figures are not on the cited lines.
- Budget lines 5713, 5714, 5717, 5718; cost lines 5715, 5716; findings line 5741: match.
- Not found in any primary: that 989480 is "the figure of Milestone 8 part 2's record and of records/logs/m9p3-p1/gate.log" (line 5717 shows only that 989480 was the expected value); "the other twenty-eight probes"; that `emend,xml` "turns on none of emend's features" (the size-probe manifest's `emend` feature is not in the diffs); "Profile: size ... unchanged by this part" is supported only indirectly (the root Cargo.toml is not among the changed files, gate.log 514-520).
- The probe description "then `refs::spans`" differs from the code's order (lexing happens first; code-commit.diff 1360-1366), as noted in question 1.

No number I checked differs from its primary.
