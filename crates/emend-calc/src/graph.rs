//! The graph of a workbook's formula cells (`specs/0065-calc-recalculation.md`,
//! "The graph and the whole workbook (P3)", and planning's ruling I).
//!
//! The caller gives the formula cells ([`Node`]: each one's sheet, row,
//! column and parsed formula, or none for a formula whose precedents are
//! not listed) and the lookups [`Cells`] already has for names and tables,
//! by the calling cell ([`Book`]). Nothing here reads a workbook. [`build`]
//! gives each formula cell's precedents among the formula cells, an order
//! in which every cell comes after the formula cells it reads, and the
//! cells on a cycle ([`Graph`]).
//!
//! # Edges (ruling I 4)
//!
//! A formula reads the cells of each reference, name and table reference
//! in its text: a name followed by P2's rules ([`crate::eval::names`]: asked
//! of the caller as the evaluator asks it, a relative component read from
//! A1 at the calling cell, a name on a cycle of names or past the depth
//! giving nothing), a table reference by its form at the calling cell. An
//! area gives an edge to each formula cell inside it, once per pair of
//! cells. These give no edge, since no value is read: the first argument of
//! `OFFSET`, and in the argument of `ROW`, `COLUMN`, `ROWS`, `COLUMNS`,
//! `ISREF` and `AREAS` a reference or a table reference, in parentheses and
//! joined by commas too, and one that is the whole text of a name there, at
//! any depth of names. Anything else in those six's argument is read, so it
//! gives its edges: a call's own arguments and any other operator's operands,
//! in a name's text too (`specs/0074` ruling I, `specs/0076` ruling N). `INDEX`'s first argument gives an edge to
//! its whole area. A branch not taken still gives its edges: the graph is
//! of the text, not of one evaluation. A cell `OFFSET` or `INDIRECT`
//! reaches, or that the range operator spans between two operands, is not
//! an edge; a caller that reads one before it is computed refuses it.
//! `INDIRECT`'s argument gives its edges as any argument does: its text is
//! a value read (`specs/0069` "Lookup (P3)").
//!
//! A reference to another workbook, to a range of sheets or to a sheet the
//! caller does not hold ([`Book::sheet`]), a deleted sheet's (`#REF!`), a
//! table the caller does not give and a name the caller does not give that
//! is no table's give no edge.
//!
//! # Order and cycles (ruling I 5)
//!
//! The cycles are the strongly connected components (Tarjan's method),
//! read with a stack of its own, not recursion. A component is found after
//! every component it reads, so the order is the components in the order
//! they are found. The walk starts from each node in turn, in the order
//! the nodes are given, and follows each node's precedents in order, so
//! components with no path between them come in an order fixed by the
//! nodes and their edges, never by a hash map's. A cell is on a cycle when
//! its component holds two or more cells, or when it reads itself.
//!
//! # Evaluating a cycle (planning's ruling J 2)
//!
//! [`run`] gives the caller each cell to evaluate, component by component
//! in the order ([`Evaluate`]). A cell outside every cycle is tried once.
//! A component on a cycle is not refused for its text: Excel finds a cycle
//! by what an evaluation reads. Its cells are tried in the order; a try
//! that reads a formula cell of the same component not yet computed is
//! put back ([`Attempt::Waits`]) and tried again once that cell is done.
//! When no cell left can be done, those left are the cycle
//! ([`Evaluate::left`]). Nothing is ever given a cached value of a cell
//! the component holds: the caller computes from what was computed.
//!
//! The tries of one component are capped at [`MAX_TRIES_PER_CELL`] times
//! its cells; past that the cells left are given to [`Evaluate::left`] as
//! capped. A cell is tried once, then once more each time a cell it waits
//! on is done, so a column whose cells each read the one above takes at
//! most two tries a cell, in any order of the nodes given: the tries grow
//! with the cells and with the waits, never with their square unless a
//! cell waits on every other in turn, which the cap ends.
//!
//! # Bounds (ruling I 6)
//!
//! Nothing recurses: the walk of a formula's text, of a name's and the
//! search for cycles each keep a stack of their own. At most [`MAX_EDGES`]
//! edges are found for one workbook, counted before each cell's are made
//! once; past that [`build`] gives [`TooManyEdges`] and no order.
//!
//! An area's formula cells are found in a map of each sheet's formula cells
//! ordered by column and then row: for each column of the area that holds
//! a formula cell, found by a search from the last column seen, one search
//! to the area's top row and a walk to its bottom. The cost of an area is
//! the columns of it that hold a formula cell and the cells it finds, each
//! by a search in the map, never the cells of the sheet or of the area: a
//! whole column over a column of formula cells costs the cells found.

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};

