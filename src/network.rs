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

#[derive(Debug, PartialEq, Eq, Copy, Clone, Hash)]
pub enum Location {
    GetStations,
    GetNetworks,
    GetConnectionState,
    Connect,
    Disconnect,
    Scan,
}

impl fmt::Display for Location {
        fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
            let text = match self {
                Self::GetStations => "get stations",
                Self::GetNetworks => "get networks",
                Self::GetConnectionState => "get connection state",
                Self::Connect => "connect",
                Self::Disconnect => "disconnect",
                Self::Scan => "scan",
            };

            write!(f, "{}", text)
        }
}

#[derive(Debug, PartialEq, Eq, Copy, Clone, Hash)]
pub enum Error {
    CommandFailed(Location),
    InvalidUtf8(Location),
    ParsingFailed(Location),
    Thread,
}

pub type Result<T> = std::result::Result<T, Error>;

impl fmt::Display for Error {
        fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
            let text = match self {
                Self::CommandFailed(location) => format!("iwctl failed at {}", location),
                Self::InvalidUtf8(location) => format!("iwctl outputted invalid utf8 at {}", location),
                Self::ParsingFailed(location) => format!("parsing failed at {}", location),
                Self::Thread => "thread error".to_string(),
            };

            write!(f, "{}", text)
        }
}

impl error::Error for Error {}

fn words(s: &str) -> impl Iterator<Item = &str> {
    s.split(' ').filter(|word| !word.is_empty())
}

fn join(strings: Vec<String>, dropped: usize) -> String {
    if strings.is_empty() {
        return String::new();
    }

    let mut s = strings[0].clone();
    for string in strings.iter().take(strings.len() - dropped).skip(1) {
        s += " ";
        s += string;
    }
    s
}

type ResultPool = ThreadPool<Result<CommandOutput>>;

pub fn get_stations(thread_pool: &mut ResultPool) -> Option<usize> {
    use Location::GetStations;

    let mut iwctl = Command::new("iwctl");
    iwctl.args(["device", "list"]);
    thread_pool.spawn(move || {
        let output_bytes = iwctl.output().map_err(|_| Error::CommandFailed(GetStations))?.stdout;
        let output_string = String::from_utf8(output_bytes).map_err(|_| Error::InvalidUtf8(GetStations))?;
        let devices_lines = output_string.lines().skip(4).map(str::to_string);
        let powered_devices_lines = devices_lines.filter(|line| words(line).nth(3) == Some("on"));
        let powered_stations_lines = powered_devices_lines.filter(|line| words(line).nth(5) == Some("station"));
        let powered_stations_options = powered_stations_lines.map(|line| words(&line).nth(1).map(str::to_string));
        let powered_stations = powered_stations_options.collect::<Option<Vec<String>>>().ok_or(Error::ParsingFailed(GetStations))?;
        Ok(CommandOutput::GetStations(powered_stations))
    })
}

pub fn get_networks(station: &str, connection_state: ConnectionState, thread_pool: &mut ResultPool) -> Option<usize> {
    use Location::GetNetworks;

    let mut iwctl = Command::new("iwctl");
    iwctl.args(["station", station, "get-networks"]);
    thread_pool.spawn(move || {
        let output_bytes = iwctl.output().map_err(|_| Error::CommandFailed(GetNetworks))?.stdout;
        let output_string = String::from_utf8(output_bytes).map_err(|_| Error::InvalidUtf8(GetNetworks))?;
        let mut network_lines = output_string.lines().skip(4).filter(|s| !s.is_empty()).map(str::to_string);
        let first_line = network_lines.next().ok_or(Error::ParsingFailed(GetNetworks))?;
        let first_network_option = match connection_state {
            ConnectionState::Connected | ConnectionState::Connecting => join(words(&first_line).skip(3).map(str::to_string).collect(), 2),
            ConnectionState::Disconnected => join(words(&first_line).skip(1).map(str::to_string).collect(), 2),
        };
        let other_network_options = network_lines.map(|line| join(words(&line).map(str::to_string).collect(), 2));
        let network_options = iter::once(first_network_option).chain(other_network_options);
        let networks = network_options.collect::<Vec<String>>();
        Ok(CommandOutput::GetNetworks(networks))
    })
}

pub fn get_connection_state(station: &str, thread_pool: &mut ResultPool) -> Option<usize> {
    use Location::GetConnectionState;

    let mut iwctl = Command::new("iwctl");
    iwctl.args(["station", station, "show"]);
    thread_pool.spawn(move || {
        let output_bytes = iwctl.output().map_err(|_| Error::CommandFailed(GetConnectionState))?.stdout;
        let output_string = String::from_utf8(output_bytes).map_err(|_| Error::InvalidUtf8(GetConnectionState))?;
        let mut output_lines = output_string.lines().skip(4).map(str::to_string);
        output_lines.next();
        let connection_state_line = output_lines.next().ok_or(Error::ParsingFailed(GetConnectionState))?;
        let connection_state = match words(&connection_state_line).nth(1) {
            Some("connected") => ConnectionState::Connected,
            Some("connecting") => ConnectionState::Connecting,
            _ => ConnectionState::Disconnected,
        };
        Ok(CommandOutput::GetConnectionState(connection_state))
    })
}

pub fn connect(station: &str, network: &str, thread_pool: &mut ResultPool) -> Option<usize> {
    use Location::Connect;
    use std::io::Read;

    let mut iwctl = Command::new("iwctl");
    iwctl.args(["station", station, "connect", network]);
    thread_pool.spawn(move || {
        let mut iwctl_handle = iwctl.spawn().map_err(|_| Error::CommandFailed(Connect))?;

        while let Ok(None) = iwctl_handle.try_wait() {
            let stdout = iwctl_handle.stdout.take();
            let mut buf: Vec<u8> = Vec::new();

            let is_empty = stdout.map(move |mut child_stdout| {
                let _ = child_stdout.read_to_end(&mut buf);
                buf.is_empty()
            }).unwrap_or(true);

            if !is_empty {
                
            }
        }

        Ok(CommandOutput::Connect)
    })
}

pub fn disconnect(station: &str, thread_pool: &mut ResultPool) -> Option<usize> {
    use Location::Disconnect;

    let mut iwctl = Command::new("iwctl");
    iwctl.args(["station", station, "disconnect"]);
    thread_pool.spawn(move || {
        iwctl.output().map_err(|_| Error::CommandFailed(Disconnect))?;
        Ok(CommandOutput::Disconnect)
    })
}

pub fn scan(station: &str, thread_pool: &mut ResultPool) -> Option<usize> {
    use Location::Scan;

    let mut iwctl = Command::new("iwctl");
    iwctl.args(["station", station, "scan", "on"]);
    thread_pool.spawn(move || {
        iwctl.output().map_err(|_| Error::CommandFailed(Scan))?;
        Ok(CommandOutput::Scan)
    })
}
