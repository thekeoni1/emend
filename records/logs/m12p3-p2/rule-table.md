DT = crates/emend-calc/src/eval/database/tests.rs; each row's test runs
all five unless it says which.

| Rule | Mark | Test (line) |
|---|---|---|
| the five by field name, case ignored (field and criteria header) | [S] | DT each_function_by_field_name (99) |
| the five by position; first and last column | [D] | DT each_function_by_field_number (119) |
| field 0, -1, 6, 1E308, -1E308, "nope", "", 0.5: #VALUE! for each of the five | [S][C] | DT the_field_out_of_range_or_not_found (131) |
| a fraction truncated (3.9, 5.999) (sec. 12 item 1) | [C] | DT a_fractional_field_is_truncated (143) |
| a number text is a name, not a position (item 2) | [C] | DT a_number_text_field_is_a_name (176) |
| a logical field #VALUE!; an error field returned, written and by cell (item 3) | [C] | DT a_logical_or_error_field (186) |
| DCOUNT no field (left out, empty cell) counts records; the other four #VALUE! (item 3) | [D][C] | DT dcount_with_no_field_counts_records (194) |
| header kinds: logical by TRUE, error none, first duplicate, empty by position, number criteria header (item 4) | [C] | DT header_cells_of_each_kind (207) |
| conditions: number, number text, < <= > >= <> =, wildcards, date text, logical, error, "=", "<>" | [S] | DT each_form_of_condition (225) |
| bare text is a prefix; "=text" exact (ruling F 4) | [C] | DT a_bare_text_is_a_prefix_and_eq_text_is_exact (254) |
| rows OR, cells AND, one field named twice | [D][S] | DT rows_are_or_and_cells_are_and (266) |
| empty cell / empty text no condition (item 6); empty row takes all; area past its rows in use takes all | [S][C] | DT empty_conditions (289) |
| header row alone, one cell included: #VALUE! (ruling F 5) | [C] | DT empty_conditions (289) |
| computed criterion refused at the criteria token; empty header; no condition: no part (ruling F 3) | [C] | DT a_computed_criterion_is_refused (319) |
| record's field: number taken, text/logical/empty skipped, error the result; DCOUNT skips an error (ruling F 6); a record not passing not read | [S][C] | DT what_each_takes_from_a_record (348) |
| none taken: DSUM/DCOUNT/DMAX/DMIN 0 (item 10), DAVERAGE #DIV/0! | [S][C] | DT none_taken (368) |
| database of the header row alone, and of one cell | [C] | DT a_database_of_the_header_row_alone (375) |
| array places: table, name pass; expression array_argument; array literal array; written value #VALUE!, error returned (item 11) | [R][C] | DT the_array_places (388) |
| whole columns read to the extent; DCOUNT arithmetic past it (item 12); unbounded_area | [C] | DT whole_columns_are_read_to_their_extent (436) |
| cell_refused at the area token; date_text_not_read and today_not_given at the name | [R] | DT a_refused_cell_or_condition_is_the_call_refused (457) |
| formula cells of both areas are precedents and ordered first | [S] | graph/tests.rs a_database_function_reads_both_areas_whole (210) |
| 21 classes, computed_criterion last | [S] | eval/tests.rs (keys), dates/tests.rs the_new_classes_are_in_the_one_list (530), lookup/tests.rs |
| 141 functions, 3 to 3 arguments | [S] | functions/tests.rs the_functions_are_found_in_any_case_with_their_limits (36) |

1E308 and -1E308 in the field (the one number argument): DT line 133,
each of the five, #VALUE!.
