use wayland_client::Connection;

use smithay_client_toolkit::reexports::{
    calloop::EventLoop, calloop_wayland_source::WaylandSource,
};

struct State {}

impl State {
    fn new() -> Self {
        Self {}
    }
}

fn main() {
    let connection = Connection::connect_to_env()
        .expect("Failed to establish connection with the wayland server");
    let event_queue = connection.new_event_queue::<State>();

    let mut event_loop = EventLoop::<State>::try_new().expect("Failed to initialize event loop");
    let handle = event_loop.handle();

    WaylandSource::new(connection, event_queue)
        .insert(handle)
        .expect("wayland source");

    let mut app = State::new();

    while event_loop.dispatch(None, &mut app).is_ok() {}
}
