**1. Does the diff do what the spec says, and nothing else? PARTLY.** Almost every required item is present. There are three small departures from the rulings' wording and two test gaps.

Present as required:
- **The switch and switch-off bytes.** `set_reference_repair` exists only under `all(rowcol, refs)` and is off until called (code.diff 135-138). Every new branch in `shift_worksheet_from` and `rewrite_workbook_part` is gated on `repair` being `Some` or on `edits.repair`. `repair_alone`, `repair_beyond` and `shift_part` return early when the switch is off (1166-1174, 1194-1196, 1226-1228). The `is_empty` split keeps the same logic (92-106).
  - `the_switch_off_gives_todays_bytes` (1584-1611) only proves that turning the switch on and off again changes nothing. The "today's bytes" claim rests on the existing rowcol tests passing unedited; the diff changes no existing test except the catalogue test.
- **The refusal of any other edit.** Refused when recorded in `shift()` (162-165) and at write time in `repair_alone` (174-175, 1166-1174), with one message (633-634), as ruling D 3 asks. Tested at 1869-1906.
- **The messages.** The three unreadable messages and the data table message are fixed strings (635-653). `Error` does not change.
- **Shared groups.** `shared_groups` (982-1094) does a first read and compares each member's repaired text with the repaired master moved by the member's new offset. Groups that disagree are turned into `Shifted::Unshare` (421-431).
- **B 1 (re-anchoring rule formulas):** `reanchor`/`before_shift` (933-975), `rule()` (760-778), wired in at 533-541, 551-561 and 571-590, tested at 1127-1140 and 1734-1747.
- **B 3 (one copy of the shift arithmetic):** `crate::shift` (2107-2204). Both callers delegate to it (329-366, 1988-2030). No test was removed.
- **B 4:** the `debug_assert!` is in `repair_counting`, which `repair` delegates to (2085-2089).
- **B 5:** column-axis tests at 1790-1825.
- **B 6:** the probe change at 2777-2796.
- **B 7:** the round-trip mode prints only ids, keys, counts and the yes/no and axis words (2353-2384).
- **E 1:** `edge_removed` (2530-2565). It is broader than a reference the insertion removes, which the README states as ruling F 4.
- **E 2:** the names reader `name_texts` (1397-1441) is called only with the repair on (1243-1246). The replacement in the workbook pass compiles under `all(rowcol, refs)` (252-299).
- **E 3:** at 2219.
- **fullCalcOnLoad:** through `changed_formula` (187, 212, 215).
- **`write_to_reporting` and `RepairReport`:** `#[non_exhaustive]`, counts only, all `u64` (659-686, 149-153).
- **F 1:** gate.log 690-702 shows one `//!` line out and one in, with backticks in place of the link.

Departures and gaps:
- **(a) Escaping.** Ruling E 4 says changed texts are escaped for `&`, `<` and `>` and nothing else. The code also writes `\r` as `&#13;` (720). A repaired member of an unshared group goes through `escaped_text`, the full escape, rather than `repaired_text` (482). The README line 186 ("escape `&`, `<` and `>` alone") is therefore slightly inaccurate.
- **(b) Switch on with no shift.** A write with the repair on and no shift accepts other edits (1168, test 1908-1920). Ruling C 1 does not say this either way; it is an interpretation, not a ruled behaviour.
- **(c) groups_unshared undercount.** It is not incremented when the master's row is deleted (440-444 count only when `dropping.is_none()`), yet that group is still written unshared. The count then understates what the field's doc promises (670).
- **(d) Report gap.** No fixture contains a chart or a pivot cache, so the `chart_parts` and `pivot_caches` counts (1305-1376) are never tested; the report test asserts them only as 0 through `..default()`. Charts are also found only through content-type Overrides (1307), not Defaults.
- **(e) Unshare paths not tested with the repair on.** No test exercises a group the shift itself unshares with the repair on, or a member that carries its own text. The corpus round trip unshared 0 groups on both axes, so it does not exercise these either.

The round-trip tool also writes each first output to disk for the harness (2468-2470). B 7 says only that it holds them in memory; the disk copies are an addition the README discloses.

**2. Can `shift_worksheet_from` write a formula twice or skip the unshare bookkeeping? NO for every path I can see, but PARTLY traceable.** The diff's context leaves out the lines that close the master and member arms, so I cannot see their `continue` directly.

