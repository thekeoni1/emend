//! Tests of the thirteen routines (`specs/0075`, "Math (P1)", and ruling
//! A 1 and A 9): their results as bits, against values of 90 digits another
//! tool made, on every target the tests run on; and of the functions of
//! spread over lists of numbers (rulings K 1 and K 2), the same way.

use super::*;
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
