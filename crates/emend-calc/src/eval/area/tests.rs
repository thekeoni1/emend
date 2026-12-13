//! Tests of areas (`specs/0063`, "Areas and calls (P2)"): their shape,
//! reading cell by cell, implicit intersection, the range operator's span
//! and a sub-area. No corpus is read.

use super::*;
use crate::eval::tests::Grid;

fn sheet(name: &str) -> Option<Sheet> {
    Some(Sheet {
        workbook: None,
        name: name.to_string(),
        sheets: Sheets::One,
    })
}

#[test]
fn an_area_of_cells_has_its_corners_in_either_order() {
    let a = Area::cells(None, (5, 3), (2, 1));
    assert_eq!((a.rows(), a.columns()), (4, 3));
    assert_eq!(a, Area::cells(None, (2, 1), (5, 3)));
}

#[test]
fn an_area_reads_its_cells_one_at_a_time_through_the_caller() {
    let mut grid = Grid::default().with("", 2, 1, Value::Number(4.0)).with(
        "Data",
        3,
        2,
        Value::Text("t".into()),
    );
    let a = Area::cells(None, (2, 1), (3, 2));
    assert_eq!(a.value(1, 1, &mut grid), Ok(Value::Number(4.0)));
    assert_eq!(a.value(2, 2, &mut grid), Ok(Value::Empty));
    assert_eq!(grid.asked.len(), 2);
    // Outside the area: #REF!, the caller not asked.
    assert_eq!(a.value(3, 1, &mut grid), Ok(Value::Error(ErrorValue::Ref)));
    assert_eq!(a.value(0, 1, &mut grid), Ok(Value::Error(ErrorValue::Ref)));
    assert_eq!(grid.asked.len(), 2);
    let b = Area::cells(sheet("Data"), (3, 2), (3, 2));
    assert_eq!(b.value(1, 1, &mut grid), Ok(Value::Text("t".into())));
    let mut refusing = Grid {
        refuse_sheet: Some("Data".into()),
        ..Grid::default()
    };
    assert_eq!(b.value(1, 1, &mut refusing), Err(Refused));
}

#[test]
fn an_array_in_memory() {
    let values = vec![
        Value::Number(1.0),
        Value::Number(2.0),
        Value::Number(3.0),
        Value::Number(4.0),
        Value::Number(5.0),
        Value::Number(6.0),
    ];
    assert_eq!(Area::from_values(2, 2, values.clone()), None);
    assert_eq!(Area::from_values(0, 6, Vec::new()), None);
    let a = Area::from_values(2, 3, values).unwrap();
    assert_eq!((a.rows(), a.columns()), (2, 3));
    let mut grid = Grid::default();
    assert_eq!(a.value(2, 1, &mut grid), Ok(Value::Number(4.0)));
    assert!(grid.asked.is_empty());
    // Where one value is needed an array gives its top left.
    assert_eq!(a.locate(None), Located::At(1, 1));
    assert_eq!(a.span(&a), None);
    assert_eq!(a.sub_area(1, 1, 1, 1), None);
}

#[test]
fn implicit_intersection() {
    let column = Area::cells(None, (2, 3), (6, 3));
    assert_eq!(column.locate(Some((4, 9))), Located::At(3, 1));
    assert_eq!(column.locate(Some((7, 3))), Located::None);
    assert_eq!(column.locate(None), Located::Unknown);
    let row = Area::cells(None, (2, 3), (2, 6));
    assert_eq!(row.locate(Some((9, 5))), Located::At(1, 3));
    assert_eq!(row.locate(Some((2, 7))), Located::None);
    let both = Area::cells(None, (2, 3), (6, 6));
    assert_eq!(both.locate(Some((3, 4))), Located::None);
    let one = Area::cells(sheet("Data"), (2, 3), (2, 3));
    assert_eq!(one.locate(None), Located::At(1, 1));
    assert_eq!(one.locate(Some((9, 9))), Located::At(1, 1));
}

#[test]
fn the_span_of_two_areas_on_one_sheet() {
    let a = Area::cells(sheet("Data"), (2, 2), (3, 3));
    let b = Area::cells(sheet("data"), (5, 1), (5, 1));
    assert_eq!(a.span(&b), Some(Area::cells(sheet("Data"), (2, 1), (5, 3))));
    assert_eq!(a.span(&Area::cells(sheet("Other"), (1, 1), (1, 1))), None);
    assert_eq!(a.span(&Area::cells(None, (1, 1), (1, 1))), None);
    let own = Area::cells(None, (1, 1), (1, 1));
    assert_eq!(
        own.span(&Area::cells(None, (4, 4), (4, 4))),
        Some(Area::cells(None, (1, 1), (4, 4)))
    );
}

#[test]
fn a_sub_area_as_a_function_that_gives_a_reference_makes_one() {
    let a = Area::cells(None, (2, 2), (5, 5));
    assert_eq!(
        a.sub_area(2, 3, 1, 1),
        Some(Area::cells(None, (3, 4), (3, 4)))
    );
    assert_eq!(
        a.sub_area(0, 0, 2, 2),
        Some(Area::cells(None, (1, 1), (2, 2)))
    );
    assert_eq!(a.sub_area(-1, 1, 1, 1), None);
    assert_eq!(a.sub_area(1, 1, 0, 1), None);
    let last = Area::cells(None, (MAX_ROW, MAX_COLUMN), (MAX_ROW, MAX_COLUMN));
    assert_eq!(last.sub_area(1, 1, 1, 1), Some(last.clone()));
    assert_eq!(last.sub_area(2, 1, 1, 1), None);
    assert_eq!(last.sub_area(1, 1, 1, 2), None);
}

#[test]
fn the_extent_at_each_side_of_the_cells_in_use() {
    // The area C3:E8: the cells in use end at (row, column).
    let a = Area::cells(None, (3, 3), (8, 5));
    let at = |row: u32, column: u32| {
        let mut grid = Grid::default().with("", row, column, Value::Number(1.0));
        a.extent(&mut grid)
    };
    assert_eq!(at(2, 9), Ok((0, 0)));
    assert_eq!(at(3, 9), Ok((1, 3)));
    assert_eq!(at(4, 9), Ok((2, 3)));
    assert_eq!(at(7, 9), Ok((5, 3)));
    assert_eq!(at(8, 9), Ok((6, 3)));
    assert_eq!(at(9, 9), Ok((6, 3)));
    assert_eq!(at(9, 2), Ok((0, 0)));
    assert_eq!(at(9, 3), Ok((6, 1)));
    assert_eq!(at(9, 4), Ok((6, 2)));
    assert_eq!(at(9, 6), Ok((6, 3)));
    // An empty sheet: nothing in use.
    assert_eq!(a.extent(&mut Grid::default()), Ok((0, 0)));
    // Not known: whole, up to MAX_UNBOUNDED cells.
    let mut unknown = Grid {
        unbounded: true,
        ..Grid::default()
    };
    assert_eq!(a.extent(&mut unknown), Ok((6, 3)));
    let rows = |n: u32| {
        Area::cells(None, (1, 1), (n, 1)).extent(&mut Grid {
            unbounded: true,
            ..Grid::default()
        })
    };
    assert_eq!(MAX_UNBOUNDED, 100_000);
    assert_eq!(rows(99_999), Ok((99_999, 1)));
    assert_eq!(rows(100_000), Ok((100_000, 1)));
    assert_eq!(rows(100_001), Err(Unbounded));
    // An array in memory is whole.
    let v = Area::from_values(1, 2, vec![Value::Empty, Value::Empty]).unwrap();
    assert_eq!(v.extent(&mut unknown), Ok((1, 2)));
}
