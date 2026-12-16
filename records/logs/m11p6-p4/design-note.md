# P4 design note: the release texts, the manifests and the packaging of 0.3.0

Spec: `specs/0066-excel-check-and-release-0-3-0.md`, section "The release
texts and the manifests (P4)", ruling A 11 to A 13, ruling O. Written at
HEAD d41d579 (tree clean), outside the tree. No code and no text in the
tree changed for it.

What I built for it: `cargo doc -q -p emend-calc --no-deps` into the
repository's own target (O 7), for section A's list. The target grew by
51388 bytes (22553605395 to 22553656783, `du -sb`). Nothing else was
built, and no packaging command was run.

Sections: A T15's list. B T14's plan. C the 52 functions. D the limits.
E the figures. F the outlines. G the packaging dry run. H the order of
P4's commits and its runs. I questions for planning.

## A. T15: every public item

### A 1. emend-calc (from rustdoc at d41d579: `target/doc/emend_calc/all.html` and each item's page)

Modules: `eval`, `eval::aggregate`, `eval::area`, `eval::criteria`,
`eval::dates`, `eval::functions`, `eval::lookup`, `eval::names`,
`eval::numeric`, `eval::table`, `eval::text`, `graph`, `parser`,
`recalc`, `value`. Five of them (`aggregate`, `criteria`, `lookup`,
`numeric`, `text`) are public and hold no public item: their pages carry
only the module text. `recalc::book` is private.

Re-exports: `eval::Epoch` (`emend::dates::Epoch`), `eval::Area`
(`eval::area::Area`), `eval::Table` (`eval::table::Table`).

Functions (11): `parser::parse`, `parser::print_back`, `eval::evaluate`,
`eval::dates::text_to_date`, `graph::build`, `graph::run`,
`recalc::recalculate`, `value::compare`, `value::general`,
`value::text_to_number`, `value::text_to_number_in_arithmetic`.

Constants (11): `parser::MAX_DEPTH` (64), `eval::names::MAX_DEPTH` (16),
`eval::names::MAX_NAMES` (4096), `eval::names::MAX_READS` (4096),
`eval::area::MAX_ROW`, `eval::area::MAX_COLUMN`,
`eval::area::MAX_UNBOUNDED` (100000), `eval::functions::FUNCTIONS` (the
52, with their argument counts), `graph::MAX_EDGES` (1 << 22),
`graph::MAX_TRIES_PER_CELL` (8), `value::MAX_TEXT` (32767).

Traits (3), with methods (a method with a default in parentheses):
- `eval::Cells`: `value`; (`date_system`, `holds_subtotal`, `name`,
  `own_cell`, `row_state`, `table`, `today`, `used`, `workbook_name`).
  `workbook_name` is ruling H 4's one new method after J 11.
- `graph::Book`: `name`, `sheet`, `table`; (`workbook_name`).
- `graph::Evaluate`: `attempt`, `left`; (`component`).

Structs (23), with public fields or methods:
- `parser`: `Formula` {expr, trailing}; `Token` {at, space, text};
  `Step` {kind, op, right}; `Argument` {comma, value}; `Element` {comma,
  value}; `Row` {elements, semicolon}; `Array` {close, open, rows};
  `Refusal` {at, class}.
- `eval`: `Sheet` {name, sheets, workbook; `named`}; `Cell` {column,
  row, sheet}; `Refusal` {at, class, function}; `area::Area` (methods
  `from_values`, `rows`, `columns`, `top_left`, `is_array`, `value`,
  `extent`, `sub_area`); `area::Refused`; `area::Unbounded`;
  `table::Table` {bottom, columns, header, left, right, sheet, top,
  totals; `new`}.
- `graph`: `Graph` (methods `precedents`, `vias`, `order`, `on_cycle`,
  `edge_count`, `component`, `members`, `component_count`); `Node`
  {column, formula, row, sheet}; `Via` {call, in_name, through};
  `Component` {capped, cells, cycle, index, left, tries};
  `TooManyEdges`.
- `recalc`: `Edit` {cell, sheet, to}; `At` {cell, sheet}; `Report`
  {fed, flag, kept, unchanged, written}.

Enums (17), with variants:
- `parser::Expr` (Array, Boolean, Call, Chain, Error, Group, Name,
  Number, Percent, Prefix, Reference, Structured, Text);
  `parser::Binary` (15 operators); `parser::Prefix` (Minus, Plus);
  `parser::Class` (9 refusal classes; `ALL`, `key`).
