# Independent check 1: specs/0072 P1, the second logged run and the draft

Written 2026-12-26 from the frozen inputs (all 19 hashes in `inputs.sha256`
verify) and the repository at ac2758a, read only. "record" is
`size-attribution-m13-2026-12-26-ac2758a.md`; "note" is
`candidates-note.md`; "script" is `scripts/size-attribution.py`.

Verdicts:

1. The diff does what the spec asks and nothing else. The sums close. I
   found no function given to a wrong owner. One sentence the script prints
   is untrue (D2), and merged constants are treated coarsely (D3).
2. The logs contain what the acceptance and the rulings require.
3. The record's and the README's numbers are right, one 13 bytes loose (D10).
   In the note, candidate 1b's estimate is wrong (D1); some wording is loose.

## Disagreements and unsupported statements

**D1. WRONG. Note, row 1b (lines 17, 32-35), "Together 46049" (line 23).**
The note says that boxing the crate's own readers makes "the `ZipFile` copy
of the stream" go, 6842 bytes, and that "only the crate's own calls change".
The budget's probe itself instantiates that copy through the public API:

- `tools/size-probe/src/bin/probe-emend-format-write-xml.rs:456-457` and
  `:696-697` call `package.read_part(index)` and then `Stream::new(part, ..)`.
- `package.rs:6376-6378`: `read_part` returns `impl Read + '_`, which is
  `self.archive.read(index)`, a `ZipFile` (`archive.rs:783`).

So `Stream<ZipFile>::next` (5568) and its reader's two functions (539, 417)
stay linked: 6524 of the 6842. Of the listed pieces only `skip_element`'s
copy (318) goes. The sum of the six would be 39525, not 46049. To get the
rest, `read_part` would have to box its reader as well. Its written
signature could stay, but the note does not name this step. The target does
not depend on 1b.

**D2. WRONG. Record, "The owners" (script lines 551-552).** "a row below 0
is code the zip-xml probe holds under another owner".

- A row below 0 means that the zip-xml probe holds more bytes under THIS
  owner than the core probe does. The sentence has it the wrong way round
  for a row such as "std for zip" (6266 against 18262).
- It is not always code. In the record's own table by kind, `gimli` (-373)
  is -277 constants and -96 `.data.rel.ro`; `std for gimli` (-128) is -96
  and -32; `rustc_demangle` (-9) is all constants. Each has added code 0.
  `section .gcc_except_table` (-4) has no owner.

The design note (lines 107-108) explains only the inlining case. The figures
are right; the sentence is not.

**D3. LOOSE. Record, "Two constants of the core probe, 612 bytes"; and "What
could not be attributed".** The table of sharing owners gains two rows
between the runs, 352 and 260, which sum to 612. They are shared by 7 and 11
owners. The script splits merged strings (lines 352-361) but gives any other
merged constant section as ONE piece (lines 362-363). Pieces of that size
with 7 and 11 owners look like merged pools of many small constants, not two
constants. If so, "constants with no name that functions of several owners
refer to" is not true of each constant in them: one used by a single owner
is counted as shared. I infer this; the maps are not in the inputs. The
bytes are honestly in the unattributed part, so no owner is overstated.

