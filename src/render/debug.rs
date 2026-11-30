use crate::{grid::Grid, render::TextRenderer};

pub struct DebugRenderer {
    thick: bool,
}

impl DebugRenderer {
    pub fn new(thick: bool) -> DebugRenderer {
        DebugRenderer { thick }
    }
}

impl TextRenderer for DebugRenderer {
    fn render(&self, grid: &Grid) -> String {
        debug_view(grid, self.thick)
    }
}

/// One character per module, in the same format as the files in `checkpoints/`:
/// `#` dark, `.` light, `?` reserved for format information but not yet written.
pub fn debug_view(grid: &Grid, thick: bool) -> String {
    let mut out = String::new();
    for row in 0..grid.size() {
        for col in 0..grid.size() {
            let c = if grid.get(row, col) {
                if thick { "##" } else { "#" }
            } else {
                if thick { ".." } else { "." }
            };
            out.push_str(c);
        }
        out.push('\n');
    }
    return out;
}
