# Independent check 1, Milestone 10 part 5 close-out

A fresh general-purpose subagent, given none of the conversation, read
six frozen files in the session's scratch directory, before the push: planning's
brief and rulings N and O as relayed (planning-brief.txt, sha256
b2b68613e3bf7ded54f8902e598b71533f2329e5d4e17a6fd47898222601340b), the
texts diff 8cfdf2d..fcc7310 for README.md and CHANGELOG.md (texts.diff,
2455831950448d130379cf6d45098506293794c5feb1c75539d513955390a622), the
logged driver close.sh (b61fd8a3735a710c23935762b2feca10e84fccf0864e73585f07953e35e2c388),
the dry1 driver close-dry1.sh
(9329d5c96bf48493aaa64458e95df68a41fa6c6939c064eb29b48e223d8bd203),
the logged pre.log
(37eb6a6b9245646dd994bd92ba920935f6d4a404831e14b6a13903db4222e38a) and
the draft report to planning (draft-report.txt,
7e263a5e4e79061a56fa1e2b2727a468d2d4c602f6a4bd9a34e68ef9e917845c), and
could run git in the repository. It answered the three questions of
CLAUDE.md. Its answer follows verbatim, extracted from the agent's
transcript (its last assistant text, sha256
52d37fbba240ad7be050ad4227e3d4b99a4cefb1d4047325352c465d59cd821f).

---

1. YES, with one note on the driver diff.
   - Four files: `git show --stat fcc7310` lists CHANGELOG.md, README.md, ROADMAP.md and specs/0058-excel-check-and-release-0-2-0.md. The message names each with a sha256, and recomputing `git show fcc7310:<path> | sha256sum` gives the same four values:
     - specs/0058-excel-check-and-release-0-2-0.md: bbcbeabd26422e7bbc58a3d497cbfa542fcf6e1affb4e428b1ded5d4a0251dfb
     - ROADMAP.md: c878bacf76b98f4c21e59279e0eba61df627bfa75020e1a575fb05ce74c06c38
     - README.md: a25596f5fc73fc68208ff47b951e83d5811b05d2a8956784844dc63428f4218d
     - CHANGELOG.md: 5b7a21ecef13c19f13a716120be1cbd36c7dfdd2cb3ca9d04282f3b456f3a4c7

     The spec and ROADMAP values equal the ones in planning-brief.txt, Message 1. The message is plain ASCII and ends with the Co-Authored-By line only.
   - Texts diff: `git diff 8cfdf2d fcc7310 -- README.md CHANGELOG.md` is byte-identical to texts.diff. It holds exactly:
     - Point 1, README line 221: "rulings H 3 and I".
     - Point 2, README line 215: "when `Data` is the worksheet next after `First`."
     - Point 3, README lines 250-252: "as Excel's own saved removal did in the cells read (`records/excel-check-m10-2026-12-11.md`)".
     - Point 4, CHANGELOG lines 36-37: "96 more than the 0.1.2 manifest's 456264 (`records/logs/m9p3-p1/gate.log`)". 456360 - 456264 = 96, and m9p3-p1/gate.log line 4391 has 456264.
     - Point 6, the CHANGELOG heading.

     Nothing else changed. Only the touched lines were rewrapped, which leaves two short lines: README "A sheet range with the" and CHANGELOG "(`records/logs/m9p3-p1/gate.log`). The".
   - Heading date: "## 0.2.0 (2026-12-12)". The committer date of fcc7310 is 2026-12-11 16:26:28 -0800, which is 2026-12-12 00:26:28 UTC. It matches.
   - No source, manifest or lock change: `git diff --name-only 8cfdf2d fcc7310` lists only the four doc files and f19d76c's five record files. Nothing under crates, Cargo.toml or Cargo.lock.
   - Dashes: no U+2014 in the four files at fcc7310. No " - ", " -- " or U+2013 in the added lines.
   - Drivers: close-dry1.sh (sha256 9329d5c9...) and close.sh (sha256 b61fd8a3..., the hash planning named) differ only at lines 424-425. The note: besides adding `--exclude-dir=arch` to the NUL-warning grep, the echoed SHOW string also gains "(the extracted archive holds the repository's records, which quote it)". That is display text, not a functional change, but strictly it is a bit more than "--exclude-dir=arch is the whole diff" (ruling O 1).