**D4. LOOSE. Note, 1a: 19982 has no deduction, though 1b's row has one.**
After 1a alone, the rewriter needs `skip_element` for the boxed reader, which
is not linked today, while the `ZipFile` copy stays in use
(`package.rs:15169`, in the workbook's rewriter).
That is about 318 back. `Stream::new` for the
boxed reader is not a separate piece in units.txt either (the `ZipFile` one
is 613), so up to about that much may come back too. "Over the target by
6374" is right arithmetic, and the margin survives both.

**D5. LOOSE. Note, 1b "33 lines with `archive.read(index)?`".** The count is
right (`grep -c` gives 33), but it is not the list of places to change:

- `:6437` and `:6465` already end in a boxed reader; `:16860` is 1a's.
- `:12122`, `cache_source(self.archive.read(at)?, at)`, is compiled without
  any feature, opens a `Stream` and is not matched by the pattern.
- Feature code reads parts in `package/*.rs` too (16 more lines with the
  pattern: chart 1, extlink 2, pivot 2, repair 7, sheet_read 3, survey 1).

**D6. LOOSE. Note, "`Parts::write_to` (24705), `Core::read` (16379) and
`remove_sheet` (12141) are the largest single functions".** Not so for the
third. By units.txt, both copies of `rewrite_worksheet_from` (13372 and
13296) are larger than `remove_sheet`, and so is
`<Decompressor<...> as Read>::read` (13334), which the note itself lists.
The first two are the core's largest.

**D7. LOOSE. Note, float formatting: "I did not find which caller pulls in
the exponential form."** The source shows one: `cells.rs:885`,
`format!("{number:E}")` in `number_text`, and units.txt holds
`<f64 as core::fmt::UpperExp>::fmt`. It is the core's own code. The two
`float_to_exponential_*` functions are 1294 and 987 bytes with unwind.
Removing them without a change of output is another question.

**D8. LOOSE. The machinery lists miss some functions.** The record says "by
the script's fixed name lists", which is true. But `<u64>::_fmt_inner` (349
of code) and `<u32>::_fmt_inner` (288), integer formatting, match no
pattern, though design note 5.3 names integer formatting. Nor do
`copy_from_slice_impl::len_mismatch_fail` and the three `Vec` functions
named `assert_failed`. So 40812 and 250799 are lower bounds. I cannot say
what these add, since the zip-xml probe's pieces are not in the inputs.

**D9. LOOSE. The proof files do not identify themselves.** Neither file
names its command, the script's hash or commit, or the exit status. The
README's labels are nevertheless right: I ran the test of ac2758a on the
script of a7c1e26 and on that of ac2758a. The output equals the two files
byte for byte, exit 1 and 0. "Shown before the commit" and "each in its own
command" cannot be seen in the inputs.

**D10. COSMETIC.**

- Record, "By type": `emend::archive::replacement_from_reader` is a
  function. Its two closures are listed as a type (419 bytes).
- Record, line 3 says it is written by the script. The last section, "The
  runs this record replaces", is not in the script's output.
- Record, "Every other figure ... is the same in the three runs": the map
  hashes and the commit differ too, as they must.
- README, "every figure it had wrong are in the record's last section": the
  sharing table's changed rows (352 and 260 in, 147 and 128 out) are only
  mentioned there, not listed.
- Record, "all but the largest copy of each are 140907": the script picks the
  largest by code alone, ties by order, but counts code and unwind (lines
  689-692). Taking the largest by both, units.txt gives 140894.
- "The compressor" holds `crc32fast`, a checksum (22062 in both probes,
  0 added).
- At ac2758a the ROADMAP says "P1 not started" (line 1713), and the spec's
  phase table stops at rulings A and B. Planning's files.

## Question 1: the diff

- `git diff a887013 ac2758a` equals the patch. Four files: `ROADMAP.md`, the
  spec, the script, its test. Nothing under `crates`, `tools` or the gate.
  `spec-0072.md` equals the committed spec.
- Item 1: every counted section is compared by size and content, the build
  id's content apart; a difference is printed and is a FINDING (lines
  308-319, 763-770).
- Items 2 and 3: every piece has one owner, by the rules of ruling A 2 and
  A 3. Padding is measured from addresses, and a sum that does not close is
  a refusal (485-486). The unattributed bytes are stated.
- Item 4: the 40 largest over every owner (A 7), the copies, the machinery
  and the ladder of eleven (A 4) are printed.
- Item 5: Python's standard library and `c++filt` (A 1), no new crate.
- Item 6: the note is outside the tree and says nothing was tried.
- Ruling C 2: the fix drops any symbol beginning ".L" in any section, with a
  new test case, in one commit (ac2758a) that holds nothing else.
