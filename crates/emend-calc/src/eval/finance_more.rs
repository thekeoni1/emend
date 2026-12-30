//! Eleven financial functions (`specs/0076-calc-financial-database-and-limits.md`,
//! "Financial (P2)", and planning's ruling J): `SLN`, `SYD`, `DB`, `DDB`,
//! `EFFECT`, `NOMINAL`, `CUMIPMT`, `CUMPRINC`, `ISPMT`, `MIRR` and `XNPV`.
//!
//! Marks: `[D]` Microsoft's page of the function states the rule; `[E]` the
//! page is silent or an image, and ECMA-376 Part 1, 5th edition, section
//! 18.17.7, states it; `[C]` a named choice. A rule marked `[E]` or `[C]` is
//! stated by a test, given a tagged case in P5 and asked of Excel in part 4.
//!
//! None iterates. The powers are the crate's own (`super::precise`), the same
//! bits on every target. The formulas around them are plain doubles, but for
//! `CUMIPMT` and `CUMPRINC` ([`precise::paid`]), so where terms cancel a result
//! can lose digits; and where a step on the way passes the doubles the result is
//! `#NUM!`, or 0 where it is a divisor, though its own value is neither. A step
//! below the least normal double, 2.2E-308, loses digits or is 0, and the result
//! with it: `EFFECT(1E-17,1E307)` is 0, by a rate a period of 1E-324. Amounts and
//! rates of ordinary size do not come near either end, and `MIRR`, whose growth
//! over a long flow would, keeps it as a logarithm at every rate.
//!
//! # Arguments
//!
//! Each argument that is one value is read as arithmetic reads it, an error the
//! result, the first argument's first; one written empty is 0. A result that is
//! not finite is `#NUM!`; -0 is given as 0.
//!
//! A logical is `#VALUE!` in `EFFECT`, `NOMINAL`, `CUMIPMT`, `CUMPRINC` and
//! `XNPV`'s rate, and 1 or 0 in the other six `[C]`. The choice rests on an
//! inference: Excel gave `#VALUE!` for one in `EDATE`, `EOMONTH`,
//! `NETWORKDAYS`, `MROUND`, `WEEKNUM`, `YEARFRAC` and `WORKDAY`; these five were
//! not asked.
//!
//! # The functions
//!
//! - `SLN(cost, salvage, life)`: `(cost - salvage) / life` `[D]`; a life of 0
//!   is `#DIV/0!`, the division it is `[C]`; one below 0 is computed `[C]`.
//! - `SYD(cost, salvage, life, per)`: `(cost - salvage) * (life - per + 1) * 2
//!   / (life * (life + 1))` `[E]`. A life of 0 or below, and a per below 1 or
//!   above the life, are `#NUM!` `[C]`. Neither is truncated `[C]`.
//! - `DB(cost, salvage, life, period, month)`: the rate is
//!   `1 - (salvage / cost)^(1 / life)`, rounded to three decimals `[D]`, a half
//!   away from 0, and to 15 places before `[C]`. Period 1 is
//!   `cost * rate * month / 12`; each after it the balance times the rate, the
//!   balance `cost * (1 - rate * month / 12) * (1 - rate)^(period - 2)`; the
//!   first period above the life, that times `(12 - month) / 12` `[D]`. The
//!   month is 12 when not given `[D]`. Period and month are truncated, the life
//!   is not `[C]`. A cost, salvage, life or period below 0 and a month outside 1
//!   to 12 are `#NUM!` `[E]`; a period of 0, or more than 1 above the life, is
//!   `#NUM!` `[C]`; after these a cost or life of 0 is `#DIV/0!` `[C]`. A salvage above the
//!   cost is computed, below 0 `[C]`.
//! - `DDB(cost, salvage, life, period, factor)`: the smaller of the balance
//!   times `factor / life` and the balance less the salvage `[D]`, and 0 at
//!   least, so 0 too for a salvage above the cost `[C]`; the balance is `cost *
//!   (1 - factor / life)^(period - 1)`, or 0 where that factor is 0 or below.
//!   The factor is 2 when not given `[D]`. `#NUM!`: a salvage below 0; a cost,
//!   life, period or factor of 0 or below `[E]`, the page asking for positive
//!   numbers; a period below 1 or above the life `[C]`. A period that is not
//!   whole is used as given `[C]`.
//! - `EFFECT(nominal, npery)`: `(1 + nominal / npery)^npery - 1`;
//!   `NOMINAL(effect, npery)`: `npery * ((1 + effect)^(1 / npery) - 1)` `[E]`.
//!   The npery is truncated `[D]`; a rate of 0 or below, or an npery below 1,
//!   is `#NUM!` `[D]`.
//! - `CUMIPMT` and `CUMPRINC(rate, nper, pv, start, end, type)`: the interest
//!   and the principal of the periods from start to end, by one closed form
//!   ([`precise::paid`]). A rate, nper or pv of 0 or below, a start or end below
//!   1, a start above the end and a type other than 0 or 1 are `#NUM!` `[D]`; so
//!   is an end above the nper `[C]`. The nper is truncated `[E]`, and start and
//!   end `[C]`; the type is not, against `[E]`, whose 0.5 would be 0.
//! - `ISPMT(rate, per, nper, pv)`: `pv * rate * (per - nper) / nper` `[C]`: it
//!   gives the examples of both texts, and neither states it. Nothing is
//!   truncated and a per outside 1 to nper is computed `[C]`; an nper of 0 is
//!   `#DIV/0!` `[C]`.
//! - `MIRR(values, finance_rate, reinvest_rate)`: the values as `IRR` reads
//!   them (`super::financial`): their n numbers, each at its place. The root to
//!   n - 1 of the positive ones carried to the last place at the reinvestment
//!   rate, over the negative ones brought to the first at the finance rate, with
//!   the sign turned; less 1 `[E]`. Without a positive and a negative number it
//!   is `#DIV/0!` `[D]`. A rate of -1 is `#DIV/0!`, as in `NPV`; below -1 the
//!   formula is worked, and is `#NUM!` where a number below 0 has a root to 2 or
//!   more, and where the terms of one sum, whose signs turn there, cancel past
//!   2^-20 of their sizes `[C]` (`specs/0076` rulings M 1 and N 2).
//! - `XNPV(rate, values, dates)`: the sum of `value / (1 + rate)^(days / 365)`
//!   `[E]`, the days from the first date. Values and dates are read by place, as
//!   `SLOPE`'s two are. Different counts are `#NUM!` `[D]`. A place that holds
//!   no number, an empty one too, is `#VALUE!` `[C]`, and an error is the result
//!   `[C]`. A rate of 0 or below is `#NUM!` `[E]`. A date is its whole day
//!   `[D]`; one outside the date system is `#VALUE!` `[D]` and one before the
//!   first `#NUM!` `[D]`. Values of one sign, and one pair alone, are computed
//!   `[C]`.

