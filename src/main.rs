#![windows_subsystem = "windows"]
#[cfg(windows)] mod gpu;
#[cfg(windows)] mod app;
#[cfg(windows)] mod audio;
#[cfg(windows)] mod tai;
#[cfg(windows)] mod go_chu;
#[cfg(windows)]
fn main() {
    // app sập thì để lại lý do thay vì tắt im lặng
    std::panic::set_hook(Box::new(|i| { if bangphan::mopdf::QUIET.with(|q| q.get()) { return; } let t = format!("{i}"); if let Ok(p) = std::env::current_exe() { let _ = std::fs::write(p.with_file_name("loi.txt"), &t); } app::fatal(&t); }));
    if let Err(e) = unsafe { app::run() } { app::fatal(&e.message()); } }
#[cfg(not(windows))]
fn main() { eprintln!("Trang thử này chỉ chạy trên Windows."); }
