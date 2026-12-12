//! The formula parser (`specs/0061-calc-survey-and-parser.md`, "The parser
//! (P2)", and planning's ruling B).
//!
//! [`parse`] reads a formula's text into a [`Formula`]; [`print_back`] writes a
//! [`Formula`] back. The text is first split by `emend::refs::spans`, so a
//! reference, a structured reference, a name and a function's name are read
//! exactly as emend's lexer reads them; the rest of the text (operators,
//! numbers, strings, errors, booleans, brackets, separators and whitespace)
//! is split here into tokens.
//!
//! # The tree
//!
//! Every token of the text is a [`Token`] in the tree, holding its own bytes
//! as written and the whitespace written before it. The tree holds no copy of
//! the whole text: [`print_back`] joins the tokens in order, then the
//! [`Formula::trailing`] whitespace, and the result is the parsed text byte
//! for byte. Letter case, `$`, quoting and spacing are kept by the tokens
//! that carry them.
//!
//! Operators of one precedence written in a row are one [`Expr::Chain`],
//! read left to right, so a long sum does not deepen the tree.
//!
//! # Precedence
//!
//! From the tightest: the range `:`, the intersection (whitespace between
//! two operands), the union `,` (outside a call's arguments and an array);
//! the prefix `-` and `+`; the percent `%`; the power `^`; `*` and `/`; `+`
//! and `-`; the concatenation `&`; the comparisons `=`, `<>`, `<`, `<=`, `>`,
//! `>=`. Every binary operator is read left to right, as Excel reads it
//! (`2^3^2` is `(2^3)^2`), and a prefix binds tighter than `^` (`-2^2` is
//! `(-2)^2`).
//!
//! # Refusals
//!
//! A text outside the grammar returns a [`Refusal`]: its [`Class`] and the
//! byte position it was found at. No text panics.
//!
//! # Limits
//!
//! - Parentheses (a call's or a group's) nest at most [`MAX_DEPTH`] deep;
//!   one deeper is refused as [`Class::TooDeep`].
//! - [`parse`], [`print_back`] and dropping a tree do not recurse: what waits is
//!   on stacks of their own on the heap, so the native stack they need does
//!   not grow with the text (the 32-bit static target has a small stack).
//!   The derived `Clone`, `PartialEq` and `Debug` of [`Expr`] do recurse,
//!   once per level of the tree.
//! - Positions are byte offsets, `usize`: a formula is held in memory
//!   whole, and Excel caps its length at 8192 characters.

use std::fmt;

use emend::refs::{self, Kind, Qualifier, Reference};

/// The deepest nesting of parentheses, calls' and groups' together, that
/// [`parse`] accepts. Excel's own limit on nested functions is 64.
pub const MAX_DEPTH: usize = 64;

/// One token of a formula's text, as written.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Token {
    /// The whitespace written before the token, possibly empty.
    pub space: String,
    /// The token's own bytes. An intersection's token is the whitespace
    /// that is the operator, with an empty [`Token::space`].
    pub text: String,
    /// The byte offset of [`Token::text`] in the formula's text.
    pub at: usize,
}

/// A parsed formula.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Formula {
    /// The expression.
    pub expr: Expr,
    /// The whitespace written after the last token, possibly empty.
    pub trailing: String,
}

/// A binary operator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Binary {
    /// `:`
    Range,
    /// Whitespace between two operands.
    Intersection,
    /// `,` outside a call's arguments and an array.
    Union,
    /// `^`
    Power,
    /// `*`
    Multiply,
    /// `/`
    Divide,
    /// `+`
    Add,
    /// `-`
    Subtract,
    /// `&`
    Concatenate,
    /// `=`
    Equal,
    /// `<>`
    NotEqual,
    /// `<`
    Less,
    /// `<=`
    LessOrEqual,
    /// `>`
    Greater,
    /// `>=`
    GreaterOrEqual,
}

/// A prefix operator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Prefix {
    /// `+`
    Plus,
    /// `-`
    Minus,
}

/// One operator of a [`Expr::Chain`] and the operand after it.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Step {
    /// The operator's token.
    pub op: Token,
    /// The operator.
    pub kind: Binary,
    /// The operand after it.
    pub right: Expr,
}

/// One argument of a call, and the comma after it if one is written.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Argument {
    /// The argument; `None` for an empty argument, as the second of
    /// `IF(A1,,2)`.
    pub value: Option<Expr>,
    /// The `,` after the argument; `None` for the last.
    pub comma: Option<Token>,
}

/// One element of an array constant, and the comma after it if one is
/// written.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Element {
    /// A number, text, boolean or error literal, or a number after one `-`
    /// or `+` (an [`Expr::Prefix`]).
    pub value: Expr,
    /// The `,` after it; `None` for a row's last.
    pub comma: Option<Token>,
}