use super::functions::{Function, Mode, decimal_round};
use super::numeric::{Walked, by_place};
use super::precise::{self, Discounts, Growth};
use super::{Cells, Item, Refusal, dates, financial, number, scalar};
use crate::value::{ErrorValue, Value};

/// The days of a year in `XNPV` `[D]`.
const YEAR: f64 = 365.0;

/// 2^20: a sum of `MIRR` smaller than its terms' sizes by more has cancelled
/// `[C]`.
const CANCELLED: f64 = (1u64 << 20) as f64;

/// One of the eleven, its arguments within its limits.
pub(crate) fn apply<C: Cells + ?Sized>(
    f: Function,
    args: Vec<Item>,
    at: usize,
    cells: &mut C,
) -> Result<Value, Refusal> {
    let given = args.len();
    let result = match f {
        Function::Mirr => return mirr(args, at, cells),
        Function::Xnpv => return xnpv(args, at, cells),
        Function::Effect | Function::Nominal => match no_logicals(args, at, cells)? {
            Ok(read) => a_year(read, f == Function::Effect),
            Err(e) => Err(e),
        },
        Function::CumIpmt | Function::CumPrinc => match no_logicals(args, at, cells)? {
            Ok(read) => cumulative(read, f == Function::CumIpmt),
            Err(e) => Err(e),
        },
        // Up to five numbers, 0 for one not given.
        _ => match financial::read::<5, C>(args, at, cells)? {
            Ok(read) => match f {
                Function::Sln => sln(read),
                Function::Syd => syd(read),
                Function::Db => db(read, given == 5),
                Function::Ddb => ddb(read, given == 5),
                _ => ispmt(read),
            },
            Err(e) => Err(e),
        },
    };
    Ok(result.map_or_else(Value::Error, plain))
}

