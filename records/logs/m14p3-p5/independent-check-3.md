# The third independent check of M14 part 3 P5 (specs/0076, rulings S to X)

Counts: kind 1: 1. Kind 2: 4. Kind 3: 7. No line of `run-2.log` or `after.log` that I tested is false.

## How independent this was

- A fresh session with the brief and the given files only. I built emend-calc from the given source and worked
  expected values from the time-value equation in 120 to 400 digit decimals, on the doubles that the call holds.
- Not independent: before I made my calls I had read the draft, the rulings, the diff, the three findings and both
  earlier checks. K1-1 and K2-1 follow a line of thought that finding-periods.md opens (the balance is `FV`).
- I did not run i686, LibreOffice, Excel, the size or the test suites; those are read from the logs. v0.4.0 was not
  given; "before the fix" below is the given source with ruling V's three lines put back, which I built.
- One slip of mine: I first made `results.txt` again without the tool's `excel` argument and with a stale binary, and
  it differed. Done as the driver does it, it is the same byte for byte. The builds are deleted.

## Kind 1

K1-1. **`FV` and `PV` give `#NUM!` for ordinary numbers, and every sentence that states this limit leaves them out.**
  The module and the draft name `PMT`, `IPMT` and `PPMT` alone.
  - `FV(0.5,1800,-50,100)` is `#NUM!`; right is -100 (the payment is the interest, so the balance stays).
  - `PV(-0.5,1100,-500,1000)` is `#NUM!`; right is -1000.
  - `FV(0.5,1800,0,0)` is `#NUM!`; right is 0.
  The growth passes the doubles and two infinite terms, or 0 times one, make no number. Before the fix the same. It is
  what the second check's K1-1 found for `PMT`, and I give it the same kind for the same reason: the module calls
  `#NUM!` the answer for "a result that is not a finite number", and these are finite. The calls are extreme.

## Kind 2

K2-1. **`FV` and `PV` themselves can be wrong with no error at long terms; the limit names `IPMT` and `PPMT` alone.**

  | Call | Given | Right |
  |---|---|---|
  | `FV(1,60,-1000,1000)` | 0 | -1000 |
  | `FV(0.1,360,-100,1000)` | -1152 | -1044.233050490026 |
  | `FV(1,50,-1000,1000)` | -1024 | -1000 |
  | `PV(-0.5,60,-500,1000)` | 0 | -1000 |

  This is ruling X 2's own fault: `B(j)` is `FV`, "the difference of two terms". A user asks it as the balance of a
  loan. 8000 calls of mine, `FV(rate, j, the payment to the cent, pv)`, by the growth over j, relative to the value:

  | Growth | Calls | Off by more than 1E-6 | 1E-2 | The largest |
  |---|---|---|---|---|
  | below 1E4 | 5400 | 0 | 0 | 3.2E-9 |
  | 1E4 to 1E8 | 847 | 0 | 0 | 7.6E-8 |
  | 1E8 to 1E12 | 458 | 38 | 0 | 8.4E-5 |
  | 1E12 to 1E14 | 149 | 39 | 1 | 1.1E-2 |
  | 1E14 and above | 1146 | 307 | 303 | 57 |

  The only sentence that covers it is "where terms cancel a result can lose digits", which the second check (K2-1)
  held too weak for a result with no right digit. If planning does not take it as cover, this is a kind 1. Before the
  fix the four values are the same. It belongs in the module, the draft, and the one piece of work of rulings W 2 and
  X 3.

K2-2. **`IPMT` and `PPMT` lose an underflowed growth too, and it can be an ordinary number that is lost.** The module
  and the draft state the 2.2E-308 limit for `PV`, `FV` and `PMT`; the second check's K2-2 named `IPMT` and `PPMT` as
  well, and that half is dropped with no word.
  - `IPMT(0.5,1750,1845,0,-1E20)` is 0; right is -622.6000267280193. `PPMT` of the same is 0 for 622.6000267280193.
  - `PPMT(0.1,7000,7800,0,-1E36)` is 75.56302472090671; right is 69.8971049618578.
  With a present value of 0 nothing cancels here, so the stated reason ("the difference of two terms") is not the
  cause. The payment is lost near 1E-305 and then multiplied by a growth near 1E308. The words "both can be wrong with
  no error" do cover the values, so this is a kind 2 and not a kind 1.

K2-3. **The half of rulings W 3 and X 3 on the changelog and the documents is not carried out, and the draft does not
  say so.** They say "the changelog and the documents name" `RATE`'s fault, and `IPMT` and `PPMT` beside it. In the
  given tree neither `CHANGELOG.md` nor `docs/` names a long term. `docs/calculation.md` still says that `PV`, `FV`,
  `IPMT` and `PPMT` differ from Excel "in the last digits". The draft should say that this is outstanding, and whose
  it is.

K2-4. **The draft's opening is narrower than what is known.** "`RATE` has the same fault at long terms, and `IPMT` and
  `PPMT` a worse one: stated limits" tells a reader that `PV` and `FV` are mended. They are mended where a small
  growth is lost and not where terms cancel (K2-1). "For part 4" likewise lists `PMT`, `IPMT` and `PPMT` only.

