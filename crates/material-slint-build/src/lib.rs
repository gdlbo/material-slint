use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Returns the absolute path to `material-slint`'s `ui/` directory.
pub fn ui_dir() -> PathBuf {
    let raw = Path::new(env!("CARGO_MANIFEST_DIR")).join("../material-slint/ui");
    raw.canonicalize().unwrap_or(raw)
}

/// Returns the absolute path to `material-slint`'s `ui/index.slint` entry file.
pub fn entry_file() -> PathBuf {
    ui_dir().join("index.slint")
}

/// Returns a `library_paths` map registering `@material` for `slint-build`.
pub fn library_paths() -> HashMap<String, PathBuf> {
    let mut paths = HashMap::new();
    paths.insert("material".to_string(), entry_file());
    paths
}

/// Registers `@material` on a `slint_build::CompilerConfiguration` and emits
/// `cargo:rerun-if-changed` for the library UI directory.
pub fn configure(config: slint_build::CompilerConfiguration) -> slint_build::CompilerConfiguration {
    let dir = ui_dir();
    println!("cargo:rerun-if-changed={}", dir.display());
    config.with_library_paths(library_paths())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ui_dir_contains_index_slint() {
        let entry = entry_file();
        assert!(
            entry.exists(),
            "expected index.slint at {}",
            entry.display()
        );
    }

    #[test]
    fn library_paths_registers_material() {
        let paths = library_paths();
        assert_eq!(paths.get("material"), Some(&entry_file()));
    }
}
