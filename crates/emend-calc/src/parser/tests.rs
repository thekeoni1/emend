//! The parser's tests. Every input is written here or generated here; none
//! comes from a workbook.

use super::*;

/// The tree with every operation in parentheses: a chain as
/// `(a op b op c)` read left to right, a prefix as `(-x)`, a percent as
/// `(x%)`, a group as `[x]`, a call as `F<a|b>`, an array as `{a,b;c}`, and
/// an intersection as `_`. Leaves print their token's text.
fn shape(expr: &Expr) -> String {
    match expr {
        Expr::Number(t) | Expr::Text(t) | Expr::Boolean(t) => t.text.clone(),
        Expr::Error { token, .. }
        | Expr::Reference { token, .. }
        | Expr::Structured { token, .. }
        | Expr::Name { token, .. } => token.text.clone(),
        Expr::Call {
            name, arguments, ..
        } => {
            let args: Vec<String> = arguments
                .iter()
                .map(|a| a.value.as_ref().map_or(String::new(), shape))
                .collect();
            format!("{}<{}>", name.text, args.join("|"))
        }
        Expr::Group { inner, .. } => format!("[{}]", shape(inner)),
        Expr::Array(a) => {
            let rows: Vec<String> = a
                .rows
                .iter()
                .map(|r| {
                    r.elements
                        .iter()
                        .map(|e| shape(&e.value))
                        .collect::<Vec<_>>()
                        .join(",")
                })
                .collect();
            format!("{{{}}}", rows.join(";"))
        }
        Expr::Prefix { ops, operand } => {
            let mut s = shape(operand);
            for (op, _) in ops.iter().rev() {
                s = format!("({}{s})", op.text);
            }
            s
        }
        Expr::Percent { operand, ops } => {
            let mut s = shape(operand);
            for _ in ops {
                s = format!("({s}%)");
            }
            s
        }
        Expr::Chain { first, steps } => {
            let mut s = shape(first);
            for step in steps {
                let op = if step.kind == Binary::Intersection {
                    "_"
                } else {
                    step.op.text.as_str()
                };
                s = format!("({s}{op}{})", shape(&step.right));
            }
            s
        }
    }
}

fn shape_of(text: &str) -> String {
    let formula = parse(text).unwrap_or_else(|r| panic!("{text:?} refused: {r:?}"));
    assert_eq!(print_back(&formula), text, "print-back of {text:?}");
    shape(&formula.expr)
}

fn refused(text: &str) -> Refusal {
    match parse(text) {
        Ok(f) => panic!("{text:?} parsed as {}", shape(&f.expr)),
        Err(r) => r,
    }
}

/// The binary operators by precedence, loosest first.
const OPS: &[(&str, u8)] = &[
    ("=", 0),
    ("<>", 0),
    ("<", 0),
    ("<=", 0),
    (">", 0),
    (">=", 0),
    ("&", 1),
    ("+", 2),
    ("-", 2),
    ("*", 3),
    ("/", 3),
    ("^", 4),
];

#[test]
fn every_pair_of_binary_operators_groups_by_precedence_then_left_to_right() {
    let mut cases = 0;
    for (a, pa) in OPS {
        for (b, pb) in OPS {
            let text = format!("1{a}2{b}3");
            let want = if pb > pa {
                format!("(1{a}(2{b}3))")
            } else {
                format!("((1{a}2){b}3)")
            };
            assert_eq!(shape_of(&text), want, "{text}");
            cases += 1;
        }
    }
    assert_eq!(cases, OPS.len() * OPS.len());
}

#[test]
fn power_is_read_left_to_right() {
    assert_eq!(shape_of("2^3^2"), "((2^3)^2)");
}

#[test]
fn a_prefix_binds_tighter_than_power_and_percent_and_looser_than_references() {
    assert_eq!(shape_of("-2^2"), "((-2)^2)");
    assert_eq!(shape_of("2^-2"), "(2^(-2))");
    assert_eq!(shape_of("-5%"), "((-5)%)");
    assert_eq!(shape_of("5%^2"), "((5%)^2)");
    assert_eq!(shape_of("2*5%%"), "(2*((5%)%))");
    assert_eq!(shape_of("--A1"), "(-(-A1))");
    assert_eq!(shape_of("+-1"), "(+(-1))");
    assert_eq!(shape_of("-Rate:Cost"), "(-(Rate:Cost))");
    assert_eq!(shape_of("1--1"), "(1-(-1))");
}

