use crossterm::event::KeyCode;

use std::io::{self, ErrorKind};

use crate::{
    network::{connect, disconnect, Error},
    setup::{setup_networks},
};

pub fn process_keypress(key_code: KeyCode, app: &mut App) -> io::Result<Option<Action>> {
    Ok(match app.current_menu {
        Menu::Networks => {
            match key_code {
                KeyCode::Char('q') | KeyCode::Esc => Some(Action::Quit),
                KeyCode::Char('k') | KeyCode::Up => {
                    if app.current_row > u16::MIN {
                        if app.current_first_row == app.current_row {
                            app.current_first_row -= 1
                        }
                        app.current_row -= 1;
                    }
                    Some(Action::ScrollUp)
                },
                KeyCode::Char('j') | KeyCode::Down => {
                    if app.current_row < u16::MAX && app.current_row < u16::checked_sub(app.networks.len() as u16, 1).unwrap_or(0) {
                        if app.current_first_row + app.num_visible_rows == app.current_row + 1 {
                            app.current_first_row += 1
                        }
                        app.current_row += 1;
                    }
                    Some(Action::ScrollDown)
                },
                KeyCode::Enter => {
                    match app.station {
                        Some(ref station) => {
                            if !app.connected || app.current_row != 0 { // checking if we're already connected to the highlighted network
                                connect(station, app.networks.get(app.current_row as usize).ok_or(Error::InvalidArrayAccess).map_err(|e| io::Error::new(ErrorKind::Other, e))?).map_err(|e| io::Error::new(ErrorKind::Other, e))?;
                                app.current_row = 0;
                                app.current_first_row = 0;
                            } else {
                                disconnect(station).map_err(|e| io::Error::new(ErrorKind::Other, e))?;
                            }

                            setup_networks(app)?;
                        },
                        None => {},
                    }
                    Some(Action::Select)
                },
                KeyCode::Char('r') => {
                    setup_networks(app)?;
                    Some(Action::Refresh)
                },
                KeyCode::Char('?') => {
                    app.current_menu = Menu::Help;
                    Some(Action::OpenHelp)
                },
                KeyCode::Char('d') => {
                    app.current_menu = Menu::PasswordPrompt(String::new());
                    Some(Action::Select)
                }
                _ => None,
            }
        },
        Menu::Help => {
            match key_code {
                KeyCode::Char('q') | KeyCode::Esc | KeyCode::Char('?') => {
                    app.current_menu = Menu::Networks;
                    Some(Action::CloseHelp)
                }
                _ => None,
            }
        },
        Menu::PasswordPrompt(ref mut password_text) => {
            match key_code {
                KeyCode::Char('q') | KeyCode::Esc => {
                    app.current_menu = Menu::Networks;
                    Some(Action::ClosePassword)
                },
                KeyCode::Char(char) => {
                    password_text.push(char);
                    app.debug = Some(password_text.clone());
                    Some(Action::Type)
                },
                KeyCode::Backspace => {
                    password_text.pop();
                    app.debug = Some(password_text.clone());
                    Some(Action::Delete)
                }
                _ => None,
            }
        },
    })
}

pub enum Action {
    Quit,
    ScrollUp,
    ScrollDown,
    Select,
    Refresh,
    OpenHelp,
    CloseHelp,
    ClosePassword,
    Type,
    Delete,
}

pub enum Menu {
    Networks,
    Help,
    PasswordPrompt(String),
}

pub struct App {
    pub current_row: u16,
    pub current_first_row: u16,
    pub num_visible_rows: u16,
    pub station: Option<String>,
    pub networks: Vec<String>,
    pub connected: bool,
    pub debug: Option<String>,
    pub current_menu: Menu,
}

impl App {
    pub fn new() -> Self {
        Self {
            current_row: 0,
            current_first_row: 0,
            num_visible_rows: 0,
            station: None,
            networks: Vec::new(),
            connected: false,
            debug: None,
            current_menu: Menu::Networks,
        }
    }
}