use emend::refs::Sheets;

use crate::eval::functions::{self, FUNCTIONS, Function};
use crate::eval::names::{self, Names, State};
use crate::eval::table::{self, Got};
use crate::eval::{Cell, Cells, Sheet, Table, area_of, own_text, sheet_of};
use crate::parser::{Binary, Expr, Formula};
use crate::value::Value;

/// The most edges found for one workbook (ruling I 6).
pub const MAX_EDGES: usize = 1 << 22;

/// The tries of one component, by its cells (ruling J 2): a component of
/// `n` cells is tried at most `MAX_TRIES_PER_CELL * n` times.
pub const MAX_TRIES_PER_CELL: usize = 8;

/// One formula cell: its sheet (the caller's index), row and column, each
/// from 1, and its parsed formula; `None` for a formula whose precedents
/// are not listed (a text the parser refuses, a formula the caller keeps).
#[derive(Clone, Copy, Debug)]
pub struct Node<'f> {
    /// The caller's index of the cell's sheet.
    pub sheet: usize,
    /// The cell's row, from 1.
    pub row: u32,
    /// The cell's column, from 1.
    pub column: u32,
    /// The cell's formula, or `None`.
    pub formula: Option<&'f Formula>,
}

/// The lookups the graph needs, by the calling cell.
pub trait Book {
    /// The index of the sheet a reference names, from a cell on the sheet
    /// `calling`: `None` names that sheet; `None` back when it is no one
    /// sheet the caller holds (another workbook, a range of sheets, a sheet
    /// not held).
    fn sheet(&mut self, calling: usize, sheet: Option<&Sheet>) -> Option<usize>;

    /// A name's text, as [`Cells::name`] gives it for a cell on the sheet
    /// `calling`.
    fn name(&mut self, calling: usize, sheet: Option<&Sheet>, name: &str) -> Option<String>;

    /// A workbook name's text, as [`Cells::workbook_name`] gives it.
    fn workbook_name(&mut self, name: &str) -> Option<String> {
        let _ = name;
        None
    }

    /// A table, as [`Cells::table`] gives it for the cell at `calling`
    /// (sheet, row, column).
    fn table(&mut self, calling: (usize, u32, u32), name: Option<&str>) -> Option<Table>;
}

/// What an edge came through, for a count of its form.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Through {
    /// An A1 reference.
    Reference,
    /// A table reference, or a table's name alone.
    Table,
}

/// How an edge was found: its leaf, whether a name's text was entered on
/// the way, and the innermost listed function whose argument held it, with
/// the argument's place from 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Via {
    /// The leaf that gave the area.
    pub through: Through,
    /// Whether the leaf is in a name's text.
    pub in_name: bool,
    /// The innermost listed function and the argument's place, or `None`
    /// outside every listed function's call.
    pub call: Option<(&'static str, usize)>,
}

/// More edges than [`MAX_EDGES`] were found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TooManyEdges;

/// A workbook's graph ([`build`]).
#[derive(Debug)]
pub struct Graph {
    /// Each node's first edge in `edges`, and one more for the end.
    starts: Vec<usize>,
    edges: Vec<u32>,
    vias: Vec<Via>,
    order: Vec<u32>,
    cycle: Vec<bool>,
    /// Each component's first place in `order`, and one more for the end.
    bounds: Vec<usize>,
    /// Each node's component, an index of `bounds`.
    component: Vec<u32>,
}

impl Graph {
    /// The formula cells a node reads, as indices of the nodes given, each
    /// once, in order.
    #[must_use]
    pub fn precedents(&self, node: usize) -> &[u32] {
        &self.edges[self.starts[node]..self.starts[node + 1]]
    }

    /// How each of [`Graph::precedents`] was found, in the same order.
    #[must_use]
    pub fn vias(&self, node: usize) -> &[Via] {
        &self.vias[self.starts[node]..self.starts[node + 1]]
    }

    /// Every node once, each after the nodes it reads; the nodes of one
    /// cycle together.
    #[must_use]
    pub fn order(&self) -> &[u32] {
        &self.order
    }

    /// Whether a node is on a cycle.
    #[must_use]
    pub fn on_cycle(&self, node: usize) -> bool {
        self.cycle[node]
    }

