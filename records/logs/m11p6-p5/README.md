# specs/0066 P5 logs: emend 0.3.0 and emend-calc 0.3.0 read back

This is P5 of `specs/0066-excel-check-and-release-0-3-0.md` (Milestone 11
part 6), under planning's rulings V and W. Ruling V is in the spec at
2812868. Ruling W came by planning's message; planning writes it into the
spec after this record, because the driver pins the spec at 2812868.

- The maintainer published both crates from a clean clone of `v0.3.0`
  with their own token, which no session saw: `cargo publish -p emend`,
  then `cargo publish -p emend-calc`.
- The maintainer's word was typed in the implementing session: "yes both
  published" (ruling W 2). An earlier "great, should be up" named neither
  crate; nothing was run on it.
- Then one dry run of four runs, a stop, planning's word (W 3 and W 4),
  one read of each index address (W 4), and one logged run per crate,
  emend first, on a clean tree at 2812868.
- No token was set, read or logged. Nothing was pushed.

| File | What it holds | sha256 |
|---|---|---|
| m11p6-p5-verify.sh | the verify script, 936 lines, run once per crate | 32321356e14ee5926a6f28f4a86cdb45978edab56c45bbc61368b63b57b702ed |
| dry.sh | the dry driver, 133 lines | 3678bc21e50b2e8a443f2092d6a415f598e4b07ca594fab63c7ce000d2c0b520 |
| dry-d1-emend-pos.log | dry run, emend, the locally built crate file | 80cdab1dda442913ea757d28e6c6e51a837cab8cd08074b7c9190bb1a9bb6d77 |
| dry-d1-emend-neg.log | dry run, emend, one byte of src/lib.rs changed | 3322a235bfdf0821c71f45b754a7f232e881bfdd9859af19ad2636b31f2c8dac |
| dry-d1-calc-pos.log | dry run, emend-calc, the locally built crate file | 91efbd2059df96f03212e7ac8e86a534121e841de25ad4bac7b7e8512a0d7b71 |
| dry-d1-calc-neg.log | dry run, emend-calc, one byte of src/lib.rs changed | aa1f2aba6c8b7004988d340b56f60e3b6024db53057b8b88546ed377a143f0da |
| index-codes.txt | the two HTTP codes of the reads before the logged runs (W 4) | 2a12bfb8f9d008e30d8517ad202a468e4d342ea3a73eab757ff5002bd8b24c11 |
| verify-emend.log | the logged run for emend | f4da5561897535bc35f86ca90212b1d71bd254928f0bc62433984cc30c6b1ac1 |
| verify-emend-calc.log | the logged run for emend-calc | 4b7f4dbd870961f9e3b8ecc56b3fbbadb3e213b7973233546e43b165e21703f3 |
| independent-check-1.md | the independent check's answer, verbatim | named in the commit message |

Every file but this README and the check is committed as it was written.
Each log prints its script's sha256 and the script in full.

## The script

m11p6-p5-verify.sh is specs/0058 P5's verify script
(`records/logs/m10p5-p5/m10p5-p5-verify.sh`, sha256 825fcbeb...), made
one script with the crate as its first argument. Its head names the
changes SX1 to SX8:

- emend: exactly five versions in the index, the four earlier cksums
  equal to `records/logs/m10p5-p5/verify.log`, 0.2.0's published crate
  file downloaded for the mode comparison;
- emend-calc: 0.3.0 alone, and its dependency lines equal to those read
  from the tag's manifest;
- each crate's packaged count read after its own "Packaging" line in
  `records/logs/m11p6-close/pre.log`;
- the page lists exactly the expected versions.

dry.sh is specs/0058 P5's dry driver for two crates. It builds both crate
files offline in a local clone of `v0.3.0`, writes the indexes and pages
itself, and makes a positive and a negative run for each crate (ruling W 1).

## The runs

| Run | Started | exit | lines | as expected | no | FINDING | STOP |
|---|---|---|---|---|---|---|---|
| dry emend-pos | 2026-12-17 (d1, 02:34:41Z to 02:35:00Z) | 0 | 2636 | 107 | 0 | 0 | 0 |
| dry emend-neg | d1 | 1 | 1687 | 64 | 2 | 1 | 1 |
| dry calc-pos | d1 | 0 | 1767 | 97 | 0 | 0 | 0 |
| dry calc-neg | d1 | 1 | 1377 | 58 | 2 | 1 | 1 |
| logged emend | 2026-12-17T02:36:01Z | 0 | 2665 | 107 | 0 | 0 | 0 |
| logged emend-calc | 2026-12-17T02:36:14Z | 0 | 1806 | 97 | 0 | 0 | 0 |

