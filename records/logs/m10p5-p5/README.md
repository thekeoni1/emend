# M10 part 5 P5 logs

specs/0058-excel-check-and-release-0-2-0.md, "The publication and its
verification (P5)" and "P5: the brief's points (planning, 2026-12-12)",
which carry specs/0053 P2 and its ruling C with 0.2.0 for 0.1.2. The
phase commit is the P5 doc commit
33b91e25fdcb07bdb3db7f1eb41db67eb6006e0f. It committed specs/0058 at
sha256 58be9b62d66bd9d7c868d4e2669b7b8a7c8c1ce7792c67321c82f69e0ee90882
and ROADMAP.md at sha256
178c918433796acea757a2a9d1034d4133ba60275f8b9f107374cc299c0aec6a
(verify.log lines 866-872 check both against the pinned values).
`<phase>` is the phase's directory, `<home>/.cache/emend-build/m10p5-p5`.

The maintainer published emend 0.2.0 and told planning it was
published. Planning briefed P5 and gave its word on the driver by
message. The message named the driver, logged.sh and the dry d2 logs it
had read; it is not in the repository. Planning's condition: one
reachability read outside the log first. The implementing session reports
that the read printed 200; it is not recorded in any log. The logged run
was then made once, with the working tree clean.

## The logged run

| Log | Last line | sha256 |
|---|---|---|
| verify.log | # script exit status: 0 | 9d1eab26de7bfc9a1aa155062755282e53474e37372e60647bee44533a6cb72a |

The run went from 2026-12-12T13:29:23Z to 2026-12-12T13:29:31Z (lines
2 and 2360). It ended with exit 0, and the outer output was 0 bytes.

The summary (lines 2355-2362):

- FINDING lines 0;
- checks and controls not as expected 0;
- STOP lines 0;
- NOTE lines 87: two count lines, then one line per mode difference,
  85 against the tag's tree and 0 against 0.1.2's;
- "verify log checks all as expected: yes".

101 lines end ": as-expected" and none ends ": no".

- ANTHROPIC_API_KEY is unset and the two registry token variables are
  absent (lines 853-856). No token was set, read or logged.
- The tree is clean at entry and at the end (lines 874 and 2354).
- The tag v0.2.0 is lightweight on
  fcc731049df46c89a9ac2e4334943e4c80559bad, the close-out doc commit by
  its subject (lines 878-889).
- The recorded values were read at the phase commit (lines 890-904):
  - "Packaged 87 files" from records/logs/m10p5-close/pre.log;
  - the cksums of 0.1.0, 0.1.1 and 0.1.2 from
    records/logs/m9p3-p2/verify.log.
- Each of the four inputs was fetched by curl with user agent
  "emend-verify", exit 0 and HTTP 200 (lines 907-938):
  - the crate file, 820441 bytes, sha256
    7174df80450ca69fe056787813ce475a4a01cdbe564a29034653be84c2b38de8
    (line 936);
  - 0.1.2's crate file, 726936 bytes, sha256 equal to the recorded
    aad8fe0f17354df07cd1080127abb636d51a11708db476c139bfa4462bada41a
    (lines 937-938);
  - the index entry, 2481 bytes;
  - the registry page, 9288 bytes.
- The index (lines 939-959):
  - one line for 0.2.0, yanked false, rust_version 1.89, its cksum the
    crate file's sha256;
  - one line each for 0.1.2, 0.1.1 and 0.1.0, yanked false, each cksum
    the recorded one.
- The package holds 88 files: the close-out's "Packaged 87 files" plus
  .cargo_vcs_info.json (lines 1246-1247).
- Against the tag's tree, byte for byte by cmp (lines 1427-1440):
  - compared 88 of 88: equal 85, differing 0, outside the tag's tree
    0, written by cargo 3;
  - cargo adds .cargo_vcs_info.json and Cargo.lock and rewrites
    Cargo.toml;
  - the packaged Cargo.toml.orig equals the tag's
    crates/emend/Cargo.toml;
  - the tag's crates/emend files not in the package are exactly
    examples/edit_cell.rs and examples/new_workbook.rs.
