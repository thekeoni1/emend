#!/usr/bin/env bash
# Milestone 14 part 3 P5 (specs/0076-calc-financial-database-and-limits.md,
# rulings S to W): the driver. It checks the chain from the pushed main and
# that outside comments and tests the crates are P4's but for the fix of PV, FV
# and PMT; then, in lanes side by side, (1) the gate's steps 1 to 8, (2) its step 9, (3) the
# tests on both targets, the core's budget and the search for the platform's
# routines, (4) and (5) each rule changed in a copy, with the test that fails,
# (6) the reference run: the cases of 0076.txt through the pinned LibreOffice
# image, and against a second reference of exact values, (7) the five older
# case files at e7eda0b and now, (8) the size of the part on i686, and (9), in
# the logged run alone (ruling T 5), the whole-workbook recalculation over the
# 39. Mode try is the trial: the same with lane 9 over 39 fictional workbooks.
#
# Usage: RUN_DIR=<dir> bash m14p3-p5-run.sh <try|dry|run> <HEAD, the code commit or a doc commit after it>
#
# The corpus (specs/0073 ruling A 1): no tool gets a path under it. It is
# held against its manifest, copied under RUN_DIR, the copies are read and
# deleted, and it is held against its manifest again; a difference is a
# FINDING and stops the lane. The log holds counts and hashes alone.
#
# Log form (specs/0050 ruling H): "$ <command>" is followed by its output;
# the script's own lines begin "# ". A check ends ": as-expected" or ": no".
set -uo pipefail; umask 077
export LC_ALL=C PYTHONDONTWRITEBYTECODE=1 CARGO_NET_OFFLINE=true CARGO_TERM_COLOR=never RUSTUP_AUTO_INSTALL=0
MODE=${1:-} AT=${2:-} RUN=${RUN_DIR:-}
if [ "$#" -ne 2 ] || [ -z "$RUN" ] || { [ "$MODE" != dry ] && [ "$MODE" != run ] && [ "$MODE" != try ]; }; then echo "usage: RUN_DIR=<dir> bash m14p3-p5-run.sh <try|dry|run> <code commit>" >&2; exit 2; fi
readonly REPO=$HOME/emend BUILD=$HOME/.cache/emend-build 
if [ "${1:-}" = try ]; then TESTING=$HOME/.cache/emend-build/m14p3-p5/fictional; else TESTING=$HOME/emend-testing; fi; readonly TESTING
readonly PHASE=$BUILD/m14p3-p5
case "$RUN" in "$PHASE"/*) ;; *) echo "RUN_DIR is not under the phase directory" >&2; exit 2 ;; esac
[ ! -e "$RUN" ] || { echo "RUN_DIR exists; each run takes a new directory" >&2; exit 2; }
SELF=$(readlink -f "$0"); mkdir -p "$RUN/work" "$RUN/ctl" || exit 2
RUN=$(readlink -f "$RUN"); readonly RUN W=$RUN/work
# Ruling N 2: every lane's temporary files are on the run's own disk.
export TMPDIR=$RUN/temporary; mkdir "$TMPDIR" || exit 2
cd "$REPO" || exit 2

readonly PUSHED=e7eda0b0895c56a94a379ec717e9cd3b3e0546e0
readonly SPEC=specs/0076-calc-financial-database-and-limits.md C=crates/emend-calc/src
# The commits after it, in order: hash, and its files.
readonly CHAIN="3440d0c:ROADMAP.md,specs/0075-calc-math-and-statistics.md 4d7661c:ROADMAP.md,specs/0076-calc-financial-database-and-limits.md 022015d:specs/0076-calc-financial-database-and-limits.md d6db3fe:crates/emend-calc/src/eval.rs,crates/emend-calc/src/eval/financial.rs,crates/emend-calc/src/eval/financial/tests.rs,crates/emend-calc/src/eval/math.rs,crates/emend-calc/src/eval/math/tests.rs,crates/emend-calc/src/eval/precise.rs,crates/emend-calc/src/eval/precise/held.txt,crates/emend-calc/src/eval/precise/powers.txt,crates/emend-calc/src/eval/precise/tests.rs,crates/emend-calc/src/eval/tests.rs,crates/emend-calc/src/recalc/tests.rs 394591c:specs/0076-calc-financial-database-and-limits.md 8af3f80:crates/emend-calc/src/eval/financial.rs,crates/emend-calc/src/eval/financial/tests.rs,crates/emend-calc/src/eval/precise.rs 3063cf0:specs/0076-calc-financial-database-and-limits.md 0fdb799:specs/0076-calc-financial-database-and-limits.md 0cff57b:crates/emend-calc/src/eval/financial.rs,crates/emend-calc/src/eval/financial/tests.rs,crates/emend-calc/src/eval/precise/reciprocals.txt,crates/emend-calc/src/eval/precise/tests.rs cee5c24:specs/0076-calc-financial-database-and-limits.md d93e9da:crates/emend-calc/src/eval/financial.rs,crates/emend-calc/src/eval/financial/tests.rs,crates/emend-calc/src/eval/precise.rs,crates/emend-calc/src/eval/precise/tests.rs 2deb74b:specs/0076-calc-financial-database-and-limits.md 30c8cc2:crates/emend-calc/src/eval/precise.rs,crates/emend-calc/src/eval/precise/tests.rs 0aa92dd:specs/0076-calc-financial-database-and-limits.md f2dc6c8:crates/emend-calc/src/eval/precise/tests.rs ad59067:specs/0076-calc-financial-database-and-limits.md ffe764a:crates/emend-calc/src/eval/precise.rs,crates/emend-calc/src/eval/precise/tests.rs 633c617:records/logs/m14p3-p1/README.md,records/logs/m14p3-p1/bounds.txt,records/logs/m14p3-p1/callers.md,records/logs/m14p3-p1/design-note.md,records/logs/m14p3-p1/dry-1-trees.txt,records/logs/m14p3-p1/dry-1.log,records/logs/m14p3-p1/finding-discount.md,records/logs/m14p3-p1/finding-middles.md,records/logs/m14p3-p1/finding-rate.md,records/logs/m14p3-p1/finding-size.md,records/logs/m14p3-p1/finding-tie.md,records/logs/m14p3-p1/finding-zero.md,records/logs/m14p3-p1/independent-check-1.md,records/logs/m14p3-p1/independent-check-2.md,records/logs/m14p3-p1/independent-check-3.md,records/logs/m14p3-p1/independent-check-4.md,records/logs/m14p3-p1/mean-middles.txt,records/logs/m14p3-p1/run-1.log,records/logs/m14p3-p1/run-1.sh,records/logs/m14p3-p1/run-2.log,records/logs/m14p3-p1/run-2.sh,records/logs/m14p3-p1/run-3.log,records/logs/m14p3-p1/run-3.sh,records/logs/m14p3-p1/run-4.log,records/logs/m14p3-p1/run-4.sh,records/logs/m14p3-p1/run-5.log,records/logs/m14p3-p1/run-5.sh,records/logs/m14p3-p1/scripts/acc.py,records/logs/m14p3-p1/scripts/bound.py,records/logs/m14p3-p1/scripts/edge-calls.py,records/logs/m14p3-p1/scripts/edges.py,records/logs/m14p3-p1/scripts/fin.py,records/logs/m14p3-p1/scripts/held-count.py,records/logs/m14p3-p1/scripts/held-list.py,records/logs/m14p3-p1/scripts/held.rs,records/logs/m14p3-p1/scripts/make-powers.py,records/logs/m14p3-p1/scripts/make-reciprocals.py,records/logs/m14p3-p1/scripts/mean-middles.rs,records/logs/m14p3-p1/scripts/moves.py,records/logs/m14p3-p1/scripts/near.py,records/logs/m14p3-p1/scripts/old-bounds.py,records/logs/m14p3-p1/scripts/probe.rs,records/logs/m14p3-p1/scripts/raw-tail.rs,records/logs/m14p3-p1/scripts/reciprocal.py,records/logs/m14p3-p1/scripts/rows-56.txt,records/logs/m14p3-p1/scripts/rows-58.txt,records/logs/m14p3-p1/scripts/rows-62.txt,records/logs/m14p3-p1/scripts/rows.txt,records/logs/m14p3-p1/scripts/settles.py,records/logs/m14p3-p1/scripts/squares.py,records/logs/m14p3-p1/scripts/sweep.py,records/logs/m14p3-p1/stop-report.md,records/logs/m14p3-p1/times.txt 436b58f:CHANGELOG.md,ROADMAP.md,docs/calculation.md,specs/0076-calc-financial-database-and-limits.md 473ecde:crates/emend-calc/src/eval/precise.rs e4e5f58:specs/0076-calc-financial-database-and-limits.md 3addf69:crates/emend-calc/src/eval.rs,crates/emend-calc/src/eval/dates.rs,crates/emend-calc/src/eval/finance_more.rs,crates/emend-calc/src/eval/finance_more/tests.rs,crates/emend-calc/src/eval/financial.rs,crates/emend-calc/src/eval/functions.rs,crates/emend-calc/src/eval/functions/tests.rs,crates/emend-calc/src/eval/numeric.rs,crates/emend-calc/src/eval/precise.rs,crates/emend-calc/src/eval/precise/loans.txt,crates/emend-calc/src/eval/precise/tests.rs,crates/emend-calc/src/recalc/tests.rs 21a3508:specs/0076-calc-financial-database-and-limits.md 808dae6:crates/emend-calc/src/eval/precise.rs 62f504f:specs/0076-calc-financial-database-and-limits.md 9e78794:crates/emend-calc/src/eval/finance_more.rs,crates/emend-calc/src/eval/finance_more/tests.rs,crates/emend-calc/src/eval/precise.rs 81b9230:records/logs/m14p3-p2/README.md,records/logs/m14p3-p2/design-note.md,records/logs/m14p3-p2/dry-1.log,records/logs/m14p3-p2/dry-1.sh,records/logs/m14p3-p2/finding-mirr.md,records/logs/m14p3-p2/independent-check-1.md,records/logs/m14p3-p2/independent-check-2.md,records/logs/m14p3-p2/rows-trial.log,records/logs/m14p3-p2/run-1.log,records/logs/m14p3-p2/run-1.sh,records/logs/m14p3-p2/run-2.log,records/logs/m14p3-p2/run-2.sh,records/logs/m14p3-p2/scripts/bound.py,records/logs/m14p3-p2/scripts/eleven-1.py,records/logs/m14p3-p2/scripts/eleven.py,records/logs/m14p3-p2/scripts/held.rs,records/logs/m14p3-p2/scripts/make-loans.py,records/logs/m14p3-p2/scripts/make-rows.py,records/logs/m14p3-p2/scripts/moves.py,records/logs/m14p3-p2/scripts/rows-142.txt,records/logs/m14p3-p2/scripts/rows-148.txt,records/logs/m14p3-p2/scripts/rows.txt,records/logs/m14p3-p2/scripts/turned.py,records/logs/m14p3-p2/stop-report.md 78d3e42:ROADMAP.md,specs/0076-calc-financial-database-and-limits.md ee419ae:specs/0076-calc-financial-database-and-limits.md 0e35dc6:crates/emend-calc/src/eval/finance_more.rs,crates/emend-calc/src/eval/finance_more/tests.rs 13927a2:crates/emend-calc/src/eval.rs,crates/emend-calc/src/eval/aggregate.rs,crates/emend-calc/src/eval/aggregate/tests.rs,crates/emend-calc/src/eval/lookup/tests.rs,crates/emend-calc/src/eval/tests.rs,crates/emend-calc/src/recalc.rs,crates/emend-calc/src/recalc/book.rs,crates/emend-calc/src/recalc/tests.rs,tools/calc-survey/src/compare.rs,tools/calc-survey/src/compare/tests.rs,tools/calc-survey/src/compare/whole.rs,tools/calc-survey/src/compare/whole/tests.rs 850bf37:crates/emend-calc/src/eval/finance_more.rs,crates/emend-calc/src/eval/finance_more/tests.rs 113c8c7:crates/emend-calc/src/eval.rs,crates/emend-calc/src/eval/aggregate.rs,crates/emend-calc/src/eval/database.rs,crates/emend-calc/src/eval/database/tests.rs,crates/emend-calc/src/eval/functions.rs,crates/emend-calc/src/eval/functions/tests.rs,crates/emend-calc/src/eval/information.rs,crates/emend-calc/src/eval/information/tests.rs,crates/emend-calc/src/eval/text.rs,crates/emend-calc/src/eval/text/tests.rs,crates/emend-calc/src/graph.rs,crates/emend-calc/src/graph/tests.rs,crates/emend-calc/src/recalc/tests.rs 49fd160:specs/0076-calc-financial-database-and-limits.md 9dacff2:records/logs/m14p3-p3/README.md,records/logs/m14p3-p3/design-note.md,records/logs/m14p3-p3/dry.log,records/logs/m14p3-p3/dry.sh,records/logs/m14p3-p3/first-score.txt,records/logs/m14p3-p3/independent-check.md,records/logs/m14p3-p3/run.log,records/logs/m14p3-p3/run.sh,records/logs/m14p3-p3/scripts/count.py,records/logs/m14p3-p3/scripts/eleven.py,records/logs/m14p3-p3/scripts/held.rs,records/logs/m14p3-p3/scripts/make-rows.py,records/logs/m14p3-p3/scripts/mirr-below.py,records/logs/m14p3-p3/scripts/moves.py,records/logs/m14p3-p3/scripts/rows.txt,records/logs/m14p3-p3/scripts/thirteen-0.py,records/logs/m14p3-p3/scripts/thirteen.py,records/logs/m14p3-p3/stop-report.md d1bd53e:ROADMAP.md,specs/0076-calc-financial-database-and-limits.md 5501819:specs/0076-calc-financial-database-and-limits.md 79be336:crates/emend-calc/src/eval.rs,crates/emend-calc/src/eval/database.rs,crates/emend-calc/src/eval/database/tests.rs,crates/emend-calc/src/eval/finance_more.rs,crates/emend-calc/src/eval/finance_more/tests.rs,crates/emend-calc/src/eval/information/tests.rs,tools/calc-survey/src/compare/whole/tests.rs 0828201:crates/emend-calc/src/eval/dates.rs,crates/emend-calc/src/eval/dates/tests.rs ebf9bbb:crates/emend-calc/src/eval.rs,crates/emend-calc/src/eval/dates/tests.rs,crates/emend-calc/src/eval/lookup.rs,crates/emend-calc/src/eval/lookup/tests.rs,crates/emend-calc/src/eval/r1c1.rs,crates/emend-calc/src/eval/r1c1/tests.rs,crates/emend-calc/src/eval/tests.rs,crates/emend-calc/src/recalc/tests.rs e9e92f1:crates/emend-calc/src/eval/financial.rs,crates/emend-calc/src/eval/financial/tests.rs 9a83d31:crates/emend-calc/src/eval.rs,crates/emend-calc/src/eval/tests.rs,crates/emend-calc/src/recalc/tests.rs 9a24712:crates/emend-calc/src/eval.rs,crates/emend-calc/src/eval/financial.rs,crates/emend-calc/src/eval/financial/tests.rs,crates/emend-calc/src/eval/lookup/tests.rs,crates/emend-calc/src/eval/r1c1.rs,crates/emend-calc/src/eval/r1c1/tests.rs 6ed2c36:crates/emend-calc/src/eval.rs,crates/emend-calc/src/eval/lookup/tests.rs,crates/emend-calc/src/eval/r1c1.rs,crates/emend-calc/src/eval/r1c1/tests.rs 8fad48b:specs/0076-calc-financial-database-and-limits.md 2f15325:crates/emend-calc/src/eval/financial.rs,crates/emend-calc/src/eval/financial/tests.rs,crates/emend-calc/src/eval/r1c1.rs 97e011c:records/logs/m14p3-p4/README.md,records/logs/m14p3-p4/design-note.md,records/logs/m14p3-p4/dry.log,records/logs/m14p3-p4/dry.sh,records/logs/m14p3-p4/first-score.txt,records/logs/m14p3-p4/independent-check.md,records/logs/m14p3-p4/rate-rules.txt,records/logs/m14p3-p4/run.log,records/logs/m14p3-p4/run.sh,records/logs/m14p3-p4/score-r.txt,records/logs/m14p3-p4/scripts/edge-calls.py,records/logs/m14p3-p4/scripts/edges.py,records/logs/m14p3-p4/scripts/eleven.py,records/logs/m14p3-p4/scripts/fin.py,records/logs/m14p3-p4/scripts/held-list.py,records/logs/m14p3-p4/scripts/held-own.rs,records/logs/m14p3-p4/scripts/held.rs,records/logs/m14p3-p4/scripts/limits-0.py,records/logs/m14p3-p4/scripts/limits.py,records/logs/m14p3-p4/scripts/make-rows.py,records/logs/m14p3-p4/scripts/mirr-below.py,records/logs/m14p3-p4/scripts/moves.py,records/logs/m14p3-p4/scripts/rates.py,records/logs/m14p3-p4/scripts/rows.txt,records/logs/m14p3-p4/scripts/score-r.py,records/logs/m14p3-p4/scripts/sweep.py,records/logs/m14p3-p4/scripts/thirteen.py,records/logs/m14p3-p4/scripts/wide.py,records/logs/m14p3-p4/stop-report.md,records/logs/m14p3-p4/where.txt 45d45a1:ROADMAP.md,specs/0076-calc-financial-database-and-limits.md 57c4238:specs/0076-calc-financial-database-and-limits.md 1d80e66:crates/emend-calc/src/eval/financial.rs,crates/emend-calc/src/eval/financial/tests.rs,crates/emend-calc/src/eval/lookup/tests.rs,crates/emend-calc/src/eval/r1c1.rs,crates/emend-calc/src/eval/r1c1/tests.rs a48244d:tools/calc-survey/cases/0076.txt,tools/calc-survey/src/cases/tests.rs c7f0aab:specs/0076-calc-financial-database-and-limits.md d369ae4:specs/0076-calc-financial-database-and-limits.md 8a30f48:specs/0076-calc-financial-database-and-limits.md da919d9:crates/emend-calc/src/eval/financial.rs,crates/emend-calc/src/eval/financial/tests.rs 502f680:crates/emend-calc/src/eval/financial.rs,crates/emend-calc/src/eval/financial/tests.rs e744c9d:tools/calc-survey/cases/0076.txt,tools/calc-survey/src/cases/tests.rs"
# P5's last commit of the crates, at which size and corpus are measured, and P4's last code (rulings T 4 and V 8).
readonly CODE_AT=502f680 LAST=2f15325
# The documents, as planning sent them.
readonly SHAS="3440d0c:ROADMAP.md:1f7a9e93fbdadc59667a25914edad3708f48d379508f316d0d193f056dca1c7d 3440d0c:specs/0075-calc-math-and-statistics.md:db4ce27e69af8bcba8a654b7a277fa6a39acde719ade9e9070a7e833e48f0b67 4d7661c:ROADMAP.md:d4e1092aa6e834a7bfea39f1d60fe337bd93986df99be956d8abe25027e39741 4d7661c:specs/0076-calc-financial-database-and-limits.md:cc38517064abc92cc15742f83ac6bdd61484060ca7dc2f973334c51c4762b038 022015d:specs/0076-calc-financial-database-and-limits.md:f86abc35db00b29577d16e9a69345481a8eee258fd213645d77da99e62bd182a 394591c:specs/0076-calc-financial-database-and-limits.md:ea10cfd9e35e907452c976e795d0da905c1f8498c0c52ace335b401c392ba7bf 3063cf0:specs/0076-calc-financial-database-and-limits.md:5208101465fc6db5c71c8299a0c29f901c927546319fa5c0bd92fb1bf175d70e 0fdb799:specs/0076-calc-financial-database-and-limits.md:410b22369e84f5b7204b3a8f2bfb38d8b4746a28d7d6bb44038933de7112aa1b cee5c24:specs/0076-calc-financial-database-and-limits.md:a5d2335e69efc13939a880be14b6f57ada2ac740c0b064a4f151383559b93b60 2deb74b:specs/0076-calc-financial-database-and-limits.md:4d40ee1fdda2b205911109faa96b762deeb8b8c01c6c09d31cc2fae91157787b 0aa92dd:specs/0076-calc-financial-database-and-limits.md:3f1618591391a89b4606cc5d9b383677f8c3b2f2dd6f7b0ce9e7b0e4b473c091 ad59067:specs/0076-calc-financial-database-and-limits.md:3e83f7a9fdbd5b0906653d9e0423f5524422c6df7a18cea2a8bb5dd3a33367f6 436b58f:CHANGELOG.md:5b360025d068926f9f95b7b5f37bb519c771bdc037384557be6f59825fcbf9cb 436b58f:ROADMAP.md:eeb5e42a7bc40a906961f13f188ad552a440a0c9501bc69fd13c28fe648321e1 436b58f:docs/calculation.md:4e5bacb0499c5a3ee22e65fe833892992e92d86006100b75d6035f7a4c6e0945 436b58f:specs/0076-calc-financial-database-and-limits.md:b6c7521b28d226be7e8397520b25f3b97fdfb09d162737e889b867d6bb9a9676 e4e5f58:specs/0076-calc-financial-database-and-limits.md:3cdd309ba45ba667040f415331eed117f5859773ec14b479434ac8f4a1fd8527 21a3508:specs/0076-calc-financial-database-and-limits.md:10899eaae2017a096a7825066882f19866f2399de9e80d5672e26962b5faad43 62f504f:specs/0076-calc-financial-database-and-limits.md:bb1ca96eadd6a1fa077cccc463e369e89e49132fbc553daecc96f7219e2321d4 78d3e42:ROADMAP.md:a56c6eda6f340b9983692b6708cb289b9718faa20866e7694384907e3a05f9c0 78d3e42:specs/0076-calc-financial-database-and-limits.md:01df80a5e619ee7c14462da251e5f1bbce4045d46145cea18ea6a8f10103361e ee419ae:specs/0076-calc-financial-database-and-limits.md:670255f6d58398e9fed967ab65b798d546531c9960474d76f87634e93af46efb 49fd160:specs/0076-calc-financial-database-and-limits.md:39f04a8cef01ade348468b7e5a78b2600f6fe3f7a80cee0b5d63f94eb738b082 d1bd53e:ROADMAP.md:23f022d26fd9d6472ce6a25c986b5b6b11e8d7adc21f6d2ad137f95bbf8582cb d1bd53e:specs/0076-calc-financial-database-and-limits.md:356a83235774aafa1a6d1d961f6ee518bc96985cf1a7d8a50368cf16dff42815 5501819:specs/0076-calc-financial-database-and-limits.md:726a4e12f3c9c08d2621bce0851c99b2b49e958fcf4b4e4e0cd72c5764dcaf67 8fad48b:specs/0076-calc-financial-database-and-limits.md:f69a514587a08c8bfebfbddb3bf1781039577ca38151db7f6b85a9a1a983307d 45d45a1:ROADMAP.md:c2f7c39d7d284915a0f7a51cace79d7c561b7e4e4fd47df25126ff9d9c0319aa 45d45a1:specs/0076-calc-financial-database-and-limits.md:7dd32891f8675b4e0303500672a65364b041c4348cef0a1ba755dab62a3a41f8 57c4238:specs/0076-calc-financial-database-and-limits.md:ed02b75052f695a48afcde4e363d08de64cddc7f4af59251e9427611174338d3 c7f0aab:specs/0076-calc-financial-database-and-limits.md:849d685b82761fe97f16dfbe034f33d57a9d0813480fdd03191b92674186921c d369ae4:specs/0076-calc-financial-database-and-limits.md:e9658b625d9d2a2dba861c517799b539e4fd565ba410fc14d655919f02cfc9b0 8a30f48:specs/0076-calc-financial-database-and-limits.md:86fc94313bd22234183b68d575db53f6905bcb20e164f6fef2c37e9a1849582f"
readonly COAUTH="Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>"
readonly I686=i686-unknown-linux-musl
# emend-calc's 608 and calc-survey's 153 (records/logs/m14p3-p4/run.log), 7 and 1 new.
readonly TESTS="emend-calc:615:--lib calc-survey:154: ref-survey:31:"
readonly NEW_TESTS="eval::financial::tests::between_minus_0_6_and_minus_a_half_the_change_of_sign_is_asked eval::financial::tests::a_rate_whose_payment_and_future_value_cancel_is_given_by_the_joined_terms eval::r1c1::tests::a_sheets_name_may_hold_a_quote_and_an_exclamation_mark eval::lookup::tests::indirect_to_a_file_name_is_refused_when_the_sheets_are_not_known eval::financial::tests::a_small_growth_keeps_its_digits_in_pv_fv_pmt_ipmt_and_ppmt eval::financial::tests::rate_far_from_its_present_value_keeps_its_stated_limit eval::financial::tests::npv_loses_a_discount_below_the_normal_doubles eval::financial::tests::the_financial_functions_give_one_checksum"
# The older readers of the pairs and flows; their files do not change.
readonly OLD_READERS="eval::financial::tests::the_financial_functions_give_one_checksum eval::financial::tests::irr_is_refused_where_a_step_reaches_a_rate_of_minus_1 eval::numeric::tests::slope_reads_pairs eval::numeric::tests::slope_takes_both_arguments_as_arrays eval::numeric::tests::intercept_and_correl_read_pairs_as_slope_does eval::numeric::tests::intercept_and_correl_take_both_arguments_as_arrays eval::numeric::tests::covariances_errors eval::numeric::tests::p2_the_pairs_of_the_pages eval::numeric::tests::forecast_reads_x_first_and_its_limits eval::numeric::tests::p2_the_pairs_take_their_arguments_as_arrays eval::financial::tests::irr_settles_at_the_root_npv_takes_to_0 eval::financial::tests::irr_and_rate_have_no_numbers_at_a_rate_of_minus_1 eval::financial::tests::irr_errors_and_refusals"
# records/size-m13p2-2026-12-26-531c777.md.
readonly BUDGET=420120
# records/logs/m14p2-p2/run-5.log line 6609 gives its sha256.
BASE=$BUILD/m14p2-p2/logged5/whole.txt
BASE_SHA=71dc9f1d3ea0744c638ba2fcae762ce6f46c0fab692cf2ec112e59caccfcc728
# The output of P4's logged run at 2f15325, records/logs/m14p3-p4/run.log.
WHOLE_SHA=370b21e68ba2040b7d3b058f1b6da3986382fd0374dd562f519b76ed7218d06f
# The trial's, by the same two tools over the fictional workbooks.
if [ "$MODE" = try ]; then BASE=$TESTING/base.txt; BASE_SHA=$(sha256sum "$BASE" | cut -d' ' -f1); WHOLE_SHA=$(sha256sum "$TESTING/whole.txt" | cut -d' ' -f1); fi
readonly BASE BASE_SHA WHOLE_SHA
# records/logs/m14p3-p1/run-5.log: the pushed
# main's; and the trial's. Recalculate not linked, linked; the bytes a directory alone
# can move (specs/0073 ruling D 3).
# The fix of PV, FV and PMT moved P4's 410712 and 542876: the trial at e744c9d gave 410412 and 543056.
readonly SIZES="start:385384:517608 whole:410412:543056" SIZE_LIMIT=48
readonly CONSUMERS=records/logs/m13p2-p2/consumers.sh
# The older case files: lines and refused.
# 0070's with pv-2 moved by the fix (ruling V 3). P4's results at 2f15325, records/logs/m14p3-p4/run.log, the sha256 of each.
readonly P4_RESULTS="0068:093724a550377b3a1d9ba7f9673949effc843662fcb887bab8235cbab5ee1e65 0069:995babd78e00e94c99d1ee434b36db18f8926d181249ef08e94b475bcbfb968e 0070:c55173f84eef446675124c99d93888102b2acb9c3aafdf571e917fdb4d787b00 0074:0e2ca7f35e56d4fd944e1ccb992a016ef03eefe747c8f5c9a003b7ebacb99d7e 0075:ea73710ee4aff0160455476959a754c3bdecad5c83cb45bb37b5d05215edc989"
readonly OLDER="0068:432:0 0069:301:6 0070:145:9 0074:373:11 0075:790:2"
# This phase's scripts, each with its sha256.
readonly TOOLS="gen-cases.py:e267ffb2877172c4a8dc6a284595910fd69fcc17048258e0ceec4984da98c180 retag2.txt:08bc4ec5145d90ddee3e7b5ad688c5ef4ced4bc80f9f74ccdca524baa21176b2 blocks.txt:bd46224de3ceef7861093571622caefeb396d2927a963dd1f7b5afa2db2a4086 blocks-changed.txt:b91aaeec0d9abc6c25051c20eb82fd875e95962f104f341a2c90927ecd61cecf exact.py:e18ad54de6b808f859f9d18a0f1abb77e5cf5a09dc53c60f3383e76b78ac6d72 by-hand.txt:a6928a928067250c7c3015ee17854435238b1b07fa6bf00d7b146d234a9f45fe exact-causes.txt:ba44d32ca46eeb0540372b5e6093f463172f0e2c7371c6d312e96dc57647d6ec expected-differences.txt:baf3f554c65364dce4a06e338f6eac38189f9715910087bce0b55ec1bb2dc3ba page-sentences.txt:45fad5263d9b0696b8be85cf9e75bc11b7d2e0217d0435d8250a4144588bab4e moves.py:16847d3b8f100784322e138e5dff6f73de7eae782df5326d0858208c5eef2877 rows.tsv:7b0c24cbcf5667dad3134c3e1d14416ba201d2a48cdcacb040e489b7ff0a5d7f"
LANES="gate privacy tests changes1 changes2 reference older size"; [ "$MODE" = dry ] || LANES="$LANES corpus"; readonly LANES
readonly CASES=tools/calc-survey/cases/0076.txt WANT_DATE=2027-03-09T14:25:36.000 PLANT_ID=pv-4 BIT_IDS="pv-4 fixed-1 isref-1 hour-1"
# The probe's counts: agree, differ, refused, and the last two untagged.
readonly TOTALS="404 209 37 0 0"
# The image of records/logs/m14p2-p3/run.sh.
readonly LO_IMAGE_ID=3f9baefc6e233a6298c12f7cfa091fb28f47c61e7f6edffd961229a5a5ca62f1 LO_TIMEOUT_S=600
readonly LO_ALLOWED='Warning: failed to launch javaldx - java may not function correctly'
CARGO_BUILD_JOBS=2; export CARGO_BUILD_JOBS

note() { echo "# $*"; }
check() { local d=$1; shift; if "$@"; then note "$d: as-expected"; else note "$d: no"; fi; }
control() { local d=$1; shift; check "control: $d" "$@"; }
not() { ! "$@"; }
same() { [ "$1" = "$2" ]; }
finding() { note "FINDING: $1"; }
run() { local f=$1; shift; echo "\$ ${SHOW:-$*}"; "$@" >"$f" 2>&1; RC=$?; cat "$f"; SHOW=""; }
SHOW=""
sha() { sha256sum "$1" | cut -d' ' -f1; }
names_of() { git show --name-only --format= "$1" | sort | paste -sd,; }
message_ok() { # ASCII, one trailer, the Co-Authored-By line, last
  [ -z "$(printf %s "$1" | tr -d '\n -~')" ] || return 1
  [ "$(printf '%s\n' "$1" | grep -c -E '^[A-Za-z-]+: ')" = 1 ] || return 1
  [ "$(printf '%s\n' "$1" | sed '/^$/d' | tail -n 1)" = "$COAUTH" ]
}
plain_ascii() { [ -z "$(tr -d '\n\t -~' <"$1")" ]; }
passed() { awk '/^test result: ok\./ { s += $4 } END { print s + 0 }' "$1"; }
clean_tests() { not grep -q -E '^test result: FAILED|^error' "$1"; }
within() { local d=$(( $1 - $2 )); [ "${d#-}" -le "$3" ]; }
total_of() { awk '$1 == "Total" { print $2 }' "$1"; }
intact() { # <testing directory>: its corpus against its manifest, by sha256
  [ "$(find "$1/corpus" -maxdepth 1 -type f | wc -l)" = 39 ] || return 1
  [ "$(awk 'NR > 1' "$1/manifest.tsv" | wc -l)" = 39 ] || return 1
  awk -F'\t' -v c="$1/corpus/" 'NR > 1 { print $2 "  " c $1 "." $4 }' "$1/manifest.tsv" | sha256sum -c --quiet >/dev/null 2>&1
}

commits() {
  note "## the commits"
  local c files prev=$PUSHED n=0 e f p
  CODE=$(git rev-parse --verify "$AT^{commit}") || { check "the argument is a commit" false; return 1; }
  run "$W/log" git log --format='%H %s' "$PUSHED..$CODE"
  run "$W/status" git status --porcelain
  check "the work tree is clean" same "$(wc -c <"$W/status")" 0
  check "the argument is HEAD" same "$(git rev-parse HEAD)" "$CODE"
  [ ! -s "$W/status" ] && [ "$(git rev-parse HEAD)" = "$CODE" ] || return 1
  if [ "$MODE" != try ]; then
    SHOW="git ls-remote origin refs/heads/main | cut -f1"
    run "$W/remote" bash -c 'git ls-remote origin refs/heads/main | cut -f1'
    check "origin's main is ${PUSHED:0:7}: nothing is pushed" same "$(cat "$W/remote")" "$PUSHED"
  else note "the mode try reads no remote"; fi
  for e in $CHAIN; do
    c=${e%%:*}; files=${e#*:}; n=$((n + 1))
    check "$c holds exactly its files, $(echo "$files" | tr ',' ' ')" same "$(names_of "$c")" "$files"
    check "$c follows ${prev:0:7}" same "$(git rev-parse "$c^@")" "$(git rev-parse "$prev")"
    check "$c's message is ASCII with one trailer, the Co-Authored-By line" message_ok "$(git log -1 --format=%B "$c")"
    prev=$c
  done
  control "a planted message with a Claude-Session line fails" not message_ok "$(printf 'x\n\n%s\nClaude-Session: y\n' "$COAUTH")"
  check "the last of the $n is the argument" same "$(git rev-parse "$prev")" "$CODE"
  for e in $SHAS; do
    IFS=: read -r c p f <<<"$e"
    check "$p at $c has planning's sha256 ${f:0:8}..." same "$(git show "$c:$p" | sha256sum | cut -d' ' -f1)" "$f"
  done
  for f in $(git diff --name-only "$PUSHED" "$CODE"); do
    git show "$CODE:$f" >"$W/blob"; check "$f is ASCII" plain_ascii "$W/blob"
  done
  printf 'x \342\200\224 y\n' >"$RUN/ctl/dash"; control "a planted U+2014 fails" not plain_ascii "$RUN/ctl/dash"
  note "### outside comments and tests the crates are $LAST's but for the fix of PV, FV and PMT (rulings T 4 and V 2)"
  bare() { # <commit> <file>: without the lines that are comments alone
    git show "$1:$2" | grep -v -E '^ *//'; }
  echo "\$ git diff --stat $LAST $CODE -- crates"; git diff --stat "$LAST" "$CODE" -- crates
  check "five files of crates differ, all of emend-calc's evaluator" same "$(git diff --name-only "$LAST" "$CODE" -- crates | sed "s#^$C/eval/##" | paste -sd' ')" "financial.rs financial/tests.rs lookup/tests.rs r1c1.rs r1c1/tests.rs"
  check "r1c1.rs without its comment lines is $LAST's" cmp -s <(bare "$LAST" "$C/eval/r1c1.rs") <(bare "$CODE" "$C/eval/r1c1.rs")
  echo "\$ diff <financial.rs at $LAST> <at the argument>, both without the lines that are comments alone"; diff <(bare "$LAST" "$C/eval/financial.rs") <(bare "$CODE" "$C/eval/financial.rs") | tee "$W/fix"
  check "they differ in one new function of 7 lines and its blank line, and in three lines changed" same "$(grep -c '^>' "$W/fix"):$(grep -c '^<' "$W/fix"):$(grep '^>' "$W/fix" | grep -c 'growth(rate, -*periods);$')" 11:3:3
  control "one more line of the code changed is seen" same "$(diff <(bare "$LAST" "$C/eval/financial.rs") <(bare "$CODE" "$C/eval/financial.rs" | sed 's/const NEAR: f64 = -0.5;/const NEAR: f64 = -0.6;/') | grep -c '^<')" 4
  echo "\$ git diff $LAST $CODE, the lines taken out of the tests"; git diff "$LAST" "$CODE" -- $(git diff --name-only "$LAST" "$CODE" | grep 'tests[.]rs$') | grep -E '^-[^-]' | tee "$W/gone"
  check "they are the four sums made again" same "$(grep -c -E '^-        [(]"(PV|PMT|IPMT|PPMT)", 0x' "$W/gone"):$(wc -l <"$W/gone")" 4:4
  check "the crates are one tree at $CODE_AT and at the argument" git diff --quiet "$CODE_AT" "$CODE" -- crates
  check "outside crates the case file, its test, records and documents alone differ from $LAST" same "$(git diff --name-only "$LAST" "$CODE" | grep -v -E '^(crates|records|specs)/|^(ROADMAP|CHANGELOG)[.]md$|^docs/' | paste -sd' ')" "$CASES tools/calc-survey/src/cases/tests.rs"
  for f in $TOOLS; do check "scripts/${f%:*} has its sha256 ${f#*:}" same "$(sha "$PHASE/scripts/${f%:*}")" "${f#*:}"; done
  can_panic() { # <source directory>: what can panic by its word, outside the tests and not under cfg(test) on the line before
    find "$1" -name '*.rs' ! -name tests.rs ! -path '*/tests/*' -print0 | sort -z | xargs -0 awk '
      FNR == 1 { before = "" }
      /(assert|assert_eq|assert_ne|panic|unreachable|todo|unimplemented)!|[.]unwrap[(][)]|[.]expect[(]/ && $0 !~ /^ *[/][/]/ && before !~ /^ *#[[]cfg[(]test[)][]]$/ { print FILENAME ": " $0 }
      { before = $0 }'
  }
  note "no code of emend-calc outside the tests can panic by an assertion or its like (ruling K 3)"
  mkdir "$RUN/ctl/panic-now" "$RUN/ctl/panic-old"; git archive "$CODE" "$C" | tar -x -C "$RUN/ctl/panic-now"; git archive 3addf69 "$C" | tar -x -C "$RUN/ctl/panic-old"
  check "the search finds none at the argument" same "$(can_panic "$RUN/ctl/panic-now" | wc -l)" 0
  control "at 3addf69 it finds the two debug_asserts" same "$(can_panic "$RUN/ctl/panic-old" | grep -c debug_assert):$(can_panic "$RUN/ctl/panic-old" | wc -l)" 2:2
  rm -rf "$RUN/ctl/panic-now" "$RUN/ctl/panic-old"
  run "$W/unsafe" git grep -n unsafe "$CODE" -- crates/emend-calc/src
  check "the one mention of unsafe in emend-calc is its forbid line" same "$(cut -d: -f2,4- "$W/unsafe")" "$C/lib.rs:#![forbid(unsafe_code)]"
}

