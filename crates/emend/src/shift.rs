//! The shift rule's arithmetic on one axis (`specs/0018-rows-and-columns.md`,
//! "The shift rule"), the one copy the write's insertions and deletions and
//! the reference repair both use (`specs/0055-reference-repair-rows-columns.md`,
//! planning ruling B 3). Compiled with the Cargo feature `rowcol` or `refs`.
//!
//! Indices count from 1. An insertion of `count` at `at` moves every index
//! from `at` on by `count`; a deletion removes `at ..= at + count - 1` and
//! moves the indices after them back by `count`. Answers are `u64` and may
//! pass the grid: the caller refuses or clips.

/// What the shift rule does to an interval `[a, b]` on its axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Moved {
    /// Unchanged or moved whole, to these bounds (which may pass the grid).
    Whole(u64, u64),
    /// Grown by an insertion inside it, or cut by a deletion that overlaps
    /// it, to these bounds.
    Changed(u64, u64),
    /// Wholly inside a deletion.
    Gone,
}

/// Where the index `i` goes, `None` when a deletion removes it.
pub(crate) fn index(insert: bool, at: u32, count: u32, i: u32) -> Option<u64> {
    let (i, k, n) = (u64::from(i), u64::from(at), u64::from(count));
    if i < k {
        Some(i)
    } else if insert {
        Some(i + n)
    } else if i < k + n {
        None
    } else {
        Some(i - n)
    }
}

/// What happens to the interval `[a, b]`, `a <= b`, `count` at least 1.
pub(crate) fn interval(insert: bool, at: u32, count: u32, a: u32, b: u32) -> Moved {
    let (a, b) = (u64::from(a), u64::from(b));
    let (k, n) = (u64::from(at), u64::from(count));
    if b < k {
        return Moved::Whole(a, b);
    }
    if insert {
        return if a >= k {
            Moved::Whole(a + n, b + n)
        } else {
            Moved::Changed(a, b + n)
        };
    }
    let last = k + n - 1;
    if a > last {
        Moved::Whole(a - n, b - n)
    } else if a >= k && b <= last {
        Moved::Gone
    } else {
        let start = if a < k { a } else { k };
        let end = if b > last { b - n } else { k - 1 };
        Moved::Changed(start, end)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_index_through_an_insertion_and_a_deletion() {
        // Two inserted at 5.
        assert_eq!(index(true, 5, 2, 4), Some(4));
        assert_eq!(index(true, 5, 2, 5), Some(7));
        assert_eq!(index(true, 5, 2, 1_048_576), Some(1_048_578));
        // Two deleted at 5: 5 and 6 go.
        assert_eq!(index(false, 5, 2, 4), Some(4));
        assert_eq!(index(false, 5, 2, 5), None);
        assert_eq!(index(false, 5, 2, 6), None);
        assert_eq!(index(false, 5, 2, 7), Some(5));
    }

    #[test]
    fn an_interval_through_an_insertion_and_a_deletion() {
        assert_eq!(interval(true, 5, 2, 1, 4), Moved::Whole(1, 4));
        assert_eq!(interval(true, 5, 2, 3, 5), Moved::Changed(3, 7));
        assert_eq!(interval(true, 5, 2, 5, 6), Moved::Whole(7, 8));
        assert_eq!(interval(false, 5, 2, 1, 4), Moved::Whole(1, 4));
        assert_eq!(interval(false, 5, 2, 5, 6), Moved::Gone);
        assert_eq!(interval(false, 5, 2, 3, 5), Moved::Changed(3, 4));
        assert_eq!(interval(false, 5, 2, 3, 9), Moved::Changed(3, 7));
        assert_eq!(interval(false, 5, 2, 6, 9), Moved::Changed(5, 7));
        assert_eq!(interval(false, 5, 2, 7, 9), Moved::Whole(5, 7));
    }
}
