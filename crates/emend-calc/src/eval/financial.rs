//! The eight financial functions (`specs/0070-calc-functions-fifth-set.md`,
//! "Financial (P1)", and planning's ruling A): `PV`, `FV`, `NPV`, `IRR`,
//! `RATE`, `NPER`, `IPMT` and `PPMT`; and the pieces `PMT`
//! (`super::numeric`) shares with them: the reader, the type and the
//! shrink.
//!
//! Marks: `[D]` Microsoft's documentation states the rule; `[P]` `PMT`'s
//! rule since 0.3.0; `[C]` a named choice, stated by a test, given a tagged
//! case in P3 and decided by part 4's Excel values.
//!
//! # The equation, the signs and the type `[D]`
//!
//! Money paid out is negative and money received positive. `type` 0, the
//! default, pays at each period's end and 1 at its start; a type that reads
//! as 0 is 0 and any other is 1 `[P]`. Each function solves one equation,
//! the one `PV`'s documentation gives:
//!
//! - rate not 0: `pv * (1 + rate)^nper + pmt * (1 + rate * type) * ((1 +
//!   rate)^nper - 1) / rate + fv = 0`;
//! - rate 0: `pv + pmt * nper + fv = 0`.
//!
//! It is worked divided by the growth `(1 + rate)^nper` where that keeps
//! the numbers finite: with `s = (1 + rate)^-nper` and `k = 1 + rate *
//! type`, it is `pv + pmt * k * (1 - s) / rate + fv * s = 0`. `s - 1` and
//! `s` are each worked by themselves and rounded once [P, `specs/0066`
//! ruling G 2; `specs/0076` ruling V 2], in `RATE` `s` from `s - 1`.
//!
//! The powers and logarithms are the crate's own (`super::precise`), the
//! same bits on every target; the formulas around them are plain doubles,
//! so where terms cancel a result can lose digits (`specs/0076` ruling A).
//!
//! Each argument but `IRR`'s first is one value read as arithmetic reads
//! it, a date text included; an error is the result, the first argument's
//! first; an argument written empty reads as 0 `[P]`. A result that is not
//! a finite number is `#NUM!` `[P]`.
//!
//! # The functions
//!
//! - `PV(rate, nper, pmt, fv, type)`: `-(pmt * k * (1 - s) / rate + fv *
//!   s)`; at rate 0, `-(pmt * nper + fv)`.
//! - `FV(rate, nper, pmt, pv, type)`: `-(pv * g + pmt * k * (g - 1) /
//!   rate)`, `g = (1 + rate)^nper`, `g - 1` worked by itself; at rate 0,
//!   `-(pv + pmt * nper)`.
//! - `NPER(rate, pmt, pv, fv, type)`: with `a = pmt * k / rate`, `ln((a -
//!   fv) / (pv + a)) / ln(1 + rate)`; `#NUM!` where no count of periods
//!   solves the equation: `pv + a` is 0, or the quotient is 0 or below. At
//!   rate 0, `-(pv + fv) / pmt`, and a pmt of 0 is `#DIV/0!`, the division
//!   it is [C, ruling A 2]. A negative result is given as it is `[C]`.
//! - `IPMT(rate, per, nper, pv, fv, type)` and `PPMT(...)`: `per` from 1 to
//!   `nper`, or `#NUM!` `[D]`; a fractional `per` is used as it is `[C]`.
//!   With `pmt` `PMT`'s value and `B(j)` `FV(rate, j, pmt, pv, type)`:
//!   `IPMT` is `rate * B(per - 1)` for type 0; for type 1 it is 0 at per 1
//!   (the first payment is at time 0) and `rate * (B(per - 2) - pmt)` after
//!   `[C]`. `PPMT` is `pmt - IPMT` `[D]`. At rate 0 `IPMT` is 0.
//! - Long terms make `FV`, `PV`, `IPMT` and `PPMT` wrong with no error, in
//!   0.4.0 too (`specs/0076` rulings X 2 and Y 2): `FV` is the difference of
//!   two terms of the size of its amounts times the growth, `PV` so with `s`
//!   at a rate below 0, and the last two are worked from `B`.
//!   `FV(0.1,360,-100,1000)` gives -1152 for -1044.233050490026,
//!   `PV(-0.5,60,-500,1000)` 0 for -1000, `PPMT(0.1,360,400,1000)`
//!   -10.399999999999991 for -2.008629832016363, and
//!   `IPMT(0.294,1132,1200,156214,-247710)` 2.3168379643479952E+115 for
//!   -45926.916508492286. Counted over calls of type 0, rates above 0 and
//!   terms up to 1200 periods, against the payment: of 8582 of `IPMT` and
//!   `PPMT` with a growth to `per` below 1E4 none was off by more than
//!   2.3E-12 of it, and of 1534 with it at 1E14 or above 1498 were off by
//!   more than a hundredth; of `FV` as what is owed on a loan none of 4500
//!   with a growth below 1E4 was off by more than 9.1E-11.
//! - `FV`, `PV`, `PMT`, `IPMT` and `PPMT` are `#NUM!` for an ordinary number
//!   where a step on the way passes the doubles, `s` at a rate below 0 or the
//!   growth above it, in 0.4.0 too (the same rulings): `FV(0.5,1800,-50,100)`
//!   for -100, `PV(-0.5,1100,-500,1000)` for -1000, `PMT(-0.99,160,1000,500)`
//!   for -495 and `PMT(-0.5,1030,1000,500)` for -250.
//! - In all five a growth, or the payment inside `IPMT` and `PPMT`, below the
//!   least normal double, 2.2E-308, keeps few digits or is 0, and its
//!   amount's term with it, as in `NPV`: `PV(1E64,5,0,-1E300)` gives
//!   9.99988867182683E-21 for 1E-20, and `IPMT(0.5,1750,1845,0,-1E20)` 0 for
//!   -622.6000267280193 (rulings X 4 and Y 2).
//! - `nper` 0 gives `PV` = -fv and `FV` = -pv; a negative or fractional
//!   `nper` is taken as given `[C]`.
//! - A rate of -1 or below is `#NUM!` in `NPER`, `IPMT` and `PPMT`, as
//!   Excel gave for each, and for `PMT` `[P]`. `PV` and `FV` work their
//!   formula there with the growth as the power it is, as Excel gave -100
//!   for `PV(-2,3,-100)` and 100 for `FV(-1,5,-100)` (`specs/0071` ruling
//!   K 10, pv-7 and fv-6). A power that is no real number is `#NUM!`, as
//!   Excel gave for `PV(-2,2.5,-100)` (pv-10); `PV` alone was asked, and
//!   `FV` there is unread. `PV` at -1 with `nper` above 0 is `#DIV/0!`,
//!   the division it is, as Excel gave for `PV(-1,3,-100)` (ruling O 4,
//!   pv-9). `FV` divides by 0 at -1 with `nper` below 0, which is `#NUM!`
//!   and unread.
//! - `NPV(rate, value1, ...)`: the sum of `value_i / (1 + rate)^i`, `i`
//!   from 1 in the order the values are taken `[D]`. The values are read as
//!   `SUM` reads its arguments (`super::aggregate::numbers`): in an area a
//!   number is taken, a text, a logical and an empty cell skipped, and an
//!   error is the result [C: Microsoft's text says an error in an area is
//!   ignored]; a value written is taken when it is a number, a logical or a
//!   text that reads as a number, any other text is `#VALUE!` and an error
//!   is the result [C: Microsoft's text says such values are ignored]. A
//!   skipped cell takes no period `[D]`. The discount is the running
//!   product of `1 / (1 + rate)` above a rate of -1, which keeps the digits
//!   of each power, and `(1 + rate)^-i` below it. A rate
//!   of -1 is `#DIV/0!` `[C]`; no value taken gives 0 `[C]`. A discount
//!   below the least normal double, 2.2E-308, keeps few digits or is 0, and
//!   its value's term with it: `NPV(1E64,0,0,0,0,1E300)` gives
//!   9.99988867182683E-21 for 1E-20. What is lost is under 2.2E-308 of the
//!   value, so above 1E-18 only for amounts of about 1E290 or more
//!   (`specs/0076` ruling V 5).
//! - `IRR(values, guess)`: the rate at which the sum of `value_i / (1 +
//!   rate)^i`, `i` from 0, is 0. `values` is read as an array (an area, a
//!   name or a table reference; `specs/0063` ruling I); its numbers are
//!   taken as `NPV` takes an area's `[D]`, an error among them is
//!   `#VALUE!`, as Excel gave for `#N/A` (`specs/0071` ruling K 11,
//!   irr-14), one written in its place is the result `[C]`, and without
//!   one positive and one negative number the result is `#NUM!`
//!   `[D]`.
//! - `RATE(nper, pmt, pv, fv, type, guess)`: the rate solving the equation
//!   divided by the growth, `h(r) = pv + pmt * k * (1 - s) / r + fv * s`,
//!   which has the equation's roots above -1 and does not overflow with a
//!   large `nper`. At `r` 0, `h` is `pv + pmt * nper + fv` and its
//!   derivative `pmt * (type * nper - nper * (nper + 1) / 2) - nper * fv`.
//!   `nper` of 0 or below is `#NUM!` `[C]`.
//!
//! # IRR's and RATE's method [C; D for the 20 steps and the tolerance]
//!
//! Newton's method from `guess`: 0.1 when not given `[D]`, 0 when written
//! empty `[C]`. At -1 or below it is `#VALUE!`: Excel gave that at -1 and
//! at -2 for `IRR` (`specs/0071` ruling K 11, irr-16 and irr-20) and at -1
//! for `RATE` (ruling O 3, rate-18); below -1 is unread for `RATE`. The
//! run settles
//! at the first step whose change is at most 1e-7 in absolute value, within 20
//! steps [D: Microsoft's "0.00001 percent" and "20 tries"]; it then takes
//! up to three steps more, each taken only while its change is smaller than
//! the one before and not 0, so the rate carries its last digits (ruling A
//! 4). At most 23 steps, whatever the arguments.
//!
//! A step that would reach -1 or below is replaced by a step half way from
//! the rate to -1; it counts among the 20, and the run settles by the size
//! of the step taken (ruling B 3). A polishing step that would reach -1 or
//! below is not taken.
//!
//! A settled run gives its rate only where the function's value there is
//! at most 1e-8 times the sum of the absolute values of its terms (for
//! `IRR` each value times its discount; for `RATE` the three terms of the
//! equation divided by the growth), and is refused otherwise (ruling C
//! 3): near -1 a step can be small because the value and its slope are
//! both huge, with no root there. Where every term is 0 the run is
//! refused. A sum past the doubles counts as the largest of them.
//!
//! `RATE` at -0.5 or below asks one thing more (`specs/0076` rulings Q 9 and
//! R 3), since there the payment and the future value can cancel and leave the
//! value small beside the sum with no root near: that the equation changes
//! sign from the settled rate less 1e-7 to it plus 1e-7, Microsoft's own
//! measure. The equation is worked in `e = 1 + r`, exact there, its terms that
//! cancel joined first. Any other settled rate is refused, and so is one with
//! `e` at most 2e-7, where 1e-7 below it is -1 or as near to it as to the
//! rate, and -1 can solve the equation's limit with no root there. The
//! stated limits at -0.5 or below:
//!
//! - a true rate that near -1 is refused;
//! - so is one where the equation touches 0 and does not cross it, a double
//!   root, and one of two roots up to about 1E-7 apart, since the equation
//!   has one sign at both ends;
//! - where an amount is lost, one of the three or what two of them leave
//!   being small beside the others, the rounding of the doubles can change
//!   the sign. A rate can be given with no root there: one was found off by
//!   9.5E-5 of `e` where two amounts leave 3.7E-7 of the largest. And a true
//!   rate, a single root, can be refused.
//!
//! Above -0.5 the change of sign is not asked (`specs/0076` rulings S 2 and
//! T 3). There too a rate can be given with no root there where an amount is
//! lost, as in 0.4.0, and far from the root: `RATE(1,782342.4807041663,
//! -5.459894911324844E-10,-782342.4807041655,0,0.4757717898047935)` gives
//! 0.1424384564714602, and the root is 0.4925328527812386. A double root is
//! given to about eight figures: `RATE(2,-160,64,260,0,0.3)` gives
//! 0.2500000151694072 for 0.25.
//!
//! `RATE` works `s` from `s - 1`, so of an `s` far below 1 only what lies
//! above 1.1E-16 is kept. Where the future value is about 1E6 times the
//! present value or more, over a long term, the rate can be wrong for that,
//! or a true rate refused, as in 0.4.0 (`specs/0076` ruling W 1):
//! `RATE(400,-0.029063,0.27892202581679004,448193000000000,0,0.0816)` gives
//! 0.10419757964575388, and the roots are 0.1006236524968714 and 0.102;
//! `RATE(240,0,-0.1163470997962509,1000000000)` is refused, and the root is
//! 0.1.
//!
//! A run that does not settle, or that a derivative of 0 or a value that
//! is not finite cuts, is refused as
//! [`Class::IterationNotSettled`] (ruling A 5): Excel's method is not
//! documented, so this one not settling says nothing certain about Excel's
//! result. Where the values change sign more than once, or the equation has
//! two roots, the method can settle on another root than Excel's `[C]`.
//!
//! A stated limit (ruling D 3): a long flow far from the default guess can
//! fail to settle in 20 steps though it has a root. -100 followed by 240
//! of 1 (`RATE(240,1,-100)` alike) is refused from the default guess, its
//! root near 0.0088: the first step goes far below 0 and the run creeps
//! back. A refusal keeps the cached value; part 4's Excel values decide
//! whether the method widens.