lane_gate() {
  note "## the gate, steps 1 to 8"
  SHOW="CARGO_TARGET_DIR=<run>/t-gate scripts/check.sh --ci"
  run "$W/gate" env CARGO_TARGET_DIR="$RUN/t-gate" scripts/check.sh --ci
  check "steps 1 to 8 exit 0" same "$RC" 0
  check "eight PASS lines, one for each step" same "$(grep -E '^PASS ' "$W/gate" | awk '{ print $2 }' | paste -sd' ')" "host i686 fmt clippy doc native licences hygiene"
  run "$W/tree" cargo tree --locked -p emend-calc --all-features --target all -e normal,build,dev --depth 1 --prefix none
  check "emend-calc depends on emend alone: every feature, every target, build and test dependencies included" same "$(sed 1d "$W/tree" | sed '/^$/d' | cut -d' ' -f1 | paste -sd' ')" emend
}

lane_privacy() {
  note "## the gate, step 9"
  run "$W/privacy" scripts/check.sh --only privacy
  check "step 9 exits 0 with its PASS line" same "$RC:$(grep -c -E '^PASS privacy' "$W/privacy")" 0:1
}

lane_tests() {
  note "## the tests on both targets"
  local tgt e p want extra f t b T=$RUN/t-tests
  for tgt in x86_64-unknown-linux-gnu $I686; do
    for e in $TESTS; do
      IFS=: read -r p want extra <<<"$e"; f=$W/test-$p-$tgt
      SHOW="CARGO_TARGET_DIR=<run>/t-tests cargo test --locked --target $tgt -p $p $extra"
      # shellcheck disable=SC2086
      run "$f" env CARGO_TARGET_DIR="$T" cargo test --locked --target "$tgt" -p "$p" $extra
      check "$p on $tgt: exit 0, $want passed" same "$RC:$(passed "$f")" "0:$want"
      check "$p on $tgt: no failure line" clean_tests "$f"
    done
    for t in $NEW_TESTS $OLD_READERS; do check "$tgt ran $t" grep -q -x -F "test $t ... ok" "$W/test-emend-calc-$tgt"; done
    check "$tgt ran calc-survey's cases::tests::the_file_of_specs_0076_reads_and_covers_the_24_the_moved_the_limits_and_each_tag" grep -q -x -F "test cases::tests::the_file_of_specs_0076_reads_and_covers_the_24_the_moved_the_limits_and_each_tag ... ok" "$W/test-calc-survey-$tgt"
  done
  printf 'test result: ok. 5 passed; 0 failed\ntest result: FAILED. 1 passed; 1 failed\n' >"$RUN/ctl/tests"
  control "a planted failure is seen, and its line not counted as passed" same "$(passed "$RUN/ctl/tests"):$(clean_tests "$RUN/ctl/tests" && echo clean || echo failed)" 5:failed
  note "## the platform's routines (specs/0076, the first item)"
  search() { # <source directory>: calls outside the tests, comments left out
    grep -rnE '([.]|f64::|f32::)(exp|exp2|exp_m1|ln|ln_1p|log|log2|log10|powf|powi|cbrt|sin|cos|tan|sin_cos|asin|acos|atan|atan2|sinh|cosh|tanh|asinh|acosh|atanh|hypot|mul_add)\b' "$1" --include='*.rs' | grep -v -E '(^|/)tests(/[^:]*)?[.]rs:' | grep -v -E '^[^:]*:[0-9]+: *//'
  }
  echo "\$ the search in $C"; search "$C"
  check "no code of emend-calc outside the tests calls one" same "$(search "$C" | wc -l)" 0
  mkdir "$RUN/ctl/old"; git archive "$PUSHED" "$C" | tar -x -C "$RUN/ctl/old"
  echo "\$ the search at ${PUSHED:0:7}"; search "$RUN/ctl/old" | sed 's#^.*/src/#src/#'
  control "at ${PUSHED:0:7} it finds 16 lines" same "$(search "$RUN/ctl/old" | wc -l)" 16
  printf 'fn a(x: f64) -> f64 {\n    f64::ln(x) + x.powi(2)\n}\n' >"$RUN/ctl/old/planted.rs"
  control "a planted call is found" same "$(search "$RUN/ctl/old" | grep -c planted)" 1
  note "## the core's budget, $I686, profile size"
  for b in "probe-zip-xml xml" "probe-emend-format-write-xml emend,xml"; do
    # shellcheck disable=SC2086
    set -- $b
    SHOW="CARGO_TARGET_DIR=<run>/t-tests cargo build --locked -p size-probe --bin $1 --features $2 --profile size --target $I686"
    run "$W/build-$1" env CARGO_TARGET_DIR="$T" cargo build --locked -p size-probe --bin "$1" --features "$2" --profile size --target $I686
    check "$1 builds" same "$RC" 0
    SHOW="size -A <run>/t-tests/$I686/size/$1"
    run "$W/size-$1" size -A "$T/$I686/size/$1"
  done
  local x y; x=$(total_of "$W/size-probe-emend-format-write-xml"); y=$(total_of "$W/size-probe-zip-xml")
  note "the budget: ${x:-none} - ${y:-none} = $(( ${x:-0} - ${y:-0} ))"
  check "the core's budget is $BUDGET, unchanged" same "$(( ${x:-0} - ${y:-0} ))" "$BUDGET"
}

