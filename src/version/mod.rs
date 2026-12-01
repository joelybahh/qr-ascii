use crate::{
    encode::Mode,
    version::{
        alignment::ALIGNMENT_POSITIONS,
        capacity::{CAPACITY, Capacity},
    },
};

pub struct Version(u8);

#[repr(usize)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Level {
    L = 0,
    M = 1,
    Q = 2,
    H = 3,
}

impl Version {
    pub fn new(n: u8) -> Version {
        assert!((1..=40).contains(&n), "version must be 1 to 40");
        Version(n)
    }

    pub fn number(&self) -> u8 {
        self.0
    }

    pub fn size(&self) -> usize {
        4 * usize::from(self.0) + 17
    }

    pub fn dark_module_row(&self) -> usize {
        self.size() - 8
    }

    fn alignment_positions(&self) -> &'static [usize] {
        ALIGNMENT_POSITIONS[usize::from(self.0) - 1]
    }

    pub fn remainder_bits(&self) -> usize {
        return match self.0 {
            1 => 0,
            2..=6 => 7,
            7..=13 => 0,
            14..=20 => 3,
            21..=27 => 4,
            28..=34 => 3,
            35..=40 => 0,
            _ => unreachable!(),
        };
    }

    pub fn char_count_bits(&self, mode: Mode) -> usize {
        return match self.0 {
            1..=9 => match mode {
                Mode::Numeric => 10,
                Mode::Alphanumeric => 9,
                Mode::Byte => 8,
                Mode::Kanji => 8,
            },
            10..=26 => match mode {
                Mode::Numeric => 12,
                Mode::Alphanumeric => 11,
                Mode::Byte => 16,
                Mode::Kanji => 16,
            },
            27..=40 => match mode {
                Mode::Numeric => 14,
                Mode::Alphanumeric => 13,
                Mode::Byte => 16,
                Mode::Kanji => 12,
            },
            _ => unreachable!(),
        };
    }

    pub fn alignment_centres(&self) -> Vec<(usize, usize)> {
        let positions = self.alignment_positions();

        let (Some(&first), Some(&last)) = (positions.first(), positions.last()) else {
            return vec![];
        };

        let mut result: Vec<(usize, usize)> = vec![];

        for &row in positions {
            for &col in positions {
                let pos = (row, col);

                let top_left = (first, first);
                let top_right = (first, last);
                let bottom_left = (last, first);

                if pos == top_left || pos == top_right || pos == bottom_left {
                    continue;
                }
                result.push((row, col));
            }
        }

        result
    }

    pub fn capacity(&self, level: Level) -> &'static Capacity {
        return &CAPACITY[usize::from(self.0 - 1)][level as usize];
    }
}

mod alignment;
mod capacity;
