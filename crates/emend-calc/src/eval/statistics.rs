//! Nine functions of `specs/0075-calc-math-and-statistics.md`, "Statistics
//! (P2)", stated below, and four functions over the sorted numbers they take
//! (`specs/0068-calc-functions-third-set.md`, "Logic, information, counting
//! and statistics (P1)", and planning's ruling A): `MEDIAN`, `MODE`,
//! `PERCENTILE` and `QUARTILE`.
//!
//! - `MEDIAN(x, ...)` and `MODE(x, ...)` take their numbers as `SUM` does
//!   (`super::aggregate`): in an area only numbers, a value written as an
//!   argument a number, a boolean 1 or 0, or a text that reads as a number;
//!   the first error in reading order is the result.
//! - `MEDIAN`: the middle number, or the mean of the two middle numbers
//!   for an even count; `#NUM!` when no number is taken.
//! - `MODE`: the number taken most often; among numbers taken equally
//!   often, the one read first, in reading order; `#N/A` when no number is
//!   taken twice or no number is taken (`specs/0068`).
//! - `PERCENTILE(array, k)`: the array is read as `LARGE` reads its own (an
//!   area's numbers, or a value as one number) and `k` as arithmetic reads
//!   it, not truncated. With the n numbers sorted from the smallest, as
//!   Excel's inclusive form does: h = k (n - 1); the result is the number
//!   at h counted from 0, or, between two, the lower plus the fraction of
//!   h times their difference. `#NUM!` when k is below 0 or above 1, or no
//!   number is taken.
//! - `QUARTILE(array, quart)`: `PERCENTILE(array, quart / 4)` with `quart`
//!   truncated toward 0; `#NUM!` when the truncated `quart` is below 0 or
//!   above 4.
//!
//! `MODE.SNGL`, `PERCENTILE.INC` and `QUARTILE.INC` (`specs/0074`, stored
//! with `_xlfn.`) are `MODE`, `PERCENTILE` and `QUARTILE` under a second
//! name, so every rule here is theirs.
//!
//! # The nine of `specs/0075`
//!
//! `AVEDEV`, `DEVSQ`, `GEOMEAN`, `HARMEAN`, `SKEW` and `KURT` take their
//! numbers as `SUM` does. All but `HARMEAN`, `STANDARDIZE` and `PERCENTRANK`
//! are worked out by `super::precise`; those three use `+ - * /` and whole
//! numbers alone, so each has the same bits on every target.
//!
//! To `AVEDEV`, `DEVSQ`, `SKEW` and `KURT` a number further from the first than
//! the largest double gives `#NUM!`. To all nine, where a number, a distance
//! between two of them, or a result on the way lies above 2^900 or, not 0, below
//! 2^-900 in size, a result can be `#NUM!` or lose digits (ruling S 5).
//!
//! - `AVEDEV`: the mean distance from the mean; `DEVSQ`: the sum of the
//!   squared distances.
//! - `GEOMEAN` and `HARMEAN`: `#NUM!` for a number at or below 0 (as
//!   documented). An error in any argument comes first.
//! - `SKEW` and `KURT`: `#DIV/0!` for fewer than three and four numbers, and
//!   for equal ones (as documented).
//! - `TRIMMEAN(array, percent)`: the mean without the smallest and the largest;
//!   the count of numbers times the percent, rounded down to an even number,
//!   is dropped, half from each end (as documented). `#NUM!` for a percent
//!   below 0 or from 1 up.
//! - `PERCENTRANK(array, x, significance)`: for an `x` in the array, the count
//!   of numbers below it over the count of all less one; for one between two,
//!   their two ranks in proportion to its place. The rank is cut, not rounded,
//!   to `significance` decimal places, 3 when not given (all as documented).
//!   `#NUM!` for no number and for a significance below 1 (as documented).
//! - `STANDARDIZE(x, mean, deviation)`: `(x - mean) / deviation`; `#NUM!` for a
//!   deviation at or below 0 (as documented).
//!
//! # Choices where Excel's behaviour was not certain
//!
//! Each is a rule chosen here, named in the P1 design note and given a
//! case in P3 (ruling A 6).
//!
//! - `MODE` compares numbers exactly, as doubles; 0 and -0 are one number.
//! - `PERCENTILE` and `QUARTILE` take the error of `k` or `quart` before the
//!   array's, as `LARGE` does (`specs/0066` ruling J 7, read for `LARGE`
//!   alone); a `k` out of range is found after the array is read, so the
//!   array's error comes before it.
//! - A missing argument is the number 0 to `MEDIAN`, as to `SUM`, and
//!   `#VALUE!` to `MODE`, at its place in reading order: Excel gave both
//!   (`specs/0071` ruling K 1, median-7 and mode-7). An empty value a
//!   function gives is the number 0 to both, which is unread.

