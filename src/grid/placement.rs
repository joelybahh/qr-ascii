use crate::grid::Grid;

pub fn route(size: usize) -> Vec<(usize, usize)> {
    let mut result: Vec<(usize, usize)> = vec![];

    // Working in strips, zig-zag up from the bottom right of the QR code.
    // When we get to col 6 we are at the timing patterns, so we nudge by 1 as to not override them
    // Simply checking <= 6 we can subtract one resulting in 32, 30 .. 8, 5, 3, 1
    for strip in 0..size / 2 {
        let rev = (0..=size - 1).rev();
        let normal = 0..=size - 1;

        let mut right_col = size - 1 - (strip * 2); // right column goes 32, 30, 28 ... 8, 6, 4, 2

        // nudge by one to avoid timing patters in the QR code
        if right_col <= 6 {
            right_col = right_col - 1;
        }

        let rows: Vec<usize> = if strip % 2 == 0 {
            rev.collect()
        } else {
            normal.collect()
        };
        for row in rows {
            result.push((row, right_col)); // working in pairs in the same row
            result.push((row, right_col - 1)); // one next to it on the same row
        }
    }

    return result;
}

pub fn data_positions(reserved: &Grid) -> Vec<(usize, usize)> {
    let route = route(reserved.size());

    return route
        .into_iter()
        .filter(|&(row, col)| !reserved.get(row, col))
        .collect();
}

pub fn place_bits(dark: &mut Grid, positions: &[(usize, usize)], bits: &[bool]) {
    assert_eq!(positions.len(), bits.len());
    for (&(row, col), &bit) in positions.iter().zip(bits) {
        dark.set(row, col, bit);
    }
}

// &route()[..6] against known first 6
#[cfg(test)]
mod tests {
    use crate::{
        qr::Qr,
        version::{Level, Version},
    };

    use super::*;

    #[test]
    fn first_6_routes_correct() {
        assert_eq!(
            &route(33)[..6],
            [(32, 32), (32, 31), (31, 32), (31, 31), (30, 32), (30, 31)]
        )
    }

    #[test]
    fn data_positions_eq_807() {
        let mut qr = Qr::new(Version::new(4), Level::L);
        qr.setup();

        let final_positions = data_positions(&qr.reserved);

        assert_eq!(final_positions.len(), 807);
    }
}