- **The override (421-431).** It applies only to a master (`Some((si, true))`) in a kept row, where the shift returned `Bytes` and the first read chose the group. It sets `Shifted::Unshare`, so the master goes through the existing master arm. That arm still runs `masters.insert(si)` (462) and whatever the hidden lines store for the members, so the bookkeeping is not skipped.
- **The master arm.** It emits the tag, the body (repaired once, through `pass.cell`, only when the row is kept) and the end tag (453-459). If it fell through to `emit!(&raw)`, today's switch-off output would already repeat the start tag and the specs/0048 unshare tests would fail. With the repair on, falling through into the new block would call `formula_body` a second time on a closed element. The exact whole-part assertion at 1718-1728 rules both out for the tested path.
- **The member arm.** It emits a single `written` value (504). With no text of its own, the text is the master's translated text repaired once (471-486). With its own text, `own` is repaired once (493-501). The same whole-part test covers falling through.
- **One open point.** Unlike the master arm, the member arm's `pass.cell` calls have no `dropping.is_none()` guard. If that arm is ever reached for a member in a deleted row, it could add to the counts, set `changed`, or refuse an unreadable text for a cell that is being dropped. I cannot tell from the diff whether that can happen.
- **The "any other formula" block (511-525).** It runs only when the row is kept and the repair is on. It is reached from the `Bytes` arm (433), which assigns `raw` and falls through, and from the arm matched by `None` (506), whose meaning the diff does not show. On those paths:
  - `data_table` rewrites `r1` and `r2`, or leaves `raw` as it was.
  - A non-empty `<f>` is read once and repaired once, `[raw, body, end]` is emitted, and the loop continues, so the `emit!(&raw)` at 527 is skipped.
  - An empty `<f/>` (a shared member that stays shared, or a data table) falls to 527 and is emitted once.

  A master that stays shared therefore has its text repaired exactly once, and members that stay shared are emitted once without a text. Nothing on these paths emits twice.

**3. Does gate.log contain every required line? PARTLY.** Every required check is present and as expected:
- the gate on both targets (839-840);
- tests with `refs,rowcol` and with every feature on both targets (1566-1568, 2890-2892, 3631-3633, 4955-4957), and the survey's tests (2908, 4973);
- clippy and doc in four feature sets (4985-5016);
- msrv (8837-8839);
- the probes (8980-8987);
- the round trip on both axes (9534-9540, 10076-10082);
- the harness over the first outputs (9547-9550, 10089-10092);
- privacy (10156-10159);
- the tree clean at the start and the end (661, 10162).

156 lines read as expected, 33 of them controls; none reads "no"; the exit status is 0.

The controls that should fail on empty input have a hole:
- The fixture `ctl-harness0.tsv` is written empty (10095; driver 499-500) and then never used. The check "every entry the edit did not touch is identical" counts `harness_out` lines and would pass on empty `.tsv` files. Only the exit-code check guards it.
- `harness_out` prints the status column (`$3`), not the entry name, so README line 152's "names a planted entry" is not quite accurate.
- "Every refused sheet is refused with the repair off too" compares two `rt_get` values. It would pass if both were missing, and it has no control. The actual values, 44/44 and 43/43, are in the round-trip files.
- The harness's allowed list covers every `sheetN.xml`. A worksheet the repair rewrote without need would therefore not be caught.

**4. Does every number and quoted string in the README and size record appear in a primary? PARTLY.**

Verified:
- all three file hashes, which I recomputed;
- every gate.log line the README cites (2, 10, 11, 620-10172), each count and figure, the table rows, the harness status counts, the privacy line, the 39 workbooks, workbook id 3084c0591814 with `edge_removed` 1;
- the commit chain and subjects;
- the round-trip files, which match gate.log 9010-9533 and 9552-10075 exactly;
- the 24 test names (24 `#[test]` in the diff);
- every size figure and the `.text`/`Total` offsets.

Differs:
- The size record says the probe commands are at "lines 8858 to 8943". The build commands are at 8843, 8882, 8910 and 8938, and 8858 is a check line.

Not found in any primary:
- the replaced commits 3f10205 and fede693;
- the d1 driver hash add1d47...;
- the d1 figures (144 as expected, 7 "no", the 5/2 split), the "37 lines (14 out, 23 in)" and d2's "156 ... 0 no";
- the content of ruling F 2 to F 5, which is cited, including "F 5" in the size record;
- the 2026-12-09 development reading that the one `edge_removed` text is a defined name's relative reference;
- the record names `records/size-m10p1-2026-12-09-e64878b.md` and `records/size-m10p2-2026-12-09-7d017f3.md`.

**Summary:** 1 PARTLY (small departures in escaping, the groups_unshared count and untested chart/pivot/unshare-with-repair paths); 2 NO double write or skipped bookkeeping on any path I can see, though the arms' ends are not in the diff and the member arm lacks a `dropping` guard; 3 PARTLY (`ctl-harness0` unused, so the harness entry check would pass on empty input); 4 PARTLY (one wrong line range, 8858 for 8843, and the dry-run and ruling F 2-5 details are not in any primary).
