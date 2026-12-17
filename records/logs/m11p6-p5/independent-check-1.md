# Independent check 1 of specs/0066 P5

A fresh agent, given only ruling V in the spec, ruling W as relayed, the
scripts against their models, the draft of README.md and the logs,
answered the three questions of CLAUDE.md. Its answer follows verbatim,
with one change: in its last line the home directory is written <home>.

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
