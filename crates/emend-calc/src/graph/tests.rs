//! Tests of the graph (`specs/0065` ruling I 3 to I 6). No corpus is read.

use std::collections::HashMap;

use super::*;
use crate::parser::parse;

/// Sheets by name (index = place in `sheets`), names by (scope, name in
/// upper case), tables by name in upper case with their sheet's index.
#[derive(Default)]
struct Test {
    sheets: Vec<String>,
    names: HashMap<(Option<usize>, String), String>,
    tables: Vec<(usize, String, Table)>,
}

impl Book for Test {
    fn sheet(&mut self, calling: usize, sheet: Option<&Sheet>) -> Option<usize> {
        match sheet {
            None => Some(calling),
            Some(s) if s.workbook.is_some() || s.sheets != Sheets::One => None,
            Some(s) => self
                .sheets
                .iter()
                .position(|n| n.eq_ignore_ascii_case(&s.name)),
        }
    }

    fn name(&mut self, calling: usize, sheet: Option<&Sheet>, name: &str) -> Option<String> {
        let scope = match sheet {
            None => calling,
            Some(_) => self.sheet(calling, sheet)?,
        };
        let upper = name.to_uppercase();
        self.names
            .get(&(Some(scope), upper.clone()))
            .or_else(|| self.names.get(&(None, upper)))
            .cloned()
    }

    fn table(&mut self, calling: (usize, u32, u32), name: Option<&str>) -> Option<Table> {
        let (sheet, row, column) = calling;
        let (on, _, t) = self.tables.iter().find(|(on, n, t)| match name {
            Some(name) => n.eq_ignore_ascii_case(name),
            None => {
                *on == sheet
                    && (t.top..=t.bottom).contains(&row)
                    && (t.left..=t.right).contains(&column)
            }
        })?;
        let mut t = t.clone();
        if *on != sheet {
            t.sheet = Some(Sheet::named(&self.sheets[*on]));
        }
        Some(t)
    }
}

fn book() -> Test {
    Test {
        sheets: vec!["Main".into(), "Data".into()],
        ..Test::default()
    }
}

/// Formula cells (sheet, row, column, text), parsed.
fn parsed(cells: &[(usize, u32, u32, &str)]) -> Vec<Formula> {
    cells
        .iter()
        .map(|(_, _, _, text)| parse(text).unwrap_or_else(|_| panic!("{text}")))
        .collect()
}

fn nodes<'f>(cells: &[(usize, u32, u32, &str)], formulas: &'f [Formula]) -> Vec<Node<'f>> {
    cells
        .iter()
        .zip(formulas)
        .map(|(&(sheet, row, column, _), f)| Node {
            sheet,
            row,
            column,
            formula: Some(f),
        })
        .collect()
}

/// Each node's precedents.
fn edges(cells: &[(usize, u32, u32, &str)], book: &mut Test) -> Vec<Vec<u32>> {
    let f = parsed(cells);
    let n = nodes(cells, &f);
    let g = build(&n, book).expect("built");
    (0..n.len()).map(|i| g.precedents(i).to_vec()).collect()
}

/// Whether `order` puts each node after the nodes it reads, those on a
/// cycle aside.
fn ordered(g: &Graph, count: usize) -> bool {
    let mut place = vec![usize::MAX; count];
    for (i, &v) in g.order().iter().enumerate() {
        place[v as usize] = i;
    }
    place.iter().all(|&p| p != usize::MAX)
        && (0..count).all(|v| {
            g.on_cycle(v)
                || g.precedents(v)
                    .iter()
                    .all(|&w| place[w as usize] < place[v])
        })
}

#[test]
fn a_reference_an_area_and_another_sheet_give_edges() {
    let cells = [
        (0, 1, 1, "1"),
        (0, 2, 1, "A1*2"),
        (0, 3, 1, "SUM(A1:A2)+Data!B1"),
        (1, 1, 2, "Main!A2"),
        (0, 4, 1, "A1+A1+$A$1"),
        (0, 5, 1, "[1]Data!A1+Other!A1+#REF!A1"),
    ];
    assert_eq!(
        edges(&cells, &mut book()),
        [vec![], vec![0], vec![0, 1, 3], vec![1], vec![0], vec![]]
    );
}

