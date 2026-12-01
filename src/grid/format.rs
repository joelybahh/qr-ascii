use crate::version::Level;
use crate::{bits::BitBuffer, grid::Grid};

const GENERATOR: [bool; 11] = [
    true, false, true, false, false, true, true, false, true, true, true,
];
const FORMAT_MASK: u32 = 0b101010000010010;

// | Row | 8 | 8 | 8 | 8 | 8 | 8 | 8 | 8 | 7 | 5 | 4 | 3 | 2 | 1 | 0 |
// | Col | 0 | 1 | 2 | 3 | 4 | 5 | 7 | 8 | 8 | 8 | 8 | 8 | 8 | 8 | 8 |
const COPY_1: [(usize, usize); 15] = [
    (8, 0),
    (8, 1),
    (8, 2),
    (8, 3),
    (8, 4),
    (8, 5),
    (8, 7),
    (8, 8),
    (7, 8),
    (5, 8),
    (4, 8),
    (3, 8),
    (2, 8),
    (1, 8),
    (0, 8),
];

fn get_copy_2(size: usize) -> Vec<(usize, usize)> {
    let mut list: Vec<(usize, usize)> = vec![];
    for i in (size - 7..size).rev() {
        list.push((i, 8));
    }

    for i in size - 8..size {
        list.push((8, i))
    }

    return list;
}

pub fn format_bits(level: Level, mask: u8) -> u16 {
    let mut buffer = BitBuffer::new();

    match level {
        Level::L => buffer.push_bits(1, 2),
        Level::M => buffer.push_bits(0, 2),
        Level::Q => buffer.push_bits(3, 2),
        Level::H => buffer.push_bits(2, 2),
    }

    buffer.push_bits(u32::from(mask), 3);

    // push 10 bits for error codes
    buffer.push_bits(0, 10);

    // take a copy of the working buffer
    let mut bits = buffer.bits().to_vec();
    for i in 0..5 {
        if !bits[i] {
            continue;
        }

        for j in 0..GENERATOR.len() {
            bits[i + j] ^= GENERATOR[j]
        }
    }

    let combined_buffer = buffer.to_u32() ^ BitBuffer::from_bools(&bits).to_u32();
    let result = combined_buffer ^ FORMAT_MASK;

    return u16::try_from(result).expect("format bits fit in 15 bits");
}

pub fn place_format(dark: &mut Grid, bits: &[bool], size: usize) {
    assert_eq!(bits.len(), 15);

    let part_1 = bits.iter().zip(COPY_1);
    let part_2 = bits.iter().zip(get_copy_2(size));

    let combined = part_1.chain(part_2);
    for (&value, (row, col)) in combined {
        dark.set(row, col, value);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Level L for every mask, from the cheat sheet table.
    const LEVEL_L_TABLE: [u16; 8] = [
        0b111011111000100,
        0b111001011110011,
        0b111110110101010,
        0b111100010011101,
        0b110011000101111,
        0b110001100011000,
        0b110110001000001,
        0b110100101110110,
    ];

    #[test]
    fn level_l_mask_0_matches_the_step_file() {
        assert_eq!(format_bits(Level::L, 0), 0b111011111000100);
    }

    #[test]
    fn level_l_matches_the_cheat_sheet_for_every_mask() {
        for (mask, &expected) in LEVEL_L_TABLE.iter().enumerate() {
            assert_eq!(format_bits(Level::L, mask as u8), expected, "mask {mask}");
        }
    }

    #[test]
    fn place_format_writes_both_copies() {
        let mut dark = Grid::new(33);
        let bits = [true; 15];
        place_format(&mut dark, &bits, 33);

        for &(row, col) in COPY_1.iter().chain(get_copy_2(33).iter()) {
            assert!(dark.get(row, col), "({row}, {col}) not written");
        }
        assert_eq!(dark.count(true), 30);
    }

    #[test]
    fn copy_2_for_version_4_matches_the_step_17_table() {
        let expected = [
            (32, 8),
            (31, 8),
            (30, 8),
            (29, 8),
            (28, 8),
            (27, 8),
            (26, 8),
            (8, 25),
            (8, 26),
            (8, 27),
            (8, 28),
            (8, 29),
            (8, 30),
            (8, 31),
            (8, 32),
        ];
        assert_eq!(get_copy_2(33), expected);
    }

    #[test]
    fn copy_2_for_version_1_hugs_the_two_far_finders() {
        let positions = get_copy_2(21);
        assert_eq!(positions.len(), 15);
        assert_eq!(positions[0], (20, 8));
        assert_eq!(positions[6], (14, 8));
        assert_eq!(positions[7], (8, 13));
        assert_eq!(positions[14], (8, 20));
    }
}
