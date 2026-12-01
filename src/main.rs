use std::env;

use qr::{
    qr::Qr,
    render::{TextRenderer, half_block::HalfBlockRenderer},
    version::{Level, Version},
};

fn main() {
    let args: Vec<String> = env::args().collect();

    let input: String = String::from(args.get(1).expect("Please provide a first argument"));
    let version: u8 = args[2].parse().expect("version must be a number");
    let ec_level = args[3].as_str();
    let level = match ec_level {
        "L" => Level::L,
        "M" => Level::M,
        "Q" => Level::Q,
        "H" => Level::H,
        _ => unreachable!(),
    };

    let mut qr = Qr::new(Version::new(version), level);
    qr.setup();
    qr.place_data(input.as_str());

    let block_renderer = HalfBlockRenderer::new(4);
    println!("{}", block_renderer.render(&qr.grid()));
}
