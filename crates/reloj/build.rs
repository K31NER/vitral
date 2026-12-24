fn main() {
    println!("cargo:rerun-if-changed=../../assets");
    let mut r = winresource::WindowsResource::new();
    r.set_icon("../../assets/icono.ico");
    r.set_manifest_file("../../assets/vitral.manifest");
    r.set("ProductName", "Vitral").set("FileDescription", "Vitral");
    r.compile().expect("no se pudo poner el icono");
}
