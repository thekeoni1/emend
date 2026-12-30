# M14 part 3 P2: the logged run is clean, the independent check found a fault of MIRR

STOPPED before the record commit. The tree is clean at 808dae6. The fix is a patch
outside the tree, tried, and needs your word.

- Logged run at 808dae6: 540 as expected, 0 not, 0 findings, exit 0.
  `<phase>/logged/run.log`, 4592 lines, sha256
  e1162200ea4c1d522d9778c230c191f4d79b7b6c8d940648bfd49de2b61985f2; driver f5c08e45...d9e5ad5a.
- The check's answer: `<phase>/independent-check-1.md`, sha256
  0d101100cbf2743c69c88bda195902ae12bd6e4bb5452f903695e2435a21ce32.

## 1. The fault (kind 1): MIRR over a long flow whose income is late

-100, then zeros, then 110 in the last row. A number comes out, no error:

| Call | 808dae6 | right, and the patch |
|---|---|---|
| MIRR(A1:A7600,0.1,0.1) | 1.2542542201859016E-5 | 1.254254211331E-5 |
| MIRR(A1:A7800,0.1,0.1) | -2.22686491167636E-6 | 1.222089526747E-5 |
| MIRR(A1:A675,0.1,2) | 1.2620032382E-4 | 1.414197611527E-4 |
| MIRR(A1:A1075,0.1,1) | 0 | 8.874712196820E-5 |

The code brings the income to the first place. There its discount falls below the
normal doubles and keeps few bits, or none. I knew this end of the range only as
"past the doubles", and my test had income in every row, which hid it.

**The patch** (`<phase>/mirr.diff`, sha256
87f6f928c4f062e91afca258739e4226f3414f537cab5f1f3722c0798c712519, 3 files):
each sum is brought to the place of its own first value (its last one at a rate
below 0), so one discount is always 1 and none is above 1. The growth from there is
kept as a logarithm. `with_root` goes; `Growth` gets `of`, `over`, `and` and `root`.
Rates below -1 keep the formula.

Tried on both targets: 569 tests (one new), clippy clean, 153 of 153 rows fail
their named test. The same bits in 65798 calls. The check's own reference finds
no ordinary MIRR value wrong; the one it lists is 3.6E-11 off next to 0, terms that cancel.
At amounts near 1E308, 59 more of 1000 calls are `#NUM!`: most gave a wrong -1
before, a few a right number. That is inside the stated limit.

The same class elsewhere: `XNPV`, `NPV` and `IRR` bring to the first place by
definition, and there so small a term is so small in the result too. No change.

## 2. My score did not judge the values of nine functions

`eleven.py` compared kinds of result, and values only for the cumulative two. The
check tripled every number of the nine and it still passed. So the logged line "every
rule holds in 65678 calls" says less than it reads, and my stop report repeated it.

The mended score holds each value to 1E-12 of the sum of its terms' sizes, and counts apart
the calls with an argument above 1E150 or below 1E-150 that lose digits. Over 120 new
calls of late flows and the old ones: 808dae6 fails with 46 values, all of MIRR; the patch fails
none; with the nine's numbers changed as the check did, 29085 fail. The driver gets that as a control.

## 3. Words, in the same patch

- K1-2: the claim of `paid` is for periods BELOW 2^190, not up to it. At 2^190 exactly a
  rate under 2^-600 can give 0. The stop report and ruling K 4's reading of it say "up to".
- K1-3: a step below the least normal double loses digits or is 0
  (`EFFECT(1E-17,1E307)` is 0). The module now says so.
- `paid`: a result exactly on a middle can take the odd double, but for the first period's interest.
- `MIRR`: when a root of a number below 0 is `#NUM!`; `DB`: the order of its errors.

808dae6's message says three branches show only by the assertions. It is false for
`MIRR`'s ratio: `past_the_doubles_is_num` fails too. I tried the named tests alone. The patch
removes that branch, and the record will say it. The README's other loose places are corrected there.

## ASKs

1. The word to commit the patch, with a message naming the check's finding.
2. "Below 2^190" in the claim, in place of "up to".
3. The mended score and its control in the driver, all rows and lanes tried, then a
   SECOND logged run, a second check held to the patch and the first check's findings, and the record commit.
