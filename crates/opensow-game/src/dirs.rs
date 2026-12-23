//! The port's per-user folders, resolved for the game crate. A test build never resolves to the player's: each test thread gets
//! its own folder under the system temp folder and the environment overrides are ignored.

use std::path::PathBuf;

#[cfg(not(test))]
pub use opensow_formats::launcher::data_dir;

#[cfg(test)]
pub fn data_dir() -> PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    thread_local!(static DIR: PathBuf = std::env::temp_dir().join(format!("opensow-test-data-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed))));
    DIR.with(Clone::clone)
}

/// The folder an environment variable puts in place of the default one.
pub fn from_env(name: &str) -> Option<PathBuf> {
    std::env::var_os(name).filter(|_| !cfg!(test)).map(PathBuf::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_test_resolves_saves_and_maps_to_its_temp_folder() {
        let game = opensow_formats::GameDir::new("no-install".into());
        assert!(data_dir().starts_with(std::env::temp_dir()));
        for dir in [crate::saveui::Store::locate(&game).write, crate::custom_maps::dir()] {
            assert!(dir.starts_with(data_dir()), "{dir:?}");
        }
    }
}
