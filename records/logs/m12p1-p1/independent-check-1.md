# specs/0068 P1: independent check 1

A fresh subagent was given only these files, in one directory, and no
conversation: the spec at 8cdfb85 with ruling A (spec-0068.md),
planning's ruling B as its message (ruling-B-message.txt), the design
note, the code diff df63265..d18fe25 over crates/, the two drivers, the
dry run's and the logged run's logs, records/compare-ironcalc-2026-12-17-f7d5939.md,
lines 130-150 of records/logs/m11p6-p4/README.md, and the draft README.
It worked read-only and was told to cite files by name and to write no
home or tmp path. Its answer follows verbatim, extracted from its
transcript; the answer's sha256 is
4fbc37133bc3ddcfe834537fd316ba177a0d3285f5b9f686bd68dfc055e689ca.
It holds no home or tmp path and no byte outside ASCII, so nothing in
it is changed. It names the harness-injected context it held and says it
did not use it.

Checked commit: d18fe259e384261758a966f6a886f794ce3f34f7 (HEAD when
checked). Input files (sha256):

- spec-0068.md 3d376332f036f84dfe794ca1fa79dd74cbaf7df6956770a8e5024bf3ee3e8f4c
- ruling-B-message.txt 17cbde41790fdd67adc0bb2f711c0b2cb1de7e19216df4a9e22f11ec3454551c
- design-note.md b94482f2f36fc1163b6a58d5c9accd42a613ad00f0d82262e4358a755269c443
- code.diff 8b7be74d8edba0b02d499f59c0ff11edd429218fa04a7228d51a7759eac50c68
- m12p1-p1-run-dry1.sh 3148bc4a7309f5f50dace4a08b6efb455fcfc0f401db8ef7907cba9dcf3f8ccb
- dry1-run.log 35c312528c855c0c8d9f34119edbdf3dcffe0092359d6eca1c5024a2f3bb8a91
- m12p1-p1-run.sh ef9704bb523c80ea9dbe9f9c5ce8e51fcf1ce88ded9566641bef57cb562208e8
- run.log e1e7fe90992b2ba941693bcdd36b0237f78fcff80d92f2e3e573f549cc7714db
- compare-ironcalc-2026-12-17-f7d5939.md 48cd7280c2199af767d676336fee59d4d3605a766741fe1cbb13b0f93f1c0a64
- m11p6-p4-README-lines-130-150.txt adb28a43ce2def3660c8213e2ce9f0a421463a5b7891ed8901391470c6613c21
- README-draft.md fd475ef46c9dd927ac4853e0e976bc50dc5c5d5e6275855b95aa4983315ab730

---

My context held harness-injected material: a project CLAUDE.md, a memory index and a git status. I did not use any of it as evidence. Everything below comes from the files in the check directory.

**1. Does the diff do what the spec, ruling A and the accepted design note say, and nothing else? PARTLY: yes in substance, with three small departures from the note and one test gap.**

What holds:
- **The 29 functions:** all are in `FUNCTIONS`, which grows from 52 to 81 (code.diff 612-650).
- **Argument counts:**
  - match the note's tables (design-note.md 44-54, 93-107);
  - `AVERAGEIFS` takes 3-255 with an odd count, through `fits` (code.diff 723) and the parity test (code.diff 333).
- **Placement matches the note's section 2 (design-note.md 118-140):**
  - `OR` shares `AND`'s reader (code.diff 732-733, 796-818);
  - new modules `information` and `statistics` (code.diff 9, 13);
  - `COUNT`, `COUNTBLANK`, `AVERAGEA`, `MAXA`, `MINA`, `PRODUCT`, `STDEV`, `STDEVP`, `VAR`, `VARP` and `SMALL` in aggregate (code.diff 118-129);
  - `AVERAGEIFS` in criteria (code.diff 491, 500, 513, 525-528);
  - `INTERCEPT` and `CORREL` through one `pairs` helper (code.diff 1213-1279);
  - `as_array` and the `ArrayArgument` doc list are extended (code.diff 21-42).
