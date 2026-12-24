fn main() {
    let o = slint_build::CompilerConfiguration::new().with_style("fluent-dark".into());
    slint_build::compile_with_config("ui/principal.slint", o).expect("la interfaz no compila");
    println!("cargo:rerun-if-changed=../../assets");
    let mut r = winresource::WindowsResource::new();
    r.set_icon("../../assets/icono.ico");
    r.set_manifest_file("../../assets/vitral.manifest");
    r.set("ProductName", "Vitral").set("FileDescription", "Vitral: panel");
    r.compile().expect("no se pudo poner el icono");
}
