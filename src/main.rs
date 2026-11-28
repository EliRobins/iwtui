mod rect;

use crate::rect::{BorderStyle, Padding, Rect};

use std::{
    io::{self, Stdout, Write},
    time::Duration,
};

#[allow(unused_imports)]
use crossterm::{
    style::{self, Stylize, SetBackgroundColor, SetForegroundColor, Color},
    event::{self, poll, Event, KeyCode, KeyModifiers},
    terminal, cursor, ExecutableCommand, QueueableCommand,
};

const POLL_RATE: u64 = 16; // in milliseconds

fn setup_terminal(mut stdout: &Stdout) -> io::Result<()> {
    terminal::enable_raw_mode()?;
    stdout.execute(terminal::EnterAlternateScreen)?;
    stdout.execute(cursor::Hide)?;
    Ok(())
}

fn set_styles(mut stdout: &Stdout) -> io::Result<()> {
    stdout.execute(SetForegroundColor(Color::Rgb {
        r: 255,
        g: 255,
        b: 255,
    }))?;
    stdout.execute(terminal::Clear(terminal::ClearType::All))?;
    Ok(())
}

fn cleanup_terminal(mut stdout: &Stdout) -> io::Result<()> {
    stdout.execute(cursor::Show)?;
    stdout.execute(terminal::LeaveAlternateScreen)?;
    terminal::disable_raw_mode()?;
    Ok(())
}

fn process_keypress(key_code: KeyCode) -> Option<Action> {
    match key_code {
        KeyCode::Char('q') | KeyCode::Esc => Some(Action::Quit),
        KeyCode::Up => Some(Action::ToggleState),
        _ => None,
    }
}

fn draw_screen(mut stdout: &Stdout, state: &bool) -> io::Result<()> {
    stdout.execute(terminal::Clear(terminal::ClearType::All))?;

    if *state {
        let plain_rect = Rect::new(1, 1, 12, 4, Padding::Split(1, 0), BorderStyle::Plain);
        plain_rect.draw_border(stdout)?;
        plain_rect.draw_text(stdout, "Hello, world!", 0, 0, Some(Color::Rgb { r: 255, g: 255, b: 255}), None)?;
        let rounded_rect = Rect::new(13, 1, 20, 7, Padding::Split(1, 0), BorderStyle::Rounded);
        rounded_rect.highlight_row(stdout, 0, Color::Blue)?;
        rounded_rect.draw_text(stdout, "Hello, world!", 0, 0, Some(Color::Rgb { r: 255, g: 255, b: 255}), Some(Color::Blue))?;
        rounded_rect.draw_border(stdout)?;

        let side_rect = Rect::new(90, 1, 50, 30, Padding::Split(1, 0), BorderStyle::Rounded);
        side_rect.draw_border(stdout)?;
    }

    stdout.flush()?;

    Ok(())
}

enum Action {
    Quit,
    ToggleState,
}

fn main() -> io::Result<()> {
    let mut stdout = io::stdout();
    setup_terminal(&stdout)?;
    set_styles(&stdout)?;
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

    cleanup_terminal(&stdout)?;
    Ok(())
}