- **The documented rules are implemented:**
  - `ISBLANK` is true for a cell alone, and the empty text is not blank (code.diff 949, 953);
  - `ISEVEN` and `ISODD` truncate, return the argument's error, and give `#VALUE!` for a boolean (ruling A 1; code.diff 960-970);
  - `N` (code.diff 971-976);
  - `MODE` gives the first by position and `#N/A` when nothing repeats (code.diff 1460-1474);
  - inclusive `PERCENTILE`, and `QUARTILE` truncates (code.diff 1430-1438, 1477-1489);
  - `COUNT` never returns an error (code.diff 192-214).
- **Ruling A 1:** the code comments say "seven" (code.diff 883, 893).
- **Ruling A 4:** lib.rs is not in the diff, and its "52" stays (run.log 485-487).
- **Ruling A 6:** each unread choice is named in the module docs (code.diff 98-106, 918-933, 1382-1393).
- **The graph is unchanged:**
  - no graph or recalc source is in the diff, only recalc/tests.rs (code.diff 1618-1647);
  - one recalc test covers `ISBLANK`, `COUNTBLANK` and `OR` (code.diff 1628-1647).
- **Nothing outside crates/emend-calc changes:** the diff's 14 files are all under crates/emend-calc/src. The commits hold exactly the files the driver lists (m12p1-p1-run.sh 86-87; run.log 471-477), and the core, manifests, lock file and tools are untouched (run.log 478-479).
- **SLOPE's tests are unchanged:** numeric/tests.rs loses only one doc-comment line (code.diff 1288), and the new tests are appended after the existing ones (code.diff 1294 onward).
- **The arithmetic in the INTERCEPT/CORREL test is right:** I checked the "scattered" case by hand; slope 0.6, intercept 1 and correl 0.6 are correct (code.diff 1316-1319).

Departures and gaps:
- **(a) CORREL's `#DIV/0!` rule.** The note says `#DIV/0!` "also when the second array's values are all equal" (design-note.md 105). The code and its docs instead add the case of the *first* argument all equal (code.diff 1191-1192, 1269), and test it (code.diff 1329-1330). The code's behaviour is the mathematically correct one, because the second argument all equal is already `#DIV/0!` through SLOPE's rule. Still, it departs from the note's text, and no one has recorded or ruled on that.
- **(b) Shared readers.** The note says `numbers` and `area_numbers` become `pub(super)` (design-note.md 131-132). The diff makes `numbers` `pub(super)` (code.diff 138) and adds two new `pub(super)` helpers, `second` and `array` (code.diff 248-286); `area_numbers` is not exposed. The refactor of `LARGE` keeps its order (k first). This is a minor departure from the accepted placement.
- **(c) Missing error tests.** The spec asks for tests of "each error it returns" for each function (spec-0068.md 92-93). `STDEVP` and `VARP` have no test that an error argument or error cell is returned: their only tests are code.diff 355-356 and 361-363. `MINA` has no area-error test (it has a written one, code.diff 426).
- **(d) Refusals not tested per function.** `date_text_not_read` is not tested for `AVERAGEA`, `MAXA`, `MINA`, `MEDIAN`, `MODE`, `STDEV` and the others. That matches the note's own test plan (design-note.md 251), so it is not a departure from the note.

**2. Do the logs contain every line the spec and rulings A and B require? YES, with one noted departure from ruling B's wording.**

- **Tests on both targets:**
  - host: emend-calc 253, calc-survey 118, ref-survey 31 (run.log 768-770, 897-899, 939-941), with 17 per-module counts (run.log 942-958; they sum to 253);
  - i686-unknown-linux-musl: the same counts (run.log 1220-1222, 1349-1351, 1391-1410).
- **The gate:** it ran, including its i686 step, and printed PASS on all nine steps, exit 0 (run.log 489-500).
- **The count comparison over the 39 (ruling A 5):**
  - 39 workbooks read and whole yes (run.log 1505, 1521-1522);
  - counts 1640 1633 3 2 2 0 and 263528 263043 175 277 3 30 (run.log 1523-1524);
  - equal to the record's emend-calc rows (run.log 1526-1531; compare-ironcalc-2026-12-17-f7d5939.md lines 50 and 52);
  - 232 new lines for the 29, each 0 or "unproven", and the rest of the output byte-identical to the earlier one (run.log 1537-1541).
