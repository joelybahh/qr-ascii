pub fn mask_0(row: usize, col: usize) -> bool {
    (row + col) % 2 == 0
}

pub fn apply_mask(
    dark: &mut Vec<Vec<bool>>,
    positions: &[(usize, usize)],
    mask: fn(usize, usize) -> bool,
) {
    for &(row, col) in positions {
        if mask(row, col) {
            dark[row][col] = !dark[row][col]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::placement::data_positions;
    use crate::qr::Qr;

    #[test]
    fn mask_0_is_a_checkerboard() {
        assert!(mask_0(0, 0));
        assert!(!mask_0(0, 1));
        assert!(!mask_0(1, 0));
        assert!(mask_0(1, 1));
    }

    #[test]
    fn only_listed_positions_are_flipped() {
        let mut dark = vec![vec![false; 3]; 3];
        let positions = [(0, 0), (0, 1), (2, 2)];
        apply_mask(&mut dark, &positions, mask_0);

        // (0, 0) and (2, 2) satisfy mask 0 and are listed, so they flip.
        // (0, 1) is listed but the formula says no. (1, 1) satisfies the
        // formula but isn't listed.
        assert_eq!(
            dark,
            vec![
                vec![true, false, false],
                vec![false, false, false],
                vec![false, false, true],
            ]
        );
    }

    #[test]
    fn applying_twice_restores_the_grid() {
        let mut qr = Qr::new();
        qr.setup();
        qr.place_data("hi");
        let before = qr.dark.clone();

        let positions = data_positions(&qr.reserved);
        apply_mask(&mut qr.dark, &positions, mask_0);
        assert_ne!(qr.dark, before);

        apply_mask(&mut qr.dark, &positions, mask_0);
        assert_eq!(qr.dark, before);
    }

    #[test]
    fn function_patterns_are_untouched() {
        let mut qr = Qr::new();
        qr.setup();
        let fixed = qr.dark.clone();

        qr.place_data("hi");

        for row in 0..fixed.len() {
            for col in 0..fixed[row].len() {
                // The format areas are reserved but are written by step 17,
                // so only the patterns drawn in setup have to be unchanged.
                if qr.reserved[row][col] && !qr.format_area[row][col] {
                    assert_eq!(qr.dark[row][col], fixed[row][col], "({row}, {col}) changed");
                }
            }
        }
    }
}
