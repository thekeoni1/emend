#![allow(dead_code)]
mod p;
// The mean of n doubles that is exactly halfway between two: whole numbers in i128 (u128 to f64 goes to the even double).
fn main() {
    let mut s = 11u64; let mut next = || { s ^= s << 13; s ^= s >> 7; s ^= s << 17; s };
    let (mut mids, mut bad, mut wide) = (0, 0, 0);
    for i in 0..400000 {
        let n = 2 + (next() % 40) as usize;
        // numbers m 2^t, the mean an odd whole number of 54 bits
        let mean = (1i128 << 53) + 1 + 2 * i128::from(next() % (1 << 52));
        let mut v: Vec<i128> = (1..n).map(|_| { let t = if i % 2 == 0 { 1 } else { next() % 12 }; (i128::from(next() >> 11) << t) >> 0 }).collect();
        let last = mean * n as i128 - v.iter().sum::<i128>();
        let odd = last.unsigned_abs() >> last.trailing_zeros(); if last == 0 || odd >> 53 != 0 { continue }
        v.push(last); let f: Vec<f64> = v.iter().map(|&x| x as f64).collect();
        if f.iter().zip(&v).any(|(a, b)| *a as i128 != *b) { continue }
        mids += 1; let got = p::plain_mean(&f); if got != mean as f64 { bad += 1; if bad < 4 { println!("{n}: {got} want {}", mean as f64) } }
        // the same with a small pair of numbers that cancel, so that the sum has more bits than a pair
        let mut g = f.clone(); g.extend([f64::exp2(-60.0), -f64::exp2(-60.0)]); let m2 = v.iter().sum::<i128>(); let k = (n + 2) as i128; if m2 % k == 0 { wide += 1; if p::plain_mean(&g) != (m2 / k) as f64 { println!("cancel {:?}", g) } }
    }
    println!("means on a middle {mids}, not even {bad}; other {wide}");
}
