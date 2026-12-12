# Milestone 10 part 5 P4: the release texts and the manifest of 0.2.0

Spec: `specs/0058-excel-check-and-release-0-2-0.md`, "The release texts
and the manifest (P4)" and "P4: the brief's points" (committed in
c8bcda3). Planning's word for this one logged run came by message as
ruling M, which planning writes into specs/0058 after this record commit.

| Role | Commit | Subject |
|---|---|---|
| base | 7dc860c | M10 part 5 P3 record: the Excel check, two rounds, log, checks |
| doc | c8bcda3 | M10 part 5 P4: commit planning docs (0058 P3 verification, P4 brief; ROADMAP) |
| code | a89ad81 | M10 part 5 P4: the crate's version is 0.2.0 |
| texts (release commit) | 8cfdf2d | M10 part 5 P4: the README, the CHANGELOG and the crate's documents carry 0.2.0's texts |

## Files

| File | What it holds | sha256 |
|---|---|---|
| gate.log | the logged run at 8cfdf2d: the environment and the free space; the three commits, their files and messages; the gate; `scripts/msrv.sh`; the docs with every feature and with none; the six size probes, the budget and the costs; the texts against those figures and the records they cite; the packaging dry run; the scans; the tool guard; the run's target removed | 3be7338f524aa9353f8bee8c7ed896ecdda0821c55d594a98529b1217ba34fca |
| m10p5-p4-verify.sh | the driver as run | 5e1561ddac34fed9565057813c03810fbe1abfb1674e76242c1016e7f666770b |
| independent-check-1.md | the independent check's answer, verbatim, under a short header | named in the commit message |

The size record this phase adds is
`records/size-m10p5-2026-12-11-8cfdf2d.md`, its figures read from this
log. The README, the CHANGELOG and `crates/emend/src/autofit.rs` cite this
log by this path for the budget and the costs, as `specs/0053` ruling A
had the 0.1.2 texts cite theirs.

Log form (`specs/0050` ruling H): a line beginning `$ ` is followed by
that command's own output; every line the driver prints begins `# `. The
roots are declared in the log's first lines. Neither file here holds a
home path.

## What the log shows

"gate log checks all as expected: yes", "FINDING lines: 0", "checks and
controls not as expected: 0", "script exit status: 0". 122 lines end
"as-expected". The run started 2026-12-11T23:57:58Z and ended
2026-12-12T00:10:56Z.

- The environment (lines 486 to 504): at least 40 GiB free before
  building (line 491); both token variables absent (lines 494, 496).
- The commits (lines 505 to 625): each message ASCII alone with the one
  Co-Authored-By line (line 535); the code commit's two changed lines in
  each file the version lines, 0.1.2 to 0.2.0 (line 560); every changed
  source line of the release commit a doc comment (line 620).
- The gate printed PASS for each of its nine steps (line 638).
  `scripts/msrv.sh`: eight commands, each exit 0, test counts 547, 1389,
  547, 1389, "PASS msrv 1.89" (lines 4615 to 4618). The docs built with
  every feature and with none (lines 4626, 4631).
- The sizes (lines 4632 to 4946): the format probe 989576, the budget
  989576 - 533216 = 456360, 2392 under the ceiling 458752; `refs`
  58332; `autofit` 104040 over the core and 54000 over `read` (lines 4934
  to 4944). Each is the figure the texts cite.
- The texts (lines 4949 to 5092): the CHANGELOG's first entry
  "## 0.2.0 (2026-12-11)", the release commit's committer date in UTC
  (lines 4950, 4955), the entries below it byte-identical to 7dc860c's;
  the README's and the crate documents' figures and citations; the stale
  phrases absent; every record the texts cite present at the release
  commit but this log itself (line 5090).
- The packaging dry run (lines 5093 to 5325): the archive outside any
  repository; 87 names, the `src/` and `template/` names the tree's files
  exactly (line 5191); against 0.1.2's list no name gone and 12 added,
  exactly the source files added since v0.1.2 (lines 5294, 5295); no
  example and no `CONTRIBUTING.md`; "Packaging emend v0.2.0" and
  "Packaged 87 files" (lines 5320, 5321); the three warnings of
  `specs/0053` ruling B and no error (line 5323).
- The scans (lines 5326 to 5340): no U+2014 at the release commit (line
  5328); the privacy scan over 7dc860c..8cfdf2d, 3 commits, 3326 blobs, 0
  findings (lines 5332, 5335); the tree clean at the end (line 5337).
- The run's target, 5079199744 bytes, removed last (the log's last
  lines).

## One dry run, one logged run

1. d1, driver 8cb9fe98ca223372e58ead28d3e5551667626e195b23f86deebb8526e5b9786b
   at 8cfdf2d, log
   e8e06942be8b37b650e38b15f6ba72bdf9fe812bed0b9e06cd76fdfd4985b6bb, not
   committed: 120 as expected, 1 not, 0 FINDING, exit 1. The one "no" was
   the driver's: its check that the README no longer holds "part 5"
   matched the README's "Milestone 5 part 5's five chart samples", a
   correct sentence. The pattern was narrowed to "Milestone 10's part 5"
   and "part 5's Excel check", which occur 0 times at 8cfdf2d and 2 and 1
   times at 7dc860c. That line is the whole difference between the two
   drivers. Planning accepted it with no second dry run (ruling M 1). The
   one pattern made two checks, so the logged run reads 122 as expected
   where d1 read 120 and one not.
2. The logged run, once, on planning's word: driver 5e1561dd... at
   8cfdf2d, log 3be7338f..., all as expected.

Each run built into its own run directory and removed its target at the
end (`specs/0058` ruling E 3). The development build under the phase
directory is removed after this commit by the same form.

## Independent check

`independent-check-1.md` holds the answer of a fresh subagent, verbatim
under a short header: Q1 PARTLY, Q2 YES, Q3 YES. Its Q1 names sentences
of the release commit's texts that claim more than the record they cite,
or that carry no citation of their own. The release commit is not changed
in this record; those points go to planning, with Q3's caveat that the d1
figures stand in no committed primary.
