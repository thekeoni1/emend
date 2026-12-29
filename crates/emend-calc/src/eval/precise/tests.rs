//! Tests of the thirteen routines (`specs/0075`, "Math (P1)", and ruling
//! A 1 and A 9): their results as bits, against values of 90 digits another
//! tool made, on every target the tests run on; and of the functions of
//! spread over lists of numbers (rulings K 1 and K 2), the same way. The
//! powers and logarithms (`specs/0076`, "The crate's own routines (P1)") at
//! the end.

use super::*;
use crate::eval::tests::{Grid, eval_in};
use crate::value::{ErrorValue, Value};
use std::hint::black_box;

/// A routine by its name; `atan2` alone reads the second number.
fn routine(name: &str) -> fn(f64, f64) -> f64 {
    match name {
        "sin" => |x, _| sin(x),
        "cos" => |x, _| cos(x),
        "tan" => |x, _| tan(x),
        "asin" => |x, _| asin(x),
        "acos" => |x, _| acos(x),
        "atan" => |x, _| atan(x),
        "atan2" => atan2,
        "sinh" => |x, _| sinh(x),
        "cosh" => |x, _| cosh(x),
        "tanh" => |x, _| tanh(x),
        "asinh" => |x, _| asinh(x),
        "acosh" => |x, _| acosh(x),
        "atanh" => |x, _| atanh(x),
        other => panic!("{other}"),
    }
}

#[test]
fn the_precise_routines_give_the_nearest_double() {
    // Each at its edges and at ordinary numbers: near 0, near 1, a double
    // short of 2^27, near a multiple of pi/2, the largest results.
    let mut read = 0;
    let mut wrong = Vec::new();
    for line in include_str!("reference.txt").lines() {
        if line.starts_with('#') {
            continue;
        }
        let fields: Vec<&str> = line.split(' ').collect();
        let bits = |i: usize| u64::from_str_radix(fields[i], 16).expect(line);
        let (x, y) = (f64::from_bits(bits(1)), f64::from_bits(bits(2)));
        let got = routine(fields[0])(black_box(x), black_box(y));
        if got.to_bits() != bits(3) {
            let want = f64::from_bits(bits(3));
            wrong.push(format!(
                "{}({x:e}, {y:e}): {got:e}, not {want:e}",
                fields[0]
            ));
        }
        read += 1;
    }
    assert_eq!(read, 515);
    assert!(wrong.is_empty(), "{}:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn the_precise_routines_give_one_checksum() {
    // 10000 generated numbers a routine, in the range beside it. The checksum
    // (FNV-1a over the results' bits) is that of the doubles nearest the
    // values of 90 digits, so one other last bit, on one target, fails it.
    let sums = [
        ("sin", -100.0, 100.0, 0x4f0a_6c8a_b9a3_d656),
        ("cos", -134_217_728.0, 134_217_728.0, 0xbf19_fc88_88d7_b17a),
        ("tan", -100.0, 100.0, 0xa6e5_9ac5_c042_7909),
        ("asin", -1.0, 1.0, 0x4433_25b2_1196_1efc),
        ("acos", -1.0, 1.0, 0x3f51_5838_f1c5_9ceb),
        ("atan", -20.0, 20.0, 0x6688_9498_64f8_c622),
        ("atan2", -5.0, 5.0, 0x1341_2701_fb56_21d8),
        ("sinh", -30.0, 30.0, 0x74f9_1434_235e_324b),
        ("cosh", -700.0, 700.0, 0x73a8_a491_93d3_1ba1),
        ("tanh", -5.0, 5.0, 0xad99_9666_4a60_8805),
        ("asinh", -50.0, 50.0, 0x280b_14da_4c5f_74c9),
        ("acosh", 1.0, 50.0, 0x8de6_2ccf_46b8_9230),
        ("atanh", -1.0, 1.0, 0x8b90_4384_dc94_4589_u64),
    ];
    let mut wrong = Vec::new();
    for (name, low, high, want) in sums {
        let f = routine(name);
        let mut state = 0x9e37_79b9_7f4a_7c15_u64;
        let mut next = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            low + (state >> 11) as f64 / (1u64 << 53) as f64 * (high - low)
        };
        let mut sum = 0xcbf2_9ce4_8422_2325_u64;
        for _ in 0..10_000 {
            let x = next();
            let y = if name == "atan2" { next() } else { 0.0 };
            sum = (sum ^ f(black_box(x), black_box(y)).to_bits()).wrapping_mul(0x100_0000_01b3);
        }
        if sum != want {
            wrong.push(name);
        }
    }
    assert!(wrong.is_empty(), "other bits: {}", wrong.join(", "));
}