Each negative's two "no" lines are the check "no packaged file differs
from the tag's" and the summary line. Each negative's one FINDING names
the changed file: "the packaged src/lib.rs differs from the tag's
crates/emend/src/lib.rs" and "... crates/emend-calc/src/lib.rs".

Before the logged runs, at 2026-12-17T02:35:58Z, one read of each index
address with the same client (curl -q, user agent "emend-verify", no
credentials) gave `emend 200` and `emend-calc 200` (index-codes.txt).
The command, run once in the session and not by a script, was, for each
crate `c` of emend and emend-calc:
`curl -q -sS --proto =https --tlsv1.2 --max-time 60 -A emend-verify -o <phase>/precheck/index-<c> -w '%{http_code}\n' https://index.crates.io/em/en/<c>`,
its output through tee to index-codes.txt. The time comes from the
session's `date -u` after it; the two bodies kept beside it equal the
logged runs' index inputs.

## What the logged runs show

emend (verify-emend.log):

- the crate file, 831761 bytes, sha256
  aaf19c17e8fd3fb99973b45e30c1d4e52595b993dcc3c237b2feec7dd1908d3a,
  equal to the index's cksum for 0.3.0; yanked false; rust_version 1.89;
- the index's versions exactly 0.1.0 0.1.1 0.1.2 0.2.0 0.3.0, the four
  earlier lines yanked false with the recorded cksums; 0.2.0's crate file,
  820441 bytes, sha256 7174df80..., the recorded value;
- 93 files: the close-out's 92 and `.cargo_vcs_info.json`. None differs
  from the tag's tree and none lies outside it; the tag's files not
  packaged are `examples/edit_cell.rs` and `examples/new_workbook.rs`.
  cargo writes `.cargo_vcs_info.json`, `Cargo.lock` and `Cargo.toml`.
- `.cargo_vcs_info.json` names abe0c19, `crates/emend`, not dirty;
- the page names emend, the tag's keywords and categories, and exactly
  the five versions, yanked false, with the index's checksums.

emend-calc (verify-emend-calc.log):

- the crate file, 163663 bytes, sha256
  555da6e106c4a296b024ce505273d204cdc490ab794fec1c5a5407584c302cbd,
  equal to the index's cksum; 0.3.0 alone; yanked false; rust_version 1.89;
- one dependency, as in the tag's manifest: emend `^0.3.0`, normal, not
  optional, default features on, features cache, dates, metadata,
  numfmt, refs, tables. The registry's form of the line equals the
  manifest reader's (ruling W 5);
- 40 files: the close-out's 39 and `.cargo_vcs_info.json`. None differs
  from the tag's tree, none lies outside it, and every file of
  `crates/emend-calc` is packaged;
- `.cargo_vcs_info.json` names abe0c19, `crates/emend-calc`, not dirty;
- the page names emend-calc, the tag's keywords and categories, and
  exactly 0.3.0, yanked false, with the index's checksum.

## The modes (a NOTE, ruling V 8)

| Crate | packaged | the tag's tree | differ from the tag | differ from 0.2.0 |
|---|---|---|---|---|
| emend | 644:3 755:90 | 644:92 | 90 | 0 |
| emend-calc | 644:3 755:37 | 644:37 | 37 | none (no earlier version) |

In both crates every packaged file from the tag is 755 where the tag's
tree has 644; cargo's three files are 644. emend 0.3.0's modes equal
0.2.0's for every file the two share: 87 the same, 0 different. Six
files are new in 0.3.0 and one of 0.2.0 is gone (both lists in
verify-emend.log). For 0.2.0 the maintainer accepted the same
difference as a NOTE; this record reports the counts for the same
decision.

## Independent check

The answer of a fresh agent, verbatim but for one change: in its last
line the home directory is written `<home>` (also in
`independent-check-1.md`):

I found no disagreement with the draft on any figure: every number and quoted string I checked matches a primary. I have four doubts. Two are about records missing from `record/` (D2, D3), and two are about checks that are weaker than they look (D1, D4). None of them changes a result.

**Q1. Does the script do what V and W say, and nothing else? Verdict: yes, with exceptions.**

- The script head lists SX1 to SX8 (lines 22-51). The diff against the model is 732 lines, and every hunk falls under one of them:
  - names, pins and the per-crate argument;
  - five versions and the four earlier cksums (V 5);
  - the 0.2.0 crate checked against its recorded cksum;
  - `sec_deps` for emend-calc (V 6);
  - the count read from each crate's own "Packaging" line (V 7);
  - the 0.2.0 mode comparison gated to emend (V 8);
  - exact version lists on the index and the page.