- One limit, not a fault I could show: a reference is resolved by its final
  address alone, so one that points outside its constant would be counted
  for the neighbour. Not measurable from the inputs.

## Question 2: the logs

Second logged run, `run.log`, 1148 lines:

| Required | Found |
|---|---|
| budget 456360, unchanged | line 614 and the check after it |
| sections equal in both probes | 636-637, 16 sections each |
| owners sum to the section bytes | 1071: 978467 + 11109 = 989576; 455847 + 513 = 456360 |
| gate on both targets | nine PASS: 1090, 1093, 1099, 1105, 1108, 1111, 1114, 1117, 1127 |
| privacy scan of the range | 6 commits, 3993 blobs, 0 findings |
| no file of the crates changed | empty `git diff --stat`, checked |
| the script's test | 48 ok, PASS |
| no home path | the scans, and my own grep of the draft's files |
| result | 94 as expected, 0 not, 0 FINDING lines, exit 0 |

The two lines beginning "FINDING:" without "# " are the planted controls'.

- One logged run at the fix commit: its HEAD is ac2758a.
- Superseded run: at f3d0df2, 1134 lines, 7f86a2ad..., 87 as expected, 0
  not, 0 FINDING, exit 0, as ruling C says. Kept, with its cause in the
  README and the record.
- Drivers: dry to first logged run adds one subject and its file line
  (ruling B 5). First to second adds two subjects and their two file lines
  and changes `TEST_OKS` from 47 to 48, and nothing else (ruling C 4). The
  driver embedded in each log equals the file beside it, by content and hash.
- Proofs: the committed script fails the new case and the total that
  depends on it (33 to 64 bytes); the fixed script passes all 48.

## Question 3: the numbers

- The record's first 448 lines equal the script's output in `run.log`, byte
  for byte.
- Recomputed: every owner row's difference, each group's sum, the total, the
  ladder's steps, the 40 largest (234063), all right. From units.txt: every
  owner's bytes in the core probe (978467), the function and std family
  tables, formatting 40812, panic 250799, and 133 functions held more than
  once with 206513 bytes. The 140907 after it I get within 13 bytes (D10).
- "The runs this record replaces": every subtraction is right and every pair
  is in the logs. The dry run's and the first run's tables differ only in
  the commit and the map hashes.
- README: all eleven sha256 values, the times, counts, commits and line
  numbers are right.
- Note: `candidate-sums.py` gives 19982, 6842, 5421, 4611, 4537 and 4656;
  they sum to 46049; 19982 - 13608 = 6374. D1 is about what the 6842 means.
- Note, against the source, right:
  - 1a: `package.rs:16867` is generic over `impl Read`; `BLANK_WORKSHEET` is
    `&[u8]`; `cells::Walk` holds `Stream<Box<dyn Read>>` (`cells.rs:968`);
    the read-ahead is 64 KiB (`xml.rs:118`). `Stream` is public.
  - 2a: `package.rs:12219` collects into a `BTreeSet` that is then only
    asked `contains`, so the result is the same; `BTreeSet<Vec<u8>>::insert`
    is linked (units.txt).
  - 2b: `package.rs:12741` is a stable sort by id of the added formats.
  - 2c: `styles.rs:590` sorts at most two edits, pushed at two places.
  - 2d: `archive.rs:716` is a stable sort of indexes that start in order, so
    position then index gives the same order; `:1442` is unstable, by name
    then index. The 65535-entry fixture is named in the comment above it.
  - `cells.rs:645` does promise `str::parse::<f64>` "and nothing else".

## Not checked

- The builds, the ELF files and the maps: not in the inputs, so the script
  was not run on the real probes, and the zip-xml probe's owners were checked
  only by their sums.
- The gate and the privacy scan were read in the log, not run again.
- Whether any candidate gives its bytes, or its effect on speed.
- That no other dry or logged run was made, and that nothing was tried.
- The design note's TRIAL figures and the stop report's hashes of files that
  are not in the inputs.
