use std::env;

use qr::{
    qr::Qr,
    render::{TextRenderer, block::BlockRenderer, debug::DebugRenderer},
    version::Version,
};

fn main() {
    let args: Vec<String> = env::args().collect();

    let input: String = String::from(args.get(1).expect("Please provide a first argument"));

    let mut qr = Qr::new(Version::new(4));
    qr.setup();
    qr.place_data(input.as_str());

    let block_renderer = BlockRenderer::new(4);
    let debug_renderer = DebugRenderer::new(true);
    println!("{}", block_renderer.render(&qr.grid()));
    println!("{}", debug_renderer.render(&qr.grid()));
}