use super::precise::{self, Discounts, Growth};
use super::{Cells, Class, Item, Refusal, aggregate, each, number, refuse, scalar};
use crate::eval::functions::Function;
use crate::value::{ErrorValue, Value};

/// The steps a run may take before it settles (Microsoft's "20 tries").
const STEPS: usize = 20;
/// The change at which a run settles (Microsoft's "0.00001 percent").
const SETTLED: f64 = 1e-7;
/// The steps taken after settling, at most (ruling A 4).
const MORE: usize = 3;
/// A settled `RATE` at this or below is held to a change of sign.
const NEAR: f64 = -0.5;

/// The value at a settled rate, at most this times the sum of the
/// absolute values of the terms, or the run is refused (ruling C 3).
const ROOT: f64 = 1e-8;
/// The guess when none is given `[D]`.
const GUESS: f64 = 0.1;

/// One of the eight applied to its arguments, all read.
pub(crate) fn apply<C: Cells + ?Sized>(
    f: Function,
    args: Vec<Item>,
    at: usize,
    cells: &mut C,
) -> Result<Value, Refusal> {
    match f {
        Function::Npv => npv(args, at, cells),
        Function::Irr => irr(args, at, cells),
        _ => {
            let given = args.len();
            let read = match read::<6, C>(args, at, cells)? {
                Ok(read) => read,
                Err(e) => return Ok(Value::Error(e)),
            };
            Ok(match f {
                Function::Pv => pv(read),
                Function::Fv => fv(read),
                Function::Nper => nper(read),
                Function::Ipmt => per_part(read, true),
                Function::Ppmt => per_part(read, false),
                Function::Rate => return rate(read, given, at),
                _ => Value::Error(ErrorValue::Value),
            })
        }
    }
}

