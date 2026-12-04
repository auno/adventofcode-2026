use anyhow::{Result, bail};
use std::fmt::Display;

pub fn ensure_ascii<T>(s: T) -> Result<T> where T: AsRef<str> + Display {
    if s.as_ref().is_ascii() {
        Ok(s)
    } else {
        bail!("Non-ascii characters: {s}")
    }
}
