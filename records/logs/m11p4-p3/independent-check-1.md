# Independent check: M11 part 4 P3

Materials read: the spec at the doc commit (`specs/0064`, sha256 26e34a68, which equals the briefed hash); rulings L, M and N; the five commit files; part 4 P2's compare.txt (sha256 fb4c74ad); part 3 P1's functions.txt (sha256 41e3d00c, the same bytes as `records/logs/m11p3-p1/functions.txt` at HEAD); and every file in the record directory. I also read the full files at 5713851 with `git show`. I did not open the corpus. I recomputed every record file's sha256 and every check below myself.

## 1. Does the diff do what the spec (with rulings J to N) says and nothing else?

**Verdict: yes, with exceptions.** The exceptions are two text defects (D1, D2) and two latent observations (O1, O2). None of them changes a code result.

### Ruling J 1 (3c9df6a)

- The commit touches only `eval.rs`, `eval/functions.rs` and `eval/text.rs`.
- I diffed the removed lines against the added lines with the comment marks taken out. The words are identical in each file.
- No `//!` or `///` line in the three files is longer than 80 columns at 3c9df6a. The lines over 80 columns that remain are code lines (for example `eval.rs:391`).
- Comments only: confirmed.

### The second set and the byte-equality of the rest (8362322)

- `byfunction::holds` defines `second_set` as: lexed, at least one function, no other function, no name, no table, every function among the 52, and at least one in `PART_4`.
- `FIRST_SET` (33) and `PART_4` (19) are disjoint, and `corpus_functions()` is their chain. So `first_set` and `second_set` cannot both be true, as the code comment says.
- Part 2 cells are function-free, so they cannot be second-set cells either.
- Members of shared formulas are routed to `first` or `second` with `else if` (`compare.rs`, member loop).
- The new keys are `second.*`, `by.second.*`, `second.fn.<NAME>.*`, `second.today.*` and the `second_` summary lines.
- I removed those lines from compare.txt with the driver's regular expression. The other 1120 lines are byte-equal to fb4c74ad. The 489 removed lines plus 1120 give compare.txt's 1609 lines.

### The criteria count (K 4): counts only

- `compare/criteria.rs` adds only fixed keys: `criteria.cells.<p>`, `criteria.operand.<p>.<kind>` (12 kinds) and `criteria.operand.<p>.refused.<class>`.
- No text, value or address is kept or printed.
- The criterion argument indices are correct for each function: SUMIF, COUNTIF and AVERAGEIF index 1; COUNTIFS odd indices; SUMIFS even indices from 2.
- Argument slices use `text.get(start..end)`. On a bad boundary that gives `None`, which is counted as `unparsed`, so there is no panic.

### Ruling L 3: the criteria date rule (e064240)

The order in `Criterion::from_text` is: operator taken off, then empty, then number, then `text_to_date`, then TRUE/FALSE, then error, then text. The survey tool's `text_kind` uses the same order. Concrete values at each branch:

| Input | Result |
|---|---|
| `"5"`, `">=5"` | number criterion (`text_to_number` reads it first) |
| `"2020-01-15"`, `">=2020-01-15"`, `"15 Jan 2020"`, `">January 15, 2020"` | `Serial`, giving a number criterion with the operator kept (43845 in 1900) |
| `"2020-01-15"` in 1904 | 43845 - 1462 = 42383; the test asserts 0 / 2 / 0 for `=` / `>` / `42383` |
| `"1/2/2020"`, `"<>1/2/2020"`, a cell holding `"1/2/2020"`, `">=1/2/2020"` in COUNTIFS | `read_form` fails (year not 4 digits); `may_be_a_date` sees 3 digit runs; result `NotRead`, so `Err(refuse(DateTextNotRead, name_at))` |
| `"apple"`, `"<=apple"`, `"*Jan*"` | no ASCII digit, so `NotADate`; stays a text |
| `"15 Jan*"` | digit plus month word, so `NotRead`, refused (a conservative refusal, stated in the README) |
| `"TRUE"`, `"#N/A"`, `"#DIV/0!"` | no digit, or one digit run and no month word, so `NotADate`; boolean and error criteria are unaffected |
| `""`, `"="`, `"<>"` | handled before the date reader, unchanged |
| `"2020-02-30"`, or a 1904 date before 1904 | `serial_of` gives `None`, so `NotADate`; stays a text |

- The refusal offset is the call's `at`, passed from `functions::apply` as `name_at`.
- The test `1+COUNTIF(...)` asserts offset 2, which is correct.
- The only change to `functions.rs` is that one call line.

### Ruling L 1: today from the saved day (5713851)

`choose_today`:

