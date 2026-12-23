//! Where Claude Code finds PixAlbum: on/off, port and token, kept in `mcp.json` in the app config
//! folder (not in `settings.json`, which the UI saves whole).

use std::fs;
use std::io;
use std::path::Path;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct McpConfig {
    /// Let Claude Code connect. On by default; the server only listens on 127.0.0.1.
    pub enabled: bool,
    /// Chosen at random on first start and kept, so the command added to Claude Code keeps
    /// working. 0 = not chosen yet.
    pub port: u16,
    /// What Claude Code sends as `Authorization: Bearer <token>`. Empty = not made yet.
    pub token: String,
}

impl Default for McpConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            port: 0,
            token: String::new(),
        }
    }
}

impl McpConfig {
    /// A missing or unreadable file gives the defaults, never an error.
    pub fn load(file: &Path) -> Self {
        let Ok(bytes) = fs::read(file) else {
            return Self::default();
        };
        let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&bytes);
        serde_json::from_slice(bytes).unwrap_or_else(|err| {
            tracing::warn!(%err, "mcp.json is unreadable; using the defaults");
            Self::default()
        })
    }

    /// Writes the file (write, then rename, so a crash never leaves half a file).
    pub fn save(&self, file: &Path) -> io::Result<()> {
        if let Some(parent) = file.parent() {
            fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_vec_pretty(self).map_err(io::Error::other)?;
        let tmp = file.with_extension("json.tmp");
        fs::write(&tmp, json)?;
        fs::rename(&tmp, file)
    }

    /// Makes a token when there is none. True when the config changed.
    pub fn ensure_token(&mut self) -> bool {
        if self.token.len() >= 32 {
            return false;
        }
        self.token = new_token();
        true
    }
}

/// 32 random bytes from the operating system, as 64 hex digits.
pub fn new_token() -> String {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).expect("the operating system's random source is unavailable");
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// The server's address.
pub fn url(port: u16) -> String {
    format!("http://127.0.0.1:{port}/mcp")
}

/// The command that adds PixAlbum to Claude Code, for every folder (`--scope user`).
pub fn connect_command(port: u16, token: &str) -> String {
    format!(
        "claude mcp add --transport http --scope user pixalbum {} --header \"Authorization: Bearer {token}\"",
        url(port)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_round_trip_and_tokens() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("config").join("mcp.json");
        let mut config = McpConfig::load(&file);
        assert_eq!(config, McpConfig::default());
        assert!(config.enabled, "on by default");

        assert!(config.ensure_token());
        assert_eq!(config.token.len(), 64);
        assert!(config.token.bytes().all(|b| b.is_ascii_hexdigit()));
        assert!(!config.ensure_token(), "a token is kept");
        assert_ne!(new_token(), config.token);

        config.port = 41234;
        config.save(&file).unwrap();
        assert_eq!(McpConfig::load(&file), config);

        fs::write(&file, "\u{feff}{\"port\": 5}").unwrap();
        let partial = McpConfig::load(&file);
        assert_eq!((partial.enabled, partial.port), (true, 5));
        fs::write(&file, "not json").unwrap();
        assert_eq!(McpConfig::load(&file), McpConfig::default());
    }

    #[test]
    fn command_names_the_url_and_token() {
        assert_eq!(
            connect_command(41234, "abc"),
            "claude mcp add --transport http --scope user pixalbum http://127.0.0.1:41234/mcp \
             --header \"Authorization: Bearer abc\""
        );
    }
}
