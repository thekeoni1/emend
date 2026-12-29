#!/usr/bin/env bash
# Milestone 14 part 2 P2 (specs/0075-calc-math-and-statistics.md, rulings J to L):
# the driver. It checks the chain from the pushed main; then, in twelve lanes
# side by side, (1) the gate's steps 1 to 8, (2) its step 9, (3) emend-calc's,
# calc-survey's and ref-survey's tests on both targets and the core's budget,
# (4) to (8) each rule changed in a copy, with the test that fails on both
# targets, (9) the counts of the whole-workbook recalculation over the 39
# against Milestone 12's last logged output, (10) the older case files at
# 39461a2 and at the code commit, the values that move, and Excel's 44 recorded
# answers, (11) the size on i686 of the evaluator's consumers, and (12) the
# reference tables made again, and the list's functions over fresh lists.
# The mode rows runs the lanes (4) to (8) alone and reads no remote.
# What changed since the logged run at adc11cf (ruling S): FORECAST where x less the first x
# passes the doubles, with a row and a test, and the words of the limits.
#
# Usage: RUN_DIR=<dir> bash m14p2-p2-run.sh <dry|run|rows> <HEAD, the code commit or a doc commit after it>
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
if [ "$#" -ne 2 ] || [ -z "$RUN" ] || { [ "$MODE" != dry ] && [ "$MODE" != run ] && [ "$MODE" != rows ]; }; then echo "usage: RUN_DIR=<dir> bash m14p2-p2-run.sh <dry|run|rows> <code commit>" >&2; exit 2; fi
readonly REPO=$HOME/emend BUILD=$HOME/.cache/emend-build TESTING=$HOME/emend-testing
readonly PHASE=$BUILD/m14p2-p2
case "$RUN" in "$PHASE"/*) ;; *) echo "RUN_DIR is not under the phase directory" >&2; exit 2 ;; esac
[ ! -e "$RUN" ] || { echo "RUN_DIR exists; each run takes a new directory" >&2; exit 2; }
SELF=$(readlink -f "$0"); mkdir -p "$RUN/work" "$RUN/ctl" || exit 2
RUN=$(readlink -f "$RUN"); readonly RUN W=$RUN/work
# Ruling N 2: every lane's temporary files are on the run's own disk.
export TMPDIR=$RUN/temporary; mkdir "$TMPDIR" || exit 2
cd "$REPO" || exit 2

readonly PUSHED=39461a29bf166e33a75d9925752fe9ae2fd5e560
readonly SPEC=specs/0075-calc-math-and-statistics.md C=crates/emend-calc/src
# The commits after it, in order: hash, and its files.
readonly CHAIN="dcaa102:ROADMAP.md,specs/0074-calc-newer-functions.md,specs/0075-calc-math-and-statistics.md 45a19d2:specs/0075-calc-math-and-statistics.md d36eef0:crates/emend-calc/src/eval/functions/tests.rs b71577d:crates/emend-calc/src/eval.rs,crates/emend-calc/src/eval/angles.rs,crates/emend-calc/src/eval/angles/tests.rs,crates/emend-calc/src/eval/functions.rs,crates/emend-calc/src/eval/functions/tests.rs,crates/emend-calc/src/eval/math.rs,crates/emend-calc/src/eval/precise.rs,crates/emend-calc/src/eval/precise/reference.txt,crates/emend-calc/src/eval/precise/tests.rs,crates/emend-calc/src/eval/whole.rs,crates/emend-calc/src/eval/whole/reference.txt,crates/emend-calc/src/eval/whole/tests.rs,crates/emend-calc/src/recalc/tests.rs 6216500:crates/emend-calc/src/eval/angles.rs,crates/emend-calc/src/eval/precise.rs,crates/emend-calc/src/eval/precise/reference.txt,crates/emend-calc/src/eval/precise/tests.rs,crates/emend-calc/src/eval/whole.rs,crates/emend-calc/src/eval/whole/tests.rs b00c772:specs/0075-calc-math-and-statistics.md e7d3a7d:crates/emend-calc/src/eval/whole/tests.rs f277c20:crates/emend-calc/src/eval/whole.rs,crates/emend-calc/src/eval/whole/exact.txt,crates/emend-calc/src/eval/whole/tests.rs 96ab708:specs/0075-calc-math-and-statistics.md 0f32ae5:records/logs/m14p2-p1/README.md,records/logs/m14p2-p1/design-note.md,records/logs/m14p2-p1/dry1-run.log,records/logs/m14p2-p1/dry2-run.log,records/logs/m14p2-p1/fix-1.diff,records/logs/m14p2-p1/independent-check.md,records/logs/m14p2-p1/m14p2-p1-run.sh,records/logs/m14p2-p1/run.log,records/logs/m14p2-p1/sizes.md,records/logs/m14p2-p1/stop-report-2.md,records/logs/m14p2-p1/stop-report.md a4ca8b9:specs/0075-calc-math-and-statistics.md c058210:crates/emend-calc/src/eval/precise.rs,crates/emend-calc/src/eval/precise/reference.txt,crates/emend-calc/src/eval/precise/tests.rs,crates/emend-calc/src/eval/whole.rs 868ca17:crates/emend-calc/src/eval/angles/tests.rs,crates/emend-calc/src/eval/whole/reference.txt,crates/emend-calc/src/eval/whole/tests.rs dbd7493:crates/emend-calc/src/eval/precise.rs 1b37501:specs/0075-calc-math-and-statistics.md 6608788:crates/emend-calc/src/eval/precise.rs,crates/emend-calc/src/eval/precise/reference.txt,crates/emend-calc/src/eval/precise/tests.rs,crates/emend-calc/src/eval/whole.rs 8f4ec17:specs/0075-calc-math-and-statistics.md 5ba4bab:crates/emend-calc/src/eval/precise.rs,crates/emend-calc/src/eval/precise/reference.txt,crates/emend-calc/src/eval/precise/tests.rs,crates/emend-calc/src/eval/whole.rs b5834d6:specs/0075-calc-math-and-statistics.md a7ccac9:crates/emend-calc/src/eval/whole/tests.rs d10eec8:specs/0075-calc-math-and-statistics.md 8d3fd18:crates/emend-calc/src/eval/precise.rs,crates/emend-calc/src/eval/precise/reference.txt,crates/emend-calc/src/eval/precise/tests.rs,crates/emend-calc/src/eval/whole.rs eeb86ee:specs/0075-calc-math-and-statistics.md df24c6d:records/logs/m14p2-p1/README.md,records/logs/m14p2-p1/dry3-run.log,records/logs/m14p2-p1/dry4-run.log,records/logs/m14p2-p1/dry5-run.log,records/logs/m14p2-p1/dry6-run.log,records/logs/m14p2-p1/independent-check-2.md,records/logs/m14p2-p1/independent-check-3.md,records/logs/m14p2-p1/m14p2-p1-run-2.sh,records/logs/m14p2-p1/m14p2-p1-run-3.sh,records/logs/m14p2-p1/run-2.log,records/logs/m14p2-p1/run-3.log,records/logs/m14p2-p1/sizes-2.md,records/logs/m14p2-p1/stop-report-3.md,records/logs/m14p2-p1/stop-report-4.md,records/logs/m14p2-p1/stop-report-5.md,records/logs/m14p2-p1/stop-report-6.md,records/logs/m14p2-p1/stop-report-7.md,records/logs/m14p2-p1/trial-add.log,records/logs/m14p2-p1/trial-atanh.log,records/logs/m14p2-p1/trial-back.log,records/logs/m14p2-p1/trial-closing.log,records/logs/m14p2-p1/trial-half.log,records/logs/m14p2-p1/trial-margins-5.log,records/logs/m14p2-p1/trial-margins.log,records/logs/m14p2-p1/trial-terms-4.log,records/logs/m14p2-p1/trial-terms-5.log,records/logs/m14p2-p1/trial-terms.log,records/logs/m14p2-p1/trial-vary.log ad69a36:ROADMAP.md,specs/0075-calc-math-and-statistics.md bf26eef:ROADMAP.md,specs/0075-calc-math-and-statistics.md 24f7331:crates/emend-calc/src/eval/precise.rs 967b482:specs/0075-calc-math-and-statistics.md ec8b926:crates/emend-calc/src/eval/aggregate.rs,crates/emend-calc/src/eval/aggregate/tests.rs,crates/emend-calc/src/eval/numeric.rs,crates/emend-calc/src/eval/numeric/tests.rs,crates/emend-calc/src/eval/precise.rs,crates/emend-calc/src/eval/precise/lists.txt,crates/emend-calc/src/eval/precise/tests.rs,crates/emend-calc/src/recalc/tests.rs d85c312:crates/emend-calc/src/eval.rs,crates/emend-calc/src/eval/aggregate.rs,crates/emend-calc/src/eval/aggregate/tests.rs,crates/emend-calc/src/eval/angles.rs,crates/emend-calc/src/eval/angles/tests.rs,crates/emend-calc/src/eval/functions.rs,crates/emend-calc/src/eval/functions/tests.rs,crates/emend-calc/src/eval/numeric.rs,crates/emend-calc/src/eval/numeric/tests.rs,crates/emend-calc/src/eval/precise.rs,crates/emend-calc/src/eval/precise/lists.txt,crates/emend-calc/src/eval/precise/tests.rs,crates/emend-calc/src/eval/statistics.rs,crates/emend-calc/src/eval/statistics/tests.rs,crates/emend-calc/src/recalc/tests.rs c0e4771:specs/0075-calc-math-and-statistics.md 45ee742:crates/emend-calc/src/eval/numeric/tests.rs,crates/emend-calc/src/eval/precise/tests.rs 6e89dd2:specs/0075-calc-math-and-statistics.md 7bacec2:crates/emend-calc/src/eval/numeric.rs,crates/emend-calc/src/eval/numeric/tests.rs,crates/emend-calc/src/eval/precise.rs,crates/emend-calc/src/eval/precise/kinds.txt,crates/emend-calc/src/eval/precise/lists.txt,crates/emend-calc/src/eval/precise/tests.rs,crates/emend-calc/src/eval/statistics/tests.rs 5451e8d:specs/0075-calc-math-and-statistics.md 3ef5a38:specs/0075-calc-math-and-statistics.md a9cde2c:crates/emend-calc/src/eval/numeric.rs,crates/emend-calc/src/eval/numeric/tests.rs,crates/emend-calc/src/eval/precise.rs,crates/emend-calc/src/eval/precise/tests.rs,crates/emend-calc/src/eval/precise/zeros.txt,crates/emend-calc/src/eval/statistics/tests.rs 2bdd189:specs/0075-calc-math-and-statistics.md 54cd615:specs/0075-calc-math-and-statistics.md adc11cf:crates/emend-calc/src/eval/numeric.rs,crates/emend-calc/src/eval/numeric/tests.rs,crates/emend-calc/src/eval/precise.rs,crates/emend-calc/src/eval/statistics/tests.rs a23162f:specs/0075-calc-math-and-statistics.md dcd7f33:crates/emend-calc/src/eval/aggregate.rs,crates/emend-calc/src/eval/numeric.rs,crates/emend-calc/src/eval/numeric/tests.rs,crates/emend-calc/src/eval/precise.rs,crates/emend-calc/src/eval/statistics.rs"
# P2's code, the fix before it, and the commit the phase's code follows.
readonly CODE_AT=dcd7f33 FIX=ec8b926 CODE_BEFORE=bf26eef
# The documents, as planning sent them.
readonly SHAS="dcaa102:ROADMAP.md:90908c355d86d7b688f97e83cbf9ff5fb562b3730843f7699d05b4b814e18197 dcaa102:specs/0074-calc-newer-functions.md:a77f63894bef651de3709191ab76d0a35051ee4b76f478e57fddb4807fba5a4d dcaa102:specs/0075-calc-math-and-statistics.md:6d92e7a8c2d2ae1bd6b132b5018f88d6c04bb457989469e8b7c82877f8059d32 45a19d2:specs/0075-calc-math-and-statistics.md:b9a5b0813552d43b328dce8773ac811c8e897d4c27013ece2b5a53cb9bde0ede b00c772:specs/0075-calc-math-and-statistics.md:503c9036f6b688a1bf19ab39000abc1965497e985092aa447399cc7ab9e3ee7c 96ab708:specs/0075-calc-math-and-statistics.md:88ecba735f38c0665eeeef701815dc2ae6d243915b2b2beef231aab42ee8d22c a4ca8b9:specs/0075-calc-math-and-statistics.md:5236a637011ff0de33901fec1804562707065525d6f43c1db2616c44ba2bc0e5 1b37501:specs/0075-calc-math-and-statistics.md:4625fe326a615c925a1f91e3677bd3d562eeb4553dd4d8ebb2c002b0224e1ffb 8f4ec17:specs/0075-calc-math-and-statistics.md:8f0d73542fef4f6d60718a6b5d2bc19619a11c2669e7f02859d6704fa1b861fa b5834d6:specs/0075-calc-math-and-statistics.md:38893c08da1f81a4ede1e656239343192a406e7b32897c94d7d1fbd47347ff99 d10eec8:specs/0075-calc-math-and-statistics.md:2c7adc27928d40f6365b08793c172fe5e7b444d6206af7db7cf6a13dfb8e8a7d eeb86ee:specs/0075-calc-math-and-statistics.md:06fc334cbb3ea83de0da69f775cc9e5003b325c166a666668d2dd0f9aeeb994f 0f32ae5:records/logs/m14p2-p1/README.md:180a172d1ab3eecffa3ab595f883f92d0c4be37b604e81bce16da69add44bdd3 0f32ae5:records/logs/m14p2-p1/design-note.md:5b4b1a2f3b77e8f661670791b2eda69de8f6dfc65fe4530fd18b11b77c66e54d 0f32ae5:records/logs/m14p2-p1/dry1-run.log:d4b72a7d1ab43482ed05874055d8ec05237172d68cfc476103005632547d906e 0f32ae5:records/logs/m14p2-p1/dry2-run.log:b862f590e73ed597d0801f764b0744b3171939209c1b5b7186590c4b26950a1e 0f32ae5:records/logs/m14p2-p1/fix-1.diff:f3edd928cb08135bd8e2873d08f5f68e85ee25c8d15f10cd783f3f5d8a077edb 0f32ae5:records/logs/m14p2-p1/independent-check.md:1377bbf27f5f1e810e0c2f5c0f1092d6f56e708db9a6fc2abacf5445e9738d9c 0f32ae5:records/logs/m14p2-p1/m14p2-p1-run.sh:8f443d0dedff6ecf3d37d0bc24fea043886ba08a3973322d88a2e02b73b0dc69 0f32ae5:records/logs/m14p2-p1/run.log:ebd981b4535ce83ba88f7dc23f2f2309a7be124b1cc3406407d9590ed542b971 0f32ae5:records/logs/m14p2-p1/sizes.md:9b25d051ab8bacb22531e3559a7d6e5861935bc859dd60ec5940a7124d19240c 0f32ae5:records/logs/m14p2-p1/stop-report-2.md:07db5d2dea06c68ba0168c005d00eea9f6a026c22f7a50b6f0f18b70c85d7a34 0f32ae5:records/logs/m14p2-p1/stop-report.md:fc90d24897af7df08e6f33d32371ddcb90011a2812f1de2af83be5cbe730e574 df24c6d:records/logs/m14p2-p1/README.md:b4a4770a041f655fec5c60487c111689fdc331c822907b439becb067d2d2641f df24c6d:records/logs/m14p2-p1/dry3-run.log:235f9250e5239cc54f306144d3833d2f954beb5ab11ee6bfc4248e2d497769b8 df24c6d:records/logs/m14p2-p1/dry4-run.log:b4d21644b554cbcc1f687f0d57cd24af7a785f10e6d0c986060b6c6ca3c9cea1 df24c6d:records/logs/m14p2-p1/dry5-run.log:81e4b6767b690ba089ebee9848925b1d1fd8f5c7bbbf1786ef78a4f424a08797 df24c6d:records/logs/m14p2-p1/dry6-run.log:900edb85d63ab3dc050f405e5ebf6ad0edeea9c8b25af58b284aba0c23e978a4 df24c6d:records/logs/m14p2-p1/independent-check-2.md:723519bea76ff1e8a19dcdff172e6abf58034589f74a2376b2bd63ad0f3917d2 df24c6d:records/logs/m14p2-p1/independent-check-3.md:6b9a72ed83226449406791b9200ad7b03da07fe6ff70a52778533c592305c065 df24c6d:records/logs/m14p2-p1/m14p2-p1-run-2.sh:25b27b3b925fed77d233084b3f40b5cf65d2e0e49b136df515152727618ef9bb df24c6d:records/logs/m14p2-p1/m14p2-p1-run-3.sh:092cc29c75afe9a9b5c865f6a24557ed60191f23ecc0fae85a647eabb967166b df24c6d:records/logs/m14p2-p1/run-2.log:ec9e54de6a501688ab6016c9fede6e4325e746bb22a1eb51c1ac3b50f08076dd df24c6d:records/logs/m14p2-p1/run-3.log:d76b9d8f875b0326eec821eccfdb3e2613481c3586d113572071e7a730481c94 df24c6d:records/logs/m14p2-p1/sizes-2.md:98e8c9b522e1d354f517e52bb690e2b0fbfd6712f2e427e8f529164253c718f2 df24c6d:records/logs/m14p2-p1/stop-report-3.md:56ec6ec088eafcfea71ecdd9cd446662e6bdfdfd20fe0583a27657851b072d76 df24c6d:records/logs/m14p2-p1/stop-report-4.md:83cd6348347795c7b31cd37e058ef9565ba1edaf213508f706012a02b25d10e0 df24c6d:records/logs/m14p2-p1/stop-report-5.md:e7eec8dde85f715f4f457fc70d64c0aed068cbb57be00fb685e635a3ed36bdad df24c6d:records/logs/m14p2-p1/stop-report-6.md:f77e5a00f16f1c3e19f4a71b685ba2b212ef33d3024b01aacdfff8049f421efb df24c6d:records/logs/m14p2-p1/stop-report-7.md:f2a76704f2f09f852cc5946684a05c75a4a86fdc32534fb9ff81051cda0536cb df24c6d:records/logs/m14p2-p1/trial-add.log:1419a378dc5744c83e4a814bc5c90afc7c60b5f3e9bea6c37dc9dd1b1a9b3602 df24c6d:records/logs/m14p2-p1/trial-atanh.log:654962277af01321a68c04d5d01f7fe2e45374cc4141d2bd6d9d71bbb96db6ed df24c6d:records/logs/m14p2-p1/trial-back.log:15b8766e838832df3c36309b009677dc0c83d75fccf279e32f0113c6bd928385 df24c6d:records/logs/m14p2-p1/trial-closing.log:d0ec1910ba11449a38788bd34a5882613a1494389b70172d31dc691adc1e029a df24c6d:records/logs/m14p2-p1/trial-half.log:6290a938a5fb9f129772dca1008e2211a92fb5aae81cf4e02bfd3769e2fafa31 df24c6d:records/logs/m14p2-p1/trial-margins-5.log:f4b7c6c360bd6792134891733ee39256445db3a68d141109eac6f7b917a67c1a df24c6d:records/logs/m14p2-p1/trial-margins.log:93324884bd4d944dd4725db027b08ae67124a732c672144a078995d7c9ab308e df24c6d:records/logs/m14p2-p1/trial-terms-4.log:02d3e2a12382e5036c61d55f66167f8fa02aae0a11e4196a1c60029347d086c3 df24c6d:records/logs/m14p2-p1/trial-terms-5.log:fcbd5d48cc78a15de98f40391ee2baaed4dda69d5ac0cc095d162f9cbd2891fc df24c6d:records/logs/m14p2-p1/trial-terms.log:ff336aad82fb6c0ef1585df02a09fee0b5648fffd71bbfba1dafec52ea20274f df24c6d:records/logs/m14p2-p1/trial-vary.log:0ffd8a5ac4267f6cf812674a1c6f8cba7c24c2251cc597ba2c9489988e932866 ad69a36:specs/0075-calc-math-and-statistics.md:f0cc7425ffb70a86f9635600f84cdbaf662a8669ec6cb53f7c4833902c2ac754 ad69a36:ROADMAP.md:82cc6ab8ae8a29acc74c5555bc229c6ee5bcd34a6fe0d4cb1eeed3a0052399fe bf26eef:specs/0075-calc-math-and-statistics.md:feb31d1be08dce4a6f5b316ec71c93536b91ca22bbd67f8923be6264eeb18588 bf26eef:ROADMAP.md:ce69a5633750700b3c79c9acdcc0f6658b59cdb74c917b7c63ff3168af35647f 967b482:specs/0075-calc-math-and-statistics.md:4ea0072f680984b9a89521b60274fe8cd13db415f116f027d270d1a854e9ff60 c0e4771:specs/0075-calc-math-and-statistics.md:bcda173003a9a9589a158b6e1142f182a35b1d4ff50c7b8541b6d0bcd0b86b0e 6e89dd2:specs/0075-calc-math-and-statistics.md:1db467d71841a1761527cd7d39e697bfa23de32544b26b7ea098599910a17b4c 5451e8d:specs/0075-calc-math-and-statistics.md:76f8f1936385fefb5b7a51e2205623141e693035da255f5664a982e35b432910 3ef5a38:specs/0075-calc-math-and-statistics.md:cfa89e52d7acb2f3fc80a41e5fcd7b1d3f344cbcd17945de34c1c0e421f34462 2bdd189:specs/0075-calc-math-and-statistics.md:5a421b5623ec71bf71538d089f2873ade06e82fc43e82460cbd31c81feb4d266 54cd615:specs/0075-calc-math-and-statistics.md:39184f8535f21242c3479a4acce5f93c73c7037861847660c4798a37757d3278 a23162f:specs/0075-calc-math-and-statistics.md:a71265b402bf8e0a0b703b118234ae1c0c03801a3f7ba62e72380f14d5310db4"
readonly COAUTH="Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>"
readonly I686=i686-unknown-linux-musl
# emend-calc's 456 (records/logs/m14p2-p1/run-3.log) and 60 new; the tools' as there.
readonly TESTS="emend-calc:516:--lib calc-survey:150: ref-survey:31:"
readonly NEW_TESTS="eval::aggregate::tests::a_spread_of_numbers_far_from_0_keeps_its_digits eval::aggregate::tests::a_deviation_ends_where_its_variance_does eval::aggregate::tests::a_spread_over_a_column_of_every_row eval::aggregate::tests::stdeva_and_its_three_take_values_as_averagea eval::angles::tests::fisher_is_atanh_and_fisherinv_is_tanh eval::functions::tests::p2_argument_counts_written_here eval::numeric::tests::correl_of_very_large_and_very_small_numbers eval::numeric::tests::equal_xs_that_do_not_sum_exactly_are_div0 eval::numeric::tests::intercept_2_and_its_like_are_excels_recorded_answers eval::numeric::tests::pairs_too_far_apart_are_num eval::numeric::tests::p2_the_pairs_of_the_pages eval::numeric::tests::p2_pairs_none_too_few_and_no_variance eval::numeric::tests::pearson_and_correl_part_over_no_pair_alone eval::numeric::tests::steyx_at_three_pairs_and_on_a_line eval::numeric::tests::correl_of_1_3_4_and_2_6_1_is_0 eval::numeric::tests::steyx_of_large_whole_numbers_on_a_line_is_0 eval::numeric::tests::correl_of_decimals_without_a_covariance_is_0 eval::numeric::tests::a_covariance_of_numbers_more_than_10_30_apart_is_0 eval::numeric::tests::forecast_far_away_on_a_flat_line_is_the_mean eval::numeric::tests::forecast_further_from_the_first_x_than_the_largest_double eval::numeric::tests::slope_over_1_3_4_and_2_6_1_is_0 eval::numeric::tests::covariance_p_of_1_3_4_and_2_6_1_is_0 eval::numeric::tests::forecast_at_0_of_a_line_through_0_is_0 eval::numeric::tests::forecast_reads_x_first_and_its_limits eval::numeric::tests::p2_pairs_past_the_doubles_are_num eval::numeric::tests::p2_the_pairs_take_their_arguments_as_arrays eval::numeric::tests::a_covariance_or_a_slope_below_the_doubles_is_0_and_not_minus_0 eval::precise::tests::the_list_gives_the_nearest_double eval::precise::tests::the_statistics_give_one_checksum eval::precise::tests::geomean_fisher_and_fisherinv_give_one_checksum eval::precise::tests::small_whole_numbers_give_0_where_it_is_true_and_the_nearest_double eval::precise::tests::whole_numbers_cents_and_both_ends_of_the_doubles_give_the_nearest_double eval::precise::tests::a_true_0_over_decimals_is_0 eval::precise::tests::whole_numbers_on_a_line_leave_nothing eval::precise::tests::the_bound_of_an_error_is_the_one_worked eval::precise::tests::a_value_below_the_bound_of_its_error_is_0_and_one_above_it_stays eval::precise::tests::a_geometric_mean_gives_equal_numbers_back eval::precise::tests::a_correlation_halfway_between_two_doubles_rounds_to_the_even_one eval::statistics::tests::p2_the_examples_of_the_pages eval::statistics::tests::p2_numbers_are_taken_as_sum_takes_them eval::statistics::tests::geomean_and_harmean_refuse_0_and_below eval::statistics::tests::skew_and_kurt_at_their_least_counts eval::statistics::tests::p2_equal_numbers_have_no_spread eval::statistics::tests::p2_past_the_doubles_is_num eval::statistics::tests::trimmean_drops_an_even_count eval::statistics::tests::trimmean_percent_limits eval::statistics::tests::percentrank_in_between_and_outside eval::statistics::tests::percentrank_cuts_its_digits eval::statistics::tests::standardize_limits eval::statistics::tests::p2_a_result_of_0_is_never_minus_0 eval::statistics::tests::p2_first_error_in_argument_order eval::statistics::tests::trimmean_and_percentrank_take_their_array_as_an_array eval::statistics::tests::trimmean_is_the_double_nearest_the_mean eval::statistics::tests::trimmean_near_the_largest_double_is_a_number eval::statistics::tests::trimmean_keeps_a_small_number_beside_large_ones_that_cancel eval::statistics::tests::kurt_near_0_keeps_the_digits_it_had eval::statistics::tests::kurt_of_six_2_and_two_6_is_0 recalc::tests::the_two_faults_of_0_4_0_are_mended_in_recalculate recalc::tests::p2_each_of_the_23_is_computed_and_written recalc::tests::p2_each_argument_feeds_its_call"
# The 31 of part 1, as `--whole` names them.
readonly NEWER="_XLFN.IFS _XLFN.IFNA _XLFN.XOR _XLFN.SWITCH _XLFN.CONCAT _XLFN.TEXTJOIN _XLFN.NUMBERVALUE _XLFN.UNICHAR _XLFN.UNICODE _XLFN.MAXIFS _XLFN.MINIFS _XLFN.XLOOKUP _XLFN.XMATCH _XLFN.ISFORMULA _XLFN.STDEV.S _XLFN.STDEV.P _XLFN.VAR.S _XLFN.VAR.P _XLFN.MODE.SNGL _XLFN.PERCENTILE.INC _XLFN.QUARTILE.INC _XLFN.RANK.EQ _XLFN.RANK.AVG _XLFN.COVARIANCE.P _XLFN.COVARIANCE.S _XLFN.CEILING.MATH _XLFN.FLOOR.MATH _XLFN.ISOWEEKNUM _XLFN.DAYS NETWORKDAYS.INTL WORKDAY.INTL"
# The 24 of P1, and the 23 of this phase.
readonly P1="SIN COS TAN ASIN ACOS ATAN ATAN2 SINH COSH TANH ASINH ACOSH ATANH DEGREES RADIANS SQRTPI EVEN ODD FACT COMBIN PERMUT QUOTIENT GCD LCM"
readonly P2="AVEDEV DEVSQ GEOMEAN HARMEAN TRIMMEAN STDEVA STDEVPA VARA VARPA COVAR PEARSON RSQ STEYX FORECAST SKEW KURT PERCENTRANK STANDARDIZE FISHER FISHERINV SUMX2MY2 SUMX2PY2 SUMXMY2"
# records/size-m13p2-2026-12-26-531c777.md.
readonly BUDGET=420120
# records/logs/m12p4-p3/run.log line 2621 gives its sha256.
readonly BASE=$BUILD/m12p4-p3/logged/whole.txt
readonly BASE_SHA=790b2c0dbb2a41b066b1b5501c0607d85548aaec0098824ed0bf37a1800fef82
# The class added since that output.
readonly KEYS=lookup_not_computed
# records/logs/m14p1-p4/run.log line 3088: recalculate not linked, linked;
# the bytes a directory alone can move (specs/0073 ruling D 3).
readonly SIZE_EVAL=353152 SIZE_RECALC=488320 SIZE_LIMIT=48
readonly CONSUMERS=records/logs/m13p2-p2/consumers.sh
# The older case files: lines and refused.
readonly OLDER="0068:432:0 0069:301:14 0070:145:9 0074:373:11"
if [ "$MODE" = rows ]; then LANES="changes1 changes2 changes3 changes4 changes5"; else LANES="gate privacy tests changes1 changes2 changes3 changes4 changes5 corpus older size reference"; fi; readonly LANES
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
  if [ "$MODE" != rows ]; then
    SHOW="git ls-remote origin refs/heads/main | cut -f1"
    run "$W/remote" bash -c 'git ls-remote origin refs/heads/main | cut -f1'
    check "origin's main is ${PUSHED:0:7}: nothing is pushed" same "$(cat "$W/remote")" "$PUSHED"
  else note "the mode rows reads no remote"; fi
  for e in $CHAIN; do
    c=${e%%:*}; files=${e#*:}; n=$((n + 1))
    check "$c holds exactly its files, $(echo "$files" | tr ',' ' ')" same "$(names_of "$c")" "$files"
    check "$c follows ${prev:0:7}" same "$(git rev-parse "$c^@")" "$(git rev-parse "$prev")"
    check "$c's message is ASCII with one trailer, the Co-Authored-By line" message_ok "$(git log -1 --format=%B "$c")"
    prev=$c
  done
  control "a planted message with a Claude-Session line fails" not message_ok "$(printf 'x\n\n%s\nClaude-Session: y\n' "$COAUTH")"
  check "the last of the $n is the argument" same "$(git rev-parse "$prev")" "$CODE"
  check "nothing but the spec differs between the code commit $CODE_AT and the argument" same "$(git diff --name-only "$CODE_AT" "$CODE" | grep -v -x -F "$SPEC")" ""
  for e in $SHAS; do
    IFS=: read -r c p f <<<"$e"
    check "$p at $c has planning's sha256 ${f:0:8}..." same "$(git show "$c:$p" | sha256sum | cut -d' ' -f1)" "$f"
  done
  for f in $(git diff --name-only "$PUSHED" "$CODE"); do
    git show "$CODE:$f" >"$W/blob"; check "$f is ASCII" plain_ascii "$W/blob"
  done
  printf 'x \342\200\224 y\n' >"$RUN/ctl/dash"; control "a planted U+2014 fails" not plain_ascii "$RUN/ctl/dash"
  check "recalc.rs, recalc/book.rs, graph.rs, eval/whole.rs and eval/math.rs do not change in P2" git diff --quiet "$CODE_BEFORE" "$CODE_AT" -- "$C/recalc.rs" "$C/recalc/book.rs" "$C/graph.rs" "$C/eval/whole.rs" "$C/eval/math.rs"
  control "eval/aggregate.rs does" not git diff --quiet "$CODE_BEFORE" "$CODE_AT" -- "$C/eval/aggregate.rs"
  echo "\$ git diff $CODE_BEFORE $CODE_AT -- $C/eval/precise.rs | grep '^-'"; git diff "$CODE_BEFORE" "$CODE_AT" -- "$C/eval/precise.rs" | grep '^-' | tee "$W/precise-less"
  check "no line of code of P1's precise.rs is gone: comments alone" same "$(sed 1d "$W/precise-less" | grep -c -v -E '^- *//')" 0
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
    for t in $NEW_TESTS; do check "$tgt ran $t" grep -q -x -F "test $t ... ok" "$W/test-emend-calc-$tgt"; done
  done
  printf 'test result: ok. 5 passed; 0 failed\ntest result: FAILED. 1 passed; 1 failed\n' >"$RUN/ctl/tests"
  control "a planted failure is seen, and its line not counted as passed" same "$(passed "$RUN/ctl/tests"):$(clean_tests "$RUN/ctl/tests" && echo clean || echo failed)" 5:failed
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

