"""make-rows.py <src dir> <rows.tsv>: each rule of P3 changed: name, file, the text once, its change, the test that must fail."""
import sys
R=[]
def r(name,file,old,new,test): R.append((name,file,old,new,test))
T=lambda m:lambda t:f"{m}::tests::{t}"
FM,IN,DB,TX,LK,GR,RC,AG=map(T,("eval::finance_more","eval::information","eval::database","eval::text","eval::lookup","graph","recalc","eval::aggregate"))
E,F,I,D,X,G,B="eval.rs","eval/finance_more.rs","eval/information.rs","eval/database.rs","eval/text.rs","graph.rs","recalc/book.rs"
low=FM("mirr_below_a_rate_of_minus_1_keeps_the_size_and_the_sign"); older=FM("mirr_at_rates_of_minus_1_and_below_and_far_above"); long=FM("mirr_over_a_long_flow_stays_in_the_doubles"); late=FM("mirr_of_a_flow_whose_values_of_one_sign_are_late")
# MIRR
for n,a,b,t in [
 ("the size below -1","Growth::new(if rate < -1.0 { -2.0 - rate } else { rate })","Growth::new(if rate < -1.0 { rate - 2.0 } else { rate })",older),
 ("the sign of the reinvestment's steps"," ^ turned(reinvest, steps - from)","",low),
 ("the sign of the finance steps"," ^ turned(finance, to);",";",low),
 ("a turn at a rate below -1 alone","rate < -1.0 && steps % 2.0 != 0.0","steps % 2.0 != 0.0",older),
 ("a turn at an odd count alone","rate < -1.0 && steps % 2.0 != 0.0","rate < -1.0",low),
 ("the sign of the income","(income < 0.0) ^ (cost > 0.0)","(cost > 0.0)",older),
 ("the sign of the cost","(income < 0.0) ^ (cost > 0.0)","(income < 0.0)",low),
 ("a whole below 0","if below && steps > 1.0 {","if false {",low),
 ("two values below 0 worked","if below && steps > 1.0 {","if below {",low),
 ("the number itself of two values","return Ok(plain(-growth.at(1.0) - 1.0));","return Ok(plain(growth.at(1.0) - 1.0));",low),
 ("the income grown from its place","        .over(steps - from)\n","        .over(steps)\n",late),
 ("the cost brought from its place","size(finance).over(to)","size(finance).over(0.0)",late),
 ("sums below -1","    if rate < -1.0 {\n        let (growth","    if false {\n        let (growth",older),
 ("a sum's place by its size","(size(rate), rate > -2.0)","(size(rate), true)",low),
 ("a sum's place by its size, the other","(size(rate), rate > -2.0)","(size(rate), false)",low),
 ("the sign of a term","sum += if steps % 2 == 0 { term } else { -term };","sum += term;",older),
 ("the size of a term","sizes += term.abs();","sizes += term;",low),
 ("a sum that cancels","holds.then_some((sum,","true.then_some((sum,",low),
 ("a sum at 2^-20 of its sizes","sum.abs() * CANCELLED >= sizes","sum.abs() * CANCELLED > sizes",low),
 ("20 bits","(1u64 << 20)","(1u64 << 19)",low),
 ("sums from -1 to 0 to the last place","    if rate < 0.0 {\n        let growth","    if false {\n        let growth",long),
 ("the first value at its place","Some((values[first] + rest.sum::<f64>(), first as f64))","Some((rest.sum::<f64>(), first as f64))",FM("the_examples_of_the_pages_and_the_standard")),
 ("values of one sign at a time","let ours = |v: &f64| if ours(v) { *v } else { 0.0 };","let ours = |v: &f64| *v;",older),
]: r("MIRR's "+n,F,a,b,t)
# INDIRECT and holds_sheet
ind=LK("indirect_to_a_sheet_not_held_or_another_workbook_is_ref"); rin=RC("indirect_reads_the_sheets_the_workbook_holds"); forms=IN("isref_and_areas_of_each_form_of_argument")
r("INDIRECT to a sheet not held",E,"            Some(false) => error(ErrorValue::Ref),\n            _ => Ok(Item::Area(area, at)),","            _ => Ok(Item::Area(area, at)),",ind)
r("INDIRECT where the sheets are not known",E,"            Some(false) => error(ErrorValue::Ref),\n            _ => Ok(","            Some(false) | None => error(ErrorValue::Ref),\n            _ => Ok(",LK("indirect_refuses_where_the_answer_depends_on_what_is_not_read"))
r("another workbook is not held",E,"        Some(sheet) if sheet.workbook.is_some() => Some(false),\n","        Some(sheet) if sheet.workbook.is_some() => None,\n",ind)
r("a range of sheets is not asked",E,"sheet.sheets != Sheets::One || sheet.name.contains('[')","sheet.name.contains('[')",ind)
r("a workbook by its file name",E,"sheet.sheets != Sheets::One || sheet.name.contains('[')","sheet.sheets != Sheets::One",ind)
r("the formula's own sheet is held",E,"        None => Some(true),\n        Some(sheet) if sheet.workbook","        None => None,\n        Some(sheet) if sheet.workbook",forms)
r("SUBTOTAL's cells answer for a sheet","eval/aggregate.rs","        self.0.holds_sheet(sheet)","        let _ = sheet;\n        None",AG("subtotals_cells_answer_for_a_sheet_as_the_callers"))
r("a sheet that is no worksheet",B,"        if self.others.contains(&name) {\n            return None;\n        }\n","",rin)
r("a sheet's name in any case",B,"    pub fn holds_sheet(&self, sheet: &Sheet) -> Option<bool> {\n        let name = sheet.name.to_lowercase();","    pub fn holds_sheet(&self, sheet: &Sheet) -> Option<bool> {\n        let name = sheet.name.clone();",rin)
r("other sheets by their lower case",B,".map(|s| s.name.to_lowercase())",".map(|s| s.name.clone())",rin)
r("the workbook's answer",B,"        Some(self.by_name.contains_key(&name))","        Some(true)",rin)
r("recalculate's caller answers","recalc.rs","        self.inner.holds_sheet(sheet)","        let _ = sheet;\n        None",rin)
# the seven
wh=DB("the_seven_by_what_the_records_that_pass_hold"); fi=DB("the_seven_by_the_form_of_the_field"); en=DB("the_seven_refuse_and_end_as_the_five"); ex=DB("the_seven_give_the_examples_of_the_pages_and_the_standard")
r("DCOUNTA with no field",D,"!matches!(f, Function::DCount | Function::DCountA)","f != Function::DCount",fi)
r("DGET's last record",D,"        _ if f == Function::DGet => database.rows_in_use(cells).unwrap_or(rows_used),\n","",en)
for n,a,b in(("DPRODUCT","Product","Sum"),("DSTDEV","Stdev","StdevP"),("DSTDEVP","StdevP","Stdev"),("DVAR","Var","VarP"),("DVARP","VarP","Var")): r(n+"'s result",D,f"Tally::new(Kind::{a})",f"Tally::new(Kind::{b})",ex)
r("DGET of two records",D,"                return Ok(Value::Error(ErrorValue::Num));","                continue;",ex)
r("DGET's record not read before its count",D,"            if one.replace(row).is_some() {","            if let Ok(Value::Error(e)) = database.value(row, c, cells) {\n                return Ok(Value::Error(e));\n            }\n            if one.replace(row).is_some() {",wh)
r("DCOUNTA's cells that are not empty",D,"count += u64::from(v != Value::Empty)","count += u64::from(v != Value::Empty || c > 0)",wh)
r("DCOUNTA counts an error",D,"            v if f == Function::DCountA =>","            v if f == Function::DCountA && !matches!(v, Value::Error(_)) =>",wh)
r("DCOUNTA counts a text",D,"count += u64::from(v != Value::Empty)","count += u64::from(matches!(v, Value::Number(_) | Value::Error(_)))",wh)
r("a product of 0 has no sign",D,"Value::Number(n + 0.0)","Value::Number(n)",wh)
r("DGET of no record",D,"            None => Value::Error(ErrorValue::Value),\n            Some((row, c))","            None => Value::Error(ErrorValue::Num),\n            Some((row, c))",wh)
r("DGET of an empty cell",D,"                Value::Empty => Value::Error(ErrorValue::Value),\n                v => v,","                v => v,",wh)
r("DCOUNTA's result",D,"        Function::DCountA => Value::Number(count as f64),\n","",ex)
for n,v in(("DCOUNTA","DCountA"),("DGET","DGet"),("DPRODUCT","DProduct"),("DSTDEV","DStdev"),("DSTDEVP","DStdevP"),("DVAR","DVar"),("DVARP","DVarP")):
    r(n+"'s array places",E,f"        | Function::{v}{' => i == 0 || i == 2,' if v=='DVarP' else ''}\n"," => i == 0 || i == 2,\n" if v=="DVarP" else "",en)
    r(n+"'s fewest arguments","eval/functions.rs",f'"{n}", Function::{v}, 3, 3)',f'"{n}", Function::{v}, 2, 3)',en)
    r(n+"'s most arguments","eval/functions.rs",f'"{n}", Function::{v}, 3, 3)',f'"{n}", Function::{v}, 3, 4)',en)
