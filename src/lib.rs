//! Labeled N-dimensional arrays and multi-dimensional datasets.
//!
//! This crate is in its initial release. Its array and dataset APIs are under
//! active development.

#![no_std]

/// Returns the version of this crate.
pub const fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    use super::version;

    #[test]
    fn reports_package_version() {
        assert_eq!(version(), env!("CARGO_PKG_VERSION"));
    }
}
