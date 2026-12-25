//! Gives the Windows program its icon.
fn main() {
    println!("cargo:rerun-if-changed=../../assets/icon/sufet.ico");
    #[cfg(windows)]
    winresource::WindowsResource::new()
        .set_icon("../../assets/icon/sufet.ico")
        .set("ProductName", "Sufet: Cities of the Purple Dye")
        .set("FileDescription", "Sufet")
        .set("LegalCopyright", "MIT licence")
        .compile()
        .expect("the Windows resources");
}