/// One row of an array constant, and the `;` after it if one is written.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Row {
    /// The row's elements.
    pub elements: Vec<Element>,
    /// The `;` after the row; `None` for the last.
    pub semicolon: Option<Token>,
}

/// An array constant, as `{1,2;3,4}`. Every row has the same number of
/// elements.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Array {
    /// The `{`.
    pub open: Token,
    /// The rows.
    pub rows: Vec<Row>,
    /// The `}`.
    pub close: Token,
}

/// An expression.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Expr {
    /// A number literal.
    Number(Token),
    /// A text literal, its quotes included and a doubled quote kept.
    Text(Token),
    /// `TRUE` or `FALSE`, in any case.
    Boolean(Token),
    /// An error literal, as `#N/A`, possibly qualified (`Sheet1!#REF!`).
    Error {
        /// The token, its qualifier and `!` included.
        token: Token,
        /// The qualifier, as the lexer read it.
        qualifier: Option<Qualifier>,
    },
    /// An A1 reference: a cell, an area, whole columns or whole rows.
    Reference {
        /// The token, its qualifier and `!` included.
        token: Token,
        /// The reference, as the lexer read it; its byte ranges are offsets
        /// in the formula's text.
        reference: Reference,
        /// The qualifier, as the lexer read it.
        qualifier: Option<Qualifier>,
    },
    /// A structured reference, kept whole.
    Structured {
        /// The token, its qualifier and `!` included.
        token: Token,
        /// The qualifier, as the lexer read it.
        qualifier: Option<Qualifier>,
    },
    /// A name.
    Name {
        /// The token, its qualifier and `!` included.
        token: Token,
        /// The qualifier, as the lexer read it.
        qualifier: Option<Qualifier>,
    },
    /// A function call.
    Call {
        /// The function's name, its qualifier and `!` included.
        name: Token,
        /// The qualifier, as the lexer read it.
        qualifier: Option<Qualifier>,
        /// The `(`.
        open: Token,
        /// The arguments; empty for `F()`.
        arguments: Vec<Argument>,
        /// The `)`.
        close: Token,
    },
    /// An expression in parentheses.
    Group {
        /// The `(`.
        open: Token,
        /// The expression.
        inner: Box<Expr>,
        /// The `)`.
        close: Token,
    },
    /// An array constant.
    Array(Array),
    /// Prefix operators before an operand, the first written first: `--A1`
    /// is two.
    Prefix {
        /// The operators, in the order written.
        ops: Vec<(Token, Prefix)>,
        /// The operand.
        operand: Box<Expr>,
    },
    /// One or more `%` after an operand.
    Percent {
        /// The operand.
        operand: Box<Expr>,
        /// The `%` tokens, in the order written.
        ops: Vec<Token>,
    },
    /// Binary operators of one precedence written in a row, read left to
    /// right: `1+2-3` is one chain of two steps.
    Chain {
        /// The first operand.
        first: Box<Expr>,
        /// Each operator and the operand after it.
        steps: Vec<Step>,
    },
}

/// Why a text was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum Class {
    /// emend's lexer could not split the text.
    Unreadable,
    /// The text holds no token.
    Empty,
    /// A character the grammar has no place for, as a lone `$` or `@`.
    UnknownCharacter,
    /// An operator, separator, bracket or the end where an operand was
    /// expected.
    ExpectedOperand,
    /// A token where an operator or the end was expected.
    UnexpectedToken,
    /// A `(` or `{` that is not closed.
    Unclosed,
    /// An array constant's element that is not a literal, or is empty.
    ArrayElement,
    /// An array constant whose rows differ in length.
    ArrayShape,
    /// Parentheses nested deeper than [`MAX_DEPTH`].
    TooDeep,
}

impl Class {
    /// Every class, in order.
    pub const ALL: [Class; 9] = [
        Class::Unreadable,
        Class::Empty,
        Class::UnknownCharacter,
        Class::ExpectedOperand,
        Class::UnexpectedToken,
        Class::Unclosed,
        Class::ArrayElement,
        Class::ArrayShape,
        Class::TooDeep,
    ];

    /// The class's fixed key, lower case with `_`, as a count prints it.
    pub fn key(self) -> &'static str {
        match self {
            Class::Unreadable => "unreadable",
            Class::Empty => "empty",
            Class::UnknownCharacter => "unknown_character",
            Class::ExpectedOperand => "expected_operand",
            Class::UnexpectedToken => "unexpected_token",
            Class::Unclosed => "unclosed",
            Class::ArrayElement => "array_element",
            Class::ArrayShape => "array_shape",
            Class::TooDeep => "too_deep",
        }
    }
}