- If any cell is exactly `TODAY()` and the cached values agree, the source is `cell`. If they disagree, it is `none`, as before.
- Otherwise, with no saved day, the source is `none` and `TODAY` stays refused.
- Otherwise it tries saved, saved - 1, saved + 1 in that order. It takes the first under which every second-set cell calling TODAY gives an `agree.` outcome. If none does, it falls back to `saved_day`, and the differences stay differences.

`saved_day` reads the first element with local name `modified` in `docProps/core.xml` (the root relationship is not followed, as documented).

- It trims, then takes `.get(..10)?`. That gives `None` when the text is shorter than 10 bytes or byte 10 is not a char boundary, so short or non-ASCII text cannot panic.
- After `get(..10)` succeeds the slice is exactly 10 bytes, so `b[4]` and `b[7]` are always in bounds.
- `element()` slices only at positions returned by `find`, so it is UTF-8 safe.
- The tests cover each source, disagreeing `TODAY()` cells, no core part, an unreadable date, `2020/01/15`, `2020-1-15`, `2020-02-30`, a `created` element only, and 1904.

### J 2 in the driver

- The head comment names the five-commit chain (dry2 paragraph, lines 26 to 35, and the Usage text, lines 53 to 56).
- The non-ASCII and U+2014 scan (driver line 386) reads every file in `range-names`, 12 files, with no exemption.

### Defects and observations

- **D1 (commit message).** 3c9df6a's subject reads "ruling J 1 with I 5". Ruling I has only items 1 to 4 (`spec-0064.md`, lines 473 to 484). The text.rs width line is I 4. The README copies the subject, so it repeats the wrong citation.
- **D2 (driver comments).** The driver keeps three stale statements beside the corrected ones:
  - Lines 5 to 11 say "The three commits of the range ... the tool's commit ..., which is the code commit".
  - Line 127 says "the tool's commit is the code commit".
  - Line 507 says "--compare against part 3 P4's record (ruling B 2)", but the run compares against part 4 P2's.

  The checks themselves are right. The comment contradicts itself, which is the class of fault J 2 addressed.
- **O1 (latent, no corpus effect).** In `choose_today`, a TODAY-calling second-set cell that is refused for another reason can never "agree". All three candidates then fail and the source becomes `saved_day`, even when the day before would make every evaluated TODAY cell agree.
  - Smallest example: A1 `TODAY()+0` cached at saved - 1, and B1 `TEXT(TODAY(),"[Red]0")`, which is refused as `format_code_not_read`. The result is `saved_day`, with A1 reported as a difference.
  - This is a literal reading of L 1 ("every cell that calls TODAY agrees").
  - Corpus impact is 0: the only second-set refusal is in a workbook whose source is `none`.
- **O2.** The `saved_day` key covers three cases: agreed under the saved day; no compared TODAY cell; and none agreed (the fallback). Ruling N 2 asks only for the second case to be noted. The third is 0 here (`second_differ` 0).

## 2. Do the logs contain every line the spec and rulings require?

**Verdict: yes.**

run.log (2881 lines, driver 16862d42 at line 12, code commit 5713851 at line 10) contains:

- **The commit chain and its checks** (lines 1011 to 1022).
- **Commit messages and trailers** (1023 to 1029).
- **J 1:** comments only, words unchanged, width (1067 to 1071).
- **The scope of L 3 and L 1** (1084 to 1094).
- **No core change** (1104), and emend-calc's files (1111).
- **The `text_to_date` callers per ruling M** (1143).
- **J 2:** the 12-file range and the scan (1180, 1181).
- **The gate:** 9 PASS lines (1186 to 1194).
- **The tests on both targets:** 27/31/40/160/72/31, per-module counts, and the named L 1 and L 3 tests.
- **The proof:** the same bytes as m11p1-p2 (2206).
- **K 3:** the second-set extraction and the rest compared byte for byte (2250 to 2253), with controls (2254 to 2256).
- **K 5:** by producer, by function and by id (2258 to 2297).
- **L 1:** the today sources by key, summing to 39, with no date printed (2299 to 2323). The allowed-line check (2215) restricts values to counts.
- **K 6:** the 52 table, 14 proven / 38 unproven (2326 to 2379).
- **K 4:** the criteria count by producer and outcome (2384 to 2407).
- **K 7:** budget 456360 (2476 to 2477); parser 24052, evaluator 186846, emend-calc over refs 210898 beside 140014/161910/210386 (2719 to 2722); numfmt over dates 52528 (2858).
- **The summary:** 241/0, 0 FINDING, STOP 0, exit 0, 0 home paths (2866 to 2881).

The dry logs:

