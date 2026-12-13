//! Static build info for Qiagen Clc Genomics Workbench.

pub const BUILD_VERSION: &str  = "v2.1.13";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "41dd85672a6d";
pub const BUILD_TIMESTAMP: u64 = 1722542927;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Qiagen Clc Genomics Workbench", BUILD_VERSION, BUILD_CHANNEL)
}
