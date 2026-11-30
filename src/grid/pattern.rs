use crate::grid::Grid;

/** FINDER CONSTANTS */
const FINDER_W: usize = 7;
const FINDER_RES_W: usize = 8;
const PDP_1: [bool; 7] = [true; 7];
const PDP_2: [bool; 7] = [true, false, false, false, false, false, true];
const PDP_3: [bool; 7] = [true, false, true, true, true, false, true];

const FINDER: [[bool; 7]; 7] = [PDP_1, PDP_2, PDP_3, PDP_3, PDP_3, PDP_2, PDP_1];
const FINDER_RES: [[bool; 8]; 8] = [[true; 8]; 8];

/** ALIGNMENT CONSTANTS */
const ADP_1: [bool; 5] = [true; 5];
const ADP_2: [bool; 5] = [true, false, false, false, true];
const ADP_3: [bool; 5] = [true, false, true, false, true];

const ALIGNMENT: [[bool; 5]; 5] = [ADP_1, ADP_2, ADP_3, ADP_2, ADP_1];
const ALIGNMENT_W: usize = 5;
const ALIGNMENT_RES: [[bool; 5]; 5] = [[true; 5]; 5];

/** DARK MODULE CONSTANTS */
const DARK_MODULE_COL: usize = FINDER_RES_W; // 8

pub fn draw_finder(qr: &mut Grid) {
    qr.stamp(&FINDER, 0, 0);
    qr.stamp(&FINDER, qr.size() - FINDER_W, 0);
    qr.stamp(&FINDER, 0, qr.size() - FINDER_W);
}

pub fn draw_alignment(qr: &mut Grid, alignment_centers: &[(usize, usize)]) {
    for &(row, col) in alignment_centers {
        qr.stamp(&ALIGNMENT, row - ALIGNMENT_W / 2, col - ALIGNMENT_W / 2);
    }
}

pub fn draw_timing(qr: &mut Grid) {
    let fixed = FINDER_W - 1; // timing starts 6 across or 6 down.

    // for every number between 8 -> 24 (This is the index start/finish for the loop)
    for i in FINDER_RES_W..(qr.size() - FINDER_RES_W) {
        let dark = i % 2 == 0;
        qr.set(fixed, i, dark); // horizontal
        qr.set(i, fixed, dark); // vertical
    }
}

pub fn draw_dark_module(qr: &mut Grid) {
    let row = qr.size() - 8;

    qr.set(row, DARK_MODULE_COL, true);
}

/// The 30 modules the format information goes into. Same positions as the
/// last two loops of `reserve_areas`, kept separately so the debug view can
/// tell them apart from other reserved modules.
pub fn mark_format_areas(format_area: &mut Grid) {
    let fixed = FINDER_RES_W;
    for i in 0..=DARK_MODULE_COL {
        format_area.set(i, fixed, true);
        format_area.set(fixed, i, true);
    }
    let row = format_area.size() - 8;
    for i in row..=format_area.size() - 1 {
        format_area.set(i, fixed, true);
        format_area.set(fixed, i, true);
    }
}

pub fn reserve_areas(reserved: &mut Grid, alignment_centers: &[(usize, usize)]) {
    // reserve finder
    reserved.stamp(&FINDER_RES, 0, 0);
    reserved.stamp(&FINDER_RES, reserved.size() - FINDER_RES_W, 0);
    reserved.stamp(&FINDER_RES, 0, reserved.size() - FINDER_RES_W);

    for &(row, col) in alignment_centers {
        reserved.stamp(&ALIGNMENT_RES, row - ALIGNMENT_W / 2, col - ALIGNMENT_W / 2);
    }
    // reserve timing
    let fixed = FINDER_W - 1;
    for i in FINDER_RES_W..(reserved.size() - FINDER_RES_W) {
        reserved.set(fixed, i, true); // horizontal
        reserved.set(i, fixed, true); // vertical
    }

    let row = reserved.size() - 8;
    // reserve dark module
    reserved.set(row, DARK_MODULE_COL, true);

    // reserve format info
    // first loop mirror trick
    let fixed = FINDER_RES_W;
    for i in 0..=DARK_MODULE_COL {
        reserved.set(i, fixed, true);
        reserved.set(fixed, i, true);
    }
    // second loop
    for i in row..=reserved.size() - 1 {
        reserved.set(i, fixed, true);
        reserved.set(fixed, i, true);
    }
}
