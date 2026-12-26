Verdict: PASS. Both published 0.4.0 crates equal the tag `v0.4.0`. No figure,
hash, time or quoted string in the draft is wrong. One draft sentence says
more than the run compared (3a). One item in four logs needs a decision
before the commit (scan, below).

### 1. Scripts and commit

- b034b56 changes specs/0071 alone: 21 lines added, which are ruling AE. The
  spec's sha256 is e3bb9289..., as in the commit message. ROADMAP.md is
  383a18cc..., the pinned value.
- The model scripts hash to 32321356... and 3678bc21..., the same as the
  committed ones. Regenerating both diffs gives verify.diff and dry.diff
  exactly. The changes I read in them are the 0.4.0 names and values, the
  additions of AD 4 and AE 2, the TX9 control fix, and four parallel dry runs.
- The scripts hold no command that publishes, yanks, logs in, commits, tags or
  pushes. The one network command is the curl at m12p4-p5-verify.sh:320, used
  in logged mode only.
- Departure from AD 5: two dry runs, not one. The draft says so. The d1 and
  final scripts differ only in the TX9 control and its note in the head.

Checks weaker than they look (none changes the result):

a. The three files cargo writes (.cargo_vcs_info.json, Cargo.toml, Cargo.lock)
   are counted, not compared with the tag. The first two have some fields
   checked. That Cargo.lock differs from the workspace's is only a note
   (verify-emend.log:2895, verify-emend-calc.log:2157). The gap is closed by
   other evidence: the crate files built from a clone of the tag are
   byte-identical to the fetched ones (my cmp).
b. For emend, the index's dependencies are printed but not checked. I compared
   them by hand: quick-xml =0.42.0 and zip =8.6.0, as in the tag's manifest.
c. No control or negative run plants a wrong full cksum for 0.4.0. The controls
   plant a yanked line, an empty reading and a wrong 8-digit prefix.
d. Both whole-run negatives change src/lib.rs only. A changed README.md is
   tested by a control inside section 8, not by a run of its own.

### 2. Logs

Every line the spec requires is there:

| Item | verify-emend.log | verify-emend-calc.log |
|---|---|---|
| both checksums in full | 1187-1188 | 1161-1162 |
| compared, not yanked | 1189 | 1163 |
| planning's digits | 1190 | 1164 |
| versions exact | 1193 | 1167 |
| earlier versions not yanked | 1194-1198 | 1168 |
| packaged files against the tag | 1727-1734 | 1471-1476 |
| README.md and src by sha256 | 1918-1920 | 1588-1590 |

The negatives are refused with exit 1, two FINDING lines and one STOP each:
dry-d2-emend-neg.log:1749, 1916, 1917; dry-d2-calc-neg.log:1513, 1608, 1609.

My own recomputation, with separate code, from the fetched files:

- emend: 832624 bytes, sha256 79f63828...e808; emend-calc: 235062 bytes,
  d2eebd2e...b4df. Each equals the index's cksum and the page's checksum.
  No listed version of either crate is yanked.
- Against `git show v0.4.0:...`: emend 90 of 90 files equal, 79 of them
  README.md and src; emend-calc 47 of 47, 43 of them README.md and src. No
  src file of the tag is missing from either package.
- Each .cargo_vcs_info.json names c819ec8 in full, with no dirty mark.

### 3. The draft README

- Hash table: all 13 hashes recomputed and equal. Runs table: all 10 rows
  recomputed and equal. Each log equals its raw run's verify.log, and holds
  its script's sha256 and full text.
- The sizes, versions, file counts, dependency line, modes tables (90 and 37)
  and the quoted d1 control text are all in the logs or my recomputation.
- a. "None differs from the tag's tree and none lies outside it", said of 93
  and of 50 files, holds for the 90 and 47 compared. The other three are
  cargo's and were not compared. The opening bullet has the same gap. I
  suggest naming the three there.

### Scan of the record files

- 0 home, mount or temp paths, 0 email addresses, 0 token patterns, 0 bytes
  outside ASCII, so no U+2014.
- The four negative logs print the local account's user and group name in the
  tar listing of the repacked crate: 117 lines in each emend log, 73 in each
  emend-calc log. The committed 0.3.0 negative logs have the same. AD 5
  names home paths only, so this breaks no rule. Scrubbing would change four
  hashes and the sentence "Each log is as its script wrote it".

### Not checked

- The registry itself: I made no network call and used the fetched copies.
- The maintainer's word, how the crates were published, and planning's message:
  I know them only from ruling AE.
- That no session published, yanked or pushed. The logs show the token
  variables absent; the local origin/main reads c819ec8.
- That dry.sh was the same for d1 and d2: its hash is in no log. Its file time
  is before d1's start, which agrees with the claim.
- I did not re-run any script.
