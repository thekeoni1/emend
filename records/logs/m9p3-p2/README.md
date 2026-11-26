# M9 part 3 P2 logs

specs/0053-release-0-1-2.md, "The publication and its verification
(P2)", which carries specs/0049 "The publication and its verification
(P4)" and its rulings Q and R with 0.1.2 for 0.1.1, and specs/0051
ruling L. The phase commit is the P2 doc commit
150ccca831bcdf7baaf3810454cfef6eab6227b6. It committed specs/0053 at
sha256 ff982cab8be9320dd45454807d8329481c85540597aee0c0ef60bc4347c0907a
and ROADMAP.md at sha256
e6808bf0eefb1efb4d54937b3aa80d42165c6bada7b63be093c0f0848a428033
(verify.log lines 719-723). `<phase>` is the phase's directory,
`<home>/.cache/emend-build/m9p3-p2`.

The maintainer published emend 0.1.2 from a clone of the tag v0.1.2 on
the laptop and told planning it was published. Planning briefed P2, read
the dry run and gave its word on the driver; the logged run was made
once, after that word, with the working tree clean.

## The logged run

| Log | Last line | sha256 |
|---|---|---|
| verify.log | # script exit status: 0 | 476628cb8b28b5c47f45b6ed8c698e735cb20f28b7ed18f4c5375916c59cfcd3 |

Run 2026-11-26T19:37:34Z to 2026-11-26T19:37:40Z (lines 2 and 1567);
exit 0; the outer output 0 bytes. The summary (lines 1563-1569):
FINDING lines 0, checks and controls not as expected 0, STOP lines 0,
"verify log checks all as expected: yes". 84 lines end ": as-expected"
and none ends ": no".

- ANTHROPIC_API_KEY unset; the two registry token variables absent
  (lines 704-708). No token was set, read or logged.
- The tree is clean at entry and at the end (lines 725 and 1562).
- The tag v0.1.2 is lightweight on
  8bc601f0e7baae8a724d662fe8379999ea9696bb, the close-out doc commit
  by its subject (lines 729-740).
- The three inputs, each by curl with user agent "emend-verify", exit
  0 and HTTP 200 (lines 758-778):
  - the crate file, 726936 bytes, sha256
    aad8fe0f17354df07cd1080127abb636d51a11708db476c139bfa4462bada41a
    (line 779);
  - the index entry, 1834 bytes;
  - the registry page, 7434 bytes.
- The index (lines 782-796):
  - one line for 0.1.2, yanked false, rust_version 1.89, its cksum the
    crate file's sha256;
  - one line for 0.1.1, yanked false, cksum
    170be41f42a142818edc71662d16262a1bed9ae45d7f069054ac135f6a0d13c3;
  - one line for 0.1.0, yanked false, cksum
    8e0aae29cb62627cf08ead813aa4280a77c4adc9aee4b820f87dd7e650fc74b2.
  
  Both cksums equal the values records/logs/m8p3-p4/verify.log recorded
  (line 755).
- The package holds 76 files, P1's "Packaged 75 files" plus
  .cargo_vcs_info.json (lines 743-745 and 1047-1048).
- Against the tag's tree, byte for byte by cmp (lines 1204-1217):
  - compared 76 of 76: equal 73, differing 0, outside the tag's tree
    0, written by cargo 3;
  - cargo adds .cargo_vcs_info.json and Cargo.lock and rewrites
    Cargo.toml; the packaged Cargo.toml.orig equals the tag's
    crates/emend/Cargo.toml;
  - the tag's crates/emend files not in the package are exactly
    examples/edit_cell.rs and examples/new_workbook.rs (specs/0053
    ruling B).
- .cargo_vcs_info.json names 8bc601f, crates/emend, not dirty (line
  1515).
- The packaged manifest reads name emend, version 0.1.2,
  rust-version 1.89, and its keywords and categories equal the tag's
  (lines 1536-1540).
- The registry page lists 0.1.0, 0.1.1 and 0.1.2 each once, yanked
  false, with the index's checksums, and the tag's keywords and
  categories (line 1553).

## Outside the run's checks

The log's `tar -tvzf` listing of the crate file (lines 809-885) shows
the 73 files copied from the tag with mode -rwxr-xr-x (0755), and the
three files cargo writes (.cargo_vcs_info.json, Cargo.lock,
Cargo.toml, lines 810-812) with mode -rw-r--r-- (0644). No check of
the driver reads file modes. Every packaged file's bytes equal the
tag's: the cmp comparison counts 0 differing (line 1205). The
comparison with the tag's modes and with 0.1.1's is in planning's
ruling in specs/0053. The cause is not measured.

## Scripts

| File | sha256 |
|---|---|
| script `<phase>/scripts/m9p3-p2-verify.sh` | f9509ff3aa565f2522e712b80dc026e96ce4e23d8e93706c7ef94fd5697cc957 |
| model `<phase>/scripts/model-m8p3-p4-verify.sh` | b5ee24651c4a1a972da76669c9c7b43d3d1f9871db8e34142a5aac13a237b971 |
| dry driver `<phase>/dry.sh` | d123fb047bddd66da3c3fe43ec37f35078082d1368063cc4458cfd46b2446f51 |
| logged driver `<phase>/logged.sh` | 5585d591434ecf175694dda7e2a8f1feddf2bff9f0b7805f84b6557977efff24 |

The model is M8 part 3 P4's verify script, equal to the script printed
in records/logs/m8p3-p4/verify.log. The script carries its checks in M9
part 3 P1's frame, with the changes SV1 to SV10 named in its header.
verify.log prints the script and its sha256 (lines 28-29).

These choices were accepted by planning's word of 2026-11-26:

- the two examples unpackaged, with a control;
- the user agent "emend-verify", curl -q, no credentials;
- the registry page read kept.

## The dry runs

Under `<phase>/dry/dN`, with no network. Each crate file was built by
`cargo package -p emend --offline --no-verify` in a local clone of the
tag. The index entry and the page were written by hand, with 0.1.0's
and 0.1.1's cksums read from records/logs/m8p3-p4/verify.log.

- d1 stopped at the script's own self-check: a check's message held the
  form the python count looks for. Fixed. The self-print also took P1's
  "#     " form.
- d2 stopped on the carried check "every file of the tag's crates/emend
  is packaged": the two examples are left out by design. The check now
  requires exactly those two.
- d3 pos: exit 0, "verify log checks all as expected: yes", 0 FINDING
  lines (1567 lines, sha256
  7360e848e8c44ad016bdb99e46d23beadc5659a3aba19ff7788c359d6823fc03).
- d3 neg (one byte of the packaged src/lib.rs changed and repacked):
  exit 1, one FINDING ("the packaged src/lib.rs differs from the tag's
  crates/emend/src/lib.rs") and one STOP (1255 lines, sha256
  3e84948225a25aac366da996f349f080fade9c6ea8d459d91b279e70bc3d818d).

The dry crate file's sha256 was
79d03eccab361fa6f8812a5d41fec576ab9fc316757124517c7cf2f0306828a5, not
the published one's.
