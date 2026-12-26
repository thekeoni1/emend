**Independent check, pre mode of the 0.4.0 close-out, run at c819ec8.** Read-only. I did not rebuild, rerun the privacy scan, or query the remote.

**Verdict:** nothing found blocks planning's reading. No figure in the draft is wrong. Some checks are weak (question 2).

**1. Does the diff do what the spec says and nothing else? Yes, with one small departure.**
- The driver's change adds c819ec8 to the range list and moves the count from 85 to 86. It names ruling AB's commit as HEAD and moves the ruling AA check to HEAD^. The post mode's subject text changes to match.
- Departure, harmless: AB 3 says "nothing else of the driver changes". The driver also gained four checks on the new commit (HEAD^ subject, file list, sha256, message) and a header comment. The header comment states this.
- 482 + 1 checks in the trial, plus these 4, plus 4 message and tree checks for the new commit, gives 491.
- The driver has no tag-making or push command. It commits once, in a scratch repository under pre/ctl-repo, as a control.
- `cargo package` names both crates, but with --offline. No publish command is there, and the publish dry run is left out (AB 1). It reads GitHub with `git ls-remote` and `gh repo view`.
- Repository after the run: HEAD c819ec8, tree clean, five local tags, local origin/main ref still 6f23cdd, no file under .git modified since the run began. c819ec8 changes the spec alone, sha256 c161ef17..., as its message says.
- I cannot confirm from these files that a message started the run (AB 4).

**2. Does the log hold every required line? Yes, each with its result.**
- Exact range list (AA 1): lines 991-1087. List and order at 1084, count at 996. My own `git rev-list` gives the same 86.
- Gate: lines 2731-2747. Nine PASS lines at 2733-2741, exit 0 at 2742.
- P4's text check: lines 2633-2730. Result at 2727-2728, planted wrong budget refused at 2730. The 16 figures given equal those in P4's run.log.
- Packaging: lines 2748-2942. Exit status checked at 2847, 2902 and 2933. 92 and 49 files, both verified, at 2934.
- Whole-history scan: lines 2943-2954. 1457 commits, 6554 blobs, 0 findings at 2945. The scan stops with an error if the private denylist is missing, and no override notice is printed, so the default denylist was used.
- Changelog date: lines 2598-2601. The check can fail: it read "no" in the trial.

Weak checks, most important first:
- a. "The README packaged with emend is the tip's" (2851), and the same for emend-calc (2906), compare the extracted archive with the commit it came from. Neither opens the .crate file, so neither can catch a wrong packaged README. P5 compares the published files with the packaged files of the tagged commit, not with the tree. Matters modestly; the wording claims more than is tested.
- b. The first of the three home-path counts (last line) cannot fail: the log is scrubbed of the home directory before it is counted. The other two can catch only paths outside this home directory.
- c. That count covers pre.log alone. The raw files pre/pkg-3 and pre/lane-packaging do hold the home path. This matters if raw outputs go into the record: leave them out or scrub them.
- d. "No command shows a request" (2935) can hardly fail, as every command runs offline. Its control tests only the pattern.
- e. The whole-history count is checked as "no fewer than" 1277 and 1363, not as equal to the history. The real count is equal: `git rev-list --count HEAD` gives 1457.
- f. The driver checks 7 of the 16 text-check figures against P4's log. I compared the other 9; they match.
- g. The archive step's exit status is tar's, not git archive's. The manifest test and the file lists cover most of that gap.

**3. Does every number and quoted string in the draft appear in a primary? Yes.**
- Recomputed: driver sha256 b0b494de..., log sha256 7c7ea98f..., 3002 lines, full HEAD hash, 86 ahead, 1457 commits. The driver text printed in the log is identical to the file.
- Counted from the log, leaving out the printed script: 491 as-expected, 0 "no", 0 FINDING. These equal the summary at 2996-2998.
- Read in the log: start 2026-12-26T02:33:12Z, end 2026-12-26T02:46:10Z, exit status 0, home paths 0; 0; 0, both dates 2026-12-26. The blob count 6554 and the scan's 0 findings are from the log only.
- The five tag names, the clean tree and the unmoved HEAD are confirmed by command. That nothing was pushed rests on the log's remote reading early in the run (from line 958) and on the driver holding no push; I did not ask the remote again.

Small omissions in the draft, none an error:
- "No commit made" is true of emend; the scratch control commit is not mentioned.
- The home-path line does not say that it covers the log alone (b and c above).
- It gives no line for the gate, the text check or the packaging, which AA 2 names. They are covered only by the total of 491. I suggest adding one line each.