changes() { # <1 to 5>: every fifth row, the counts in the last
  note "## each rule changed, one at a time, in a copy of the tree: rows $1, $(($1 + 5)) and on"
  local k=$1 d=$RUN/changes-$1 f n=0 tried=0 name t mode; f=$d/$C
  mkdir "$d"; git archive "$CODE" | tar -x -C "$d"; cp -r "$f" "$RUN/src-kept-$k"
  attempt() { # <name> <test> <target>
    diff -r "$RUN/src-kept-$k" "$f"; tried=$((tried + 1))
    echo "\$ (cd <run>/changes-$k && cargo test --locked --target $3 -p emend-calc --lib${4:+ $2 -- --exact})  # $n: $1"
    (cd "$d" && CARGO_TARGET_DIR=$RUN/t-changes-$k cargo test --locked --target "$3" -p emend-calc --lib ${4:+"$2" -- --exact}) >"$W/change-$k" 2>&1; RC=$?
    grep -E '^test .* \.\.\. FAILED$|^test result|^error|^wrong counts' "$W/change-$k"
    control "$n: without $1, $2 fails, $3" same "$RC:$(grep -c -x -F "test $2 ... FAILED" "$W/change-$k")" 101:1
  }
  restore() { rm -rf "${f:?}"; cp -r "$RUN/src-kept-$k" "$f"; }
  while IFS=$'\t' read -r name _ _ _ t; do
    n=$((n + 1)); [ $((n % 5)) = $((k % 5)) ] || continue
    if python3 -I "$RUN/remove.py" "$RUN/changes.tsv" "$n" "$f"; then
      attempt "$name" "$t" x86_64-unknown-linux-gnu
      attempt "$name" "$t" $I686 named
    else check "$n: $name: the text is found once" false; fi
    restore
  done <"$RUN/changes.tsv"
  if [ "$k" = 5 ]; then
    for mode in fewest:1 fewest:-1 most:1 most:-1; do
      n="counts $mode"
      python3 -I "$RUN/counts.py" "$mode" "$f" "$P2" || { check "$n: the 23 counts are moved" false; continue; }
      attempt "each ${mode%:*} of the 23 as written, moved by ${mode#*:}," eval::functions::tests::p2_argument_counts_written_here x86_64-unknown-linux-gnu
      control "its message names each of the 23" same "$(grep '^wrong counts' "$W/change-$k" | grep -o '<[^>]*>' | sort -u | wc -l)" 23
      restore
    done
  fi
  note "changes tried in this lane: $tried"
  (cd "$d" && CARGO_TARGET_DIR=$RUN/t-changes-$k cargo test --locked --target x86_64-unknown-linux-gnu -p emend-calc --lib) >"$W/change-$k" 2>&1; RC=$?
  check "the copy with nothing changed passes" same "$RC:$(passed "$W/change-$k")" "0:516"
  rm -rf "$d" "$RUN/src-kept-$k"
}
lane_changes1() { changes 1; }
lane_changes2() { changes 2; }
lane_changes3() { changes 3; }
lane_changes4() { changes 4; }
lane_changes5() { changes 5; }

