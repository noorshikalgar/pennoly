//! Server configuration, read from `PENNOLY_*` environment variables
//! (and a `.env` file during development).

use std::net::SocketAddr;
use std::path::PathBuf;

use anyhow::Context;

#[derive(Debug, Clone)]
pub struct Config {
    /// Folder for the database (`pennoly.db`) and backups.
    pub data_dir: PathBuf,
    pub bind: SocketAddr,
    /// Built web app to serve (`web/build`). When unset only the API is served.
    pub web_dir: Option<PathBuf>,
    /// Mark cookies `Secure`. Turn on when Pennoly is served over HTTPS.
    pub secure_cookies: bool,
}

fn var(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.trim().is_empty())
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        let data_dir = PathBuf::from(var("PENNOLY_DATA_DIR").unwrap_or_else(|| "./data".into()));
        let mut bind: SocketAddr = var("PENNOLY_BIND")
            .unwrap_or_else(|| "0.0.0.0:8787".into())
            .parse()
            .context("PENNOLY_BIND must look like 0.0.0.0:8787")?;
        if let Some(port) = var("PORT").and_then(|p| p.parse().ok()) {
            bind.set_port(port);
        }
        let web_dir = var("PENNOLY_WEB_DIR").map(PathBuf::from);
        let secure_cookies = var("PENNOLY_SECURE_COOKIES").is_some_and(|v| matches!(v.as_str(), "1" | "true" | "yes"));
        Ok(Config { data_dir, bind, web_dir, secure_cookies })
    }
}
