**Independent check 2: the push, the tag, the post run and the proposed record of the 0.4.0 close-out.** Read-only; run from 2026-12-26T05:11Z. I did not rerun the privacy scans or the gate.

**Verdict:** nothing found blocks the record commit. No figure, hash or time in README.md is wrong. The main limit is evidence for the four conditions (question 2).

**1. Do the push, the tag and the record do what the rulings and the word say, and nothing else? Yes.**
- By my own commands: origin's main, refs/tags/v0.4.0, local HEAD and the local tag are all c819ec848e2b70f8d6b43c8c216c941c6b8b1b50. The tag's object is a commit, so it is lightweight. The remote holds only main and six tags; the five older ones have the ids post.log lists.
- The range is 86 commits, no merges. Trailers are 9 and 77, as ruling AB accepts. All 86 author and committer addresses are no-reply ones. No session line.
- Order: I also read the implementing session's transcript, which is not in the record. The authorisation is a message of human origin at 04:41:12Z, in the exact words README.md quotes. The push command was issued at 04:41:16Z, and the tag file was written at 04:41:17Z. The local reflog shows one update of origin/main by push, at 04:54:00Z. All fall on 2026-12-26 UTC (AA 5).
- The command was one `git push origin main v0.4.0`, without force, run only if the conditions held.
- The record is not yet made: the tree is clean and records/logs/m12p4-close does not exist. It leaves out pre/pkg-3 and pre/lane-packaging, as item 5 of the word asks. The word itself is not yet in the spec; README.md says so.
- AA 7: the logs' only cargo commands are `cargo package ... --offline`. A pattern search of this project's session transcripts from 2026-12-26T00:00Z found no registry command run.

**2. Do the logs contain every required line, each with its result? Yes for the post mode; only in sum for the four conditions.**

post.log:
- Remote main: 943-946. Remote tags, exact list: 949-957. Remote tag on the pushed head: 961-963. Local tag and its type: 964-969.
- Range: count 979-983, list 1071, straight line 1073.
- Range scan: 2554-2559, 86 commits, 4111 blobs, 0 findings.
- Whole-history scan at v0.4.0: 2577-2582, 1457 commits, 6554 blobs, 0 findings.
- Clock samples: 2589, 2592, 2595.
- ci: 2597-2615 (conclusion 2609, jobs 2611 and 2615). msrv: 2616-2634 (conclusion 2628, jobs 2630 and 2634). `gh` gives me the same ids, event, head and conclusions.
- Summary: 2655-2660, 465 as expected, 0 not, 0 FINDING, exit 0.

The four conditions:
- push-output.txt line 2 is one line, "four conditions hold". The readings of HEAD, tree, remote main and date are not printed separately. README.md says this.
- The command text, in the transcript only, does test all four, and also the branch and the absence of the tag on origin, before `git tag`. So the check was made, but the record alone cannot show how. This is the one gap that matters; it is a gap of evidence, not of conduct. Quoting the command in README.md would close it.

**3. Does every number, hash, time and quoted string in README.md appear in a primary? Yes, except the claims listed below.**
- Recomputed and equal: all seven sha256 in the table, the word's sha256, and the script lengths 919 and 906. The script printed in each log equals its script file. The files equal the originals beside record/.
- Runs table: starts, ends, counts and exit statuses equal the three logs. Counting the as-expected lines myself gives 482, 491 and 465. The trial's one "no" is the date check, dry1-pre.log line 2567.
- pre.log: nine PASS lines at 2733-2741, 0 figure findings at 2727, 92 and 49 files at 2934, date at 2600-2601, whole history at 2945.
- Push times, scan counts, run ids and the 42.2 to 42.9 second offsets are as printed.

Claims with no primary in the record's files:
- The authorisation and its quotation. README.md says so; I found it in the transcript.
- That the branch and the missing remote tag were also read before the tag. README.md says the single readings are not held; the transcript's command supports it.
- That the word was "named by message", and "No force" as such. The push output shows a plain fast-forward, and the command has no force flag.
- "The post mode ran once" and "the one trial": there is one run directory for each, which fits but does not prove it.
- "No command named either crate to the registry": the logs support it for the script only.

Small points, none an error:
- "After both workflow runs had completed" needs the clock offset. post.log starts at 04:57:21Z by the local clock, but msrv completed at 04:57:43Z by GitHub's. With about 42 seconds added, the start is about 20 seconds after msrv ended. README.md gives the offset but does not connect it to this claim; one sentence would help.
- The post log's first home-path count cannot fail, as check 1 noted for the pre log (its point b).

**Content scan of the eight files in record/:** 0 non-ASCII bytes, 0 U+2014, 0 absolute home paths, 0 email addresses other than no-reply ones, 0 session links, 0 key-like strings, 0 workbook file names or corpus paths. A count against the private denylist gives 0 hits, and its control gives 1. I saw nothing that looks like private workbook content. This answer is the ninth file and needs the commit's own scan.