/// A result, -0 as 0.
fn plain(n: f64) -> Value {
    Value::number(n + 0.0)
}

/// The arguments as [`financial::read`] reads them, a logical `#VALUE!`.
fn no_logicals<const N: usize, C: Cells + ?Sized>(
    args: Vec<Item>,
    at: usize,
    cells: &mut C,
) -> Result<Result<[f64; N], ErrorValue>, Refusal> {
    let mut read = [0.0; N];
    for (to, arg) in read.iter_mut().zip(args) {
        *to = match scalar(arg, cells)? {
            Value::Boolean(_) => return Ok(Err(ErrorValue::Value)),
            v => match number(&v, at, cells)? {
                Ok(n) => n,
                Err(e) => return Ok(Err(e)),
            },
        };
    }
    Ok(Ok(read))
}

fn sln([cost, salvage, life, ..]: [f64; 5]) -> Result<f64, ErrorValue> {
    if life == 0.0 {
        return Err(ErrorValue::Div0);
    }
    Ok((cost - salvage) / life)
}

fn syd([cost, salvage, life, per, _]: [f64; 5]) -> Result<f64, ErrorValue> {
    // A life of 0 or below is under every per from 1.
    if per < 1.0 || per > life {
        return Err(ErrorValue::Num);
    }
    Ok((cost - salvage) * (life - per + 1.0) * 2.0 / (life * (life + 1.0)))
}

fn db([cost, salvage, life, period, month]: [f64; 5], given: bool) -> Result<f64, ErrorValue> {
    let month = if given { month.trunc() } else { 12.0 };
    if cost < 0.0 || salvage < 0.0 || !(1.0..=12.0).contains(&month) {
        return Err(ErrorValue::Num);
    }
    // Below 0 `[E]`, and 0 `[C]`. A life below 0 is under every period from 1.
    let period = period.trunc();
    if period < 1.0 || period - 1.0 > life {
        return Err(ErrorValue::Num);
    }
    if cost == 0.0 || life == 0.0 {
        return Err(ErrorValue::Div0);
    }
    // To 15 places first: what the subtraction from 1 leaves of the power's
    // last bits would else put a half, as 1 - 0.9995, on either side.
    let mut rate = 1.0 - precise::power(salvage / cost, 1.0 / life);
    for places in [15.0, 3.0] {
        rate = match decimal_round(rate, places, Mode::HalfAway) {
            Value::Number(rate) => rate,
            _ => return Err(ErrorValue::Num),
        };
    }
    if period == 1.0 {
        return Ok(cost * rate * month / 12.0);
    }
    // A rate of 1 has no growth: the balance after period 2 is 0.
    let kept = if period == 2.0 {
        1.0
    } else if rate == 1.0 {
        0.0
    } else {
        Growth::new(-rate).at(period - 2.0)
    };
    let taken = cost * (1.0 - rate * month / 12.0) * kept * rate;
    Ok(if period > life {
        taken * (12.0 - month) / 12.0
    } else {
        taken
    })
}

fn ddb([cost, salvage, life, period, factor]: [f64; 5], given: bool) -> Result<f64, ErrorValue> {
    let factor = if given { factor } else { 2.0 };
    if cost <= 0.0 || salvage < 0.0 || factor <= 0.0 {
        return Err(ErrorValue::Num);
    }
    // A life of 0 or below is under every period from 1.
    if period < 1.0 || period > life {
        return Err(ErrorValue::Num);
    }
    let rate = factor / life;
    let balance = if period == 1.0 {
        cost
    } else if rate >= 1.0 {
        0.0
    } else {
        cost * Growth::new(-rate).at(period - 1.0)
    };
    Ok((balance * rate).min(balance - salvage).max(0.0))
}

