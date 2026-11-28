mod setup;
mod rect;
mod ui;

use crate::{
    setup::{setup_terminal, set_styles, CleanUp},
    ui::draw_screen,
};

use std::{
    time::Duration,
    io,
};

use crossterm::event::{self, poll, Event, KeyCode};

const POLL_RATE: u64 = 16; // in milliseconds

fn process_keypress(key_code: KeyCode) -> Option<Action> {
    match key_code {
        KeyCode::Char('q') | KeyCode::Esc => Some(Action::Quit),
        KeyCode::Up => Some(Action::ToggleState),
        _ => None,
    }
}

enum Action {
    Quit,
    ToggleState,
}

fn main() -> io::Result<()> {
    let stdout = io::stdout();
    setup_terminal(&stdout)?;
    set_styles(&stdout)?;
    let clean_up = CleanUp;
    let mut state = false;

    loop {
        if poll(Duration::from_millis(POLL_RATE))? {
            let event = event::read()?;
            
            match event {
                Event::Key(key_event) => {
                    if let Some(action) = process_keypress(key_event.code) {
                        match action {
                            Action::Quit => break,
                            Action::ToggleState => state = !state,
                        };
                    }
                },
                Event::Mouse(_mouse_event) => {},
                Event::Resize(_width, _height) => {},
                _ => {},
            }
        } else {

        };

        draw_screen(&stdout, &state)?;
    }

    drop(clean_up);
    Ok(())
}