#[test]
fn an_odd_routine_gives_a_small_argument_back() {
    // Below 2^-27 the cubic term is less than a quarter of the last bit. 2000
    // numbers, half of them below 0, in each power of 2 down to the least
    // double: `atanh` once missed in one power of 2 alone.
    let mut state = 0x9e37_79b9_7f4a_7c15_u64;
    let mut wrong = Vec::new();
    for name in [
        "sin", "tan", "asin", "atan", "sinh", "tanh", "asinh", "atanh",
    ] {
        let f = routine(name);
        for power in 1..=1047 {
            // The bits of 2^(power - 1075), and those that vary above it.
            let (first, below) = if power <= 52 {
                (1 << (power - 1), (1 << (power - 1)) - 1)
            } else {
                ((power - 52) << 52, (1 << 52) - 1)
            };
            let mut off = 0;
            for i in 0..2000 {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                let x = f64::from_bits(i << 63 | first | (state >> 12 & below));
                off += usize::from(f(black_box(x), 0.0).to_bits() != x.to_bits());
            }
            if off != 0 {
                wrong.push(format!("{name} from 2^{}: {off}", power as i64 - 1075));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join(", "));
}

#[test]
fn past_the_doubles_is_infinite() {
    // One double past the largest argument with a result, and far past.
    for x in [710.475_860_073_944, 720.0, 1000.0, 1e300] {
        assert_eq!(sinh(x), f64::INFINITY, "{x}");
        assert_eq!(sinh(-x), f64::NEG_INFINITY, "{x}");
        assert_eq!(cosh(x), f64::INFINITY, "{x}");
        assert_eq!(cosh(-x), f64::INFINITY, "{x}");
    }
}

/// A function of spread by its name, over the xs and the ys; `None` where
/// equal numbers give it no value.
fn spread(name: &str, x: &[f64], y: &[f64], at: f64) -> Option<f64> {
    let (count, numbers) = (x.len() as f64, x);
    let (x, y) = (List::new(black_box(x))?, List::new(black_box(y))?);
    let result = match name {
        "variance" => x.variance(count - 1.0),
        "variance_p" => x.variance(count),
        "deviation" => x.deviation(count - 1.0),
        "deviation_p" => x.deviation(count),
        "mean" => x.mean(),
        "covariance" => covariance(&x, &y, count - 1.0),
        "covariance_p" => covariance(&x, &y, count),
        "squares" => x.squares(),
        "distance" => x.distance(),
        "plain" => plain_mean(black_box(numbers)),
        "correlation" | "determination" if x.equal() || y.equal() => return None,
        "correlation" => correlation(&x, &y),
        "determination" => determination(&x, &y),
        "skewness" | "error" if count < 3.0 => return None,
        "kurtosis" if count < 4.0 => return None,
        "slope" | "skewness" | "kurtosis" | "line_at" | "error" if x.equal() => return None,
        "slope" => slope(&x, &y),
        "skewness" => x.skewness(),
        "kurtosis" => x.kurtosis(),
        "line_at" => line_at(at, &x, &y),
        "error" => error_of_line(&x, &y),
        other => panic!("{other}"),
    };
    Some(result + 0.0)
}

#[test]
fn the_list_gives_the_nearest_double() {
    let mut read = 0;
    let mut wrong = Vec::new();
    for line in include_str!("lists.txt").lines() {
        if line.starts_with('#') {
            continue;
        }
        let fields: Vec<&str> = line.split(' ').collect();
        let count: usize = fields[1].parse().expect(line);
        let numbers: Vec<f64> = fields[2..]
            .iter()
            .map(|bits| f64::from_bits(u64::from_str_radix(bits, 16).expect(line)))
            .collect();
        let (x, y) = (&numbers[..count], &numbers[count..2 * count]);
        let (at, want) = (numbers[2 * count], numbers[2 * count + 1]);
        let got = spread(fields[0], x, y, at);
        if got.map(f64::to_bits) != Some(want.to_bits()) {
            wrong.push(format!(
                "{} of {x:?}, {y:?}: {got:?}, not {want:?}",
                fields[0]
            ));
        }
        read += 1;
    }
    assert_eq!(read, 573);
    assert!(wrong.is_empty(), "{}:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn the_statistics_give_one_checksum() {
    // Four lists of five numbers for each power of 2 a double has: two of
    // numbers in that power, two of numbers within 2^20 last bits of one of
    // them. How many results count, and their checksum, are those of the
    // doubles nearest the exact values. A result below 2^-1021 can be rounded
    // twice, and stands as 0, one not given as 1, one past the doubles as 2.
    let sums = [
        ("variance", 4090, 0xb5ad_9f6b_37f0_436b_u64),
        ("variance_p", 4089, 0x9a34_bbdd_01f3_951c_u64),
        ("deviation", 4201, 0x6447_d8e4_63df_2e3a_u64),
        ("deviation_p", 4197, 0x7bba_0038_6ea0_8b5d_u64),
        ("mean", 8178, 0x8334_6b13_807f_4285_u64),
        ("covariance", 6178, 0x28da_140b_5535_abc4_u64),
        ("covariance_p", 6177, 0x693b_5a95_794d_9081_u64),
        ("correlation", 8392, 0x4348_87ec_e293_d770_u64),
        ("slope", 6191, 0xa077_5283_1268_c75c_u64),
        ("squares", 4088, 0x6471_9615_c295_1e89),
        ("distance", 8109, 0x039a_1211_2e72_fee3),
        ("skewness", 8392, 0x0bfb_59a4_b30a_871c),
        ("kurtosis", 8392, 0xb482_33e9_592b_9a4b),
        ("determination", 8392, 0x2247_e8f9_daaa_7b73),
        ("line_at", 8174, 0x7b98_3b43_ae8a_bc50),
        ("error", 8179, 0x450f_c24a_dcda_0915),
        ("plain", 8178, 0x8334_6b13_807f_4285),
    ];
    let mut state = 0x9e37_79b9_7f4a_7c15_u64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let mut found = vec![(0, 0xcbf2_9ce4_8422_2325_u64); sums.len()];
    for power in 1..=2098_u64 {
        for shape in 0..4 {
            // From 2^(power - 1075) to twice that, of either sign but in the
            // largest power.
            let number = |bits: u64, power: u64| {
                let sign = if power < 2098 { bits & 1 } else { 0 };
                let (first, below) = if power <= 52 {
                    (1 << (power - 1), (1 << (power - 1)) - 1)
                } else {
                    ((power - 52) << 52, (1 << 52) - 1)
                };
                sign << 63 | first | (bits >> 12 & below)
            };
            let near = (shape >= 2).then(|| number(next(), power) & !0xf_ffff);
            let x: Vec<f64> = (0..5)
                .map(|_| match near {
                    Some(near) => near | next() >> 44,
                    None => number(next(), power),
                })
                .map(f64::from_bits)
                .collect();
            let y: Vec<f64> = (0..5)
                .map(|_| f64::from_bits(number(next(), power * 1009 % 2098 + 1)))
                .collect();
            for ((name, ..), (count, sum)) in sums.iter().zip(&mut found) {
                let bits = match spread(name, &x, &y, x[1] * 0.75) {
                    None => 1,
                    Some(r) if !r.is_finite() => 2,
                    Some(r) if r.abs() < power_of_two(-1021) => 0,
                    Some(r) => r.to_bits(),
                };
                *count += u32::from(bits > 2);
                *sum = (*sum ^ bits).wrapping_mul(0x100_0000_01b3);
            }
        }
    }
    let wrong: Vec<_> = sums
        .iter()
        .zip(&found)
        .filter(|((_, count, sum), found)| (*count, *sum) != **found)
        .map(|((name, count, _), found)| format!("{name}: {} of {count}", found.0))
        .collect();
    assert!(wrong.is_empty(), "other bits: {}", wrong.join(", "));
}

/// The geometric mean of numbers above 0.
fn geomean(numbers: &[f64]) -> f64 {
    let mut product = Product::new();
    for &x in black_box(numbers) {
        product.take(x);
    }
    product.mean()
}

#[test]
fn geomean_fisher_and_fisherinv_give_one_checksum() {
    // In each power of 2: the geometric mean of 1, 2, 3 and 7 numbers of it, of
    // three equal ones, and of one with its opposite power and one from 2^-27;
    // `tanh` from 2^-27; `atanh` from 2^-27 to 1 and as near 1 as a double is.
    // The checksums are those of the nearest doubles, as in the test above.
    let mut state = 0x9e37_79b9_7f4a_7c15_u64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let number = |bits: u64, power: u64| {
        let (first, below) = if power <= 52 {
            (1 << (power - 1), (1 << (power - 1)) - 1)
        } else {
            ((power - 52) << 52, (1 << 52) - 1)
        };
        f64::from_bits(first | (bits >> 12 & below))
    };
    let start = (0, 0xcbf2_9ce4_8422_2325_u64);
    let (mut means, mut tanhs, mut atanhs) = (start, start, start);
    let take = |(count, sum): &mut (u32, u64), result: f64| {
        let bits = if result.abs() < 2.0 * f64::MIN_POSITIVE {
            0
        } else {
            result.to_bits()
        };
        *count += u32::from(bits > 0);
        *sum = (*sum ^ bits).wrapping_mul(0x100_0000_01b3);
    };
    for power in 1..=2098 {
        for count in [1, 2, 3, 7] {
            let list: Vec<f64> = (0..count).map(|_| number(next(), power)).collect();
            take(&mut means, geomean(&list));
        }
        take(&mut means, geomean(&[number(next(), power); 3]));
        let apart = [power, 2099 - power, 1048].map(|power| number(next(), power));
        take(&mut means, geomean(&apart));
        for _ in 0..4 {
            let x = number(next(), power);
            let x = if next() & 1 == 1 { -x } else { x };
            if power >= 1048 {
                take(&mut tanhs, tanh(black_box(x)));
            }
            if (1048..=1074).contains(&power) {
                take(&mut atanhs, atanh(black_box(x)));
            }
            if (1022..=1073).contains(&power) {
                let near_1 = 1.0 - number(next(), power);
                take(&mut atanhs, atanh(black_box(near_1.copysign(x))));
            }
        }
    }
    assert_eq!(means, (12323, 0xb1b1_84ee_9f7c_972b), "geomean");
    assert_eq!(tanhs, (4204, 0xb984_228f_7303_7ec3), "tanh");
    assert_eq!(atanhs, (316, 0x71a4_4c4c_f9a3_58ad), "atanh");
}

/// Holds each function over the lists of these kinds against `kinds.txt`: how
/// many results are truly 0, how many others count, and their checksum.
fn holds_kinds(kinds: &[&str]) {
    let mut state = 0x9e37_79b9_7f4a_7c15_u64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let mut wrong = Vec::new();
    let table: Vec<Vec<&str>> = include_str!("kinds.txt")
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| line.split(' ').collect())
        .collect();
    assert_eq!(table.len(), 7 * 17);
    for kind in [
        "threes", "fives", "small", "whole", "cents", "top", "bottom",
    ] {
        let rows: Vec<_> = table.iter().filter(|row| row[0] == kind).collect();
        let mut found = vec![(0_u32, 0_u32, 0xcbf2_9ce4_8422_2325_u64); rows.len()];
        let lists = match kind {
            "threes" => 216 * 216,
            "fives" | "small" => 20_000,
            _ => 2000,
        };
        for i in 0..lists {
            // Every list of three numbers from 1 to 6 beside every other; then
            // lists of 3 to 12 numbers.
            let three = |i: usize| [i / 36, i / 6 % 6, i % 6].map(|n| n as f64 + 1.0).to_vec();
            let mut list = || -> Vec<f64> {
                let number = |_| match kind {
                    "fives" => (next() % 5) as f64 + 1.0,
                    "small" => (next() % 134) as f64 - 33.0,
                    "whole" => (next() % 1_000_001) as f64,
                    "cents" => (next() % 1_000_001) as f64 / 100.0,
                    "top" => f64::from_bits(2046 << 52 | next() >> 12),
                    _ => {
                        let bits = next();
                        f64::from_bits(bits << 63 | bits >> 10)
                    }
                };
                (0..3 + i % 10).map(number).collect()
            };
            let (x, y) = match kind {
                "threes" => (three(i / 216), three(i % 216)),
                _ => (list(), list()),
            };
            let at = match kind {
                "threes" => 0.0,
                "fives" | "small" => (i % 3) as f64,
                _ => x[1],
            };
            // The numbers of a kind not asked for are taken from the generator alone.
            if !kinds.contains(&kind) {
                continue;
            }
            for (row, (zeros, count, sum)) in rows.iter().zip(&mut found) {
                let bits = match spread(row[1], &x, &y, at) {
                    None => 1,
                    Some(r) if !r.is_finite() => 2,
                    Some(r) if r.abs() < power_of_two(-1021) => {
                        *zeros += u32::from(r == 0.0);
                        0
                    }
                    Some(r) => r.to_bits(),
                };
                *count += u32::from(bits > 2);
                *sum = (*sum ^ bits).wrapping_mul(0x100_0000_01b3);
            }
        }
        if !kinds.contains(&kind) {
            continue;
        }
        for (row, (zeros, count, sum)) in rows.iter().zip(&found) {
            let found = [zeros.to_string(), count.to_string(), format!("{sum:016x}")];
            if row[2..] != found {
                wrong.push(format!("{kind} {}: {found:?}", row[1]));
            }
        }
    }
    assert!(wrong.is_empty(), "other bits: {}", wrong.join(", "));
}

#[test]
fn small_whole_numbers_give_0_where_it_is_true_and_the_nearest_double() {
    // Three numbers from 1 to 6, every list beside every other; and twice
    // 20000 pairs of lists of 3 to 12 numbers, from 1 to 5 and from -33 to 100.
    holds_kinds(&["threes", "fives", "small"]);
}

#[test]
fn whole_numbers_cents_and_both_ends_of_the_doubles_give_the_nearest_double() {
    // Whole numbers to a million, numbers of two decimals to 10000, numbers
    // from 2^1023, and numbers of either sign below 2^-1020.
    holds_kinds(&["whole", "cents", "top", "bottom"]);
}

#[test]
fn a_true_0_over_decimals_is_0() {
    // 30000 pairs of lists of 3 to 6 numbers from 0 to 1, of one decimal and
    // then of two, by steps of 0.05: `zeros.txt` has those over which the doubles' own value is 0.
    let mut state = 0x9e37_79b9_7f4a_7c15_u64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let mut read = 0;
    for (kind, top) in [("tenths", 10), ("hundredths", 20)] {
        let lists: Vec<[Vec<f64>; 2]> = (0..30_000)
            .map(|i| {
                [(); 2].map(|()| {
                    (0..3 + i % 4)
                        .map(|_| (next() % (top + 1)) as f64 / top as f64)
                        .collect()
                })
            })
            .collect();
        for line in include_str!("zeros.txt").lines() {
            let mut fields = line.split(' ');
            if fields.next() != Some(kind) {
                continue;
            }
            let name = fields.next().unwrap();
            for i in fields {
                let [x, y] = &lists[i.parse::<usize>().unwrap()];
                assert_eq!(spread(name, x, y, x[0]), Some(0.0), "{name} {x:?} {y:?}");
                read += 1;
            }
        }
    }
    assert_eq!(read, 3013);
}

#[test]
fn whole_numbers_on_a_line_leave_nothing() {
    // 6000 lines for each size of the xs, to 10^8.
    let mut state = 0x9e37_79b9_7f4a_7c15_u64;
    let mut next = |top: i64| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state % (2 * top as u64 + 1)) as i64 - top
    };
    for power in 1..=8 {
        let top = 10_i64.pow(power);
        for i in 0..6000 {
            let (a, b) = (next(12), next(top));
            let x: Vec<i64> = (0..3 + i % 10).map(|_| next(top)).collect();
            let y: Vec<f64> = x.iter().map(|x| (a * x + b) as f64).collect();
            let x: Vec<f64> = x.iter().map(|&x| x as f64).collect();
            let left = spread("error", &x, &y, 0.0);
            assert!(matches!(left, None | Some(0.0)), "{x:?} {y:?}: {left:?}");
        }
    }
}

