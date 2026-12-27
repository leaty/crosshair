use wayland_client::globals::GlobalListContents;
use wayland_client::protocol::{wl_buffer, wl_compositor, wl_registry, wl_shm, wl_shm_pool, wl_surface};
use wayland_client::{Connection, Dispatch, QueueHandle};
use wayland_protocols_wlr::layer_shell::v1::client::zwlr_layer_shell_v1;
use wayland_protocols_wlr::layer_shell::v1::client::zwlr_layer_surface_v1;

pub struct State {
	pub buffer: wl_buffer::WlBuffer,
	pub surface: wl_surface::WlSurface,
}

impl Dispatch<zwlr_layer_surface_v1::ZwlrLayerSurfaceV1, ()> for State {
	fn event(
		state: &mut Self,
		surface: &zwlr_layer_surface_v1::ZwlrLayerSurfaceV1,
		event: zwlr_layer_surface_v1::Event,
		_data: &(),
		_conn: &Connection,
		_qh: &QueueHandle<Self>,
	) {
		match event {
			zwlr_layer_surface_v1::Event::Configure {
				serial,
				width: _,
				height: _,
			} => {
				surface.ack_configure(serial);
				state.surface.attach(Some(&state.buffer), 0, 0);
				state.surface.commit();
			}
			_ => {}
		}
	}
}

macro_rules! noop {
	($interface:ty, $event_data:ty) => {
		impl Dispatch<$interface, $event_data> for State {
			fn event(
				_: &mut Self,
				_: &$interface,
				_: <$interface as wayland_client::Proxy>::Event,
				_: &$event_data,
				_: &Connection,
				_: &QueueHandle<Self>,
			) {
			}
		}
	};
}

noop!(wl_registry::WlRegistry, GlobalListContents);
noop!(wl_compositor::WlCompositor, ());
noop!(wl_surface::WlSurface, ());
noop!(wl_shm::WlShm, ());
noop!(wl_shm_pool::WlShmPool, ());
noop!(wl_buffer::WlBuffer, ());
noop!(zwlr_layer_shell_v1::ZwlrLayerShellV1, ());
