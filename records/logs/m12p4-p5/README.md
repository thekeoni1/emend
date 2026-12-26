# specs/0071 P5 logs: emend 0.4.0 and emend-calc 0.4.0 read back

This is P5 of `specs/0071-excel-check-and-release-0-4-0.md` (Milestone 12
part 4), under planning's rulings AD and AE, both in the spec at b034b56.

- Both published crates equal the tag `v0.4.0` (c819ec8): each crate
  file's sha256 is the index's cksum, no packaged file but the three cargo
  writes (`.cargo_vcs_info.json`, `Cargo.lock`, `Cargo.toml`) differs from
  the tag's tree, and README.md and every file under src have the tag's
  sha256. Cargo's three are not compared with the tag.
- The maintainer published both from their own terminal, from a checkout
  of the tag. The maintainer's word was given in the planning session and
  passed on by planning's message (ruling AE 1).
- Two dry runs were made, not one. The first, d1, stopped both positive
  runs at a control that was wrong; the control was corrected and d2 is
  the dry run ruling AD 5 asks for. See "The first dry run".
- Then one logged run per crate, on a clean tree at b034b56.
- No token was set, read or logged. No session published or yanked
  anything. Nothing was pushed.

| File | What it holds | sha256 |
|---|---|---|
| m12p4-p5-verify.sh | the verify script, run once per crate, in dry run d2 and the logged runs | b9d24bf8c1dfaf5976611ed39147dbb0edeac1c2d1beb786c4e0558869b96156 |
| m12p4-p5-verify-d1.sh | the script as dry run d1 ran it, before TX9 | 67047121839f935105dd99faf05cdea06d5c5c6894c7b0f5c39624034ad1a120 |
| dry.sh | the dry driver, the same for d1 and d2 | e6e974207d9e684cc1b13f974ee1bc918f073777e785ce92044b4b42696a9151 |
| dry-d1-emend-pos.log | first dry run: emend, the locally built crate file | 680c781de0cfc974738ed1647ad82b4c4dd2e187c04b3d011dab7e0f83c5ebfe |
| dry-d1-emend-neg.log | first dry run: emend, one byte of src/lib.rs changed | a8213b9b6b1f88bfbbcb68cddb5a3978841b468bb0e80b703fa20ddfef48a5e0 |
| dry-d1-calc-pos.log | first dry run: emend-calc, the locally built crate file | b2fd432d644175a6f85a480752c46fc21c0d42842b28099c9769193ab4a4c6e3 |
| dry-d1-calc-neg.log | first dry run: emend-calc, one byte of src/lib.rs changed | 0c9a37b521bcc47337e74ce4728ab6a408eae78067c2e1afce75a5ff5736c8d7 |
| dry-d2-emend-pos.log | second dry run: emend, the locally built crate file | 09ad05a32e8b7825036e0f08c8015f5ffb292753ddda408e1652891a555d3cc6 |
| dry-d2-emend-neg.log | second dry run: emend, one byte of src/lib.rs changed | b42bf7deb002923ac1ac48150cff5253648cf95e585fc2ee3bd93aedd5a6b7bb |
| dry-d2-calc-pos.log | second dry run: emend-calc, the locally built crate file | f3290d1890dfdaab66d7b3e66175a22c46b46e8233fdd619748fca39c290d4e4 |
| dry-d2-calc-neg.log | second dry run: emend-calc, one byte of src/lib.rs changed | ae7b2ea19950330e1fd909d7ae98e7a6c38ea300791d5d47b19b64da92c34604 |
| verify-emend.log | the logged run for emend | 038b7a129fa018b430ac35a96db5a542243ec1ef5133ac5a04f31d25969bc8df |
| verify-emend-calc.log | the logged run for emend-calc | e201979896e3b243640cb06e990897e0f26d9964b491bc09d37e0c7586f085d7 |
| independent-check-1.md | the independent check's answer, verbatim | named in the commit message |

Each log is as its script wrote it, and prints that script's sha256 and
the script in full.

## The script

m12p4-p5-verify.sh is specs/0066 P5's verify script
(`records/logs/m11p6-p5/m11p6-p5-verify.sh`, sha256 32321356...) at
0.4.0. Its head names the changes TX1 to TX9. The new ones:

- TX4: both crates have an earlier version now, so 0.3.0's published crate
  file is an input for both, checked against its recorded cksum;
- TX6 (ruling AD 4): README.md and every file under src are compared by
  sha256 with the files `git show` reads from the tag's tree, in both
  directions, beside the byte comparison of every packaged file;
- TX7 (ruling AE 2): both checksums are printed in full and compared, and
  in a logged run the index's cksum must begin with the digits planning
  read;
- TX1: the user agent is the generic "crate-verify".

dry.sh is specs/0066 P5's dry driver for 0.4.0. It builds both crate files
offline in a local clone of `v0.4.0`, writes the indexes and pages itself,
and makes a positive and a negative run for each crate, the four at the
same time.

## The runs

