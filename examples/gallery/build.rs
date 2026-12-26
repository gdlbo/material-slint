fn main() {
    println!("cargo:rerun-if-changed=ui");
    let config = material_slint_build::configure(slint_build::CompilerConfiguration::new());
    slint_build::compile_with_config("ui/app.slint", config).expect("gallery slint build failed");
}