- `eval::Class` (17 refusal classes, `name_area` the 17th; `ALL`,
  `key`); `eval::RowState` (Filtered, HiddenByHand, Shown);
  `eval::Epoch` (Y1900, Y1904; `of`); `eval::dates::DateText`
  (NotADate, NotRead, Serial, TodayNotGiven);
  `eval::functions::Function` (52 variants).
- `graph::Attempt` (Done, Waits); `graph::Through` (Reference, Table).
- `recalc::To` (Boolean, Formula, Number, Text); `recalc::Class` (Kept,
  Refused, Stale, Unwritable); `recalc::Flag` (Set, Untouched);
  `recalc::Error` (InFormulaGroup, NoSuchSheet, Read, TooManyEdges).
- `value::Value` (Boolean, Empty, Error, Number, Text; `number`,
  `to_number`, `to_text`); `value::ErrorValue` (15 errors; `ALL`,
  `text`, `from_text`).

emend's types in emend-calc's public interface: `recalculate` takes
`emend::package::Package<R>` and `Option<emend::dates::DateTime>`;
`Edit` and `At` hold an `emend::CellRef`; `eval::Epoch` is emend's. A
semver break of those types in `emend` is one in `emend-calc`.

### A 2. emend, the feature `numfmt` (source, `#[cfg(feature = "numfmt")]`)

- `emend::numfmt` (module) and `emend::numfmt::render(code: &str,
  value: f64, epoch: Epoch) -> Option<String>`. Nothing else
  (m11p4-p2 README line 34 says the same).

### A 3. emend, the feature `cache`

- `emend::cache` (module): `cache::Cached` (Number, Text, Boolean,
  Error; method `check`), `cache::ERRORS` (the 15 texts), and the
  re-export `emend::Cached`.
- On `Package<R>` (package.rs lines 6807, 6829, 6855):
  `set_cached_value(part, reference, value: Cached)`,
  `set_formula_with_value(part, reference, formula, value)`,
  `replace_formula(part, reference, value: Value)`.

### A 4. Readings for planning's ruling on the names (no change made)

1. The five empty public modules. Proposal: make them private (`mod`),
   their module text kept as comments, so 0.3.0 does not publish five
   empty pages. Each holds functions reached only through `evaluate`.
   A code commit in `emend-calc` alone; no test changes.
