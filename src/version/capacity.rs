//! Codeword counts for every version and level.
//!
//! Transcribed from Thonky's error correction table:
//! https://www.thonky.com/qr-code-tutorial/error-correction-table
//! A readable copy lives in `reference/capacity-table.md`.

use crate::bits::BitBuffer;

pub struct Capacity {
    pub data_codewords: usize,
    pub ec_per_block: usize,
    pub group1_blocks: usize,
    pub group1_data_per_block: usize,
    pub group2_blocks: usize,
    pub group2_data_per_block: usize,
}

impl Capacity {
    pub fn total_blocks(&self) -> usize {
        self.group1_blocks + self.group2_blocks
    }

    pub fn ec_codewords(&self) -> usize {
        self.ec_per_block * self.total_blocks()
    }

    pub fn total_codewords(&self) -> usize {
        self.data_codewords + self.ec_codewords()
    }

    pub fn max_bits(&self) -> usize {
        self.total_codewords() * 8
    }

    pub fn calc_words_left(&self, buffer: &BitBuffer) -> usize {
        self.data_codewords - buffer.to_bytes().len()
    }
}

/// data codewords, EC per block, group 1 blocks, group 1 data per block,
/// group 2 blocks, group 2 data per block.
const fn cap(
    data: usize,
    ec: usize,
    g1: usize,
    g1_data: usize,
    g2: usize,
    g2_data: usize,
) -> Capacity {
    Capacity {
        data_codewords: data,
        ec_per_block: ec,
        group1_blocks: g1,
        group1_data_per_block: g1_data,
        group2_blocks: g2,
        group2_data_per_block: g2_data,
    }
}

