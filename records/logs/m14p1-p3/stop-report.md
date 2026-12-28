# specs/0074 P3: stop report after the dry run

2026-12-28, the implementing session. The ONE dry run of ruling L 10 passed:
282 checks and controls as expected, 0 not, 0 FINDING, exit 0. Nothing is
pushed; origin main is dd3c9f7, local is 23 ahead, the tree clean.

Log `<phase>/dry1/run.log`, 2498 lines, sha256
8f65a36f85be7726cadf6a7846b5ae4488288308ba137a379c5e0039375d9263. It ran at
d9a3a62 from 03:04:13Z to 03:16:25Z. Driver `<phase>/scripts/m14p1-p3-run.sh`,
sha256 d2ec2690b82fc42c8f7fb7df8439aef419883d36c9c50ebcc72c8fe896b4e038.

## Commits

- d95e6a7: ruling L, specs/0074 at planning's hash.
- d9a3a62: P3's code with P2's six tests, 18 files, all under
  `crates/emend-calc/src`.

## What the log shows

| | Line |
|---|---|
| recalc.rs, recalc/book.rs and graph.rs do not change; NEWER and not_yet_computed are gone | 499, 501 |
| gate steps 1 to 8, and step 9 | 508 to 517, 527 to 528 |
| emend-calc 429, calc-survey 149, ref-survey 31, on both targets | 986 to 1869 |
| core budget 420120, unchanged | 1961 |
| 21 removals, the named test failing each time; the copy with nothing removed passes | 1974 to 2176 |
| the 254 lines, each 0 or unproven; the rest is Milestone 12's base byte for byte | 2482, 2484 |
| the corpus equals its manifest before and after; copies deleted | 2180, 2487, 2488, 2491 |

emend-calc had 408 tests: 23 are new, six of them P2's (`p2_...`), and two
that tested the removed list are gone. `--whole` never calls `recalculate`
(ruling F 4); that path is held by tests alone. The corpus counts prove that
nothing older changed, not that the 17 are right: the corpus calls none.

## The test that fails without each new place or check (rulings K 3, L 10)

| Removed | Test, under `eval::` |
|---|---|
| P2: XLOOKUP's lookup area, its return area, XMATCH's area, as array places | `lookup::xlookup::tests::p2_an_expression_over_an_area_is_refused_as_an_array_argument` |
| the COVARIANCEs' first and second array places; COVARIANCE.S's check of one pair | `numeric::tests::covariances_errors` |
| PERCENTILE.INC's and QUARTILE.INC's array place, shared with the older names | `functions::tests::a_second_name_gives_what_the_older_one_gives` |
| the significance's size, written empty, 0; the mode for n below 0 alone | `math::tests::ceiling_math_and_floor_math_by_sign_and_mode` |
| ISOWEEKNUM's refusal of a boolean | `dates::tests::isoweeknum_is_weeknums_type_21` |
| DAYS's text branch, its check of the range | `dates::tests::days_from_the_second_date_to_the_first` |
| the weekend written empty, a boolean, the number, the length, the character | `dates::tests::a_weekend_not_listed_and_the_order_of_errors` |
| WORKDAY.INTL's check of seven days off | `dates::tests::workday_intls_other_rules` |

Not tried by removal: the argument limits in the table, the order of errors,
and COVARIANCE.P's no pair (its removal row keeps that check). Each has an
assertion in the tests named above.

## The readers of what changed (ruling D 6)

| Changed | Readers | What each does now |
|---|---|---|
| `FUNCTIONS`, `find` | `eval.rs` 1308 (`call`); 1454, 1463 (`reference_or_literal`) | `call` computes the 17; the other two still admit INDEX, OFFSET and INDIRECT alone |
| | `graph.rs` 490 (`function_name`), 652 | the 17 are plain functions; an edge under one of the eight has the older name |
| | `calc-survey` `main.rs` 1204, `compare/whole.rs` 269, 293 | eight more lines a function in `--whole`; a cell calling one of the 17 is evaluated |
| `known` | `recalc.rs` 749 (`classify`) | the same answer for all 31 |
| `call`'s array places | `call` | both arguments of the COVARIANCEs added |
| `aggregate::rank` | `aggregate.rs` 175, 176 | RANK and RANK.EQ as before; RANK.AVG |
| `numeric::pairs` (not changed) | `numeric.rs` 201, 236 | SLOPE, INTERCEPT, CORREL as before; the COVARIANCEs |
| `math::multiple` (not changed) | `math.rs` 151 to 153, 167 | CEILING, FLOOR, MROUND as before; the two .MATH |
| `week_num` (not changed) | `dates.rs` 692, 694 | WEEKNUM as before; ISOWEEKNUM |
| `text_to_date` (not changed) | `dates.rs` 585, 990; `criteria.rs` 205, 243; `eval.rs` 1614; `calc-survey` `compare.rs` 1177, `compare/criteria.rs` 114 | as before; DAYS (990) |
| `network_days`, `work_day` | `dates.rs` 573, 571 | the older two pass Saturday and Sunday; the two .INTL their weekend |
| `add_working` | `dates.rs` 1187, 1211, both in `work_day` | takes the days off |
| `Class::ALL` | `calc-survey` `compare.rs` 195, `compare/whole.rs` 254, `proof.rs` 33 | 23 keys |

## LibreOffice, beside the acceptance

The note's 233 cases through this code (`<phase>/note-probe/ours-read.txt`, in
no log): 176 agree, 57 differ or are refused. I read the 57 against the note;
they follow from its rules. One is not in its section 6:
`WORKDAY.INTL(DATE(2012,1,1),-5.9,1)` is 40903 here and 40900 in LibreOffice,
which rounds the days down; the rules truncate toward 0, as WORKDAY's do. P4
should expect it.

## Other

- `lib.rs` still says 141 functions. It is a document's figure, so I left it
  for part 4 with the others.
- The driver was tried first on fictional files with the gate and test lanes
  stubbed. That found two faults of the driver, fixed before the dry run: a
  P2 record's file name wrong in the chain, and the search for `NEWER`
  matching the word "newer".

No ASK. STOP: I wait for planning's reading and the word for the logged run.
