# Independent check: M11 part 4 P2

Materials read: spec-0064.md, rulings-G-H-I.md, the eight commit files (cef8410, 4a1a758, 7868301, 371623c, 58cbe2b, d476e49, 3bfccd6, 2ef3b92), range-stat.txt and p3p4-compare.txt. I also read the record directory `records/logs/m11p4-p2/` and the full files at 2ef3b92 via `git show`: `text.rs`, `numeric.rs`, `functions.rs`, `numfmt/format.rs`, and the text and numeric tests. I modified nothing and did not read the private corpus.

## 1. Does the diff do what the spec (with rulings E to I) says and nothing else?

**Verdict: yes with exceptions.** I found no logic defect that writes a wrong value. The exceptions are small and listed at the end of this section.

**Doc commit (F 1).** cef8410 changes `specs/0064` and `ROADMAP.md` only.
- The two blob sha256s equal the message's: eb6f57bc... and babbf56d... (recomputed with `git show | sha256sum`).
- The spec blob equals the spec-0064.md I was given.

**E 1 / D 3 (F 2).** 4a1a758 changes `dates/tests.rs` only (commit-4a1a758.txt).
- It adds three boolean tests. I worked their values:
  - `EDATE(TRUE,1)` = 32 and `EDATE(FALSE,1)` = 31.
  - `EOMONTH(FALSE,2)` = 60 and `EOMONTH(43845,TRUE)` = 43890.
  - `NETWORKDAYS(TRUE,7)` = 5 and `NETWORKDAYS(7,TRUE)` = -5, since serials 1 to 7 run Sunday to Saturday.
  - `NETWORKDAYS(FALSE,TRUE)` = 0, since serial 0 is a Saturday and serial 1 a Sunday.
- It corrects the union-case comment.
- It renames the refusal test to `datevalue_refuses_a_text_excel_may_read_as_a_date`.

**numfmt (F 3).** 7868301 is a pure rename plus one public function.
- run.log 994-998: the same blob d54a7995 sits at both paths, and git reports 100% similarity.
- `autofit.rs` changes one line, `mod format;` to `use crate::numfmt::format;` (run.log 1001-1003).
- Cargo: `numfmt = ["dates"]` and `autofit = [..., "numfmt"]`. There are no default features (run.log 1005-1009).
- `numfmt.rs` holds `pub(crate) mod format` and a single `pub fn render(code, value, epoch)`.
- numfmt builds with `dates` alone: the numfmt consumer in the driver at lines 771-783 maps only `emend/numfmt`.

**G 1.** d476e49 changes `crates/emend/src/numfmt/format.rs` only, adding 14 lines and deleting none.
- 0.285*100 = 28.499999999999996. `format!("{x:.14e}")` turns that into 28.5, which then rounds half up to 29. I also checked 0.575*100 = 57.49999999999999 and 1.005*100 = 100.49999999999999 with Python.
- Note: the rounding runs on every magnitude in `render_number`, not only on numbers scaled by `%` or a comma (the scale factor is 1 when the code has neither). That matches Excel's 15-digit hold and leaves the autofit tests unchanged. But README F 4 item 7 and the commit message describe it as applying to the scaled magnitude only.

**F 7.** 371623c adds one reader, `eval::number` (eval.rs 862-878 at 2ef3b92): a number first, then `text_to_date`, giving a serial, a refusal or `#VALUE!`.
- `git grep to_number()` at 2ef3b92 leaves only three uses outside `number` itself:
  - `criteria.rs`: unchanged, as G 5 requires.
  - `dates.rs:513`: a holiday value that has already passed through `number` or comes from an area.
  - `text.rs:274`: non-text values only.
- Area texts are still skipped (`aggregate::numbers`, `Item::Area`). A test covers it: `SUM(A1:A2)` over a date text gives 0.
- Every refusal offset in the tests is correct:
  - `"1/2/2020"+0` refuses at 10 and `"3 4"%` at 5.
  - The function-name cases refuse at 0.

