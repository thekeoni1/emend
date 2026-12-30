# M14 part 3 P5: the third check, of the final draft: `FV` and `PV` have the faults of ruling X 2 too. No record commit

The check of b1222a3 passed (<phase>/after1/after.log: 20 as expected, 0 not, 0 FINDING; sha256 5364beac...a302a314deb), so ruling X 6's three
conditions hold. The counts of ruling X 8, made with every root, are ruling W 1's in each band. The third check's answer is
independent-check-3.md: 1 of kind 1, 4 of kind 2, 7 of kind 3. It counted both runs' logs again and found no false line in run-2.log.

## What it found, and what I confirmed (1200 digits; v0.4.0 run on the same calls)

| Call | Now | 0.4.0 | Right |
|---|---|---|---|
| FV(1,60,-1000,1000) | 0 | -0 | -1000 |
| FV(0.1,360,-100,1000) | -1152 | -1152 | -1044.233050490026 |
| FV(0.5,1800,-50,100) | #NUM! | #NUM! | -100 |
| IPMT(0.5,1750,1845,0,-1E20) | 0 | -0 | -622.6000267280193 |

1. K1-1: `FV` and `PV` are `#NUM!` for an ordinary number where the growth passes the doubles. Its `PV(-0.5,1100,-500,1000)`, right -1000, I
   have by arithmetic alone, not run.
2. K2-1: `FV` and `PV` are wrong with no error where the two terms cancel. It is ruling X 2's fault at its root: the balance is `FV`.
   What is still owed after k payments, the payment rounded to the cent, is just this question, so I hold it for as grave as `IPMT`'s.
   6000 calls of mine (<phase>/k3/gen.py), the error against the payment:

| Growth (1 + rate)^k | Calls | Off by more than 1E-10 of the payment | 1E-6 | 1E-2 | The largest |
|---|---|---|---|---|---|
| below 1E4 | 4500 | 0 | 0 | 0 | 9.0E-11 |
| 1E4 to 1E8 | 578 | 293 | 0 | 0 | 9.0E-8 |
| 1E8 to 1E12 | 302 | 300 | 159 | 0 | 1.1E-3 |
| 1E12 to 1E14 | 117 | 117 | 117 | 20 | 0.10 |
| 1E14 and above | 503 | 503 | 503 | 502 | 3.4E+37 |

   Against the payment the high bands look worse than they are: there the balance itself is often huge, and near right for its size
   (FV(0.298,474,...): -3.303832029981344E+51 for -3.303832036597042E+51). Against the value the check's own table has 303 of 1146 off by
   more than a hundredth from 1E14 on.
3. K2-2: a growth or a payment below 2.2E-308 is lost in `IPMT` and `PPMT` too. The second check said so of both. My finding-periods.md left the
   two out when I put the question to you, so ruling X 4 names three functions because of my omission.
4. K2-3: the changelog and the documents do not name these faults yet; yours to write. It adds that docs/calculation.md says
   `PV`, `FV`, `IPMT` and `PPMT` differ from Excel "in the last digits", which these calls make false.
5. K2-4: the draft's opening reads as if `PV` and `FV` were mended whole. I will mend it.
6. K3-1: the module's 8582 and 1534 calls are of type 0, rates above 0, 12 to 1200 periods; the module does not say so.

## ASK

1. One more commit of comments: `FV` and `PV` join both limits of ruling X 2 with the calls above, `IPMT` and `PPMT` join X 4's, and the scope of
   the counts is said. I recommend it. No code. All of it is in 0.4.0.
2. Ruling X 6 says "one commit" of comments. May the second run stand with two, after.sh run again on the last of them, with nothing else changed
   in it but the count of commits? I recommend it.
3. `FV` and `PV` join the one piece of work of W 2 and X 3, and the changelog's sentence. The present value and the balance are the same
   equation, so one form without cancelling serves all four.
4. The draft mended on K2-3, K2-4 and the seven of kind 3. Is a fourth check due, or do I check the changed sentences against their primaries
   and say in the record that no fresh session read them? I recommend the second: each check so far has found the next limit of a formula
   that stays as it is, and the changed sentences are few.