changes() { # <1 or 2>: every second row
  note "## each rule changed, one at a time, in a copy of the tree: rows $1, $(($1 + 2)) and on"
  local k=$1 d=$RUN/changes-$1 f t n=0 tried=0 name t package="-p emend-calc --lib"; f=$d/$C
  mkdir "$d"; git archive "$CODE" | tar -x -C "$d"; cp -r "$f" "$RUN/src-kept-$k"; mkdir "$RUN/survey-kept-$k"; cp -r "$d"/tools/calc-survey/{src,cases} "$RUN/survey-kept-$k/"
  attempt() { # <name> <test> <target>
    local t
    diff -r "$RUN/src-kept-$k" "$f"; for t in src cases; do diff -r "$RUN/survey-kept-$k/$t" "$d/tools/calc-survey/$t"; done; tried=$((tried + 1))
    if cmp -s <(sed -n "${n}p" "$RUN/changes.tsv" | cut -f2 | grep calc-survey) /dev/null; then package="-p emend-calc --lib"; else package="-p calc-survey"; fi
    echo "\$ (cd <run>/changes-$k && cargo test --locked --target $3 $package)  # $n: $1"
    (cd "$d" && CARGO_TARGET_DIR=$RUN/t-changes-$k cargo test --locked --target "$3" $package) >"$W/change-$k" 2>&1; RC=$?
    grep -E '^test .* \.\.\. FAILED$|^test result|^error|^wrong counts' "$W/change-$k"
    control "$n: without $1, $2 fails, $3" same "$RC:$(grep -c -x -F "test $2 ... FAILED" "$W/change-$k")" 101:1
  }
  restore() { rm -rf "${f:?}" "${d:?}"/tools/calc-survey/{src,cases}; cp -r "$RUN/src-kept-$k" "$f"; cp -r "$RUN/survey-kept-$k"/{src,cases} "$d/tools/calc-survey/"; }
  while read -r t; do
    n=$((n + 1)); name=$(sed -n ${n}p "$RUN/changes.tsv" | cut -f1); [ $((n % 2)) = $((k % 2)) ] || continue
    if python3 -I "$RUN/remove.py" "$RUN/changes.tsv" "$n" "$f"; then
      attempt "$name" "$t" x86_64-unknown-linux-gnu
    else check "$n: $name: the text is found once" false; fi
    restore
  done < <(cut -f5 "$RUN/changes.tsv")
  note "changes tried in this lane: $tried"
  (cd "$d" && CARGO_TARGET_DIR=$RUN/t-changes-$k cargo test --locked --target x86_64-unknown-linux-gnu -p emend-calc --lib) >"$W/change-$k" 2>&1; RC=$?
  check "the copy with nothing changed passes" same "$RC:$(passed "$W/change-$k")" "0:615"
  rm -rf "$d" "$RUN/src-kept-$k" "$RUN/survey-kept-$k"
}
lane_changes1() { changes 1; }
lane_changes2() { changes 2; }