/// The arguments, each one value read as arithmetic reads it; those not
/// given are 0. The first error, the first argument's first, is the
/// result `[P]`.
pub(crate) fn read<const N: usize, C: Cells + ?Sized>(
    args: Vec<Item>,
    at: usize,
    cells: &mut C,
) -> Result<Result<[f64; N], ErrorValue>, Refusal> {
    let mut read = [0.0; N];
    for (i, arg) in args.into_iter().enumerate() {
        let v = scalar(arg, cells)?;
        read[i] = match number(&v, at, cells)? {
            Ok(n) => n,
            Err(e) => return Ok(Err(e)),
        };
    }
    Ok(Ok(read))
}

/// The type: 0 when it reads as 0, 1 otherwise `[P]`.
pub(crate) fn kind(read: f64) -> f64 {
    if read == 0.0 { 0.0 } else { 1.0 }
}

/// The growth itself, `(1 + rate)^periods`. As the growth less 1 and 1 a small
/// one would keep only what lies above 1.1E-16 (specs/0076 ruling V 2).
fn growth(rate: f64, periods: f64) -> f64 {
    if rate > -1.0 {
        Growth::new(rate).at(periods)
    } else {
        precise::power(1.0 + rate, periods)
    }
}

/// The shrink less 1, `(1 + rate)^-periods - 1`.
pub(crate) fn shrink_less_one(rate: f64, periods: f64) -> f64 {
    growth_less_one(rate, -periods)
}