2. `value::text_to_number` (the criteria's reader) and
   `value::text_to_number_in_arithmetic` are both public. Keep both: the
   ruling J 9 split is a rule the documents state.
3. `graph` is the order of a whole workbook's formula cells, public so
   that the survey tool (`tools/calc-survey`) uses it. Keep it public:
   the survey is a consumer outside the crate.
4. Otherwise no rename proposed. The names are public from 0.3.0
   (A 12).

## B. T14: the floor, the msrv check and its workflow

1. `crates/emend-calc/Cargo.toml` gets `rust-version = "1.89"` in its
   `[package]` table, written once, quoted, with the comment emend's
   manifest has. It stops inheriting the workspace's 1.98.1.
2. `scripts/msrv.sh` takes one or more crate manifests, by default
   `crates/emend/Cargo.toml` and `crates/emend-calc/Cargo.toml`. It reads
   each manifest's `name` as it reads `rust-version`, and runs the eight
   commands with `-p <name>`. A line per command as now, then
   `PASS msrv <name> <version>` per crate and one last `PASS msrv` or
   `FAIL msrv`. emend-calc has no feature of its own: its
   `--all-features` builds are the same as its no-feature builds, kept
   for one form.
3. `.github/workflows/msrv.yml`: the install of 1.89 is unchanged; the
   run step stays `scripts/msrv.sh`, which now covers both crates. Its
   head comment names both.
4. `scripts/check.sh` hygiene: `msrv_versions` reads emend-calc's
   manifest as well; the four readings (two manifests, workflow,
   README) must be one value. Its positive controls gain a second
   manifest, and a control with the second manifest moved must be
   refused.
5. The README keeps exactly one "with Rust 1.89" (the hygiene reads one):
   "emend and emend-calc build with Rust 1.89 and later [3]."
6. The trial: the dry run runs `scripts/msrv.sh` with the installed
   1.89 (on this machine: `rustup toolchain list` shows 1.89; the i686
   target is checked by the script, which never installs). A construct
   1.89 refuses is changed in `emend-calc` (A 11) in its own commit
   before the logged run. Its build goes into the one phase target.

## C. The 52 functions

Proof rule. Corpus: an Excel-written cell calls the function and agrees
under `--whole` (`records/logs/m11p5-p3` README item 11; ruling I 11 of
specs/0065). Excel check: every case of its F item in
`records/logs/m11p6-p3b/comparison-set11.txt` (mode `excel11`, emend's
values at b0a48f4 against round 2's Excel values) agrees (same,
same_double or 15 digits), or is refused under a limit the documents
state. Read by a script from those two files; no case was typed.

| # | Function | Proved by | Evidence | Excel cases calling it (excel11, P3b rows) |
|---|---|---|---|---|
| 1 | IF | corpus | an Excel-written cell agrees under `--whole` (m11p5-p3 run.log line 2748) | 12: refused 3, same 2, same_double 7 |
| 2 | IFERROR | corpus | an Excel-written cell agrees under `--whole` (m11p5-p3 run.log line 2749) | 7: same 2, same_double 5 |
| 3 | AND | corpus | an Excel-written cell agrees under `--whole` (m11p5-p3 run.log line 2750) | 6: same 6 |
| 4 | NOT | Excel check | F01: 16 cases, F01a to F01t014; same 16 | 18: same 18 |
| 5 | TRUE | Excel check | F02: 4 cases, F02a to F02t003; same 2, same_double 2 | 4: same 2, same_double 2 |
| 6 | FALSE | Excel check | F03: 2 cases, F03a to F03t001; same 2 | 2: same 2 |
| 7 | NA | corpus | an Excel-written cell agrees under `--whole` (m11p5-p3 run.log line 2754) | 22: refused 1, same 20, same_double 1 |
| 8 | ISNUMBER | corpus | an Excel-written cell agrees under `--whole` (m11p5-p3 run.log line 2755) | 3: same 3 |
| 9 | CHOOSE | corpus | an Excel-written cell agrees under `--whole` (m11p5-p3 run.log line 2756) | 5: same 4, same_double 1 |
| 10 | ABS | Excel check | F04: 11 cases, F04a to F04t010; same 2, same_double 9 | 12: same 2, same_double 10 |
| 11 | MOD | Excel check | F05: 16 cases, F05a to F05t014; same 7, same_double 9 | 18: same 8, same_double 10 |
| 12 | ROUND | Excel check | F06: 25 cases, F06a to F06t023; digits_15 2, same 2, same_double 21 | 29: digits_15 2, same 2, same_double 25 |
| 13 | SUM | corpus | an Excel-written cell agrees under `--whole` (m11p5-p3 run.log line 2760) | 25: refused 2, same 4, same_double 19 |
| 14 | AVERAGE | Excel check | F07: 5 cases, F07a to F07t004; same 1, same_double 4 | 7: same 1, same_double 6 |
| 15 | MIN | Excel check | F08: 6 cases, F08a to F08t006; same_double 6 | 6: same_double 6 |
| 16 | MAX | Excel check | F09: 4 cases, F09a to F09t004; same_double 4 | 4: same_double 4 |
| 17 | COUNTA | Excel check | F10: 7 cases, F10a to F10t006; same_double 7 | 8: same_double 8 |
| 18 | LARGE | Excel check | F11: 17 cases, F11a to F11t014; same 9, same_double 8 | 20: refused 1, same 9, same_double 10 |
| 19 | RANK | Excel check | F12: 12 cases, F12a to F12t012; same 3, same_double 9 | 14: same 4, same_double 10 |
| 20 | SUBTOTAL | corpus | an Excel-written cell agrees under `--whole` (m11p5-p3 run.log line 2767) | 10: same 2, same_double 8 |
| 21 | SUMPRODUCT | Excel check | F13: 14 cases, F13a to F13t012; same 4, same_double 10 | 21: refused 1, same 5, same_double 15 |
| 22 | SUMIF | corpus | an Excel-written cell agrees under `--whole` (m11p5-p3 run.log line 2769) | 2: same_double 2 |
| 23 | SUMIFS | corpus | an Excel-written cell agrees under `--whole` (m11p5-p3 run.log line 2770) | 1: same_double 1 |
| 24 | COUNTIF | Excel check | F14: 51 cases, F14a to F14t043; same_double 51 | 69: refused 2, same_double 67 |
| 25 | COUNTIFS | Excel check | F15: 5 cases, F15a to F15t005; same 1, same_double 4 | 5: same 1, same_double 4 |
| 26 | AVERAGEIF | Excel check | F16: 5 cases, F16a to F16t004; same 2, same_double 3 | 5: same 2, same_double 3 |
| 27 | INDEX | corpus | an Excel-written cell agrees under `--whole` (m11p5-p3 run.log line 2774) | 26: same 3, same_double 23 |
| 28 | MATCH | corpus | an Excel-written cell agrees under `--whole` (m11p5-p3 run.log line 2775) | 7: same 2, same_double 5 |
| 29 | VLOOKUP | corpus | an Excel-written cell agrees under `--whole` (m11p5-p3 run.log line 2776) | 3: same 1, same_double 2 |
| 30 | ROW | corpus | an Excel-written cell agrees under `--whole` (m11p5-p3 run.log line 2777) | 21: same_double 21 |
| 31 | ROWS | Excel check | F17: 6 cases, F17a to F17t005; same 1, same_double 5 | 10: refused 1, same 1, same_double 8 |
| 32 | COLUMN | corpus | an Excel-written cell agrees under `--whole` (m11p5-p3 run.log line 2779) | 3: same_double 3 |
| 33 | OFFSET | Excel check | F18: 31 cases, F18a to F18t032; same 14, same_double 17 | 38: same 15, same_double 23 |
| 34 | DATE | corpus | an Excel-written cell agrees under `--whole` (m11p5-p3 run.log line 2781) | 13: same 3, same_double 10 |
| 35 | DAY | corpus | an Excel-written cell agrees under `--whole` (m11p5-p3 run.log line 2782) | 1: same_double 1 |
| 36 | MONTH | corpus | an Excel-written cell agrees under `--whole` (m11p5-p3 run.log line 2783) | 1: same_double 1 |
| 37 | YEAR | corpus | an Excel-written cell agrees under `--whole` (m11p5-p3 run.log line 2784) | 3: same 2, same_double 1 |
| 38 | WEEKDAY | corpus | an Excel-written cell agrees under `--whole` (m11p5-p3 run.log line 2785) | 1: same_double 1 |
| 39 | EDATE | Excel check | F19: 25 cases, F19a to F19v002; same 8, same_double 17 | 27: same 9, same_double 18 |
| 40 | EOMONTH | Excel check | F20: 18 cases, F20a to F20v003; same 7, same_double 11 | 19: same 7, same_double 12 |
| 41 | NETWORKDAYS | Excel check | F21: 33 cases, F21a to F21v002; refused 2, same 13, same_double 18; refused by a stated limit: F21t003 (date_text_not_read), F21t021 (union_operator) | 37: refused 2, same 16, same_double 19 |
| 42 | TODAY | corpus | an Excel-written cell agrees under `--whole` (m11p5-p3 run.log line 2789) | 5: refused 2, same 2, same_double 1 |
| 43 | DATEVALUE | Excel check | F22: 17 cases, F22a to F22v005; same 7, same_double 10 | 29: refused 7, same 10, same_double 12 |
| 44 | LEFT | Excel check | F23: 17 cases, F23a to F23t017; same 17 | 18: same 18 |
| 45 | LEN | Excel check | F24: 11 cases, F24a to F24t010; same 1, same_double 10 | 11: same 1, same_double 10 |
| 46 | LOWER | corpus | an Excel-written cell agrees under `--whole` (m11p5-p3 run.log line 2793) | 1: same 1 |
| 47 | UPPER | Excel check | F25: 3 cases, F25a to F25t003; same 3 | 3: same 3 |
| 48 | TRIM | Excel check | F26: 7 cases, F26a to F26t006; same 7 | 7: same 7 |
| 49 | VALUE | corpus | an Excel-written cell agrees under `--whole` (m11p5-p3 run.log line 2796) | 4: refused 1, same 1, same_double 2 |
| 50 | TEXT | corpus | an Excel-written cell agrees under `--whole` (m11p5-p3 run.log line 2797) | 14: refused 4, same 10 |
| 51 | PMT | Excel check | F27: 23 cases, F27a to F27t023; digits_15 7, refused 1, same 9, same_double 6; refused by a stated limit: F27t023 (date_text_not_read) | 30: digits_15 9, refused 1, same 11, same_double 9 |
| 52 | SLOPE | Excel check | F28: 14 cases, F28a to F28t014; same 6, same_double 8 | 16: same 7, same_double 9 |

Counts: corpus 24, Excel check 28, neither 0.

Reading: every function has its proof; none is "neither". NETWORKDAYS
and PMT each carry refused cases (F21t003 and F27t023 date text not
read, L7; F21t021 the union operator, D 30) and no case that differs.
`docs/calculation.md` marks each function "corpus" or "Excel check",
with the item id for the second, and the record named once.

## D. The limits the documents will state

Place: C = `docs/calculation.md`, M = `docs/measurements.md`, A =
`docs/autofit.md`, R = the README's "Limits" (short form; the README
gives the six marked R and points to C for the rest). Source: the list
`records/logs/m11p6-p1/list.md` (L items, as ruled by A 13), the Excel
record `records/excel-check-m11-2026-12-16.md` (Rec, its line), and
the rulings.