#[test]
fn the_bound_of_an_error_is_the_one_worked() {
    // By hand, as the docs of `Held` and `List` have it: 4 u^2 (|a| + |b|) for
    // a sum, 9 u^2 |a b| for a product, and what the operands bring.
    let u2 = power_of_two(-106);
    let held = |value: f64, off: f64| Held {
        value: Pair::new(value),
        off,
    };
    assert_eq!(held(3.0, 0.0).add(held(-5.0, 0.0)).off, 32.0 * u2);
    assert_eq!(held(3.0, 0.0).sub(held(5.0, 0.0)).off, 32.0 * u2);
    assert_eq!(held(3.0, 0.0).mul(held(-5.0, 0.0)).off, 135.0 * u2);
    let (a, b) = (held(3.0, 1024.0 * u2), held(-5.0, 4096.0 * u2));
    assert_eq!(a.add(b).off, (1024.0 + 4096.0 + 32.0) * u2);
    let first_order = (5.0 * 1024.0 + 3.0 * 4096.0 + 135.0) * u2;
    assert_eq!(a.mul(b).off, first_order);
    assert_eq!(held(0.0, 2.0).mul(held(0.0, 3.0)).off, 6.0);
    // The numbers less the first are 0, 1 and -1.5: a sum of -0.5 of sizes 2.5.
    let list = List::new(&[4.0, 5.0, 2.5]).unwrap();
    assert_eq!((list.k, list.sum.0, list.sizes), (0, -0.5, 2.5));
    assert_eq!(list.sum_off(), 3.0 * 4.0 * 2.5 * u2);
    let distance = Pair::new(-4.0);
    assert_eq!(list.held(distance).off, (13.0 * 4.5 + 4.0 * 0.5) * u2);
    assert_eq!(list.held_all(distance).off, (13.0 * 4.5 + 2.0 + 30.0) * u2);
    // At the bound a value is 0.
    assert_eq!(held(2.0, 2.0).or_0().0, 0.0);
    assert_eq!(held(2.0, 1.5).or_0().0, 2.0);
    // For more work it is an exact 0, and any other value keeps its bound.
    assert_eq!(held(2.0, 2.0).or_exact_0().off, 0.0);
    assert_eq!(held(2.0, 1.5).or_exact_0().off, 1.5);
    assert_eq!(held(f64::INFINITY, f64::INFINITY).or_0().0, f64::INFINITY);
}