    /// The edges, each pair of cells once.
    #[must_use]
    pub fn edge_count(&self) -> usize {
        self.edges.len()
    }

    /// A node's component: the same number for the nodes of one cycle.
    #[must_use]
    pub fn component(&self, node: usize) -> usize {
        self.component[node] as usize
    }

    /// The nodes of a component, in the order.
    #[must_use]
    pub fn members(&self, component: usize) -> &[u32] {
        &self.order[self.bounds[component]..self.bounds[component + 1]]
    }

    /// The components, numbered in the order.
    #[must_use]
    pub fn component_count(&self) -> usize {
        self.bounds.len() - 1
    }
}

/// How a try of one cell ended ([`Evaluate::attempt`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Attempt {
    /// The cell is done: computed, refused, kept or stale, as the caller
    /// decided.
    Done,
    /// The cell read this node, a formula cell of its own component not
    /// yet done: try it again once that node is done.
    Waits(u32),
}

/// One component as [`run`] left it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Component {
    /// Its number ([`Graph::component`]).
    pub index: usize,
    /// Its cells.
    pub cells: usize,
    /// Whether it is on a cycle ([`Graph::on_cycle`]).
    pub cycle: bool,
    /// The tries made.
    pub tries: usize,
    /// The cells left, given to [`Evaluate::left`].
    pub left: usize,
    /// Whether the tries reached the cap.
    pub capped: bool,
}

/// The caller's side of [`run`].
pub trait Evaluate {
    /// Tries one node: decides it and says [`Attempt::Done`], or says what
    /// it waits on.
    fn attempt(&mut self, node: usize) -> Attempt;

    /// A node of a component that could not be done: on a cycle, or left
    /// when the tries were capped.
    fn left(&mut self, node: usize, capped: bool);

    /// A component, once each of its nodes is done or left.
    fn component(&mut self, _component: &Component) {}
}

/// Tries every node, component by component in the order, as the module's
/// documentation says.
pub fn run<E: Evaluate + ?Sized>(graph: &Graph, caller: &mut E) {
    run_capped(graph, caller, |cells| {
        cells.saturating_mul(MAX_TRIES_PER_CELL)
    });
}

/// [`run`] with the cap of a component of so many cells given, for the
/// tests at each side of it.
pub(crate) fn run_capped<E: Evaluate + ?Sized>(
    graph: &Graph,
    caller: &mut E,
    cap: impl Fn(usize) -> usize,
) {
    let mut done = vec![false; graph.cycle.len()];
    let mut waiting: HashMap<u32, Vec<u32>> = HashMap::new();
    let mut queue: VecDeque<u32> = VecDeque::new();
    for index in 0..graph.component_count() {
        let members = graph.members(index);
        let cap = cap(members.len());
        queue.clear();
        waiting.clear();
        queue.extend(members.iter().copied());
        let mut tries = 0;
        let mut capped = false;
        while let Some(v) = queue.pop_front() {
            if tries == cap {
                capped = true;
                break;
            }
            tries += 1;
            match caller.attempt(v as usize) {
                Attempt::Done => {
                    done[v as usize] = true;
                    if let Some(w) = waiting.remove(&v) {
                        queue.extend(w);
                    }
                }
                Attempt::Waits(p)
                    if graph.component.get(p as usize) == Some(&(index as u32))
                        && !done[p as usize] =>
                {
                    waiting.entry(p).or_default().push(v);
                }
                // A node of another component, or one done: try again.
                Attempt::Waits(_) => queue.push_back(v),
            }
        }
        let mut left = 0;
        for &v in members {
            if !done[v as usize] {
                left += 1;
                caller.left(v as usize, capped);
            }
        }
        caller.component(&Component {
            index,
            cells: members.len(),
            cycle: members.first().is_some_and(|&v| graph.cycle[v as usize]),
            tries,
            left,
            capped,
        });
    }
}

