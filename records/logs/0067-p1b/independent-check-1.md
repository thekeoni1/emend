# specs/0067 P1b: independent check 1

A fresh subagent was given only the spec (specs/0067 at df82441, with
Amendment 1 and rulings D and E), planning's ruling F (a text file), the
design note, the code diff 524b02c..df82441 without specs and ROADMAP,
the driver, the logs of d1 and of the logged run, the record, the hand
run of ruling E 3 (d1-split-check.md) and the draft README. It worked
read-only and was briefed with no home path. Its answer follows
verbatim, extracted from its transcript. The answer's sha256 is
bc3ee7cde7f517037b05cba9b891b8fe13e2fc5be1126293d7e31a6836e0e71e.
It holds no home or tmp path and no byte outside ASCII, so nothing in it
is changed.

The answer checked the draft README. After it, the README was changed
only at the statements its question 3 named, and to record its notes:
- the commit subjects are stated as read with git log at record time,
  shown by no log;
- the d1 extensions were already stated as the implementing session's;
- the two "verbatim" sentences are attributed to the docs pages and the
  0.1.17 source as read by the implementing session, shown by no log;
- d1-split-check.md is committed and listed with its sha256;
- its notes (the tool's stderr, the missing blank line, the split over
  stubs, the name stem) are recorded as findings, not fixed.

---

I did the check read-only, using only the files in `<ic>`. The harness also put a project CLAUDE.md, a memory index and a git status into my context; I did not use any of them as evidence.

## 1. Does the diff do what Amendment 1 and rulings D, E and F say, and nothing else? **Yes**, with three notes below

- **Own package:** code.diff 857-869 has `[package]`, `publish = false`, `office_oxide = "=0.1.17"` and an empty `[workspace]`. The program has its own lock (code.diff 353ff, `office_oxide` 551). The root exclude names `tools/office-oxide-roundtrip` (code.diff 13).
- **No `crates/` file, no root Cargo.lock change:** code.diff touches 6 files and none is under `crates/` or the root lock. run.log 16-19 shows an empty diff and equal sha256 since 839c78a.
- **roundtrip:** `EditableDocument::open` then `save`, with no call between (code.diff 948, 960).
- **edit:** one `XlsxDocument::open` (966). It checks `workbook.sheets` against `worksheets` by name and order (967-980), takes the first `SheetKind::Worksheet` (985) and sets M to the largest row index (987-992). It then writes only through `set_cell` and `save`: 42.5 in A, "emend compare" in B and true in C at row M+1 (913-915, 950-960). The 1-based row numbering of `Row::index` cannot be checked from these inputs. The design note (D, line 100) asserts it.
- **Runner label:** passthrough-run.sh changes only the label (code.diff 334-349).
- **Record script:** it is a renamed copy (docstring 27). The source reading is marked as "not a measurement" (record.md 9). Both "verbatim" sentences are quoted (record.md 7). It ends "Nothing here is a conclusion about the figures."
  - The longer docs.rs quote ("The document is loaded in its entirety (all OPC parts) so that ...") cannot be confirmed from any primary. The design note (35-36) has only the fragment "unmodified parts are preserved verbatim on save".
- **Ruling E split:** given for all four tool/op rows, over the 39 and over the 27 (code.diff 256-275; record.md 52-68). The sum check stops on a mismatch (code.diff 186-189). The figures add up: 39+259=298, 39+259+39=337, 27+216=243, 27+216+27=270.
- **umya record script:** not in code.diff, so untouched.
- **Error content:**
  - In the logs, the driver keeps only the call and the variant (driver 356, 363-381; control at run.log 505). No error occurred: run.log 457 and 501 both show error 0.
  - Note 1: the tool itself writes the full Debug form of the error (`{e:?}`) to its stderr file in the corpus run directory (code.diff 948, 957, 960, 966). The design note (129) disclosed this and planning accepted it. Nothing of that file reaches a log or the record.
- **Note 2 (cosmetic):** in the record script, `VERDICTS` now sits directly after `part_class` with no blank line (code.diff 61-68).
- **Note 3:** the d1 negative-control stub runs were made with the pre-split script. The split was never run over a stub (outcome error or panic, with no entries). Ruling F 1 accepts the logged run's own sum check instead.

## 2. Do the logs contain every line the spec and rulings require? **Yes**

- **Version:** run.log 111-120 shows 0.1.17 as newest stable and newest, the pin, the lock and the lock control.
- **Licences:** run.log 178 reads "packages 54; on this host 43; refused 0". The table at 180-233 has no path, and the planted-expression control is at 242.
- **No C for any target:** run.log 243-249, plus "no Compiling line" at 305-306.
- **39 per run:** run.log 332, 373, 415, 457, 501.
- **Stub controls in d1:** dry-d1-run.log 370-378 and 484-485 (panic 1 and error 1 as expected).
- **Record checks:** run.log 811-817 (ASCII, no home path, names 0 with 1 left out, planted control).
- **Target removal:** run.log 823-825 (229M, removed: yes).
- **Summary:** run.log 818-821 and 827-828 (0 FINDING, 0 STOP, exit 0).
- **Driver hash:** 688c18d7... in both logs (run.log 5, dry-d1-run.log 5), equal to ruling F 2 and to the driver file's own sha256.
- **Tip:** df82441 at run.log 13.

## 3. Does every number and quoted string appear in a primary? **Partly**

What checks out:
- All five sha256 values in the draft README's Files table match the files.
- 47 and 44 ": as-expected" lines, with 0 ": no", match dry-d1-run.log and run.log.
- Every cited run.log line number is correct.
- Every figure in both tables and in the over-27 paragraph matches record.md.
- "229M" and "299 lines" match.

Not supported by any primary:
- **draft-README 12-16:** the commit subjects. 524b02c and 839c78a appear in the spec, 1f7ee82 and 107d8ff in ruling E/F, df82441 in ruling F, but none of the subjects does.
- **draft-README 33-34:** "three xlsx, one xlsm, one xltx". The README itself says the log does not show the extensions.
- **record.md 7:** the docs.rs sentence as quoted in full (see question 1).

Omission: draft-README 37-39 mentions the by-hand check of ruling E 3, but does not list d1-files-with-split.md or give its sha256 (18d5a6da...). Its figures do agree with d1: 24 = 5 + 19 and 29 = 5 + 19 + 5 (d1-files-with-split.md 58-59).

## Also asked

- **Percentages or fidelity conclusions in record.md:** none. There is no percent sign and no evaluative wording. The split paragraph (record.md 50) only defines what "changed" and "recompressed" mean.
- **Corpus content:** none found in the logs, the record or d1-files-with-split.md. Rows carry 12-hex ids only, and no sheet name, cell value or content-like entry name appears. Two notes:
  - Package-structure names do appear: `[Content_Types].xml`, `_rels/.rels`, `.rels`. These are fixed by the format.
  - The name check reports "0 1" (run.log 814, dry-d1-run.log 636). One manifest original-name stem does occur in the record, and it was left out because the generator's fixed text also contains it (a 5-letter stem, per the comment at driver 408-413). That is by design, but the exclusion lets one corpus filename stem appear in committed text as an ordinary word. Planning may want to note this explicitly.
