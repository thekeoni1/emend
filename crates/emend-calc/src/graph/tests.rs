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

    fn workbook_name(&mut self, name: &str) -> Option<String> {
        self.names.get(&(None, name.to_uppercase())).cloned()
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
fn a_call_or_an_operand_inside_row_gives_its_edges_and_a_reference_none() {
    // specs/0074 ruling I 2. A1 and A2 of Main and B1 of Data are nodes.
    let mut b = book();
    for (name, text) in [
        ("Plain", "Main!$A$1"),
        ("Far", "(Plain)"),
        ("Pick", "INDEX(Main!$A$1:$A$1,Data!$B$1)"),
        ("Deep", "Pick"),
        ("Half", "ROW(Main!$A$1)+Main!$A$2"),
    ] {
        b.names.insert((None, name.to_uppercase()), text.into());
    }
    b.tables.push((
        0,
        "Sales".into(),
        Table::new(None, (1, 1), (2, 1), true, false, vec!["Qty".into()]),
    ));
    for f in ["ROW", "COLUMN", "ROWS", "COLUMNS", "ISREF", "AREAS"] {
        for (argument, expected) in [
            ("A1", vec![]),
            ("((A1:A2))", vec![]),
            ("Sales[Qty]", vec![]),
            ("Sales", vec![]),
            ("Plain", vec![]),
            ("Far", vec![]),
            ("INDEX(A1:A1,A2)", vec![0, 1]),
            ("(INDEX(A1:A1,A2))", vec![0, 1]),
            // Joined by commas, specs/0076 P3.
            ("(A1,A2)", vec![]),
            ("((A1,(Plain,Sales)),A2:A2)", vec![]),
            ("(A1,INDEX(A2:A2,1))", vec![1]),
            ("(A1,(A2+1))", vec![1]),
            ("IF(A2,ROW(A1),2)", vec![1]),
            ("INDEX(Data!C1:C9,ROW(INDEX(Data!C1:C9,A2)))", vec![1]),
            ("Pick", vec![0, 2]),
            ("Deep", vec![0, 2]),
            ("Half", vec![1]),
            ("A1+1", vec![0]),
            ("-A1", vec![0]),
            ("A2%", vec![1]),
        ] {
            let text = format!("{f}({argument})");
            let cells = [
                (0, 1, 1, "1"),
                (0, 2, 1, "1"),
                (1, 1, 2, "1"),
                (0, 9, 9, &*text),
            ];
            assert_eq!(edges(&cells, &mut b)[3], expected, "{text}");
        }
    }
    // A name both unread and read gives its edges, in either order.
    for text in ["ROW(Plain)+Plain", "Plain+ROW(Plain)"] {
        let cells = [(0, 1, 1, "1"), (0, 9, 9, text)];
        assert_eq!(edges(&cells, &mut b)[1], [0], "{text}");
    }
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
        (1, 2, 2, "[[#This Row],[Qty]]*2"),
        (1, 3, 2, "Sales[[#This Row],[Qty]]*2"),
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
fn a_database_function_reads_both_areas_whole() {
    // specs/0070 ruling F 2: each formula cell of the database and the
    // criteria is a precedent, the header rows and the cells past the
    // records read included, and is ordered before the call.
    let cells = [
        (0, 5, 6, "DSUM(A1:B3,2,D1:D2)+DCOUNT(A1:B9,,D1:D9)"),
        (0, 1, 1, "\"Qty\""),
        (0, 2, 2, "A1&\"\""),
        (0, 2, 4, "\">1\""),
        (0, 8, 2, "7"),
        (0, 1, 4, "A1"),
    ];
    let f = parsed(&cells);
    let n = nodes(&cells, &f);
    let g = build(&n, &mut book()).expect("built");
    let mut first = g.precedents(0).to_vec();
    first.sort_unstable();
    assert_eq!(first, [1, 2, 3, 4, 5]);
    assert!(ordered(&g, n.len()));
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
    // The counts alone: no clock is read (planning's ruling L 1).
    let g = build(&n, &mut book()).unwrap();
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

/// What a node of [`Sheet1`] became.
#[derive(Clone, Debug, PartialEq)]
enum Got {
    Pending,
    Value(Value),
    Refused,
    Stale,
    Cycle,
}

/// One sheet of formula cells and numbers, evaluated through [`run`] as a
/// caller would (planning's ruling J 2): a formula cell's value is what was
/// computed, a number cell's its number, any other cell empty.
struct Sheet1<'g> {
    graph: &'g Graph,
    formulas: Vec<Formula>,
    at: HashMap<(u32, u32), usize>,
    numbers: HashMap<(u32, u32), f64>,
    got: Vec<Got>,
    components: Vec<Component>,
}

/// The cells [`Sheet1`]'s evaluation reads: `waits` takes the first node of
/// the same component not yet done; `read_refused` whether a refused,
/// stale or cycle cell was read.
struct Reads<'s, 'g> {
    sheet: &'s Sheet1<'g>,
    node: usize,
    waits: Option<u32>,
    read_refused: bool,
}

impl Cells for Reads<'_, '_> {
    fn value(&mut self, cell: &Cell) -> Option<Value> {
        let key = (cell.row, cell.column);
        if let Some(&p) = self.sheet.at.get(&key) {
            return match &self.sheet.got[p] {
                Got::Value(v) => Some(v.clone()),
                Got::Pending => {
                    if self.sheet.graph.component(p) == self.sheet.graph.component(self.node) {
                        self.waits.get_or_insert(p as u32);
                    }
                    None
                }
                _ => {
                    self.read_refused = true;
                    None
                }
            };
        }
        Some(
            self.sheet
                .numbers
                .get(&key)
                .map_or(Value::Empty, |&n| Value::Number(n)),
        )
    }
}

impl Evaluate for Sheet1<'_> {
    fn attempt(&mut self, node: usize) -> Attempt {
        let graph = self.graph;
        let stale = graph.precedents(node).iter().any(|&p| {
            graph.component(p as usize) != graph.component(node)
                && matches!(self.got[p as usize], Got::Refused | Got::Stale | Got::Cycle)
        });
        if stale {
            self.got[node] = Got::Stale;
            return Attempt::Done;
        }
        let mut reads = Reads {
            sheet: self,
            node,
            waits: None,
            read_refused: false,
        };
        let result = crate::eval::evaluate(&self.formulas[node], &mut reads);
        let (waits, read_refused) = (reads.waits, reads.read_refused);
        if let Some(p) = waits {
            return Attempt::Waits(p);
        }
        self.got[node] = match result {
            _ if read_refused => Got::Stale,
            Ok(v) => Got::Value(v),
            Err(_) => Got::Refused,
        };
        Attempt::Done
    }

    fn left(&mut self, node: usize, _capped: bool) {
        self.got[node] = Got::Cycle;
    }

    fn component(&mut self, component: &Component) {
        self.components.push(*component);
    }
}

/// Builds the graph of `cells` ((row, column, text): a text that begins
/// with `=` a formula, any other a number), runs it with the cap given
/// (`None`: [`run`]'s), and gives each formula cell's outcome by (row,
/// column), and the components.
fn evaluated(
    cells: &[(u32, u32, &str)],
    cap: Option<usize>,
) -> (HashMap<(u32, u32), Got>, Vec<Component>) {
    let formula_cells: Vec<(u32, u32, &str)> = cells
        .iter()
        .filter_map(|&(r, c, t)| t.strip_prefix('=').map(|t| (r, c, t)))
        .collect();
    let formulas: Vec<Formula> = formula_cells
        .iter()
        .map(|(_, _, t)| parse(t).unwrap_or_else(|_| panic!("{t}")))
        .collect();
    let nodes: Vec<Node<'_>> = formula_cells
        .iter()
        .zip(&formulas)
        .map(|(&(row, column, _), f)| Node {
            sheet: 0,
            row,
            column,
            formula: Some(f),
        })
        .collect();
    let graph = build(&nodes, &mut book()).expect("under the cap");
    let mut sheet = Sheet1 {
        graph: &graph,
        formulas: formulas.clone(),
        at: formula_cells
            .iter()
            .enumerate()
            .map(|(i, &(r, c, _))| ((r, c), i))
            .collect(),
        numbers: cells
            .iter()
            .filter(|(_, _, t)| !t.starts_with('='))
            .map(|&(r, c, t)| ((r, c), t.parse().expect("a number")))
            .collect(),
        got: vec![Got::Pending; formulas.len()],
        components: Vec::new(),
    };
    match cap {
        None => run(&graph, &mut sheet),
        Some(cap) => run_capped(&graph, &mut sheet, |_| cap),
    }
    let got = formula_cells
        .iter()
        .zip(&sheet.got)
        .map(|(&(r, c, _), g)| ((r, c), g.clone()))
        .collect();
    (got, sheet.components)
}

fn number(n: f64) -> Got {
    Got::Value(Value::Number(n))
}

#[test]
fn an_index_of_its_own_column_that_picks_another_cell_is_computed() {
    let (got, components) = evaluated(&[(1, 2, "=INDEX(B1:B3,3)"), (3, 2, "7")], None);
    assert_eq!(got[&(1, 2)], number(7.0));
    // The graph marks it: it reads its own column.
    assert!(components[0].cycle);
    assert_eq!((components[0].tries, components[0].left), (1, 0));
}

#[test]
fn a_column_each_reading_the_one_above_is_computed_in_any_order_of_the_nodes() {
    let n: u32 = 1000;
    let last = n + 1;
    let mut cells: Vec<(u32, u32, String)> = vec![(1, 2, format!("=INDEX(B1:B{last},{last})"))];
    for row in 2..=n {
        cells.push((row, 2, format!("=INDEX(B1:B{last},{})+1", row - 1)));
    }
    cells.push((last, 2, "1".to_string()));
    for reversed in [false, true] {
        let mut given = cells.clone();
        if reversed {
            given.reverse();
        }
        let given: Vec<(u32, u32, &str)> =
            given.iter().map(|(r, c, t)| (*r, *c, t.as_str())).collect();
        let (got, components) = evaluated(&given, None);
        for row in 1..=n {
            assert_eq!(got[&(row, 2)], number(f64::from(row)), "row {row}");
        }
        assert_eq!(components.len(), 1);
        let c = components[0];
        assert!(c.cycle && !c.capped);
        assert_eq!((c.cells, c.left), (n as usize, 0));
        // At most two tries a cell: not quadratic.
        assert!(c.tries <= 2 * n as usize, "{}", c.tries);
    }
}

#[test]
fn a_cell_that_sums_its_own_column_is_a_cycle() {
    let (got, components) = evaluated(&[(1, 2, "=SUM(B1:B3)"), (2, 2, "4")], None);
    assert_eq!(got[&(1, 2)], Got::Cycle);
    assert_eq!((components[0].cells, components[0].left), (1, 1));
}

#[test]
fn two_cells_that_read_each_other_are_a_cycle() {
    let (got, components) = evaluated(&[(1, 1, "=A2+1"), (2, 1, "=A1+1")], None);
    assert_eq!(got[&(1, 1)], Got::Cycle);
    assert_eq!(got[&(2, 1)], Got::Cycle);
    assert_eq!(components.len(), 1);
    assert!(components[0].cycle && !components[0].capped);
}

#[test]
fn a_branch_not_taken_that_names_the_cell_itself_is_computed() {
    let (got, components) = evaluated(&[(1, 1, "=IF(TRUE,5,A1)")], None);
    assert_eq!(got[&(1, 1)], number(5.0));
    assert!(components[0].cycle);
}

#[test]
fn a_component_with_a_true_cycle_left_computes_the_rest_and_its_readers_are_stale() {
    let (got, components) = evaluated(
        &[
            (1, 2, "=INDEX(B1:B4,4)"),
            (2, 2, "=B3+B1"),
            (3, 2, "=B2+1"),
            (4, 2, "7"),
            (1, 3, "=B2*2"),
            (2, 3, "=B1*2"),
        ],
        None,
    );
    assert_eq!(got[&(1, 2)], number(7.0));
    assert_eq!(got[&(2, 2)], Got::Cycle);
    assert_eq!(got[&(3, 2)], Got::Cycle);
    assert_eq!(got[&(1, 3)], Got::Stale);
    // C2 reads B1 alone, which is computed.
    assert_eq!(got[&(2, 3)], number(14.0));
    let cycle: Vec<&Component> = components.iter().filter(|c| c.cycle).collect();
    assert_eq!(cycle.len(), 1);
    assert_eq!((cycle[0].cells, cycle[0].left), (3, 2));
}

#[test]
fn the_tries_of_a_component_are_capped() {
    let cells = [
        (5, 2, "=INDEX(B1:B6,4)+1"),
        (4, 2, "=INDEX(B1:B6,3)+1"),
        (3, 2, "=INDEX(B1:B6,2)+1"),
        (2, 2, "=INDEX(B1:B6,1)+1"),
        (1, 2, "=INDEX(B1:B6,6)"),
        (6, 2, "1"),
    ];
    let (_, components) = evaluated(&cells, None);
    let tries = components[0].tries;
    assert!(tries > 5 && tries <= 5 * MAX_TRIES_PER_CELL);
    // At the cap: every cell computed.
    let (got, components) = evaluated(&cells, Some(tries));
    assert_eq!(got[&(5, 2)], number(5.0));
    assert!(!components[0].capped);
    assert_eq!(components[0].left, 0);
    // One under: the cells not done are left, as capped.
    let (got, components) = evaluated(&cells, Some(tries - 1));
    assert!(components[0].capped);
    assert!(components[0].left >= 1);
    assert_eq!(got[&(5, 2)], Got::Cycle);
}

#[test]
fn p2_a_ranges_corners_inside_rows_give_their_edges() {
    // specs/0074 ruling K 2, P2's: `A1:A2` is one area and gives none; two
    // references with their sheet joined by `:` are an operator's operands.
    for f in ["ROW", "COLUMN", "ROWS", "COLUMNS", "ISREF", "AREAS"] {
        for (argument, expected) in [
            ("A1:A2", vec![]),
            ("Main!A1:Main!A2", vec![0, 1]),
            ("A1:INDEX(A2:A2,1)", vec![0, 1]),
        ] {
            let text = format!("{f}({argument})");
            let cells = [(0, 1, 1, "1"), (0, 2, 1, "1"), (0, 9, 9, &*text)];
            assert_eq!(edges(&cells, &mut book())[2], expected, "{text}");
        }
    }
}

#[test]
fn p3_type_error_type_and_the_seven_read_every_cell_of_their_areas() {
    let cells = [
        (0, 1, 1, "1"),
        (0, 2, 1, "1"),
        (0, 5, 1, "TYPE(A1:A2)"),
        (0, 5, 2, "ERROR.TYPE(A1:A2)"),
        (0, 5, 3, "DGET(A1:A1,1,A2:A2)+DCOUNTA(A2:A2,,A2)"),
    ];
    assert_eq!(
        edges(&cells, &mut book())[2..],
        [vec![0, 1], vec![0, 1], vec![0, 1]]
    );
}

#[test]
fn p3_a_comma_in_any_other_argument_gives_its_edges() {
    // Refused when evaluated; the graph is of the text.
    let cells = [(0, 1, 1, "1"), (0, 2, 1, "1"), (0, 9, 9, "SUM((A1,A2))")];
    assert_eq!(edges(&cells, &mut book())[2], [0, 1]);
}
