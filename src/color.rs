pub struct Color {
	pub r: u8,
	pub g: u8,
	pub b: u8,
	pub a: u8,
}

pub fn premultiply(channel: u8, alpha: u8) -> u8 {
	(channel as u16 * alpha as u16 / 255) as u8
}