- **Core budget unchanged:** 989560 - 533216 = 456344 (run.log 1481-1482). That equals the last recorded figure: line 141 of the earlier README, which is line 12 of m11p6-p4-README-lines-130-150.txt.
- **Depends on emend alone:** run.log 502-505. This uses `cargo tree -e normal --depth 1`, so it shows normal dependencies only; the manifests are also shown untouched (run.log 479).
- **No unsafe:** the only match is lib.rs's `forbid(unsafe_code)` (run.log 480-482).
- **The driver and tip ruling B names:**
  - driver sha256 ef9704bb... (run.log 13; matches ruling-B-message.txt line 8);
  - tip d18fe25 is HEAD (run.log 452, 458), and the tree is clean (run.log 459-460);
  - summary 94 as expected, 0 not, exit 0 (run.log 1546-1552);
  - the two drivers differ only in BUDGET_WANT and its comment, the named fix (m12p1-p1-run.sh 99-102).
- **Departure from ruling B:** ruling B says "mode logged" (ruling-B-message.txt line 8). The run used the mode `run` (run.log 11). The driver accepts no other mode (m12p1-p1-run.sh 48). The README discloses this, but it is a departure planning should accept explicitly.
- **The dry and logged runs cannot be told apart by their invocation:** the invocation lines are identical (dry1-run.log 11, run.log 11), because RUN_DIR is shown only as `<run>`.

**3. Does every number and quoted string in README-draft.md appear in a primary? PARTLY: two items are wrong or unsupported.**

- **Wrong line range.** README-draft.md line 43 cites "dry1-run.log 1546-1553" for the dry run's summary. dry1-run.log has 1550 lines, and the summary is at lines 1543-1550 (93 / 1 / 0 FINDING at 1543-1545, exit 1 at 1549, home paths 0 at 1550).
- **Unsupported claim.** README-draft.md line 26 says RUN_DIR was "`<phase>/logged` (run.log 11)". run.log 11 shows only `RUN_DIR=<run>`, and run.log 5 says only that `<run>` is under `<phase>`. No primary contains "<phase>/logged".
- **Not provable from the files.** "The logged run was made once" (README-draft.md 26-27) is a process statement no primary can prove; only one logged log exists.
- **Imprecise citations (minor).** "lines 479-487" leaves out the command at run.log 478, and "lines 499-505" leaves out the gate's output at run.log 489-498.
- **Everything else checks:**
  - every sha256 in the file table matches the files given;
  - the commit list (run.log 452-455) and parents (run.log 456-467);
  - five and twelve files (run.log 476-477);
  - 456360 and 456344 (dry1-run.log 1478-1479, the drivers);
  - "part 6 P3b" and "line 141" (m12p1-p1-run.sh 99-101);
  - the timestamps (run.log 2, 1549);
  - 94/0/0 (run.log 1546-1548);
  - 253/118/31 and their lines;
  - 17 modules;
  - 989560 - 533216 = 456344 (run.log 1481);
  - the counts and record rows;
  - 232 = 29 x 7 + 29 (run.log 1537);
  - 3073be68 (run.log 1534) and 1307bfcc (run.log 1503).

Points found:
1. CORREL's extra `#DIV/0!` condition is on the first argument (code.diff 1191-1192, 1269), not "the second array" as design-note.md 105 says. The code is correct and the note's wording was a slip, but the departure is not recorded.
2. The shared helpers differ from the note: new `pub(super)` `second` and `array` are added and `area_numbers` is not exposed (code.diff 248-286 against design-note.md 131-132).
3. `STDEVP` and `VARP` have no test of a returned error, and `MINA` has none from an area, against spec-0068.md 92-93.
4. Ruling B's "mode logged" was run as the mode `run` (run.log 11; m12p1-p1-run.sh 48). The README discloses it; planning should accept it.
5. README-draft.md line 43 cites dry1-run.log 1546-1553, which do not exist; the correct range is 1543-1550.
6. README-draft.md line 26, "RUN_DIR `<phase>/logged` (run.log 11)", is not in any primary.
7. The README's "made once" claim cannot be proven from the files, and two of its line ranges are slightly narrow (479-487, 499-505).
8. Everything else required is present and matches: the tests on both targets, the gate, the counts over the 39 equal to the record, budget 456344 unchanged, emend alone, no unsafe, driver sha256 ef9704bb..., tip d18fe25, clean tree, SLOPE's tests unchanged, and nothing outside crates/emend-calc.
