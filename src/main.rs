use std::io;

use portui::app::App;

fn main() -> io::Result<()> {
    let mut app = App::new();
    app.run()
}