# the four
ty=IN("type_of_each_kind_of_value"); er=IN("error_type_of_each_error"); co=IN("a_comma_with_no_parentheses_of_its_own_is_an_argument_too_many")
r("TYPE of an array constant",E,"matches!(bare(e), Expr::Array(_))","matches!(bare(e), Expr::Array(_)) && false",ty)
r("TYPE of an array constant in parentheses",E,"matches!(bare(e), Expr::Array(_))","matches!(e, Expr::Array(_))",ty)
r("TYPE's name in any case",E,'name.text.eq_ignore_ascii_case("TYPE")','name.text == "TYPE"',ty)
r("TYPE with a qualifier",E,'name.text.eq_ignore_ascii_case("TYPE")','name.text.to_ascii_uppercase().ends_with("TYPE")',co)
r("TYPE's array number",I,"const ARRAY: f64 = 64.0;","const ARRAY: f64 = 128.0;",ty)
r("TYPE of an area by its rows",I,"(Function::Type, Item::Area(area, at)) = (f, &arg)\n        && (area.rows() > 1 || area.columns() > 1)","(Function::Type, Item::Area(area, at)) = (f, &arg)\n        && area.columns() > 1",ty)
r("TYPE of an area by its columns",I,"(Function::Type, Item::Area(area, at)) = (f, &arg)\n        && (area.rows() > 1 || area.columns() > 1)","(Function::Type, Item::Area(area, at)) = (f, &arg)\n        && area.rows() > 1",ty)
r("TYPE of an area on a sheet not there",I,"        held(area, *at, cells)?;\n","        let _ = at;\n",ty)
r("TYPE of an empty cell",I,"Value::Number(_) | Value::Empty => 1.0,\n            Value::Text(_) => 2.0,","Value::Number(_) => 1.0,\n            Value::Text(_) | Value::Empty => 2.0,",ty)
for a,b in(("Value::Text(_) => 2.0","Value::Text(_) => 3.0"),("Value::Boolean(_) => 4.0","Value::Boolean(_) => 3.0"),("Value::Error(_) => 16.0","Value::Error(_) => 8.0")): r("TYPE's "+a[7:].split("(")[0].lower(),I,a,b,ty)
for i,e in enumerate("Null Div0 Value Ref Name Num NA GettingData".split(),1): r(f"ERROR.TYPE's {i}",I,f"ErrorValue::{e} => {i}.0,",f"ErrorValue::{e} => 9.0,",er)
r("ERROR.TYPE of a newer error",I,'_ => return Err(functions::refused(Class::Function, at, "ERROR.TYPE")),',"_ => return Ok(Value::Error(ErrorValue::NA)),",er)
r("ERROR.TYPE of no error",I,"            _ => Value::Error(ErrorValue::NA),\n        }),","            _ => Value::Number(0.0),\n        }),",er)
r("ISREF's and AREAS' sheet",I,"Item::Area(area, at) => held(&area, at, cells)?,","Item::Area(..) => {}",forms)
r("a sheet not known is refused",I,"        Some(true) => Ok(()),\n        _ =>","        Some(true) | None => Ok(()),\n        _ =>",forms)
r("ISREF of no reference",I,"            _ if !count => return Ok(Value::Boolean(false)),\n","            _ if !count => return Ok(Value::Error(ErrorValue::Value)),\n",forms)
r("AREAS of an error",I,"            Item::Value(Value::Error(e)) => return Ok(Value::Error(e)),\n            _ => return Ok(Value::Error(ErrorValue::Value)),\n        }\n    }","            _ => return Ok(Value::Error(ErrorValue::Value)),\n        }\n    }",forms)
r("AREAS counts",I,"Value::Number(joined as f64)","Value::Number(1.0)",forms)
r("ISREF is TRUE",I,"    } else {\n        Value::Boolean(true)\n    })","    } else {\n        Value::Boolean(joined == 1)\n    })",forms)
r("a comma in the argument",E,"steps.iter().all(|s| s.kind == Binary::Union) => {\n                waiting.extend(steps.iter().rev()","false && steps.is_empty() => {\n                waiting.extend(steps.iter().rev()",forms)
r("references joined, from the left",E,"tasks.extend(joined.iter().rev().map(","tasks.extend(joined.iter().map(",forms)
r("the joined from the left",E,"waiting.extend(steps.iter().rev().map(|s| &s.right));\n                waiting.push(first);","waiting.push(first);\n                waiting.extend(steps.iter().rev().map(|s| &s.right));",forms)
r("parentheses inside the comma's",E,"        match bare(e) {","        match e {",forms)
for n,v,t in(("TYPE","Type",co),("ISREF","IsRef",co),("AREAS","Areas",co),("ERROR.TYPE","ErrorType",co)): r(n+"'s most arguments","eval/functions.rs",f'"{n}", Function::{v}, 1, 1)',f'"{n}", Function::{v}, 1, 2)',t)
# the graph
gu=GR("a_call_or_an_operand_inside_row_gives_its_edges_and_a_reference_none"); cy=RC("p3_isref_and_areas_of_their_own_cell_are_no_cycle_and_not_fed")
r("ISREF's reference gives no edge",G,"                                        | Function::IsRef\n","",cy)
r("AREAS' reference gives no edge",G,"                                        | Function::Areas\n","",cy)
r("a comma keeps the argument unread",G,"let unread = w.unread && steps.iter().all(|s| s.kind == Binary::Union);","let unread = false;",gu)
r("another operator reads",G,"let unread = w.unread && steps.iter().all(|s| s.kind == Binary::Union);","let unread = w.unread;",gu)
r("a comma outside the six reads",G,"let unread = w.unread && steps.iter().all(|s| s.kind == Binary::Union);","let unread = steps.iter().all(|s| s.kind == Binary::Union);",GR("p3_a_comma_in_any_other_argument_gives_its_edges"))
# FIXED and DOLLAR
fx=TX("fixed_rounds_and_writes_its_decimals"); do=TX("dollar_writes_a_currency_and_parentheses_below_0"); ac=TX("fixeds_and_dollars_argument_counts")
for n,a,b,t in [
 ("2 decimals when not given","        None => 2.0,\n","        None => 0.0,\n",fx),
 ("decimals truncated","            Ok(d) => d.trunc(),","            Ok(d) => d.round(),",fx),
 ("commas when not told","        None => false,\n        Some(item) => match logical","        None => true,\n        Some(item) => match logical",fx),
 ("the most decimals","    if decimals > DECIMALS {","    if decimals > DECIMALS + 1.0 {",fx),
 ("127 decimals","    if decimals > DECIMALS {","    if decimals >= DECIMALS {",fx),
 ("ROUND's rounding","decimal_round(n, decimals, Mode::HalfAway)","decimal_round(n, decimals, Mode::Down)",fx),
 ("a number past the doubles","        other => return Ok(other),","        _ => n,",fx),
 ("no decimals below 0","decimals.max(0.0) as usize","decimals.abs() as usize",fx),
 ("no_commas","!no_commas)","no_commas)",fx),
 ("the sign","(false, true) => format!(\"-{text}\")","(false, true) => text",fx),
 ("the figures of the whole part","for place in (0..=exponent.max(0)).rev()","for place in (0..=exponent.max(1)).rev()",fx),
 ("a 0 before the point","for place in (0..=exponent.max(0)).rev()","for place in (0..=exponent).rev()",fx),
 ("a comma each three","commas && place > 0 && place % 3 == 0","commas && place > 0 && place % 4 == 0",fx),
 ("no comma at the point","commas && place > 0 && place % 3 == 0","commas && place % 3 == 0",fx),
 ("the point","    if decimals > 0 {\n        out.push('.');","    if true {\n        out.push('.');",fx),
 ("zeros past the 15 figures",".unwrap_or('0')\n    };\n    let mut out",".unwrap_or('9')\n    };\n    let mut out",fx),
]: r("FIXED's "+n,X,a,b,t)
r("DOLLAR's sign",X,'(true, false) => format!("${text}")','(true, false) => text',do)
r("DOLLAR's parentheses",X,'(true, true) => format!("(${text})")','(true, true) => format!("-${text}")',do)
for n,v,a,b in(("FIXED","Fixed",1,3),("DOLLAR","Dollar",1,2)):
    r(n+"'s fewest arguments","eval/functions.rs",f'"{n}", Function::{v}, {a}, {b})',f'"{n}", Function::{v}, 0, {b})',ac)
    r(n+"'s most arguments","eval/functions.rs",f'"{n}", Function::{v}, {a}, {b})',f'"{n}", Function::{v}, {a}, {b+1})',ac)
bad=0
with open(sys.argv[2],"w") as w:
    for q in R:
        c=open(f"{sys.argv[1]}/{q[1]}").read().count(q[2])
        if c!=1: bad+=1; print("the text stands",c,"times:",q[0])
        w.write("\t".join(x.replace("\n","\\n") for x in q)+"\n")
print(len(R),"rows,",bad,"not found once"); sys.exit(bad>0)