write_changes() {
  cp "$PHASE/scripts/rows.tsv" "$RUN/changes.tsv"
  echo "\$ cat <run>/changes.tsv"; cat "$RUN/changes.tsv"
  cat >"$RUN/remove.py" <<'PY'
"""One removal: remove.py <removals.tsv> <row from 1> <source dir>. The text is replaced where it stands exactly once."""
import sys
rows = [l.rstrip("\n").split("\t") for l in open(sys.argv[1], encoding="ascii")]
name, path, old, new, test = rows[int(sys.argv[2]) - 1]
old, new = (t.replace("\\n", "\n").replace("\\t", "\t") for t in (old, new))
path = sys.argv[3] + "/" + path
text = open(path, encoding="ascii").read()
if text.count(old) != 1:
    sys.exit(f"{name}: the text stands {text.count(old)} times")
open(path, "w", encoding="ascii").write(text.replace(old, new))
PY
  check "11 rows of rules" same "$(wc -l <"$RUN/changes.tsv")" 11
}

lane_size() {
  local w k x p a b pids=""
  note "## the evaluator's consumers, $I686, profile size, each in a directory whose name has one length"
  sed 's/^for b in .*; do$/for b in "c-lexer lexer refs" "c-eval eval calc" "c-edit edit refs" "c-recalc recalc calc"; do/' "$CONSUMERS" >"$RUN/consumers-four.sh"
  echo "\$ diff $CONSUMERS <run>/consumers-four.sh"; diff "$CONSUMERS" "$RUN/consumers-four.sh"
  check "the script is the recorded one but for its list, cut to four" same "$(diff "$CONSUMERS" "$RUN/consumers-four.sh" | grep -c '^>')" 1
  for w in "start:$PUSHED" "whole:$CODE_AT"; do
    k=${w%%:*}; x=$RUN/size-$k; mkdir "$x" "$x/tree" "$x/out"; git archive "${w#*:}" | tar -x -C "$x/tree"
    bash "$RUN/consumers-four.sh" "$x/tree" "$x/out" "$x/t" >"$W/size-$k" 2>&1 & pids="$pids $!"
  done
  for k in $pids; do wait "$k"; done
  of() { awk -v k="$2" '$1 == k { print $2; f = 1 } END { if (!f) print 0 }' "$RUN/size-$1/out/sizes"; }
  for k in start whole; do
    echo "\$ cat <run>/size-$k/out/sizes"; cat "$RUN/size-$k/out/sizes"
    check "$k: the four build" same "$(wc -l <"$RUN/size-$k/out/sizes")" 4
    note "$k: recalculate not linked $(( $(of $k c-eval) - $(of $k c-lexer) )), linked $(( $(of $k c-recalc) - $(of $k c-edit) ))"
  done
  a=$(( $(of start c-eval) - $(of start c-lexer) )); b=$(( $(of start c-recalc) - $(of start c-edit) ))
  control "49 bytes off is not within the limit" not within 385433 385384 $SIZE_LIMIT
  for w in $SIZES; do
    IFS=: read -r k x p <<<"$w"
    check "$k is within $SIZE_LIMIT of the recorded $x and $p" same "$(within $(( $(of "$k" c-eval) - $(of "$k" c-lexer) )) "$x" $SIZE_LIMIT; echo $?; within $(( $(of "$k" c-recalc) - $(of "$k" c-edit) )) "$p" $SIZE_LIMIT; echo $?)" "$(printf '0\n0')"
  done
  note "the part: not linked $(( $(of whole c-eval) - $(of whole c-lexer) - a )), linked $(( $(of whole c-recalc) - $(of whole c-edit) - b ))"
  rm -rf "$RUN"/size-start "$RUN"/size-whole
}

