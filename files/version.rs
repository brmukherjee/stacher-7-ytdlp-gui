//! Static build info for Stacher 7 Ytdlp Gui.

pub const BUILD_VERSION: &str  = "v4.5.14";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "3319e030a6bf";
pub const BUILD_TIMESTAMP: u64 = 1789018690;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Stacher 7 Ytdlp Gui", BUILD_VERSION, BUILD_CHANNEL)
}
