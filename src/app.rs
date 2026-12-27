use crate::Crosshair;
use crate::State;

use wayland_client::globals::registry_queue_init;
use wayland_client::protocol::{wl_compositor, wl_shm};
use wayland_client::{Connection, EventQueue};
use wayland_protocols_wlr::layer_shell::v1::client::{
	zwlr_layer_shell_v1, zwlr_layer_shell_v1::Layer, zwlr_layer_surface_v1::Anchor,
};

pub struct App {
	state: State,
	events: EventQueue<State>,
}

impl App {
	pub fn new(crosshair: Crosshair) -> Self {
		let size = crosshair.size() as u32;
		let stride = size * 4;

		// Connect and register necessary globals (TODO move)
		let connection = Connection::connect_to_env().unwrap();
		let (globals, events) = registry_queue_init::<State>(&connection).unwrap();
		let compositor = globals
			.bind::<wl_compositor::WlCompositor, _, _>(&events.handle(), 1..=5, ())
			.unwrap();
		let shell = globals
			.bind::<zwlr_layer_shell_v1::ZwlrLayerShellV1, _, _>(&events.handle(), 1..=5, ())
			.unwrap();
		let shm = globals
			.bind::<wl_shm::WlShm, _, _>(&events.handle(), 1..=3, ())
			.unwrap();

		// Initialize layer surface (TODO move)
		let surface = compositor.create_surface(&events.handle(), ());
		let layer = shell.get_layer_surface(&surface, None, Layer::Overlay, "crosshair".into(), &events.handle(), ());
		layer.set_anchor(Anchor::Top | Anchor::Bottom | Anchor::Left | Anchor::Right);
		layer.set_size(size, size);
		layer.set_exclusive_zone(-1);
		surface.commit();

		// Create pool and buffer (TODO move)
		let pool = shm.create_pool(crosshair.as_fd(), (stride * size) as i32, &events.handle(), ());
		let buffer = pool.create_buffer(
			0,
			size as i32,
			size as i32,
			stride as i32,
			wl_shm::Format::Argb8888,
			&events.handle(),
			(),
		);

		Self {
			state: State { buffer, surface },
			events,
		}
	}

	pub fn run(mut self) {
		self.events.roundtrip(&mut self.state).unwrap();

		loop {
			self.events.blocking_dispatch(&mut self.state).unwrap();
		}
	}
}