What keeps its cached value, and is reported:
1. Array formulas, references into other workbooks, names outside the
   standard's list, functions beyond the 52. L28; 0066 "Out of scope".
   C, R.
2. Iterative calculation is out: a cell left on a cycle is refused
   (`cycle`) and its readers are stale. L13. C, R.
3. TODAY takes the caller's date; without one it is refused
   (`today_not_given`), and so is a day-month text. L11. C, R.
4. A cell the edit does not feed is read as its cached value. L26. C.
5. A cell with an edge to a refused or stale cell of an earlier
   component is stale even where an evaluation would not read it. L17.
   C.
6. A name over an area of more than one cell, inside a name's text,
   where one value is wanted, is refused (`name_area`); 2 corpus cells
   that agreed are now refused so. G 5, H 6; Rec 223-226. C, M.

What the write refuses or flags (the call `recalculate`):
7. Any edit to a sheet holding an array formula or data table whose
   range it cannot read is refused at the write. L18. C.
8. With such a formula on one sheet, a formula on another sheet that
   reads a cell it fills, with no formula between, is not made stale.
   L19. C.
9. A set inside an array's range, not its anchor, is refused by emend
   at the write, after the call returned. L20. C.
10. A workbook holding a kept formula of the every-edit list has the
    flag set by every edit. L21. C.
