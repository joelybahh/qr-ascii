use std::env;

use qr::{qr::Qr, version::Version};

fn main() {
    let args: Vec<String> = env::args().collect();

    let input: String = String::from(args.get(1).expect("Please provide a first argument"));

    let qr = &mut Qr::new(Version::new(4));
    qr.setup();
    qr.place_data(input.as_str());
    qr.render();
}