/// The growth less 1, `(1 + rate)^periods - 1`, worked out by
/// [`Growth`] so that neither the rounding of 1 + rate nor the
/// subtraction of 1 costs digits (planning's ruling V 3 of `specs/0065`);
/// at a rate of -1 or below, which has no logarithm, as the power it is,
/// which may be no finite number (`specs/0071` ruling K 10).
fn growth_less_one(rate: f64, periods: f64) -> f64 {
    if rate > -1.0 {
        Growth::new(rate).less_one(periods)
    } else {
        precise::power(1.0 + rate, periods) - 1.0
    }
}

/// `PMT`'s payment, or its error: `#NUM!` for no periods or a rate of -1
/// or below (`specs/0066` ruling J 7). Not yet checked for being finite.
pub(crate) fn payment(
    rate: f64,
    periods: f64,
    present: f64,
    future: f64,
    kind_read: f64,
) -> Result<f64, ErrorValue> {
    if periods == 0.0 {
        return Err(ErrorValue::Num);
    }
    // A rate of -1 or below is #NUM! (specs/0066 ruling J 7).
    if rate <= -1.0 {
        return Err(ErrorValue::Num);
    }
    Ok(if rate == 0.0 {
        -(present + future) / periods
    } else {
        let kind = kind(kind_read);
        // Numerator and denominator divided by the growth (1 +
        // rate)^periods (specs/0066 ruling G 2).
        let shrink_less_one = shrink_less_one(rate, periods);
        let shrink = growth(rate, -periods);
        -(rate * (future * shrink + present)) / ((1.0 + rate * kind) * -shrink_less_one)
    })
}

