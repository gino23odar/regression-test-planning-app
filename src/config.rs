use std::{env, io, net::SocketAddr, path::PathBuf};

#[derive(Debug, Clone)]
pub struct Config {
    pub addr: SocketAddr,
    pub db_path: PathBuf,
}

impl Config {
    pub fn from_env() -> io::Result<Self> {
        let addr = read_setting("TESTPILOT_ADDR", "127.0.0.1:8080")?;
        let db_path = read_setting("TESTPILOT_DB", "data/testpilot.db")?;
        Self::parse(&addr, &db_path)
    }

    pub fn parse(addr: &str, db_path: &str) -> io::Result<Self> {
        let addr = addr.parse().map_err(|err| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("Invalid TESTPILOT_ADDR: {err}"),
            )
        })?;
        if db_path.trim().is_empty() || db_path == ":memory:" {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "TESTPILOT_DB must identify a persistent database file",
            ));
        }
        Ok(Self {
            addr,
            db_path: PathBuf::from(db_path),
        })
    }
}

fn read_setting(name: &str, default: &str) -> io::Result<String> {
    match env::var(name) {
        Ok(value) => Ok(value),
        Err(env::VarError::NotPresent) => Ok(default.to_owned()),
        Err(err) => Err(io::Error::new(io::ErrorKind::InvalidInput, err)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_valid_settings() {
        let config = Config::parse("127.0.0.1:8080", "data/example.db").unwrap();
        assert_eq!(config.addr.port(), 8080);
        assert_eq!(config.db_path, PathBuf::from("data/example.db"));
    }

    #[test]
    fn rejects_invalid_address() {
        assert!(Config::parse("invalid", "data/example.db").is_err());
    }

    #[test]
    fn rejects_empty_or_in_memory_database() {
        assert!(Config::parse("127.0.0.1:8080", " ").is_err());
        assert!(Config::parse("127.0.0.1:8080", ":memory:").is_err());
    }
}