- W 5 holds: when the dependency lines differ, `sec_deps` prints "finding ... differ from the tag's manifest's" and returns 1.
- New controls were added: a planted extra version on the index and on the page, a planted `^0.2.0` requirement, and the Packaging-line reader.
- `scripts/m11p6-p5-verify.sh` and `scripts/model-m10p5-p5-verify.sh` match the record copy and the repo model byte for byte (cmp).
- dry.sh's head names its model's sha256 as `44bb22dd...`, which matches the old dry.sh.

Exceptions:
- **D1. One control is weaker than the model's.** The model's "refuses an empty reading" control on the unpackaged list became "refuses that reading" (diff at model line 506). Because of `or_none`, an empty reading for emend-calc equals the expected "(none)", so for that crate this check can no longer catch an empty list. The file count check (40) still covers it.
- **D2. The W 4 index reads are not in any script or log.** `curl -q`, the "emend-verify" agent and the absence of credentials cannot be confirmed from primaries. `precheck/` also kept both index bodies, which is more than the codes. They are identical to the logged inputs (cmp).
- In dry.sh, the dependency line the dry run writes for emend-calc uses the same caret logic as the manifest reader. So the dry runs could not test W 5 for real; only the logged run does.

**Q2. Do the logs hold every line the rulings require? Verdict: yes.**

- **emend** (verify-emend.log):
  - lines 1112-1114: 0.3.0's row with cksum `aaf19c17...`, yanked false, rust_version 1.89;
  - 1115: the versions are exactly 0.1.0 to 0.3.0;
  - 1116-1119: 0.2.0, 0.1.2, 0.1.1 and 0.1.0, one line each with the recorded cksums. These equal `records/logs/m10p5-p5/verify.log` lines 904 and 954.
- **emend-calc** (verify-emend-calc.log):
  - 1073-1075: 0.3.0 alone, yanked false, rust_version 1.89;
  - 1082-1085: one dependency on emend, `^0.3.0`. `work/index.out` and `work/deps-manifest.out` give identical DEP lines.
- **Files against the tag (V 7):** emend 1452 (93), 1649 (2 unpackaged), 1653-1654 (cargo's files named); emend-calc 1240 (40), 1328, 1332-1333.
- **Modes as NOTEs (V 8):** emend 1960 (90), 2237 (87 0 6 1), 2239-2241; emend-calc 1478 (37).
- **Dry runs (V 10, W 1):** each negative ends with FINDING lines 1, STOP 1 and exit 1 (emend-neg 1670, calc-neg 1360). Each positive ends with exit 0.
- **Index codes (W 4):** index-codes.txt holds "emend 200" and "emend-calc 200".

**Q3. Is every number and quoted string in the README in a primary? Verdict: yes.**

- All nine sha256 values in the README's table match my sha256sum, and so do the line counts (936 and 133).
- Run start times match line 2 of each log. The dry window matches: driver.out begins at 02:34:41Z and calc-neg ends at 02:35:00Z.
- The counts match my greps: as-expected 107/64/97/58/107/97; "no" 0/2/0/2/0/0; FINDING and STOP 0/1/0/1/0/0.
- Byte sizes 831761, 820441 and 163663 match. Both cksums match. Mode counts match, including 644:92 and 644:37 for the tags and 87/0/6/1 against 0.2.0.
- Both quoted FINDING lines match.
- The time 02:35:58Z is in no log; only the mtimes of `precheck/` support it.
- **D3. Ruling W itself is in no file.**
- **D4.** In the logs, "0 different" against 0.2.0 means equal modes for the 87 shared files. The six new files carry no mode comparison with 0.2.0.

**Scan of record/:**
- No U+2014 and no non-ASCII bytes.
- No `/home/<name>` paths.
- No token values: only variable names, with "absent" or "unset".
- No workbook cell content: the only `.xlsx` hits are the crate's description line in Cargo.toml.

The file to check against is `<home>/.cache/emend-build/m11p6-p5/record/README.md`; its `@CHECK@` placeholder (line 126) is where this answer goes.

## Response to the check

- D1: true. For emend-calc the expected unpackaged reading is "(none)",
  so an empty reading cannot be refused by that comparison; the count
  check (40 files) and the comparison's coverage check still hold. Left
  as it is; planning may rule.
- D2: the reads' command is now stated above. It is in the session's
  transcript, not in a script.
- D3: ruling W is written into the spec by planning after this record.
- D4: true. The six files new in 0.3.0 have no 0.2.0 mode to compare;
  their modes are compared with the tag's tree like every file.

The draft changed in the W 4 paragraph and this section; nothing else.