11. A data table or array formula with no formula text is kept by its
    kind and fed by every edit; a workbook with a data table has the
    flag set by every edit. L23. C.
12. A computed value the format cannot carry is not written; the flag
    is set and its readers are stale. L24. C.

Bounds (L29, A 13 "stated in calculation.md"): 13. parser depth 64;
names 16 deep and 4096 texts entered; 1 << 22 edges; 8 tries per cell
of a cycle component; 1048576 cells filled by array formulas and data
tables; past each the formula is refused or the call returns an error.
C.

Rules read in Excel, and where the boundary is unread:
14. Near 0: where the outermost operation is `+` or `-`, a result of
    magnitude at most 4 times 2^-52 times the operand larger in
    magnitude is 0, kept from 8 times; 4 to 8 unread. The same for SUM
    of exactly two numbers, and as equality for `=`; `<>` follows from
    `=`; the order operators, any other SUM and an operation not
    outermost keep the IEEE result, Excel's result for them not read.
    I 5, J 1 to J 3, M 1; Rec 229-232. C, R.
15. MOD is `#NUM!` from a quotient of magnitude 1E15 / 7; the boundary
    is unread. I 6, J 4; Rec 233-234. C.
16. A negative number to a power whose reciprocal is an odd whole
    number is computed; other fractional powers of a negative number
    stay `#NUM!`, unread. I 6, J 5; Rec 235-238. C.
17. A number as text is written in fixed notation through decimal
    exponent 15; 1E15 alone was read, the rest of exponent 15 and
    exponent 16 and up unread. I 6, J 5, M 2; Rec 239-241. C.
18. `<>` in a criterion never reads a text cell as a date; `=` does.
    `<>` with a date criterion over a text that reads as the same date
    was not read. J 8, O 1; Rec 242-243. C.
19. Text read as a number in arithmetic takes parentheses and a
    leading `$`, read in an en-US Excel under `+0`. Criteria were not
    read with these forms, nor a function's number argument given as
    text in these forms. J 9, M 3; Rec 244-246. Replaces L6's first
    half; thousands separators stay unread (a two-group text refused).
    C.
20. A text result is cut at 32767 UTF-16 units; a cut inside a pair
    is unread. J 10; Rec 247-248. C.
21. An empty value given as an argument is 0 to SUM, MIN and MAX as
    to the aggregates read; those three are unread. AVERAGEIF's area is
    cut like SUMIF's, unread. J 6, M 6; Rec 249-251. C.
22. A cached text with white space at either end takes
    `xml:space="preserve"`, Excel's own form for a space; a tab was not
    read back in Excel. J 13; Rec 252-253. C (and the `cache` row's
    text).