//! - No number is `#NUM!` to `AVEDEV`, `DEVSQ`, `GEOMEAN`, `HARMEAN` and
//!   `TRIMMEAN` (`specs/0075` ruling K 5).
//! - `HARMEAN` of a number so small that 1 over it passes the doubles is
//!   `#NUM!`.
//! - `TRIMMEAN` refuses a percent of 1, against its page, which refuses only
//!   above 1 (ruling K 6). Its percent is read first, and judged after the
//!   array. The count times the percent is read as its 15-digit decimal (ruling
//!   K 8), so 100 numbers at 0.58 drop 58; one or two numbers always stay.
//! - `PERCENTRANK` reads `x` and the significance before the array. The
//!   significance loses its fraction, and written empty it is 0. An `x` outside
//!   the numbers is `#N/A`, and between equal numbers and another the first of
//!   the equals counts (ruling K 9). The rank of the array's one number is 1.
//!   Between two numbers the 15-digit decimal is cut (ruling K 8). From 16
//!   places up nothing is cut. Two neighbours further apart than the largest
//!   double are `#NUM!`.

use std::collections::HashMap;

use super::aggregate::{array, numbers, second};
use super::functions::{Function, Mode, decimal_round};
use super::precise::{self, List, Product};
use super::{Cells, Item, Refusal, math, number, scalar};
use crate::value::{ErrorValue, Value};

