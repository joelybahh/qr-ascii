use std::env;

use crate::{
    bits::BitBuffer,
    encode::{encode, final_bit_stream},
    format::{Level, format_bits, place_format},
    gf::Gf256,
    mask::{apply_mask, mask_0},
    placement::{data_positions, place_bits},
    qr::Qr,
    reed_solomon::error_correction_codewords,
};

mod bits;
mod constants;
mod encode;
mod format;
mod gf;
mod mask;
mod placement;
mod qr;
mod reed_solomon;

fn main() {
    let args: Vec<String> = env::args().collect();

    let input: String = String::from(args.get(1).expect("Please provide a first argument"));

    let qr = &mut Qr::new();
    qr.setup();
    qr.place_data(input.as_str());
    qr.render();
}