/// The graph of `nodes`, their names and tables asked of `book`.
///
/// # Errors
///
/// [`TooManyEdges`] when more than [`MAX_EDGES`] edges are found.
pub fn build<B: Book + ?Sized>(nodes: &[Node<'_>], book: &mut B) -> Result<Graph, TooManyEdges> {
    build_capped(nodes, book, MAX_EDGES)
}

/// [`build`] with the cap given, for the tests at each side of it.
pub(crate) fn build_capped<B: Book + ?Sized>(
    nodes: &[Node<'_>],
    book: &mut B,
    cap: usize,
) -> Result<Graph, TooManyEdges> {
    // Each sheet's formula cells by (column, row).
    let mut cells: BTreeMap<(usize, u32, u32), u32> = BTreeMap::new();
    for (i, n) in nodes.iter().enumerate() {
        let i = u32::try_from(i).map_err(|_| TooManyEdges)?;
        cells.entry((n.sheet, n.column, n.row)).or_insert(i);
    }
    let mut found = 0usize;
    let mut starts = Vec::with_capacity(nodes.len() + 1);
    let mut edges: Vec<u32> = Vec::new();
    let mut vias: Vec<Via> = Vec::new();
    for node in nodes {
        starts.push(edges.len());
        let Some(formula) = node.formula else {
            continue;
        };
        let mut own: Vec<(u32, Via)> = Vec::new();
        let mut reached = |rect: Rect, via: Via, own: &mut Vec<(u32, Via)>| {
            within(&cells, rect, |target| {
                found += 1;
                own.push((target, via));
                found <= cap
            })
        };
        if !walk(node, formula, book, &mut reached, &mut own) {
            return Err(TooManyEdges);
        }
        // Each pair once, the first way found kept.
        own.sort_by_key(|(target, _)| *target);
        own.dedup_by_key(|(target, _)| *target);
        for (target, via) in own {
            edges.push(target);
            vias.push(via);
        }
    }
    starts.push(edges.len());
    let mut graph = Graph {
        starts,
        edges,
        vias,
        order: Vec::with_capacity(nodes.len()),
        cycle: vec![false; nodes.len()],
        bounds: vec![0],
        component: vec![0; nodes.len()],
    };
    components(&mut graph);
    Ok(graph)
}

/// A rectangle of cells on one sheet.
#[derive(Clone, Copy, Debug)]
struct Rect {
    sheet: usize,
    top: u32,
    left: u32,
    bottom: u32,
    right: u32,
}

/// Gives `take` each formula cell inside `rect`, column by column, until it
/// returns false; whether it never did.
fn within(
    cells: &BTreeMap<(usize, u32, u32), u32>,
    rect: Rect,
    mut take: impl FnMut(u32) -> bool,
) -> bool {
    let mut column = rect.left;
    loop {
        // The next column at or after `column` that holds a formula cell.
        let Some((&(sheet, next, _), _)) = cells.range((rect.sheet, column, 0)..).next() else {
            return true;
        };
        if sheet != rect.sheet || next > rect.right {
            return true;
        }
        for (_, &target) in cells.range((sheet, next, rect.top)..=(sheet, next, rect.bottom)) {
            if !take(target) {
                return false;
            }
        }
        match next.checked_add(1) {
            Some(c) => column = c,
            None => return true,
        }
    }
}

/// One expression waiting to be walked: the name whose text holds it, its
/// entry in [`Names`] (`None` for the formula's own text), and the
/// innermost listed call that holds it.
struct Waiting<'e> {
    expr: &'e Expr,
    within: Option<usize>,
    call: Option<(&'static str, usize)>,
    /// Whether it is the argument of `ROW`, `COLUMN`, `ROWS`, `COLUMNS`,
    /// `ISREF` or `AREAS`: a reference there is not read (`specs/0074` ruling
    /// I 2).
    unread: bool,
}

/// The caller's lookups as [`Cells`] at one cell, for [`Names::resolve`]
/// and the table lookups.
struct At<'b, B: Book + ?Sized> {
    book: &'b mut B,
    sheet: usize,
    row: u32,
    column: u32,
}

impl<B: Book + ?Sized> Cells for At<'_, B> {
    fn value(&mut self, _cell: &Cell) -> Option<Value> {
        None
    }

    fn own_cell(&self) -> Option<(u32, u32)> {
        Some((self.row, self.column))
    }

    fn name(&mut self, sheet: Option<&Sheet>, name: &str) -> Option<String> {
        self.book.name(self.sheet, sheet, name)
    }

    fn workbook_name(&mut self, name: &str) -> Option<String> {
        self.book.workbook_name(name)
    }

    fn table(&mut self, name: Option<&str>) -> Option<Table> {
        self.book.table((self.sheet, self.row, self.column), name)
    }
}

/// The name of a listed function, from the table.
fn function_name(f: Function) -> &'static str {
    FUNCTIONS
        .iter()
        .find(|(_, g, ..)| *g == f)
        .map_or("", |(name, ..)| name)
}