**F 4 with G 2 to 4 and H 1 to 2** (text.rs 253-318 at 2ef3b92).
- **Brackets and padding.** `_`, `*` and `[` outside quotes are refused. This covers the cases where the renderer writes `_x` as `x`, drops a fill, colour or locale, or does not follow a condition or elapsed time.
- **Classes not rendered.** Codes outside the renderer's classes return `None` and are refused.
- **G 2.** `has_date_field` (text.rs 193-228) is the exact complement of the renderer's `time_only` with `is_minute` (format.rs 912-916 and 1074-1085).
  - Literals are skipped on both sides, and fractions and AM/PM count as non-literal parts on both sides.
  - `mm hh` is a month (tests at 0, 5, 60 and 60.5 are refused; 61 gives "03 00"). In `hh:mm` the m is minutes.
- **G 3 and H 1** (text.rs 287-295).
  - 2958465.9999999 * 86400 = 255611462399.99136, which rounds to 2958466 * 86400, so it is refused. 2958465.5 is written.
  - 60.9999999 is refused because n < 61; 61 is written.
  - -0.000001 is refused because n < 0.
  - The `rounded < line` half is redundant, since each line falls on a whole second, but harmless.
- **Time-only codes below 61.** The renderer's `render_time` (format.rs 918-923) never writes General for serial 60, so `TEXT(60.5,"hh:mm:ss")` = "12:00:00" is correct.
- **G 4.** A date code with `;` is refused (text.rs 281).
- **H 2.** A comma after the point, per section, outside quotes and escapes, is refused for number codes only (text.rs 300-306). A quoted comma still gives "2850.00,".
- **More than 15 digits.** The digit count after rounding is conservative: digits in literals also count, so any error goes towards refusing.

**F 5 to F 8.**
- `TEXT`: a boolean gives its name, and an error is the result. Choice 3 formats a text that reads as a number, which is narrower than F 5's literal "gives the text". It is marked [C], and G 6 accepted the [C] lists.
- `LEFT`/`LEN` count UTF-16 units. A split surrogate pair is left out (choice 1).
- `PMT` takes 3 to 5 arguments and has its own zero-rate formula (numeric.rs 64-75).
- `SLOPE`: array argument for both (eval.rs `Function::Slope => true`). Pairs containing a text, boolean or empty are skipped; an unequal cell count gives `#N/A`; no variance gives `#DIV/0!`.

**Exceptions** (none changes a value):
1. A doc line over 80 columns that ruling I 5 did not list: eval.rs, the `ArrayArgument` doc line "`MATCH` and `VLOOKUP`) that is not a reference, a name, a table reference," is 82 columns (commit-58cbe2b.txt). I 5 names only the text.rs line (91 columns).
2. The functions.rs module doc has an oddly short wrapped line, "the nine of" (commit-58cbe2b.txt, functions.rs hunk 1).
3. The driver's head comment is stale in the same way as ruling E 2's.
   - Lines 4-9 still describe "the five commits"; the chain now has eight.
   - The dry2 and dry3 paragraphs (lines 27-41) add the rest.
   - Line 48 runs past the comment width.
4. Stale exemption in the driver's non-ASCII check (run.log near 1133; driver line 396). It still exempts the renderer's file "which moved unchanged", but G 1 changed that file, so G 1's added lines were not scanned by the run. I checked them myself: all eight commit diffs hold no non-ASCII byte.
5. Observation for part 6, not a defect. `PMT(0.1,3,100)` is pinned at -40.2114803625377: the double is -40.211480362537735, while the exact value is -40.21148036253776..., whose 15th digit is 8. If Excel's arithmetic lands on the other side, this would show as a "last digits" difference. PMT is unproven and already on G 6's part 6 list.

## 2. Do the logs contain every line the spec and rulings require?

**Verdict: yes.** Line numbers are from run.log:

- **Commits.**
  - Chain and parents: 950-972, base 30b779d, range from 9813bee.
  - Each message is ASCII with only the Co-Authored-By trailer and no Claude-Session line, with controls: 973-977. I confirmed every message ends with the Co-Authored-By line, using a no-reply address.
  - Files per commit: 978-1066.
  - Dependencies: 1070. `crates/emend` files: 1078. No `unsafe`: 1081-1084.
  - Class list of 15 ending in `format_code_not_read`: 1127-1131. 52 functions: 1132.