## Kind 3

K3-1. The module gives "Of 8582 calls ..." with no word that they are type 0, at rates above 0, 12 to 1200 periods.
  The draft has it. For type 1 I found 2.5E-12 of the payment below a growth of 1E4, over the module's 2.3E-12.
K3-2. The primary's largest is 2.23E-12. The module's "more than 2.3E-12" is right; ruling X 2's "none ... more than
  2.2E-12" is false by a hair; the draft's 2.2E-12 is a rounding. The record could say why module and draft differ.
K3-3. A test's comment, "wrong from the ninth digit on or 0", is not true of all ten calls. `FV(-0.1,200,0,-1000000)`
  was wrong from the seventh, `IPMT(-0.1,300,400,1000)` from the fourth (2.0872E-12 for 2.0821E-12).
K3-4. The size table: "the part before the fix ... 25268" cannot be had from the rows shown (542860 less 517608 is
  25252). The first logged run's own start was 385384 and 517592 (`run-1.log` 4075), which the table leaves out.
K3-5. "It costs last figures alone, at most 1.9E-12 of the rate" leaves out one of the 34425 calls that
  `rate-score.txt` counts as wrong now and refused with the growth itself (every rate solves it), and 12 wrong both
  ways. `finding-rate.md` explains both.
K3-6. `RATE`'s bound of 1E6 is soft. In 4000 calls of mine one below it was wrong by more than 1E-10, by 1.3E-10:
  `RATE(60,-0.038153,0.1499192267977766,127770,1,0.38448)`, a ratio of 8.5E5, gives 0.320400000042233 for 0.3204. The
  module's "about" covers it; the draft's 0 of 2955 is true of its own sample.
K3-7. "Counted again with every root": `rate-roots.py` looks for roots with 1 + rate from 1E-6 to 1E4. Say the range.

## 1. Does the diff do what the spec says, and nothing else

Yes. Outside comments and tests: one function and three lines. Seven new tests in emend-calc, one in calc-survey. I
found nothing the rulings do not ask for. Ruling X's items:

| Item | Carried out |
|---|---|
| 1 | yes, da919d9 stands |
| 2 | yes, in the module and the draft; its reach is too narrow (K1-1, K2-1) |
| 3 | in the draft; changelog and documents not (K2-3) |
| 4 | yes, for the three it names (K2-2) |
| 5 | yes, the four cases and the missing case are in the draft; the case file is unchanged |
| 6 | yes, below |
| 7 | yes, both parts |
| 8 | yes; the counts are ruling W 1's: 364 wrong, 1380 refused of 3045, none wrong of 2955 |

## 2. Do the logs hold what the spec requires

Yes. Counted by me, as expected / no / FINDING raised: `run-1.log` 635/0/0 (4162 lines), `run-2.log` 669/0/0 (4336),
`after.log` 20/0/0 (1814), `trial-2.log` 667/1/0, `dry.log` 614/0/0. The two false count lines of `run-1.log` are
named. Ruling X 6 holds by `after.log`: one commit of comments (the spec's commit apart); `crates` without comments is
e744c9d's; nine gate steps, and 615, 154 and 31 tests on both targets. Could it pass on a commit that changed code? I
see no way: the two commits may touch the spec and `financial.rs` alone, each changed line must begin `//!`, the file
less its comment lines must be the same, and a planted number is seen.

## 3. Is every number and string of the draft in a primary

Yes, but for the points above. Checked: all 44 sha256 of the two tables; every line number cited; the 48 rows of the
function table against `compare.txt` (650, 404, 209, 37); 169, 106, 1, 86, 31, 11; 28, 4, 2; the causes 41, 4, 3, 1,
12, 2; the 71 by hand; 355, 39, 13; the sizes and differences but K3-4; both tables by band; what is said of the two
earlier checks (3, 5, 7 and 1, 5, 6). Of the first trial's sha256 only the first eight digits are in a file given
(`stop-report.md`).

## By my own means

- The module's calls of `PMT`, `IPMT`, `PPMT` and `PV` give what it says, and its right values are right: -495, -250,
  -2.008629832016363, -45926.916508492286, 1E-20. So do its calls of `NPV` and `RATE`.
- 24000 random calls of the five functions, both types, rates 1E-11 to 0.3 and -0.001 to -0.899. `PV`, `FV` and `PMT`
  are within 2E-15 of their largest term, but for underflow. `IPMT` and `PPMT` follow the draft's bands, type 1 too,
  but that 2 of 52 calls of type 1 with a growth of 1E12 to 1E14 were off by just over 1E-2 (1.2E-2).
- 6000 calls of `CUMPRINC` and `CUMIPMT`, to 1200 periods, both types: none off by more than 1.2E-16 of its value.
- `RATE`, 4000 calls of my own seed: from 1E6 on 272 wrong and 915 refused of 2039 (13 and 45 percent; the draft's are
  12 and 45). Below, 1 of 1961 (K3-6). Ruling W's figures hold.
- `results.txt` made again byte for byte, and with `exact.py` 344 the same and 63 misses.
