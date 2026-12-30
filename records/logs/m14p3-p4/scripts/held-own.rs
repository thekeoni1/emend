
/// Trial only, outside the tree: the held Excel answers.
#[test]
fn held_answers() {
    let text = std::fs::read_to_string(std::env::var("HELD").unwrap()).unwrap();
    for line in text.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        let mut grid = Grid { own: Some((5, 3)), ..Grid::default() };
        if f[3] != "-" {
            for c in f[3].split('|') {
                let p: Vec<&str> = c.splitn(3, ':').collect();
                let v = match p[2] {
                    "TRUE" => Value::Boolean(true),
                    "#N/A" => Value::Error(ErrorValue::NA),
                    "#DIV/0!" => Value::Error(ErrorValue::Div0),
                    t if t.starts_with('"') => Value::Text(t.trim_matches('"').into()),
                    t => Value::Number(t.parse().unwrap()),
                };
                grid = grid.with("", p[0].parse().unwrap(), p[1].parse().unwrap(), v);
            }
        }
        let got = match eval_in(&mut grid, f[2]) {
            Ok(Value::Number(x)) => format!("n\t{x:?}"),
            Ok(v) => format!("v\t{}", show(&v)),
            Err(r) => format!("r\t{}", r.class.key()),
        };
        println!("HELD\t{}\t{got}", f[0]);
    }
}
