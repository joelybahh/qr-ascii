use crate::grid::Grid;

pub trait TextRenderer {
    fn render(&self, grid: &Grid) -> String;
}

pub trait BinaryRenderer {
    fn render(&self, grid: &Grid) -> Vec<u8>;
}

pub mod block;
pub mod debug;
pub mod half_block;