#[test]
fn range_intersection_and_union_in_their_order() {
    assert_eq!(shape_of("Rate:Cost"), "(Rate:Cost)");
    assert_eq!(shape_of("A1:INDEX(B:B,2)"), "(A1:INDEX<B:B|2>)");
    assert_eq!(shape_of("Rate Cost"), "(Rate_Cost)");
    assert_eq!(shape_of("Rate Cost:Tax"), "(Rate_(Cost:Tax))");
    assert_eq!(shape_of("(Rate,Cost Tax)"), "[(Rate,(Cost_Tax))]");
    assert_eq!(shape_of("SUM((A1,B2),C3)"), "SUM<[(A1,B2)]|C3>");
    assert_eq!(shape_of("Rate,Cost"), "(Rate,Cost)");
    assert_eq!(shape_of("A1:B2 B1:C3+1"), "((A1:B2_B1:C3)+1)");
}

#[test]
fn whitespace_beside_an_operator_or_bracket_is_not_an_intersection() {
    assert_eq!(shape_of(" A1 + B1 "), "(A1+B1)");
    assert_eq!(shape_of("SUM( A1 , B1 )"), "SUM<A1|B1>");
    assert_eq!(shape_of("( 1 )"), "[1]");
    assert_eq!(shape_of("A1\r\n*\t2"), "(A1*2)");
}

#[test]
fn empty_arguments_are_kept() {
    assert_eq!(shape_of("IF(A1,,2)"), "IF<A1||2>");
    assert_eq!(shape_of("F()"), "F<>");
    assert_eq!(shape_of("F( )"), "F<>");
    assert_eq!(shape_of("F(,)"), "F<|>");
    assert_eq!(shape_of("F(1,)"), "F<1|>");
    assert_eq!(shape_of("F( ,1)"), "F<|1>");
    let f = parse("F()").unwrap();
    let Expr::Call { arguments, .. } = &f.expr else {
        panic!()
    };
    assert!(arguments.is_empty());
}

#[test]
fn array_constants() {
    assert_eq!(shape_of("{1,2;3,4}"), "{1,2;3,4}");
    assert_eq!(shape_of("{-1,\"a\";TRUE,#N/A}"), "{(-1),\"a\";TRUE,#N/A}");
    assert_eq!(shape_of("SUM({ 1 , +2 })"), "SUM<{1,(+2)}>");
    assert_eq!(shape_of("{1}"), "{1}");
}

#[test]
fn each_literal_kind() {
    for text in ["0", "1.5", ".5", "1.", "1E+3", "2.5e-10", "7E2"] {
        assert!(
            matches!(parse(text).unwrap().expr, Expr::Number(_)),
            "{text}"
        );
        assert_eq!(print_back(&parse(text).unwrap()), text);
    }
    for text in ["\"\"", "\"a\"\"b\"", "\"x y\""] {
        assert!(matches!(parse(text).unwrap().expr, Expr::Text(_)), "{text}");
    }
    for text in ["TRUE", "false", "True"] {
        assert!(
            matches!(parse(text).unwrap().expr, Expr::Boolean(_)),
            "{text}"
        );
    }
    for text in [
        "#N/A", "#DIV/0!", "#VALUE!", "#REF!", "#NAME?", "#NUM!", "#NULL!", "#SPILL!",
    ] {
        assert!(
            matches!(
                parse(text).unwrap().expr,
                Expr::Error {
                    qualifier: None,
                    ..
                }
            ),
            "{text}"
        );
    }
    assert_eq!(shape_of("#N/A/2"), "(#N/A/2)");
    assert_eq!(shape_of("#n/a&#DIV/0!"), "(#n/a&#DIV/0!)");
    assert!(matches!(
        parse("Data!#REF!").unwrap().expr,
        Expr::Error {
            qualifier: Some(_),
            ..
        }
    ));
}

