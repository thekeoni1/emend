# specs/0069 P1 design note: the 14 text functions

Written for planning's reading before any function code (planning's
message of 2026-12-18, item 2 b). The carry of `specs/0068` ruling J 1
is committed as 4fbb582, tests alone. All 270 tests pass on both
targets, so no fault was shown.

[D] marks a rule from Microsoft's documentation of the function. [C]
marks a named choice: it is stated by a test, given a tagged case in
P4, and decided by part 4's Excel values.

## What every one of the 14 shares

- **Code.** All 14 go into `eval/text.rs`, beside the seven of
  `specs/0064`, through the same `apply`.
  - Each argument is one value: an area gives one cell by implicit
    intersection (`scalar`). With no own cell known, an area of more
    than one cell is refused as `area`.
  - An error argument is the result, the first argument's first, by
    the error scan `apply` already holds. It is read before any rule
    below, so no function lists an error argument among its errors.
  - A text argument is `Value::to_text`, the value as `&` writes it:
    a number by 15-digit General, a boolean by its name, an empty value
    as the empty text.
  - A number argument (a count, a position, an instance, a code) is
    read by `number`, the reader `LEFT`'s count uses, and truncated
    toward 0. A text that reads as no number is `#VALUE!`. A date text
    is its serial, and a date text not read is refused as
    `date_text_not_read`, as for `LEFT`.
- **Argument counts.** These are the limits in `FUNCTIONS`, with
  `ArgumentCount` outside them:
  - `CONCATENATE` 1 to 255 [D: "up to 255 text items"];
  - `RIGHT` 1 to 2;
  - `MID` 3;
  - `FIND` and `SEARCH` 2 to 3;
  - `SUBSTITUTE` 3 to 4;
  - `REPLACE` 4;
  - `REPT` 2;
  - `EXACT` 2;
  - `PROPER`, `CHAR`, `CODE`, `CLEAN` and `T` 1.
- **Refusal classes.** The 14 use only the existing ones:
  `argument_count`, `area`, `date_text_not_read` (through `number`),
  and `function` for a name outside the set. The one exception is
  `CHAR` and `CODE` above 127, below, which needs a decision.
- **Area-holding arguments.** None of the 14 reads an argument as an
  array, so `array_argument` does not apply.

## Counting characters (the proposal)

**Today:**
- `LEFT` counts a character outside the basic plane as one (it walks
  `str::chars`; the helper's comment still says "UTF-16 code units",
  which is stale).
- `LEN` counts the UTF-16 code units, so such a character counts two.
- Excel gave both so (`specs/0066` ruling J 7, round 2's F23t012,
  F23t013, R51a, F24t005): `LEFT("<U+1F600>x",1)` is the one
  character, and `LEN` of that two-character text is 3.

**Proposal [C]:** `RIGHT`, `MID` and `REPLACE` count a count, a
position and a length in characters (Unicode scalar values, as `LEFT`
does). `FIND` and `SEARCH` take and give positions counted the same
way. One rule for the whole set keeps `MID(t, FIND(x, t), n)` and
`LEFT` coherent with each other.
- The result is that `LEN` and the positions differ for such a
  character. `FIND("x","<U+1F600>x")` gives 2, where `LEN` of the
  character before it is 2.
- The alternative is to count UTF-16 units everywhere but `LEFT`,
  which would leave `LEFT` and `RIGHT` disagreeing.
- One tagged case a function goes to P4, and part 4's Excel values
  decide.
- No text is cut inside a character either way.

## The functions

### `CONCATENATE(text1, ...)`

- **Rule:** each argument's text as `&` writes it, joined in order
  [D: "joins two or more text strings into one string"].
