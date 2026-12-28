# M14 part 2 P1: the stop report after the second independent check (specs/0075)

The code has a wrong value, so the phase stops by ruling G 4. `ATANH` gives a result one
unit in the last place off for about a seventh of the numbers from 2^-54 to 2^-53 in size.
The second record commit is not made. HEAD is a7ccac9, the tree is clean, nothing is pushed.

## The finding

- `ATANH(5.690547729478042E-17)` gives 5.690547729478043e-17. The number itself is right.
- The cause is c058210 (ruling D 3): it took out the branch of `atanh` below 2^-27, which
  gave the number back. My trial showed 0 results that differ, over inputs of which the
  check counts 2 in that range. So the trial was too thin, and stop-report-3 was wrong
  to say that the branch changes nothing.
- Confirmed by me, with inputs of my own: 4000 numbers in each of the 59 ranges from 2^k to
  2^(k+1), k from -60 to -2, 236000 in all, on the host:

| Code | Not the nearest double |
|---|---|
| a7ccac9 | 859, all from 2^-54 to 2^-53 |
| f277c20, the first logged run's | 0 |
| a7ccac9 with the branch back in `atanh` | 0 |

  `<phase>/d-trial/atanh.log`, sha256
  654962277af01321a68c04d5d01f7fe2e45374cc4141d2bd6d9d71bbb96db6ed;
  its script `atanh.py`, sha256
  ea56b5e51dfe27584152920ff88067b51358ad45484ada3435f359bf0287ca6c.
  My 859 of 4000 is a higher rate than the check's 57545 of 400000. My draw, `1 + random()`,
  rounds to an even last bit three times in four; the check's is even-handed, so its rate stands.
- The other branches c058210 took out below 2^-27 (`sin`, `tan`, `asin`, `sinh`, `tanh`) are
  safe there by the check's count: 8340000 inputs each, 0 wrong.

## The runs

- The rows alone at a7ccac9: 226 as expected, 0 not, exit 0.
- The logged run at a7ccac9: 350 as expected, 0 not, 0 FINDING, exit 0; `<phase>/logged2/run.log`,
  sha256 ec9e54de6a501688ab6016c9fede6e4325e746bb22a1eb51c1ac3b50f08076dd. It is clean
  because no test holds a number in that range. It is not a run of the final code any more.
- The check: PARTLY, YES, PARTLY. Its answer, verbatim:
  `<phase>/record2/independent-check-2.md`, sha256
  723519bea76ff1e8a19dcdff172e6abf58034589f74a2376b2bd63ad0f3917d2.

## What else the check found

- The same bits on both targets for all of its inputs.
- Inputs built to fail, near the middle of two doubles: 2100 of the thirteen routines are one
  unit off, the same number at f277c20, 1057 of them of `asinh` and 1007 of `atanh`. So
  `ATAN2` is not the only one that can miss, as `precise.rs` and the README say.
- `FACT`, `COMBIN`, `PERMUT`, `GCD`, `LCM`: 219167 calls, 0 wrong, the new order of `COMBIN`
  among them. Of 3276 built to fail, 844 are one unit off, all with numbers past 2^100.
- Slips in text: stop-report-5 says "every test of the tree" where 10 tests ran, and that
  a series holds below 2^-27 in `asinh`, which has none; stop-report-4 cites a
  `margins.log` that was written over since.

## ASK

1. The branch back in `atanh`, with two reference values from 2^-54 to 2^-53, one of each sign,
   and a row that takes it out? I recommend it.
2. A test that counts more than the table: for each of the eight odd routines, some thousand
   numbers in each range from 2^k to 2^(k+1) below 2^-27, each to come back as itself? I
   recommend it. It closes the gap by the property, where a table has a few points.
3. The misses on inputs built to fail (thirteen routines; numbers past 2^100 in `COMBIN` and
   `PERMUT`): not wrong values in the sense of ruling G 4, but said in the comments and the
   record? I recommend it. Ruling A 1 claims the same bits, and they hold.
4. After it: the rows, one dry run, one logged run, and a third check of the new diff
   and the final record? The code changes, so I recommend all four.
5. The logged run at a7ccac9 is recorded as the second, and the new one as the third? I
   recommend it: it is a run that was clean over a wrong value.
