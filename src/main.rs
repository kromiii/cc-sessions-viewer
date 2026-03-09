mod models;
mod parser;
mod app;
mod ui;
mod today;
pub mod index;
pub mod indexer;

use anyhow::Result;

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() > 1 && args[1] == "today" {
        today::run()
    } else {
        app::run()
    }
}
