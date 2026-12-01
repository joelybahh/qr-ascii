use crate::{
    bits::BitBuffer,
    encode::{Mode, encode, final_bit_stream},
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

pub struct Qr {
    pub(crate) dark: Grid,
    pub(crate) reserved: Grid,
    pub(crate) format_area: Grid, // the 30 modules that step 17 fills in

    pub(crate) version: Version,
    pub(crate) level: Level,

    format_written: bool, // once true, the debug view stops showing them as `?`
}

impl Qr {
    pub fn new(version: Version, level: Level) -> Qr {
        Qr {
            dark: Grid::new(version.size()),
            reserved: Grid::new(version.size()),
            format_area: Grid::new(version.size()),
            format_written: false,
            version: version,
            level: level,
        }
    }

    pub fn grid(&self) -> &Grid {
        &self.dark
    }

    pub fn place_data(&mut self, message: &str) {
        let gf = Gf256::new();
        let data = encode(message, Mode::Byte, &self.version, self.level);

        let ec = error_correction_codewords(
            &gf,
            &data,
            self.version.capacity(self.level).ec_codewords(),
        );

        let result = final_bit_stream(&data, &ec, self.version.remainder_bits());
        let data_positions = data_positions(&self.reserved);

        place_bits(&mut self.dark, &data_positions, &result);
        apply_mask(&mut self.dark, &data_positions, mask_0);
        self.write_format();
    }

    pub fn write_format(&mut self) {
        let format_bits = format_bits(self.level, 0);

        let mut bb = BitBuffer::new();
        bb.push_bits(u32::from(format_bits), 15);

        place_format(&mut self.dark, bb.bits(), self.version.size());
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

    #[cfg(test)]
    pub fn empty_modules(&self) -> usize {
        return self.reserved.count(false);
    }
}

#[cfg(test)]
mod tests {
    use crate::render::{TextRenderer, debug::DebugRenderer};

    use super::*;

    #[test]
    fn unreserved_is_807_after_setup() {
        let mut qr = Qr::new(Version::new(4), Level::L);
        qr.setup();
        assert_eq!(qr.empty_modules(), 807);
    }

    #[test]
    fn hi_matches_the_final_checkpoint() {
        let mut qr = Qr::new(Version::new(4), Level::L);
        qr.setup();
        qr.place_data("hi");

        let debug_renderer = DebugRenderer::new(false);
        let debug_view = debug_renderer.render(&qr.dark);

        assert_eq!(debug_view, include_str!("../checkpoints/17-final.txt"));
    }

    #[test]
    fn hi_has_550_dark_modules() {
        let mut qr = Qr::new(Version::new(4), Level::L);
        qr.setup();
        qr.place_data("hi");
        let dark = qr.dark.count(true);
        assert_eq!(dark, 550);
    }

    /// Every (version, level) cell with a single block. These are the ones
    /// that work before B4 splits the data into blocks.
    fn single_block_cells() -> Vec<(u8, Level)> {
        let mut cells = vec![];
        for v in 1..=6 {
            for level in [Level::L, Level::M, Level::Q, Level::H] {
                if Version::new(v).capacity(level).total_blocks() == 1 {
                    cells.push((v, level));
                }
            }
        }
        cells
    }

    #[test]
    fn single_block_cells_are_the_expected_twelve() {
        let cells = single_block_cells();
        assert_eq!(cells.len(), 12);
        assert!(cells.contains(&(5, Level::L)));
        assert!(cells.contains(&(2, Level::H)));
        assert!(!cells.contains(&(3, Level::H)));
    }

    #[test]
    fn every_single_block_cell_builds_hi() {
        for (v, level) in single_block_cells() {
            let mut qr = Qr::new(Version::new(v), level);
            qr.setup();
            qr.place_data("hi");
            assert_eq!(qr.dark.size(), Version::new(v).size(), "version {v}");
        }
    }

    #[test]
    fn data_slots_match_the_capacity_table_for_versions_1_to_6() {
        // Versions 7 and up also reserve version info, which is B5.
        for v in 1..=6 {
            let version = Version::new(v);
            let expected =
                version.capacity(Level::L).total_codewords() * 8 + version.remainder_bits();

            let mut qr = Qr::new(Version::new(v), Level::L);
            qr.setup();
            assert_eq!(qr.empty_modules(), expected, "version {v}");
        }
    }
}
