# Independent check 1, M10 part 3 P2

The checker read only the files in the `ic` directory: `spec-0056.md`, `diff-093b745..63a5d3d.patch`, `README.md` (draft), `size-m10p3-2026-12-10-63a5d3d.md` (draft), `gate.log`, `rename.txt` and `removal.txt`. It ran no git, cargo or build, and opened no workbook. It computed sha256 over the three log files inside that directory.

## 1. Does the diff do what the spec says, and nothing else?

**YES**, with minor notes below.

- **One-edit rule (spec "The one-edit rule"; brief point 2).**
  - One constant holds the widened message: `REPAIR_ALONE` (diff lines 380-382). The old message is gone from the crate doc and the tests (diff 46-47, 1067-1069).
  - At the call: `rename_sheet` and `remove_sheet` call `repair_may_record` before they record anything (diff 253-254, 290-291, 268-274).
  - At the write: `repair_alone` refuses unless the write holds exactly one shift or one rename/removal. For a sheet edit it compares a footprint of what the call recorded, so it also catches edits recorded before the switch was turned on, edits from calls that return nothing, and a move made afterwards (diff 648-670, 104-156).
- **Rename places (spec "Where a rename is applied"; brief points 1, 3 and 4).**
  - Every remaining worksheet goes through the repair-only pass with `SheetRule`. That covers cell, array, shared-master and member formulas and rule formulas. Shared groups are never unshared (diff 784-809).
  - Defined names of both scopes are rewritten (diff 811-823).
  - A hyperlink `location` is rewritten in place only when the lexer reads it as one reference. Any other location is left, and counted if it names the sheet or cannot be read (diff 515-545, 339-344, 1664-1669).
  - Chart `c:f` text is replaced and nothing else in the part changes. A `c:f` the lexer cannot read is left (diff 889-937).
  - Pivot `worksheetSource sheet` is changed only when the source has no `r:id`, matched without regard to ASCII case (ruling E 2) (diff 945-1014).
  - Chart parts and pivot caches are found through the content types' Overrides, as part 2 finds them (diff 859-869).
  - The old name is the name the rename recorded. The call matched it exactly against a list that was the file's own, because the record was empty (diff 672-685, 251).
- **Removal (spec "The rule on a removal").**
  - Qualifiers become `#REF` in the formulas and names of the sheets that remain.
  - Names scoped to the removed sheet are dropped unread. The remaining names' `localSheetId` values are renumbered (diff 764-768, 811-814, 323-329).
  - `fullCalcOnLoad` is set only when a text changed (diff 806-808, 824-825).
  - Chart parts are counted as left only under `write_to_reporting`. Hyperlinks naming the sheet are counted as left. Sheet ranges are counted (ruling A 6) (diff 826-829, 1580-1598).
- **Rename sets no `fullCalcOnLoad`.** `changed` is set only when `removing` is true (diff 806). The fixture test checks this (diff 1187-1198).
- **Report.** The six new fields are present (diff 427-441).
- **Unreadable texts.** A worksheet text the lexer cannot read raises that place's fixed message (diff 480). An unreadable name raises `NAME_UNREADABLE` (diff 816).
- **Fixture tests (Acceptance, second bullet).** There are 16 tests in `package/tests/repair/sheets.rs` (diff 1168-1524). They cover:
  - each place a rename touches, and a shared group;
  - each place a removal touches;
  - all nine ordered pairs of the three edits, refused at the call (diff 1421-1440) and at the write (diff 1442-1455);
  - the switch off giving today's bytes;
  - a move with the switch on changing no formula.
- **P1 check notes moved to P2.** The comment about a row decided only by the lexer's test, the `[0]` workbook index, a qualifier on a function and on a structured reference, and the misplaced comment are all present (diff 1680-1689, 1697-1726, 1734-1740).
- **Survey (rulings D and E).**
  - The rename pass check counts `case_only` apart and requires equal + quoting only + case only = texts compared, with no other difference (diff 2277-2287).
  - The check requires tried = written + refused first + refused second (diff 2282-2285).
  - Refusal messages go only to a refusals file. The log prints per-place counts (diff 2186-2228).
- **Nothing outside scope.**
  - No Cargo manifest or lock changes (gate.log 955).
  - No size-probe source changes (the diff has no `tools/size-probe` hunk).
  - The doc commits change only ROADMAP and `specs/0056`.

Notes, none of which is a departure from the spec:

- a. On a removal, `hyperlinks_left` also counts a location that cannot be unescaped or read, even when it may not name the sheet (diff 527-528, 541 `unwrap_or(true)`). The field's doc comment says so (diff 438-440). README decision 6 (README lines 96-98) says "every location naming the sheet" and leaves out the unreadable case.
- b. `remove_qualifiers` keeps `cfg_attr(not(test), allow(dead_code))` (diff 1638). Its siblings were changed to `not(any(test, feature = "rowcol"))`. This is harmless because only tests call it.
- c. `left_as_written` now skips parts the write removes (diff 867). This cannot change a shift's output, because a shift write holds no part removals.

