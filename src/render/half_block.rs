use crate::{grid::Grid, render::TextRenderer};

pub struct HalfBlockRenderer {
    quiet_zone: usize,
}

impl HalfBlockRenderer {
    pub fn new(quiet_zone: usize) -> HalfBlockRenderer {
        HalfBlockRenderer { quiet_zone }
    }
}

impl TextRenderer for HalfBlockRenderer {
    fn render(&self, grid: &Grid) -> String {
        let grid = grid.padded(self.quiet_zone);
        let rows: Vec<&Vec<bool>> = grid.rows().collect();

        let mut out = String::new();
        for pair in rows.chunks(2) {
            let top = pair[0];
            // An odd number of rows leaves the last line with no bottom row.
            // Treat the missing row as light, the same as the quiet zone.
            let bottom = pair.get(1).copied();

            for col in 0..top.len() {
                let top_dark = top[col];
                let bottom_dark = bottom.map_or(false, |b| b[col]);
                out.push(half_block(top_dark, bottom_dark));
            }
            out.push('\n');
        }
        out
    }
}

/// Pick the character whose *filled* halves are the light modules.
fn half_block(top_dark: bool, bottom_dark: bool) -> char {
    match (top_dark, bottom_dark) {
        (false, false) => '█', // light on both
        (false, true) => '▀',  // light on top, dark below
        (true, false) => '▄',  // light below, dark on top
        (true, true) => ' ',   // dark on both
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_rows_become_one_line() {
        let mut grid = Grid::new(2);
        grid.set(0, 0, true); // dark over light
        grid.set(1, 1, true); // light over dark
        let out = HalfBlockRenderer::new(0).render(&grid);
        assert_eq!(out, "▄▀\n");
    }

    #[test]
    fn odd_row_count_pads_the_last_line_with_light() {
        let grid = Grid::new(3); // all light, 3 rows
        let out = HalfBlockRenderer::new(0).render(&grid);
        assert_eq!(out, "███\n███\n");
    }

    #[test]
    fn version_4_with_quiet_zone_is_41_by_21() {
        let grid = Grid::new(33);
        let out = HalfBlockRenderer::new(4).render(&grid);
        let lines: Vec<&str> = out.lines().collect();
        assert_eq!(lines.len(), 21);
        assert!(lines.iter().all(|l| l.chars().count() == 41));
    }
}