/// One of the thirteen applied to its arguments.
pub(crate) fn apply<C: Cells + ?Sized>(
    f: Function,
    args: &[Item],
    at: usize,
    cells: &mut C,
) -> Result<Value, Refusal> {
    match f {
        Function::Median | Function::Mode => {
            // MODE stops at a missing argument (specs/0071 ruling K 1).
            let missing = match f {
                Function::Mode => args.iter().position(|a| matches!(a, Item::Missing)),
                _ => None,
            };
            let read = &args[..missing.unwrap_or(args.len())];
            let mut list = Vec::new();
            if let Some(e) = numbers(read, at, cells, &mut |n| list.push(n))? {
                return Ok(Value::Error(e));
            }
            if missing.is_some() {
                return Ok(Value::Error(ErrorValue::Value));
            }
            Ok(if f == Function::Median {
                median(list)
            } else {
                mode(&list)
            })
        }
        Function::Percentile | Function::Quartile => {
            let k = match second(args, at, cells)? {
                Ok(k) => k,
                Err(e) => return Ok(Value::Error(e)),
            };
            let list = match array(args, at, cells)? {
                Ok(list) => list,
                Err(e) => return Ok(Value::Error(e)),
            };
            let k = if f == Function::Quartile {
                let quart = k.trunc();
                if !(0.0..=4.0).contains(&quart) {
                    return Ok(Value::Error(ErrorValue::Num));
                }
                quart / 4.0
            } else {
                k
            };
            Ok(percentile(list, k))
        }
        Function::AveDev | Function::DevSq | Function::Skew | Function::Kurt => {
            let mut list = Vec::new();
            Ok(match numbers(args, at, cells, &mut |n| list.push(n))? {
                Some(e) => Value::Error(e),
                None => spread(f, &list),
            })
        }
        Function::GeoMean | Function::HarMean => means(f, args, at, cells),
        Function::TrimMean => {
            let percent = match second(args, at, cells)? {
                Ok(percent) => percent,
                Err(e) => return Ok(Value::Error(e)),
            };
            Ok(match array(args, at, cells)? {
                Ok(list) => trimmed(list, percent),
                Err(e) => Value::Error(e),
            })
        }
        Function::PercentRank => {
            let x = match second(args, at, cells)? {
                Ok(x) => x,
                Err(e) => return Ok(Value::Error(e)),
            };
            let places = match args.get(2) {
                None => 3.0,
                Some(places) => match number(&scalar(places.clone(), cells)?, at, cells)? {
                    Ok(places) => places.trunc(),
                    Err(e) => return Ok(Value::Error(e)),
                },
            };
            Ok(match array(args, at, cells)? {
                Ok(list) => percent_rank(&list, x, places),
                Err(e) => Value::Error(e),
            })
        }
        Function::Standardize => {
            let ns = match math::one_value_each(args.to_vec(), at, cells, true)? {
                Ok(ns) => ns,
                Err(e) => return Ok(Value::Error(e)),
            };
            Ok(match ns[..] {
                [x, mean, deviation] if deviation > 0.0 => {
                    // Adding 0 makes a -0 a 0.
                    Value::number((x - mean) / deviation + 0.0)
                }
                _ => Value::Error(ErrorValue::Num),
            })
        }
        _ => Ok(Value::Error(ErrorValue::Value)),
    }
}

/// `AVEDEV`, `DEVSQ`, `SKEW` or `KURT` of the numbers taken.
fn spread(f: Function, numbers: &[f64]) -> Value {
    let fewest = match f {
        Function::Skew => 3,
        Function::Kurt => 4,
        _ => 1,
    };
    if numbers.len() < fewest {
        return Value::Error(if fewest == 1 {
            ErrorValue::Num
        } else {
            ErrorValue::Div0
        });
    }
    let Some(list) = List::new(numbers) else {
        return Value::Error(ErrorValue::Num);
    };
    if fewest > 1 && list.equal() {
        return Value::Error(ErrorValue::Div0);
    }
    let result = match f {
        Function::AveDev => list.distance(),
        Function::DevSq => list.squares(),
        Function::Skew => list.skewness(),
        _ => list.kurtosis(),
    };
    // Adding 0 makes a -0 a 0.
    Value::number(result + 0.0)
}

/// `GEOMEAN` or `HARMEAN` over the arguments.
fn means<C: Cells + ?Sized>(
    f: Function,
    args: &[Item],
    at: usize,
    cells: &mut C,
) -> Result<Value, Refusal> {
    let (mut count, mut outside) = (0u64, false);
    let (mut product, mut over) = (Product::new(), 0.0);
    let error = numbers(args, at, cells, &mut |n| {
        count += 1;
        if n <= 0.0 {
            outside = true;
        } else if f == Function::GeoMean {
            product.take(n);
        } else {
            over += 1.0 / n;
        }
    })?;
    Ok(match error {
        Some(e) => Value::Error(e),
        None if outside || count == 0 || over == f64::INFINITY => Value::Error(ErrorValue::Num),
        None if f == Function::GeoMean => Value::number(product.mean()),
        None => Value::number(count as f64 / over),
    })
}

/// `TRIMMEAN` of the numbers taken.
fn trimmed(mut list: Vec<f64>, percent: f64) -> Value {
    if list.is_empty() || !(0.0..1.0).contains(&percent) {
        return Value::Error(ErrorValue::Num);
    }
    list.sort_by(f64::total_cmp);
    let half = (math::fifteen(list.len() as f64 * percent) / 2.0) as usize;
    // A percent a last bit below 1 reads as all of them.
    let half = half.min((list.len() - 1) / 2);
    let kept = &list[half..list.len() - half];
    // Adding 0 makes a -0 a 0.
    Value::number(precise::plain_mean(kept) + 0.0)
}