- **Length:** the result is cut to its first 32767 UTF-16 code units,
  exactly as `&` cuts (`value::MAX_TEXT`, `specs/0066` ruling J 10,
  shared through the evaluator's cut function) [C]. The documentation
  of `CONCATENATE` states no result limit. The documentation of
  `CONCAT` (not in the set) states `#VALUE!` past 32767. The spec says
  `CONCATENATE` "joins its arguments as `&` does", so the cut is
  proposed, and a tagged case at 32768 lets Excel decide.
- **Errors:** none of its own.
- **Reuse:** `Value::to_text` and the cut `&` uses.

### `RIGHT(text, count)`

- **Rule:** the last `count` characters; `count` is 1 when not given
  and truncated toward 0. A count at or past the length gives the whole
  text [D].
- **Errors:** `#VALUE!` for a count below 0 [D: "must be greater than
  or equal to zero"].
- **Reuse:** `LEFT`'s count reading, and its character walk taken from
  the end.

### `MID(text, start, count)`

- **Rule:** `count` characters from position `start`. A start past the
  length gives the empty text [D]. A count past the end gives the rest.
- **Errors:** `#VALUE!` for a start below 1, and for a count below 0
  [D]. A start of 0.5 truncates to 0, which is `#VALUE!`.
- **Reuse:** `LEFT`'s count reading.

### `FIND(find, within, start)`

- **Rule:** the position, from 1, of the first occurrence of `find` in
  `within` at or after `start` (default 1). Case is matched, and there
  is no wildcard [D]. Characters are compared exactly, by scalar value,
  with no normalisation.
- **Empty `find`:** gives `start` [D: "matches the first character in
  the search string (that is, the character numbered start_num or
  1)"].
- **Errors:** `#VALUE!` when nothing is found, for a start below 1, and
  for a start greater than the length of `within` [D].
  - [C]: `FIND("","")` is `#VALUE!`, by the documented "greater than
    the length" (start 1 > length 0). `FIND("","abc",4)` is `#VALUE!`
    the same way. Both are tagged, since Excel may give the position.
- **Reuse:** `LEFT`'s count reading. The search is a plain walk over
  `Vec<char>`.

### `SEARCH(find, within, start)`

- **Rule:** as `FIND`, but case is ignored and `find` takes the
  wildcards `?` (one character), `*` (any run) and `~` (the next
  character as written) [D: "use a tilde (~) before the character" to
  find `?` or `*`]. The empty `find`, the start's range and not-found
  are as `FIND` [D].
- **Wildcards [C], shared with `MATCH`:** `SEARCH` takes
  `criteria::pattern`, the code `MATCH` type 0, `VLOOKUP`'s exact mode
  and the criteria functions use. The same `~` rule follows from that:
  `~` before any character takes it as written, and a `~` at the end is
  itself.
  - The documentation names `~` only before `?` and `*`. `~` before
    another character (`SEARCH("~a","a")`) is the choice, tagged.
- **Matching:** `criteria::wildcard` matches a whole text, which
  `SEARCH` cannot use. One new function goes beside it in
  `criteria.rs`, `wildcard_prefix(pieces, chars) -> bool`: the same
  backtracking over the same `Piece`s, accepting as soon as the pieces
  are spent (a match of a prefix).
  - `SEARCH` tries it at each start position from `start`, and the
    first that matches is the result.
  - A leading `*` matches at the start position itself, so
    `SEARCH("*c","abc")` is 1 [C, tagged].
  - `wildcard` itself, and so `MATCH`'s and the criteria's behaviour,
    does not change. Their tests are kept unchanged.
- **Case:** each character is lower-cased alone. A character whose
  lower case is one character takes it, and any other is kept as
  written (`UPPER`'s rule, mirrored). This keeps one position per
  character [C].
  - `pattern` lower-cases by the full mapping. For the pattern side, a
    character whose full mapping is two characters (U+0130) becomes
    two pieces, which then would not match the one kept character.
  - Proposed: `pattern` stays as it is for `MATCH`. `SEARCH` builds its
    `Piece`s through a variant that takes the same one-character rule.
    That is a small second function, or a fold argument to `pattern`,
    and the note proposes the argument.
  - One case with U+0130 is tagged.
- **Cost:** at most (length of `within`) x (pieces) steps without a
  `*`. A pattern with `*` backtracks as `wildcard` does. A text is at
  most 32767 units, so no limit or refusal is proposed.

### `SUBSTITUTE(text, old, new, instance)`

- **Rule:** every occurrence of `old`, found left to right without
  overlap and matched by case, replaced by `new`. With `instance`,
  only that occurrence [D]. `instance` is truncated toward 0. An empty
  `old` gives the text unchanged [C, tagged]. An instance past the
  last occurrence gives the text unchanged [C, tagged].
- **Errors:** `#VALUE!` for an instance below 1 [C, tagged; the
  documentation says only that it names an occurrence].
- **Length:** a result longer than 32767 UTF-16 units is `#VALUE!`
  [C, tagged], as `REPT` documents for itself. The alternative is
  `&`'s cut.
- **Reuse:** `str::match_indices` over the text. No new helper.

### `REPLACE(old, start, count, new)`

- **Rule:** `count` characters from position `start` of `old` replaced
  by `new` [D]. A start past the length appends `new` at the end. A
  count past the end replaces the rest [C, tagged].
- **Errors:** `#VALUE!` for a start below 1 and for a count below 0
  [C: the documentation names no error; Excel's `MID` documents
  these].
- **Length:** past 32767 units is `#VALUE!` [C], as `SUBSTITUTE`.
- **Reuse:** the same character walk as `MID`.

### `REPT(text, count)`

- **Rule:** the text repeated `count` times, with `count` truncated
  toward 0. A count of 0 gives the empty text [D].
- **Errors:** `#VALUE!` for a count below 0, and for a result longer
  than 32767 [D: "If the result of the REPT function is longer than
  32,767 characters, REPT returns the #VALUE! error value"]. Length is
  measured in UTF-16 units, as `value::MAX_TEXT`, and checked before
  the text is built, so a count of 1E308 costs nothing.
  - An empty text with any count up to the largest double gives the
    empty text [C].
- **Reuse:** `MAX_TEXT`.

### `EXACT(text1, text2)`

- **Rule:** `TRUE` when the two texts, as `&` writes them, are the
  same characters, case matched [D: "case-sensitive but ignores
  formatting differences"]. No normalisation [C].
- So `EXACT(1,"1")` is `TRUE` and `EXACT(TRUE,"TRUE")` is `TRUE`
  [C, tagged].
- **Errors:** none of its own.

### `PROPER(text)`

- **Rule:** a letter that follows a character that is no letter (or
  that starts the text) is put in upper case, and every other letter
  in lower case [D].
- **The letter test [C]:** Rust's `char::is_alphabetic` (Unicode's
  Alphabetic property).
  - A digit and an apostrophe are no letters, so `PROPER("2-way it's")`
    is `2-Way It'S`, as the documentation's examples show for the
    digit [D: "76BudGet" becomes "76Budget"].
  - A letter outside ASCII is the choice, tagged (`PROPER("élan ÉTÉ")`).
- **Case mapping:** upper by `UPPER`'s one-character rule (`upper`'s
  per-character body taken out as a helper), and lower by
  `to_lowercase` as `LOWER` maps.
- **Errors:** none of its own.
- **Reuse:** `upper`'s mapping and `LOWER`'s.

### `CHAR(number)` and `CODE(text)`

**Rule from 1 to 127:**
- `CHAR`: `number` is truncated toward 0, and from 1 to 127 gives that
  ASCII character [D for the range 1 to 255; the character "is from
  the character set used by your computer"].
- `CODE`: the code of the first character of the text, for a character
  from U+0001 to U+007F [D: "the character set used by your
  computer"].

**Errors [D]:**
- `CHAR`: `#VALUE!` for a number below 1 or above 255.
- `CODE`: `#VALUE!` for the empty text.

**Above 127 (the proposal):** the documentation ties these codes to
the computer's character set. The spec's rule for what depends on the
code page: read the forms that mean one thing everywhere and refuse
the rest.
- Proposed: `CHAR` from 128 to 255, and `CODE` of a first character
  above U+007F, are refused under a NEW counted class,
  `code_page_not_read`, appended to `Class::ALL`. It follows part 5's
  `cycle` and is printed by the counts like every other.
  - This is the one new class in P1, and it changes `Class::ALL`'s
    length and the count output's key list. Planning's word is needed
    for it.
- The alternative is to read 128 to 255 as Windows-1252, the code page
  of an English (United States) Windows, which the
  `text_to_number_in_arithmetic` rule already takes as its reference
  region.
  - Five codes there are not defined (129, 141, 143, 144, 157); they
    would be refused or mapped to U+0081 and so on.
  - `CODE` would read back by the same table, and a character outside
    it would be refused.
  - That reads Excel on Windows in that region correctly, and Excel on
    a Mac (Mac Roman) wrongly.
- Recommended: the refusal, because the spec's rule says the code page
  is not guessed. A case for each side goes to P4 tagged (LibreOffice
  answers by its own table).

**`CODE` reads the first character as one character:** for a
character outside the basic plane, which is above 127, the proposal
refuses it.

### `CLEAN(text)`

- **Rule:** the characters U+0000 to U+001F removed and every other
  kept [D: "the first 32 nonprinting characters in the 7-bit ASCII
  code (values 0 through 31)"].
  - 127, 129, 141, 143, 144 and 157 are kept [D: the documentation
    says CLEAN does not remove them by itself].
- **Errors:** none of its own.

### `T(value)`

- **Rule:** a text gives the text as it is; a number, a boolean or an
  empty value gives the empty text; an error gives the error [D: "If
  value is or refers to text, T returns value. If value does not refer
  to text, T returns "" (empty text)"]. An error is returned by
  `apply`'s scan [C for the error, which the spec states].
- A reference gives its cell's value. An area gives one cell by
  implicit intersection.
- **Errors:** none of its own.

## Tests (both targets)

- One test a function, in `text/tests.rs`:
  - each rule above;
  - each error, at and on each side of each boundary (a count -1, 0,
    1; a start 0, 1, length, length+1; `CHAR` 0, 1, 127, 128, 255,
    256; `REPT` at 32767 and 32768 units);
  - written values against values read from cells;
  - an error argument in each place;
  - the argument count at each side of its limits.
- **Characters outside the basic plane:** `RIGHT`, `MID`, `REPLACE`,
  `FIND` and `SEARCH` over `"<U+1F600>x"` count it as one.
- **Wildcards:** `SEARCH` over `?`, `*`, `~?`, `~*`, `~~`, `~a`, a `~`
  at the end, and U+0130. `MATCH`'s and the criteria's tests unchanged.
- **Refusals:** `CHAR(128)` and `CODE("é")` refused under the class
  planning chooses, counted by its key.
- The module doc lists the rules and the [C] choices, as `text.rs`
  does for the seven.

## The named choices, for P4's tags

1. Character counting outside the basic plane (`RIGHT`, `MID`,
   `REPLACE`, `FIND`, `SEARCH`).
2. `CONCATENATE` past 32767 units is cut as `&` cuts.
3. `FIND`/`SEARCH` with an empty `find` and a start at length+1, and
   with both texts empty.
4. `SEARCH`'s `~` before a character that is no wildcard; a leading
   `*`; U+0130's case.
5. `SUBSTITUTE`:
   - an empty `old`;
   - an instance past the last occurrence;
   - an instance below 1;
   - a result past 32767.
6. `REPLACE`:
   - a start past the length;
   - a count past the end;
   - its errors;
   - a result past 32767.
7. `REPT` of the empty text with a huge count.
8. `EXACT` of a number or a boolean against its text.
9. `PROPER`'s letter test outside ASCII and after an apostrophe.
10. `CHAR` and `CODE` above 127 (refused, or Windows-1252 if planning
    rules so).
11. `T` of an error.

## Not in P1

Date and time (P2), lookup (P3), the reference run (P4). No document
sentence.
