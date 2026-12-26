use material_slint_build::{entry_file, library_paths};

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
