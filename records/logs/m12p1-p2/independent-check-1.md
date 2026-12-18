# specs/0068 P2: independent check 1

A fresh subagent, given only these files in a directory outside the
repository, and none of the conversation: the spec at d3ba6c0
(spec.md), planning's ruling E as its message gives it (ruling-e.md),
the diff from bd674f9 to a59bf3b (diff.patch), the design note, the
logged and dry run logs, the driver, and the draft of this record's
README. It was asked the three questions of CLAUDE.md's independent
check. Its answer follows verbatim (sha256 of the answer text, from the
line after the rule below to the end: e66c192cb55a2c1736369d776986741b35ba429e784d3c1bb686c23a35c9a39d).

---
1. PARTLY. The code does what the spec's "Math (P2)" section, ruling C 3 and ruling D ask, and nothing outside that scope. ROUND is unchanged by my reading. The tests fall short of the coverage the note promised.

   - **ROUND (D 2).** Old code, diff.patch 189-222: keep<0 returned 0; otherwise `kept` is the fold of figures[..keep], plus 1 if figures[keep] >= 5; kept==0 returns 0; scale = exponent+1-keep. New HalfAway path:
     - keep<0: kept_count 0, kept 0, carry = `keep >= 0 && ...`, which is false. It reaches `if kept == 0` and returns 0, the same as before.
     - keep>=0: dropped[0] is figures[keep], the same figure as before, and scale is the same expression with keep left as i64.
     - The keep>=15 early return sits above the hunk and is untouched (context at 707-711). I could not see the lines between the hunks, so the type of keep and the length of figures (15) are inferred from the note (lines 31-37) and from the fact that it compiles.
     - ROUND's dispatch is not in the diff, so it still calls `round`, which now calls `decimal_round(.., Mode::HalfAway)` (668-672).
     - functions/tests.rs changes only the count comment and the assertion (227-237; run.log 497-507).
     - math/tests.rs adds a ROUND regression set that includes ROUND(4,-1) "0" and ROUND(5,-1) "10" (the keep-0 carry).
     - Limit: the driver's D 2 check covers functions/tests.rs only. Any ROUND test elsewhere, for example in the eval module's tests, is not covered by it.
   - **Up and Down paths.** These agree with note lines 47-52. ROUNDUP(5,-2): keep -1, carry, scale 2, result 100. ROUNDUP(0.004,2): keep 0, result 0.01. ROUNDDOWN(1250,-5) gives 0.
   - **Argument counts (diff 196-211).** Every count matches the note's table, lines 63-78: ROUNDUP 2/2, ROUNDDOWN 2/2, INT 1/1, TRUNC 1/2, CEILING 2/2, FLOOR 2/2, SQRT 1/1, POWER 2/2, EXP 1/1, LN 1/1, LOG 1/2, LOG10 1/1, SIGN 1/1, PI 0/0, MROUND 2/2, SUMSQ 1/255.
   - **Errors (math.rs, diff 337-433).** They match note lines 63-78: SQRT n<0; LN/LOG10 n<=0; LOG n<=0 or base<=0 #NUM!, base 1 #DIV/0!, base 10 when only one argument is given, LOG(8,) is 0 and so #NUM!; TRUNC missing digits 0; EXP overflow through Value::number; SIGN -0 gives 0.
   - **Sign table (`multiple`, diff 389-417).** I worked it against note lines 85-92 and ruling D 3:
     - s==0 is checked first: FLOOR #DIV/0!, the others 0, so FLOOR(0,0) is #DIV/0!.
     - n==0 gives 0.
     - n>0 with s<0 is #NUM! for all three; MROUND also gives #NUM! when the signs differ.
     - n<0, s>0: q=-1.25. CEILING takes ceil, -1, and gives -2; FLOOR takes floor, -2, and gives -4. These are the Excel 2010 rows.
     - n<0, s<0: q=1.25. CEILING gives -4, FLOOR gives -2. MROUND(-2.5,-1): q 2.5, f64::round is half away, result -3.
     - All match the note, and every row has a test (diff 594-628).
   - **Named choices.** D 4 has its test (INT(3-2^-51) is 2 and TRUNC is 3, diff 584-591). Each D 5 choice has a test:
     - quotient decimal: CEILING(0.3,0.1), FLOOR(0.7,0.1), CEILING(1.1,0.1)
     - MROUND(6.05,0.1) and MROUND(7.05,0.1)
     - LOG's three ways, including LOG(125,5)
     - FLOOR(0,0)
     - ROUNDUP and ROUNDDOWN of (0.1+0.2,1)
     - LOG(8,)
   - **POWER** calls `super::arithmetic(Binary::Power, n, second)` (diff 359). eval.rs makes it pub(crate) (diff 26-33), and the test compares seven POWER cases with the `^` operator (diff 645-660).
   - **The carry** (diff 35-53; run.log 490-493) is one test file, +11 and -0. It covers STDEVP and VARP with an error cell and an error argument, and MINA with an error cell. It adds no CORREL test, as D 1 says.
   - **Nothing else.** The code commit holds exactly five files (run.log 496; driver line 93). The core, the manifests, Cargo.lock and the tools are untouched (run.log 509-510). The graph is untouched.
   - **Shortfalls.**
     - Note section 5 (lines 167-170) promised each function over each kind of value, by reference and written. Only INT and SIGN get the full sweep (diff 491-494).
     - No test passes an error argument to TRUNC, FLOOR, SQRT, EXP, LN or LOG10.
     - No test covers the #NUM! "past the largest double" for ROUNDUP, ROUNDDOWN or TRUNC (note line 63).
     - SUMSQ's `unbounded_area` refusal (note line 24) is untested.
     - The `area` refusal is tested for only eight functions (diff 500-507).
     - So the spec's "Tests ... as P1" (each function, each error it returns) is only partly met.
   - **Unflagged behaviour.** The reading loop (diff 340-344) propagates a refusal from a later argument with `?` before it looks at an earlier argument's error. ROUNDUP(#N/A, <area with no own cell>) is therefore refused, not #N/A. The note says the first argument's error comes first "as MOD and ROUND do today". I cannot confirm MOD's behaviour from the diff.

