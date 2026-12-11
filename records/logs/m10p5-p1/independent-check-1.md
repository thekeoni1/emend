# Independent check 1, Milestone 10 part 5 P1

A fresh general-purpose subagent, given none of the conversation, read
five frozen files under `<phase>/ic/` (sha256 in `<phase>/ic-inputs.sha256`):
the spec at ee37a68
(c930f79bdf9403f16f538b9119f048c43f3cd46df67c6dbf67bc1f81503e3d27), the
diff 4b0a364..ee37a68
(b320eea3fb34b70dc5d5166d6099fb4e19fa9e80f2f7568f7774845f169594c8),
gate.log (8328da85d7ca5259f0b46c4aa719c68bcc4837d09711457fec249d9e51f3289d),
the size record
(e003d8b2560cb624db76625f5db2320e22c5d30e802cf5da4f429f83f7f7614c) and
the README draft
(6bcf3e43f5837f15e1ffc034e507f9a7ae536deef1d0394e3f005b7a7b70d90a), with
ruling B's terms as relayed, and answered the three questions of
CLAUDE.md. Its answer follows verbatim, extracted from the agent's
transcript (its last assistant text, sha256
1cfdc324d294f82fea078dc6e59e33ac4e4b6d9162cde97fc5ae460976c7fe18).

---

1. Does the diff do what ruling A (and B as relayed) says, and nothing else? YES, with three small gaps.

- Stream::next (range.diff 365-376) does what A 2 asks. It counts Start events, starts the count at 0 (lines 336, 344) and returns Error::Xml(index) at Eof while an element is open. Empty events are not counted, which is right. The documentation is updated at lines 287-327 and 352-353.
- One behaviour was not ruled on. After the refusal `done` is true, so a second next() returns Ok(None) (lines 366-370). The test asserts this on purpose (lines 430-434), but the end of a refused part then looks like a clean end. The ruling does not address this.
- The rewrite_part comment is corrected and nothing else in package.rs changes (lines 24-30, A 3).
- The xml tests cover the stream alone on an unclosed root (`<a>`), an unclosed child (`<a><b>`, `<sst>...`) and closed documents (lines 406-443). Moving `<a>x < y</a>` out of the accepted cases (lines 397-403) is what B 2 accepted.
- Reader and rewriter (lines 177-233): cells() and workbook() refuse, and write_to refuses. One gap: the rewriter test cannot tell whether the stream refused or the older safety check in rewrite_part did. Both return Error::Xml (range.diff 31-32), so the test would also pass without the fix.
- Head-only reader (tables.rs, lines 246-274): part_ref still answers on the table part that tables() refuses. A 4 says "the same part". That holds for the table reader, but the rewriter was tested on a worksheet, not on that table part.
- The eight-part test (lines 42-175) covers the eight parts and is gated on the feature `metadata`, as B 3 accepted.
- The sheet-name tool mode (lines 775-917) prints ids, rule keys and counts, never a name. Its test only checks the tool's own message table. If a core refusal message drifts, the refusal is counted under "other" and nothing catches it.
- Nothing was added that the spec does not call for. The ROADMAP, specs/0057 and specs/0058 changes are the P1 doc commits. One cosmetic point: line 289 is an unwrapped, overlong doc line.

2. Does gate.log contain every line ruling A 5 requires and end all as expected? PARTLY: every item is present, but the budget was measured at ee37a68, not at the fixing commit b6bbf20.

Present:
- The gate: line 573.
- The planted-part check: lines 2549 and 4524 (the test, both targets), with a note line, not a check of its own.
- The six corpus runs, each byte-identical to its record: lines 4603-4623, with the control at 4624.
- The sheet-name counts: lines 4631-4645, including not_xml 0 at 4640.
- The budget against 458752: lines 4692-4694.
- The README limits: line 4697.
- The ending: 0 FINDING lines, 0 not as expected, "all as expected: yes", exit status 0 (lines 4715-4719). By count, 97 lines print as-expected and 0 print "no".

The budget gap: A 5 asks for the budget "at the fixing commit", but the section header reads "the core budget at HEAD" and HEAD is ee37a68. Saying that ee37a68 changes only test code is reasoning, not a measurement. Line 464 supports that the commit touches only tests.rs.

3. Does every number and quoted string in README-draft.md and the size record appear in a primary? PARTLY. Every gate.log line-number citation I checked matches: 2, 10, 371, 378-380, 478-486, 545, 559-560, 573, 1140, 2544, 2549, 3115, 4519, 4524, 4567, 4587, 4603-4626, 4645, 4692-4719. The size record's citations (365-367, 4647-4694, 4687) and its .text figure 771795 (gate.log line 4668) also match. Not supported by any primary:

- README line 11: the base commit's subject "M10 part 4 close-out record: pre and post logs, driver, push output, check" appears in none of the files.
- README line 22: gate.log's sha256 8328da85... cannot appear in gate.log itself. That is expected, but it is unverified here.
- README line 24: the names.txt sha256 9f04502c... is not in any primary.
- README lines 50-52: the dry run d1 figures rest on the implementing session's word. The README says so.
- README lines 98-100: "the name it planted for that rule was read as literal text and accepted" has no primary. Ruling A 1 says only that not_xml was not exercised.
- README lines 5-7 and 57: ruling B is not in the spec file. Its terms come only by message.
- Size record line 28: the file name `records/size-m10p4-2026-12-10-aefd5db.md` is not in any primary. gate.log line 4692 says only "P2 of part 4: 989480".
- Size record lines 6-9 restate the fixing-commit question from answer 2.
- Size record line 16: "Profile: `size` in the workspace `Cargo.toml`" is inferred from `--profile size`. The log never shows the manifest.

These are supported: the five-versus-six commit note (gate.log lines 21, 65, 378, 4703) and "made a test because `properties` needs the feature `metadata`" (gate.log line 473).