/// A text [`parse`] refused: why, and where.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Refusal {
    /// Why.
    pub class: Class,
    /// The byte offset in the text where it was found: the token's start,
    /// or the text's length at its end.
    pub at: usize,
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "a formula was refused ({}) at byte {}",
            self.class.key(),
            self.at
        )
    }
}

impl std::error::Error for Refusal {}

/// Reads a formula's text, as a cell's `f` element holds it (no leading
/// `=`), into a tree.
///
/// # Errors
///
/// A [`Refusal`] when the text is outside the grammar.
pub fn parse(text: &str) -> Result<Formula, Refusal> {
    let spans = refs::spans(text).map_err(|_| Refusal {
        class: Class::Unreadable,
        at: 0,
    })?;
    let (toks, trailing) = tokens(text, spans)?;
    if toks.is_empty() {
        return Err(Refusal {
            class: Class::Empty,
            at: text.len(),
        });
    }
    let mut parser = Parser {
        toks,
        next: 0,
        end: text.len(),
        frames: Vec::new(),
        ops: Vec::new(),
        values: Vec::new(),
    };
    let expr = parser.run()?;
    Ok(Formula { expr, trailing })
}

/// Writes a tree back: each token's whitespace and bytes in order, then the
/// trailing whitespace. For a tree [`parse`] returned, the text it read. It
/// does not recurse: the tree waits on a stack of its own.
pub fn print_back(formula: &Formula) -> String {
    let mut out = String::new();
    let mut stack = vec![Item::Expr(&formula.expr)];
    let mut parts = Vec::new();
    while let Some(item) = stack.pop() {
        match item {
            Item::Token(token) => {
                out.push_str(&token.space);
                out.push_str(&token.text);
            }
            Item::Expr(expr) => {
                parts.clear();
                parts_of(expr, &mut parts);
                stack.extend(parts.drain(..).rev());
            }
        }
    }
    out.push_str(&formula.trailing);
    out
}

/// A token or an expression waiting to be printed.
enum Item<'a> {
    Token(&'a Token),
    Expr(&'a Expr),
}

/// An expression's tokens and operands, in the order written.
fn parts_of<'a>(expr: &'a Expr, parts: &mut Vec<Item<'a>>) {
    match expr {
        Expr::Number(t) | Expr::Text(t) | Expr::Boolean(t) => parts.push(Item::Token(t)),
        Expr::Error { token, .. }
        | Expr::Reference { token, .. }
        | Expr::Structured { token, .. }
        | Expr::Name { token, .. } => parts.push(Item::Token(token)),
        Expr::Call {
            name,
            open,
            arguments,
            close,
            ..
        } => {
            parts.push(Item::Token(name));
            parts.push(Item::Token(open));
            for argument in arguments {
                if let Some(value) = &argument.value {
                    parts.push(Item::Expr(value));
                }
                if let Some(comma) = &argument.comma {
                    parts.push(Item::Token(comma));
                }
            }
            parts.push(Item::Token(close));
        }
        Expr::Group { open, inner, close } => {
            parts.push(Item::Token(open));
            parts.push(Item::Expr(inner));
            parts.push(Item::Token(close));
        }
        Expr::Array(array) => {
            parts.push(Item::Token(&array.open));
            for row in &array.rows {
                for element in &row.elements {
                    parts.push(Item::Expr(&element.value));
                    if let Some(comma) = &element.comma {
                        parts.push(Item::Token(comma));
                    }
                }
                if let Some(semicolon) = &row.semicolon {
                    parts.push(Item::Token(semicolon));
                }
            }
            parts.push(Item::Token(&array.close));
        }
        Expr::Prefix { ops, operand } => {
            for (op, _) in ops {
                parts.push(Item::Token(op));
            }
            parts.push(Item::Expr(operand));
        }
        Expr::Percent { operand, ops } => {
            parts.push(Item::Expr(operand));
            for op in ops {
                parts.push(Item::Token(op));
            }
        }
        Expr::Chain { first, steps } => {
            parts.push(Item::Expr(first));
            for step in steps {
                parts.push(Item::Token(&step.op));
                parts.push(Item::Expr(&step.right));
            }
        }
    }
}

impl Expr {
    /// An expression with no token and no operand, left where an operand
    /// was moved out while a tree is dropped.
    fn hollow() -> Expr {
        Expr::Number(Token {
            space: String::new(),
            text: String::new(),
            at: 0,
        })
    }