/// `FV(rate, periods, payment, present, type)`, not yet checked for being
/// finite.
fn future_value(rate: f64, periods: f64, payment: f64, present: f64, kind: f64) -> f64 {
    if rate == 0.0 {
        return -(present + payment * periods);
    }
    let growth_less_one = growth_less_one(rate, periods);
    let growth = growth(rate, periods);
    -(present * growth + payment * (1.0 + rate * kind) * growth_less_one / rate)
}

/// `PV(rate, nper, pmt, fv, type)`.
fn pv([rate, periods, payment, future, kind_read, _]: [f64; 6]) -> Value {
    if rate == 0.0 {
        return Value::number(-(payment * periods + future));
    }
    // A division by the growth, which is 0 (specs/0071 ruling O 4).
    if rate == -1.0 && periods > 0.0 {
        return Value::Error(ErrorValue::Div0);
    }
    let k = 1.0 + rate * kind(kind_read);
    let shrink_less_one = shrink_less_one(rate, periods);
    let shrink = growth(rate, -periods);
    Value::number(-(payment * k * -shrink_less_one / rate + future * shrink))
}

/// `FV(rate, nper, pmt, pv, type)`.
fn fv([rate, periods, payment, present, kind_read, _]: [f64; 6]) -> Value {
    Value::number(future_value(
        rate,
        periods,
        payment,
        present,
        kind(kind_read),
    ))
}

