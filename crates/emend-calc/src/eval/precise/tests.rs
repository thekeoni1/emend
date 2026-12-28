//! Tests of the thirteen routines (`specs/0075`, "Math (P1)", and ruling
//! A 1 and A 9): their results as bits, against values of 90 digits another
//! tool made, on every target the tests run on.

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