    /// Moves the expression's operands out into `out`.
    fn take_operands(&mut self, out: &mut Vec<Expr>) {
        match self {
            Expr::Number(_)
            | Expr::Text(_)
            | Expr::Boolean(_)
            | Expr::Error { .. }
            | Expr::Reference { .. }
            | Expr::Structured { .. }
            | Expr::Name { .. } => {}
            Expr::Call { arguments, .. } => {
                out.extend(arguments.drain(..).filter_map(|a| a.value));
            }
            Expr::Array(array) => {
                for row in array.rows.drain(..) {
                    out.extend(row.elements.into_iter().map(|e| e.value));
                }
            }
            Expr::Group { inner: operand, .. }
            | Expr::Prefix { operand, .. }
            | Expr::Percent { operand, .. } => {
                out.push(std::mem::replace(&mut **operand, Expr::hollow()));
            }
            Expr::Chain { first, steps } => {
                out.push(std::mem::replace(&mut **first, Expr::hollow()));
                out.extend(steps.drain(..).map(|s| s.right));
            }
        }
    }
}

/// Dropping a tree does not recurse: the operands wait on a stack.
impl Drop for Expr {
    fn drop(&mut self) {
        let mut stack = Vec::new();
        self.take_operands(&mut stack);
        while let Some(mut expr) = stack.pop() {
            expr.take_operands(&mut stack);
        }
    }
}

/// What a token is, for the parser.
#[derive(Clone, Debug)]
enum What {
    Number,
    Text,
    Boolean,
    Error(Option<Qualifier>),
    Reference(Reference, Option<Qualifier>),
    Structured(Option<Qualifier>),
    Name(Option<Qualifier>),
    Function(Option<Qualifier>),
    /// An operator, bracket or separator, by its bytes.
    Punct(&'static str),
}

#[derive(Clone, Debug)]
struct Tok {
    what: What,
    token: Token,
}

/// Excel's error literals.
const ERRORS: &[&str] = &[
    "#NULL!",
    "#DIV/0!",
    "#VALUE!",
    "#REF!",
    "#NAME?",
    "#NUM!",
    "#N/A",
    "#GETTING_DATA",
    "#SPILL!",
    "#CALC!",
    "#FIELD!",
    "#BLOCKED!",
    "#UNKNOWN!",
    "#CONNECT!",
    "#BUSY!",
];

/// The punctuation the grammar knows, two-byte forms first.
const PUNCT: &[&str] = &[
    "<>", "<=", ">=", "+", "-", "*", "/", "^", "&", "=", "<", ">", "%", ":", ",", ";", "(", ")",
    "{", "}",
];

fn is_space(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\r' | b'\n')
}

fn ident_start(b: u8) -> bool {
    b.is_ascii_alphabetic() || b == b'_' || b == b'\\' || !b.is_ascii()
}

fn ident_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'\\' | b'?') || !b.is_ascii()
}

/// The tokens of the text and the whitespace after the last one.
fn tokens(text: &str, spans: Vec<refs::Span>) -> Result<(Vec<Tok>, String), Refusal> {
    let mut toks = Vec::new();
    let mut space = String::new();
    for span in spans {
        let range = span.range.clone();
        let what = match span.kind {
            Kind::Text if span.qualifier.is_none() => {
                split_text(text, range, &mut space, &mut toks)?;
                continue;
            }
            Kind::Text => What::Error(span.qualifier),
            Kind::Reference(reference) => What::Reference(reference, span.qualifier),
            Kind::Structured { .. } => What::Structured(span.qualifier),
            Kind::Name => What::Name(span.qualifier),
            Kind::Function => What::Function(span.qualifier),
            _ => {
                return Err(Refusal {
                    class: Class::UnknownCharacter,
                    at: range.start,
                });
            }
        };
        toks.push(Tok {
            what,
            token: Token {
                space: std::mem::take(&mut space),
                text: text[range.clone()].to_string(),
                at: range.start,
            },
        });
    }
    Ok((toks, space))
}

