# Independent check 1: specs/0070 P1

A fresh subagent, given only the files below (in <phase>/check) and not the conversation, answered the three questions of CLAUDE.md's independent check. Its answer follows verbatim, after the line of dashes. The completion notice showed two characters of the answer as HTML entities (`&gt;`, in `size > 0.0` and in `_ => {}`); they are given here as the character `>`. Its point 8 named its session's scratchpad by an absolute temporary path, which the repository's privacy scan refuses; it is given here as `<scratchpad>`. The sha256 is of this text. The answer text's sha256 is fe4688411e9f7756b61cfe56dfe427e159b57acc10f82795f9f0c427bca4b091.

Files it got:
- ruling-D.md, sha256 be83d802a9b573b47cb6a22b8ac0b03e816666840f96747b55fcb76df51e6f9b
- spec-0070.md, sha256 9fca7d682d34e2b1ba441e34ca3122c7743fcf24187450d9e8f45514aeb1b4c0
- diff-4aafe8d..3dad53b.patch, sha256 ea2ebfe55486ddeb45f668126a4042644a93586c761107e3790b8e27109ef63e
- commit-messages.txt, sha256 ff9d36f45d3819a6955c3255895d9a09878b32401f7f2796fb594eb4f8b36f8a
- README-draft.md, sha256 60f2562dfe805aa29e8f3aa72717176df921a5199557104c7481e86f8dbbf037
- run.log, sha256 a6ce63796ca4a5bb49fc1ccad0fc26d57d661fde591d424c1b7daa11215971a9
- dry1-run.log, sha256 211823bd9e1c31c698701ce72197c9e37d1919c4db559a89c0e78d142e9138fd
- dry2-run.log, sha256 f7cb9df8c4207e9e7c296575349b3cc6b24bacad12676a0b10075934d86bbfd1
- dry3-run.log, sha256 8c6138bf5b05e36994e49fd730062e6840998a481808290bbe7325106e6e86c4
- gate.log, sha256 ef497ab9ae0379e4f27759d7b6579c18ac2b8b9748d17771d902d96440fae2c7
- design-note.md, sha256 dac064eb47b31c5d56643f8644147cae42f752aff4ab7385fa996f70b4a21696
- bits-before.txt, sha256 2fa83d1eb21d3d1324e69df918bf16ffaf141154734dc8a3bca97b9595a75265
- bits-after.txt, sha256 6a22980db9d9f3862bcf8ef1c31d12b95f7f94465282f4f3b91d043f78aea879

---

1. Does the diff do what the spec (with rulings A, B, C and the ruling D file) says, and nothing else?

PARTLY. The code does what the spec and rulings ask, and I found nothing outside them. One code doc comment was left behind by ruling B, and one test comment is inaccurate.

What the diff does as asked:
- **The carry.** The cases.rs change at diff lines 1419-1466 touches comment lines only (rewrapped). run.log 618-624 shows the same comment words before and after.
- **The new module.** Ruling A 1: financial.rs (diff 89-575) is the new module. `PMT` now uses `financial::read` and `financial::payment` (diff 1178-1240), and its arithmetic is the removed code unchanged (diff 1216-1228 against 288-304). `PMT`'s tests are unchanged (run.log 641; eval::numeric still 9, run.log 1200/1735).
- **Rate of -1 or below, and NPER at rate 0.** Ruling A 2: a rate of -1 or below is `#NUM!` in PV, FV, NPER, IPMT and PPMT (diff 320, 334, 348, and 292 through `payment`). The module doc marks it `[C, ruling A 2]` (diff 146-148). NPER at rate 0 with pmt 0 gives `#DIV/0!` (diff 353-355; test diff 736).
- **NPV.** Ruling A 3: an error in an area is returned, and a written text that is no number gives `#VALUE!` (diff 149-159, 403-414; tests diff 812-816).
- **IRR and RATE, the method.** Ruling A 4 and A 5: Newton's method, STEPS 20, SETTLED 1e-7, MORE 3 (diff 207-212, 524-551). The new class `IterationNotSettled` is appended last (diff 27-31, 45, 53, 61). The tests are updated to 20 classes (diff 85, 1174, 1252, 1273). IRR without one positive and one negative value stays `#NUM!` (diff 452-454).
- **Named choices.** Ruling A 6: a guess of -1 or below is `#NUM!` (diff 455, 486). A guess written empty reads as 0 (diff 447, 485). RATE with nper 0 or below is `#NUM!` (diff 482).
- **Overflow.** Ruling A 8: the OVERFLOW table has 76 rows (diff 985-1062).
- **Commits.** Ruling A 9: the eight functions are in one commit. FUNCTIONS has 136 entries (diff 1093, 1101-1108).
- **Ruling B 3.** A step that would reach -1 or below is replaced by `delta = (r + 1) / 2` (diff 529-532). It counts among the 20 steps, and the run settles by the size of the step taken.
- **Ruling B 4.** The tests are at diff 863-875 and 908-914 (the RATE case settles). Runs that still do not settle are refused at diff 857 and 924.
- **Ruling C 3.** `ROOT = 1e-8` (diff 215). The last check is at diff 558-559. The size is the sum of the absolute values of the terms: IRR at diff 466, RATE at diff 495 and 508.
- **Ruling C 4.** The tests are at diff 877-893.
- **Ruling D 2.** A run whose terms are all 0 is refused (`size > 0.0`, diff 559).
- **What the diff leaves alone.** The core, the manifests and the lock file are untouched, and the only tool file changed is the carry's (run.log 637, 639). There is one `unsafe` mention, and it is the forbid (run.log 644).