/// `EFFECT`, or `NOMINAL`.
fn a_year([rate, npery]: [f64; 2], effect: bool) -> Result<f64, ErrorValue> {
    let npery = npery.trunc();
    if rate <= 0.0 || npery < 1.0 {
        return Err(ErrorValue::Num);
    }
    Ok(if effect {
        Growth::new(rate / npery).less_one(npery)
    } else {
        npery * Growth::new(rate).less_one(1.0 / npery)
    })
}

/// `CUMIPMT`, or `CUMPRINC`.
fn cumulative(
    [rate, nper, pv, start, end, kind]: [f64; 6],
    interest: bool,
) -> Result<f64, ErrorValue> {
    let (nper, start, end) = (nper.trunc(), start.trunc(), end.trunc());
    if rate <= 0.0 || pv <= 0.0 {
        return Err(ErrorValue::Num);
    }
    // An end or an nper below 1 is below the start, or the start below 1 too.
    if start < 1.0 || start > end || end > nper {
        return Err(ErrorValue::Num);
    }
    if kind != 0.0 && kind != 1.0 {
        return Err(ErrorValue::Num);
    }
    let paid = precise::paid(rate, nper, pv, start, end, kind == 1.0);
    Ok(-if interest { paid.0 } else { paid.1 })
}

fn ispmt([rate, per, nper, pv, _]: [f64; 5]) -> Result<f64, ErrorValue> {
    if nper == 0.0 {
        return Err(ErrorValue::Div0);
    }
    Ok(pv * rate * (per - nper) / nper)
}

fn mirr<C: Cells + ?Sized>(
    mut args: Vec<Item>,
    at: usize,
    cells: &mut C,
) -> Result<Value, Refusal> {
    let rates = args.split_off(1);
    let values = match financial::flows(args.pop().unwrap_or(Item::Missing), cells)? {
        Ok(values) => values,
        Err(e) => return Ok(Value::Error(e)),
    };
    let [finance, reinvest] = match financial::read::<2, C>(rates, at, cells)? {
        Ok(rates) => rates,
        Err(e) => return Ok(Value::Error(e)),
    };
    let either = |sign: f64| values.iter().any(|v| v * sign > 0.0);
    if !(either(1.0) && either(-1.0)) || finance == -1.0 || reinvest == -1.0 {
        return Ok(Value::Error(ErrorValue::Div0));
    }
    let (Some((income, from)), Some((cost, to))) =
        (worth(&values, reinvest, 1.0), worth(&values, finance, -1.0))
    else {
        return Ok(Value::Error(ErrorValue::Num));
    };
    let steps = values.len() as f64 - 1.0;
    // The growth from the place of the one sum to the last, and from the first
    // to the place of the other, is kept as a logarithm: over a long flow it
    // passes the doubles, or its discount falls under them. The sign is apart:
    // below a rate of -1 it turns at each step.
    let turned = |rate: f64, steps: f64| rate < -1.0 && steps % 2.0 != 0.0;
    let below =
        (income < 0.0) ^ (cost > 0.0) ^ turned(reinvest, steps - from) ^ turned(finance, to);
    if below && steps > 1.0 {
        return Ok(Value::Error(ErrorValue::Num));
    }
    let growth = size(reinvest)
        .over(steps - from)
        .and(&size(finance).over(to));
    let ratio = Growth::of(income.abs()).and(&Growth::of(cost.abs()).over(-1.0));
    let growth = growth.and(&ratio);
    if below {
        // Two values: the root is the number itself.
        return Ok(plain(-growth.at(1.0) - 1.0));
    }
    Ok(plain(growth.root(steps).less_one(1.0)))
}

/// The growth |1 + rate|, the rate not -1. Below -1 it is 1 + (-2 - rate), and
/// -2 - rate is exact in a double down to -2^54.
fn size(rate: f64) -> Growth {
    Growth::new(if rate < -1.0 { -2.0 - rate } else { rate })
}

