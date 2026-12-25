**Independent check 2: the logged run at 2847df8**

**1. The diff: yes; I found nothing outside the rulings.**
- I read `p4.diff`, except that I did not compare the calculation page's table rows with the note by eye; run.log 4141 and 4664 cover them.
- Code: four calc-survey comments (W 5), three texts in the record script (W 2, X 3) and `lib.rs` doc comments. No executable library line changed.
- Manifests, lock, the date 2026-12-26, W 4's two lines, X 1's sizes and the 456344 sentence, X 3's bullet and X 5's rerun figures are as ruled.
- 3016f98's rerun figures were replaced by 35125dd, as X 2 requires.

**2. The log: yes, every W 6 item is there and as expected.**
- Range: 15 commits, origin at 6f23cdd (1705).
- Gate: nine PASS (4768). Tests: 1829, 1839.
- Budget and sizes: 2644 to 2659, all equal to the cited ones, so Z 4 raises no finding.
- Packaging: 4608, 4634. Documents: 4664 to 4752.
- W 3: 4114 to 4149. X 6: byte for byte at 4296; the committed `ironcalc` record at 4722 to 4736.
- Z 3: logged mode at 2847df8 (line 10).
- The driver and three helpers quoted in the log equal the files given.

Where the checks test less than they appear to (none changes a result; I confirmed each point by reading):
- Driver 800: the exit status of command 3, which packages and verifies both crates, is only a note. A failure there would not fail the run. It was 0. The 0.3.0 driver has the same gap.
- Driver 118: `WANT_BOOKS=39` is never used. The log does show 39 workbooks (3949).
- Driver 44: `MODE` is only printed; dry and logged run the same steps.
- The "no other source file changed" check leaves out `lib.rs`, and nothing checks that its changes are comments. They are.
- `texts.py` 113 checks `emend-calc`'s 263043 in the README, not `ironcalc`'s 262042. That figure is right (log 4729).
- `texts.py` 42 compares only the calculation page and the CHANGELOG whole. The READMEs and `lib.rs` are checked by sentences, and `docs/measurements.md` by figures.
- `texts.py` 117 to 127 test that a number occurs somewhere in both texts, not that it is used correctly. At 122 the record is P4's own README.

**3. The draft: every line reference resolves and shows what is claimed. No figure was found wrong. Reservations:**
- Lines 84 to 85: the trial behind 989560 and 989576 has no log in the files given. 989576 is in both runs, and 989560 is in earlier logs at the 0.3.0 manifest (`records/logs/m12p2-p3/run.log` 1748). That one source was built with both manifests rests on X 1 and the README alone, yet `docs/measurements.md` cites it.
- Lines 94 to 95: the loads 0.20 and 1.35 and the 16 cores are in `ironcalc-load.txt`, which the file table does not list. Ruling Z repeats the loads, but no listed file holds them. Add the file.
- The file table also omits `design-note.md`, which `texts.py` and `apply-docs.py` need. The log holds only the check of its hash. The 0.3.0 record includes its note.
- Line 26: `stop-report-dry1.md` was not given to me. Ruling X confirms only the prefix b8d2199f. I could not check the full hash, or that it holds the first check verbatim.
- Lines 39 and 63: 256 and 203 include controls, 9 and 8. "Checks and controls" would be exact.
- Line 12: "documents and manifests" also covers e5e4476 (test and code comments) and 02adf0d (a script).
- Line 54: 4608 is the ungated note described above.
- Line 27: this check's own hash is still to come.

Confirmed: all other hashes in the table and that of the `ironcalc` record, recomputed; 83 commits; both runs' times; the twelve findings (five sizes, seven places); the before and after sizes; 74 checks; and the three wall times and RSS figures. I compared the table rows of the three `ironcalc` records: only times, memory, run names, commits and one binary's hash differ, so "every count is the same" holds. The 21 differing and 23 refused cases, counted again from the log's lines, agree with the calculation page's limits section.

Not checked: the private corpus, the staged workbooks, the build outputs, and anything the log prints only as a summary.
