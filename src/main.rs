use crosshair::{App, Color, Crosshair};
use std::env::args;

// TODO provide defaults for args, but eh idc
// I didn't wanna "clap" for this tiny thing
fn main() {
	let args: Vec<String> = args().collect();
	let size: usize = args[1].parse().unwrap();
	let color: Vec<u8> = args[2].split(',').map(|v| v.parse().unwrap()).collect();
	let [r, g, b, a]: [u8; 4] = color.try_into().unwrap();

	let mut crosshair = Crosshair::new(size as usize, Color { r, g, b, a });
	crosshair.draw();

	App::new(crosshair).run();
}