/// `NPER(rate, pmt, pv, fv, type)`.
fn nper([rate, payment, present, future, kind_read, _]: [f64; 6]) -> Value {
    if rate <= -1.0 {
        return Value::Error(ErrorValue::Num);
    }
    if rate == 0.0 {
        // The division it is (ruling A 2).
        if payment == 0.0 {
            return Value::Error(ErrorValue::Div0);
        }
        return Value::number(-(present + future) / payment);
    }
    let a = payment * (1.0 + rate * kind(kind_read)) / rate;
    let below = present + a;
    if below == 0.0 {
        return Value::Error(ErrorValue::Num);
    }
    let quotient = (a - future) / below;
    // Not above 0, or not a number: no count of periods solves it.
    if quotient.is_nan() || quotient <= 0.0 {
        return Value::Error(ErrorValue::Num);
    }
    Value::number(precise::ln(quotient) / Growth::new(rate).logarithm())
}

/// `IPMT` (`interest`) or `PPMT` of `(rate, per, nper, pv, fv, type)`.
fn per_part([rate, per, periods, present, future, kind_read]: [f64; 6], interest: bool) -> Value {
    if !(per >= 1.0 && per <= periods) {
        return Value::Error(ErrorValue::Num);
    }
    let payment = match payment(rate, periods, present, future, kind_read) {
        Ok(p) => p,
        Err(e) => return Value::Error(e),
    };
    let kind = kind(kind_read);
    let part = if rate == 0.0 {
        0.0
    } else if kind == 0.0 {
        rate * future_value(rate, per - 1.0, payment, present, 0.0)
    } else if per == 1.0 {
        0.0
    } else {
        rate * (future_value(rate, per - 2.0, payment, present, 1.0) - payment)
    };
    Value::number(if interest { part } else { payment - part })
}

/// `NPV(rate, value1, ...)`.
fn npv<C: Cells + ?Sized>(mut args: Vec<Item>, at: usize, cells: &mut C) -> Result<Value, Refusal> {
    let values = args.split_off(1);
    let rate = match read::<1, C>(args, at, cells)? {
        Ok([rate]) => rate,
        Err(e) => return Ok(Value::Error(e)),
    };
    let mut period = 0.0;
    let mut sum = 0.0;
    let mut discounts = (rate > -1.0).then(|| Discounts::new(rate));
    let error = aggregate::numbers(&values, at, cells, &mut |v| {
        period += 1.0;
        let discount = match &mut discounts {
            Some(discounts) => discounts.next(),
            None => precise::power(1.0 + rate, -period),
        };
        sum += v * discount;
    })?;
    if let Some(e) = error {
        return Ok(Value::Error(e));
    }
    if rate == -1.0 {
        return Ok(Value::Error(ErrorValue::Div0));
    }
    Ok(Value::number(sum))
}

/// The numbers of `IRR`'s and `MIRR`'s first argument, or its error.
pub(super) fn flows<C: Cells + ?Sized>(
    arg: Item,
    cells: &mut C,
) -> Result<Result<Vec<f64>, ErrorValue>, Refusal> {
    let mut values = Vec::new();
    let mut error = None;
    match arg {
        Item::Area(area, area_at) => each(&area, area_at, cells, |v| match v {
            Value::Number(n) => {
                values.push(n);
                true
            }
            // An error among the values (specs/0071 ruling K 11).
            Value::Error(_) => {
                error = Some(ErrorValue::Value);
                false
            }
            _ => true,
        })?,
        Item::Value(Value::Number(n)) => values.push(n),
        Item::Value(Value::Error(e)) => error = Some(e),
        _ => {}
    }
    Ok(error.map_or(Ok(values), Err))
}

