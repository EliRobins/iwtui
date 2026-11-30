mod setup;
mod rect;
mod ui;
mod app;
mod network;
mod macros;

use crate::{
    setup::{setup_terminal, setup_styles, setup_networks, CleanUp},
    ui::draw_screen,
    app::{process_keypress, Action, App},
};

use std::io;

use crossterm::event::{self, Event};

fn main() -> io::Result<()> {
    let stdout = io::stdout();
    setup_terminal(&stdout)?;
    setup_styles(&stdout)?;
    let clean_up = CleanUp;

    let mut app = App::new();
    setup_networks(&mut app)?;

    draw_screen(&stdout, &mut app)?;
    loop {
        let event = event::read()?;
        
        match event {
            Event::Key(key_event) => {
                if let Some(action) = process_keypress(key_event.code, &mut app)? {
                    match action {
                        Action::Quit => break,
                        _ => {},
                    };
                }
                draw_screen(&stdout, &mut app)?;
            },
            Event::FocusGained | Event::Resize(_, _) => {
                draw_screen(&stdout, &mut app)?;
            },
            _ => {},
        }
    }

    drop(clean_up);
    Ok(())
}