summ() { awk -F '\t' -v k="$2" '$1 == "summary" && $2 == k { print $3; f = 1 } END { if (!f) print "none" }' "$1"; }

lane_reference() {
  local T=$RUN/t-reference now f t p s cmp=$RUN/compare.txt pl=$RUN/compare-planted.txt lines name other l
  now=$T/release/calc-survey
  mkdir "$RUN/cases" "$RUN/copies"
  note "## calc-survey at the argument"
  SHOW="CARGO_TARGET_DIR=<run>/t-reference cargo build --locked --release -p calc-survey"
  run "$W/build-ref" env CARGO_TARGET_DIR="$T" cargo build --locked --release -p calc-survey; check "calc-survey builds at the argument" same "$RC" 0
  note "## the reference run over $CASES"
  lines=$(grep -c -v '^#' "$CASES")
  SHOW="calc-survey --cases-write $CASES <run>/cases/cases.xlsx"; run "$W/write" "$now" --cases-write "$CASES" "$RUN/cases/cases.xlsx"
  check "as many cases written as the file's case lines ($lines)" same "$RC:$(awk -F '\t' '$2 == "written" { print $3 }' "$W/write")" "0:$lines"
  note "one container, no network, the cases mounted read only; not run again"
  name=emend-lo-m14p3p5-$$
  SHOW="timeout --signal=KILL $LO_TIMEOUT_S podman run --rm --name <name> --network=none --userns=keep-id -v <run>/cases:/in:ro -v <run>/copies:/out $LO_IMAGE_ID 'macro:///Standard.Corpus.Convert(\"/in/cases.xlsx\",\"/out/cases.xlsx\",\"Calc MS Excel 2007 XML\",\"\")'"
  run "$W/lo" timeout --signal=KILL "$LO_TIMEOUT_S" podman run --rm --name "$name" --network=none --userns=keep-id -v "$RUN/cases":/in:ro -v "$RUN/copies":/out "$LO_IMAGE_ID" 'macro:///Standard.Corpus.Convert("/in/cases.xlsx","/out/cases.xlsx","Calc MS Excel 2007 XML","")'
  if [ "$RC" -eq 124 ] || [ "$RC" -ge 128 ]; then podman rm -f --time 0 "$name" </dev/null >"$W/lo-rm" 2>&1; fi
  other=$(grep -v -x -F -e "$LO_ALLOWED" "$W/lo" | grep -c .)
  check "LibreOffice: exit 0, the copy written, no line but the javaldx warning" same "$RC:$([ -s "$RUN/copies/cases.xlsx" ] && echo copy):$other" 0:copy:0
  SHOW="calc-survey --cases-compare $CASES <run>/cases/cases.xlsx <run>/copies/cases.xlsx"; run "$cmp" "$now" --cases-compare "$CASES" "$RUN/cases/cases.xlsx" "$RUN/copies/cases.xlsx"
  check "the comparison is whole" same "$RC" 0
  control "the cases read equal the cases written" same "$(summ "$cmp" cases_read):$(summ "$cmp" cases_written)" "$lines:$lines"
  check "no copy cell is stale, not read, mismatched or not reported" same "$(summ "$cmp" stale) $(summ "$cmp" not_read) $(summ "$cmp" mismatched) $(summ "$cmp" not_reported)" "0 0 0 0"
  control "each control, stored as 999, came back 6" same "$(grep -c -x -E 'control	ctl-[12]	6\.0	yes' "$cmp")" 2
  check "the date given is $WANT_DATE" same "$(summ "$cmp" date)" "$WANT_DATE"
  check "agree, differ and refused are the cases less the two controls" same "$(( $(summ "$cmp" agree) + $(summ "$cmp" differ) + $(summ "$cmp" refused) ))" "$(( lines - 2 ))"
  check "the function lines are the 48 and add up to the same" same "$(awk -F '\t' '$1 == "function" { n++; s += $3 } END { print n + 0, s + 0 }' "$cmp")" "48 $(( lines - 2 ))"
  check "no copy value is #NAME?: the image computes all 48" not grep -q '	#NAME?$' <(grep -v '^differ	error-type-5	' "$cmp")
  SHOW="calc-survey --cases-plant $CASES <run>/copies/cases.xlsx $PLANT_ID <run>/copies/planted.xlsx"; run "$W/plant" "$now" --cases-plant "$CASES" "$RUN/copies/cases.xlsx" "$PLANT_ID" "$RUN/copies/planted.xlsx"
  "$now" --cases-compare "$CASES" "$RUN/cases/cases.xlsx" "$RUN/copies/planted.xlsx" >"$pl" 2>&1
  echo "\$ diff <the comparison> <the planted copy's>"; diff "$cmp" "$pl"
  control "one wrong value planted is one difference more, by its id" same "$(( $(summ "$pl" differ) - $(summ "$cmp" differ) )):$(grep -c "^differ	$PLANT_ID	" "$pl"):$(grep -c "^differ	$PLANT_ID	" "$cmp")" 1:1:0
  note "### agreeing, by the way they agree"; grep "^agree	" "$cmp"
  note "### by function: read agree differ refused"; awk -F '\t' '$1 == "function" { printf "#   %s %s %s %s %s\n", $2, $3, $4, $5, $6 }' "$cmp"
  note "### the differences and refusals with a tag"; awk -F '\t' '($1 == "differ" || $1 == "refused") && $4 != "-" { print "#   " $0 }' "$cmp"
  note "### the tagged cases that agree, by tag"; grep '^tagged_agree	' "$cmp"
  check "no case tagged with a LibreOffice cause agrees" same "$(summ "$cmp" cause_tagged_agree)" 0
  [ "$(summ "$cmp" cause_tagged_agree)" = 0 ] || finding "a case tagged with a LibreOffice cause agrees"
  note "### the differences and refusals are the probe's, each value and tag"
  diff "$PHASE/scripts/expected-differences.txt" <(grep -E '^(differ|refused)	' "$cmp"); RC=$?
  check "they are the 246 held before the run, byte for byte" same "$RC:$(wc -l <"$PHASE/scripts/expected-differences.txt")" 0:246
  [ "$RC" = 0 ] || finding "a difference is not the one held before the run"
  note "### the sentence each cause departs from: cause, function, source, words"
  while IFS=$'\t' read -r t f p s; do
    echo "#   $t	$f	$p	$s"; p=${p/<build>/$BUILD}
    check "$t, $f: the source has it" grep -q -F -e "$s" <(sed "s/\xe2\x89\xa4/<=/g" "$p" | if [[ $p = *.log || $p = records/* ]]; then cat; else tr "\n" " "; fi)
  done < <(awk -F '\t' '{ n = split($0, q, FS); s = q[4]; for (i = 5; i <= n; i++) s = s FS q[i]; print q[1] FS q[2] FS q[3] FS s }' "$PHASE/scripts/page-sentences.txt")
  check "each cause and function of the file has one, and no other" same "$(grep -v '^#' "$CASES" | awk -F '\t' '$5 ~ /^LO-/ { print $5 "\t" $2 }' | sort -u | sha256sum)" "$(cut -f1,2 "$PHASE/scripts/page-sentences.txt" | sort -u | sha256sum)"
  note "### the differences and refusals with no tag"
  while IFS= read -r l; do finding "an untagged case: $l"; done < <(awk -F '\t' '($1 == "differ" || $1 == "refused") && $4 == "-"' "$cmp")
  check "agree, differ, refused, and the last two untagged, are $TOTALS, the probes' sum" same "$(summ "$cmp" agree) $(summ "$cmp" differ) $(summ "$cmp" refused) $(summ "$cmp" untagged_differ) $(summ "$cmp" untagged_refused)" "$TOTALS"
  sed -E 's/^(pv-1	.*	)K2-last-digit$/\1-/' "$CASES" >"$RUN/ctl/untagged.txt"; "$now" --cases-compare "$RUN/ctl/untagged.txt" "$RUN/cases/cases.xlsx" "$RUN/copies/cases.xlsx" >"$RUN/ctl/untagged"
  control "with the tag of pv-1 taken out one difference is untagged" same "$(summ "$RUN/ctl/untagged" untagged_differ)" 1
  note "untagged: differ $(summ "$cmp" untagged_differ), refused $(summ "$cmp" untagged_refused)"
  note "## the second reference: the double nearest the exact value of the inputs' doubles, and each text and logical (rulings T 1, T 8 and V 6)"
  local S=$PHASE/scripts; run "$W/python" python3 -I -c 'import sys, decimal; print("Python", sys.version.split()[0], "decimal", decimal.__version__, "libmpdec", decimal.__libmpdec_version__)'
  "$now" --cases-write "$CASES" "$RUN/cases/sent.xlsx" excel >/dev/null; "$now" --cases-results "$CASES" "$RUN/cases/sent.xlsx" 0076 >"$RUN/results.txt"
  SHOW="python3 -I exact.py $CASES <run>/results.txt by-hand.txt"; run "$W/exact" python3 -I -B "$S/exact.py" "$CASES" "$RUN/results.txt" "$S/by-hand.txt"
  check "it ends" same "$RC" 0
  cnt() { awk -F '\t' -v k="$1" '$1 == "count" && $2 == k { print $3 }' "$W/exact"; }
  check "it reads each value emend-calc gives to a case sent, computes each, uses each worked by hand, and each is the same or a miss" same "$(cnt read) $(cnt not_computed) $(cnt by_hand_not_used) $(( $(cnt same) + $(cnt miss) ))" "$(awk -F '\t' '$5 != "e" && $1 !~ /^ctl-/ && !/refused by emend-calc/ { n++ } END { print n, 0, 0, n }' "$RUN/results.txt")"
  for f in $BIT_IDS; do
    python3 -I -B "$S/exact.py" "$CASES" "$RUN/results.txt" "$S/by-hand.txt" "$f" >"$RUN/ctl/exact"
    control "$f changed, in its last bit or by a character, is one miss more, by its id" same "$(grep -c '^miss' "$RUN/ctl/exact"):$(grep -c "^miss	$f	" "$RUN/ctl/exact"):$(grep -c "^miss	$f	" "$W/exact")" "$(( $(grep -c '^miss' "$W/exact") + 1 )):1:0"
  done
  note "### the control of ruling V 6: a case with a block for each function that takes one"
  "$now" --cases-write "$S/blocks.txt" "$RUN/ctl/blocks.xlsx" excel >/dev/null; "$now" --cases-results "$S/blocks.txt" "$RUN/ctl/blocks.xlsx" 0076 >"$RUN/ctl/blocks.res"
  for f in blocks blocks-changed; do echo "\$ python3 -I exact.py $f.txt <their values> by-hand.txt"; python3 -I -B "$S/exact.py" "$S/$f.txt" "$RUN/ctl/blocks.res" "$S/by-hand.txt" | grep -v by_hand | tee "$RUN/ctl/$f"; done
  far() { awk -F '\t' '$1 == "miss" && ($7 > 16 || $7 < -16) { n++ } END { print n + 0 }' "$1"; }
  check "the ten are computed, none off by more than 16 last digits" same "$(awk -F '\t' '$2 == "read" || $2 == "not_computed" { printf "%s:", $3 }' "$RUN/ctl/blocks")$(far "$RUN/ctl/blocks")" 10:0:0
  control "with the last number of each block changed in the case file, each of the ten is far off" same "$(far "$RUN/ctl/blocks-changed")" 10
  note "### each miss with its cause, from the file made before the run: case, kind, the cause, the module, its words"
  while IFS= read -r f; do
    if t=$(awk -F '\t' -v i="$f" '$1 == i' "$S/exact-causes.txt") && [ -n "$t" ]; then
      echo "#   $t"; check "$f: the module has the words" grep -q -F -e "$(cut -f5 <<<"$t")" "$(cut -f4 <<<"$t")"
    else finding "a miss of the second reference with no cause: $(grep "^miss	$f	" "$W/exact")"; fi
  done < <(awk -F '\t' '$1 == "miss" { print $2 }' "$W/exact")
  check "each cause's case is a miss" same "$(cut -f1 "$S/exact-causes.txt" | sort | paste -sd' ')" "$(awk -F '\t' '$1 == "miss" { print $2 }' "$W/exact" | sort | paste -sd' ')"
  note "## the case file is the generator's"
  python3 -I -B "$S/gen-cases.py" "$RUN/ctl/0076.txt" >/dev/null; check "gen-cases.py writes $CASES, byte for byte" cmp -s "$RUN/ctl/0076.txt" "$CASES"
}

lane_older() {
  local T=$RUN/t-older B=$RUN/base-tree now old e k want refused name
  now=$T/release/calc-survey; old=$RUN/t-base/release/calc-survey
  mkdir "$RUN/older" "$B"; git archive "$PUSHED" | tar -x -C "$B"
  note "## the older case files, by calc-survey at ${PUSHED:0:7} and at the argument (specs/0076, what carries from parts 1 and 2)"
  SHOW="CARGO_TARGET_DIR=<run>/t-older cargo build --locked --release -p calc-survey"
  run "$W/build-now" env CARGO_TARGET_DIR="$T" cargo build --locked --release -p calc-survey; check "calc-survey builds at the argument" same "$RC" 0
  SHOW="(cd <run>/base-tree && CARGO_TARGET_DIR=<run>/t-base cargo build --locked --release -p calc-survey)"
  run "$W/build-old" env -C "$B" CARGO_TARGET_DIR="$RUN/t-base" cargo build --locked --release -p calc-survey; check "calc-survey builds at ${PUSHED:0:7}" same "$RC" 0
  for e in $OLDER; do
    IFS=: read -r k want refused <<<"$e"; name=$RUN/older/$k
    check "$k.txt is one file at both commits" git diff --quiet "$PUSHED" "$CODE" -- "tools/calc-survey/cases/$k.txt"
    "$old" --cases-write "$B/tools/calc-survey/cases/$k.txt" "$name-old.xlsx" excel >/dev/null; "$now" --cases-write "tools/calc-survey/cases/$k.txt" "$name.xlsx" excel >/dev/null
    check "$k: both write one workbook, byte for byte" cmp -s "$name-old.xlsx" "$name.xlsx"
    echo "\$ calc-survey --cases-results tools/calc-survey/cases/$k.txt <run>/older/$k.xlsx $k (each to a file)"
    "$old" --cases-results "tools/calc-survey/cases/$k.txt" "$name.xlsx" "$k" >"$name.old"; "$now" --cases-results "tools/calc-survey/cases/$k.txt" "$name.xlsx" "$k" >"$name.now"
    note "$k: lines $(wc -l <"$name.old") and $(wc -l <"$name.now"), refused $(grep -c 'refused by emend-calc' "$name.old") and $(grep -c 'refused by emend-calc' "$name.now"), sha256 $(sha "$name.old") and $(sha "$name.now")"
    check "$k: $want lines, $refused refused" same "$(wc -l <"$name.now"):$(grep -c 'refused by emend-calc' "$name.now")" "$want:$refused"
    echo "\$ python3 -I moves.py <run>/older/$k.old <run>/older/$k.now"; python3 -I -B "$PHASE/scripts/moves.py" "$name.old" "$name.now"; RC=$?
    check "$k: only cases that call a moved name move, none changes its kind but INDIRECT, HOUR and TIMEVALUE refused and now read" same "$RC" 0; [ $RC = 0 ] || finding "$k: a value of another function changed"
    if [ "$k" = 0069 ]; then
      check "0069: of its lines eight alone differ from ${PUSHED:0:7}: P3's two of INDIRECT, and the six of Excel's answers that P4 opens" same "$(diff "$name.old" "$name.now" | grep '^>' | cut -c3- | cut -f1,6 | tr '\t\n' '  ')" "hour-6 10.0 timevalue-5 0.0 timevalue-6 0.4583333333333333 indirect-9 #REF! indirect-10 #REF! indirect-11 0.0 indirect-13 #REF! indirect-14 0.0 "
    fi
    check "$k: the results are P4's logged ones, 0070's with pv-2 moved, byte for byte" same "$(sha "$name.now")" "$(tr ' ' '\n' <<<"$P4_RESULTS" | sed -n "s/^$k://p")"
  done
  awk -F '\t' -v OFS='\t' 'NR == 2 { $6 = $6 "1" } { print }' "$RUN/older/0068.old" >"$RUN/ctl/older"
  control "with a value of SUM changed in a copy the comparison fails" not python3 -I -B "$PHASE/scripts/moves.py" "$RUN/ctl/older" "$RUN/older/0068.now"
}

lane_corpus() {
  local T=$RUN/t-corpus CP=$RUN/corpus-copies fresh=$RUN/whole.txt
  note "## the corpus, on copies"
  sha "$TESTING/manifest.tsv" >"$W/manifest-before"
  if ! intact "$TESTING"; then check "the corpus equals its manifest before the run" false; finding "the corpus is not its manifest's; nothing read"; return; fi
  check "the corpus, 39 files, equals its manifest before the run" true
  mkdir "$CP" && cp "$TESTING"/corpus/* "$CP/"
  check "39 copies" same "$(find "$CP" -type f | wc -l)" 39
  note "### the whole-workbook recalculation"
  SHOW="CARGO_TARGET_DIR=<run>/t-corpus cargo build --locked --release -p calc-survey"
  run "$W/build-cs" env CARGO_TARGET_DIR="$T" cargo build --locked --release -p calc-survey
  check "calc-survey builds" same "$RC" 0
  echo "\$ calc-survey --whole <copies> (output to a file)"
  env -u CALC_SURVEY_VALUES -u CALC_SURVEY_CELLS "$T/release/calc-survey" --whole "$CP" >"$fresh" 2>"$W/whole.err"; RC=$?
  note "exit $RC; $(wc -l <"$fresh") lines; stderr bytes $(wc -c <"$W/whole.err"); sha256 $(sha "$fresh")"
  check "--whole exits 0 with nothing on stderr" same "$RC:$(wc -c <"$W/whole.err")" 0:0
  check "it is the output of P4's logged run, byte for byte" same "$(sha "$fresh")" "$WHOLE_SHA"; [ "$(sha "$fresh")" = "$WHOLE_SHA" ] || finding "the counts are not those of P4's logged run"
  control "with a byte added it is not" not same "$({ cat "$fresh"; echo; } | sha256sum | cut -d' ' -f1)" "$WHOLE_SHA"
  grep -E '^summary	' "$fresh"
  check "its summary says whole yes" grep -q -x 'summary	whole	yes' "$fresh"
  check "the base is m14p2-p2's last logged output" same "$(sha "$BASE")" "$BASE_SHA"
  local names='SLN|SYD|DB|DDB|EFFECT|NOMINAL|CUMIPMT|CUMPRINC|ISPMT|MIRR|XNPV|DCOUNTA|DGET|DPRODUCT|DSTDEV|DSTDEVP|DVAR|DVARP|TYPE|ERROR[.]TYPE|ISREF|AREAS|FIXED|DOLLAR'
  own() { grep -E "[.]($names)[.	]|^function	($names)	" "$1"; }
  rest() { grep -v -E "[.]($names)[.	]|^function	($names)	" "$1"; }
  check "the base holds a count of 0 in each of its 6 lines of reference_style_not_read, and the output no such line" same "$(grep 'reference_style_not_read' "$BASE" | awk -F'\t' '{ print $NF }' | sort | uniq -c | xargs):$(grep -c 'reference_style_not_read' "$fresh")" "6 0:0"
  grep -v 'reference_style_not_read' "$BASE" >"$RUN/base-without"
  echo "\$ diff <the base> <the fresh output>, the lines of P2's eleven names and the 13 counted alone"; note "their lines: $(own "$BASE" | wc -l) in the base, $(own "$fresh" | wc -l) now"; own "$fresh" | sed -E "s/[.]($names)([.	])/.NAME\2/; s/^function	($names)	/function	NAME	/" | sort | uniq -c
  diff "$RUN/base-without" <(rest "$fresh"); RC=$?
  check "without the 192 lines of the 24 names it is the base without those 6, byte for byte: no count over the 39 changed" same "$RC:$(own "$fresh" | wc -l):$(own "$BASE" | wc -l)" 0:192:0
  [ "$RC" = 0 ] || finding "the counts over the 39 changed"
  sed '20s/$/1/' "$fresh" >"$RUN/ctl/whole"; control "with one line changed it is not" not cmp -s "$RUN/base-without" <(rest "$RUN/ctl/whole")
  if intact "$TESTING"; then check "the corpus equals its manifest after the run" true; else check "the corpus equals its manifest after the run" false; finding "THE CORPUS CHANGED"; fi
  check "the manifest is the one before the run" same "$(sha "$TESTING/manifest.tsv")" "$(cat "$W/manifest-before")"
  mkdir "$RUN/ctl/t" "$RUN/ctl/t/corpus"; cp "$TESTING/manifest.tsv" "$RUN/ctl/t/"; cp "$CP"/* "$RUN/ctl/t/corpus/"
  control "the copies pass the same test" intact "$RUN/ctl/t"
  printf x >>"$(find "$RUN/ctl/t/corpus" -type f | sort | head -n 1)"
  control "one copy with a byte added fails it" not intact "$RUN/ctl/t"
  rm -rf "$CP" "$RUN/ctl/t"
  check "the copies are deleted" [ ! -e "$CP" ]
}

space_ok() { awk 'NR == 2 { ok = $1 != "tmpfs" && $2 >= 40 } END { exit !ok }' "$1"; }
private_paths() { grep -c -E -e "$HOME(/|\$)" -e '/(var/)?tmp/[A-Za-z0-9]' "$1"; } # the home directory, or a file under a temporary one
tally() { echo "$(grep -c -E '^# .*: as-expected$' "$1") $(grep -c -E '^# .*: no$' "$1") $(grep -c -E '^# FINDING: ' "$1")"; }

main() {
  local l a b c; local -A pid
  note "specs/0076 P5, mode $MODE at $AT; started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "<run>, <phase>, <build>, <repo>, <testing> and <home> stand for RUN_DIR, <build>/m14p3-p5, <home>/.cache/emend-build, <home>/emend, <home>/emend-testing and the home directory"
  note "script sha256 $(sha "$SELF")"
  note "this script, as run:"; sed 's/^/#     /' "$SELF"
  note "## the environment"
  check "ANTHROPIC_API_KEY is unset" [ -z "${ANTHROPIC_API_KEY+set}" ]
  run "$W/rustc" rustc --version
  check "rustc is the pinned one" grep -q "^rustc $(sed -n 's/^channel = "\(.*\)"/\1/p' rust-toolchain.toml) " "$W/rustc"
  # The host's drive holds the disk this runs on; below 42000 MiB nothing starts.
  HOST=$(df -m --output=avail /mnt/p 2>/dev/null | tail -n 1 | tr -d ' '); note "the host's drive: ${HOST:-unread} MiB free"
  check "42000 MiB free on it" [ "${HOST:-0}" -ge 42000 ]
  check "40 GiB free" [ "$(df -B1G --output=avail "$PHASE" | tail -n 1 | tr -d ' ')" -ge 40 ]
  local probe; probe=$(mktemp -d)
  check "a new temporary directory is under the run's (ruling N 2)" same "$(dirname "$probe")" "$RUN/temporary"
  run "$W/df" df -B1G --output=fstype,avail "$TMPDIR"
  check "its disk is no memory disk and has 40 GiB free" space_ok "$W/df"
  printf 'Type Avail\ntmpfs 99\n' >"$RUN/ctl/df-1"; printf 'Type Avail\next4 39\n' >"$RUN/ctl/df-2"
  control "a planted memory disk fails that" not space_ok "$RUN/ctl/df-1"
  control "a planted disk with 39 GiB fails it" not space_ok "$RUN/ctl/df-2"
  if ! space_ok "$W/df" || [ "${HOST:-0}" -lt 42000 ]; then note "stopped before the lanes: no space"
  elif commits && write_changes; then
    for l in $LANES; do { "lane_$l"; note "lane $l ended $(date -u +%H:%M:%SZ)"; } >"$W/lane-$l" 2>&1 & pid[$l]=$!; done
    for l in $LANES; do wait "${pid[$l]}"; done
    for l in $LANES; do cat "$W/lane-$l"; check "the lane $l ran to its end" grep -q "^# lane $l ended " "$W/lane-$l"; done
  else note "stopped at the commits"; fi
  HOST=$(df -m --output=avail /mnt/p 2>/dev/null | tail -n 1 | tr -d ' '); note "the host's drive after the lanes: ${HOST:-unread} MiB free"
  check "42000 MiB free on it still" [ "${HOST:-0}" -ge 42000 ]
  rm -rf "$RUN"/t-* "$RUN"/base-tree "$RUN"/temporary "$RUN"/ctl/old
}

main 2>&1 | sed -u -e "s#$RUN#<run>#g" -e "s#$PHASE#<phase>#g" -e "s#$BUILD#<build>#g" -e "s#$REPO#<repo>#g" -e "s#$TESTING#<testing>#g" -e "s#/mnt/p#<drive>#g" -e "s#$HOME#<home>#g" >"$RUN/run.log"
printf '# a: as-expected\n# control: b: as-expected\n# c: no\n# FINDING: d\n#     # e: no x\n' >"$RUN/ctl/tally"
{ control "the tally of a planted log is 2 1 1" same "$(tally "$RUN/ctl/tally")" "2 1 1"
  check "no home path and no temporary path in the log" same "$(private_paths "$RUN/run.log")" 0
  printf 'a %s/x\nb /%s/x\nc /var/%s/x\nd <home>/x\n' "$HOME" tmp tmp >"$RUN/ctl/paths"
  control "the same count over a planted text of three such lines and a clean one is 3" same "$(private_paths "$RUN/ctl/paths")" 3; } >>"$RUN/run.log"
read -r a b c <<<"$(tally "$RUN/run.log")"
rc=1; [ "$b $c" = "0 0" ] && ! grep -q '^# stopped' "$RUN/run.log" && rc=0
{ note "## summary"; note "as expected $a, not as expected $b, FINDING $c; ended $(date -u +%Y-%m-%dT%H:%M:%SZ); exit $rc"; } >>"$RUN/run.log"
exit "$rc"