## 2. Does the log contain every line the spec requires?

**YES.** One item can only be done after the run, and the README says so.

| Spec requirement | gate.log lines |
|---|---|
| Gate on both targets: nine PASS, host and i686 | 1067-1078 |
| `refs` tests, 51, on both targets | 1142-1144, 1290-1292 |
| Repair tests, 44, with the 16 sheet tests, on both targets | 1198-1200, 1346-1348 |
| Survey tests, 19 | 1229, 1377 |
| Five feature sets: none 545, refs 598, rowcol 647, refs-rowcol 742, all 1342 | 5346-5347 |
| i686 test counts equal the host's | 6107 |
| clippy and `cargo doc` with `-D warnings` in five feature sets, plus survey clippy | 6109-6151 |
| `scripts/msrv.sh` PASS 1.89 | 10000-10001 |
| Size: format probe 989480 and budget 456264, checked | 10123-10129 |
| Size: `refs` cost 6740 and repair cost 55612 (P1 37576, difference 18036), printed | 10125, 10127 |
| Corpus rename round trip with ruling D checks | 10136-10750 |
| Rename refusals per place, and the message-provenance check | 10738-10746 |
| Fidelity harness over the 112 first outputs | 10755-10760 |
| Corpus removal run | 10762-11333 |
| Fidelity harness over the 99 removal outputs | 11338-11343 |
| Controls for the corpus runs | from 11344 |
| LibreOffice headless open of every removal output, pinned image, `--network=none` | 11444-11449 |
| ASCII and U+2014 scans | 11455-11457 |
| Privacy range scan, 0 findings | 11463 |
| Tree clean at start and end | 903, 11469 |
| Ruling E 1 scan: no refusal message in the log | 11476-11478 |
| Null-byte scan | 11484 |
| Summary: FINDING 0, not as expected 0, all as expected yes, exit 0 | 11488-11492 |

My own counts agree: 191 lines end "as-expected", 45 of them begin "control:", and no line ends ": no".

The spec also asks that "the record's files [be] scanned before the record commit". That cannot appear in this log, because the record files did not exist yet. The README states this under "Outside the run's checks" (README lines 245-250).

## 3. Does every number and quoted string appear in a primary?

**PARTLY.** Nearly every figure matches. Each of these was checked:

- sha256 of `gate.log`, `rename.txt` and `removal.txt`: they match the files.
- The driver's sha256 `62c768...` (gate.log 11).
- Commit ids and subjects (gate.log 885-891).
- Run times (lines 2 and 11490).
- 1170 lines of three tab-separated fields each.
- Every corpus total, against gate.log 10750 and 11333 and the `total` rows of `rename.txt` and `removal.txt`.
- 191 checks and 45 controls.
- Every test count, size figure, and line reference spot-checked against the size record.
- The ignored zip64 test (gate.log 1456).

These do not appear in a primary, or say more than the primary does:

1. **README lines 185-186, "8 hyperlink locations in two workbooks".** The primaries show `rn.case_only` totalling 8, split 2 and 6 across two workbooks. Nothing in the log or `rename.txt` says these 8 texts are hyperlink locations. The `case_only` key covers every compared kind: cell, rule, name, location, series and source. The words "hyperlink locations" and "where a location named it" (README line 185) are not supported by a primary.
2. **README lines 120-136, the dry runs.**
   - d1's driver sha256 `12ddcc30...`, "17 expected, 16 there" and "one printed note was re-pointed at `package.rs`" are in no primary. The spec only says the first dry run "failed two checks on the driver's own count of a module's tests".
   - d2's full sha256 appears only as the prefix `ca6d3d65...` in the spec, and its count of 176 is in the spec.
   - d3's "191 as expected" equals the logged run's figure, but there is no primary for d3 itself.
   - Ruling F is not in the spec yet. The README says it goes in after the record commit.

   The README states that these logs are not part of the record.
3. **README line 151, "stands in the core's source at 797163c".** The log says this for the rename run (gate.log 10746). For the removal run it says only "one the core gave before this part" (gate.log, the line before 11333). This is a small overstatement for the removal.
4. **README line 173, "the entries dropped are the removed sheet's own".** The log says "a dropped entry is the removal's own" (gate.log 11342). The dropped list at 11343 includes `xl/calcChain.xml` (49 times), which is a workbook-level part the removal drops, not part of the sheet. The README's wording is stronger than the log's.
5. **README line 157, "39 workbooks, no other file (gate.log line 10747)".** Line 10747 holds only "other_files 0". The 39 is at line 10136 and in the line after 10747 (the totals check). This is a citation slip, not a wrong number.
6. **Size record line 9, "The rowcol probe calls the four shifts, `rename_sheet` and `remove_sheet` with the switch on".** The only primary for this is the driver's own printed text (gate.log 10127). The diff does not touch the probe's sources, so a checker cannot confirm from the primaries that the probe makes those calls.

Other notes:

- README lines 254-256 list what this check was given but leave out the size record, which was given and checked.
- No workbook content, sheet name or refusal message was quoted or looked for in this check.
