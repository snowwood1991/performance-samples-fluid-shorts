//! Static build info for Performance Samples Fluid Shorts.

pub const BUILD_VERSION: &str  = "v4.6.16";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "c77e6a431782";
pub const BUILD_TIMESTAMP: u64 = 1712888590;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Performance Samples Fluid Shorts", BUILD_VERSION, BUILD_CHANNEL)
}
