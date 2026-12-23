//! Basic facts about the running app, shown in the status bar and returned by MCP `status`.

use serde::Serialize;
use specta::Type;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "lowercase")]
pub enum BuildProfile {
    Debug,
    Release,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub name: String,
    pub version: String,
    pub profile: BuildProfile,
    pub os: String,
    pub arch: String,
}

impl AppInfo {
    pub fn new(name: impl Into<String>, version: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            version: version.into(),
            profile: if cfg!(debug_assertions) {
                BuildProfile::Debug
            } else {
                BuildProfile::Release
            },
            os: std::env::consts::OS.to_owned(),
            arch: std::env::consts::ARCH.to_owned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_info_reports_build_and_platform() {
        let info = AppInfo::new("PixAlbum", "0.1.0");
        assert_eq!(info.name, "PixAlbum");
        assert_eq!(info.os, std::env::consts::OS);
        assert_eq!(info.profile == BuildProfile::Debug, cfg!(debug_assertions));
        let json = serde_json::to_value(&info).unwrap();
        assert!(json.get("version").is_some() && json.get("arch").is_some());
    }
}