2. YES. Every item ruling N 8 requires is in pre.log and is as expected:
   - Range: lines 877-912. 28 commits, listed exactly from 4b0a364 to fcc7310, with a control. The range is a straight line and its first parent is e4b213b.
   - Manifest 0.2.0: lines 997-999 (`version = "0.2.0"`). The lock reads 0.2.0 too, with controls (lines 1000-1005).
   - Heading: lines 983-994. "## 0.2.0 (2026-12-12)" equals the TZ=UTC committer date 2026-12-12. Five controls refuse "unreleased", P4's 2026-12-11, another version and an empty heading, and pass a right one. The cmp shows the 0.1.2 entry and everything below it unchanged from e4b213b.
   - No source, manifest or lock change since 8cfdf2d: lines 965-981.
   - P4's text checks: lines 1006-1079, including ruling N's sentences and the "no longer holds" list. Cited records: lines 1080-1131, 45 records listed, the missing list 0 bytes, with a control.
   - Gate with ruling E 3: free space checked at lines 1664-1669 (230986313728 bytes, 215 GiB, against a 40 GiB stop). The gate at lines 1670-1684 prints PASS for all nine steps (host, i686, fmt, clippy, doc, native, licences, hygiene, privacy). The target size is printed (3446571008) and the target removed at lines 1873-1877.
   - Packaging and publish dry run: lines 1685-1817. 87 names, "Packaged 87 files", exactly three warnings, exit 0.
   - No token: lines 865-869. ANTHROPIC_API_KEY unset, both cargo token variables absent.
   - Range privacy scan: "privacy: 28 commit(s), 3375 blob(s) scanned, 0 finding(s)", PASS.
   - Whole-history scan: "1077 commit(s), 5103 blob(s) scanned, 0 finding(s)", printed beside 966/4731/0. That earlier figure is confirmed at records/logs/m9p3-close/post.log, the "privacy: 966 commit(s)..." line at about 545-546.
   - Visibility: lines 1818-1826, PUBLIC.
   - Remote and tags: main is e4b213b; the remote tags are v0.1.0, v0.1.1 and v0.1.2 only.
   - No tag: lines 1843-1847. `git tag -l v0.2.0` prints nothing.
   - Summary: FINDING lines 0, not as expected 0, "pre log checks all as expected: yes", script exit status 0.

3. PARTLY. Points 1, 2 and 4 of the draft report check out. Point 3 has figures no primary I was given contains.
   - Hashes, recomputed with sha256sum: close.sh is b61fd8a3735a710c23935762b2feca10e84fccf0864e73585f07953e35e2c388 and pre.log is 37eb6a6b9245646dd994bd92ba920935f6d4a404831e14b6a13903db4222e38a. Both match the draft.
   - Counts: `wc -l` gives 1878 lines. 268 lines end in ": as-expected", all of them from line 864 on, none inside the script listing. No check reads "no". The draft's "268 as expected, 0 not, 0 FINDING" is right.
   - Timings and sizes: exit 0, start 2026-12-12T00:47:40Z, end 01:04:00Z, target 3446571008 and free 215 GiB are all in pre.log.
   - Point 2 figures: 28 commits, 3375 blobs, 1077/5103/0, 966/4731 at v0.1.2, 87 packaged, PUBLIC, remote main e4b213b, tags v0.1.0 to v0.1.2, and no local v0.2.0 are all in pre.log.
   - Point 4: HEAD is fcc7310 and `git status` is clean.
   - Point 3: the dry1 driver hash 9329d5c9... matches close-dry1.sh, and the cause and fix match ruling O 1 in planning-brief.txt and the driver diff. But the dry1 log hash "388f04e4...", "267 as expected, 1 not" and "one more than 267" are in none of the primaries I was given: no dry1 log was supplied, and the brief gives no count. They need the dry1 log as their primary, or should be marked as read from it.