2. YES. Every line the spec and ruling E require is in the logs. The one exception, the fresh run directory, is enforced by the driver but not shown directly.
   - **The run itself (ruling E 4):** invocation "run a59bf3b" (run.log 11), driver sha256 c5b92618... (line 13, equal to the file's sha256), HEAD a59bf3b (468, 474), clean tree (475-476).
   - **The commits:** the chain and parents (467-483), 6 ahead of 9611f15 (481-483), the file lists and brief hashes (487-496), message trailers with a control (484-486).
   - **Ruling D 2:** lines 497-508.
   - **Hygiene:** no unsafe, no U+2014 or other non-ASCII byte, "52" kept (511-518).
   - **The gate:** nine PASS lines and exit 0 (519-532). emend-calc depends on emend alone (533-536).
   - **Tests on both targets:** host 264/118/31 (810-812, 939-941, 981-983) and 18 modules (984-1001); i686 the same (1274-1276, 1403-1405, 1445-1447, 1448-1465).
   - **Budget:** 989560 - 533216 = 456344, unchanged (1536-1537).
   - **The 39:** exit 0, stderr 0 (1558-1559), 39 read (1577), counts (1578-1579), compared with the record's rows (1580-1586).
   - **Line comparison:** 1587-1599.
   - **Summary:** 99 / 0 / 0 (1601-1603), "yes" (1605), exit 0 (1607), home paths 0 (1608).
   - `grep -c 'as-expected$'` gives 99, there are no ": no" lines, and the only FINDING strings are in the echoed script text (53, 139, 147, 429) and the count line (1603).
   - The dry log has the same 99 / 0 / 0, exit 0 and home 0 (dry1-run.log 1601-1608), with the same driver sha256 (13).
   - **Fresh run directory:** the log shows `<run>` only (line 5). The driver refuses an existing RUN_DIR (m12p1-p2-run.sh line 66, also echoed in the log). Freshness is therefore enforced but not shown as a path.
   - The record commit and its message hashes are future work, so they cannot be in these logs.

3. PARTLY. Every number, hash and quoted string in README.md is in a primary, and the hashes match `sha256sum` of the files: 90753ded..., bc8533e9..., c5b92618..., ff560ff7.... Most line references are correct. These are the issues:
   - a. "The logged log differs from the dry log only in the run's times, the free space line, the order cargo printed the tests in and their timings" is incomplete. `diff` also shows:
     - the order of cargo's "Compiling" lines in the size and release builds (dry/logged around 1475, 1540-1545: cfg-if, hashbrown, memchr);
     - the build "Finished ... in Xs" times, which go beyond test timings;
     - free space taking two lines (448 and 449), not one.
   - b. "(run.log 467-473, newest first there)" also takes in the command line (467) and two pre-P2 commits, bd674f9 and d18fe25 (472-473). The four P2 commits are at 468-471.
   - c. "Both rows are the emend-calc rows of records/compare-ironcalc-..." is placed after "(lines 1578-1579)". The comparison with the record is at 1580-1586, which the README does not cite.
   - d. "The log shows the run directory only as `<run>`; ... which the log cannot show" understates what the log shows. The echoed driver (line 66) refuses an existing RUN_DIR, so freshness is shown indirectly. "ran it once in `<phase>/logged`" has no primary.
   - e. "sha256 1307bfcc..., as records/logs/m12p1-p1/run.log line 1503 prints it" rests on the driver's own claim (run.log 1590; driver lines 100-102). P1's log is not among these files, so I could not check it independently.
   - f. The "16 x 7 total lines and 16 function lines" breakdown is in run.log 1592. The note says "16 x 8 = 128" (note line 161); the total agrees.
   - Correct as cited: line 2 and line 1604 times for both logs; 1601-1605; 1607; 1608; 466-518; 507-508; 510-518; 519-536; 812/941/983; 1276/1405/1447; 984-1001 and 1448-1465 (18 modules, math 10, summing to 264); 1536-1537; 1558-1577; 1578-1579; 1590-1596; 1558 (5ce12903).