pub mod format;
pub mod mask;
pub mod pattern;
pub mod placement;

#[derive(Clone)]
pub struct Grid {
    data: Vec<Vec<bool>>,
}

impl PartialEq for Grid {
    fn eq(&self, other: &Self) -> bool {
        self.data.eq(&other.data)
    }
}

impl Grid {
    pub fn new(size: usize) -> Grid {
        Grid {
            data: vec![vec!(false; size); size],
        }
    }

    pub fn padded(&self, border: usize) -> Grid {
        let mut big = Grid::new(self.size() + 2 * border);
        for row in 0..self.size() {
            for col in 0..self.size() {
                big.set(row + border, col + border, self.get(row, col));
            }
        }

        return big;
    }

    pub fn rows(&self) -> std::slice::Iter<'_, Vec<bool>> {
        self.data.iter()
    }

    pub fn get(&self, row: usize, col: usize) -> bool {
        self.data[row][col]
    }

    pub fn set(&mut self, row: usize, col: usize, value: bool) {
        self.data[row][col] = value;
    }

    /// Side length. e.g. return 33 for a 33x33 grid
    pub fn size(&self) -> usize {
        self.data.len()
    }

    pub fn count(&self, value: bool) -> usize {
        self.data.iter().flatten().filter(|&&m| m == value).count()
    }

    pub fn stamp<const H: usize, const W: usize>(
        &mut self,
        pattern: &[[bool; W]; H],
        row: usize,
        col: usize,
    ) {
        for (y, p_row) in pattern.iter().enumerate() {
            for (x, &p_cell) in p_row.iter().enumerate() {
                self.data[row + y][col + x] = p_cell;
            }
        }
    }
}
