//! Version metadata for this `active_model_rs` crate.

/// Full version string declared by the package manifest.
pub const STRING: &str = env!("CARGO_PKG_VERSION");
/// Major version component.
pub const MAJOR: u64 = parse_component(env!("CARGO_PKG_VERSION_MAJOR"));
/// Minor version component.
pub const MINOR: u64 = parse_component(env!("CARGO_PKG_VERSION_MINOR"));
/// Patch version component (`TINY` in Rails terminology).
pub const TINY: u64 = parse_component(env!("CARGO_PKG_VERSION_PATCH"));
/// Prerelease suffix, or an empty string for a stable release.
pub const PRE: &str = env!("CARGO_PKG_VERSION_PRE");

const fn parse_component(value: &str) -> u64 {
    let bytes = value.as_bytes();
    let mut index = 0;
    let mut parsed = 0_u64;
    while index < bytes.len() {
        let digit = bytes[index] - b'0';
        parsed = parsed * 10 + digit as u64;
        index += 1;
    }
    parsed
}
