pub fn sub(x: u16, y: u16) -> u16 {
    x.checked_sub(y).unwrap_or(0)
}