- .cargo_vcs_info.json names fcc7310, crates/emend, not dirty (line
  2306).
- The packaged manifest reads name emend, version 0.2.0 and
  rust-version 1.89. Its keywords and categories equal the tag's (lines
  2327-2330).
- The registry page lists 0.1.0, 0.1.1, 0.1.2 and 0.2.0, each once and
  yanked false, with the index's checksums. Its keywords and categories
  are the tag's (line 2345).

## The file modes (a NOTE for the maintainer, not a finding)

Section 8 (lines 1453-2001) reads each file's mode from the crate
file's tar headers:

- The package's modes by count: 644:3 and 755:85 (line 1545). The
  tag's tree is 644:87 (line 1635).
- Against the tag's tree (same, differs, cargo, absent): "0 85 3 0"
  (line 1725). Every one of the 85 files copied from the tag is 755
  where the tag has 644. Cargo's three files are 644 (line 1727).
  Lines 1728-1813 print the count and the list of 85.
- Against 0.1.2's published crate file (same, differs, new in 0.2.0,
  gone since 0.1.2): "76 0 12 0" (line 1983). 0.2.0 carries the same
  modes as 0.1.2 for every file the two share. 0.1.2's crate file reads
  as specs/0053 ruling C 4 found it: 73 files 755 and cargo's three 644
  (lines 1892-1893).
- The tar listing (lines 973-1060) shows the same: 85 lines
  -rwxr-xr-x and 3 lines -rw-r--r--.

Every packaged file's bytes equal the tag's. The cause of the 755 modes
was not measured. By specs/0058 P5 point 5 the maintainer decides on
them, as with 0.1.2.

## Scripts

| File | sha256 |
|---|---|
| script `<phase>/scripts/m10p5-p5-verify.sh`, committed here as m10p5-p5-verify.sh | 825fcbeb5e3938c27bf7a2fa2db76fcff9e193084ebbced85eafe6790f96337d |
| model `<phase>/scripts/model-m9p3-p2-verify.sh` | f9509ff3aa565f2522e712b80dc026e96ce4e23d8e93706c7ef94fd5697cc957 |
| dry driver `<phase>/dry.sh` | 44bb22ddbf6f383e020099974b956a80a8f339ffaa8717964c78060daa86d09d |
| logged driver `<phase>/logged.sh` | 6a812211890bddda8130f9fb81a9364a3f3fbae15d4515add4ac3d28a0adb1b3 |

The model is M9 part 3 P2's verify script. The script carries its
checks with the changes SW1 to SW6 named in its header. It was
generated from the model by `<phase>/gen/gen.py` (not committed). verify.log prints the
script and its sha256 (lines 28-29).

## The dry runs

The dry runs are under `<phase>/dry/dN`, with no network. Each 0.2.0
crate file was built by `cargo package -p emend --offline --no-verify`
in a local clone of the tag. 0.1.2's crate file was the published one
that M9 part 3 P2's logged run downloaded, checked against its recorded
cksum. The index entry and the page were written by the dry driver.

- d1 (logs under `<phase>/dry/d1`, not committed): pos exit 0 and neg
  exit 1, as expected. Two wording faults were
  fixed before d2. The NOTE total counted the two count lines without
  saying so, and an empty list printed as blank.
- d2 pos: exit 0, 0 FINDING lines, 101 lines as expected, 0 "no".
  2347 lines, sha256
  fe2c5658371fed6e9551286f3b991f17d99c005c04c5dee8e51c23c8de43e2b6.
  The local build's modes all read 644 (0 differences against the tag,
  73 against 0.1.2).
- d2 neg (one byte of the packaged src/lib.rs changed and repacked):
  exit 1, one FINDING ("the packaged src/lib.rs differs from the tag's
  crates/emend/src/lib.rs") and one STOP. 1486 lines, sha256
  e2686ca8a0c50a0e877b8271c0cd58bc66bd2e38045c42f4244564e901bc80c5.