#[test]
fn each_reference_form_the_lexer_gives() {
    use emend::refs::Form;
    let form = |text: &str| match parse(text).unwrap().expr {
        Expr::Reference { ref reference, .. } => reference.form,
        ref other => panic!("{text}: {}", shape(other)),
    };
    assert_eq!(form("B2"), Form::Cell);
    assert_eq!(form("$B$2"), Form::Cell);
    assert_eq!(form("B2:D4"), Form::Area);
    assert_eq!(form("B:D"), Form::Columns);
    assert_eq!(form("2:4"), Form::Rows);
    let qualified = |text: &str| match parse(text).unwrap().expr {
        Expr::Reference { ref qualifier, .. } => qualifier.is_some(),
        _ => false,
    };
    for text in [
        "Data!B2",
        "'My Data'!B2:C3",
        "First:Last!A1",
        "[1]Ext!A1",
        "#REF!A1",
    ] {
        assert!(qualified(text), "{text}");
        assert_eq!(print_back(&parse(text).unwrap()), text);
    }
    assert!(matches!(
        parse("Sales[Total]").unwrap().expr,
        Expr::Structured { .. }
    ));
    assert!(matches!(
        parse("Sales[[#This Row],[Total]]").unwrap().expr,
        Expr::Structured { .. }
    ));
    assert!(matches!(
        parse("[@Total]").unwrap().expr,
        Expr::Structured { .. }
    ));
    assert!(matches!(
        parse("Rate").unwrap().expr,
        Expr::Name {
            qualifier: None,
            ..
        }
    ));
    assert!(matches!(
        parse("Data!Rate").unwrap().expr,
        Expr::Name {
            qualifier: Some(_),
            ..
        }
    ));
    assert!(matches!(
        parse("[1]!Rate").unwrap().expr,
        Expr::Name {
            qualifier: Some(_),
            ..
        }
    ));
    assert!(matches!(
        parse("_xlfn.STDEV.S(A1:A3)").unwrap().expr,
        Expr::Call { .. }
    ));
}

#[test]
fn each_refusal_class() {
    let class = |text: &str| refused(text).class;
    assert_eq!(class("\"open"), Class::Unreadable);
    assert_eq!(class(""), Class::Empty);
    assert_eq!(class("   "), Class::Empty);
    assert_eq!(class("A1@B1"), Class::UnknownCharacter);
    assert_eq!(class("$"), Class::UnknownCharacter);
    assert_eq!(class("#WHAT"), Class::UnknownCharacter);
    // The lexer ends an error value where the value ends, so `ROUND` after
    // `#N/A/` is a function's name (specs/0062 ruling A).
    assert_eq!(shape_of("#N/A/ROUND(1,0)"), "(#N/A/ROUND<1|0>)");
    assert_eq!(class("1+"), Class::ExpectedOperand);
    assert_eq!(class("*1"), Class::ExpectedOperand);
    assert_eq!(class("()"), Class::ExpectedOperand);
    assert_eq!(class("1)"), Class::UnexpectedToken);
    assert_eq!(class("1 2 )"), Class::UnexpectedToken);
    assert_eq!(class("F(1 ;2)"), Class::UnexpectedToken);
    assert_eq!(class("(1"), Class::Unclosed);
    assert_eq!(class("F(1,"), Class::Unclosed);
    assert_eq!(class("{1,2"), Class::Unclosed);
    assert_eq!(class("{A1}"), Class::ArrayElement);
    assert_eq!(class("{1,,2}"), Class::ArrayElement);
    assert_eq!(class("{}"), Class::ArrayElement);
    assert_eq!(class("{-\"a\"}"), Class::ArrayElement);
    assert_eq!(class("{1,2;3}"), Class::ArrayShape);
    let deep = format!(
        "{}1{}",
        "(".repeat(MAX_DEPTH + 1),
        ")".repeat(MAX_DEPTH + 1)
    );
    assert_eq!(class(&deep), Class::TooDeep);
}

