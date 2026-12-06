mod setup;
mod rect;
mod ui;
mod app;
mod network;
mod thread_pool;
mod command_manager;

use crate::{
    setup::{setup_terminal, setup_styles, setup_networks, CleanUp},
    ui::draw_screen,
    app::{process_keypress, App},
};

use std::{
    time::Duration,
    io::{self, ErrorKind},
};

use crossterm::event::{self, poll, Event};

const POLL_RATE: u64 = 16;

fn main() -> io::Result<()> {
    let stdout = io::stdout();
    setup_terminal(&stdout)?;
    setup_styles(&stdout)?;
    let mut clean_up = CleanUp::new();

    let mut app = App::new();
    setup_networks(&mut app.command_manager);

    draw_screen(&stdout, &mut app)?;
    loop {
        if app.command_manager.handle_finished_threads(&mut app.row_data, &mut app.thread_rows, &mut app.debug, &mut clean_up).map_err(|e| io::Error::new(ErrorKind::Other, e))? {
            draw_screen(&stdout, &mut app)?;
        }

        if poll(Duration::from_millis(POLL_RATE))? {
            let event = event::read()?;
            
            match event {
                Event::Key(key_event) => {
                    let should_quit = process_keypress(key_event.code, &mut app);
                    if should_quit { break; }
                    draw_screen(&stdout, &mut app)?;
                },
                Event::FocusGained | Event::Resize(_, _) => {
                    draw_screen(&stdout, &mut app)?;
                },
                _ => {},
            }
        }
    }

    drop(clean_up);
    Ok(())
}