/// `IRR(values, guess)`.
fn irr<C: Cells + ?Sized>(mut args: Vec<Item>, at: usize, cells: &mut C) -> Result<Value, Refusal> {
    let given = args.len();
    let guess = args.split_off(1);
    let values = match flows(args.pop().unwrap_or(Item::Missing), cells)? {
        Ok(values) => values,
        Err(e) => return Ok(Value::Error(e)),
    };
    let guess = match read::<1, C>(guess, at, cells)? {
        Ok([g]) if given > 1 => g,
        Ok(_) => GUESS,
        Err(e) => return Ok(Value::Error(e)),
    };
    // One positive and one negative value, or #NUM! `[D]`.
    if !(values.iter().any(|v| *v > 0.0) && values.iter().any(|v| *v < 0.0)) {
        return Ok(Value::Error(ErrorValue::Num));
    }
    if guess <= -1.0 {
        return Ok(Value::Error(ErrorValue::Value));
    }
    let result = settle(guess, |r| discounted(&values, r));
    Ok(match result {
        Some(r) => Value::number(r),
        None => return Err(refuse(Class::IterationNotSettled, at)),
    })
}

/// `IRR`'s function at a rate, its derivative and the sum of the sizes of its
/// terms. Half way from the double next above -1 rounds to -1, which has no
/// discounts: no numbers there (specs/0076 ruling B 3).
fn discounted(values: &[f64], r: f64) -> (f64, f64, f64) {
    if r <= -1.0 {
        return (f64::NAN, f64::NAN, f64::NAN);
    }
    let mut discounts = Discounts::new(r);
    let (mut f, mut slope, mut size) = (0.0, 0.0, 0.0);
    for (i, v) in values.iter().enumerate() {
        let i = i as f64;
        let discount = if i == 0.0 { 1.0 } else { discounts.next() };
        let term = v * discount;
        f += term;
        slope -= i * term;
        size += term.abs();
    }
    (f, slope / (1.0 + r), size)
}

/// `RATE(nper, pmt, pv, fv, type, guess)`, with `given` arguments.
fn rate(
    [periods, payment, present, future, kind_read, guess]: [f64; 6],
    given: usize,
    at: usize,
) -> Result<Value, Refusal> {
    if periods <= 0.0 {
        return Ok(Value::Error(ErrorValue::Num));
    }
    let guess = if given > 5 { guess } else { GUESS };
    if guess <= -1.0 {
        return Ok(Value::Error(ErrorValue::Value));
    }
    let t = kind(kind_read);
    let terms = [periods, payment, present, future, t];
    let result = settle(guess, |r| equation(terms, r)).filter(|r| *r > NEAR || crosses(terms, *r));
    match result {
        Some(r) => Ok(Value::number(r)),
        None => Err(refuse(Class::IterationNotSettled, at)),
    }
}

/// `RATE`'s function at a rate, as [`discounted`] gives `IRR`'s; `t` the type
/// read, 0 or 1. At -1 or below no numbers (specs/0076 ruling C 1).
fn equation([n, payment, present, future, t]: [f64; 5], r: f64) -> (f64, f64, f64) {
    if r <= -1.0 {
        return (f64::NAN, f64::NAN, f64::NAN);
    }
    if r == 0.0 {
        let h = present + payment * n + future;
        let slope = payment * (t * n - n * (n + 1.0) / 2.0) - n * future;
        let size = present.abs() + (payment * n).abs() + future.abs();
        return (h, slope, size);
    }
    let shrink_less_one = shrink_less_one(r, n);
    let shrink = shrink_less_one + 1.0;
    let one_less_shrink = -shrink_less_one;
    let k = 1.0 + r * t;
    let paid = payment * k * one_less_shrink / r;
    let h = present + paid + future * shrink;
    // d s / d r = -n s / (1 + r).
    let ds = -n * shrink / (1.0 + r);
    let slope = payment * (t * one_less_shrink / r + k * (-ds / r - one_less_shrink / (r * r)))
        + future * ds;
    let size = present.abs() + paid.abs() + (future * shrink).abs();
    (h, slope, size)
}

