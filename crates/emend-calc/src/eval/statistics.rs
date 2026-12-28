//! Four functions over the sorted numbers they take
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

use std::collections::HashMap;

use super::aggregate::{array, numbers, second};
use super::functions::Function;
use super::{Cells, Item, Refusal};
use crate::value::{ErrorValue, Value};

/// One of the four applied to its arguments.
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
        _ => Ok(Value::Error(ErrorValue::Value)),
    }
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