#[test]
fn a_value_below_the_bound_of_its_error_is_0_and_one_above_it_stays() {
    // The covariance is 2^-52 / 3, beside terms of 2^40 and of 2^50: 2^-92 of
    // them, and 2^-102, where the bound for three numbers is near 2^-100.
    for (middle, want) in [(40, f64::EPSILON / 3.0), (50, 0.0)] {
        let y = [1.0, power_of_two(middle), 1.0 + f64::EPSILON];
        let got = spread("covariance_p", &[0.0, 1.0, 2.0], &y, 0.0);
        assert_eq!(got, Some(want), "2^{middle}");
    }
}

#[test]
fn a_geometric_mean_gives_equal_numbers_back() {
    for x in [5e-324, 1e-310, 2.5, 3.0, 1e300, f64::MAX] {
        for count in [1, 2, 3, 100] {
            assert_eq!(geomean(&vec![x; count]), x, "{x:e} {count} times");
        }
    }
    // The product alone would pass the doubles some 1100 numbers in.
    assert_eq!(geomean(&[1.9; 2000]), 1.9);
    assert_eq!(geomean(&[2.0, 8.0]), 4.0);
    assert_eq!(geomean(&[1.0, 3.0, 9.0]), 3.0);
}

#[test]
fn a_correlation_halfway_between_two_doubles_rounds_to_the_even_one() {
    // specs/0075 ruling M 3: the value is a whole number over 2^54, exactly, by
    // Python's whole numbers. One root of the product of the two spreads, in
    // place of the two roots, gives 0.9940867386727649.
    let x = [
        13_102_749_999_222.0,
        18_984_930_224_819.0,
        12_280_337_735_718.0,
        12_244_007_585_095.0,
        15_444_549_091_868.0,
        7_974_481_867_495.0,
        15_911_355_566_691.0,
        -20_296_777_239_076.0,
        21_544_924_538_982.0,
        -96_231_312_437.0,
        17_476_002_892_192.0,
        -10_021_662_385_332.0,
        96_461_356_933_513.0,
        -109_076_649_690_814.0,
        -6_950_482_038_097.0,
        -84_982_893_769_839.0,
    ];
    let y = [
        888_754_496_067_078.0,
        1_287_740_519_801_531.0,
        832_970_588_348_982.0,
        830_506_328_196_655.0,
        1_047_597_828_390_332.0,
        1_461_383_950_131_318.0,
        1_079_261_132_148_459.0,
        -1_376_722_598_536_324.0,
        540_906_039_874_255.0,
        -6_527_332_933_613.0,
        1_185_390_558_824_608.0,
        -679_765_507_512_468.0,
        6_542_936_763_387_937.0,
        -7_398_627_222_102_286.0,
        -471_448_525_046_953.0,
        -5_764_357_019_039_511.0,
    ];
    assert_eq!(
        spread("correlation", &x, &y, 0.0),
        Some(0.994_086_738_672_765)
    );
}

