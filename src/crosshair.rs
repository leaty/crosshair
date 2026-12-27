use crate::{Color, color};
use memfd::{Memfd, MemfdOptions};
use memmap2::MmapMut;
use std::os::fd::AsFd;
use std::os::fd::BorrowedFd;

pub struct Crosshair {
	mmap: MmapMut,
	memfd: Memfd,
	size: usize,
	pub color: Color,
}

impl Crosshair {
	pub fn new(size: usize, color: Color) -> Self {
		let memfd = MemfdOptions::default().create("crosshair").unwrap();
		memfd.as_file().set_len((size.pow(2) * 4) as u64).unwrap();
		let mmap = unsafe { MmapMut::map_mut(memfd.as_file()).unwrap() };

		Self {
			mmap,
			memfd,
			size,
			color,
		}
	}

	pub fn draw(&mut self) {
		for pixel in self.mmap.chunks_exact_mut(4) {
			pixel[0] = color::premultiply(self.color.b, self.color.a);
			pixel[1] = color::premultiply(self.color.g, self.color.a);
			pixel[2] = color::premultiply(self.color.r, self.color.a);
			pixel[3] = self.color.a;
		}
	}

	pub fn size(&self) -> usize {
		self.size
	}

	pub fn as_fd(&self) -> BorrowedFd<'_> {
		self.memfd.as_file().as_fd()
	}
}