- **Gate.** Nine PASS lines, 1138-1146, with exit 0 at 1147.
- **Tests on both targets.**

  | set | count | log lines |
  |---|---|---|
  | lexer | 27 | 1187 / 1224 |
  | repair | 31 | 1264 / 1304 |
  | autofit and numfmt | 40 | 1354 / 1404 |
  | emend-calc | 159 | 1574 / 1744 |
  | calc-survey | 66 | 1822 / 1900 |
  | ref-survey | 31 | 1942 / 1984 |

  - Per-module counts are at 1985-1997. The emend-calc modules sum to 159 and autofit 27 + numfmt 13 = 40.
  - Repair tests run once: 2081.
- **Proof.** Equal at 2136. I recomputed both proof.txt files: fba4668d....
- **Comparison.**
  - 1120 lines, sha256 fb4c74ad: 2143. The 24 new-key lines are at 2171-2194, with "24:0" at 2195 and the check at 2196. The rest is byte-equal at 2199.
  - I reproduced this myself: exactly 24 lines match `refused.(today_not_given|date_text_not_read|format_code_not_read)`, each holds 0, and removing them leaves bytes equal to `records/logs/m11p3-p4/compare.txt`. That file is also identical to the p3p4-compare.txt I was given.
- **Core budget.** 456360 at 2272-2273.
- **Sizes.**
  - Parser 24052 (2515).
  - Evaluator 186334 (2516).
  - emend-calc over refs 210386 (2518).
  - numfmt over dates 52528 (2654).
- **Summary.** 233 / 0 / 0 FINDING / STOP 0 at 2662-2665, exit 0 at 2676, and 0 home paths at 2677. `grep -c /home/` gives 0 in all ten record files, and all are ASCII only.
- **Dry logs.** dry1 is at 58cbe2b and dry2 at 3bfccd6 (their `git log` lines). Their summaries are 224, 230 and 233, all 0/0/exit 0. All three show compare sha fb4c74ad.

## 3. Does every number and quoted string in the README appear in a primary?

**Verdict: yes with exceptions.**

**Verified.**
- All nine listed sha256s match `sha256sum` of the record files.
- Every commit subject matches `git log -1 --format=%s`, including 30b779d and 9813bee.
- Every cited run.log line says what the README claims: 2, 980, 998, 1003, 1008, 1012, 949-1135, 1138-1146, the test lines, 1985-1997, 2081, 1070, 1078, 1127, 1131, 1132, 2136, 2143, 2171-2199, 2272-2273, 2474-2518, 2653-2654, and 2662-2677.
- Each driver's sha256 is at line 12 of its log, and the driver's text from line 14 is byte-identical to the driver file (checked for all four logs).
- The consumer values hold: "2023-03-153", 43820 (43845 - 25), byte 10, and "Wednesday, March 15, 2023".
- The size differences hold: +48476 = 186334 - 137858 = 210386 - 161910. P1's parser figure of 24052 is at `m11p4-p1/run.log` 2079.
- The dry-log line citations (dry1 2601-2615, dry2 2639-2653, dry3 2662-2676) and their counts hold.
- run.log differs from dry3-run.log only in timestamps, free space, timings, line order and the target-directory size. I checked this with a sorted diff.
- The `it: ` body line is present in 2ef3b92's message.

**Exceptions.**
1. **Wrong count.** "The independent check" says the agent was given "the ten commits' diffs and stats (cef8410 to 2ef3b92)". That range holds eight commits, and eight is what I was given. It should read "eight". The same list also omits proof.txt, which I was given.
2. **No primary in the materials.**
   - The unrun copy "(b657405a)" of the dry2 driver.
   - "Writing G 1's test, the implementing session found the renderer's comma after the point and reported it". Ruling H 2's "option (a)" is consistent with this, but it is not a primary for the claim.
3. **Imprecise wording.**
   - F 4 item 7 says the renderer rounds "a scaled magnitude". It rounds every magnitude (section 1, G 1).
   - Item 7 also says "A text with more than 15 significant digits is refused". It means the written output.
   - Item 9 omits that a text the date reader does not read is refused as `date_text_not_read` inside `TEXT`, not written as itself. A test covers this case: `TEXT("1/2/2020","0")`.