/// `PERCENTRANK` of `x` in the numbers taken, to `places`, a whole number.
fn percent_rank(list: &[f64], x: f64, places: f64) -> Value {
    if list.is_empty() || places < 1.0 {
        return Value::Error(ErrorValue::Num);
    }
    let all = list.len() as u64 - 1;
    let below = |x: f64| list.iter().filter(|&&n| n < x).count() as u64;
    let to_x = below(x);
    if list.contains(&x) {
        return Value::Number(if all == 0 {
            1.0
        } else {
            cut(to_x, all, places)
        });
    }
    let low = list.iter().copied().filter(|&n| n < x).reduce(f64::max);
    let high = list.iter().copied().filter(|&n| n > x).reduce(f64::min);
    let (Some(low), Some(high)) = (low, high) else {
        return Value::Error(ErrorValue::NA);
    };
    if !(high - low).is_finite() {
        return Value::Error(ErrorValue::Num);
    }
    // The rank of the first number equal to `low`; that of `high` is `to_x`.
    let first = below(low) as f64;
    let share = (x - low) / (high - low);
    let rank = (first + share * (to_x as f64 - first)) / all as f64;
    if places >= 16.0 {
        Value::number(rank)
    } else {
        decimal_round(rank, places, Mode::Down)
    }
}

/// `part` over `all`, above 0 and not below `part`, cut to `places`: by long
/// division in whole numbers, so 29 over 50 to two places is 0.58.
fn cut(part: u64, all: u64, places: f64) -> f64 {
    if places >= 16.0 {
        return part as f64 / all as f64;
    }
    let (mut figures, mut left, mut scale) = (part / all, part % all, 1u64);
    for _ in 0..places as u32 {
        figures = figures * 10 + left * 10 / all;
        left = left * 10 % all;
        scale *= 10;
    }
    figures as f64 / scale as f64
}

/// `MEDIAN` of the numbers taken.
fn median(mut list: Vec<f64>) -> Value {
    if list.is_empty() {
        return Value::Error(ErrorValue::Num);
    }
    list.sort_by(f64::total_cmp);
    let half = list.len() / 2;
    if list.len() % 2 == 1 {
        Value::number(list[half])
    } else {
        Value::number((list[half - 1] + list[half]) / 2.0)
    }
}

/// `MODE` of the numbers taken, in reading order.
fn mode(list: &[f64]) -> Value {
    // 0 and -0 are one number: the key is the bits of the number plus 0.
    let key = |n: f64| (n + 0.0).to_bits();
    let mut counts: HashMap<u64, u64> = HashMap::new();
    for &n in list {
        *counts.entry(key(n)).or_insert(0) += 1;
    }
    let most = counts.values().copied().max().unwrap_or(0);
    if most < 2 {
        return Value::Error(ErrorValue::NA);
    }
    list.iter()
        .find(|&&n| counts.get(&key(n)) == Some(&most))
        .map_or(Value::Error(ErrorValue::NA), |&n| Value::number(n))
}

/// The inclusive percentile `k` of the numbers taken.
fn percentile(mut list: Vec<f64>, k: f64) -> Value {
    if list.is_empty() || !(0.0..=1.0).contains(&k) {
        return Value::Error(ErrorValue::Num);
    }
    list.sort_by(f64::total_cmp);
    let h = k * (list.len() - 1) as f64;
    let low = h.floor();
    let i = low as usize;
    match list.get(i + 1) {
        Some(&next) if h > low => Value::number(list[i] + (h - low) * (next - list[i])),
        _ => Value::number(list[i]),
    }
}

#[cfg(test)]
mod tests;
