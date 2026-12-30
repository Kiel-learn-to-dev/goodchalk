#![windows_subsystem = "windows"]
#[cfg(windows)] mod gpu;
#[cfg(windows)] mod app;
#[cfg(windows)] mod audio;
#[cfg(windows)] mod tai;
#[cfg(windows)] mod go_chu;
#[cfg(windows)]
fn main() {
    // app sập thì để lại lý do thay vì tắt im lặng
    let chinh = std::thread::current().id();
    std::panic::set_hook(Box::new(move |i| { if bangphan::mopdf::QUIET.with(|q| q.get()) { return; } let t = format!("{i}"); app::ghi_loi(&t);
        // luồng ghi file cần chút thời gian để ghi nốt nét cuối
        if std::thread::current().id() == chinh { std::thread::sleep(std::time::Duration::from_millis(600)); if app::mo_lai() { std::process::exit(1); } }
        app::fatal(&t); }));
    if let Err(e) = unsafe { app::run() } { app::fatal(&e.message()); } }
#[cfg(not(windows))]
fn main() { eprintln!("Trang thử này chỉ chạy trên Windows."); }