/// Whether `RATE`'s function changes sign within `SETTLED` of a rate at
/// `NEAR` or below (specs/0076 ruling Q 9). A rate within twice that of -1,
/// where it cannot be asked to each side, does not pass (ruling R 3).
fn crosses(terms: [f64; 5], r: f64) -> bool {
    let e = 1.0 + r;
    if e <= 2.0 * SETTLED {
        return false;
    }
    let (a, b) = (joined(terms, e - SETTLED), joined(terms, e + SETTLED));
    (a <= 0.0 && b >= 0.0) || (a >= 0.0 && b <= 0.0)
}

/// `RATE`'s function at 1 + rate, `e`, with the payment's and the future
/// value's terms in the shrink joined before it multiplies them.
fn joined([n, payment, present, future, t]: [f64; 5], e: f64) -> f64 {
    let r = e - 1.0;
    let (k, top) = if t == 0.0 {
        (1.0, future * e - (future + payment))
    } else {
        (e, (future - payment) * e - future)
    };
    present + payment * k / r + top / r * (shrink_less_one(r, n) + 1.0)
}

/// Newton's method from `guess` on a function giving its value and its
/// derivative: the rate it settles at, or none for a run that does not
/// settle or is cut (ruling A 5). A step that would reach -1 or below goes
/// half way from the rate to -1 instead (ruling B 3), which from the double
/// next above -1 is -1 itself. `f` gives the function's value, its
/// derivative and the sum of the absolute values of its terms; a settled
/// run gives its rate only where the value is at most `ROOT` times that sum
/// (ruling C 3), or times the largest double where the sum is past it.
fn settle(guess: f64, mut f: impl FnMut(f64) -> (f64, f64, f64)) -> Option<f64> {
    let mut r = guess;
    let mut last = None;
    for _ in 0..STEPS {
        let mut delta = step(r, &mut f)?;
        if r - delta <= -1.0 {
            // The next rate is (r - 1) / 2, half way from r to -1.
            delta = (r + 1.0) / 2.0;
        }
        r -= delta;
        if delta.abs() <= SETTLED {
            last = Some(delta.abs());
            break;
        }
    }
    let mut last = last?;
    for _ in 0..MORE {
        if last == 0.0 {
            break;
        }
        match step(r, &mut f) {
            Some(delta) if delta != 0.0 && delta.abs() < last && r - delta > -1.0 => {
                r -= delta;
                last = delta.abs();
            }
            _ => break,
        }
    }
    // A step can be small where the value and its slope are both huge,
    // near -1, with no root there (ruling C 2). Where every term is 0
    // there is nothing to measure the value against, and the run is
    // refused too: for IRR, a first value of 0 with the later terms lost
    // to underflow at a huge rate, not a root; for RATE, pv, pmt and fv
    // all 0, which the slope of 0 has refused already. A sum past the
    // doubles would pass any value, an infinite one too: it counts as the
    // largest double, less than it is (specs/0076 ruling D 2).
    let (value, _, size) = f(r);
    (size > 0.0 && value.abs() <= ROOT * size.min(f64::MAX)).then_some(r)
}

/// One Newton step's change at `r`, or none where the derivative is 0 or
/// a value is not finite. The caller decides what a step to -1 or below
/// does.
fn step(r: f64, f: &mut impl FnMut(f64) -> (f64, f64, f64)) -> Option<f64> {
    let (value, slope, _) = f(r);
    if slope == 0.0 || !value.is_finite() || !slope.is_finite() {
        return None;
    }
    let delta = value / slope;
    (delta.is_finite() && (r - delta).is_finite()).then_some(delta)
}

#[cfg(test)]
mod tests;