#[test]
fn row_column_rows_and_offsets_first_argument_give_no_edge() {
    let cells = [
        (0, 1, 1, "1"),
        (0, 2, 1, "ROW(A1)+COLUMN(A1)+ROWS(A1:A1)"),
        (0, 3, 1, "OFFSET(A1,A2,0)"),
        (0, 4, 1, "INDEX(A1:A2,1)"),
        (0, 5, 1, "IF(FALSE,A1,0)"),
        (0, 6, 1, "COUNTIF(A1:A1,\">0\")+MATCH(1,A1:A2,0)"),
    ];
    assert_eq!(
        edges(&cells, &mut book()),
        [vec![], vec![], vec![1], vec![0, 1], vec![0], vec![0, 1]]
    );
}

#[test]
fn names_are_followed_as_the_evaluator_reads_them() {
    let mut b = book();
    for (name, text) in [
        ("Rate", "Data!$B$1"),
        ("Twice", "Rate*2"),
        ("Here", "Data!B1"),
        ("NoSheet", "A1"),
        ("Loop", "Loop"),
    ] {
        b.names.insert((None, name.to_uppercase()), text.into());
    }
    b.names
        .insert((Some(1), "LOCAL".into()), "Data!$B$2".into());
    let cells = [
        (1, 1, 2, "1"),
        (1, 2, 2, "2"),
        (0, 1, 1, "Twice+Rate"),
        // A relative name read from A1 at the calling cell: A2 gives B2.
        (0, 2, 1, "Here"),
        (0, 3, 1, "NoSheet+Loop+Missing+Data!Local"),
        (1, 3, 3, "Local"),
    ];
    let e = edges(&cells, &mut b);
    assert_eq!(e[2], [0]);
    assert_eq!(e[3], [1]);
    assert_eq!(e[4], [1]);
    assert_eq!(e[5], [1]);
}

#[test]
fn a_table_reference_reads_its_area_at_the_calling_cell() {
    let mut b = book();
    b.tables.push((
        1,
        "Sales".into(),
        Table::new(
            None,
            (1, 1),
            (4, 2),
            true,
            true,
            vec!["Qty".into(), "Price".into()],
        ),
    ));
    let cells = [
        (1, 2, 1, "1"),
        (1, 3, 1, "2"),
        (1, 4, 1, "SUBTOTAL(9,[Qty])"),
        (1, 2, 2, "[@Qty]*2"),
        (1, 3, 2, "Sales[@Qty]*2"),
        (0, 1, 1, "SUM(Sales[Qty])+Sales[[#Totals],[Qty]]"),
        (0, 2, 1, "SUM(Sales)"),
    ];
    let e = edges(&cells, &mut b);
    assert_eq!(e[2], [0, 1]);
    assert_eq!(e[3], [0]);
    assert_eq!(e[4], [1]);
    assert_eq!(e[5], [0, 1, 2]);
    assert_eq!(e[6], [0, 1, 3, 4]);
}

#[test]
fn cycles_are_found_and_the_order_puts_each_cell_after_what_it_reads() {
    let cells = [
        (0, 1, 1, "B1"),
        (0, 1, 2, "C1+D1"),
        (0, 1, 3, "A1"),
        (0, 1, 4, "5"),
        (0, 1, 5, "E1+1"),
        (0, 1, 6, "A1+D1"),
    ];
    let f = parsed(&cells);
    let n = nodes(&cells, &f);
    let g = build(&n, &mut book()).unwrap();
    let on: Vec<bool> = (0..n.len()).map(|v| g.on_cycle(v)).collect();
    // A1, B1 and C1 make a cycle; E1 reads itself; D1 and F1 do not.
    assert_eq!(on, [true, true, true, false, true, false]);
    assert!(ordered(&g, n.len()));
    assert_eq!(g.order().len(), n.len());
}

#[test]
fn a_formula_not_listed_has_no_precedents_and_is_read() {
    let formulas = parsed(&[(0, 1, 2, "A1")]);
    let n = [
        Node {
            sheet: 0,
            row: 1,
            column: 1,
            formula: None,
        },
        Node {
            sheet: 0,
            row: 1,
            column: 2,
            formula: Some(&formulas[0]),
        },
    ];
    let g = build(&n, &mut book()).unwrap();
    assert!(g.precedents(0).is_empty());
    assert_eq!(g.precedents(1), [0]);
}