What is not right:
- **Stale doc comment on the class (diff 27-30, eval.rs).** The doc of `Class::IterationNotSettled` still lists "a step to a rate of -1 or below" as a cause of refusal. Since ruling B 3, such a step goes half way and is not refused. A polishing step to -1 or below is simply not taken (diff 545). The comment also does not name ruling C 3's refusal (a settled run with no root there). financial.rs's own doc (diff 183-201) is correct.
- **Inaccurate test comment (diff 885-888).** The comment says "RATE from a guess a hair above -1: refused, the run settling at about -0.99999987 with no root there." That is true of RATE(3,-100,250,0,0,-0.9999999). It is not true of RATE(48,-200,8000,0,0,-0.9999999), which bits-before.txt line 53 shows was refused before ruling C 3 too, so it did not settle there.

2. Do the logs contain every line the spec and the rulings require?

YES. Every required line is present in the logged run and in each of the three dry runs.

- **Summary.** run.log 1959-1966: 120 as expected, 0 not, 0 FINDING lines, the end time, "all as expected: yes", exit 0, 0 home paths. The dry runs have the same lines: dry1 1920-1927 (110), dry2 1940-1947 (115), dry3 1959-1966 (120). These match rulings B, C and D.
- **136 functions and 20 classes.** run.log 650; dry1 615; dry2 633; dry3 650. The test `the_functions_are_found_in_any_case_with_their_limits` also passes (run.log 781 and 1310).
- **Tests on both targets.**
  - run.log host: 1005 (emend-calc 322), 1146 (calc-survey 130), 1188 (ref-survey 31).
  - run.log i686: 1540, 1681, 1723.
  - dry1: 320 at 968 and 1501. dry2: 321 at 987 and 1521. dry3: 322.
  - Module counts: eval::financial 15 (run.log 1194/1729), eval::numeric 9 (run.log 1200/1735).
- **The core's budget 456344.** run.log 1813-1814; dry1 1775; dry2 1795; dry3 1814.
- **Counts over the 39 against the record's rows.** run.log 1854 (39 workbooks read), 1855-1856 (the fresh figures), 1857-1860 (the record's rows), 1862 ("yes"), and the check at 1948.
- **Comparison with the base --whole output.** The base's sha256 is 91a758d6... (run.log 1864-1866), and the base names none of the 8 (1867).
  - The 8's lines: 64, which is 8 x 7 total lines plus 8 function lines (1868-1934).
  - The 8's workbook lines: 0 (1935), and each line is 0 or unproven (1936).
  - The new class: 6 lines, each a total of 0 (1937-1944).
  - Workbooks that call one of the eight: 0 (1945).
  - Changed lines with the 8's and the new class's taken out: 0 (1946-1947).
  - The rest is the base byte for byte (1949-1950).
  - Controls: 1951-1957.
  - The dry runs carry the same lines (dry1 1823-1911, dry2 1843-1931, dry3 1862-1950).
- **Gate.** run.log 655-666 has nine PASS lines and exit 0. gate.log has the same nine PASS lines and "exit 0".
- **Chain, messages and per-commit file checks.** run.log 590-653.
- **Ruling D 5.** The run is at 3dad53b, with the third driver (sha256 493d240f..., run.log 13, the same as dry3-run.log 13). The driver text printed in run.log is identical to dry3's. The driver refuses a RUN_DIR that already exists (run.log 88).

