//! The column autofit of `specs/0057-autofit.md`. The Cargo feature
//! `autofit`.
//!
//! Milestone 10 part 4 P1 adds the width table alone: the advance widths of
//! the regular and bold faces of five openly licensed families (ruling C):
//! Carlito (metric-compatible with Calibri), Liberation Sans (with Arial),
//! Liberation Serif (with Times New Roman), Liberation Mono (with Courier
//! New) and DejaVu Sans, printed by `tools/width-table` into
//! `autofit/table.rs`. The measuring, the rendering
//! of a cell's text and the calls come in P2.

// Nothing reads the table until P2's measuring.
#![allow(dead_code)]

mod table;

/// One face's advance widths, in font units.
pub(crate) struct Face {
    /// The face's units per em.
    pub(crate) units_per_em: u16,
    /// The mean advance over the table's characters, rounded to the nearest
    /// unit, a half up.
    pub(crate) mean_advance: u16,
    /// The advance of each character U+0020 to U+007E, then U+00A0 to
    /// U+00FF.
    pub(crate) advances: [u16; 191],
}

/// Carlito's regular face.
pub(crate) const CARLITO_REGULAR: &Face = &table::CARLITO_REGULAR;
/// Carlito's bold face.
pub(crate) const CARLITO_BOLD: &Face = &table::CARLITO_BOLD;
/// Liberation Sans's regular face.
pub(crate) const LIBERATION_SANS_REGULAR: &Face = &table::LIBERATION_SANS_REGULAR;
/// Liberation Sans's bold face.
pub(crate) const LIBERATION_SANS_BOLD: &Face = &table::LIBERATION_SANS_BOLD;
/// Liberation Serif's regular face.
pub(crate) const LIBERATION_SERIF_REGULAR: &Face = &table::LIBERATION_SERIF_REGULAR;
/// Liberation Serif's bold face.
pub(crate) const LIBERATION_SERIF_BOLD: &Face = &table::LIBERATION_SERIF_BOLD;
/// Liberation Mono's regular face.
pub(crate) const LIBERATION_MONO_REGULAR: &Face = &table::LIBERATION_MONO_REGULAR;
/// Liberation Mono's bold face.
pub(crate) const LIBERATION_MONO_BOLD: &Face = &table::LIBERATION_MONO_BOLD;
/// DejaVu Sans's regular face (its subfamily is named Book).
pub(crate) const DEJAVU_SANS_REGULAR: &Face = &table::DEJAVU_SANS_REGULAR;
/// DejaVu Sans's bold face.
pub(crate) const DEJAVU_SANS_BOLD: &Face = &table::DEJAVU_SANS_BOLD;

#[cfg(test)]
mod tests {
    use super::*;

    const FACES: [&Face; 10] = [
        CARLITO_REGULAR,
        CARLITO_BOLD,
        LIBERATION_SANS_REGULAR,
        LIBERATION_SANS_BOLD,
        LIBERATION_SERIF_REGULAR,
        LIBERATION_SERIF_BOLD,
        LIBERATION_MONO_REGULAR,
        LIBERATION_MONO_BOLD,
        DEJAVU_SANS_REGULAR,
        DEJAVU_SANS_BOLD,
    ];

    #[test]
    fn every_face_has_units_and_no_zero_advance() {
        for face in FACES {
            assert!(face.units_per_em > 0);
            assert!(face.advances.iter().all(|&a| a > 0));
            let sum: u32 = face.advances.iter().map(|&a| u32::from(a)).sum();
            let mean = (2 * sum + 191) / (2 * 191);
            assert_eq!(u32::from(face.mean_advance), mean);
        }
    }

    #[test]
    fn the_monospace_faces_give_every_character_one_advance() {
        for face in [LIBERATION_MONO_REGULAR, LIBERATION_MONO_BOLD] {
            assert!(face.advances.iter().all(|&a| a == face.advances[0]));
            assert_eq!(face.mean_advance, face.advances[0]);
        }
    }

    #[test]
    fn the_digits_of_every_face_share_one_advance() {
        for face in FACES {
            let digits = &face.advances[(0x30 - 0x20)..=(0x39 - 0x20)];
            assert!(digits.iter().all(|&a| a == digits[0]));
        }
    }
}
