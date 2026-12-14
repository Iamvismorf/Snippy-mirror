use wayland_client::Connection;

struct Snippy {}

impl Snippy {
    fn new() -> Self {
        Self {}
    }
}

fn main() {
    let connection = Connection::connect_to_env()
        .expect("Failed to establish connection with the wayland server");

    let app = Snippy::new();
}
