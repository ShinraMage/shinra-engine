//! Text drawn from a picture. The engine draws quads; a font is a `png` asset
//! laid out as a grid of equal cells in character-code order, and this finds the
//! cell for a character. Text itself is a `txt` asset or a string in the
//! contract, read from the blob heap.

/// Where character `c` is in a grid `cols` wide whose first cell is `first`
/// (32, the space, for the usual ASCII sheet): `(u0, v0, u1, v1)` in `[0, 1]`
/// for a sheet `rows` tall. A character outside the sheet gives the first cell.
#[inline]
pub fn cell(c: u32, first: u32, cols: u32, rows: u32) -> [f32; 4] {
    // A sheet with no cells has one, the first, so nothing divides by zero.
    let (cols, rows) = (if cols == 0 { 1 } else { cols }, if rows == 0 { 1 } else { rows });
    let n = cols * rows;
    let i = if c >= first && c - first < n { c - first } else { 0 };
    let (x, y) = (i % cols, i / cols);
    let (w, h) = (1.0 / cols as f32, 1.0 / rows as f32);
    [x as f32 * w, y as f32 * h, (x + 1) as f32 * w, (y + 1) as f32 * h]
}

/// How many characters of `text` there are and the width in cells of the widest
/// line, so a game can size a box before it draws.
#[inline]
pub fn measure(text: &str) -> (u32, u32) {
    let mut count = 0;
    let (mut line, mut widest) = (0u32, 0u32);
    for ch in text.chars() {
        count += 1;
        if ch == '\n' {
            line = 0;
        } else {
            line += 1;
            if line > widest {
                widest = line;
            }
        }
    }
    (count, widest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_16_by_6_sheet() {
        assert_eq!(cell(32, 32, 16, 6), [0.0, 0.0, 1.0 / 16.0, 1.0 / 6.0]);
        let a = cell('A' as u32, 32, 16, 6); // index 33: column 1, row 2
        assert_eq!(a, [1.0 / 16.0, 2.0 / 6.0, 2.0 / 16.0, 3.0 / 6.0]);
        assert_eq!(cell(0x4e2d, 32, 16, 6), cell(32, 32, 16, 6)); // not on the sheet
    }

    #[test]
    fn measure_lines() {
        assert_eq!(measure("ab\ncde"), (6, 3));
        assert_eq!(measure(""), (0, 0));
    }
}