/// A routine under the powers and logarithms by its name; the second number is
/// the power's, or the periods' of the growth at a rate.
fn powers(name: &str) -> fn(f64, f64) -> f64 {
    match name {
        "exp" => |x, _| exp(x),
        "ln" => |x, _| ln(x),
        "log10" => |x, _| log10(x),
        "log2" => |x, _| log2(x),
        "power" => power,
        "growth" => |rate, periods| Growth::new(rate).at(periods),
        "growth_less" => |rate, periods| Growth::new(rate).less_one(periods),
        "growth_log" => |rate, _| Growth::new(rate).logarithm(),
        other => panic!("{other}"),
    }
}

#[test]
fn the_powers_and_logarithms_give_the_nearest_double() {
    // specs/0076 P1: each at its edges and at ordinary numbers: near 0 and 1,
    // the smallest rates, roots and quotients a hair from the middle of two
    // doubles, both ends of the results, the subnormal ones among them.
    let mut read = 0;
    let mut wrong = Vec::new();
    for line in include_str!("powers.txt").lines() {
        if line.starts_with('#') {
            continue;
        }
        let fields: Vec<&str> = line.split(' ').collect();
        let bits = |i: usize| u64::from_str_radix(fields[i], 16).expect(line);
        let (x, y) = (f64::from_bits(bits(1)), f64::from_bits(bits(2)));
        let got = powers(fields[0])(black_box(x), black_box(y));
        if got.to_bits() != bits(3) {
            let want = f64::from_bits(bits(3));
            wrong.push(format!(
                "{}({x:e}, {y:e}): {got:e}, not {want:e}",
                fields[0]
            ));
        }
        read += 1;
    }
    assert_eq!(read, 1323);
    assert!(wrong.is_empty(), "{}:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn the_reciprocals_nearest_a_middle_are_the_nearest_doubles() {
    // specs/0076 rulings B 2 and C 5: a division of pairs can be off by 13
    // 2^-106 of the quotient, and these are all the numbers whose reciprocal
    // lies nearer the middle of two doubles than that, and some farther.
    // Times powers of 2 up to the subnormal results.
    let mut read = 0;
    for line in include_str!("reciprocals.txt").lines() {
        let Some((x, want)) = line.split_once(' ').filter(|_| !line.starts_with('#')) else {
            continue;
        };
        let x: f64 = x.parse().expect(line);
        let want = f64::from_bits(u64::from_str_radix(want, 16).expect(line));
        assert_eq!(power(black_box(x), -1.0).to_bits(), want.to_bits(), "{x:e}");
        assert_eq!(1.0 / x, want, "{x:e}");
        for k in [-1000, -60, 960, 969, 970, 971] {
            let x = black_box(x * power_of_two(k));
            assert_eq!(power(x, -1.0).to_bits(), (1.0 / x).to_bits(), "{x:e}");
        }
        read += 1;
    }
    assert_eq!(read, 1078);
}

#[test]
fn the_powers_and_logarithms_give_one_checksum() {
    // As `the_precise_routines_give_one_checksum`: 10000 generated inputs a
    // routine, in the two ranges beside it, and the checksum of the doubles
    // nearest the values of 120 digits.
    let sums = [
        (
            "exp",
            [-745.0, 709.0],
            [0.0, 0.0],
            0xfafe_3fd6_ac8b_b75d_u64,
        ),
        ("ln", [0.0, 1000.0], [0.0, 0.0], 0x8edc_70a2_ae2c_7555),
        ("log10", [0.0, 1000.0], [0.0, 0.0], 0xb9b6_f2ad_b16b_eded),
        ("log2", [0.0, 1000.0], [0.0, 0.0], 0x882d_7bc1_9247_85b7),
        (
            "power",
            [0.0, 100.0],
            [-100.0, 100.0],
            0x7178_1bdc_b21c_5f0e,
        ),
        ("growth", [0.0, 0.3], [-480.0, 480.0], 0xaf3b_6122_6eda_fb8a),
        (
            "growth_less",
            [0.0, 0.3],
            [-480.0, 480.0],
            0xea5e_f44c_9687_dc01,
        ),
        ("growth_log", [-1.0, 1.0], [0.0, 0.0], 0xc28f_c6ca_66c8_01a7),
    ];
    let mut wrong = Vec::new();
    for (name, first, second, want) in sums {
        let f = powers(name);
        let mut state = 0x9e37_79b9_7f4a_7c15_u64;
        let mut next = |[low, high]: [f64; 2]| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            low + (state >> 11) as f64 / (1u64 << 53) as f64 * (high - low)
        };
        let mut sum = 0xcbf2_9ce4_8422_2325_u64;
        for _ in 0..10_000 {
            let x = next(first);
            let y = if second == [0.0, 0.0] {
                0.0
            } else {
                next(second)
            };
            sum = (sum ^ f(black_box(x), black_box(y)).to_bits()).wrapping_mul(0x100_0000_01b3);
        }
        if sum != want {
            wrong.push(format!("{name} {sum:016x}"));
        }
    }
    assert!(wrong.is_empty(), "other bits: {}", wrong.join(", "));
}