23. An area that is exactly a merged range, where one value is
    needed, is `#VALUE!` as in Excel; 3 corpus cells differ from their
    cached values by this rule. G 3, H 6; Rec 220-222. C, M.
24. This row of a table is taken by the calling cell's row on any
    sheet. J 12. C.
25. The shapes Excel does not load (the 11 probe formulas and the 4
    `eye` formulas of Rec 116-126) are computed by `emend-calc`. I 4.
    C.

Earlier limits, kept:
26. Two date-text outcomes: refused `date_text_not_read`, or `#VALUE!`
    for a text that names no day. L7. C.
27. TEXT refuses each code and value of 0064 F 4's list as
    `format_code_not_read`. L8. C.
28. The criteria rule as it stands. L9. C.
29. A range between an area of the own sheet unnamed and one that
    names a sheet is refused (`range_operator`). L12 (A 13). C.

30. Each refusal class of `eval::Class` is named with what it
    refuses: among them the union and intersection operators
    (`union_operator`, `intersection_operator`), an array constant
    or argument (`array`, `array_argument`), an unbounded area past
    100000 cells (`unbounded_area`), an argument count outside the
    function's (`argument_count`). The class keys are public
    (`Class::key`). Sources: 0062 to 0065 where each class was ruled;
    the list's R items for those classes. C.

Corpus findings, stated in the measurements:
31. 14 number differences in two workbooks of another application
    that store values rounded to 13 to 15 digits. L1. M.