#[test]
fn a_chain_of_100000_cells_is_ordered_with_no_recursion() {
    let count: u32 = 100_000;
    let texts: Vec<String> = (1..=count)
        .map(|row| {
            if row == 1 {
                "1".into()
            } else {
                format!("A{}", row - 1)
            }
        })
        .collect();
    let formulas: Vec<Formula> = texts.iter().map(|t| parse(t).unwrap()).collect();
    // On a thread with a small stack: any recursion would overflow it.
    let g = std::thread::Builder::new()
        .stack_size(256 * 1024)
        .spawn(move || {
            // Given last to first, so the search starts at the chain's far
            // end.
            let n: Vec<Node<'_>> = (0..count as usize)
                .rev()
                .map(|i| Node {
                    sheet: 0,
                    row: i as u32 + 1,
                    column: 1,
                    formula: Some(&formulas[i]),
                })
                .collect();
            let g = build(&n, &mut book()).unwrap();
            (
                ordered(&g, n.len()),
                g.edge_count(),
                (0..n.len()).any(|v| g.on_cycle(v)),
            )
        })
        .unwrap()
        .join()
        .unwrap();
    assert_eq!(g, (true, count as usize - 1, false));
}

#[test]
fn a_whole_column_is_not_quadratic_in_the_formula_cells() {
    // 100000 cells each read column B, which holds one formula cell, and
    // one cell reads column A: 100001 edges, found at once.
    let mut cells: Vec<(usize, u32, u32, String)> = (1..=100_000u32)
        .map(|row| (0, row, 1, "SUM(B:B)".to_string()))
        .collect();
    cells.push((0, 1, 2, "1".to_string()));
    cells.push((0, 1, 3, "SUM(A:A)+SUM(B1:B1)".to_string()));
    let formulas: Vec<Formula> = cells.iter().map(|c| parse(&c.3).unwrap()).collect();
    let n: Vec<Node<'_>> = cells
        .iter()
        .zip(&formulas)
        .map(|(c, f)| Node {
            sheet: c.0,
            row: c.1,
            column: c.2,
            formula: Some(f),
        })
        .collect();
    let started = std::time::Instant::now();
    let g = build(&n, &mut book()).unwrap();
    assert!(started.elapsed() < std::time::Duration::from_secs(10));
    // Each of the 100000 reads B1; C1 reads the 100000 and B1.
    assert_eq!(g.edge_count(), 100_000 + 100_000 + 1);
    assert_eq!(g.precedents(0), [100_000]);
}

#[test]
fn the_edges_are_capped() {
    assert_eq!(MAX_EDGES, 4_194_304);
    // Four cells each read the four: 16 edges found.
    let cells = [
        (0, 1, 1, "SUM(A1:A4)"),
        (0, 2, 1, "SUM(A1:A4)"),
        (0, 3, 1, "SUM(A1:A4)"),
        (0, 4, 1, "SUM(A1:A4)"),
    ];
    let f = parsed(&cells);
    let n = nodes(&cells, &f);
    assert!(build_capped(&n, &mut book(), 16).is_ok());
    assert_eq!(build_capped(&n, &mut book(), 15).unwrap_err(), TooManyEdges);
    // Counted before each cell's are made once: a cell that reads one cell
    // twice finds two.
    let cells = [(0, 1, 1, "1"), (0, 1, 2, "A1+A1")];
    let f = parsed(&cells);
    let n = nodes(&cells, &f);
    assert!(build_capped(&n, &mut book(), 2).is_ok());
    assert_eq!(build_capped(&n, &mut book(), 1).unwrap_err(), TooManyEdges);
    assert_eq!(build_capped(&n, &mut book(), 2).unwrap().edge_count(), 1);
}

#[test]
fn each_edge_says_how_it_was_found() {
    let mut b = book();
    b.names.insert((None, "RATE".into()), "Main!$A$1".into());
    let cells = [
        (0, 1, 1, "1"),
        (0, 2, 1, "SUM(A1)"),
        (0, 3, 1, "MATCH(1,INDEX(Rate,1),0)"),
        (0, 4, 1, "-A1"),
    ];
    let f = parsed(&cells);
    let n = nodes(&cells, &f);
    let g = build(&n, &mut b).unwrap();
    let via = |i: usize| g.vias(i)[0];
    assert_eq!(
        via(1),
        Via {
            through: Through::Reference,
            in_name: false,
            call: Some(("SUM", 0))
        }
    );
    assert_eq!(
        via(2),
        Via {
            through: Through::Reference,
            in_name: true,
            call: Some(("INDEX", 0))
        }
    );
    assert_eq!(via(3).call, None);
}