/// Walks one formula's text, the texts of its names included, and gives
/// `reached` each area it reads; false when `reached` stopped.
fn walk<B: Book + ?Sized>(
    node: &Node<'_>,
    formula: &Formula,
    book: &mut B,
    reached: &mut impl FnMut(Rect, Via, &mut Vec<(u32, Via)>) -> bool,
    own: &mut Vec<(u32, Via)>,
) -> bool {
    let mut at = At {
        book,
        sheet: node.sheet,
        row: node.row,
        column: node.column,
    };
    let names = Names::resolve(formula, &mut at);
    // A relative component of a name's text moves by the calling cell
    // (ruling D 3); a cell at row or column 0 reads none (ruling E 4).
    let shift = node.row.checked_sub(1).zip(node.column.checked_sub(1));
    // Each name's text is entered once for the cell as read, and once as
    // unread: its areas are the same each time.
    let mut entered: HashSet<(usize, bool)> = HashSet::new();
    let mut waiting = vec![Waiting {
        expr: &formula.expr,
        within: None,
        call: None,
        unread: false,
    }];
    let mut area = |sheet: Option<&Sheet>, top, left, bottom, right, via, at: &mut At<'_, B>| {
        let Some(sheet) = at.book.sheet(node.sheet, sheet) else {
            return true;
        };
        let rect = Rect {
            sheet,
            top,
            left,
            bottom,
            right,
        };
        reached(rect, via, own)
    };
    while let Some(w) = waiting.pop() {
        let via = |through| Via {
            through,
            in_name: w.within.is_some(),
            call: w.call,
        };
        match w.expr {
            Expr::Reference { .. } | Expr::Structured { .. } if w.unread => {}
            Expr::Reference {
                token,
                reference,
                qualifier,
            } => {
                if qualifier
                    .as_ref()
                    .is_some_and(|q| q.sheets == Sheets::Deleted)
                {
                    continue;
                }
                let moved = if w.within.is_some() {
                    // A name's reference names its sheet (ruling D 3).
                    if qualifier.is_none() {
                        continue;
                    }
                    if reference.components.iter().any(|c| !c.absolute) {
                        match shift {
                            Some(by) => Some(by),
                            None => continue,
                        }
                    } else {
                        None
                    }
                } else {
                    None
                };
                let sheet = qualifier.as_ref().map(|q| sheet_of(token, q));
                let a = area_of(sheet, reference, moved);
                if let Some((s, top, left, bottom, right)) = a.corners()
                    && !area(
                        s,
                        top,
                        left,
                        bottom,
                        right,
                        via(Through::Reference),
                        &mut at,
                    )
                {
                    return false;
                }
            }
            Expr::Structured { token, qualifier } => {
                if qualifier.is_some() {
                    continue;
                }
                let Some((name, spec)) = table::split(&token.text) else {
                    continue;
                };
                let Some(t) = at.table(name) else {
                    continue;
                };
                if !table_area(&t, &spec, node, via(Through::Table), &mut area, &mut at) {
                    return false;
                }
            }
            Expr::Name { token, qualifier } => {
                let sheet = qualifier.as_ref().map(|q| sheet_of(token, q));
                if sheet.as_ref().is_some_and(|s| s.sheets == Sheets::Deleted)
                    || !names::asked(sheet.as_ref())
                {
                    continue;
                }
                let written = own_text(token, qualifier.as_ref());
                // Looked up in the scope of the text it is written in
                // (specs/0066 ruling G 4).
                let Some(entry) = names.index(w.within, sheet.as_ref(), written) else {
                    continue;
                };
                if !entered.insert((entry, w.unread)) {
                    continue;
                }
                match names.state(entry) {
                    State::Body { formula, .. } => waiting.push(Waiting {
                        expr: &formula.expr,
                        within: Some(entry),
                        call: w.call,
                        unread: w.unread,
                    }),
                    State::Missing if sheet.is_none() && !w.unread => {
                        // A table's name alone gives its data.
                        if let Some(t) = at.table(Some(written))
                            && !table_area(
                                &t,
                                &table::Spec::data(),
                                node,
                                via(Through::Table),
                                &mut area,
                                &mut at,
                            )
                        {
                            return false;
                        }
                    }
                    _ => {}
                }
            }
            Expr::Call {
                name,
                qualifier,
                arguments,
                ..
            } => {
                let f = if qualifier.is_some() {
                    None
                } else {
                    functions::find(&name.text.to_ascii_uppercase()).map(|(f, ..)| f)
                };
                for (i, arg) in arguments.iter().enumerate() {
                    // Every edit feeds a formula that calls OFFSET, so its
                    // first argument needs no edge (ruling I 4).
                    if f == Some(Function::Offset) && i == 0 {
                        continue;
                    }
                    if let Some(expr) = arg.value.as_ref() {
                        waiting.push(Waiting {
                            expr,
                            within: w.within,
                            call: f.map(|f| (function_name(f), i)).or(w.call),
                            unread: matches!(
                                f,
                                Some(
                                    Function::Row
                                        | Function::Column
                                        | Function::Rows
                                        | Function::Columns
                                        | Function::IsRef
                                        | Function::Areas
                                )
                            ),
                        });
                    }
                }
            }
            Expr::Group { inner, .. } => waiting.push(Waiting {
                expr: inner,
                within: w.within,
                call: w.call,
                unread: w.unread,
            }),
            Expr::Prefix { operand, .. } | Expr::Percent { operand, .. } => {
                waiting.push(Waiting {
                    expr: operand,
                    within: w.within,
                    call: w.call,
                    unread: false,
                });
            }
            Expr::Chain { first, steps } => {
                // The references a comma joins are as unread as one alone.
                let unread = w.unread && steps.iter().all(|s| s.kind == Binary::Union);
                for e in std::iter::once(&**first).chain(steps.iter().map(|s| &s.right)) {
                    waiting.push(Waiting {
                        expr: e,
                        within: w.within,
                        call: w.call,
                        unread,
                    });
                }
            }
            Expr::Number(_)
            | Expr::Text(_)
            | Expr::Boolean(_)
            | Expr::Error { .. }
            | Expr::Array(_) => {}
        }
    }
    true
}