/// The values of one sign brought to one place at a rate that is not -1, and
/// that place from 0: the first of them, or the last where 1 + rate is less
/// than 1 in size, so that no discount is above 1 and one of them is 1. None
/// where the terms cancel past 2^-20 of their sizes, as they can below a rate
/// of -1, where their signs turn.
fn worth(values: &[f64], rate: f64, sign: f64) -> Option<(f64, f64)> {
    let ours = |v: &f64| v * sign > 0.0;
    let first = values.iter().position(ours)?;
    let last = values.iter().rposition(ours)?;
    let ours = |v: &f64| if ours(v) { *v } else { 0.0 };
    if rate < -1.0 {
        let (growth, to_last) = (size(rate), rate > -2.0);
        let (mut sum, mut sizes) = (0.0, 0.0);
        for (place, v) in (first..).zip(&values[first..=last]) {
            let v = ours(v);
            if v == 0.0 {
                continue;
            }
            let (steps, discount) = if to_last {
                let steps = last - place;
                (steps, growth.at(steps as f64))
            } else {
                let steps = place - first;
                (steps, growth.at(-(steps as f64)))
            };
            let term = v * discount;
            sum += if steps % 2 == 0 { term } else { -term };
            sizes += term.abs();
        }
        // Each term is finite, so the sum is a number or an infinity. Where the
        // sizes pass the doubles, 2^20 times the sum has to pass them too.
        let holds = sum.abs() * CANCELLED >= sizes;
        return holds.then_some((sum, if to_last { last } else { first } as f64));
    }
    if rate < 0.0 {
        let growth = Growth::new(rate);
        let terms = values[first..=last].iter().rev().enumerate();
        let sum = terms.map(|(i, v)| ours(v) * growth.at(i as f64)).sum();
        return Some((sum, last as f64));
    }
    let mut discounts = Discounts::new(rate);
    let rest = values[first + 1..=last]
        .iter()
        .map(|v| ours(v) * discounts.next());
    Some((values[first] + rest.sum::<f64>(), first as f64))
}

fn xnpv<C: Cells + ?Sized>(args: Vec<Item>, at: usize, cells: &mut C) -> Result<Value, Refusal> {
    let mut args = args.into_iter();
    let mut next = || args.next().unwrap_or(Item::Missing);
    let (rate, values, days) = (next(), next(), next());
    let [rate] = match no_logicals::<1, C>(vec![rate], at, cells)? {
        Ok(rate) => rate,
        Err(e) => return Ok(Value::Error(e)),
    };
    for arg in [&values, &days] {
        if let Item::Value(Value::Error(e)) = arg {
            return Ok(Value::Error(*e));
        }
    }
    let mut pairs = Vec::new();
    let walked = by_place(values, days, cells, |value, day| match (value, day) {
        (Value::Error(e), _) | (_, Value::Error(e)) => Err(e),
        (Value::Number(value), Value::Number(day)) => {
            pairs.push((value, day));
            Ok(())
        }
        _ => Err(ErrorValue::Value),
    })?;
    match walked {
        Walked::Counts => return Ok(Value::Error(ErrorValue::Num)),
        Walked::Stopped(e) => return Ok(Value::Error(e)),
        // The places left out are empty.
        Walked::InUse => return Ok(Value::Error(ErrorValue::Value)),
        Walked::Whole => {}
    }
    if rate <= 0.0 {
        return Ok(Value::Error(ErrorValue::Num));
    }
    let growth = Growth::new(rate);
    let epoch = cells.date_system();
    let (mut first, mut sum) = (None, 0.0);
    for (value, day) in pairs {
        let Some(day) = dates::whole_day(day, epoch) else {
            return Ok(Value::Error(ErrorValue::Value));
        };
        let days = day - *first.get_or_insert(day);
        if days < 0 {
            return Ok(Value::Error(ErrorValue::Num));
        }
        sum += value * growth.at(-(days as f64 / YEAR));
    }
    Ok(plain(sum))
}

#[cfg(test)]
mod tests;
