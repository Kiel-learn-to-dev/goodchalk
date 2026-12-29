//! Gắn biểu tượng viên phấn (assets/phan.ico, số 1) vào file .exe.
fn main() {
    println!("cargo:rerun-if-changed=assets/phan.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") { return; }
    let mut r = winresource::WindowsResource::new(); r.set_icon_with_id("assets/phan.ico", "1").set("ProductName", "Bảng phấn").set("FileDescription", "Bảng phấn");
    if !cfg!(windows) { r.set_toolkit_path("/usr/bin").set_windres_path("x86_64-w64-mingw32-windres").set_ar_path("x86_64-w64-mingw32-ar"); }
    if let Err(e) = r.compile() { println!("cargo:warning=không gắn được biểu tượng: {e}"); }
}