/// Splits a text span the lexer copied as written into tokens.
fn split_text(
    text: &str,
    range: std::ops::Range<usize>,
    space: &mut String,
    toks: &mut Vec<Tok>,
) -> Result<(), Refusal> {
    let b = text.as_bytes();
    let end = range.end;
    let mut i = range.start;
    while i < end {
        let c = b[i];
        let start = i;
        let what = if is_space(c) {
            while i < end && is_space(b[i]) {
                i += 1;
            }
            space.push_str(&text[start..i]);
            continue;
        } else if c == b'"' {
            i += 1;
            loop {
                if i >= end {
                    // The lexer closes every string; this is not reached.
                    return Err(Refusal {
                        class: Class::Unclosed,
                        at: start,
                    });
                }
                if b[i] == b'"' {
                    if i + 1 < end && b[i + 1] == b'"' {
                        i += 2;
                        continue;
                    }
                    i += 1;
                    break;
                }
                i += 1;
            }
            What::Text
        } else if c == b'#' {
            // Excel's error literals by name. The lexer ends an error value
            // where the value ends, and joins it with the text after it in
            // one text span, so `#N/A/2` is one span that is `#N/A`, `/`
            // and `2`.
            let rest = &b[i..end];
            let Some(e) = ERRORS.iter().find(|e| {
                rest.len() >= e.len() && rest[..e.len()].eq_ignore_ascii_case(e.as_bytes())
            }) else {
                return Err(Refusal {
                    class: Class::UnknownCharacter,
                    at: start,
                });
            };
            i += e.len();
            What::Error(None)
        } else if c.is_ascii_digit() || (c == b'.' && i + 1 < end && b[i + 1].is_ascii_digit()) {
            let digits = |mut j: usize| {
                while j < end && b[j].is_ascii_digit() {
                    j += 1;
                }
                j
            };
            i = digits(i);
            if i < end && b[i] == b'.' {
                i = digits(i + 1);
            }
            if i < end && (b[i] == b'e' || b[i] == b'E') {
                let sign = usize::from(i + 1 < end && (b[i + 1] == b'+' || b[i + 1] == b'-'));
                if i + 1 + sign < end && b[i + 1 + sign].is_ascii_digit() {
                    i = digits(i + 1 + sign);
                }
            }
            What::Number
        } else if ident_start(c) {
            i += 1;
            while i < end && ident_byte(b[i]) {
                i += 1;
            }
            let word = &text[start..i];
            if word.eq_ignore_ascii_case("TRUE") || word.eq_ignore_ascii_case("FALSE") {
                What::Boolean
            } else {
                return Err(Refusal {
                    class: Class::UnknownCharacter,
                    at: start,
                });
            }
        } else if let Some(p) = PUNCT.iter().find(|p| text[i..end].starts_with(**p)) {
            i += p.len();
            What::Punct(p)
        } else {
            return Err(Refusal {
                class: Class::UnknownCharacter,
                at: start,
            });
        };
        toks.push(Tok {
            what,
            token: Token {
                space: std::mem::take(space),
                text: text[start..i].to_string(),
                at: start,
            },
        });
    }
    Ok(())
}

/// The level of a binary operator written as `p`, from the loosest: the
/// comparisons 0, `&` 1, `+` and `-` 2, `*` and `/` 3, `^` 4.
fn binary_of(p: &str) -> Option<Binary> {
    Some(match p {
        "=" => Binary::Equal,
        "<>" => Binary::NotEqual,
        "<" => Binary::Less,
        "<=" => Binary::LessOrEqual,
        ">" => Binary::Greater,
        ">=" => Binary::GreaterOrEqual,
        "&" => Binary::Concatenate,
        "+" => Binary::Add,
        "-" => Binary::Subtract,
        "*" => Binary::Multiply,
        "/" => Binary::Divide,
        "^" => Binary::Power,
        _ => return None,
    })
}

/// The prefix level: tighter than `%` (level 5, applied as soon as it is
/// read, after the waiting prefixes and reference operators), looser than
/// the reference operators (union 7, intersection 8, range 9).
const PREFIX: u8 = 6;

/// An operator's level, from the loosest (precedence, in "Precedence").
fn level_of(kind: Binary) -> u8 {
    match kind {
        Binary::Equal
        | Binary::NotEqual
        | Binary::Less
        | Binary::LessOrEqual
        | Binary::Greater
        | Binary::GreaterOrEqual => 0,
        Binary::Concatenate => 1,
        Binary::Add | Binary::Subtract => 2,
        Binary::Multiply | Binary::Divide => 3,
        Binary::Power => 4,
        Binary::Union => 7,
        Binary::Intersection => 8,
        Binary::Range => 9,
    }
}

/// What the parser reads next.
enum Read {
    Operand,
    Operator,
    /// The end: the expression is the one value left.
    Done,
}

/// An operator read and not yet applied.
enum Pending {
    Binary(Binary, Token),
    Prefix(Prefix, Token),
}

impl Pending {
    fn level(&self) -> u8 {
        match self {
            Pending::Binary(kind, _) => level_of(*kind),
            Pending::Prefix(..) => PREFIX,
        }
    }
}

/// What an open bracket, or the whole text, is reading.
enum Context {
    Top,
    Group {
        open: Token,
    },
    Call {
        name: Token,
        qualifier: Option<Qualifier>,
        open: Token,
        arguments: Vec<Argument>,
    },
}

/// An open bracket, or the whole text, and where its operators start on
/// the parser's operator stack.
struct Frame {
    context: Context,
    ops: usize,
}

/// The parser. It does not recurse: an open bracket is a [`Frame`], and
/// operators and operands wait on two stacks until an operator of their
/// level or looser, a closing bracket or the end applies them (operator
/// precedence parsing), so the native stack it needs does not grow with
/// the text.
struct Parser {
    toks: Vec<Tok>,
    next: usize,
    end: usize,
    frames: Vec<Frame>,
    ops: Vec<Pending>,
    values: Vec<Expr>,
}

