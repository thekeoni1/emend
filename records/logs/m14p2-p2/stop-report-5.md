# M14 part 2 P2: stopped by the second independent check (specs/0075, rulings M 7, N 5 and O 5)

The second logged run is clean, and the second check then found wrong values. I gave them again through the
evaluator: they are right. No record is committed, nothing is pushed, and the code is not changed.

## Done under ruling O

- 5451e8d: ruling O, the spec at sha256 76f8f1936385fefb5b7a51e2205623141e693035da255f5664a982e35b432910. Tip, tree clean.
- The ONE logged run at 5451e8d, the code of 7bacec2: 749 as expected, 0 not, 0 FINDING, exit 0.
  `<phase>/logged2/run.log`, sha256 ec1bd488c1dd382a420322e05ca366a583fd8dba4d5b83387eaae4c7c51ff35e. Its driver: sha256
  39ceb65dcdd785638442f16976c3e82c588d48417ae40b616f2f9324efdcc4a5.
- The check: `<phase>/check2/answer.md`, sha256 734ee0059dc913ed573ff59e539d6df3e09e9192d08b1a35c4bd43dd9c581b54.
  Its brief: `<phase>/check2/brief.md`. The draft record: `<phase>/record`.

## The wrong values

| Call | 39461a2 | 45ee742 | 7bacec2 | True |
|---|---|---|---|---|
| 1. `STEYX`, xs 34485754, 33335965, -5515018, ys 104041843, 100592476, -15960473 | - | 0 | 6.90101989079145E-9 | 0 |
| 2. `CORREL` of 0.8, 0, 0.4, 0.1 and 0.2, 0.2, 0.8, 0.4 | 0 | -2.5261492308782018E-33 | the same | 0 |
| 3. `TRIMMEAN` of 1E308, -1E308, 1E-10 at 0 | - | 3.3333333333333335E-11 | 3.33333360913457E-11 | 3.3333333333333335E-11 |

1. A line of large whole numbers. The check found no miss for xs up to 10^6, 606 of 6000 lines at 10^7 (657 at 45ee742), and
   1167 at 10^8 (648). The products pass what a pair holds. The rest stays below 10^-15 of the ys. My sentence in
   `numeric.rs`, "Points on a line give 0 over whole numbers", has no bound and is false.
2. The covariance is 0 for the doubles too, so ruling O 2's reason does not cover it. The module's limit on terms that
   cancel does. The remedy made such cases rarer: 129 to 111, 24 to 3 and 27 to 6 in the check's three sets.
3. The remedy's scaling sends the small number below the doubles. It is under the stated limit, and new with the
   remedy. I had seen that the scaling could do this when I wrote it, took the limit as enough, and did not
   report it. I should have.

## What else the check found, all of it right

- Its first question, PARTLY: the limits are not fully rewritten. "While the sums stay below 2^53" must say the sums of
  squares of the distances times the count. The limit below 2^-1021 is not stated for `GEOMEAN`; the first check had
  said so, and I passed over it.
- Its second question, YES. Its third, PARTLY, of the draft README:
  - "some 1E-17" for decimals is too small: `decimals.log` goes to 3.8E-16 for `CORREL` and 3.7E-14 for `SLOPE`;
  - the limit on terms that cancel is not only "over numbers no double holds";
  - line 6933 of the run is left out: over one decimal below 1, 87 of 50462 results miss and 10 true zeros are not 0.
    stop-report-4.md left it out too;
  - the log of `STEYX` on lines has xs of 1 to 80, before they are divided for decimals, and the text does not say so.
- stop-report-4.md says the numbers over decimals are the doubles' own value but for last digits. Value 2 shows a
  case where the doubles' own value is 0.
- Held: the first check's inputs, all right now; equal bits on both targets; no finding against 39461a2 over ordinary
  numbers; no finding on the rules of the 23; its own count for ruling O 2 agrees in kind.

## A trial for value 3, not committed

`<phase>/fix-3-trial.diff`, sha256 dff40663d89207816ebeacabf9eec5490feb74d4bfe34bf4aca013ad140639ca.
`TRIMMEAN`'s mean scales by 2^100, and only where the largest number is from 2^900 up or below 2^-899. In a copy the
value of the table is right, 1E301, 2E301, 3E301 still give 2E301, and the 505 tests pass on the host. I did not run i686, the
rows, or the check's sweeps on it.

## ASK

1. `STEYX` over large whole numbers: accept it as a limit and correct both sentences with the bound? I recommend it. To be 0 there
   needs sums of more than two doubles; I have not tried them. The other way is to give 0 for a rest too small for a pair to have a right
   digit of it; that is a rule no page states.
2. `CORREL` and its like over decimals: accept value 2 as the same limit, say so in the docs, and add that pair to part 4's cases?
   I recommend it.
3. `TRIMMEAN`: take the trial, with a test for the call and the rows for its terms? I recommend it.
4. State the limit below 2^-1021 for `GEOMEAN`. A comment alone.
5. Which runs follow, and does a third check read only the diff since 7bacec2?
