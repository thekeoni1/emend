"""make-rows.py <src dir> <rows.tsv>: each rule of P4 changed: name, file, the text once, its change, the test that must fail. A file of calc-survey is named from the src dir."""
import sys
R=[]
def r(name,file,old,new,test): R.append((name,file,old,new,test))
T=lambda m:lambda t:f"{m}::tests::{t}"
IN,DT,LK,RO,RC,FI,FM,EV=map(T,("eval::information","eval::dates","eval::lookup","eval::r1c1","recalc","eval::financial","eval::finance_more","eval"))
FN,E,D,RF,F,M="eval/functions.rs","eval.rs","eval/dates.rs","eval/r1c1.rs","eval/financial.rs","eval/finance_more.rs"
CS="../../../tools/calc-survey/src/"; WH="compare::whole::tests::"
# what P3 left
ac=IN("a_comma_with_no_parentheses_of_its_own_is_an_argument_too_many")
for n,v in(("TYPE","Type"),("ERROR.TYPE","ErrorType"),("ISREF","IsRef"),("AREAS","Areas")):
    r(n+"'s fewest arguments",FN,f'("{n}", Function::{v}, 1, 1)',f'("{n}", Function::{v}, 0, 1)',ac)
r("MIRR's sizes past the doubles",M,"let holds = sum.abs() * CANCELLED >= sizes;","let holds = !sizes.is_finite() || sum.abs() * CANCELLED >= sizes;",FM("mirr_below_a_rate_of_minus_1_keeps_the_size_and_the_sign"))
gr=WH+"a_sheet_that_is_no_worksheet_is_not_known_to_indirect"
r("calc-survey: a sheet that is no worksheet is not known",CS+"compare.rs","(!self.book.others.contains(&name)).then(|| self.book.index.contains_key(&name))","Some(self.book.index.contains_key(&name))",gr)
r("calc-survey: which sheets are no worksheets",CS+"compare.rs",".filter(|s| s.kind != SheetKind::Worksheet)",".filter(|s| s.kind == SheetKind::Worksheet)",gr)
r("calc-survey: the case of their names",CS+"compare.rs",".filter(|s| s.kind != SheetKind::Worksheet)\n            .map(|s| s.name.to_lowercase())",".filter(|s| s.kind != SheetKind::Worksheet)\n            .map(|s| s.name.clone())",gr)
r("calc-survey: --whole asks its workbook",CS+"compare/whole.rs","        self.inner.holds_sheet(sheet)","        self.inner.holds_sheet(sheet).and(None)",WH+"indirect_reads_the_sheets_the_workbook_holds")
# time texts
past=DT("timevalue_takes_the_whole_of_an_hour_or_a_minute_past_its_range_modulo_a_day"); forms=DT("timevalue_reads_the_forms_that_mean_one_time"); parts=DT("hour_minute_and_second_of_a_time_text_are_its_parts"); every=DT("every_second_of_a_day_as_a_text_gives_its_parts_and_its_fraction")
for n,a,b,t in [
 ("the whole modulo a day","(sec % DAY) as f64 / DAY as f64","sec as f64 / DAY as f64",past),
 ("an hour past its range","None if h < 24 || m < 60 => h,","None if h < 24 => h,",past),
 ("a minute past its range","None if h < 24 || m < 60 => h,","None if m < 60 => h,",past),
 ("not both past","None if h < 24 || m < 60 => h,","None => h,",forms),
 ("a minute with AM or PM","(1..=12).contains(&h) && m < 60 =>","(1..=12).contains(&h) =>",forms),
 ("an hour with AM or PM","Some(pm) if (1..=12).contains(&h)","Some(pm) if (1..=24).contains(&h)",forms),
 ("a second from 60","    if s >= 60 {","    if s >= 100 {",forms),
 ("a second of 60 itself","    if s >= 60 {","    if s > 60 {",forms),
 ("an hour inside its range","let inside = hour < 24 && m < 60;","let inside = m < 60;",parts),
 ("a minute inside its range","let inside = hour < 24 && m < 60;","let inside = hour < 24;",parts),
 ("HOUR's refusal past a range","TimeText::Seconds(sec, true) = time_value(&t, epoch)","TimeText::Seconds(sec, _) = time_value(&t, epoch)",parts),
 ("the three alone","    if clock\n        && let Value::Text(t)","    if let Value::Text(t)",DT("no_other_reader_takes_a_time_text")),
 ("HOUR of a text","matches!(f, Function::Hour | Function::Minute | Function::Second);","matches!(f, Function::Minute | Function::Second);",parts),
 ("MINUTE of a text","matches!(f, Function::Hour | Function::Minute | Function::Second);","matches!(f, Function::Hour | Function::Second);",parts),
 ("SECOND of a text","matches!(f, Function::Hour | Function::Minute | Function::Second);","matches!(f, Function::Hour | Function::Minute);",parts),
 ("the hour of the seconds","Function::Hour => sec / 3600,","Function::Hour => sec / 3601,",every),
 ("the minute of the seconds","Function::Minute => sec % 3600 / 60,","Function::Minute => sec % 3600 / 61,",every),
 ("the second of the seconds","        _ => sec % 60,\n    } as f64)","        _ => sec % 61,\n    } as f64)",every),
 ("a date before the time","DateText::Serial(_) => got,","DateText::Serial(_) => TimeText::NotRead,",forms),
 ("a date that is none before the time","                _ => TimeText::NotATime,\n","                _ => got,\n",forms),
]: r("time texts: "+n,D,a,b,t)
# INDIRECT
rd=LK("indirect_in_the_r1c1_style_reads_each_form"); rf=LK("indirect_in_the_r1c1_style_gives_ref_for_any_other_text"); sa=LK("indirects_second_argument_says_the_style"); cm=LK("indirect_to_references_joined_by_a_comma_is_ref"); wb=LK("indirect_to_a_workbook_by_its_file_name_is_refused"); fo=RO("each_form_is_written_in_the_a1_style"); qu=RO("a_workbooks_file_name_gets_its_quotes"); old=LK("indirect_gives_ref_where_excel_does_for_every_workbook")
for n,a,b,t in [
 ("the style is asked","if let (false, Some(t)) = (a1, &text) {","if let (_, Some(t)) = (a1, &text) {",sa),
 ("off the sheet","r1c1::Read::OffTheSheet => return error(ErrorValue::Ref),","r1c1::Read::OffTheSheet => return error(ErrorValue::Value),",rf),
 ("no own cell","r1c1::Read::NoOwnCell => return Err(refuse(Class::Area, at)),","r1c1::Read::NoOwnCell => return error(ErrorValue::Ref),",sa),
 ("an A1 reference where the style is R1C1","Expr::Reference { .. } if !a1 => return TextForm::Not,\n            ","",rf),
 ("the comma","matches!(s.kind, Binary::Range | Binary::Intersection)","matches!(s.kind, Binary::Range | Binary::Union | Binary::Intersection)",cm),
 ("a range of sheets","                if q.sheets == Sheets::Range && !matches!(e, Expr::Structured { .. }) {\n                    return TextForm::Not;\n                }\n","",old),
 ("the brackets with no quotes","r1c1::quoted(&t).unwrap_or(t)","t",wb),
 ("a workbook that may be the formula's own","TextForm::Workbook => return Err(refuse(Class::CellRefused, at)),","TextForm::Workbook => return error(ErrorValue::Ref),",wb),
 ("a sheet with a file's name that is held","(&sheet.name) && cells.holds_sheet(&sheet) != Some(true);","(&sheet.name) && cells.holds_sheet(&sheet) != Some(false);",wb),
]: r("INDIRECT: "+n,E,a,b,t)
for n,a,b,t in [
 ("spaces round the text","split(text.trim_matches(' '))","split(text)",rd),
 ("two forms at most","Some(f) if forms.len() < 2 => forms.push(f),","Some(f) => forms.push(f),",fo),
 ("all the rows and columns",'(None, None) => format!("{sheet}$1:${MAX_ROW}"),','(None, None) => format!("{sheet}$1:$1"),',fo),
 ("a form of all of them wins","Ok(ends.filter(|_| !all))","Ok(ends)",fo),
 ("the own row","own.map(|o| o.0), MAX_ROW","own.map(|o| o.1), MAX_ROW",fo),
 ("the own column","own.map(|o| o.1), MAX_COLUMN","own.map(|o| o.0), MAX_COLUMN",fo),
 ("the last row","own.map(|o| o.0), MAX_ROW)","own.map(|o| o.0), MAX_ROW + 1)",fo),
 ("the last column","own.map(|o| o.1), MAX_COLUMN)","own.map(|o| o.1), MAX_COLUMN + 1)",fo),
 ("the first row and column","(1..=most).contains(n)","(0..=most).contains(n)",fo),
 ("the first of two","(a.min(n), b.max(n))","(a, b.max(n))",fo),
 ("the last of two","(a.min(n), b.max(n))","(a.min(n), n)",fo),
 ("a quoted sheet's end","""text.rfind("'!").map(|i| i + 2)""","""text.find("'!").map(|i| i + 1)""",fo),
 ("a sheet's end","text.find('!').map(|i| i + 1)","text.find('!')",fo),
 ("R in small letters","strip_prefix(['R', 'r'])","strip_prefix(['R'])",rd),
 ("C in small letters","strip_prefix(['C', 'c'])","strip_prefix(['C'])",rd),
 ("a row alone","    if rest.is_empty() && row.is_some() {\n        return Some((row, None));\n    }\n","",fo),
 ("nothing after a form","rest.is_empty().then_some((row, Some(column)))","Some((row, Some(column)))",fo),
 ("a minus","Place::By(if minus { -n } else { n })","Place::By(n)",fo),
 ("a plus","inside.strip_prefix('+').unwrap_or(inside)","inside",fo),
 ("a number in the brackets","digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit())","digits.is_empty()",fo),
 ("something in the brackets","if digits.is_empty() || !digits.bytes()","if !digits.bytes()",fo),
 ("a step past an i64","digits.parse::<i64>().unwrap_or(i64::MAX)","digits.parse::<i64>().unwrap_or(0)",rf),
 ("a number past an i64","Place::At(digits.parse().unwrap_or(i64::MAX))","Place::At(digits.parse().unwrap_or(1))",rf),
 ("no number is the own","return Some((Place::By(0), rest));","return Some((Place::At(1), rest));",fo),
 ("spaces before the brackets","    let text = text.trim_matches(' ');\n    let (book, rest)","    let (book, rest)",qu),
 ("a workbook by its number","|| book.bytes().all(|b| b.is_ascii_digit())","",qu),
 ("no sheet after the brackets","if sheet.is_empty() || book.bytes()","if book.bytes()",wb),
 ("an apostrophe in a name",""".replace('\\'', "''")""","",qu),
 ("a file name in brackets","    sheet.contains('[')\n        || ending","    ending",qu),
 ("the case of an ending","e.to_ascii_lowercase()","e.to_string()",qu),
]: r("R1C1: "+n,RF,a,b,t)
r("R1C1: no table bears a form's name",E,"!a1 && r1c1::before_a_bracket(own_text(token, qualifier.as_ref()))","!a1 && false",rf)
r("R1C1: a form's name before a bracket",RF,".is_some_and(|(name, _)| form(name).is_some())",".is_some()",rd)
for x in("xlsx","xlsm","xlsb","xls","xltx","xltm","xlt","xlam","xla"): r(f"R1C1: the ending {x}",RF,f'"{x}",' if x!="xla" else '"xla"',"" if x!="xla" else '"xl"',qu)
# RATE
nr=FI("a_rate_near_minus_1_is_given_only_where_the_equation_changes_sign"); lo=FI("rates_change_of_sign_is_asked_1e_7_to_each_side")
for n,a,b,t in [
 ("the change of sign asked","*r > NEAR || crosses(terms, *r)","true",nr),
 ("only near","*r > NEAR || crosses(terms, *r)","crosses(terms, *r)",FI("above_minus_a_half_a_rate_needs_no_change_of_sign")),
 ("how near is near","const NEAR: f64 = -0.5;","const NEAR: f64 = -0.8;",nr),
 ("the lower end","joined(terms, e - SETTLED)","joined(terms, e)",lo),
 ("the higher end","joined(terms, e + SETTLED)","joined(terms, e)",lo),
 ("beside -1 none","    if e <= 2.0 * SETTLED {\n        return false;\n    }\n","",nr),
 ("how near -1 none, less","if e <= 2.0 * SETTLED {","if e <= 1.8 * SETTLED {",nr),
 ("how near -1 none, more","if e <= 2.0 * SETTLED {","if e <= 2.2 * SETTLED {",nr),
 ("a sign from below to above","(a <= 0.0 && b >= 0.0) || (a >= 0.0 && b <= 0.0)","a >= 0.0 && b <= 0.0",nr),
 ("a sign from above to below","(a <= 0.0 && b >= 0.0) || (a >= 0.0 && b <= 0.0)","a <= 0.0 && b >= 0.0",nr),
 ("the joined terms of type 0","(1.0, future * e - (future + payment))","(1.0, future * e - future)",nr),
 ("the joined terms of type 1","(e, (future - payment) * e - future)","(e, future * e - future)",nr),
 ("the payment's own factor","(e, (future - payment) * e - future)","(1.0, (future - payment) * e - future)",nr),
]: r("RATE: "+n,F,a,b,t)
# the 0 with a sign
r("a result that is 0 has no sign",E,"Value::Empty | Value::Number(0.0) => Value::Number(0.0),","Value::Empty => Value::Number(0.0),",EV("a_result_that_is_0_has_no_sign"))
bad=0
with open(sys.argv[2],"w") as w:
    for q in R:
        c=open(f"{sys.argv[1]}/{q[1]}").read().count(q[2])
        if c!=1: bad+=1; print("the text stands",c,"times:",q[0])
        w.write("\t".join(x.replace("\n","\\n") for x in q)+"\n")
print(len(R),"rows,",bad,"not found once"); sys.exit(bad>0)
