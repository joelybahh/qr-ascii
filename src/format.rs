use crate::bits::BitBuffer;

pub enum Level {
    L,
    M,
    Q,
    H,
}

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

// | Row | 32 | 31 | 30 | 29 | 28 | 27 | 26 | 8 | 8 | 8 | 8 | 8 | 8 | 8 | 8 |
// | Col | 8 | 8 | 8 | 8 | 8 | 8 | 8 | 25 | 26 | 27 | 28 | 29 | 30 | 31 | 32 |
const COPY_2: [(usize, usize); 15] = [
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

pub fn place_format(dark: &mut Vec<Vec<bool>>, bits: &[bool]) {
    assert_eq!(bits.len(), 15);

    let part_1 = bits.iter().zip(COPY_1);
    let part_2 = bits.iter().zip(COPY_2);

    for (&value, (row, col)) in part_1 {
        dark[row][col] = value;
    }

    for (&value, (row, col)) in part_2 {
        dark[row][col] = value;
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
        let mut dark = vec![vec![false; 33]; 33];
        let bits = [true; 15];
        place_format(&mut dark, &bits);
        for &(row, col) in COPY_1.iter().chain(COPY_2.iter()) {
            assert!(dark[row][col], "({row}, {col}) not written");
        }
        assert_eq!(dark.iter().flatten().filter(|&&d| d).count(), 30);
    }
}