| Run | Started | Ended | exit | lines | as expected | no | FINDING | STOP |
|---|---|---|---|---|---|---|---|---|
| dry-d1-emend-pos | 2026-12-26T18:19:50Z | 2026-12-26T18:19:58Z | 1 | 2853 | 101 | 2 | 0 | 1 |
| dry-d1-emend-neg | 2026-12-26T18:19:50Z | 2026-12-26T18:19:55Z | 1 | 1927 | 69 | 3 | 2 | 1 |
| dry-d1-calc-pos | 2026-12-26T18:19:50Z | 2026-12-26T18:19:56Z | 1 | 2137 | 104 | 2 | 0 | 1 |
| dry-d1-calc-neg | 2026-12-26T18:19:50Z | 2026-12-26T18:19:54Z | 1 | 1619 | 72 | 3 | 2 | 1 |
| dry-d2-emend-pos | 2026-12-26T18:20:13Z | 2026-12-26T18:20:22Z | 0 | 2900 | 117 | 0 | 0 | 0 |
| dry-d2-emend-neg | 2026-12-26T18:20:13Z | 2026-12-26T18:20:18Z | 1 | 1933 | 69 | 3 | 2 | 1 |
| dry-d2-calc-pos | 2026-12-26T18:20:13Z | 2026-12-26T18:20:20Z | 0 | 2180 | 120 | 0 | 0 | 0 |
| dry-d2-calc-neg | 2026-12-26T18:20:13Z | 2026-12-26T18:20:17Z | 1 | 1625 | 72 | 3 | 2 | 1 |
| verify-emend | 2026-12-26T18:20:29Z | 2026-12-26T18:20:40Z | 0 | 2928 | 119 | 0 | 0 | 0 |
| verify-emend-calc | 2026-12-26T18:20:29Z | 2026-12-26T18:20:37Z | 0 | 2186 | 122 | 0 | 0 | 0 |

"no" counts the lines that end ": no", the summary line among them. Each
negative's two FINDING lines name src/lib.rs, one from the byte comparison
and one from the sha256 comparison.

## The first dry run

In d1 both positives ended with exit 1 at one control: "the same
comparison refuses a planted file naming another commit, and its reader
exits 0". The control, carried from 0.3.0's script, makes another commit's
name by writing 0 as the last digit of the tag's sha. The full sha of
c819ec8 ends in 0, so the planted name was the tag's own and was rightly
not refused. It is a fault of the control, not of a crate file. TX9 writes
a digit the sha does not end in; nothing else of the script changed
between d1 and d2 but its head's note of this.

## What the logged runs show

emend (verify-emend.log):

- the crate file, 832624 bytes, sha256
  79f63828f734ac5da1e58e3eaa74982736d7603b29352f14d5f4ac641e78e808,
  equal to the index's cksum for 0.4.0; yanked false; rust_version 1.89;
- the index's versions exactly 0.1.0 0.1.1 0.1.2 0.2.0 0.3.0 0.4.0, the
  five earlier ones yanked false with the recorded cksums;
- 93 files: the close-out's 92 and `.cargo_vcs_info.json`. 90 are compared
  with the tag's tree and equal it, none lies outside it, and three are
  cargo's; the tag's files not
  packaged are `examples/edit_cell.rs` and `examples/new_workbook.rs`;
- by sha256, README.md and the 78 files under src: 79 equal, 0 differing,
  0 only in the package, 0 only in the tag;
- `.cargo_vcs_info.json` names c819ec8, `crates/emend`, not dirty;
- the page names emend, the tag's keywords and categories, and exactly
  the six versions, yanked false, with the index's checksums.

emend-calc (verify-emend-calc.log):

- the crate file, 235062 bytes, sha256
  d2eebd2e2ba774112d5f138d024009db33fb2fffc8a2f03b4b9654bd5633b4df,
  equal to the index's cksum for 0.4.0; yanked false; rust_version 1.89;
- the index's versions exactly 0.3.0 0.4.0, 0.3.0 yanked false with the
  recorded cksum;
- one dependency, as in the tag's manifest: emend `^0.4.0`, normal, not
  optional, default features on, features cache, dates, metadata, numfmt,
  refs, tables;
- 50 files: the close-out's 49 and `.cargo_vcs_info.json`. 47 are compared
  with the tag's tree and equal it, none lies outside it, and three are
  cargo's; every file of
  `crates/emend-calc` is packaged;
- by sha256, README.md and the 42 files under src: 43 equal, 0 differing,
  0 only in the package, 0 only in the tag;
- `.cargo_vcs_info.json` names c819ec8, `crates/emend-calc`, not dirty;
- the page names emend-calc, the tag's keywords and categories, and
  exactly the two versions, yanked false, with the index's checksums.

The crate files dry.sh built in a local clone of the tag have the same
sha256 as the published ones, for both crates (the two logs of d2's
positives and the two logged runs).

## The modes (a NOTE)

| Crate | packaged | the tag's tree | differ from the tag | differ from 0.3.0 |
|---|---|---|---|---|
| emend | 644:93 | 644:92 | 0 | 90 |
| emend-calc | 644:50 | 644:47 | 0 | 37 |

0.4.0's packaged modes are the tag's. The files 0.3.0 shares with them
were 755 there, but for cargo's three, which is the difference from 0.3.0.

## Independent check

The answer of a fresh agent, verbatim:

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

## Response to the check

- 3a: true. The opening bullet and the two file counts now name cargo's
  three files. Nothing else above the check changed after it.
- The scan's note: the four negative logs are left as written, with the
  local account's name in the tar listings, as 0.3.0's are. Planning may
  rule before the next push.
- 1a to 1d: left as they are; planning may rule.