/// 2^k, k from -1074.
fn two_to(k: i32) -> f64 {
    if k < -1022 {
        f64::from_bits(1 << (k + 1074))
    } else {
        power_of_two(k)
    }
}

#[test]
fn exact_powers_and_logarithms_are_exact() {
    // Whole numbers and their negatives to whole powers a double holds.
    let mut read = 0;
    for base in 2..2000_u64 {
        let mut whole = base;
        for n in 1.. {
            let odd = whole >> whole.trailing_zeros();
            if odd >= 1 << 53 {
                break;
            }
            let (x, n) = (base as f64, f64::from(n));
            assert_eq!(power(x, n), whole as f64, "{base}^{n}");
            let sign = if n % 2.0 == 1.0 { -1.0 } else { 1.0 };
            assert_eq!(power(-x, n), sign * whole as f64, "(-{base})^{n}");
            read += 1;
            match whole.checked_mul(base) {
                Some(next) => whole = next,
                None => break,
            }
        }
    }
    assert_eq!(read, 11_509);
    // The powers of 2, and of the bases that are powers of 2, over every
    // result a double has (specs/0076 ruling A 8); and of their negatives.
    for (base, by) in [
        (2.0, 1),
        (4.0, 2),
        (8.0, 3),
        (1024.0, 10),
        (0.5, -1),
        (0.25, -2),
        (32.0, 5),
    ] {
        for n in -1080..=1080 {
            let k = by * n;
            let want = match k {
                1024.. => f64::INFINITY,
                ..=-1075 => 0.0,
                _ => two_to(k),
            };
            let n = f64::from(n);
            assert_eq!(power(base, n), want, "{base}^{n}");
            let sign = if n % 2.0 == 0.0 { 1.0 } else { -1.0 };
            assert_eq!(power(-base, n), sign * want, "(-{base})^{n}");
        }
    }
    // The middle of 0 and the least double, by a power that is not whole; and
    // a third that is no double, whose power is not a power of 2.
    assert_eq!(power(4.0, -537.5), 0.0);
    assert_eq!(power(4.0, 268.5), two_to(537));
    assert_eq!(power(2.0, 2.5), 5.656_854_249_492_381);
    assert_ne!(power(8.0, 1000.0 / 3.0), two_to(1000));
    for k in -1074..=1023 {
        assert_eq!(log2(two_to(k)), f64::from(k), "2^{k}");
    }
    for k in -307..=308 {
        let ten: f64 = format!("1e{k}").parse().unwrap();
        assert_eq!(log10(ten), f64::from(k), "10^{k}");
        if (0..=22).contains(&k) {
            assert_eq!(power(10.0, f64::from(k)), ten, "10^{k}");
        }
    }
    for i in 1..5000 {
        let (x, square) = (f64::from(i) / 7.0, f64::from(i * i));
        assert_eq!(power(x, 1.0), x);
        assert_eq!(power(x, -1.0), 1.0 / x);
        assert_eq!(power(square, 0.5), f64::from(i));
        let cube = f64::from(i) * square;
        assert_eq!(power(square, 1.5), cube);
    }
    assert_eq!(
        [exp(0.0), ln(1.0), log10(1.0), log2(1.0)],
        [1.0, 0.0, 0.0, 0.0]
    );
    let roots = [
        (8.0, 3.0, 2.0),
        (27.0, 3.0, 3.0),
        (32.0, 5.0, 2.0),
        (81.0, 4.0, 3.0),
    ];
    for (x, root, want) in roots {
        assert_eq!(power(x, 1.0 / root), want, "{x}^(1/{root})");
    }
}