#[test]
fn a_refusal_names_its_position() {
    assert_eq!(refused("1+").at, 2);
    assert_eq!(refused("1)").at, 1);
    assert_eq!(refused("  (1").at, 2);
    assert_eq!(refused("A1@B1").at, 2);
    assert_eq!(refused("{1,2;3}").at, 5);
    assert_eq!(
        refused("1+").to_string(),
        "a formula was refused (expected_operand) at byte 2"
    );
}

#[test]
fn the_depth_limit_holds_at_the_limit_and_refuses_one_past_it() {
    let groups = |n: usize| format!("{}1{}", "(".repeat(n), ")".repeat(n));
    let calls = |n: usize| format!("{}1{}", "F(".repeat(n), ")".repeat(n));
    let mixed = |n: usize| {
        let mut s = String::new();
        for i in 0..n {
            s.push_str(if i % 2 == 0 { "SUM(1," } else { "(" });
        }
        s.push('2');
        s.push_str(&")".repeat(n));
        s
    };
    for make in [groups, calls, mixed] {
        let at = make(MAX_DEPTH);
        assert_eq!(print_back(&parse(&at).unwrap()), at);
        let past = make(MAX_DEPTH + 1);
        let r = refused(&past);
        assert_eq!(r.class, Class::TooDeep);
    }
    // One past the limit is refused at the bracket that goes past it.
    let past = groups(MAX_DEPTH + 1);
    assert_eq!(refused(&past).at, MAX_DEPTH);
}

#[test]
fn a_long_chain_does_not_deepen_the_tree() {
    let text = vec!["A1"; 4000].join("*");
    let f = parse(&text).unwrap();
    let Expr::Chain { steps, .. } = &f.expr else {
        panic!()
    };
    assert_eq!(steps.len(), 3999);
    assert_eq!(print_back(&f), text);
}

#[test]
fn the_class_keys_are_distinct_and_fixed() {
    let keys: Vec<&str> = Class::ALL.iter().map(|c| c.key()).collect();
    let mut sorted = keys.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), keys.len());
    assert!(
        keys.iter()
            .all(|k| k.bytes().all(|b| b.is_ascii_lowercase() || b == b'_'))
    );
}

/// A small deterministic generator (a linear congruential sequence).
struct Gen(u64);

impl Gen {
    fn next(&mut self, n: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) % n
    }

    fn pick<'a>(&mut self, items: &[&'a str]) -> &'a str {
        items[self.next(items.len() as u64) as usize]
    }

    fn space(&mut self) -> &'static str {
        self.pick(&["", "", "", " ", "  ", "\n", " \t"])
    }

    fn leaf(&mut self) -> String {
        self.pick(&[
            "1",
            "2.5",
            "1E+3",
            ".5",
            "\"x\"",
            "\"a\"\"b\"",
            "\"\"",
            "TRUE",
            "false",
            "#NUM!",
            "#DIV/0!",
            "B2",
            "$b$2",
            "B2:D4",
            "b:d",
            "2:4",
            "Data!A1",
            "'My Data'!$A$1:B2",
            "[1]Ext!A1",
            "#REF!A1",
            "Rate",
            "rate",
            "Data!Rate",
            "Sales[Total]",
            "Sales[[#This Row],[Total]]",
            "{1,-2;\"a\",TRUE}",
        ])
        .to_string()
    }

    fn expr(&mut self, depth: u32) -> String {
        if depth == 0 {
            return self.leaf();
        }
        match self.next(9) {
            0 | 1 => self.leaf(),
            2 | 3 => {
                let op = self.pick(&[
                    "+", "-", "*", "/", "^", "&", "=", "<>", "<", "<=", ">", ">=",
                ]);
                format!(
                    "{}{}{op}{}{}",
                    self.expr(depth - 1),
                    self.space(),
                    self.space(),
                    self.expr(depth - 1)
                )
            }
            4 => format!("{}{}", self.pick(&["-", "+", "--"]), self.expr(depth - 1)),
            5 => format!("{}%", self.expr(depth - 1)),
            6 => format!("({}{}{})", self.space(), self.expr(depth - 1), self.space()),
            7 => {
                let name = self.pick(&["SUM", "if", "Round", "_xlfn.STDEV.S", "NOW"]);
                let n = self.next(4);
                let args: Vec<String> = (0..n)
                    .map(|_| {
                        if self.next(5) == 0 {
                            self.space().to_string()
                        } else {
                            format!("{}{}", self.space(), self.expr(depth - 1))
                        }
                    })
                    .collect();
                format!("{name}({})", args.join(","))
            }
            _ => {
                let names = ["Rate", "Cost", "Tax"];
                let a = names[self.next(3) as usize];
                let b = names[self.next(3) as usize];
                match self.next(3) {
                    0 => format!("{a}:{b}"),
                    1 => format!("{a} {b}"),
                    _ => format!("({a},{b})"),
                }
            }
        }
    }
}

