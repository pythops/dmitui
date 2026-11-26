use std::io;

use anyhow::Result;
use dmitui::{
    app::App,
    event::{Event, EventHandler},
    handlers::handle_key_events,
    tui::Tui,
};
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();

    if args.iter().any(|arg| arg == "--help" || arg == "-h") {
        println!(
            "{} {}\n\n{}\n\nUSAGE:\n    {} [OPTIONS]\n\nOPTIONS:\n    -h, --help       Print help information\n    -v, --version    Print version information",
            env!("CARGO_PKG_NAME"),
            env!("CARGO_PKG_VERSION"),
            env!("CARGO_PKG_DESCRIPTION"),
            env!("CARGO_PKG_NAME"),
        );
        return Ok(());
    }

    if args.iter().any(|arg| arg == "--version" || arg == "-v") {
        println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
        return Ok(());
    }

    if unsafe { libc::geteuid() } != 0 {
        eprintln!("dmitui must be run as root");
        std::process::exit(1);
    }

    let mut app = App::new()?;

    let backend = CrosstermBackend::new(io::stdout());
    let terminal = Terminal::new(backend)?;
    let events = EventHandler::new(250);
    let mut tui = Tui::new(terminal, events);
    tui.init()?;

    while app.running {
        tui.draw(&mut app)?;
        if let Event::Key(key_event) = tui.events.next()? {
            handle_key_events(key_event, &mut app)?;
        }
    }

    tui.exit()?;

    Ok(())
}