#[test]
fn a_power_of_a_square_on_a_middle_goes_to_the_even_double() {
    // specs/0076 ruling F. Fifth powers of 54 bits are middles when odd; a
    // whole number of 64 bits to a double goes to the even one.
    let (mut middles, mut read) = (0, 0);
    for root in 1500..=1800_u64 {
        let fifth = root.pow(5);
        middles += u32::from(fifth >> 53 == 1 && fifth % 2 == 1);
        let square = (root * root) as f64;
        assert_eq!(power(square, 2.5), fifth as f64, "{square}^2.5");
        assert_eq!(power(square * square, 1.25), fifth as f64, "{root}^5");
        read += 1;
    }
    assert_eq!((middles, read), (115, 301));
    // 243 and 3125 times 2^-1075, middles among the subnormal doubles.
    assert_eq!(power(9.0 * two_to(-430), 2.5).to_bits(), 122);
    assert_eq!(power(25.0 * two_to(-430), 2.5).to_bits(), 1562);
    // The root's square is this number in a double alone, so it is no square; by
    // that root the last bit would be another.
    let x = 2.0 + 1.0 * two_to(-51);
    assert_eq!(x.sqrt() * x.sqrt(), x);
    assert_eq!(power(x, 2.5).to_bits(), 0x4016_a09e_667f_3bd0);
    // Here the root is 1, whose square is exact and is not this number: 1 and
    // 2.5 last bits and a little, so 3 of them.
    assert_eq!(power(1.0 + two_to(-52), 2.5), 1.0 + 3.0 * two_to(-52));
}

#[test]
fn a_negative_base_past_34_keeps_its_sign_and_size() {
    // specs/0076 ruling A 8: whole powers, taken by the logarithm.
    for x in [1.001, 1.5, 3.0, 7.25, 0.3] {
        for n in 35..=200 {
            let n = f64::from(n);
            let sign = if n % 2.0 == 0.0 { 1.0 } else { -1.0 };
            assert_eq!(power(-x, n), sign * power(x, n), "(-{x})^{n}");
            assert_eq!(power(-x, -n), sign * power(x, -n), "(-{x})^-{n}");
        }
    }
    // Every double from 2^53 is even.
    assert_eq!(power(-1.0, 9_007_199_254_740_991.0), -1.0);
    assert_eq!(power(-1.0, 9_007_199_254_740_992.0), 1.0);
    assert!(power(-8.0, 0.5).is_nan());
    assert_eq!([power(0.0, 0.3), power(0.0, -0.3)], [0.0, f64::INFINITY]);
    assert_eq!(
        [power(0.0, 3.0), power(0.0, -3.0), power(3.0, 0.0)],
        [0.0, f64::INFINITY, 1.0]
    );
    // A 0 with a sign is 0 too, and its result has none.
    for (y, want) in [(3.0, 0.0), (2.5, 0.0), (0.3, 0.0), (-3.0, f64::INFINITY)] {
        assert_eq!(power(-0.0, y).to_bits(), want.to_bits(), "(-0)^{y}");
    }
}

#[test]
fn a_power_halfway_goes_to_the_even_double() {
    // Whole powers of 54 bits, their last bit 1: halfway between two doubles.
    // A whole number as a double goes to the even one.
    let mut read = 0;
    let squares = (94_906_267..134_217_728_u64)
        .step_by(33_332)
        .map(|x| (x, 2));
    let powers = (3..200_000_u64)
        .step_by(2)
        .flat_map(|x| (3..=34).map(move |n| (x, n)));
    for (x, n) in squares.chain(powers) {
        let Some(whole) = x.checked_pow(n) else {
            continue;
        };
        if whole % 2 == 1 && whole >> 53 == 1 {
            assert_eq!(power(x as f64, f64::from(n)), whole as f64, "{x}^{n}");
            read += 1;
        }
    }
    assert_eq!(read, 2269);
    // 3^34 is one: the largest power multiplied out is no larger than needed.
    assert_eq!(3_u64.pow(34) >> 53, 1);
}

#[test]
fn a_result_below_the_doubles_is_rounded_once_or_0() {
    // 3^5 and 5^5 are 121.5 and 1562.5 last bits here: to the even one.
    let least = f64::from_bits(1);
    let x = power_of_two(-215);
    assert_eq!(power(3.0 * x, 5.0), 122.0 * least);
    assert_eq!(power(5.0 * x, 5.0), 1562.0 * least);
    assert_eq!(power(7.0 * x, 5.0), 8404.0 * least);
    // The largest is 2^-1022 itself, half a last bit below it.
    assert_eq!(
        rounded(Pair(1.0, -power_of_two(-54)), -1022),
        power_of_two(-1022)
    );
    // A hair to one side of the middle, in the pair's second double.
    for (second, want) in [(-1.0, 2.0), (0.0, 2.0), (1.0, 3.0)] {
        let x = Pair(2.5, second * power_of_two(-60));
        assert_eq!(rounded(x, -1074), want * least, "{second}");
        let x = Pair(3.5, second * power_of_two(-60));
        assert_eq!(
            rounded(x, -1074),
            if second < 0.0 { 3.0 } else { 4.0 } * least
        );
    }
    // At half the least double and below it, 0; a hair above, the least.
    assert_eq!(rounded(Pair(0.5, 0.0), -1074), 0.0);
    assert_eq!(rounded(Pair(0.5, power_of_two(-60)), -1074), least);
    assert_eq!(exp(-745.0), least);
    assert_eq!(exp(-746.0), 0.0);
    assert_eq!(power(10.0, -400.0), 0.0);
}

