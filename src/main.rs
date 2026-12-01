use std::env;

use qr::{
    qr::Qr,
    render::{TextRenderer, half_block::HalfBlockRenderer},
    version::Version,
};

fn main() {
    let args: Vec<String> = env::args().collect();

    let input: String = String::from(args.get(1).expect("Please provide a first argument"));

    let mut qr = Qr::new(Version::new(4));
    qr.setup();
    qr.place_data(input.as_str());

    let block_renderer = HalfBlockRenderer::new(4);
    println!("{}", block_renderer.render(&qr.grid()));
}