impl Parser {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.next)
    }

    fn peek_punct(&self) -> Option<&'static str> {
        match self.peek() {
            Some(Tok {
                what: What::Punct(p),
                ..
            }) => Some(p),
            _ => None,
        }
    }

    fn take(&mut self) -> Tok {
        let tok = self.toks[self.next].clone();
        self.next += 1;
        tok
    }

    /// Where the next token is, or the end.
    fn here(&self) -> usize {
        self.peek().map_or(self.end, |t| t.token.at)
    }

    fn refuse<T>(&self, class: Class) -> Result<T, Refusal> {
        Err(Refusal {
            class,
            at: self.here(),
        })
    }

    /// The innermost frame. The whole text's frame is never popped before
    /// the end, so there is always one.
    fn frame(&self) -> Result<&Frame, Refusal> {
        match self.frames.last() {
            Some(frame) => Ok(frame),
            None => self.refuse(Class::UnexpectedToken),
        }
    }

    fn pop_value(&mut self) -> Result<Expr, Refusal> {
        match self.values.pop() {
            Some(value) => Ok(value),
            None => self.refuse(Class::ExpectedOperand),
        }
    }

    /// Opens a bracket at `at`, refusing one past [`MAX_DEPTH`].
    fn open(&mut self, context: Context, at: usize) -> Result<(), Refusal> {
        if self.frames.len() > MAX_DEPTH {
            return Err(Refusal {
                class: Class::TooDeep,
                at,
            });
        }
        self.frames.push(Frame {
            context,
            ops: self.ops.len(),
        });
        Ok(())
    }

    /// Applies the innermost frame's waiting operators of level `min` or
    /// tighter, the last read first.
    fn reduce(&mut self, min: u8) -> Result<(), Refusal> {
        let base = self.frame()?.ops;
        while self.ops.len() > base && self.ops.last().is_some_and(|op| op.level() >= min) {
            let Some(op) = self.ops.pop() else { break };
            match op {
                Pending::Binary(kind, token) => {
                    let right = self.pop_value()?;
                    let mut left = self.pop_value()?;
                    let step = Step {
                        op: token,
                        kind,
                        right,
                    };
                    let same = matches!(&left, Expr::Chain { steps, .. }
                        if steps.first().is_some_and(|s| level_of(s.kind) == level_of(kind)));
                    if same {
                        if let Expr::Chain { steps, .. } = &mut left {
                            steps.push(step);
                        }
                        self.values.push(left);
                    } else {
                        self.values.push(Expr::Chain {
                            first: Box::new(left),
                            steps: vec![step],
                        });
                    }
                }
                Pending::Prefix(kind, token) => {
                    let mut operand = self.pop_value()?;
                    if let Expr::Prefix { ops, .. } = &mut operand {
                        ops.insert(0, (token, kind));
                        self.values.push(operand);
                    } else {
                        self.values.push(Expr::Prefix {
                            ops: vec![(token, kind)],
                            operand: Box::new(operand),
                        });
                    }
                }
            }
        }
        Ok(())
    }

    /// Reads a binary operator of `kind` whose token is `token`.
    fn binary(&mut self, kind: Binary, token: Token) -> Result<(), Refusal> {
        self.reduce(level_of(kind))?;
        self.ops.push(Pending::Binary(kind, token));
        Ok(())
    }

    /// Whether the next token starts an operand after whitespace: an
    /// intersection.
    fn intersection_next(&self) -> bool {
        match self.peek() {
            Some(tok) if !tok.token.space.is_empty() => match &tok.what {
                What::Punct(p) => matches!(*p, "(" | "{"),
                _ => true,
            },
            _ => false,
        }
    }

    /// The whole text.
    fn run(&mut self) -> Result<Expr, Refusal> {
        self.frames.push(Frame {
            context: Context::Top,
            ops: 0,
        });
        let mut read = Read::Operand;
        loop {
            read = match read {
                Read::Operand => self.operand()?,
                Read::Operator => self.operator()?,
                Read::Done => return self.pop_value(),
            };
        }
    }

    /// Where an operand is expected: a prefix operator, an opening bracket,
    /// a call's empty argument or `)`, or an operand.
    fn operand(&mut self) -> Result<Read, Refusal> {
        let frame = self.frame()?;
        if matches!(frame.context, Context::Call { .. }) && self.ops.len() == frame.ops {
            match self.peek_punct() {
                Some(",") => {
                    let comma = self.take().token;
                    self.argument(Argument {
                        value: None,
                        comma: Some(comma),
                    })?;
                    return Ok(Read::Operand);
                }
                Some(")") => {
                    // `F()` has no argument; `F(1,)` ends with an empty one.
                    self.close_call(None)?;
                    return Ok(Read::Operator);
                }
                _ if self.peek().is_none() => return self.unclosed(),
                _ => {}
            }
        }
        let Some(tok) = self.peek() else {
            return self.refuse(Class::ExpectedOperand);
        };
        let what = tok.what.clone();
        let value = match what {
            What::Punct(p @ ("-" | "+")) => {
                let kind = if p == "-" {
                    Prefix::Minus
                } else {
                    Prefix::Plus
                };
                let token = self.take().token;
                self.ops.push(Pending::Prefix(kind, token));
                return Ok(Read::Operand);
            }
            What::Punct("(") => {
                let open = self.take().token;
                let at = open.at;
                self.open(Context::Group { open }, at)?;
                return Ok(Read::Operand);
            }
            What::Punct("{") => self.array()?,
            What::Punct(_) => return self.refuse(Class::ExpectedOperand),
            What::Function(qualifier) => {
                let name = self.take().token;
                if self.peek_punct() != Some("(") {
                    // The lexer names a function only before a `(`.
                    return self.refuse(Class::UnexpectedToken);
                }
                let open = self.take().token;
                let at = open.at;
                self.open(
                    Context::Call {
                        name,
                        qualifier,
                        open,
                        arguments: Vec::new(),
                    },
                    at,
                )?;
                return Ok(Read::Operand);
            }
            What::Number => Expr::Number(self.take().token),
            What::Text => Expr::Text(self.take().token),
            What::Boolean => Expr::Boolean(self.take().token),
            What::Error(qualifier) => Expr::Error {
                token: self.take().token,
                qualifier,
            },
            What::Reference(reference, qualifier) => Expr::Reference {
                token: self.take().token,
                reference,
                qualifier,
            },
            What::Structured(qualifier) => Expr::Structured {
                token: self.take().token,
                qualifier,
            },
            What::Name(qualifier) => Expr::Name {
                token: self.take().token,
                qualifier,
            },
        };
        self.values.push(value);
        Ok(Read::Operator)
    }

    /// Where an operator is expected: a binary operator, `%`, an
    /// intersection, a call's `,`, a closing `)`, or the end.
    fn operator(&mut self) -> Result<Read, Refusal> {
        let union = matches!(self.frame()?.context, Context::Top | Context::Group { .. });
        if self.peek().is_none() {
            return self.end_of_text();
        }
        match self.peek_punct() {
            Some("%") => {
                self.reduce(PREFIX)?;
                let token = self.take().token;
                let mut operand = self.pop_value()?;
                if let Expr::Percent { ops, .. } = &mut operand {
                    ops.push(token);
                    self.values.push(operand);
                } else {
                    self.values.push(Expr::Percent {
                        operand: Box::new(operand),
                        ops: vec![token],
                    });
                }
                Ok(Read::Operator)
            }
            Some(":") => {
                let token = self.take().token;
                self.binary(Binary::Range, token)?;
                Ok(Read::Operand)
            }
            Some(",") if union => {
                let token = self.take().token;
                self.binary(Binary::Union, token)?;
                Ok(Read::Operand)
            }
            Some(",") => {
                self.reduce(0)?;
                let value = self.pop_value()?;
                let comma = self.take().token;
                self.argument(Argument {
                    value: Some(value),
                    comma: Some(comma),
                })?;
                Ok(Read::Operand)
            }
            Some(")") => {
                self.reduce(0)?;
                let value = self.pop_value()?;
                if matches!(self.frame()?.context, Context::Call { .. }) {
                    self.close_call(Some(value))?;
                } else if matches!(self.frame()?.context, Context::Group { .. }) {
                    let close = self.take().token;
                    if let Some(Frame {
                        context: Context::Group { open },
                        ..
                    }) = self.frames.pop()
                    {
                        self.values.push(Expr::Group {
                            open,
                            inner: Box::new(value),
                            close,
                        });
                    }
                } else {
                    return self.refuse(Class::UnexpectedToken);
                }
                Ok(Read::Operator)
            }
            Some(p) if binary_of(p).is_some() => {
                let token = self.take().token;
                if let Some(kind) = binary_of(p) {
                    self.binary(kind, token)?;
                }
                Ok(Read::Operand)
            }
            _ if self.intersection_next() => {
                let tok = &mut self.toks[self.next].token;
                let text = std::mem::take(&mut tok.space);
                let token = Token {
                    space: String::new(),
                    at: tok.at - text.len(),
                    text,
                };
                self.binary(Binary::Intersection, token)?;
                Ok(Read::Operand)
            }
            _ => self.refuse(Class::UnexpectedToken),
        }
    }

    /// Adds an argument to the innermost call.
    fn argument(&mut self, argument: Argument) -> Result<(), Refusal> {
        match self.frames.last_mut() {
            Some(Frame {
                context: Context::Call { arguments, .. },
                ..
            }) => {
                arguments.push(argument);
                Ok(())
            }
            _ => self.refuse(Class::UnexpectedToken),
        }
    }

    /// Closes the innermost call at the next token, a `)`, with its last
    /// argument: `value`, or none (`F()`), or an empty one after a `,`.
    fn close_call(&mut self, value: Option<Expr>) -> Result<(), Refusal> {
        let close = self.take().token;
        let Some(Frame {
            context:
                Context::Call {
                    name,
                    qualifier,
                    open,
                    mut arguments,
                },
            ..
        }) = self.frames.pop()
        else {
            return self.refuse(Class::UnexpectedToken);
        };
        if value.is_some() || !arguments.is_empty() {
            arguments.push(Argument { value, comma: None });
        }
        self.values.push(Expr::Call {
            name,
            qualifier,
            open,
            arguments,
            close,
        });
        Ok(())
    }

    /// The innermost bracket is not closed.
    fn unclosed<T>(&self) -> Result<T, Refusal> {
        let at = match &self.frame()?.context {
            Context::Group { open } | Context::Call { open, .. } => open.at,
            Context::Top => self.end,
        };
        Err(Refusal {
            class: Class::Unclosed,
            at,
        })
    }

    /// The end of the text where an operator is expected.
    fn end_of_text(&mut self) -> Result<Read, Refusal> {
        if !matches!(self.frame()?.context, Context::Top) {
            return self.unclosed();
        }
        self.reduce(0)?;
        if self.values.len() != 1 || !self.ops.is_empty() {
            return self.refuse(Class::UnexpectedToken);
        }
        Ok(Read::Done)
    }

    fn array(&mut self) -> Result<Expr, Refusal> {
        let open = self.take().token;
        let mut rows: Vec<Row> = Vec::new();
        let mut elements = Vec::new();
        loop {
            let value = self.element()?;
            match self.peek_punct() {
                Some(",") => {
                    let comma = Some(self.take().token);
                    elements.push(Element { value, comma });
                }
                Some(";") => {
                    elements.push(Element { value, comma: None });
                    let semicolon = Some(self.take().token);
                    rows.push(Row {
                        elements: std::mem::take(&mut elements),
                        semicolon,
                    });
                }
                Some("}") => {
                    elements.push(Element { value, comma: None });
                    rows.push(Row {
                        elements: std::mem::take(&mut elements),
                        semicolon: None,
                    });
                    let close = self.take().token;
                    let width = rows[0].elements.len();
                    if let Some(row) = rows.iter().find(|r| r.elements.len() != width) {
                        let at = row.elements.first().map_or(open.at, |e| first_at(&e.value));
                        return Err(Refusal {
                            class: Class::ArrayShape,
                            at,
                        });
                    }
                    return Ok(Expr::Array(Array { open, rows, close }));
                }
                _ if self.peek().is_none() => {
                    return Err(Refusal {
                        class: Class::Unclosed,
                        at: open.at,
                    });
                }
                _ => return self.refuse(Class::ArrayElement),
            }
        }
    }

    /// One element of an array constant.
    fn element(&mut self) -> Result<Expr, Refusal> {
        let sign = match self.peek_punct() {
            Some("-") => Some(Prefix::Minus),
            Some("+") => Some(Prefix::Plus),
            _ => None,
        };
        let op = sign.map(|kind| (self.take().token, kind));
        let Some(tok) = self.peek() else {
            return self.refuse(Class::ArrayElement);
        };
        let value = match (&tok.what, &op) {
            (What::Number, _) => Expr::Number(self.take().token),
            (What::Text, None) => Expr::Text(self.take().token),
            (What::Boolean, None) => Expr::Boolean(self.take().token),
            (What::Error(None), None) => Expr::Error {
                token: self.take().token,
                qualifier: None,
            },
            _ => return self.refuse(Class::ArrayElement),
        };
        Ok(match op {
            Some(op) => Expr::Prefix {
                ops: vec![op],
                operand: Box::new(value),
            },
            None => value,
        })
    }
}

/// The byte offset of an expression's first token.
fn first_at(expr: &Expr) -> usize {
    match expr {
        Expr::Number(t) | Expr::Text(t) | Expr::Boolean(t) => t.at,
        Expr::Error { token, .. }
        | Expr::Reference { token, .. }
        | Expr::Structured { token, .. }
        | Expr::Name { token, .. } => token.at,
        Expr::Call { name, .. } => name.at,
        Expr::Group { open, .. } => open.at,
        Expr::Array(a) => a.open.at,
        Expr::Prefix { ops, operand } => ops.first().map_or_else(|| first_at(operand), |o| o.0.at),
        Expr::Percent { operand, .. } => first_at(operand),
        Expr::Chain { first, .. } => first_at(first),
    }
}

#[cfg(test)]
mod tests;
