use std::{
    process::Command,
    error, fmt, iter,
};

use crate::{
    thread_pool::ThreadPool,
    command_manager::CommandOutput,
};

#[derive(Debug, PartialEq, Eq, Copy, Clone)]
pub enum ConnectionState {
    Connected,
    Connecting,
    Disconnected,
}

impl fmt::Display for ConnectionState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", match self {
            Self::Connected => "connected",
            Self::Connecting => "connecting",
            Self::Disconnected => "disconnected",
        })
    }
}

#[derive(Debug, PartialEq, Eq, Copy, Clone)]
pub enum Error {
    FailedToGetDevices,
    FailedToShowStation,
    FailedToGetNetworks,
    FailedToRunConnect,
    FailedToRunDisconnect,
    InvalidUTF8,
    ParseError,
    ThreadError,
}

pub type Result<T> = std::result::Result<T, Error>;

impl fmt::Display for Error {
        fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
            let text = match self {
                Self::FailedToGetDevices => "failed to get devices",
                Self::FailedToShowStation => "failed to show station",
                Self::FailedToGetNetworks => "failed to get networks",
                Self::FailedToRunConnect => "failed to run the connect command",
                Self::FailedToRunDisconnect => "failed to run the disconnect command",
                Self::InvalidUTF8 => "iwctl outputted invalid utf8",
                Self::ParseError => "unable to parse iwctl output",
                Self::ThreadError => "thread error",
            };

            write!(f, "{}", text)
        }
}

impl error::Error for Error {}

fn words(s: &str) -> impl Iterator<Item = &str> {
    s.split(' ').filter(|word| *word != "")
}

fn join<'a>(strings: Vec<String>, dropped: usize) -> String {
    if strings.len() == 0 {
        return String::new();
    }
    let mut s = strings[0].clone();
    for i in 1 .. strings.len() - dropped {
        s += " ";
        s += &strings[i];
    }
    s
}

type ResultPool = ThreadPool<Result<CommandOutput>>;

pub fn get_stations(thread_pool: &mut ResultPool) -> Option<usize> {
    let mut iwctl = Command::new("iwctl");
    iwctl.args(["device", "list"]);
    let id = thread_pool.spawn(move || {
        let output_bytes = iwctl.output().map_err(|_| Error::FailedToGetDevices)?.stdout;
        let output_string = String::from_utf8(output_bytes).map_err(|_| Error::InvalidUTF8)?;
        let devices_lines = output_string.lines().skip(4).map(str::to_string);
        let powered_devices_lines = devices_lines.filter(|line| words(&line).skip(3).next() == Some("on"));
        let powered_stations_lines = powered_devices_lines.filter(|line| words(&line).skip(5).next() == Some("station"));
        let powered_stations_options = powered_stations_lines.map(|line| words(&line).skip(1).next().map(str::to_string));
        let powered_stations = powered_stations_options.collect::<Option<Vec<String>>>().ok_or(Error::ParseError)?;
        Ok(CommandOutput::GetStations(powered_stations))
    });
    id
}

pub fn get_networks(station: &str, connection_state: ConnectionState, thread_pool: &mut ResultPool) -> Option<usize> {
    let mut iwctl = Command::new("iwctl");
    iwctl.args(["station", station, "get-networks"]);
    let id = thread_pool.spawn(move || {
        let output_bytes = iwctl.output().map_err(|_| Error::FailedToGetNetworks)?.stdout;
        let output_string = String::from_utf8(output_bytes).map_err(|_| Error::InvalidUTF8)?;
        let mut network_lines = output_string.lines().skip(4).filter(|s| *s != "").map(str::to_string);
        let first_line = network_lines.next().ok_or(Error::ParseError)?;
        let first_network_option = match connection_state {
            ConnectionState::Connected | ConnectionState::Connecting => join(words(&first_line).skip(3).map(str::to_string).collect(), 2),
            ConnectionState::Disconnected => join(words(&first_line).skip(1).map(str::to_string).collect(), 2),
        };
        let other_network_options = network_lines.map(|line| join(words(&line).map(str::to_string).collect(), 2));
        let network_options = iter::once(first_network_option).chain(other_network_options);
        let networks = network_options.collect::<Vec<String>>();
        Ok(CommandOutput::GetNetworks(networks))
    });
    id
}

pub fn get_connection_state(station: &str, thread_pool: &mut ResultPool) -> Option<usize> {
    let mut iwctl = Command::new("iwctl");
    iwctl.args(["station", station, "show"]);
    let id = thread_pool.spawn(move || {
        let output_bytes = iwctl.output().map_err(|_| Error::FailedToShowStation)?.stdout;
        let output_string = String::from_utf8(output_bytes).map_err(|_| Error::InvalidUTF8)?;
        let mut output_lines = output_string.lines().skip(4).map(str::to_string);
        output_lines.next();
        let connection_state_line = output_lines.next().ok_or(Error::ParseError)?;
        let connection_state = match words(&connection_state_line).skip(1).next() {
            Some("connected") => ConnectionState::Connected,
            Some("connecting") => ConnectionState::Connecting,
            _ => ConnectionState::Disconnected,
        };
        Ok(CommandOutput::GetConnectionState(connection_state))
    });
    id
}

pub fn connect(station: &str, network: &str, thread_pool: &mut ResultPool) -> Option<usize> {
    let mut iwctl = Command::new("iwctl");
    iwctl.args(["station", station, "connect", network]);
    let id = thread_pool.spawn(move || {
        iwctl.output().map_err(|_| Error::FailedToRunConnect)?;
        Ok(CommandOutput::Connect)
    });
    id
}

pub fn disconnect(station: &str, thread_pool: &mut ResultPool) -> Option<usize> {
    let mut iwctl = Command::new("iwctl");
    iwctl.args(["station", station, "disconnect"]);
    let id = thread_pool.spawn(move || {
        iwctl.output().map_err(|_| Error::FailedToRunDisconnect)?;
        Ok(CommandOutput::Disconnect)
    });
    id
}

pub fn scan(station: &str, thread_pool: &mut ResultPool) -> Option<usize> {
    let mut iwctl = Command::new("iwctl");
    iwctl.args(["station", station, "scan", "on"]);
    let id = thread_pool.spawn(move || {
        iwctl.output().map_err(|_| Error::FailedToRunDisconnect)?;
        Ok(CommandOutput::Scan)
    });
    id
}
