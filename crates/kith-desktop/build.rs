const ICON: &str = "../../assets/kith.ico";

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed={ICON}");
    if std::env::var("CARGO_CFG_TARGET_OS").is_ok_and(|system| system == "windows") {
        winresource::WindowsResource::new()
            .set_icon_with_id(ICON, "1")
            .set("ProductName", "Kith")
            .set("FileDescription", "Kith")
            .compile()
            .expect("windows resources compile");
    }
}