/// Indexed by `version - 1`, then by level in the order L, M, Q, H.
pub const CAPACITY: [[Capacity; 4]; 40] = [
    [
        cap(19, 7, 1, 19, 0, 0),
        cap(16, 10, 1, 16, 0, 0),
        cap(13, 13, 1, 13, 0, 0),
        cap(9, 17, 1, 9, 0, 0),
    ], // 1
    [
        cap(34, 10, 1, 34, 0, 0),
        cap(28, 16, 1, 28, 0, 0),
        cap(22, 22, 1, 22, 0, 0),
        cap(16, 28, 1, 16, 0, 0),
    ], // 2
    [
        cap(55, 15, 1, 55, 0, 0),
        cap(44, 26, 1, 44, 0, 0),
        cap(34, 18, 2, 17, 0, 0),
        cap(26, 22, 2, 13, 0, 0),
    ], // 3
    [
        cap(80, 20, 1, 80, 0, 0),
        cap(64, 18, 2, 32, 0, 0),
        cap(48, 26, 2, 24, 0, 0),
        cap(36, 16, 4, 9, 0, 0),
    ], // 4
    [
        cap(108, 26, 1, 108, 0, 0),
        cap(86, 24, 2, 43, 0, 0),
        cap(62, 18, 2, 15, 2, 16),
        cap(46, 22, 2, 11, 2, 12),
    ], // 5
    [
        cap(136, 18, 2, 68, 0, 0),
        cap(108, 16, 4, 27, 0, 0),
        cap(76, 24, 4, 19, 0, 0),
        cap(60, 28, 4, 15, 0, 0),
    ], // 6
    [
        cap(156, 20, 2, 78, 0, 0),
        cap(124, 18, 4, 31, 0, 0),
        cap(88, 18, 2, 14, 4, 15),
        cap(66, 26, 4, 13, 1, 14),
    ], // 7
    [
        cap(194, 24, 2, 97, 0, 0),
        cap(154, 22, 2, 38, 2, 39),
        cap(110, 22, 4, 18, 2, 19),
        cap(86, 26, 4, 14, 2, 15),
    ], // 8
    [
        cap(232, 30, 2, 116, 0, 0),
        cap(182, 22, 3, 36, 2, 37),
        cap(132, 20, 4, 16, 4, 17),
        cap(100, 24, 4, 12, 4, 13),
    ], // 9
    [
        cap(274, 18, 2, 68, 2, 69),
        cap(216, 26, 4, 43, 1, 44),
        cap(154, 24, 6, 19, 2, 20),
        cap(122, 28, 6, 15, 2, 16),
    ], // 10
    [
        cap(324, 20, 4, 81, 0, 0),
        cap(254, 30, 1, 50, 4, 51),
        cap(180, 28, 4, 22, 4, 23),
        cap(140, 24, 3, 12, 8, 13),
    ], // 11
    [
        cap(370, 24, 2, 92, 2, 93),
        cap(290, 22, 6, 36, 2, 37),
        cap(206, 26, 4, 20, 6, 21),
        cap(158, 28, 7, 14, 4, 15),
    ], // 12
    [
        cap(428, 26, 4, 107, 0, 0),
        cap(334, 22, 8, 37, 1, 38),
        cap(244, 24, 8, 20, 4, 21),
        cap(180, 22, 12, 11, 4, 12),
    ], // 13
    [
        cap(461, 30, 3, 115, 1, 116),
        cap(365, 24, 4, 40, 5, 41),
        cap(261, 20, 11, 16, 5, 17),
        cap(197, 24, 11, 12, 5, 13),
    ], // 14
    [
        cap(523, 22, 5, 87, 1, 88),
        cap(415, 24, 5, 41, 5, 42),
        cap(295, 30, 5, 24, 7, 25),
        cap(223, 24, 11, 12, 7, 13),
    ], // 15
    [
        cap(589, 24, 5, 98, 1, 99),
        cap(453, 28, 7, 45, 3, 46),
        cap(325, 24, 15, 19, 2, 20),
        cap(253, 30, 3, 15, 13, 16),
    ], // 16
    [
        cap(647, 28, 1, 107, 5, 108),
        cap(507, 28, 10, 46, 1, 47),
        cap(367, 28, 1, 22, 15, 23),
        cap(283, 28, 2, 14, 17, 15),
    ], // 17
    [
        cap(721, 30, 5, 120, 1, 121),
        cap(563, 26, 9, 43, 4, 44),
        cap(397, 28, 17, 22, 1, 23),
        cap(313, 28, 2, 14, 19, 15),
    ], // 18
    [
        cap(795, 28, 3, 113, 4, 114),
        cap(627, 26, 3, 44, 11, 45),
        cap(445, 26, 17, 21, 4, 22),
        cap(341, 26, 9, 13, 16, 14),
    ], // 19
    [
        cap(861, 28, 3, 107, 5, 108),
        cap(669, 26, 3, 41, 13, 42),
        cap(485, 30, 15, 24, 5, 25),
        cap(385, 28, 15, 15, 10, 16),
    ], // 20
    [
        cap(932, 28, 4, 116, 4, 117),
        cap(714, 26, 17, 42, 0, 0),
        cap(512, 28, 17, 22, 6, 23),
        cap(406, 30, 19, 16, 6, 17),
    ], // 21
    [
        cap(1006, 28, 2, 111, 7, 112),
        cap(782, 28, 17, 46, 0, 0),
        cap(568, 30, 7, 24, 16, 25),
        cap(442, 24, 34, 13, 0, 0),
    ], // 22
    [
        cap(1094, 30, 4, 121, 5, 122),
        cap(860, 28, 4, 47, 14, 48),
        cap(614, 30, 11, 24, 14, 25),
        cap(464, 30, 16, 15, 14, 16),
    ], // 23
    [
        cap(1174, 30, 6, 117, 4, 118),
        cap(914, 28, 6, 45, 14, 46),
        cap(664, 30, 11, 24, 16, 25),
        cap(514, 30, 30, 16, 2, 17),
    ], // 24
    [
        cap(1276, 26, 8, 106, 4, 107),
        cap(1000, 28, 8, 47, 13, 48),
        cap(718, 30, 7, 24, 22, 25),
        cap(538, 30, 22, 15, 13, 16),
    ], // 25
    [
        cap(1370, 28, 10, 114, 2, 115),
        cap(1062, 28, 19, 46, 4, 47),
        cap(754, 28, 28, 22, 6, 23),
        cap(596, 30, 33, 16, 4, 17),
    ], // 26
    [
        cap(1468, 30, 8, 122, 4, 123),
        cap(1128, 28, 22, 45, 3, 46),
        cap(808, 30, 8, 23, 26, 24),
        cap(628, 30, 12, 15, 28, 16),
    ], // 27
    [
        cap(1531, 30, 3, 117, 10, 118),
        cap(1193, 28, 3, 45, 23, 46),
        cap(871, 30, 4, 24, 31, 25),
        cap(661, 30, 11, 15, 31, 16),
    ], // 28
    [
        cap(1631, 30, 7, 116, 7, 117),
        cap(1267, 28, 21, 45, 7, 46),
        cap(911, 30, 1, 23, 37, 24),
        cap(701, 30, 19, 15, 26, 16),
    ], // 29
    [
        cap(1735, 30, 5, 115, 10, 116),
        cap(1373, 28, 19, 47, 10, 48),
        cap(985, 30, 15, 24, 25, 25),
        cap(745, 30, 23, 15, 25, 16),
    ], // 30
    [
        cap(1843, 30, 13, 115, 3, 116),
        cap(1455, 28, 2, 46, 29, 47),
        cap(1033, 30, 42, 24, 1, 25),
        cap(793, 30, 23, 15, 28, 16),
    ], // 31
    [
        cap(1955, 30, 17, 115, 0, 0),
        cap(1541, 28, 10, 46, 23, 47),
        cap(1115, 30, 10, 24, 35, 25),
        cap(845, 30, 19, 15, 35, 16),
    ], // 32
    [
        cap(2071, 30, 17, 115, 1, 116),
        cap(1631, 28, 14, 46, 21, 47),
        cap(1171, 30, 29, 24, 19, 25),
        cap(901, 30, 11, 15, 46, 16),
    ], // 33
    [
        cap(2191, 30, 13, 115, 6, 116),
        cap(1725, 28, 14, 46, 23, 47),
        cap(1231, 30, 44, 24, 7, 25),
        cap(961, 30, 59, 16, 1, 17),
    ], // 34
    [
        cap(2306, 30, 12, 121, 7, 122),
        cap(1812, 28, 12, 47, 26, 48),
        cap(1286, 30, 39, 24, 14, 25),
        cap(986, 30, 22, 15, 41, 16),
    ], // 35
    [
        cap(2434, 30, 6, 121, 14, 122),
        cap(1914, 28, 6, 47, 34, 48),
        cap(1354, 30, 46, 24, 10, 25),
        cap(1054, 30, 2, 15, 64, 16),
    ], // 36
    [
        cap(2566, 30, 17, 122, 4, 123),
        cap(1992, 28, 29, 46, 14, 47),
        cap(1426, 30, 49, 24, 10, 25),
        cap(1096, 30, 24, 15, 46, 16),
    ], // 37
    [
        cap(2702, 30, 4, 122, 18, 123),
        cap(2102, 28, 13, 46, 32, 47),
        cap(1502, 30, 48, 24, 14, 25),
        cap(1142, 30, 42, 15, 32, 16),
    ], // 38
    [
        cap(2812, 30, 20, 117, 4, 118),
        cap(2216, 28, 40, 47, 7, 48),
        cap(1582, 30, 43, 24, 22, 25),
        cap(1222, 30, 10, 15, 67, 16),
    ], // 39
    [
        cap(2956, 30, 19, 118, 6, 119),
        cap(2334, 28, 18, 47, 31, 48),
        cap(1666, 30, 34, 24, 34, 25),
        cap(1276, 30, 20, 15, 61, 16),
    ], // 40
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_4_level_l_is_80_data_and_20_ec() {
        let c = &CAPACITY[3][0];
        assert_eq!(c.data_codewords, 80);
        assert_eq!(c.ec_codewords(), 20);
        assert_eq!(c.total_codewords(), 100);
    }

    #[test]
    fn block_sizes_add_up_to_the_data_count_in_every_cell() {
        for (i, row) in CAPACITY.iter().enumerate() {
            for (j, c) in row.iter().enumerate() {
                let from_blocks = c.group1_blocks * c.group1_data_per_block
                    + c.group2_blocks * c.group2_data_per_block;
                assert_eq!(
                    from_blocks,
                    c.data_codewords,
                    "version {} level index {}",
                    i + 1,
                    j
                );
            }
        }
    }

    #[test]
    fn every_level_of_a_version_has_the_same_total_codewords() {
        for (i, row) in CAPACITY.iter().enumerate() {
            let total = row[0].total_codewords();
            for c in row {
                assert_eq!(c.total_codewords(), total, "version {}", i + 1);
            }
        }
    }

    #[test]
    fn group_2_blocks_are_one_codeword_longer_than_group_1_when_present() {
        for row in CAPACITY.iter() {
            for c in row {
                if c.group2_blocks > 0 {
                    assert_eq!(c.group2_data_per_block, c.group1_data_per_block + 1);
                }
            }
        }
    }
}