write_changes() {
  cat >"$RUN/changes.tsv" <<'ROWS'
the first number taken away	eval/precise.rs	Pair::sum(x, -first).scale(a)	Pair::new(x).scale(a)	eval::numeric::tests::equal_xs_that_do_not_sum_exactly_are_div0
the power of 2 of the widest distance	eval/precise.rs	let k = ((wide.to_bits() >> 52) as i32 - 1023).max(-1022);	let k = ((wide.to_bits() >> 52) as i32 - 1023).clamp(0, 0);	eval::numeric::tests::correl_of_very_large_and_very_small_numbers
equal ys in FORECAST	eval/precise.rs	    if y.equal {\n        return y.first;\n    }\n	 	eval::numeric::tests::forecast_reads_x_first_and_its_limits
two steps down to the list	eval/precise.rs	(power_of_two(-(k / 2)), power_of_two(-(k - k / 2)));\n        let mut	(power_of_two(-k), 1.0);\n        let mut	eval::precise::tests::the_statistics_give_one_checksum
the second double of the mean	eval/precise.rs	*d = d.mul(count).sub(sum);	*d = d.mul(count).sub(Pair::new(sum.0));	eval::precise::tests::the_list_gives_the_nearest_double
equal numbers	eval/precise.rs	equal: wide == 0.0,	equal: false,	eval::numeric::tests::equal_xs_that_do_not_sum_exactly_are_div0
the first number of a mean	eval/precise.rs	raised(self.start().add(self.sum.div(self.count())), self.k)	raised(self.sum.div(self.count()), self.k)	eval::precise::tests::the_list_gives_the_nearest_double
the first number over the power of 2	eval/precise.rs	Pair::new(self.first).scale(a).scale(b)	Pair::new(self.first)	eval::precise::tests::the_list_gives_the_nearest_double
a covariance over the count's square	eval/precise.rs	    let over = x.count().mul(x.count()).mul(Pair::new(count));	    let over = x.count().mul(Pair::new(count));	eval::precise::tests::the_list_gives_the_nearest_double
a deviation over the count's square	eval/precise.rs	let over = self.count().mul(self.count()).mul(Pair::new(count));	let over = self.count().mul(Pair::new(count));	eval::precise::tests::the_list_gives_the_nearest_double
AVEDEV over the count's square	eval/precise.rs	sum.div(self.count().mul(self.count()))	sum.div(self.count())	eval::precise::tests::the_list_gives_the_nearest_double
a variance of 0 in a deviation	eval/precise.rs	variance == 0.0 || variance.is_infinite()	variance.is_infinite()	eval::aggregate::tests::a_deviation_ends_where_its_variance_does
an infinite variance in a deviation	eval/precise.rs	variance == 0.0 || variance.is_infinite()	variance == 0.0	eval::aggregate::tests::a_deviation_ends_where_its_variance_does
a deviation's own rounding	eval/precise.rs	raised(self.with(self).value.div(over).sqrt(), self.k)	{\n            let _ = over;\n            variance.sqrt()\n        }	eval::precise::tests::the_list_gives_the_nearest_double
the size of a distance in AVEDEV	eval/precise.rs	if d.0 < 0.0 { d.scale(-1.0) } else { d }	d	eval::precise::tests::the_list_gives_the_nearest_double
SKEW's n	eval/precise.rs	            .mul(n)\n            .div(one.mul(two))	            .div(one.mul(two))	eval::precise::tests::the_list_gives_the_nearest_double
SKEW's second double of the deviation	eval/precise.rs	variance.mul(variance.sqrt())	Pair::new(variance.mul(variance.sqrt()).double())	eval::precise::tests::the_list_gives_the_nearest_double
KURT's n + 1	eval/precise.rs	less(-1.0)	less(0.0)	eval::precise::tests::the_list_gives_the_nearest_double
KURT's last term	eval/precise.rs	                    .mul(Held::exact(Pair::new(3.0))),\n	                    .mul(Held::exact(Pair::new(2.0))),\n	eval::precise::tests::the_list_gives_the_nearest_double
SLOPE by the power of 2 of both lists	eval/precise.rs	y.k - x.k)\n	y.k)\n	eval::precise::tests::the_statistics_give_one_checksum
a covariance by the power of 2 of both lists	eval/precise.rs	x.k + y.k)	2 * x.k)	eval::precise::tests::the_statistics_give_one_checksum
STEYX's count less 2	eval/precise.rs	.mul(n.sub(Pair::new(2.0)));	.mul(n.sub(Pair::new(1.0)));	eval::numeric::tests::steyx_at_three_pairs_and_on_a_line
STEYX's power of 2	eval/precise.rs	.sqrt(), y.k)	.sqrt(), x.k)	eval::precise::tests::the_list_gives_the_nearest_double
a root of 0 or below	eval/precise.rs	if self.0 <= 0.0 {\n            return Pair::new(0.0);\n        }\n	 	eval::numeric::tests::steyx_at_three_pairs_and_on_a_line
FORECAST's exact distance	eval/precise.rs	Pair::sum(at, -x.first)	Pair::new(at - x.first)	eval::precise::tests::the_statistics_give_one_checksum
FORECAST's distance past the doubles	eval/precise.rs	if (at - x.first).is_finite() {	if true {	eval::numeric::tests::forecast_further_from_the_first_x_than_the_largest_double
FORECAST's two steps down	eval/precise.rs	(power_of_two(-(x.k / 2)), power_of_two(-(x.k - x.k / 2)))	(power_of_two(-x.k), 1.0)	eval::precise::tests::the_statistics_give_one_checksum
a subnormal number in GEOMEAN	eval/precise.rs	if x < f64::MIN_POSITIVE {\n            (x * power_of_two(54), 54)	if x < 0.0 {\n            (x * power_of_two(54), 54)	eval::precise::tests::geomean_fisher_and_fisherinv_give_one_checksum
GEOMEAN's step back below 2	eval/precise.rs	if self.m.0 >= 2.0 {	if self.m.0 == f64::INFINITY {	eval::precise::tests::a_geometric_mean_gives_equal_numbers_back
GEOMEAN's rest of the power of 2	eval/precise.rs	self.e.rem_euclid(self.count)	0	eval::precise::tests::geomean_fisher_and_fisherinv_give_one_checksum
GEOMEAN's second double of the logarithm	eval/precise.rs	raised(p.add(p.scale(l.1)), whole	raised(p, whole	eval::precise::tests::geomean_fisher_and_fisherinv_give_one_checksum
TRIMMEAN's size of a number below 0	eval/precise.rs	|size, x| size.max(x.abs())	|size, x| size.max(*x)	eval::precise::tests::the_statistics_give_one_checksum
the standard library's exponential in GEOMEAN	eval/precise.rs	let (p, k) = exponential(l.0);	let (p, k) = (Pair::new(l.0.exp()), 0);	eval::precise::tests::geomean_fisher_and_fisherinv_give_one_checksum
RSQ rounded once	eval/precise.rs	    across\n        .div(x.with(x).value)\n        .mul(across.div(y.with(y).value))\n        .double()	    let r = across.div(x.with(x).value.sqrt().mul(y.with(y).value.sqrt())).double();\n    r * r	eval::precise::tests::the_list_gives_the_nearest_double
CORREL's two roots	eval/precise.rs	x.with(x).value.sqrt().mul(y.with(y).value.sqrt())	x.with(x).value.mul(y.with(y).value).sqrt()	eval::precise::tests::a_correlation_halfway_between_two_doubles_rounds_to_the_even_one
FORECAST's distance from the mean of the xs	eval/precise.rs	from.mul(n).sub(sum(x));	from.mul(n);	eval::precise::tests::the_list_gives_the_nearest_double
TRIMMEAN's mean by pairs	eval/precise.rs	sum.add(Pair::new(x * scale))	Pair::new(sum.0 + x * scale)	eval::statistics::tests::trimmean_is_the_double_nearest_the_mean
TRIMMEAN's step down near the top	eval/precise.rs	900.. => 100,	2000.. => 100,	eval::statistics::tests::trimmean_near_the_largest_double_is_a_number
TRIMMEAN's step up near the bottom	eval/precise.rs	..=-900 => -100,	..=-2000 => -100,	eval::precise::tests::whole_numbers_cents_and_both_ends_of_the_doubles_give_the_nearest_double
TRIMMEAN's step no larger than it must be	eval/precise.rs	900.. => 100,	900.. => 1000,	eval::statistics::tests::trimmean_keeps_a_small_number_beside_large_ones_that_cancel
a covariance below its bound	eval/precise.rs	raised(x.with(y).or_0().div(over)	raised(x.with(y).value.div(over)	eval::precise::tests::a_true_0_over_decimals_is_0
CORREL below its bound	eval/precise.rs	x.with(y).or_0().div(spreads)	x.with(y).value.div(spreads)	eval::numeric::tests::correl_of_decimals_without_a_covariance_is_0
SLOPE below its bound	eval/precise.rs	raised(x.with(y).or_0().div(x.with(x).value)	raised(x.with(y).value.div(x.with(x).value)	eval::precise::tests::a_true_0_over_decimals_is_0
RSQ below its bound	eval/precise.rs	let across = x.with(y).or_0();	let across = x.with(y).value;	eval::precise::tests::a_true_0_over_decimals_is_0
SKEW below its bound	eval/precise.rs	        cubes\n            .or_0()\n	        cubes\n            .value\n	eval::precise::tests::a_true_0_over_decimals_is_0
KURT below its bound	eval/precise.rs	            .sub(\n                squares\n                    .mul(Held::exact(less(1.0)))\n                    .mul(Held::exact(Pair::new(3.0))),\n            )\n            .or_0()\n	            .sub(\n                squares\n                    .mul(Held::exact(less(1.0)))\n                    .mul(Held::exact(Pair::new(3.0))),\n            )\n            .value\n	eval::statistics::tests::kurt_of_six_2_and_two_6_is_0
the order of KURT's products	eval/precise.rs	            .sub(\n                squares\n                    .mul(Held::exact(less(1.0)))\n                    .mul(Held::exact(Pair::new(3.0))),\n            )\n	            .sub(squares.mul(Held::exact(less(1.0).mul(Pair::new(3.0)))))\n	eval::statistics::tests::kurt_near_0_keeps_the_digits_it_had
STEYX below its bound	eval/precise.rs	left.or_0()	left.value	eval::numeric::tests::steyx_of_large_whole_numbers_on_a_line_is_0
FORECAST's slope below its bound	eval/precise.rs	x.with(y).or_exact_0().mul(from)	x.with(y).mul(from)	eval::numeric::tests::forecast_far_away_on_a_flat_line_is_the_mean
FORECAST below its bound	eval/precise.rs	above.or_0()	above.value	eval::precise::tests::a_true_0_over_decimals_is_0
the error of an addition	eval/precise.rs	const OFF_ADD: f64 = 4.0 *	const OFF_ADD: f64 = 3.0 *	eval::precise::tests::the_bound_of_an_error_is_the_one_worked
the error of a product	eval/precise.rs	const OFF_MUL: f64 = 9.0 *	const OFF_MUL: f64 = 8.0 *	eval::precise::tests::the_bound_of_an_error_is_the_one_worked
the size of a bound	eval/precise.rs	const OFF_ADD: f64 = 4.0 *	const OFF_ADD: f64 = 4e6 *	eval::precise::tests::a_value_below_the_bound_of_its_error_is_0_and_one_above_it_stays
the errors a product's operands bring	eval/precise.rs	self.off * o.size()\n                + self.size() * o.off\n                + self.off * o.off\n                + OFF_MUL	OFF_MUL	eval::precise::tests::the_bound_of_an_error_is_the_one_worked
the errors a sum's operands bring	eval/precise.rs	self.off + o.off + OFF_ADD	self.off.max(o.off) + OFF_ADD	eval::precise::tests::the_bound_of_an_error_is_the_one_worked
the error of a list's sum	eval/precise.rs	self.from_mean.len() as f64 * OFF_ADD * self.sizes	0.0 * OFF_ADD * self.sizes	eval::precise::tests::the_bound_of_an_error_is_the_one_worked
a distance's own error	eval/precise.rs	(OFF_MUL + OFF_ADD) * (size + sum) + OFF_ADD * sum	0.0 * (size + sum)	eval::precise::tests::the_bound_of_an_error_is_the_one_worked
the product of two errors	eval/precise.rs	                + self.off * o.off\n	 	eval::precise::tests::the_bound_of_an_error_is_the_one_worked
a value past the doubles and its bound	eval/precise.rs	self.size().is_finite() && self.size() <=	self.size() <=	eval::precise::tests::the_bound_of_an_error_is_the_one_worked
the error of a list's sum in SKEW and KURT	eval/precise.rs	off: held.off + self.sum_off(),	off: held.off,	eval::precise::tests::the_bound_of_an_error_is_the_one_worked
a 0 below its bound, exact for more work	eval/precise.rs	return Held::exact(Pair::new(0.0));	return Held {\n                value: Pair::new(0.0),\n                off: self.off,\n            };	eval::precise::tests::the_bound_of_an_error_is_the_one_worked
the numbers kept for a spread	eval/aggregate.rs	if self.kind.of_spread() {	if false {	eval::aggregate::tests::a_spread_of_numbers_far_from_0_keeps_its_digits
STDEVA apart from its other form	eval/aggregate.rs	Function::StdevA => over_a(args, at, cells, Kind::Stdev)?	Function::StdevA => over_a(args, at, cells, Kind::StdevP)?	eval::aggregate::tests::stdeva_and_its_three_take_values_as_averagea
STDEVA's texts as 0	eval/aggregate.rs	Function::StdevA => over_a(args, at, cells, Kind::Stdev)?	Function::StdevA => over(args, at, cells, Kind::Stdev)?	eval::aggregate::tests::stdeva_and_its_three_take_values_as_averagea
STDEVPA apart from its other form	eval/aggregate.rs	Function::StdevPA => over_a(args, at, cells, Kind::StdevP)?	Function::StdevPA => over_a(args, at, cells, Kind::Stdev)?	eval::aggregate::tests::stdeva_and_its_three_take_values_as_averagea
STDEVPA's texts as 0	eval/aggregate.rs	Function::StdevPA => over_a(args, at, cells, Kind::StdevP)?	Function::StdevPA => over(args, at, cells, Kind::StdevP)?	eval::aggregate::tests::stdeva_and_its_three_take_values_as_averagea
VARA apart from its other form	eval/aggregate.rs	Function::VarA => over_a(args, at, cells, Kind::Var)?	Function::VarA => over_a(args, at, cells, Kind::VarP)?	eval::aggregate::tests::stdeva_and_its_three_take_values_as_averagea
VARA's texts as 0	eval/aggregate.rs	Function::VarA => over_a(args, at, cells, Kind::Var)?	Function::VarA => over(args, at, cells, Kind::Var)?	eval::aggregate::tests::stdeva_and_its_three_take_values_as_averagea
VARPA apart from its other form	eval/aggregate.rs	Function::VarPA => over_a(args, at, cells, Kind::VarP)?	Function::VarPA => over_a(args, at, cells, Kind::Var)?	eval::aggregate::tests::stdeva_and_its_three_take_values_as_averagea
VARPA's texts as 0	eval/aggregate.rs	Function::VarPA => over_a(args, at, cells, Kind::VarP)?	Function::VarPA => over(args, at, cells, Kind::VarP)?	eval::aggregate::tests::stdeva_and_its_three_take_values_as_averagea
a sample of one	eval/aggregate.rs	Kind::Stdev | Kind::Var if self.count < 2	Kind::Stdev | Kind::Var if self.count < 1	eval::aggregate::tests::stdeva_and_its_three_take_values_as_averagea
a population of none	eval/aggregate.rs	Kind::StdevP | Kind::VarP if self.count == 0 => div0,\n	 	eval::aggregate::tests::stdeva_and_its_three_take_values_as_averagea
SUBTOTAL 7 and 10 over one less	eval/aggregate.rs	Kind::Stdev => list.deviation(n - 1.0)	Kind::Stdev => list.deviation(n)	eval::aggregate::tests::a_spread_of_numbers_far_from_0_keeps_its_digits
PEARSON over no pair	eval/numeric.rs	matches!(f, Function::Pearson | Function::Rsq) {	matches!(f, Function::Rsq) {	eval::numeric::tests::pearson_and_correl_part_over_no_pair_alone
RSQ over no pair	eval/numeric.rs	matches!(f, Function::Pearson | Function::Rsq) {	matches!(f, Function::Pearson) {	eval::numeric::tests::p2_pairs_none_too_few_and_no_variance
CORREL over no pair	eval/numeric.rs	if pairs.is_empty() && matches!(f, Function::Pearson	if pairs.is_empty() && matches!(f, Function::Correl | Function::Pearson	eval::numeric::tests::pearson_and_correl_part_over_no_pair_alone
STEYX over two pairs	eval/numeric.rs	pairs.len() < 3	pairs.len() < 2	eval::numeric::tests::p2_pairs_none_too_few_and_no_variance
STEYX at three pairs	eval/numeric.rs	pairs.len() < 3	pairs.len() < 4	eval::numeric::tests::steyx_at_three_pairs_and_on_a_line
PEARSON's equal ys	eval/numeric.rs	Function::Correl | Function::Pearson | Function::Rsq);	Function::Correl | Function::Rsq);	eval::numeric::tests::p2_pairs_none_too_few_and_no_variance
RSQ's equal ys	eval/numeric.rs	Function::Correl | Function::Pearson | Function::Rsq);	Function::Correl | Function::Pearson);	eval::numeric::tests::p2_pairs_none_too_few_and_no_variance
STEYX's equal ys	eval/numeric.rs	Function::Correl | Function::Pearson | Function::Rsq);	Function::Correl | Function::Pearson | Function::Rsq | Function::Steyx);	eval::numeric::tests::p2_pairs_none_too_few_and_no_variance
INTERCEPT's last step in plain doubles	eval/numeric.rs	y.mean() - precise::slope(&x, &y) * x.mean()	precise::line_at(0.0, &x, &y)	eval::numeric::tests::intercept_2_and_its_like_are_excels_recorded_answers
pairs too wide	eval/numeric.rs	Some((List::new(&xs)?, List::new(&ys)?))	Some((List::new(&xs)?, List::new(&ys).or_else(|| List::new(&[]))?))	eval::numeric::tests::p2_pairs_past_the_doubles_are_num
FORECAST's x read first	eval/numeric.rs	    let to = match number(&x, at, cells)? {\n        Ok(to) => to,\n        Err(e) => return Ok(Value::Error(e)),\n    };\n    let pairs = match pairs(args, cells)? {\n        Ok(pairs) => pairs,\n        Err(e) => return Ok(Value::Error(e)),\n    };\n	    let pairs = match pairs(args, cells)? {\n        Ok(pairs) => pairs,\n        Err(e) => return Ok(Value::Error(e)),\n    };\n    let to = match number(&x, at, cells)? {\n        Ok(to) => to,\n        Err(e) => return Ok(Value::Error(e)),\n    };\n	eval::numeric::tests::forecast_reads_x_first_and_its_limits
FORECAST over no pair	eval/numeric.rs	    if pairs.is_empty() {\n        return Ok(Value::Error(ErrorValue::NA));\n    }\n	 	eval::numeric::tests::forecast_reads_x_first_and_its_limits
FORECAST's equal xs	eval/numeric.rs	    if x.equal() {\n        return Ok(Value::Error(ErrorValue::Div0));\n    }\n	 	eval::numeric::tests::forecast_reads_x_first_and_its_limits
FORECAST's pairs too wide	eval/numeric.rs	    let Some((x, y)) = lists(&pairs) else {\n        return Ok(Value::Error(ErrorValue::Num));\n    };\n    if x.equal() {	    let Some((x, y)) = lists(&pairs) else {\n        return Ok(Value::Error(ErrorValue::Div0));\n    };\n    if x.equal() {	eval::numeric::tests::p2_pairs_past_the_doubles_are_num
which list of SUMX2MY2 is first	eval/numeric.rs	for (b, a) in pairs	for (a, b) in pairs	eval::numeric::tests::p2_the_pairs_of_the_pages
SUMX2MY2's sign	eval/numeric.rs	a * a - b * b	a * a + b * b	eval::numeric::tests::p2_the_pairs_of_the_pages
SUMX2PY2's sign	eval/numeric.rs	a * a + b * b	a * a - b * b	eval::numeric::tests::p2_the_pairs_of_the_pages
SUMXMY2's sign	eval/numeric.rs	_ => (a - b) * (a - b)	_ => (a + b) * (a + b)	eval::numeric::tests::p2_the_pairs_of_the_pages
a square past the doubles	eval/numeric.rs	Ok(Value::number(sum))	Ok(Value::Number(sum))	eval::numeric::tests::p2_pairs_past_the_doubles_are_num
a covariance's -0	eval/numeric.rs	precise::covariance(&x, &y, over) + 0.0	precise::covariance(&x, &y, over)	eval::numeric::tests::a_covariance_or_a_slope_below_the_doubles_is_0_and_not_minus_0
SLOPE's -0	eval/numeric.rs	Value::number(result + 0.0)	Value::number(result)	eval::numeric::tests::a_covariance_or_a_slope_below_the_doubles_is_0_and_not_minus_0
FORECAST's -0	eval/numeric.rs	line_at(to, &x, &y) + 0.0	line_at(to, &x, &y)	eval::numeric::tests::forecast_reads_x_first_and_its_limits
TRIMMEAN's -0	eval/statistics.rs	plain_mean(kept) + 0.0	plain_mean(kept)	eval::statistics::tests::p2_a_result_of_0_is_never_minus_0
two steps down to a mean's first number	eval/precise.rs	            power_of_two(-(self.k / 2)),\n            power_of_two(-(self.k - self.k / 2)),	            power_of_two(-self.k),\n            1.0,	eval::precise::tests::the_statistics_give_one_checksum
SKEW of two	eval/statistics.rs	Function::Skew => 3	Function::Skew => 2	eval::statistics::tests::skew_and_kurt_at_their_least_counts
SKEW of three	eval/statistics.rs	Function::Skew => 3	Function::Skew => 4	eval::statistics::tests::skew_and_kurt_at_their_least_counts
KURT of three	eval/statistics.rs	Function::Kurt => 4	Function::Kurt => 3	eval::statistics::tests::skew_and_kurt_at_their_least_counts
KURT of four	eval/statistics.rs	Function::Kurt => 4	Function::Kurt => 5	eval::statistics::tests::skew_and_kurt_at_their_least_counts
the error of no number in AVEDEV and DEVSQ	eval/statistics.rs	if fewest == 1 {\n            ErrorValue::Num	if fewest == 1 {\n            ErrorValue::Div0	eval::statistics::tests::p2_numbers_are_taken_as_sum_takes_them
the error of too few in SKEW and KURT	eval/statistics.rs	            ErrorValue::Num\n        } else {\n            ErrorValue::Div0	            ErrorValue::Num\n        } else {\n            ErrorValue::Num	eval::statistics::tests::skew_and_kurt_at_their_least_counts
SKEW and KURT of equal numbers	eval/statistics.rs	if fewest > 1 && list.equal()	if fewest > 9 && list.equal()	eval::statistics::tests::p2_equal_numbers_have_no_spread
AVEDEV and DEVSQ of equal numbers	eval/statistics.rs	if fewest > 1 && list.equal()	if list.equal()	eval::statistics::tests::p2_equal_numbers_have_no_spread
one list too wide	eval/statistics.rs	let Some(list) = List::new(numbers) else {\n        return Value::Error(ErrorValue::Num);	let Some(list) = List::new(numbers) else {\n        return Value::Error(ErrorValue::Div0);	eval::statistics::tests::p2_past_the_doubles_is_num
a number of 0 in GEOMEAN and HARMEAN	eval/statistics.rs	if n <= 0.0 {	if n < 0.0 {	eval::statistics::tests::geomean_and_harmean_refuse_0_and_below
a number below 0 in GEOMEAN and HARMEAN	eval/statistics.rs	if n <= 0.0 {	if n == 0.0 {	eval::statistics::tests::geomean_and_harmean_refuse_0_and_below
an error before a number below 0	eval/statistics.rs	        Some(e) => Value::Error(e),\n        None if outside || count == 0 ||	        _ if outside => Value::Error(ErrorValue::Num),\n        Some(e) => Value::Error(e),\n        None if count == 0 ||	eval::statistics::tests::geomean_and_harmean_refuse_0_and_below
GEOMEAN and HARMEAN of no number	eval/statistics.rs	outside || count == 0 ||	outside ||	eval::statistics::tests::p2_numbers_are_taken_as_sum_takes_them
1 over a number past the doubles	eval/statistics.rs	 || over == f64::INFINITY	 	eval::statistics::tests::geomean_and_harmean_refuse_0_and_below
TRIMMEAN over no number	eval/statistics.rs	if list.is_empty() || !(0.0..1.0)	if !(0.0..1.0)	eval::statistics::tests::trimmean_percent_limits
a percent of 1	eval/statistics.rs	(0.0..1.0).contains	(0.0..=1.0).contains	eval::statistics::tests::trimmean_percent_limits
a percent below 0	eval/statistics.rs	(0.0..1.0).contains	(-1.0..1.0).contains	eval::statistics::tests::trimmean_percent_limits
the order of the numbers in TRIMMEAN	eval/statistics.rs	list.sort_by(f64::total_cmp);\n    let half = (	let half = (	eval::statistics::tests::trimmean_drops_an_even_count
TRIMMEAN's 15-digit count	eval/statistics.rs	math::fifteen(list.len() as f64 * percent)	(list.len() as f64 * percent)	eval::statistics::tests::trimmean_drops_an_even_count
an even count dropped	eval/statistics.rs	(math::fifteen(list.len() as f64 * percent) / 2.0) as usize	(math::fifteen(list.len() as f64 * percent) / 2.0).ceil() as usize	eval::statistics::tests::trimmean_drops_an_even_count
one or two numbers stay	eval/statistics.rs	let half = half.min((list.len() - 1) / 2);	 	eval::statistics::tests::trimmean_percent_limits
STANDARDIZE's -0	eval/statistics.rs	/ deviation + 0.0	/ deviation	eval::statistics::tests::p2_a_result_of_0_is_never_minus_0
a deviation below 0	eval/statistics.rs	if deviation > 0.0 =>	if deviation != 0.0 =>	eval::statistics::tests::standardize_limits
PERCENTRANK over no number	eval/statistics.rs	if list.is_empty() || places < 1.0	if places < 1.0	eval::statistics::tests::percentrank_in_between_and_outside
a significance below 1	eval/statistics.rs	if list.is_empty() || places < 1.0	if list.is_empty() || places < 0.0	eval::statistics::tests::percentrank_cuts_its_digits
the significance's fraction	eval/statistics.rs	Ok(places) => places.trunc(),	Ok(places) => places.ceil(),	eval::statistics::tests::percentrank_cuts_its_digits
three places when not given	eval/statistics.rs	None => 3.0	None => 2.0	eval::statistics::tests::percentrank_in_between_and_outside
the array's one number	eval/statistics.rs	if all == 0 {	if all == 9 {	eval::statistics::tests::percentrank_in_between_and_outside
the lower neighbour	eval/statistics.rs	filter(|&n| n < x).reduce(f64::max)	filter(|&n| n < x).reduce(f64::min)	eval::statistics::tests::percentrank_in_between_and_outside
the upper neighbour	eval/statistics.rs	filter(|&n| n > x).reduce(f64::min)	filter(|&n| n > x).reduce(f64::max)	eval::statistics::tests::percentrank_in_between_and_outside
neighbours too far apart	eval/statistics.rs	    if !(high - low).is_finite() {\n        return Value::Error(ErrorValue::Num);\n    }\n	 	eval::statistics::tests::percentrank_in_between_and_outside
the first of equal numbers	eval/statistics.rs	let first = below(low) as f64;	let first = to_x as f64 - 1.0;	eval::statistics::tests::percentrank_in_between_and_outside
a rank on a number cut in whole numbers	eval/statistics.rs	    figures as f64 / scale as f64	    let _ = (figures, scale);\n    let ten = 10f64.powi(places as i32);\n    (part as f64 / all as f64 * ten).floor() / ten	eval::statistics::tests::percentrank_cuts_its_digits
a rank on a number cut and not rounded	eval/statistics.rs	    figures as f64 / scale as f64	    if left * 2 >= all {\n        figures += 1;\n    }\n    figures as f64 / scale as f64	eval::statistics::tests::percentrank_cuts_its_digits
a rank between two cut and not rounded	eval/statistics.rs	decimal_round(rank, places, Mode::Down)	decimal_round(rank, places, Mode::HalfAway)	eval::statistics::tests::percentrank_cuts_its_digits
the 15-digit rank between two	eval/statistics.rs	decimal_round(rank, places, Mode::Down)	{\n        let ten = 10f64.powf(places);\n        Value::Number((rank * ten).floor() / ten)\n    }	eval::statistics::tests::percentrank_cuts_its_digits
16 places on a number	eval/statistics.rs	    if places >= 16.0 {\n        return part	    if places >= 15.0 {\n        return part	eval::statistics::tests::percentrank_cuts_its_digits
16 places between two	eval/statistics.rs	    if places >= 16.0 {\n        Value::number(rank)	    if places >= 14.0 {\n        Value::number(rank)	eval::statistics::tests::percentrank_cuts_its_digits
PERCENTRANK's x read before the array	eval/statistics.rs	            let x = match second(args, at, cells)? {\n                Ok(x) => x,	            if let Err(e) = array(args, at, cells)? {\n                return Ok(Value::Error(e));\n            }\n            let x = match second(args, at, cells)? {\n                Ok(x) => x,	eval::statistics::tests::p2_first_error_in_argument_order
TRIMMEAN's percent read before the array	eval/statistics.rs	            let percent = match second(args, at, cells)? {	            if let Err(e) = array(args, at, cells)? {\n                return Ok(Value::Error(e));\n            }\n            let percent = match second(args, at, cells)? {	eval::statistics::tests::trimmean_percent_limits
TRIMMEAN's array place	eval.rs	        | Function::TrimMean\n        | Function::PercentRank => i == 0,	        | Function::PercentRank => i == 0,	eval::statistics::tests::trimmean_and_percentrank_take_their_array_as_an_array
PERCENTRANK's array place	eval.rs	        | Function::TrimMean\n        | Function::PercentRank => i == 0,	        | Function::TrimMean => i == 0,	eval::statistics::tests::trimmean_and_percentrank_take_their_array_as_an_array
the places after an array	eval.rs	        | Function::PercentRank => i == 0,	        | Function::PercentRank => true,	eval::statistics::tests::trimmean_and_percentrank_take_their_array_as_an_array
PEARSON's array places	eval.rs	Function::Pearson | Function::Rsq | Function::Steyx => true,	Function::Rsq | Function::Steyx => true,	eval::numeric::tests::p2_the_pairs_take_their_arguments_as_arrays
RSQ's array places	eval.rs	Function::Pearson | Function::Rsq | Function::Steyx => true,	Function::Pearson | Function::Steyx => true,	eval::numeric::tests::p2_the_pairs_take_their_arguments_as_arrays
STEYX's array places	eval.rs	Function::Pearson | Function::Rsq | Function::Steyx => true,	Function::Pearson | Function::Rsq => true,	eval::numeric::tests::p2_the_pairs_take_their_arguments_as_arrays
SUMX2MY2's array places	eval.rs	Function::SumX2MY2 | Function::SumX2PY2 | Function::SumXMY2 => true,	Function::SumX2PY2 | Function::SumXMY2 => true,	eval::numeric::tests::p2_the_pairs_take_their_arguments_as_arrays
SUMX2PY2's array places	eval.rs	Function::SumX2MY2 | Function::SumX2PY2 | Function::SumXMY2 => true,	Function::SumX2MY2 | Function::SumXMY2 => true,	eval::numeric::tests::p2_the_pairs_take_their_arguments_as_arrays
SUMXMY2's array places	eval.rs	Function::SumX2MY2 | Function::SumX2PY2 | Function::SumXMY2 => true,	Function::SumX2MY2 | Function::SumX2PY2 => true,	eval::numeric::tests::p2_the_pairs_take_their_arguments_as_arrays
FORECAST's ys, an array place	eval.rs	Function::Forecast => i >= 1	Function::Forecast => i == 2	eval::numeric::tests::p2_the_pairs_take_their_arguments_as_arrays
FORECAST's xs, an array place	eval.rs	Function::Forecast => i >= 1	Function::Forecast => i == 1	eval::numeric::tests::p2_the_pairs_take_their_arguments_as_arrays
FORECAST's x, none	eval.rs	Function::Forecast => i >= 1	Function::Forecast => true	eval::numeric::tests::p2_the_pairs_take_their_arguments_as_arrays
FISHER, a name of ATANH	eval/functions.rs	("FISHER", Function::Atanh	("FISHER", Function::Asinh	eval::angles::tests::fisher_is_atanh_and_fisherinv_is_tanh
FISHERINV, a name of TANH	eval/functions.rs	("FISHERINV", Function::Tanh	("FISHERINV", Function::Sinh	eval::angles::tests::fisher_is_atanh_and_fisherinv_is_tanh
COVAR, a name of COVARIANCE.P	eval/functions.rs	("COVAR", Function::CovarianceP	("COVAR", Function::CovarianceS	eval::numeric::tests::p2_the_pairs_of_the_pages
ROWS
  cat >"$RUN/remove.py" <<'PY'
"""One removal: remove.py <removals.tsv> <row from 1> <source dir>. The text is replaced where it stands exactly once."""
import sys
rows = [l.rstrip("\n").split("\t") for l in open(sys.argv[1], encoding="ascii")]
name, path, old, new, test = rows[int(sys.argv[2]) - 1]
old, new = (t.replace("\\n", "\n") for t in (old, new))
path = sys.argv[3] + "/" + path
text = open(path, encoding="ascii").read()
if text.count(old) != 1:
    sys.exit(f"{name}: the text stands {text.count(old)} times")
open(path, "w", encoding="ascii").write(text.replace(old, new))
PY
  cat >"$RUN/counts.py" <<'PY'
"""counts.py <fewest|most>:<by> <source dir> <names>: moves that count of each named function."""
import re, sys
which, by = sys.argv[1].split(":")
path = sys.argv[2] + "/eval/functions.rs"
text = open(path, encoding="ascii").read()
for name in sys.argv[3].split():
    def move(m):
        a, b = int(m[2]), int(m[3])
        if which == "fewest":
            a = max(0, a + int(by))
        else:
            b = max(0, b + int(by))
        return f"{m[1]}{a}, {b})"
    text, n = re.subn(r'(\("%s", Function::\w+, )(\d+), (\d+)\)' % name, move, text)
    if n != 1:
        sys.exit(f"{name}: {n} entries")
open(path, "w", encoding="ascii").write(text)
PY
  check "152 rows of rules" same "$(wc -l <"$RUN/changes.tsv")" 152
}

lane_size() {
  local w k x a b c l pids=""
  note "## the evaluator's consumers, $I686, profile size, each in a directory whose name has one length"
  sed 's/^for b in .*; do$/for b in "c-lexer lexer refs" "c-eval eval calc" "c-edit edit refs" "c-recalc recalc calc"; do/' "$CONSUMERS" >"$RUN/consumers-four.sh"
  echo "\$ diff $CONSUMERS <run>/consumers-four.sh"; diff "$CONSUMERS" "$RUN/consumers-four.sh"
  check "the script is the recorded one but for its list, cut to four" same "$(diff "$CONSUMERS" "$RUN/consumers-four.sh" | grep -c '^>')" 1
  for w in "start:$PUSHED" "part1:$CODE_BEFORE" "fixed:$FIX" "whole:$CODE" "steps:6216500"; do
    k=${w%%:*}; x=$RUN/size-$k; mkdir "$x" "$x/tree" "$x/out"; git archive "${w#*:}" | tar -x -C "$x/tree"
  done
  for w in "start whole" "part1 fixed" "steps"; do
    pids=""
    for k in $w; do x=$RUN/size-$k; bash "$RUN/consumers-four.sh" "$x/tree" "$x/out" "$x/t" >"$W/size-$k" 2>&1 & pids="$pids $!"; done
    for k in $pids; do wait "$k"; done
  done
  of() { awk -v k="$2" '$1 == k { print $2; f = 1 } END { if (!f) print 0 }' "$RUN/size-$1/out/sizes"; }
  for k in start part1 fixed whole steps; do
    echo "\$ cat <run>/size-$k/out/sizes"; cat "$RUN/size-$k/out/sizes"
    check "$k: the four build" same "$(wc -l <"$RUN/size-$k/out/sizes")" 4
    note "$k: recalculate not linked $(( $(of $k c-eval) - $(of $k c-lexer) )), linked $(( $(of $k c-recalc) - $(of $k c-edit) ))"
  done
  a=$(( $(of start c-eval) - $(of start c-lexer) )); b=$(( $(of start c-recalc) - $(of start c-edit) ))
  control "49 bytes off is not within the limit" not within $((SIZE_EVAL + 49)) $SIZE_EVAL $SIZE_LIMIT
  if within "$a" $SIZE_EVAL $SIZE_LIMIT && within "$b" $SIZE_RECALC $SIZE_LIMIT; then check "the start is within $SIZE_LIMIT of the recorded $SIZE_EVAL and $SIZE_RECALC" true
  else check "the start is within $SIZE_LIMIT of the recorded $SIZE_EVAL and $SIZE_RECALC" false; finding "the start's sizes are not the recorded ones"; fi
  for l in "P1's 24 over ${PUSHED:0:7}:part1:start" "the fix over P1:fixed:part1" "the 23 over the fix:whole:fixed" "all over ${PUSHED:0:7}:whole:start"; do
    IFS=: read -r l k c <<<"$l"
    note "$l: not linked $(( $(of "$k" c-eval) - $(of "$c" c-eval) - $(of "$k" c-lexer) + $(of "$c" c-lexer) )), linked $(( $(of "$k" c-recalc) - $(of "$c" c-recalc) - $(of "$k" c-edit) + $(of "$c" c-edit) ))"
  done
  note "### the 128-bit routines linked, by the names of the same program built with its symbols"
  for k in steps whole; do
    (cd "$RUN/size-$k/out/consumers" && CARGO_PROFILE_SIZE_STRIP=false CARGO_TARGET_DIR=$RUN/size-$k/t cargo build --offline --bin eval --features calc --profile size --target $I686) >"$W/sym-$k" 2>&1
    nm "$RUN/size-$k/t/$I686/size/eval" | awk '{ print $NF }' | sort -u >"$RUN/names-$k"
    echo "\$ nm <the program at $k> | grep -E '^__.*(ti|tidf|dfti)[0-9]?$'"; grep -E '^__.*(ti|tidf|dfti)[0-9]?$' "$RUN/names-$k"
  done
  check "no 128-bit division, remainder or conversion is linked" not grep -q -E '^__.*(ti|tidf|dfti)[0-9]?$|specialized_div_rem|u128_div' "$RUN/names-whole"
  control "at 6216500 the search finds them" grep -q -E '^__.*(ti|tidf|dfti)[0-9]?$' "$RUN/names-steps"
  control "the same names in 64 bits are found" grep -q -E '^__u?divdi3$' "$RUN/names-whole"
  rm -rf "$RUN"/size-start "$RUN"/size-part1 "$RUN"/size-fixed "$RUN"/size-whole "$RUN"/size-steps
}

lane_reference() {
  local d=$RUN/lists v f s
  note "## the reference tables, made again and held against the committed ones"
  mkdir "$RUN/reference"
  check "make-lists.py is 36690530..." same "$(sha "$PHASE/scripts/make-lists.py")" 3669053015bac98f739fb10a3c7fbda509b863274d914c371d146a91b9b644f6
  check "judge.py is 8edee949..." same "$(sha "$PHASE/scripts/judge.py")" 8edee9491eb6587e60f191ebf02d2c3a30196a4652eeed9a1dff0b01c5228ddb
  check "lists-main.rs is 2b91c8d5..." same "$(sha "$PHASE/scripts/lists-main.rs")" 2b91c8d557feee7b5f9b636e3ab35575e9d7e0cbea10698f01ac3dc25f9824a6
  check "kinds.py is f87a49d0..." same "$(sha "$PHASE/scripts/kinds.py")" f87a49d0d30d9d3f936b3e5db2ee7f207774bf3143ae9bb702485fc031c23c9f
  check "line.py is b7f16242..." same "$(sha "$PHASE/scripts/line.py")" b7f16242c5ac5c3d7651ff4f2091683f0e8a6935d091e78784f44a1a776b1a8a
  check "bound.py is 9dfcb833..." same "$(sha "$PHASE/scripts/bound.py")" 9dfcb8332008e94eb649911b29dcafe8bf34f18302ac229389e605d2b13fd685
  check "bound-main.rs is fb403988..." same "$(sha "$PHASE/scripts/bound-main.rs")" fb403988c9ddfdcba4fd35f33c9d42e932fca134d84111920290f9db9a9fc939
  run "$W/make" python3 -I "$PHASE/scripts/make-lists.py" "$RUN/reference" all
  check "it exits 0" same "$RC" 0
  git show "$CODE:$C/eval/precise/lists.txt" | grep -v '^#' >"$W/lists"
  check "lists.txt is made again, $(wc -l <"$W/lists") lines" same "$(sha "$W/lists")" "$(grep -v '^#' "$RUN/reference/lists.txt" | sha256sum | cut -d' ' -f1)"
  sed '1s/$/0/' "$W/lists" >"$RUN/ctl/lists"; control "a copy with one digit more is not" not same "$(sha "$RUN/ctl/lists")" "$(grep -v '^#' "$RUN/reference/lists.txt" | sha256sum | cut -d' ' -f1)"
  git show "$CODE:$C/eval/precise/kinds.txt" | grep -v '^#' >"$W/kinds"
  check "kinds.txt is made again, $(wc -l <"$W/kinds") lines" same "$(sha "$W/kinds")" "$(grep -v '^#' "$RUN/reference/kinds.txt" | sha256sum | cut -d' ' -f1)"
  git show "$CODE:$C/eval/precise/zeros.txt" | grep -v '^#' >"$W/zeros-table"
  check "zeros.txt is made again, $(wc -l <"$W/zeros-table") lines" same "$(sha "$W/zeros-table")" "$(grep -v '^#' "$RUN/reference/zeros.txt" | sha256sum | cut -d' ' -f1)"
  echo "\$ awk <the true zeros of each function> <run>/reference/kinds.txt"; awk '!/^#/ { z[$2] += $3 } END { for (f in z) print f, z[f] }' "$RUN/reference/kinds.txt" | sort | tee "$W/zeros"
  echo "\$ cat <run>/reference/lists-sums.txt <run>/reference/powers-sums.txt"; cat "$RUN/reference/lists-sums.txt" "$RUN/reference/powers-sums.txt" | tee "$W/sums"
  git show "$CODE:$C/eval/precise/tests.rs" | tr -d '_\n ' >"$W/tests-flat"
  while read -r f v s; do check "$f: $v results and the checksum $s stand in precise/tests.rs" same "$(grep -c "$v,0x$s" "$W/tests-flat")" 1; done <"$W/sums"
  check "they are twenty" same "$(wc -l <"$W/sums")" 20
  check "P1's tables are unchanged" git diff --quiet "$CODE_BEFORE" "$CODE" -- "$C/eval/precise/reference.txt" "$C/eval/whole"
  note "## the list's functions over fresh lists, against the exact value (rulings K 2 and L 1)"
  for v in code less; do
    mkdir "$d-$v" "$d-$v/src"; cp "$PHASE/scripts/lists-main.rs" "$d-$v/src/main.rs"; cp rust-toolchain.toml "$d-$v/"
    printf '[package]\nname = "lists"\nversion = "0.0.0"\nedition = "2024"\n[workspace]\n' >"$d-$v/Cargo.toml"
    git show "$CODE:$C/eval/precise.rs" | sed '/^#\[cfg(test)\]$/,$d; s/pub(super)/pub/' >"$d-$v/src/precise.rs"
  done
  sed -i 's/\*d = d.mul(count).sub(sum);/*d = d.mul(count).sub(Pair::new(sum.0));/' "$d-less/src/precise.rs"
  echo "\$ diff <the code's> <the copy without the mean's second double>"; diff "$d-code/src/precise.rs" "$d-less/src/precise.rs"
  for v in code less; do (cd "$d-$v" && CARGO_TARGET_DIR=$RUN/t-lists-$v cargo build --release) >"$W/lists-$v" 2>&1; check "the program builds, $v" same "$?" 0; done
  for s in 0123456789ABCDEF 5555555555555557 DEADBEEFCAFEF00D 1000000000000001 7777777777777777; do
    SHOW="SEED=$s python3 -I judge.py make-lists.py <the program>"
    run "$W/judge" env SEED=$s python3 -I "$PHASE/scripts/judge.py" "$PHASE/scripts/make-lists.py" "$RUN/t-lists-code/release/lists"
    check "142664 results, none wrong but by a stated limit" grep -q -E '^start .*: results 142664, .*, wrong 0$' "$W/judge"
  done
  run "$W/judge" env SEED=1000000000000001 python3 -I "$PHASE/scripts/judge.py" "$PHASE/scripts/make-lists.py" "$RUN/t-lists-less/release/lists"
  control "without the mean's second double it finds wrong values" grep -q -E ', wrong [1-9][0-9]*$' "$W/judge"
  note "### the kinds of ruling N 1 over fresh lists; each miss is counted by its cause"
  run "$W/kinds-fresh" python3 -I "$PHASE/scripts/kinds.py" "$PHASE/scripts/make-lists.py" "$RUN/t-lists-code/release/lists"
  check "nine kinds are read" same "$(grep -c "'results'" "$W/kinds-fresh")" 9
  check "whole numbers, two decimals and the top: every result is the nearest double" same "$(grep -E '^(whole|two|top)' "$W/kinds-fresh" | grep -c -v -E "'(miss|a true 0 not 0|below 2..-1021)'")" 6
  run "$W/kinds-less" python3 -I "$PHASE/scripts/kinds.py" "$PHASE/scripts/make-lists.py" "$RUN/t-lists-less/release/lists"
  control "without the mean's second double two decimals miss" grep -q -E "^two decimals .*'miss'" "$W/kinds-less"
  note "### STEYX over points on lines (ruling N 4)"
  run "$W/line" python3 -I "$PHASE/scripts/line.py" "$PHASE/scripts/make-lists.py" "$RUN/t-lists-code/release/lists"
  check "over whole numbers each is 0" grep -q -E '^whole numbers: lines 2400, not 0: 0,' "$W/line"
  check "and with xs near 1000 and 10000" same "$(grep -c -E '^whole numbers near 10+: lines 2400, not 0: 0,' "$W/line")" 2
  check "over decimals none passes 2 x 10^-16 of the largest y and the slope times the largest x (ruling R 2)" same "$(awk '/decimal/ && $NF >= 2e-16' "$W/line" | wc -l; grep -c decimal "$W/line")" "0
6"
  control "of the largest y alone the four with far xs pass 10^-15: the older words were false" same "$(sed -n 's/^.* decimals* near .*over the largest y \([^,]*\),.*/\1/p' "$W/line" | awk '$1 >= 1e-15' | wc -l)" 4
  note "### the bound of an error against exact fractions, and the results beside those of 7bacec2 (ruling P 1)"
  for v in code before narrow; do
    mkdir "$d-b-$v" "$d-b-$v/src"; cp "$PHASE/scripts/bound-main.rs" "$d-b-$v/src/main.rs"; cp rust-toolchain.toml "$d-b-$v/"
    printf '[package]\nname = "bound"\nversion = "0.0.0"\nedition = "2024"\n[workspace]\n' >"$d-b-$v/Cargo.toml"
    f=$CODE; [ $v != before ] || f=7bacec2
    { git show "$f:$C/eval/precise.rs" | sed '/^#\[cfg(test)\]$/,$d; s/pub(super)/pub/; s/^    fn or_exact_0(self) -> Held {$/&\n        SEEN.with(|s| s.borrow_mut().push((self.value.0, self.value.1, self.off)));/'
      echo 'thread_local! { pub static SEEN: std::cell::RefCell<Vec<(f64, f64, f64)>> = const { std::cell::RefCell::new(Vec::new()) }; }'; } >"$d-b-$v/src/precise.rs"
  done
  sed -i 's/^const SQUARE_OF_U: f64 = 1.0/const SQUARE_OF_U: f64 = 0.001/' "$d-b-narrow/src/precise.rs"
  control "a thousandth of the bound is another program" not cmp -s "$d-b-code/src/precise.rs" "$d-b-narrow/src/precise.rs"
  for v in code before narrow; do (cd "$d-b-$v" && CARGO_TARGET_DIR=$RUN/t-bound-$v cargo build --release) >"$W/bound-$v" 2>&1; check "the program builds, $v" same "$?" 0; done
  for s in 1 2 3; do
    run "$W/bound" env SEED=$s python3 -I "$PHASE/scripts/bound.py" "$RUN/t-bound-code/release/bound" "$RUN/t-bound-before/release/bound"
    check "every true 0 is 0, no error passes its bound, and no result changed but to 0" grep -q -E '^all: values [0-9]+, true 0 [1-9][0-9]*, not given as 0 0, changed and not 0 0, largest error over its bound 0\.[0-9]+$' "$W/bound"
  done
  run "$W/bound" env SEED=1 python3 -I "$PHASE/scripts/bound.py" "$RUN/t-bound-narrow/release/bound" "$RUN/t-bound-before/release/bound"
  control "with a thousandth of the bound errors pass it and true zeros are missed" grep -q -E '^all: .*not given as 0 [1-9][0-9]*, .*bound [1-9][0-9.e+]*$' "$W/bound"
  rm -rf "$d-code" "$d-less" "$d-b-code" "$d-b-before" "$d-b-narrow"
}

lane_older() {
  local T=$RUN/t-older B=$RUN/base-tree now old e k want refused name moved v
  now=$T/release/calc-survey; old=$RUN/t-base/release/calc-survey
  mkdir "$RUN/older" "$B"; git archive "$PUSHED" | tar -x -C "$B"
  note "## the older case files, by calc-survey at ${PUSHED:0:7} and at the argument (specs/0075, what carries from part 1)"
  SHOW="CARGO_TARGET_DIR=<run>/t-older cargo build --locked --release -p calc-survey"
  run "$W/build-now" env CARGO_TARGET_DIR="$T" cargo build --locked --release -p calc-survey; check "calc-survey builds at the argument" same "$RC" 0
  SHOW="(cd <run>/base-tree && CARGO_TARGET_DIR=<run>/t-base cargo build --locked --release -p calc-survey)"
  run "$W/build-old" env -C "$B" CARGO_TARGET_DIR="$RUN/t-base" cargo build --locked --release -p calc-survey; check "calc-survey builds at ${PUSHED:0:7}" same "$RC" 0
  for e in $OLDER; do
    IFS=: read -r k want refused <<<"$e"; name=$RUN/older/$k
    check "$k.txt is one file at both commits" git diff --quiet "$PUSHED" "$CODE" -- "tools/calc-survey/cases/$k.txt"
    "$old" --cases-write "tools/calc-survey/cases/$k.txt" "$name-old.xlsx" excel >/dev/null; "$now" --cases-write "tools/calc-survey/cases/$k.txt" "$name.xlsx" excel >/dev/null
    check "$k: both write one workbook, byte for byte" cmp -s "$name-old.xlsx" "$name.xlsx"
    echo "\$ calc-survey --cases-results tools/calc-survey/cases/$k.txt <run>/older/$k.xlsx $k (each to a file)"
    "$old" --cases-results "tools/calc-survey/cases/$k.txt" "$name.xlsx" "$k" >"$name.old"; "$now" --cases-results "tools/calc-survey/cases/$k.txt" "$name.xlsx" "$k" >"$name.now"
    note "$k: lines $(wc -l <"$name.old") and $(wc -l <"$name.now"), refused $(grep -c 'refused by emend-calc' "$name.old") and $(grep -c 'refused by emend-calc' "$name.now"), sha256 $(sha "$name.old") and $(sha "$name.now")"
    check "$k: $want lines, $refused refused" same "$(wc -l <"$name.now"):$(grep -c 'refused by emend-calc' "$name.now")" "$want:$refused"
    diff "$name.old" "$name.now"
    moved=$(diff "$name.old" "$name.now" | grep '^>' | cut -c3- | cut -f1 | xargs); want=""
    [ "$k" != 0074 ] || want="covariance-p-9 covariance-s-6"
    check "$k: the values that move are ruling L 4's: ${want:-none}" same "$moved" "$want"; [ "$moved" = "$want" ] || finding "$k: an older value changed that no ruling names"
  done
  note "### the older name's cases beside Excel's recorded answers for the functions of the fix (ruling L 7)"
  python3 -I - "$RUN/older" records/logs/m12p4-excel >"$W/excel" <<'PY'
"""The answers of round*-results-cases12.txt for the functions the fix touches,
over the same formula, beside the value of each commit."""
import glob, re, sys
older, answers = sys.argv[1:]
def values(name):
    rows = (l.rstrip("\n").split("\t") for l in open(name))
    return {f[0]: (f[4], f[5], re.sub(r"\d+", "#", f[6])) for f in rows if len(f) > 6}
old, now = values(older + "/0068.old"), values(older + "/0068.now")
touched = re.compile(r"(stdevp?|varp?|intercept|correl|slope|subtotal|covariance)-")
read = first = last = 0
def same(a, kind, value):
    return a[0] == kind and (float(a[1]) == float(value) if kind == "n" else a[1] == value)
for path in sorted(glob.glob(answers + "/round*-results-cases12.txt")):
    for line in open(path):
        f = line.rstrip("\n").split("\t")
        if len(f) < 7 or not touched.match(f[0]) or f[0] not in old: continue
        if re.sub(r"\d+", "#", f[6]) != old[f[0]][2]: print("another formula", f[0]); continue
        a, b = same(old[f[0]], f[4], f[5]), same(now[f[0]], f[4], f[5])
        read += 1; first += a; last += b
        if not (a and b): print(f[0], "Excel", f[5], "39461a2", old[f[0]][1], "the argument", now[f[0]][1])
print(f"answers {read}, equal at 39461a2 {first}, equal at the argument {last}")
PY
  cat "$W/excel"
  check "44 answers, 41 equal at both commits" grep -q -x "answers 44, equal at 39461a2 41, equal at the argument 41" "$W/excel"
  awk -F '\t' -v OFS='\t' 'NR == 5 { $6 = $6 "1" } { print }' "$RUN/older/0068.old" >"$RUN/ctl/older"
  control "with one value changed in a copy the comparison fails, by one line" same "$(cmp -s "$RUN/ctl/older" "$RUN/older/0068.now"; echo $?):$(diff "$RUN/ctl/older" "$RUN/older/0068.now" | grep -c '^<')" 1:1
}

lane_corpus() {
  local T=$RUN/t-survey CP=$RUN/corpus-copies fresh=$RUN/whole.txt n
  note "## the corpus, on copies"
  sha "$TESTING/manifest.tsv" >"$W/manifest-before"
  if ! intact "$TESTING"; then check "the corpus equals its manifest before the run" false; finding "the corpus is not its manifest's; nothing read"; return; fi
  check "the corpus, 39 files, equals its manifest before the run" true
  mkdir "$CP" && cp "$TESTING"/corpus/* "$CP/"
  check "39 copies" same "$(find "$CP" -type f | wc -l)" 39
  note "### the whole-workbook recalculation"
  SHOW="CARGO_TARGET_DIR=<run>/t-survey cargo build --locked --release -p calc-survey"
  run "$W/build-cs" env CARGO_TARGET_DIR="$T" cargo build --locked --release -p calc-survey
  check "calc-survey builds" same "$RC" 0
  echo "\$ calc-survey --whole <copies> (output to a file)"
  env -u CALC_SURVEY_VALUES -u CALC_SURVEY_CELLS "$T/release/calc-survey" --whole "$CP" >"$fresh" 2>"$W/whole.err"; RC=$?
  note "exit $RC; $(wc -l <"$fresh") lines; stderr bytes $(wc -c <"$W/whole.err"); sha256 $(sha "$fresh")"
  check "--whole exits 0 with nothing on stderr" same "$RC:$(wc -c <"$W/whole.err")" 0:0
  grep -E '^summary	' "$fresh"
  check "its summary says whole yes" grep -q -x 'summary	whole	yes' "$fresh"
  check "the base is m12p4-p3's logged output" same "$(sha "$BASE")" "$BASE_SHA"
  # Ruling H 7: the lines the base cannot have. Each function's are DMIN's
  # eight of the base, each class's split_character's six, all 0 or unproven.
  local f k names added=$RUN/added.txt rest=$RUN/whole-less-new.txt
  grep -E '\.fn\.DMIN(\.|	)|^function	DMIN	' "$BASE" >"$W/dmin"; grep -F split_character "$BASE" >"$W/split"
  check "the base has eight lines of DMIN and six of split_character, each 0 or unproven" same "$(wc -l <"$W/dmin"):$(wc -l <"$W/split"):$(cat "$W/dmin" "$W/split" | grep -c -v -E '	(0|unproven)$')" 8:6:0
  { for f in $NEWER $P1 $P2; do sed "s/DMIN/$f/" "$W/dmin"; done; for k in $KEYS; do sed "s/split_character/$k/" "$W/split"; done; } | sort >"$added"
  check "they are 78 x 8 + 6 = 630 lines" same "$(sort -u "$added" | wc -l)" 630
  names=$(echo "$NEWER $P1 $P2" | sed 's/[.]/[.]/g; s/ /|/g')
  echo "\$ grep -E '(fn[.]|^function<tab>)(<the 78 names>)([.]|<tab>)|$KEYS' <the fresh output>"; grep -E "(fn[.]|^function	)($names)([.]|	)|$KEYS" "$fresh" | tee "$W/new-lines"
  check "no line names not_yet_computed" not grep -q not_yet_computed "$fresh"
  check "the lines of the 78 and of the class are those 630, each 0 or unproven" same "$(sort "$W/new-lines" | sha256sum)" "$(sha256sum <"$added")"
  check "the base has no line of the 47" not grep -q -E "(fn[.]|^function	)($(echo "$P1 $P2" | tr ' ' '|'))([.]|	)" "$BASE"
  grep -v -x -F -f "$added" "$fresh" >"$rest"
  echo "\$ cmp <the base> <the fresh output less those lines>"; cmp "$BASE" "$rest" 2>&1; RC=${PIPESTATUS[0]}
  check "the rest is the base byte for byte: no count over the 39 changed" same "$RC" 0
  echo "\$ diff <the base> <the fresh output less those lines>"; diff "$BASE" "$rest"
  [ "$RC" = 0 ] || finding "the counts over the 39 changed: each moved line is named with its cause in the stop report, and a falling count of agreement stops the phase (ruling K 1)"
  sed 's/\(fn.RSQ.read	\)0$/\11/' "$fresh" | grep -v -x -F -f "$added" >"$RUN/ctl/whole"
  control "with one of those lines counting 1 the rest is not the base" same "$(cmp -s "$BASE" "$RUN/ctl/whole"; echo $?):$(diff "$BASE" "$RUN/ctl/whole" | grep -c '^[<>]')" 1:1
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
drive_ok() { awk 'NR == 2 { ok = $1 == "/mnt/p" && $2 >= 42000 } END { exit !ok }' "$1"; } # the drive that holds the machine's image, MiB
private_paths() { grep -c -E -e "$HOME(/|\$)" -e '/(var/)?tmp/[A-Za-z0-9]' "$1"; } # the home directory, or a file under a temporary one
tally() { echo "$(grep -c -E '^# .*: as-expected$' "$1") $(grep -c -E '^# .*: no$' "$1") $(grep -c -E '^# FINDING: ' "$1")"; }

main() {
  local l a b c; local -A pid
  note "specs/0075 P2, mode $MODE at $AT; started $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  note "<run>, <phase>, <build>, <repo>, <testing> and <home> stand for RUN_DIR, <build>/m14p2-p2, <home>/.cache/emend-build, <home>/emend, <home>/emend-testing and the home directory"
  note "script sha256 $(sha "$SELF")"
  note "this script, as run:"; sed 's/^/#     /' "$SELF"
  note "## the environment"
  check "ANTHROPIC_API_KEY is unset" [ -z "${ANTHROPIC_API_KEY+set}" ]
  run "$W/rustc" rustc --version
  check "rustc is the pinned one" grep -q "^rustc $(sed -n 's/^channel = "\(.*\)"/\1/p' rust-toolchain.toml) " "$W/rustc"
  check "40 GiB free" [ "$(df -B1G --output=avail "$PHASE" | tail -n 1 | tr -d ' ')" -ge 40 ]
  local probe; probe=$(mktemp -d)
  check "a new temporary directory is under the run's (ruling N 2)" same "$(dirname "$probe")" "$RUN/temporary"
  run "$W/df" df -B1G --output=fstype,avail "$TMPDIR"
  check "its disk is no memory disk and has 40 GiB free" space_ok "$W/df"
  printf 'Type Avail\ntmpfs 99\n' >"$RUN/ctl/df-1"; printf 'Type Avail\next4 39\n' >"$RUN/ctl/df-2"
  control "a planted memory disk fails that" not space_ok "$RUN/ctl/df-1"
  control "a planted disk with 39 GiB fails it" not space_ok "$RUN/ctl/df-2"
  run "$W/drive" df -m --output=target,avail /mnt/p
  check "the drive that holds the machine's image has 42000 MiB free (ruling Q 5)" drive_ok "$W/drive"
  printf 'Mounted Avail\n/mnt/p 42000\n' >"$RUN/ctl/drive-1"; printf 'Mounted Avail\n/mnt/p 41999\n' >"$RUN/ctl/drive-2"; printf 'Mounted Avail\n/ 99999\n' >"$RUN/ctl/drive-3"
  control "a planted drive with 42000 passes that" drive_ok "$RUN/ctl/drive-1"
  control "a planted drive with 41999 fails it" not drive_ok "$RUN/ctl/drive-2"
  control "a drive that is not mounted fails it" not drive_ok "$RUN/ctl/drive-3"
  if ! space_ok "$W/df" || ! drive_ok "$W/drive"; then note "stopped before the lanes: no space"
  elif commits && write_changes; then
    for l in $LANES; do { "lane_$l"; note "lane $l ended $(date -u +%H:%M:%SZ)"; } >"$W/lane-$l" 2>&1 & pid[$l]=$!; done
    for l in $LANES; do wait "${pid[$l]}"; done
    for l in $LANES; do cat "$W/lane-$l"; check "the lane $l ran to its end" grep -q "^# lane $l ended " "$W/lane-$l"; done
  else note "stopped at the commits"; fi
  rm -rf "$RUN"/t-* "$RUN"/base-tree "$RUN"/temporary
}

main 2>&1 | sed -u -e "s#$RUN#<run>#g" -e "s#$PHASE#<phase>#g" -e "s#$BUILD#<build>#g" -e "s#$REPO#<repo>#g" -e "s#$TESTING#<testing>#g" -e "s#$HOME#<home>#g" >"$RUN/run.log"
printf '# a: as-expected\n# control: b: as-expected\n# c: no\n# FINDING: d\n#     # e: no x\n' >"$RUN/ctl/tally"
{ control "the tally of a planted log is 2 1 1" same "$(tally "$RUN/ctl/tally")" "2 1 1"
  check "no home path and no temporary path in the log" same "$(private_paths "$RUN/run.log")" 0
  printf 'a %s/x\nb /%s/x\nc /var/%s/x\nd <home>/x\n' "$HOME" tmp tmp >"$RUN/ctl/paths"
  control "the same count over a planted text of three such lines and a clean one is 3" same "$(private_paths "$RUN/ctl/paths")" 3; } >>"$RUN/run.log"
read -r a b c <<<"$(tally "$RUN/run.log")"
rc=1; [ "$b $c" = "0 0" ] && ! grep -q '^# stopped' "$RUN/run.log" && rc=0
{ note "## summary"; note "as expected $a, not as expected $b, FINDING $c; ended $(date -u +%Y-%m-%dT%H:%M:%SZ); exit $rc"; } >>"$RUN/run.log"
exit "$rc"
