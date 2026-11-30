use crate::{
    bits::BitBuffer,
    encode::{encode, final_bit_stream},
    gf::Gf256,
    grid::{
        Grid,
        pattern::{
            draw_alignment, draw_dark_module, draw_finder, draw_timing, mark_format_areas,
            reserve_areas,
        },
    },
    reed_solomon::error_correction_codewords,
    version::Version,
};

use crate::grid::format::{format_bits, place_format};
use crate::grid::mask::{apply_mask, mask_0};
use crate::grid::placement::{data_positions, place_bits};
use crate::version::Level;

/** QR CONSTANTS */
const QUIET_ZONE: usize = 4;

pub struct Qr {
    pub(crate) dark: Grid,
    pub(crate) reserved: Grid,
    pub(crate) format_area: Grid, // the 30 modules that step 17 fills in

    pub(crate) version: Version,

    format_written: bool, // once true, the debug view stops showing them as `?`
}

impl Qr {
    pub fn new(version: Version) -> Qr {
        Qr {
            dark: Grid::new(version.size()),
            reserved: Grid::new(version.size()),
            format_area: Grid::new(version.size()),
            format_written: false,
            version: version,
        }
    }

    pub fn place_data(&mut self, message: &str) {
        let gf = Gf256::new();
        let data = encode(message);
        let ec = error_correction_codewords(&gf, &data, 20);

        let result = final_bit_stream(&data, &ec);
        let data_positions = data_positions(&self.reserved);

        place_bits(&mut self.dark, &data_positions, &result);
        apply_mask(&mut self.dark, &data_positions, mask_0);
        self.write_format();
    }

    pub fn write_format(&mut self) {
        let format_bits = format_bits(Level::L, 0);

        let mut bb = BitBuffer::new();
        bb.push_bits(u32::from(format_bits), 15);

        place_format(&mut self.dark, bb.bits());
        self.format_written = true;
    }

    pub fn setup(&mut self) {
        draw_finder(&mut self.dark);
        draw_timing(&mut self.dark);
        draw_dark_module(&mut self.dark);

        let centers = self.version.alignment_centres();

        draw_alignment(&mut self.dark, &centers);
        reserve_areas(&mut self.reserved, &centers);

        mark_format_areas(&mut self.format_area);
    }

    pub fn render(&self) {
        render_qr(&self.dark.padded(QUIET_ZONE));
    }

    /// One character per module, in the same format as the files in `checkpoints/`:
    /// `#` dark, `.` light, `?` reserved for format information but not yet written.
    #[cfg(test)]
    pub fn debug_view(&self) -> String {
        let mut out = String::new();
        for row in 0..self.dark.size() {
            for col in 0..self.dark.size() {
                let c = if self.dark.get(row, col) {
                    '#'
                } else if self.format_area.get(row, col) && !self.format_written {
                    '?'
                } else {
                    '.'
                };
                out.push(c);
            }
            out.push('\n');
        }
        return out;
    }

    #[cfg(test)]
    pub fn empty_modules(&self) -> usize {
        return self.reserved.count(false);
    }
}

fn render_module(state: bool) {
    if state {
        print!("  ");
    } else {
        print!("██");
    }
}

fn render_row(states: &Vec<bool>) {
    for state in states {
        render_module(*state);
    }
}

fn render_qr(states: &Grid) {
    render_grid(states);
}

fn render_grid(grid: &Grid) {
    for row in grid.rows() {
        render_row(row);
        println!();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unreserved_is_807_after_setup() {
        let mut qr = Qr::new(Version::new(4));
        qr.setup();
        assert_eq!(qr.empty_modules(), 807);
    }

    #[test]
    fn hi_matches_the_final_checkpoint() {
        let mut qr = Qr::new(Version::new(4));
        qr.setup();
        qr.place_data("hi");
        assert_eq!(qr.debug_view(), include_str!("../checkpoints/17-final.txt"));
    }

    #[test]
    fn hi_has_550_dark_modules() {
        let mut qr = Qr::new(Version::new(4));
        qr.setup();
        qr.place_data("hi");
        let dark = qr.dark.count(true);
        assert_eq!(dark, 550);
    }
}