Cosmetic issues that do not affect correctness:
- One check label still reads "for the 6" where it means the 8 (run.log 1869, and the same line in every dry run: dry1 1830, dry2 1850, dry3 1869; driver source run.log 474). Ruling B 6 corrected only the note line (dry1 1907 to dry2 1927); this check label was left.
- run.log line 1 names only "planning's ruling A".

3. Does every number and quoted string in README-draft.md appear in a primary?

PARTLY. Almost every figure and line citation checks out. Specifically:
- The file sha256s are right.
- Every run.log, dry-log and diff line number the README cites is right.
- The dry-run table is right.
- The overflow table matches all 76 rows of diff 986-1061, which are file lines 405-480.
- The bits counts (24/12/12; 7 of the last 9 differ) are right.
- The sum 989560 - 533216 = 456344 is right.

The exceptions:
- **README 200-202: wrong.** It says the first 48 lines are "every formula `IRR(...)` and `RATE(...)` the tests file named at 2e580f1". Two such formulas in the tests file are not among the 48:
  - `IRR(C1:C3,"1/2/2020")` (diff 976)
  - `RATE(3,-100,250,0,0,"1/2/2020")` (diff 974)

  Both are in `a_date_text_is_read_as_arithmetic_reads_it`, which predates 2e580f1: 8a23e23 has 13 new tests, which is 15 minus the 2 added later. Both are refused as DateTextNotRead before any iteration, so leaving them out does not weaken the finding. The word "every" is still wrong.
- **README 216: imprecise.** It says "each gave a rate near -0.99999985". The seven before-values in bits-before.txt lines 49-52, 54, 55 and 57 run from -0.99999985 to -0.9999999987:
  - two are near -0.99999985
  - three are near -0.99999987
  - one is near -0.99999989
  - one is -0.9999999987
- **README 19-20: not in a primary.** It describes 4aafe8d as holding "`specs/0069` ruling N and close-out verification". The primaries show only the three file names (run.log 614) and "the doc commit of ruling N, specs/0070 and ROADMAP" (run.log 607). "close-out verification" appears in none of them.
- **README 147-149: not in a primary.** It says "The stop report of 8a23e23 gave the lines as they were there (362-437)". No stop report is among the primaries. The shift of 43 is consistent with 405-480, but 362-437 cannot be checked.
- **README 58-59: partly unverifiable.** It says the gate's three logs are byte for byte the same. Only one gate log is given. Its sha256 is ef497ab9..., which matches the README table. The other two cannot be checked.
- **README 205-213: unverifiable.** The stash, pop and copy-back procedure is a process statement that no primary records. Nothing contradicts it. It does satisfy ruling D 4's demand that the report state how the comparison was done.
- **README 190: misleading column.** The last overflow row puts "~0, guess 0.2 (480)" under the "-1E308" column. Line 480 is `IRR(H1:H2,0.2)`: the same H1:H2 holding both -1E308 and 1E308, with a guess. No row has -1E308 in IRR's values on its own. Prose at README 145-146 explains this, but the column heading does not.

Points for planning:
1. The stale doc comment on `Class::IterationNotSettled` (diff 27-30) still names "a step to a rate of -1 or below" as a cause of refusal, contrary to ruling B 3, and omits ruling C 3. A follow-up doc commit could correct it.
2. The test comment at diff 885-888 claims both RATE cases settled at about -0.99999987. bits-before.txt line 53 shows RATE(48,...,-0.9999999) was refused even before ruling C 3.
3. The "for the 6" check label persists in all four drivers (run.log 474, 1869). It is cosmetic, and the figure on run.log 1868 is the right one (the 8, 64 lines).
4. The overflow test's IRR "values" argument has both extremes in one area (H1:H2 = -1E308, 1E308). There is no case with each extreme alone or in the other order. Ruling B 5 accepted this as "each with both values", so it is noted only.
5. A gap the tests and bits do not cover: a written single value in IRR's array place that is text or a logical is silently skipped (diff 439-441, `_ => {}`), and the call then returns `#NUM!`. NPV gives `#VALUE!` for a written non-numeric text (ruling A 3). The difference may deserve a tagged case in P3.
6. README fixes to consider: "every" in line 201 (two date-text formulas are excluded); the -0.99999985 approximation in line 216; "close-out verification" in line 20; and the unverifiable stop-report line range in line 148.
7. Ruling D 3's limit (-100 followed by 240 of 1 is refused, though it has a root) is stated in README 220-228 and carried to P3. P1 changes no code for it, as ruling D allows.
8. How this check was done: I read only the files in the check directory. Temporary comparison files went into my session scratchpad (<scratchpad>); one of them (t.txt) had the name of a file already there and may have overwritten it. No file in the check directory was changed.