/// Gives `area` the area a table reference names at the calling cell; an
/// error or a refusal gives none.
fn table_area<B: Book + ?Sized>(
    t: &Table,
    spec: &table::Spec,
    node: &Node<'_>,
    via: Via,
    area: &mut impl FnMut(Option<&Sheet>, u32, u32, u32, u32, Via, &mut At<'_, B>) -> bool,
    at: &mut At<'_, B>,
) -> bool {
    match table::area(t, spec, Some((node.row, node.column))) {
        Got::Area(a) => match a.corners() {
            Some((s, top, left, bottom, right)) => area(s, top, left, bottom, right, via, at),
            None => true,
        },
        Got::Error(_) | Got::Refused => true,
    }
}

/// Finds the strongly connected components (Tarjan's method, with a stack
/// of its own), sets the order (each component after those it reads) and
/// marks the cells on a cycle.
fn components(graph: &mut Graph) {
    let n = graph.starts.len() - 1;
    let mut index: Vec<Option<usize>> = vec![None; n];
    let mut low = vec![0usize; n];
    let mut on = vec![false; n];
    let mut held: Vec<usize> = Vec::new();
    let mut counter = 0;
    for start in 0..n {
        if index[start].is_some() {
            continue;
        }
        index[start] = Some(counter);
        low[start] = counter;
        counter += 1;
        held.push(start);
        on[start] = true;
        let mut stack: Vec<(usize, usize)> = vec![(start, 0)];
        while let Some(top) = stack.last_mut() {
            let (v, next) = *top;
            if let Some(&w) = graph.precedents(v).get(next) {
                top.1 += 1;
                let w = w as usize;
                match index[w] {
                    None => {
                        index[w] = Some(counter);
                        low[w] = counter;
                        counter += 1;
                        held.push(w);
                        on[w] = true;
                        stack.push((w, 0));
                    }
                    Some(i) if on[w] => low[v] = low[v].min(i),
                    Some(_) => {}
                }
                continue;
            }
            stack.pop();
            if let Some(&(u, _)) = stack.last() {
                low[u] = low[u].min(low[v]);
            }
            if Some(low[v]) == index[v] {
                let mut component = Vec::new();
                while let Some(w) = held.pop() {
                    on[w] = false;
                    component.push(w);
                    if w == v {
                        break;
                    }
                }
                let on_cycle =
                    component.len() > 1 || graph.precedents(v).binary_search(&(v as u32)).is_ok();
                let number = (graph.bounds.len() - 1) as u32;
                for &w in component.iter().rev() {
                    graph.cycle[w] = on_cycle;
                    graph.component[w] = number;
                    graph.order.push(w as u32);
                }
                graph.bounds.push(graph.order.len());
            }
        }
    }
}

#[cfg(test)]
mod tests;