#[test]
fn the_print_back_is_the_text_byte_for_byte_over_a_generated_set() {
    let mut g = Gen(0x5eed);
    let mut parsed = 0;
    for _ in 0..5000 {
        let text = format!("{}{}{}", g.space(), g.expr(4), g.space());
        let formula = parse(&text).unwrap_or_else(|r| panic!("{text:?} refused: {r:?}"));
        assert_eq!(print_back(&formula), text);
        parsed += 1;
    }
    assert_eq!(parsed, 5000);
}

#[test]
fn case_and_whitespace_are_kept_by_their_tokens() {
    let text = " sum( $a$1 ,  Data!b2 )&\"Mixed Case\"\n";
    let f = parse(text).unwrap();
    assert_eq!(f.trailing, "\n");
    let Expr::Chain { first, .. } = &f.expr else {
        panic!()
    };
    let Expr::Call {
        name, arguments, ..
    } = first.as_ref()
    else {
        panic!()
    };
    assert_eq!(name.space, " ");
    assert_eq!(name.text, "sum");
    let Some(Expr::Reference { token, .. }) = &arguments[0].value else {
        panic!()
    };
    assert_eq!(
        (token.space.as_str(), token.text.as_str(), token.at),
        (" ", "$a$1", 6)
    );
    assert_eq!(print_back(&f), text);
}

/// The deepest text of each kind of bracket and operator: every level of
/// precedence, a prefix, both reference operators and a call, at each of
/// `n` nesting levels.
fn worst(n: usize) -> String {
    let mut s = String::new();
    for i in 0..n {
        s.push_str(if i % 2 == 0 {
            "1=2&3+4*5^-Rate Cost:SUM("
        } else {
            "1=2&3+4*5^-("
        });
    }
    s.push('1');
    s.push_str(&")".repeat(n));
    s
}

#[test]
fn the_parser_print_and_drop_need_a_small_stack_at_the_limit() {
    // 64 KiB: twice what the debug build was measured to need on the host
    // at the limit; the parser, print and drop do not recurse.
    let run = || {
        let at = worst(MAX_DEPTH);
        let formula = parse(&at).unwrap();
        assert_eq!(print_back(&formula), at);
        drop(formula);
        assert_eq!(refused(&worst(MAX_DEPTH + 1)).class, Class::TooDeep);
        assert_eq!(refused(&"(".repeat(100_000)).class, Class::TooDeep);
        let chain = vec!["-A1%"; 2000].join("^");
        assert_eq!(print_back(&parse(&chain).unwrap()), chain);
    };
    std::thread::Builder::new()
        .stack_size(64 * 1024)
        .spawn(run)
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn a_newer_function_reads_as_one_call_of_its_stored_name() {
    // specs/0074, "The stored names (P1)": those not computed yet as a
    // file stores them, the prefix and the dots part of the one name.
    for name in crate::eval::functions::NEWER {
        let stored = name.replace("_XLFN.", "_xlfn.");
        let text = format!("{stored}(A1:A3,\"x\",2)");
        let formula = parse(&text).unwrap();
        match &formula.expr {
            Expr::Call {
                name: read,
                qualifier: None,
                arguments,
                ..
            } => {
                assert_eq!(read.text, stored);
                assert_eq!(arguments.len(), 3, "{text}");
            }
            other => panic!("{text}: {other:?}"),
        }
        assert_eq!(print_back(&formula), text);
    }
}
