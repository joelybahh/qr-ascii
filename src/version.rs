use crate::encode::Mode;

pub struct Version(u8);

pub enum Level {
    L,
    M,
    Q,
    H,
}

const ALIGNMENT_POSITIONS: [&[usize]; 40] = [
    &[],                             // 1
    &[6, 18],                        // 2
    &[6, 22],                        // 3
    &[6, 26],                        // 4
    &[6, 30],                        // 5
    &[6, 34],                        // 6
    &[6, 22, 38],                    // 7
    &[6, 24, 42],                    // 8
    &[6, 26, 46],                    // 9
    &[6, 28, 50],                    // 10
    &[6, 30, 54],                    // 11
    &[6, 32, 58],                    // 12
    &[6, 34, 62],                    // 13
    &[6, 26, 46, 66],                // 14
    &[6, 26, 48, 70],                // 15
    &[6, 26, 50, 74],                // 16
    &[6, 30, 54, 78],                // 17
    &[6, 30, 56, 82],                // 18
    &[6, 30, 58, 86],                // 19
    &[6, 34, 62, 90],                // 20
    &[6, 28, 50, 72, 94],            // 21
    &[6, 26, 50, 74, 98],            // 22
    &[6, 30, 54, 78, 102],           // 23
    &[6, 28, 54, 80, 106],           // 24
    &[6, 32, 58, 84, 110],           // 25
    &[6, 30, 58, 86, 114],           // 26
    &[6, 34, 62, 90, 118],           // 27
    &[6, 26, 50, 74, 98, 122],       // 28
    &[6, 30, 54, 78, 102, 126],      // 29
    &[6, 26, 52, 78, 104, 130],      // 30
    &[6, 30, 56, 82, 108, 134],      // 31
    &[6, 34, 60, 86, 112, 138],      // 32
    &[6, 30, 58, 86, 114, 142],      // 33
    &[6, 34, 62, 90, 118, 146],      // 34
    &[6, 30, 54, 78, 102, 126, 150], // 35
    &[6, 24, 50, 76, 102, 128, 154], // 36
    &[6, 28, 54, 80, 106, 132, 158], // 37
    &[6, 32, 58, 84, 110, 136, 162], // 38
    &[6, 26, 54, 82, 110, 138, 166], // 39
    &[6, 30, 58, 86, 114, 142, 170], // 40
];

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
}