- dry1: 230/0, exit 0, at 8362322.
- dry2: 240/1, exit 1. The one "no" is line 1138, the `text_to_date` caller list.
- dry3: 241/0, exit 0.

run.log differs from dry3-run.log only in the start and end times, the free space, the target directory size, build and test timings, and the order of test lines. The multiset of test lines is equal.

Note: the split of the 38 unproven functions into L 2's groups 2 to 4 is not in any log. The README derives it from part 3 P1's functions.txt, and I re-derived it (see 3).

## 3. Does every number and quoted string in the README appear in a primary?

**Verdict: yes, with exceptions.**

### Verified

- **The ten sha256 values in the Files table** match `sha256sum` of the record files.
- **The run.log copies:** compare 7fc932cf, criteria 35d99276 and proof fba4668d match the hashes logged at lines 2213, 2384 and 2173. dry3 printed the same hashes.
- **The seven subjects** match `git log -1 --format=%s`, including 30b779d's and d415a59's.
- **Every cited run.log line number** says what the README says: 2, 12, 14, 1003 to 1183, 1034, 1067, 1068, 1102, 1104, 1111, 1143, 1165, 1166, 1180, 1181, 1186 to 1194, the test lines, 2051, 2056, 2151, 2206, 2213, 2250, 2253, 2258 to 2291, 2292, 2298 to 2301, 2323, 2326 to 2379, 2384 to 2407, 2476, 2477, 2719, 2720, 2722, 2858, 2866 to 2881.
- **The dry log ranges** match: dry1 2783 to 2797, dry2 2861 to 2875, dry3 2866 to 2880, and dry2 line 1138.
- **The second-set tables:** 297/296/296/0/1; excel 84 (70 + 14); other 210 (96 + 2 + 112); absent 3/2/1. The per-function read and refused counts all match lines 2273 to 2291.
- **The refusal:** workbook 6e0be3d0f2b1, producer absent, functions EOMONTH, MIN and TODAY, source `none`.
- **Today sources:** cell 1, saved_day 16, day_before 0, day_after 0, none 22.
- **Dry1:** workbooks 18d1e8ba72b5 (24 cells) and 75387404b8af (1 cell) gave 25 Excel-written `today_not_given` refusals; both are `saved_day` now, and all their cells agree.
- **The four groups:**
  - Proven 14 with these cell counts: IF 85, IFERROR 56, AND 24, CHOOSE 1, SUM 227, ROW 9, COLUMN 28, DATE 25, MONTH 1, TODAY 69, WEEKDAY 1, YEAR 26, LOWER 13, TEXT 1.
  - Group 3 (10 functions): the 24 `excel_function` names minus the 14 proven. In functions.txt each of the 10 has `fn.excel.cells` equal to `fn.excel.part5`.
  - Group 4 (28 functions): exactly the 52 minus the 24, matching the summary line `functions_uncalled.excel 28`.
- **Criteria counts:** cells 136/80/2; operands 286 (200 + 80 + 6); name 96 in f9efcac9808f and table 60 in 18d1e8ba72b5.
- **Sizes and test counts** as in section 2.

### Exceptions

- **E1.** "Its file is the same bytes as `calc-survey --functions` gives at 5713851, checked by hand outside the run" (README lines 188 to 190). No primary records this. Either drop it or record the command and hash.
- **E2.** "+512 for ruling L 3" (line 285). run.log line 2720 says only "difference 512". Attributing it to L 3 is an inference. It is plausible, since L 3 is the only code change to emend-calc in the range, but it should be worded as an inference.
- **E3.** "`none` is a workbook with no saved day" (line 175) and "its package holds no last-modified day" (lines 159 to 160). `saved_day` also returns `None` when the element is present but does not read as `YYYY-MM-DD`. These should say "no saved day that reads".

  The other half of line 175 is sound by inference. "No workbook has `TODAY()` cells that disagree" holds because such cells would be refused, and the only refusal is not a `TODAY()`-alone cell.
- **E4.** "The corpus counts above show the rule changes no corpus cell" (lines 253 to 254) overreaches. 156 operands were refused (names and tables) before evaluation, so their texts were never read. The provable statement is "no operand the evaluator reads, and no compared cell" (the rest of compare.txt is byte-equal).
- **E5.** "the driver's head comment names the true chain" (line 43) is true but incomplete: the stale sentences in D2 remain. The table row for 3c9df6a repeats D1's "I 5".

### Remark

TODAY is listed as proven by 69 Excel-written cells. 25 of them agree under a date the tool took from the saved day (ruling L 1). Their agreement proves the date arithmetic around TODAY, not where TODAY's value comes from. That is consistent with L 2 ("by compared cells"), and planning may want the README to say so.
