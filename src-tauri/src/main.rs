mod app;
// Unused until capture and the tray drive it; `expect` fails once they do.
#[cfg_attr(not(test), expect(dead_code))]
mod engine;

fn main() {
    app::run();
}
