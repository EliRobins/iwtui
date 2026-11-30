use std::io::{self, Stdout, ErrorKind};

use crate::{
    app::App,
    network::{get_powered_stations, get_networks, get_connected},
};

use crossterm::{
    style::{SetForegroundColor, Color},
    terminal, cursor, ExecutableCommand,
};

pub fn setup_terminal(mut stdout: &Stdout) -> io::Result<()> {
    terminal::enable_raw_mode()?;
    stdout.execute(terminal::EnterAlternateScreen)?;
    stdout.execute(cursor::Hide)?;
    Ok(())
}

pub fn setup_styles(mut stdout: &Stdout) -> io::Result<()> {
    stdout.execute(SetForegroundColor(Color::White))?;
    stdout.execute(terminal::Clear(terminal::ClearType::All))?;
    Ok(())
}

pub fn setup_networks(app: &mut App) -> io::Result<()> {
    app.station = get_powered_stations()
        .map_err(|e| io::Error::new(ErrorKind::Other, e))?
        .into_iter().next();
    match app.station {
        Some(ref station) => {
            app.connected = get_connected(station).map_err(|e| io::Error::new(ErrorKind::Other, e))?;
            app.networks = get_networks(station, app.connected).map_err(|e| io::Error::new(ErrorKind::Other, e))?;
        },
        None => {},
    }
    Ok(())
}

pub struct CleanUp;

impl Drop for CleanUp {
    fn drop(&mut self) {
        let mut stdout = io::stdout();
        stdout.execute(cursor::Show).expect("Failed to show cursor.");
        stdout.execute(terminal::LeaveAlternateScreen).expect("Failed to leave alternate screen.");
        terminal::disable_raw_mode().expect("Failed to disable raw mode.");
    }
}