32. Cached values written with fewer digits (91 first-set cells and 4
    of part 2's). L2; with L14 and L22 (the 2 cells of 0065 K 5). M.
33. Booleans written as numbers by another application (40 cells and
    the COUNTIF over them). L3. M.
34. Last digits of four SUM cells of another application. L4. M.
35. A SUBTOTAL cell of another application whose cached value leaves
    out a hidden row its part does not mark as filtered. L5. M.
36. The 222 changed cells, carried through. L15. M.
37. The 30 stale cells that read a refused TODAY. L16. M.
38. Near 0, LibreOffice gives 0 where `emend-calc` gave the IEEE
    result. L27, as measured at part 5's commits (H 5): since P3b
    `emend-calc` gives 0 there where the operation is outermost `+` or
    `-` (item 14). M states both.

Elsewhere:
39. Autofit: the renderer writes a comma after the decimal point where
    Excel scales by it. L10 (A 13). A.
Not stated: L25 (records only, A 13); L30 (closed: the Excel check
proves the 28, section C); T10 (PMT's last-digit limit, dropped).

## E. The figures

Each with the record and the line it is read from. A figure not yet
measured is marked NEW: P4's logged run measures it.

README and `docs/measurements.md`:
- Core budget 456360, 2392 under 458752: m11p6-p3b run.log 3627
  (989576 - 533216). Unchanged in the README; the logged run of P4
  reads it again at the release commit.
- `cache` 11420: m11p6-p3b run.log 3872 (875036 - 863616) (O 4);
  replaces 11320.
- `numfmt` 52528 over `dates` alone: m11p5-p3 README line 136, run.log
  3405. NEW at the release commit if planning takes I 2.
- `autofit` 104040, or 54000 over a build that has `read`: README now,
  `records/size-0060-2026-12-12-e629446.md`. Owed again (T5), since it
  now turns on `numfmt`: NEW.
- The agreement sentence for workbooks Excel wrote (0062 N 3): at
  m11p5-p3 run.log 2647 to 2653: 1640 read, 1472 same double, 141
  text, 25 error, 2 kept, 0 differ. Since then 3 cells of one
  Excel-written workbook agree no longer (m11p6-p3a run.log 2394; the
  workbook Excel-written per m11p5-p3 README line 208 to 210). See I 1.
- The 52 functions: 24 by the corpus (m11p5-p3 README item 11, run.log
  2747 to 2800) and 28 by the Excel check (section C).
- The Excel check: round 2, 1045 cases, gate 85 (Rec 106-111; ruling
  I); after P3b gate 0 (Rec 187-192); 147 probe workbooks, 137 of the
  ten sheets (126 as they are, 11 by repair) and 10 new (O 1).

`docs/measurements.md`, a new section "Calculation":
- Part 5 P3 `--whole`: 39 workbooks, 263528 formula cells (m11p5-p3
  README "--whole", run.log 2633 to 2635); the producer table (README
  item 8, run.log 2638 to 2698); differ 372 = 222 + 148 + 0 + 2
  (README item 9, run.log 2714 to 2732); 4 cycle components, 234 cells,
  all computed (run.log 2734 to 2743).
- Part 5 P4b (T11): 39 workbooks, 32 runs (25 A, 7 B), 0 findings
  (m11p5-p4b README line 157, run.log 5463); 1157 written cells
  compared with LibreOffice (README 187, run.log 5560 to 5650), 1 new
  difference (README table after 187); 5 workbooks where every edit
  sets the flag (README "Workbooks where every edit sets the flag");
  `whole.differ` 172 and carried 32 (README 229 to 234, run.log 5372,
  5375, 5383); the third class 1181 agree, 0 differ (README 229 to
  231, run.log 5228 to 5233). H 5: the figures stand as measured at
  their commits, and the third fixture's payment cell is now one unit
  in the last place from LibreOffice's.
- The corpus measure since: 263156 and 263528 cells, 3 agreed now
  differ, 2 newly refused (m11p6-p3a run.log 2380 to 2396), none
  changed by P3b (Rec 199-201; m11p6-p3b run.log 3398, 3420).
- The cache writer's change: 272 with the calls not linked, 256 with
  them (m11p6-p3b run.log 3871 to 3873), cause read from the code (L 5).
- The size figures of emend-calc (information): 242014 without the
  public call, 398598 with it (m11p5-p4b README "Sizes", run.log 6630,
  6631). NEW at the release commit if I 2 takes it.

CHANGELOG: no figure beyond the `cache` and `numfmt` costs and the
`autofit` cost, each as above.

## F. The outlines

README.md (sections kept; changes only):
- Head paragraph: unchanged. "When to use it": the last paragraph's
  "it does not evaluate formulas" stays true of the core and gains one
  sentence: formula calculation is the separate crate `emend-calc`.
- Install: `emend = "0.3"`; the MSRV sentence of B 5; a line for
  `emend-calc = "0.3"`.
- New section "Recalculate formulas after an edit" after "Fit column
  widths": one example taken from
  `crates/emend-calc/examples/recalculate.rs` (open, one `Edit`,
  `recalculate`, write, print the report); what it writes, keeps and
  flags in three sentences; the agreement sentence (E) with its source;
  a pointer to `docs/calculation.md`.
- Features: rows `numfmt` (the number format renderer; turns on
  `dates`; cost) and `cache` (cached values written beside formulas;
  11420); the `autofit` row says it turns on `dates`, `read` and
  `numfmt` (T2) with its cost NEW.
- Limits: a third block "Formula calculation" with D's six R items and
  a pointer to the full list.
- What has been measured: a bullet for calculation (the Excel-written
  figure; the 52 by proof; the Excel check of 0.3.0, gate 0 after the
  fixes, with the record).
- Sources: the Excel record and the size records added.

`docs/calculation.md` (new):
- `# Formula calculation`: what `emend-calc` is; it depends on emend
  with the features it turns on.
- `## The call`: `recalculate(package, edits, today)`, what it writes
  (values beside formulas, `cache`), what it keeps, when it sets the
  flag (`Report`, `Flag`), the errors.
- `## The functions`: the table of section C (function, proof, item).
- `## What keeps its cached value`: D 1 to D 6.
- `## What the write refuses or flags`: D 7 to D 12.
- `## Rules read in Excel`: D 14 to D 25, each with what is unread.
- `## Other limits`: D 26 to D 30 and the bounds D 13.
- `## What has been measured`: the Excel check (both rounds, P3b's
  comparison, the shapes Excel does not load), and a pointer to
  `docs/measurements.md`.
- `## Sources`.

`docs/measurements.md`: "Size" gains the rows `numfmt` and `cache` and
the `autofit` figure again; a new section "## Calculation" (E); the
section "## Excel" gains the 0.3.0 check after the 0.2.0 one; Sources.

`docs/autofit.md`: the sentence that it turns on `numfmt`; D 39 in its
"Limits".

`CHANGELOG.md`: "## 0.3.0 (<date>)" (O 5) takes the Unreleased entries;
"### Added": the crate `emend-calc` (the 52 functions, `recalculate`),
the feature `numfmt` (T3), the feature `cache`; "### Changed": `autofit`
turns on `numfmt`; the rounding of 0064 G 1 (T4); "### Fixed": PMT
(T9), and the cached text with white space at either end (J 13).

`crates/emend-calc/README.md` (new, the crate's own): what it does in
three sentences, the example of the README, the MSRV, links to the
repository's README and `docs/calculation.md`, the licence.

Crate documents: `crates/emend-calc/src/lib.rs` head text agrees with
the README (the call first, then the modules); `crates/emend/src/lib.rs`
names the features `numfmt` and `cache` where it lists features, and
says formula calculation is `emend-calc`.

Manifests: emend 0.3.0. emend-calc 0.3.0, `publish = false` removed,
`emend = { version = "0.3.0", path = "../emend", features = [...] }`,
`description` rewritten, `readme = "README.md"`, `repository`,
`keywords`, `categories`, `include` (src, README, the licences,
Cargo.toml, the example), `LICENSE-MIT` and `LICENSE-APACHE` copied
from the root as emend's are. The lock agrees.

## G. The packaging dry run

Run in P4's logged run, in an archive of the release commit
(`git archive`), as 0.2.0's (m10p5-p4 verify script lines 352 to 405),
with the one phase target. None is run before.

1. `cargo package -p emend --list --offline`. Network: no. Asks:
   nothing; prints emend's packaged files.
2. `cargo package -p emend-calc --list --offline`. Network: no. Asks:
   nothing; prints emend-calc's packaged files. If cargo needs a
   registry copy of emend 0.3.0 to write the packaged lock, it fails
   offline and says so; the run records it.
3. `cargo package -p emend -p emend-calc --offline` (with
   verification). Network: no. Cargo 1.98.1 packages both and verifies
   emend-calc against the emend it has just packaged (a local overlay),
   not a registry copy. This is how the dry run reads the dependency;
   the run prints cargo's lines that show it (Packaging, Verifying,
   Compiling emend v0.3.0, any Updating or Locking line).
4. `CARGO_NET_OFFLINE=false cargo publish -p emend --dry-run`. Network:
   yes. Asks crates.io's index for emend's dependencies (`zip`,
   `quick-xml` and theirs) and for `emend` itself (whether 0.3.0 is
   already there). It names no other crate. As 0.2.0's dry run, which
   planning ruled on then.
5. Not run, at any time before the maintainer's word in this session:
   `cargo publish -p emend-calc --dry-run`, `cargo publish
   --workspace`, `cargo search`, `cargo info emend-calc`, or any request
   to crates.io naming `emend-calc`. (Item 5 would ask the index for
   `emend-calc`.)

Docs build (spec, "The crate documents"): `RUSTDOCFLAGS=-D warnings
cargo doc --no-deps -p emend --all-features`, the same with no feature,
and `-p emend-calc`. Network: no.

## H. The order of P4

Commits, one a cause:
1. M 1 to M 3: the module texts of `eval.rs` and `value.rs` (comments).
2. A 4 item 1 if ruled: the five modules private.
3. T14: emend-calc's floor, `msrv.sh`, the workflow, the hygiene.
4. The manifests, emend-calc's README and licences, the lock.
5. The example `crates/emend-calc/examples/recalculate.rs`.
6. The README. 7. `docs/calculation.md`. 8. `docs/measurements.md` and
   `docs/autofit.md`. 9. The crate documents. 10. The CHANGELOG with
   "Unreleased" still its heading.
Then one dry run (gate; tests host and i686; the docs builds; msrv;
the sizes NEW; the corpus measure for I 1; packaging 1 to 4; a check
that every record the texts cite exists), a stop, the date (O 5) in
the CHANGELOG as its own commit, planning's word, one logged run, the
independent check, the record, local. The target: one phase target
`<home>/.cache/emend-build/m11p6-p4/target`, shared by both runs, its
size in each stop report.

## I. For planning to rule

1. The agreement sentence for workbooks Excel wrote. The last figure
   printed (m11p5-p3, 1640 read, 0 differ) is older than P3a's merged-
   range rule, which made 3 cells of an Excel-written workbook differ.
   A: P4's runs print the `--whole` totals by producer at the release
   commit and the README cites that. B: cite m11p5-p3 with a sentence
   naming the 3 cells. I recommend A (no build beyond the survey's).
2. The sizes. A: measure `numfmt`, `autofit` (both figures), `cache`,
   the budget and emend-calc's two figures at the release commit, and
   leave the other rows at the 0060 record with a sentence that says
   so. B: measure every row at one commit, as 0060 did. I recommend A
   for the disk.
3. A 4: the five empty public modules.
4. The example program: in `crates/emend-calc/examples`, packaged, as
   emend's two are.
5. The README's "when to use it" sentence on the core's limits stays
   true of the core alone; the new sentence names `emend-calc`. A
   reading of CLAUDE.md "What emend is", not a change to it.
