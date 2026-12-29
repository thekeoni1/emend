# M14 part 2 P2: stopped by the third independent check (specs/0075, ruling Q 8)

The clean-up is done and the third logged run is clean. The third check then found a value lost outside the limit
the module states, so no record is committed. Nothing is pushed and the code is not changed.

## Done under ruling Q

- 2bdd189: ruling Q, the spec at sha256 5a421b5623ec71bf71538d089f2873ade06e82fc43e82460cbd31c81feb4d266. Tip, tree clean, 38 over 39461a2.
- Item 4: after the maintainer's typed go in this session, 123 directories removed, 47184 MiB: 49 targets and 74 copies. Each copy was compared
  with its commit before; the 374 files that differ are kept. Six copies under `superseded/` were left, by the standing rule. The drive's free
  space is 45692 MiB before and after. `<build>/reclaim-2026-12-28/remove.log`, sha256 85760c8b85d83f1285b88b1ccd28bb19591aac8226c6dfac378df20ff10f19c5.
- Item 5: the driver reads the drive at its start and stops below 42000 MiB, with three controls.
- Item 6: the ONE logged run at 2bdd189: 828 as expected, 0 not, 0 FINDING, exit 0. `<phase>/logged3/run.log`, sha256
  c9e80aa96d317c0c9a74db1540cda0cdbe61dbff6e85eb469a5867a6597bebb7. Its driver: 9dc8871598afb9026a444a0be0171e417359ce3d0f98b356b91d04c73532e845.
- Item 7: the check. `<phase>/check3/answer.md`, sha256 0d0cc6f35a5780830aa4fb2cc5a3333133fdee49ef1a016ee5d31c516f6132ec. The draft record: `<phase>/record`.

## The findings, each given again through the evaluator

`<phase>/check3-values.log`, sha256 6d7d4e800bf1f5cd6168b5cfa267f1c636bca7cc1aad0c077a138e45d47ec0b2.

| Call | 39461a2 | 7bacec2 | a9cde2c | True |
|---|---|---|---|---|
| 1. `COVARIANCE.P` of 1, -1, 1E-40, -1E-40 and 0, 0, 1, -1 | 5E-41 | 5E-41 | 0 | 5E-41 |
| 1. `CORREL` and `SLOPE` of the same | 1E-40 | 1E-40 | 0 | 1E-40 |
| 2. `STEYX`, xs 1000.1, 1000.2, 1000.4, ys 0.1, 0.2, 0.4 | - | 3.0384081011611833E-14 | the same | the doubles' own |
| 3. `KURT` of 1, 0, 0.3, 0.5, 0.6, 1, 0.5, 0.5 | - | -2.299278453365713E-17 | -2.2992784533657202E-17 | -2.299278453365709E-17 |
| 4. `INTERCEPT`, ys 1E40, 1, -1E40, -1, xs 1, 1, -1, -1 | -0.25 | -0.25 | -0.25 | 0 |
| 5. `CORREL` of 46000 to 46005 and 0, 0.7, 0.9, 0.2, 0.6, 0.2 | 3.388776457598829E-17 | 1.694388228799414E-17 | the same | 1.694388228799414E-17 (the check's) |

1. **This one stops the phase.** The value lies below the bound, so the rule works as ruling P 1 says. The module's words for the limit are false:
   "below some 10^-30 of the terms it is the sum of". The error of a distance goes with the widest distance of its list, not with the terms.
   With 1E-31 in the place of 1E-40 the value is 0 too, with 1E-30 it is right. So numbers of one list must lie more than about 10^30 apart.
   The published 0.4.0 has these values right for these three functions.
2. The sentence in `numeric.rs`, "numbers with decimals give 0 or less than 10^-15 of the ys", is false for ordinary numbers. I wrote it for
   ruling P 4, from lines with xs up to 80. The value is right: the xs round too. `part-4-cases.md` says the same.
3. "No result above the bound changed from 7bacec2" does not hold for `KURT`. I changed the order of two products when I gave them the bound,
   and did not report it. The check met 2 in 1368000 pairs of lists, both under the limit on last digits.
4. a9cde2c took out the words "to less than 10^-30 all of them", which the list's mean still needs. No value moved.
5. The draft README's "up to about 1E-12 of the value" is too small where the value is itself a rounding rest over decimals. The new value is the
   nearest double in each case the check met. Rulings N 3 and O 2 do not name this kind, a small number that becomes another small number.

The check's other corrections of the draft: `held.md` says of `vary-3.log` a commit and a count of tests that the log does not hold.

## What held

Every input of the first two checks is right. The check worked each constant of the bound itself and found that it covers its operation; the largest
error it met was 0.067 of its bound. Every true 0 of the functions under the rule is 0. Over ordinary numbers of up to 6 digits the largest value lost
is a `STEYX` of 2.8E-16 of the largest y, and over whole numbers none is lost. Bits are equal on both targets. The logs hold every line the spec asks for.

## A trial for finding 3, not committed

`<phase>/fix-4-trial.diff`, sha256 3197af1b0cb098a9d34a32be1f38ce5f20d4e997de6791457be9f4a1d31e94aa, puts the older order back, each step with its bound.
In a copy both `KURT` values are 7bacec2's again and the 513 tests pass on the host. I ran no i686, no rows and no sweep on it.

## ASK

1. Finding 1: accept the lost value as the limit of ruling P 1 and correct the words? I recommend it: "one below some 10^-30 of what the widest distances
   of the lists alone would give". With it, the call as a test by name and as a case for part 4, and a sentence in the changelog, since 0.4.0 has it right.
   The other way is a bound that tells an exact distance from a rounded one. I have not tried it.
2. Finding 2: correct both sentences? Proposed: "numbers with decimals give 0 or the rest their doubles leave, some 10^-16 of the slope times the
   largest x, or of the largest y". The driver's lines then get xs near 1000 and 10000 too.
3. Finding 3: take the trial, with a test of both values and a row? I recommend it, since the ruling asks for no change. Or accept the move.
4. Finding 4: put the words back for the mean. A comment alone.
5. Finding 5: accept this third kind of move, for the README and the changelog?
6. The runs. If 3 is taken the code changes in one place: the rows alone, ONE dry run, a fourth logged run? And does a fourth check read only the diff
   since a9cde2c? If 3 is not taken, the changes are comments, tests and a lane of the driver.
