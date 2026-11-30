use crate::{grid::Grid, render::TextRenderer};

pub struct BlockRenderer {
    quiet_zone: usize,
}

impl BlockRenderer {
    pub fn new(quiet_zone: usize) -> BlockRenderer {
        BlockRenderer { quiet_zone }
    }
}

impl TextRenderer for BlockRenderer {
    fn render(&self, grid: &Grid) -> String {
        let final_grid = grid.padded(self.quiet_zone);
        return render_grid(&final_grid);
    }
}

fn render_module(state: bool) -> &'static str {
    if state { "  " } else { "██" }
}

fn render_row(states: &Vec<bool>) -> String {
    let mut row = String::new();
    for state in states {
        row.push_str(render_module(*state));
    }
    return row;
}

fn render_grid(grid: &Grid) -> String {
    let mut result = String::new();
    for row in grid.rows() {
        result.push_str(render_row(row).as_str());
        result.push_str("\n");
    }
    return result;
}