#[test]
fn the_running_discounts_are_the_ones_worked_alone() {
    // To both ends of the doubles, where the running product stops.
    let mut read = 0;
    for rate in [
        1e-320, 1e-9, 0.0045, 0.07, 0.5, 3.0, 1e300, 1e308, -1e-9, -0.003, -0.4, -0.999, -0.9999999,
    ] {
        let growth = Growth::new(rate);
        let mut discounts = Discounts::new(rate);
        for period in 1..=3000 {
            let alone = growth.at(-f64::from(period));
            assert_eq!(discounts.next(), alone, "{rate} {period}");
            read += u32::from(alone > 0.0 && alone.is_finite());
        }
    }
    assert_eq!(read, 21_911);
}

#[test]
fn the_held_excel_doubles_of_the_moved_functions() {
    // specs/0076 ruling A 8: Excel's answers in the records of Milestones 11
    // and 12 that the crate gives as the same double.
    let mut read = 0;
    let mut wrong = Vec::new();
    for line in include_str!("held.txt").lines() {
        if line.starts_with('#') {
            continue;
        }
        let fields: Vec<&str> = line.split('\t').collect();
        let mut grid = Grid::default();
        for cell in fields[2].split('|').filter(|cell| *cell != "-") {
            let parts: Vec<&str> = cell.splitn(3, ':').collect();
            let value = match parts[2] {
                "TRUE" => Value::Boolean(true),
                "#N/A" => Value::Error(ErrorValue::NA),
                "#DIV/0!" => Value::Error(ErrorValue::Div0),
                text if text.starts_with('"') => Value::Text(text.trim_matches('"').to_string()),
                number => Value::Number(number.parse().expect(line)),
            };
            grid = grid.with(
                "",
                parts[0].parse().expect(line),
                parts[1].parse().expect(line),
                value,
            );
        }
        let want = Value::Number(fields[3].parse().expect(line));
        let got = eval_in(&mut grid, fields[1]);
        if got != Ok(want) {
            wrong.push(format!("{} {}: {got:?}", fields[0], fields[1]));
        }
        read += 1;
    }
    assert_eq!(read, 75);
    assert!(wrong.is_empty(), "{}:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn a_discount_on_the_middle_of_0_and_the_least_double_is_0() {
    // specs/0076, the third check: (1 + rate)^-n = 2^-1075, and one before it.
    for (rate, n) in [
        (1.0, 1075),
        (31.0, 215),
        (33_554_431.0, 43),
        (8_796_093_022_207.0, 25),
    ] {
        let mut discounts = Discounts::new(rate);
        let mut last = [1.0; 2];
        for _ in 0..n {
            last = [last[1], discounts.next()];
        }
        assert_eq!(last, [power(1.0 + rate, f64::from(1 - n)), 0.0], "{rate}");
        assert!(last[0] > 0.0, "{rate}");
    }
}

#[test]
fn what_a_loan_pays_is_the_nearest_double() {
    // The table's numbers are the exact values' nearest doubles.
    let bits = |h: &str| f64::from_bits(u64::from_str_radix(h, 16).expect("16 digits"));
    let mut read = 0;
    for line in include_str!("loans.txt").lines() {
        if line.starts_with('#') {
            continue;
        }
        let row: Vec<f64> = line.split(' ').map(bits).collect();
        let got = paid(row[0], row[1], row[2], row[3], row[4], row[5] == 1.0);
        assert_eq!(got, (row[6], row[7]), "{:?}", &row[..6]);
        read += 1;
    }
    assert_eq!(read, 600);
}

#[test]
fn a_first_periods_interest_on_a_middle_goes_to_the_even_double() {
    // 3 (2^52 + 1) and 5 (2^51 + 1) have 54 bits, the last of them 1.
    for (present, rate, want) in [
        (4_503_599_627_370_497.0, 3.0, 13_510_798_882_111_492.0),
        (2_251_799_813_685_249.0, 5.0, 11_258_999_068_426_244.0),
    ] {
        assert_eq!(paid(rate, 12.0, present, 1.0, 1.0, false).0, want);
    }
}

#[test]
fn what_a_loan_pays_past_the_exponential() {
    // Periods so many that no balance is paid off.
    assert_eq!(paid(0.125, 1e300, 100.0, 1.0, 2.0, false), (25.0, 0.0));
    assert_eq!(paid(0.125, 1e12, 0.5, 1.0, 2.0, false), (0.125, 0.0));
    // The first two payments of such a loan at a rate of 1, 50 each: the first
    // all principal, the second all interest.
    assert_eq!(paid(1.0, 1602.0, 100.0, 1.0, 2.0, true), (50.0, 50.0));
    // 2^1000 / (2^1601 - 1), the exponent of the balance over 1000.
    let (interest, principal) = paid(1.0, 1601.0, power_of_two(1000), 1.0, 1.0, false);
    assert_eq!(
        (interest, principal),
        (power_of_two(1000), power_of_two(-601))
    );
    // A rate below 2^-600 over so many periods that their product is 1:
    // 1E-200 / (e - 1).
    let (interest, principal) = paid(1e-200, 1e200, 1.0, 1.0, 1.0, false);
    assert_eq!(interest, 1e-200);
    assert!((principal / 5.819_767_068_693_265e-201 - 1.0).abs() < 1e-15);
}
