use std::{
    process::Command,
    error, fmt, iter
};

#[derive(Debug)]
pub enum Error {
    FailedToGetDevices,
    FailedToShowStation,
    FailedToGetNetworks,
    FailedToRunConnect,
    FailedToRunDisconnect,
    InvalidUTF8,
    ParseError,
    InvalidArrayAccess,
}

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
                Self::InvalidArrayAccess => "invalid array access",
            };

            write!(f, "{}", text)
        }
}

impl error::Error for Error {}

fn words(s: &str) -> impl Iterator<Item = &str> {
    s.split(' ').filter(|word| *word != "")
}

pub fn get_powered_stations() -> Result<Vec<String>, Error> {
    let mut iwctl = Command::new("iwctl");
    iwctl.args(["device", "list"]);
    let output_bytes = iwctl.output().map_err(|_| Error::FailedToGetDevices)?.stdout;
    let output_string = String::from_utf8(output_bytes).map_err(|_| Error::InvalidUTF8)?;
    let devices_lines = output_string.lines().skip(4).map(str::to_string);
    let powered_devices_lines = devices_lines.filter(|line| words(&line).skip(3).next() == Some("on"));
    let powered_stations_lines = powered_devices_lines.filter(|line| words(&line).skip(5).next() == Some("station"));
    let powered_stations_options = powered_stations_lines.map(|line| words(&line).skip(1).next().map(str::to_string));
    let powered_stations = powered_stations_options.collect::<Option<Vec<String>>>().ok_or(Error::ParseError)?;
    Ok(powered_stations)
}

pub fn get_networks(station: &str, connected: bool) -> Result<Vec<String>, Error> {
    let mut iwctl = Command::new("iwctl");
    iwctl.args(["station", station, "get-networks"]);
    let output_bytes = iwctl.output().map_err(|_| Error::FailedToGetNetworks)?.stdout;
    let output_string = String::from_utf8(output_bytes).map_err(|_| Error::InvalidUTF8)?;
    let mut network_lines = output_string.lines().skip(4).filter(|s| *s != "").map(str::to_string);
    let first_line = network_lines.next().ok_or(Error::ParseError)?;
    let first_network_option = if connected {
        words(&first_line).skip(3).next()
    } else {
        words(&first_line).skip(1).next()
    }.map(str::to_string);
    let other_network_options = network_lines.map(|line| words(&line).next().map(str::to_string));
    let network_options = iter::once(first_network_option).chain(other_network_options);
    let networks = network_options.collect::<Option<Vec<String>>>().ok_or(Error::ParseError)?;
    Ok(networks)
}

pub fn get_connected(station: &str) -> Result<bool, Error> {
    let mut iwctl = Command::new("iwctl");
    iwctl.args(["station", station, "show"]);
    let output_bytes = iwctl.output().map_err(|_| Error::FailedToShowStation)?.stdout;
    let output_string = String::from_utf8(output_bytes).map_err(|_| Error::InvalidUTF8)?;
    let mut output_lines = output_string.lines().skip(4).map(str::to_string);
    output_lines.next();
    let connected_line = output_lines.next().ok_or(Error::ParseError)?;
    let connected = match words(&connected_line).skip(1).next() {
        Some("connected") | Some("connecting") => {
            true
        },
        _ => false,
    };
    if connected {
        Ok(true)
    } else {
        Ok(false)
    }
}

pub fn connect(station: &str, network: &str) -> Result<(), Error> {
    let mut iwctl = Command::new("iwctl");
    iwctl.args(["station", station, "connect", network]);
    iwctl.output().map_err(|_| Error::FailedToRunConnect)?;
    Ok(())
}

pub fn disconnect(station: &str) -> Result<(), Error> {
    let mut iwctl = Command::new("iwctl");
    iwctl.args(["station", station, "disconnect"]);
    iwctl.output().map_err(|_| Error::FailedToRunDisconnect)?;
    Ok(())
}
